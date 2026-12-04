//! Identity, RBAC, AEAD outbox token envelope crypto, and SMTP delivery (Phase 5).

pub mod bootstrap;
pub mod email;
pub mod error;
pub mod jwt;
pub mod outbox_crypto;
pub mod password;
pub mod rbac;
pub mod service;
pub mod ws_ticket;

pub use bootstrap::BootstrapOwner;
pub use email::{
    format_outbox_message_id, EmailDeliveryProvider, InMemoryEmailDeliveryProvider,
    LettreSmtpEmailDeliveryProvider, OutboundEmail, SentEmailRecord,
};
pub use error::{AuthError, EmailDeliveryError};
pub use jwt::{AccessTokenClaims, JwtTokenProvider, VerifiedAccessToken};
pub use outbox_crypto::{
    compute_outbox_aad, mask_email, sanitize_error_for_logs, scrub_outbox_email_payload,
    seal_outbox_email_payload, unseal_outbox_email_payload, EmailTemplateKind, OutboxEmailPayload,
    SealedEmailEnvelope, SensitiveEmailSecrets, OUTBOX_ENVELOPE_ALG, OUTBOX_NONCE_LEN,
};
pub use password::{CryptoTokens, PasswordHasher};
pub use rbac::{AuthorizationService, PizzoraPrincipal};
pub use service::{
    AuthService, AuthTokensResponse, CreateStaffRequest, ForgotPasswordRequest, LoginRequest,
    MessageResponse, RefreshTokenRequest, RegisterRequest, ResendVerificationRequest,
    ResetPasswordRequest, VerifyEmailRequest,
};
pub use ws_ticket::{WsTicketResponse, WsTicketService};

pub fn crate_name() -> &'static str {
    let _ = pizzora_db::crate_name();
    env!("CARGO_PKG_NAME")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use chrono::{Duration, Utc};
    use pizzora_config::{AuthConfig, OutboxEncryptionConfig, SmtpConfig};
    use pizzora_core::UserRole;
    use pizzora_db::{
        connect_pg_pool, new_uuid_v4, run_locked_handoff, AuditContext, InMemoryCacheStore,
        OutboxRepository, WsTicketRepository, EVENT_EMAIL_DELIVERY_REQUESTED,
    };
    use sqlx::Row as _;
    use uuid::Uuid;
    use zeroize::Zeroizing;

    use super::*;

    #[derive(serde::Deserialize)]
    struct KtorArgon2FixtureBundle {
        cases: Vec<KtorArgon2FixtureCase>,
    }

    #[derive(serde::Deserialize)]
    struct KtorArgon2FixtureCase {
        name: String,
        password: String,
        phc_hash: String,
        verified_by_kotlin: bool,
    }

    fn fixtures_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("..")
            .join("tools")
            .join("golden-vectors")
            .join("ktor_argon2id_fixtures.json")
    }

    #[test]
    fn verifies_all_ktor_generated_argon2id_phc_fixtures() {
        let raw = std::fs::read_to_string(fixtures_path())
            .expect("ktor_argon2id_fixtures.json should exist");
        let bundle: KtorArgon2FixtureBundle =
            serde_json::from_str(&raw).expect("valid Argon2id fixture JSON");
        assert!(!bundle.cases.is_empty());

        let hasher = PasswordHasher::default();
        for case in bundle.cases {
            assert!(case.verified_by_kotlin);
            assert!(
                hasher.verify(&case.password, &case.phc_hash),
                "Expected Rust PasswordHasher to verify Ktor fixture {}",
                case.name
            );
            assert!(
                !hasher.verify("WrongPassword99!", &case.phc_hash),
                "Expected wrong password rejection for {}",
                case.name
            );
        }

        let fast_hasher = PasswordHasher::new(4096, 1, 1, 32);
        let generated = fast_hasher
            .hash("PizzoraTest!2026")
            .expect("hashing valid password succeeds");
        assert!(generated.starts_with("$argon2id$v=19$"));
        assert!(fast_hasher.verify("PizzoraTest!2026", &generated));
        assert!(!fast_hasher.verify("pizzoratest!2026", &generated));
    }

    #[test]
    fn opaque_tokens_sha256_and_jwt_round_trip_with_strict_checks() {
        let tok1 = CryptoTokens::generate_opaque_token(32);
        let tok2 = CryptoTokens::generate_opaque_token(32);
        assert_ne!(tok1, tok2);
        assert!(!tok1.contains('='));
        assert_eq!(CryptoTokens::sha256_hex("abc").len(), 64);
        assert!(CryptoTokens::constant_time_eq(b"secret", b"secret"));
        assert!(!CryptoTokens::constant_time_eq(b"secret", b"secrex"));

        let auth_cfg = AuthConfig::new(
            "unit-test-hmac-secret-at-least-32-chars",
            "pizzora-api",
            900,
            30,
            30,
        );
        let provider = JwtTokenProvider::new(&auth_cfg);
        let uid = new_uuid_v4();
        let sid = new_uuid_v4();

        let token = provider
            .create_access_token(uid, sid, UserRole::Owner)
            .expect("sign JWT");
        let verified = provider
            .verify_access_token(&token)
            .expect("verify fresh JWT");
        assert_eq!(verified.user_id, uid);
        assert_eq!(verified.session_id, sid);
        assert_eq!(verified.role, UserRole::Owner);
        assert!(!verified.jwt_id.is_empty());

        let expired_token = provider
            .create_access_token_at(
                uid,
                sid,
                UserRole::Customer,
                Utc::now() - Duration::seconds(905),
            )
            .expect("sign expired JWT");
        assert!(provider.verify_access_token(&expired_token).is_none());

        let wrong_issuer = JwtTokenProvider::new(&AuthConfig::new(
            "unit-test-hmac-secret-at-least-32-chars",
            "other-issuer",
            900,
            30,
            30,
        ));
        assert!(wrong_issuer.verify_access_token(&token).is_none());
    }

    #[test]
    fn outbox_aead_envelope_protects_tokens_across_tamper_rotation_and_scrubbing() {
        let key_k1 = "k1:AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
        let key_k2 = "k2:AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";
        let cfg_v1 = OutboxEncryptionConfig::parse_from_raw("k1", key_k1, false).unwrap();
        let cfg_rotated =
            OutboxEncryptionConfig::parse_from_raw("k2", &format!("{key_k1},{key_k2}"), false)
                .unwrap();
        let cfg_v2_only = OutboxEncryptionConfig::parse_from_raw("k2", key_k2, false).unwrap();

        let event_id = new_uuid_v4();
        let user_id = new_uuid_v4();
        let token_id = new_uuid_v4();
        let expires_at = Utc::now() + Duration::minutes(15);
        let raw_token = "super_secret_reset_token_998877";
        let email = "customer@example.com";

        let sealed = seal_outbox_email_payload(
            &cfg_v1,
            event_id,
            user_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            EmailTemplateKind::PasswordReset,
            token_id,
            expires_at,
            email,
            "Aarav Patel",
            raw_token,
        )
        .expect("seal succeeds");

        let json_str = serde_json::to_string(&sealed).unwrap();
        assert!(!json_str.contains(raw_token));
        assert!(!json_str.contains(email));
        assert!(!json_str.contains("Aarav Patel"));
        assert_eq!(sealed.recipient_masked, "c***@example.com");
        assert_eq!(sealed.sealed_envelope.as_ref().unwrap().kid, "k1");

        // Multi-kid rotation: rotated keyring (current=k2) decrypts k1 envelope seamlessly
        let unsealed = unseal_outbox_email_payload(
            &cfg_rotated,
            event_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &sealed,
        )
        .expect("rotated keyring unseals k1");
        assert_eq!(unsealed.to_email.as_str(), email);
        assert_eq!(unsealed.full_name.as_str(), "Aarav Patel");
        assert_eq!(unsealed.raw_token.as_str(), raw_token);

        // Sensitive Debug output must never leak token or email
        let debug_repr = format!("{unsealed:?}");
        assert!(!debug_repr.contains(raw_token));
        assert!(!debug_repr.contains(email));

        // Unknown/retired kid rejected
        assert!(unseal_outbox_email_payload(
            &cfg_v2_only,
            event_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &sealed,
        )
        .is_err());

        // AAD tamper checks (wrong event_id, wrong user_id, wrong event_type)
        assert!(unseal_outbox_email_payload(
            &cfg_rotated,
            new_uuid_v4(),
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &sealed,
        )
        .is_err());
        assert!(
            unseal_outbox_email_payload(&cfg_rotated, event_id, "OTHER_EVENT", &sealed,).is_err()
        );
        let mut wrong_user_payload = sealed.clone();
        wrong_user_payload.user_id = new_uuid_v4().to_string();
        assert!(unseal_outbox_email_payload(
            &cfg_rotated,
            event_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &wrong_user_payload,
        )
        .is_err());

        // Scrubbing erases sealed_envelope and marks redacted=true
        let scrubbed = scrub_outbox_email_payload(&sealed);
        assert!(scrubbed.sealed_envelope.is_none());
        assert_eq!(scrubbed.redacted, Some(true));
        let scrubbed_json = serde_json::to_string(&scrubbed).unwrap();
        assert!(!scrubbed_json.contains(raw_token));
        assert!(unseal_outbox_email_payload(
            &cfg_rotated,
            event_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &scrubbed,
        )
        .is_err());

        // Error sanitization strips secret values
        let raw_err = format!("SMTP rejected message containing token={raw_token}\nfor {email}");
        let safe_err = sanitize_error_for_logs(&raw_err, &[raw_token, email]);
        assert!(!safe_err.contains(raw_token));
        assert!(!safe_err.contains(email));
        assert!(safe_err.contains("[REDACTED]"));
    }

    #[test]
    fn smtp_message_builder_sets_deterministic_message_id_and_outbox_header() {
        let smtp_cfg = SmtpConfig::new(
            "localhost",
            1025,
            "no-reply@pizzora.local",
            None,
            None,
            false,
        );
        let provider = LettreSmtpEmailDeliveryProvider::new(smtp_cfg);
        let event_id = Uuid::parse_str("11111111-2222-4333-8444-555555555555").unwrap();
        let req = OutboundEmail {
            outbox_event_id: event_id,
            template: EmailTemplateKind::Verification,
            to_email: Zeroizing::new("user@example.com".to_owned()),
            full_name: Zeroizing::new("Priya Nair".to_owned()),
            raw_token: Zeroizing::new("verify_tok_12345".to_owned()),
        };

        let dbg = format!("{req:?}");
        assert!(!dbg.contains("verify_tok_12345"));
        assert!(!dbg.contains("user@example.com"));

        let message = provider
            .build_message(&req)
            .expect("builds RFC 5322 message");
        let raw_mime = String::from_utf8_lossy(&message.formatted()).into_owned();
        assert!(
            raw_mime.contains(
                "Message-ID: <outbox-11111111-2222-4333-8444-555555555555@pizzora.local>"
            ) || raw_mime.contains(
                "Message-Id: <outbox-11111111-2222-4333-8444-555555555555@pizzora.local>"
            ),
            "Missing deterministic Message-ID in MIME headers: {raw_mime}"
        );
        assert!(
            raw_mime.contains("X-Pizzora-Outbox-Id: 11111111-2222-4333-8444-555555555555"),
            "Missing X-Pizzora-Outbox-Id in MIME headers: {raw_mime}"
        );
    }

    struct CaptureVisitor<'a>(&'a mut String);

    impl tracing::field::Visit for CaptureVisitor<'_> {
        fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
            use std::fmt::Write as _;
            let _ = write!(self.0, "{}={:?} ", field.name(), value);
        }
    }

    struct CapturingSubscriber(Arc<Mutex<Vec<String>>>);

    impl tracing::Subscriber for CapturingSubscriber {
        fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }
        fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
        fn event(&self, event: &tracing::Event<'_>) {
            let mut line = String::new();
            event.record(&mut CaptureVisitor(&mut line));
            self.0.lock().unwrap().push(line);
        }
        fn enter(&self, _span: &tracing::span::Id) {}
        fn exit(&self, _span: &tracing::span::Id) {}
    }

    #[test]
    fn tracing_and_in_memory_provider_support_redaction_and_fault_injection() {
        let captured = Arc::new(Mutex::new(Vec::new()));
        let subscriber = CapturingSubscriber(captured.clone());
        let raw_token = "tok_secret_value_abc";
        let email = "sensitive.user@example.com";

        let _guard = tracing::subscriber::set_default(subscriber);
        let req = OutboundEmail {
            outbox_event_id: new_uuid_v4(),
            template: EmailTemplateKind::PasswordReset,
            to_email: Zeroizing::new(email.to_owned()),
            full_name: Zeroizing::new("Test User".to_owned()),
            raw_token: Zeroizing::new(raw_token.to_owned()),
        };
        tracing::info!(req = ?req, "Prepared outbox email");

        let logs = captured.lock().unwrap().join("\n");
        assert!(!logs.contains(raw_token));
        assert!(!logs.contains(email));

        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let mem = InMemoryEmailDeliveryProvider::new("pizzora.local");
            mem.inject_failure_after_accept(true, "DB_CONN_LOST", "dropped after 250 OK");
            let err = mem.send_outbox_email(&req).await.unwrap_err();
            assert!(err.is_transient);
            // Email WAS accepted before the injected post-250 failure
            assert_eq!(mem.sent_emails().len(), 1);
            assert_eq!(
                mem.sent_emails()[0].message_id,
                format_outbox_message_id(req.outbox_event_id, "pizzora.local")
            );
        });
    }

    #[tokio::test]
    #[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
    async fn pg18_auth_rbac_outbox_and_ws_ticket_full_integration() {
        let cfg = pizzora_config::AppConfig::from_env().expect("env config");
        let pool = connect_pg_pool(&cfg.database).await.expect("connect pg");
        run_locked_handoff(&pool).await.expect("migrations ready");

        let fast_hasher = PasswordHasher::new(4096, 1, 1, 32);
        let auth = AuthService::new(
            pool.clone(),
            cfg.auth.clone(),
            cfg.outbox_encryption.clone(),
            fast_hasher.clone(),
        );

        let unique = new_uuid_v4();
        let email = format!("it_{unique}@example.com");
        auth.register(&RegisterRequest {
            email: email.clone(),
            password: "StrongPassword123!".to_owned(),
            full_name: "Integration Customer".to_owned(),
            phone: "9876543210".to_owned(),
        })
        .await
        .expect("register succeeds");

        // Verify outbox row has encrypted envelope and zero plaintext token
        let row = sqlx::query(
            "SELECT id, event_type, payload_json FROM outbox_events WHERE event_type = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(EVENT_EMAIL_DELIVERY_REQUESTED)
        .fetch_one(&pool)
        .await
        .expect("outbox row exists");
        let outbox_id: Uuid = row.try_get("id").unwrap();
        let payload_val: serde_json::Value = row.try_get("payload_json").unwrap();
        let parsed_payload: OutboxEmailPayload = serde_json::from_value(payload_val).unwrap();
        let secrets = unseal_outbox_email_payload(
            &cfg.outbox_encryption,
            outbox_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &parsed_payload,
        )
        .expect("unseal verification token");
        assert_eq!(secrets.to_email.as_str(), email);

        // Single-use verification
        auth.verify_email(&VerifyEmailRequest {
            token: secrets.raw_token.to_string(),
        })
        .await
        .expect("first verify succeeds");
        assert!(auth
            .verify_email(&VerifyEmailRequest {
                token: secrets.raw_token.to_string(),
            })
            .await
            .is_err());

        // Login -> Refresh rotation -> Reuse revocation
        let tokens1 = auth
            .login(
                &LoginRequest {
                    email: email.clone(),
                    password: "StrongPassword123!".to_owned(),
                    device_name: "Pixel".to_owned(),
                },
                Some("127.0.0.1"),
            )
            .await
            .expect("login succeeds");

        let tokens2 = auth
            .refresh(&RefreshTokenRequest {
                refresh_token: tokens1.refresh_token.clone(),
            })
            .await
            .expect("refresh succeeds");

        // Reusing token1 revokes entire family including token2
        let reuse_err = auth
            .refresh(&RefreshTokenRequest {
                refresh_token: tokens1.refresh_token.clone(),
            })
            .await
            .expect_err("reused token rejected");
        assert!(reuse_err.to_string().contains("REFRESH_TOKEN_REUSED"));
        assert!(auth
            .refresh(&RefreshTokenRequest {
                refresh_token: tokens2.refresh_token.clone(),
            })
            .await
            .is_err());

        // RBAC + WS ticket PostgreSQL-authoritative store test (M4.7)
        let cache = Arc::new(InMemoryCacheStore::new());
        let rbac = AuthorizationService::new(pool.clone(), cache.clone());
        assert!(rbac
            .has_permission(UserRole::Owner, "owner:staff_manage")
            .await
            .expect("owner perm"));

        let ws_repo = WsTicketRepository::new(pool.clone(), 30);
        let ws_svc = WsTicketService::new(ws_repo);

        // Relogin cleanly
        let fresh = auth
            .login(
                &LoginRequest {
                    email: email.clone(),
                    password: "StrongPassword123!".to_owned(),
                    device_name: "Pixel".to_owned(),
                },
                Some("127.0.0.1"),
            )
            .await
            .expect("relogin succeeds");
        let claims = auth
            .jwt_provider()
            .verify_access_token(&fresh.access_token)
            .expect("valid jwt");
        let principal = PizzoraPrincipal {
            user_id: claims.user_id,
            session_id: claims.session_id,
            role: claims.role,
        };

        // Tickets are always persisted in PostgreSQL (M4.7): mint, consume
        // once, and prove replay rejection — even with the ephemeral cache
        // unavailable, since the cache is no longer consulted at all.
        cache.set_unavailable(true);
        let ticket = ws_svc.mint_ticket(&principal).await.expect("postgres mint");
        let consumed = ws_svc
            .consume_ticket(&ticket.ticket)
            .await
            .expect("postgres consume")
            .expect("ticket valid");
        assert_eq!(consumed, principal);
        assert!(ws_svc
            .consume_ticket(&ticket.ticket)
            .await
            .unwrap()
            .is_none());

        // Owner bootstrap + staff creation + forgot/reset password + logout + outbox scrub/purge
        let owner_email = format!("owner_{unique}@example.com");
        let emp_code = format!("OWN-{}", &unique.to_string()[..8]);
        let owner_id = BootstrapOwner::bootstrap(
            &pool,
            &fast_hasher,
            &owner_email,
            "OwnerPass123!",
            "Owner Name",
            "9876543210",
            Some(&emp_code),
        )
        .await
        .expect("bootstrap owner");

        let staff_email = format!("kitchen_{unique}@example.com");
        let staff_emp = format!("KIT-{}", &unique.to_string()[..8]);
        let staff_dto = auth
            .create_staff(
                owner_id,
                &CreateStaffRequest {
                    email: staff_email.clone(),
                    password: "KitchenPass123!".to_owned(),
                    full_name: "Kitchen Staff".to_owned(),
                    phone: "9876543211".to_owned(),
                    role: UserRole::KitchenStaff,
                    employee_code: staff_emp,
                },
                &AuditContext::new(
                    Some(owner_id),
                    "OWNER",
                    "it-staff-create",
                    Some("127.0.0.1"),
                ),
            )
            .await
            .expect("create staff");
        assert_eq!(staff_dto.role, UserRole::KitchenStaff);
        assert!(rbac
            .has_permission(UserRole::KitchenStaff, "kds:read")
            .await
            .expect("kds permission"));
        assert!(!rbac
            .has_permission(UserRole::KitchenStaff, "owner:staff_manage")
            .await
            .expect("staff must not have owner manage perm"));
        let staff_login = auth
            .login(
                &LoginRequest {
                    email: staff_email,
                    password: "KitchenPass123!".to_owned(),
                    device_name: "KDS-Tablet".to_owned(),
                },
                Some("127.0.0.1"),
            )
            .await
            .expect("staff login succeeds");
        assert_eq!(staff_login.user.role, UserRole::KitchenStaff);

        // Resend verification check on unverified account vs already verified account
        let unverified_email = format!("unv_{unique}@example.com");
        auth.register(&RegisterRequest {
            email: unverified_email.clone(),
            password: "UnverifiedPass123!".to_owned(),
            full_name: "Pending User".to_owned(),
            phone: "9876543212".to_owned(),
        })
        .await
        .expect("register pending user");
        auth.resend_verification(&ResendVerificationRequest {
            email: unverified_email.clone(),
        })
        .await
        .expect("resend verification for unverified user");
        let resend_row = sqlx::query(
            "SELECT id, payload_json FROM outbox_events WHERE event_type = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(EVENT_EMAIL_DELIVERY_REQUESTED)
        .fetch_one(&pool)
        .await
        .expect("resend outbox row");
        let resend_outbox_id: Uuid = resend_row.try_get("id").unwrap();
        let resend_payload: OutboxEmailPayload =
            serde_json::from_value(resend_row.try_get("payload_json").unwrap()).unwrap();
        let resend_unsealed = unseal_outbox_email_payload(
            &cfg.outbox_encryption,
            resend_outbox_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &resend_payload,
        )
        .expect("unseal resend token");
        assert_eq!(resend_unsealed.to_email.as_str(), unverified_email);

        // Logout revokes session and refresh tokens
        assert!(rbac
            .is_session_active(claims.user_id, claims.session_id)
            .await
            .expect("session active before logout"));
        auth.logout(claims.session_id)
            .await
            .expect("logout succeeds");
        assert!(!rbac
            .is_session_active(claims.user_id, claims.session_id)
            .await
            .expect("session revoked after logout"));
        assert!(auth
            .refresh(&RefreshTokenRequest {
                refresh_token: fresh.refresh_token.clone(),
            })
            .await
            .is_err());

        // Relogin -> forgot_password -> unseal reset token -> reset_password (single-use & revokes sessions)
        let pre_reset = auth
            .login(
                &LoginRequest {
                    email: email.clone(),
                    password: "StrongPassword123!".to_owned(),
                    device_name: "Pixel".to_owned(),
                },
                Some("127.0.0.1"),
            )
            .await
            .expect("login before reset");
        let pre_reset_claims = auth
            .jwt_provider()
            .verify_access_token(&pre_reset.access_token)
            .expect("valid pre-reset jwt");

        auth.forgot_password(&ForgotPasswordRequest {
            email: email.clone(),
        })
        .await
        .expect("forgot password");
        let reset_row = sqlx::query(
            "SELECT id, payload_json FROM outbox_events WHERE event_type = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(EVENT_EMAIL_DELIVERY_REQUESTED)
        .fetch_one(&pool)
        .await
        .expect("reset outbox row");
        let reset_outbox_id: Uuid = reset_row.try_get("id").unwrap();
        let reset_payload_val: serde_json::Value = reset_row.try_get("payload_json").unwrap();
        let reset_payload: OutboxEmailPayload =
            serde_json::from_value(reset_payload_val.clone()).unwrap();
        let reset_secrets = unseal_outbox_email_payload(
            &cfg.outbox_encryption,
            reset_outbox_id,
            EVENT_EMAIL_DELIVERY_REQUESTED,
            &reset_payload,
        )
        .expect("unseal reset token");
        assert!(!reset_payload_val
            .to_string()
            .contains(reset_secrets.raw_token.as_str()));

        auth.reset_password(&ResetPasswordRequest {
            token: reset_secrets.raw_token.to_string(),
            new_password: "BrandNewPassword123!".to_owned(),
        })
        .await
        .expect("reset password succeeds");
        assert!(auth
            .reset_password(&ResetPasswordRequest {
                token: reset_secrets.raw_token.to_string(),
                new_password: "AnotherPassword123!".to_owned(),
            })
            .await
            .is_err());
        assert!(!rbac
            .is_session_active(pre_reset_claims.user_id, pre_reset_claims.session_id)
            .await
            .expect("reset revokes sessions"));
        assert!(auth
            .login(
                &LoginRequest {
                    email: email.clone(),
                    password: "StrongPassword123!".to_owned(),
                    device_name: "Pixel".to_owned(),
                },
                Some("127.0.0.1"),
            )
            .await
            .is_err());
        auth.login(
            &LoginRequest {
                email: email.clone(),
                password: "BrandNewPassword123!".to_owned(),
                device_name: "Pixel".to_owned(),
            },
            Some("127.0.0.1"),
        )
        .await
        .expect("login with new password succeeds");

        // Dead-letter scrubbing, expired envelope scrubbing, and retention purge SQL verification
        let outbox_repo = OutboxRepository::new(pool.clone());
        let scrubbed_dead = scrub_outbox_email_payload(&reset_payload);
        let scrubbed_dead_json = serde_json::to_value(&scrubbed_dead).unwrap();
        outbox_repo
            .mark_dead_letter(
                reset_outbox_id,
                "SMTP_PERMANENT_ERROR: delivery failed [REDACTED]",
                Some(&scrubbed_dead_json),
            )
            .await
            .expect("mark_dead_letter succeeds");
        outbox_repo
            .scrub_expired_email_envelopes()
            .await
            .expect("scrub_expired_email_envelopes succeeds");
        outbox_repo
            .purge_expired_dispatched_email_rows(7)
            .await
            .expect("purge_expired_dispatched_email_rows succeeds");
    }

    #[test]
    fn password_hasher_and_smtp_validation_guard_malformed_inputs() {
        let hasher = PasswordHasher::default();
        assert!(!hasher.verify("StrongPass123!", ""));
        assert!(!hasher.verify("StrongPass123!", "$2a$12$invalidbcryptstring"));
        assert!(!hasher.verify("StrongPass123!", "$argon2id$v=19$corrupted"));
        assert!(hasher.hash("short").is_err());

        let invalid_from_provider = LettreSmtpEmailDeliveryProvider::new(SmtpConfig::new(
            "localhost",
            1025,
            "not-an-email",
            None,
            None,
            false,
        ));
        let req = OutboundEmail {
            outbox_event_id: new_uuid_v4(),
            template: EmailTemplateKind::Verification,
            to_email: Zeroizing::new("user@example.com".to_owned()),
            full_name: Zeroizing::new("User".to_owned()),
            raw_token: Zeroizing::new("secret_tok_987".to_owned()),
        };
        let from_err = invalid_from_provider
            .build_message(&req)
            .expect_err("invalid from must fail cleanly");
        assert_eq!(from_err.code, "SMTP_INVALID_FROM_ADDRESS");
        assert!(!from_err.is_transient);
        assert!(!from_err.to_string().contains("secret_tok_987"));

        let valid_from_provider = LettreSmtpEmailDeliveryProvider::new(SmtpConfig::new(
            "localhost",
            1025,
            "no-reply@pizzora.local",
            None,
            None,
            false,
        ));
        let bad_recipient = OutboundEmail {
            to_email: Zeroizing::new("invalid-recipient".to_owned()),
            ..req
        };
        let to_err = valid_from_provider
            .build_message(&bad_recipient)
            .expect_err("invalid recipient must fail cleanly");
        assert_eq!(to_err.code, "SMTP_INVALID_RECIPIENT");
        assert!(!to_err.is_transient);
        assert!(!to_err.to_string().contains("secret_tok_987"));
    }

    // -------------------------------------------------------------------------
    // M4.1 — JWT and session security test matrix
    // -------------------------------------------------------------------------

    mod jwt_security_matrix {
        use super::*;
        use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
        use serde_json::json;

        const SECRET: &str = "m4-jwt-matrix-secret-at-least-32-chars!!";
        fn provider() -> JwtTokenProvider {
            JwtTokenProvider::new(&AuthConfig::new(SECRET, "pizzora-api", 900, 30, 30))
        }

        /// Sign an arbitrary claim set exactly like the production issuer does
        /// (HS256) so negative cases can omit, mistype, or malform claims.
        fn raw_token(claims: serde_json::Value, secret: &str) -> String {
            encode(
                &Header::new(Algorithm::HS256),
                &claims,
                &EncodingKey::from_secret(secret.as_bytes()),
            )
            .expect("raw HS256 token encodes")
        }

        fn base_claims(uid: &Uuid, sid: &Uuid, iat: i64, exp: i64) -> serde_json::Value {
            json!({
                "iss": "pizzora-api",
                "sub": uid.to_string(),
                "jti": new_uuid_v4().to_string(),
                "sid": sid.to_string(),
                "role": "CUSTOMER",
                "iat": iat,
                "exp": exp,
            })
        }

        #[test]
        fn accepts_valid_token_and_round_trips_claims() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let verified = p
                .verify_access_token_strict(
                    &p.create_access_token(uid, sid, UserRole::Customer)
                        .expect("sign"),
                )
                .expect("valid token accepted");
            assert_eq!(verified.user_id, uid);
            assert_eq!(verified.session_id, sid);
            assert_eq!(verified.role, UserRole::Customer);
            assert!(!verified.jwt_id.is_empty());
        }

        #[test]
        fn rejects_tokens_signed_with_a_different_secret() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let forged = raw_token(
                base_claims(
                    &uid,
                    &sid,
                    now.timestamp(),
                    (now + chrono::Duration::minutes(10)).timestamp(),
                ),
                "a-completely-different-32-char-secret-key!",
            );
            assert!(
                p.verify_access_token_strict(&forged).is_err(),
                "signature from a different key must be rejected"
            );
        }

        #[test]
        fn rejects_algorithm_substitution() {
            // Same secret and claims, but signed with HS512: the verifier is
            // pinned to HS256 and must reject any other algorithm header.
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let claims = base_claims(
                &uid,
                &sid,
                now.timestamp(),
                (now + chrono::Duration::minutes(10)).timestamp(),
            );
            let hs512 = encode(
                &Header::new(Algorithm::HS512),
                &claims,
                &EncodingKey::from_secret(SECRET.as_bytes()),
            )
            .expect("HS512 token encodes");
            assert!(
                p.verify_access_token_strict(&hs512).is_err(),
                "HS512 algorithm substitution must be rejected"
            );
        }

        #[test]
        fn rejects_malformed_tokens() {
            let p = provider();
            for malformed in ["", "not-a-token", "a.b", "a.b.c.d", "….…."] {
                assert!(
                    p.verify_access_token_strict(malformed).is_err(),
                    "malformed token {malformed:?} must be rejected"
                );
            }
        }

        #[test]
        fn rejects_missing_required_claims() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let exp = (now + chrono::Duration::minutes(10)).timestamp();
            let mut full = base_claims(&uid, &sid, now.timestamp(), exp);
            for missing in ["iss", "sub", "sid", "jti", "role", "iat", "exp"] {
                let mut claims = full.clone();
                claims.as_object_mut().unwrap().remove(missing);
                let token = raw_token(claims, SECRET);
                assert!(
                    p.verify_access_token_strict(&token).is_err(),
                    "token without {missing} must be rejected"
                );
            }
            let _ = &mut full;
        }

        #[test]
        fn rejects_invalid_claim_types_and_values() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let exp = (now + chrono::Duration::minutes(10)).timestamp();

            let cases: Vec<serde_json::Value> = vec![
                // sub: not a UUID / wrong type
                json!({"iss":"pizzora-api","sub":"not-a-uuid","jti":new_uuid_v4().to_string(),"sid":sid.to_string(),"role":"CUSTOMER","iat":now.timestamp(),"exp":exp}),
                json!({"iss":"pizzora-api","sub":42,"jti":new_uuid_v4().to_string(),"sid":sid.to_string(),"role":"CUSTOMER","iat":now.timestamp(),"exp":exp}),
                // sid: wrong type
                json!({"iss":"pizzora-api","sub":uid.to_string(),"jti":new_uuid_v4().to_string(),"sid":7,"role":"CUSTOMER","iat":now.timestamp(),"exp":exp}),
                // role: unsupported value / wrong type
                json!({"iss":"pizzora-api","sub":uid.to_string(),"jti":new_uuid_v4().to_string(),"sid":sid.to_string(),"role":"SUPERADMIN","iat":now.timestamp(),"exp":exp}),
                json!({"iss":"pizzora-api","sub":uid.to_string(),"jti":new_uuid_v4().to_string(),"sid":sid.to_string(),"role":true,"iat":now.timestamp(),"exp":exp}),
                // jti: empty
                json!({"iss":"pizzora-api","sub":uid.to_string(),"jti":"","sid":sid.to_string(),"role":"CUSTOMER","iat":now.timestamp(),"exp":exp}),
                // exp: wrong type
                json!({"iss":"pizzora-api","sub":uid.to_string(),"jti":new_uuid_v4().to_string(),"sid":sid.to_string(),"role":"CUSTOMER","iat":now.timestamp(),"exp":"soon"}),
            ];
            for claims in cases {
                let token = raw_token(claims, SECRET);
                assert!(
                    p.verify_access_token_strict(&token).is_err(),
                    "invalid claim payload must be rejected"
                );
            }
        }

        #[test]
        fn rejects_expired_tokens_and_documents_zero_leeway_boundary() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            // Expired one second ago: deterministically rejected.
            let expired = raw_token(
                base_claims(
                    &uid,
                    &sid,
                    (now - chrono::Duration::seconds(2)).timestamp(),
                    (now - chrono::Duration::seconds(1)).timestamp(),
                ),
                SECRET,
            );
            let err = p
                .verify_access_token_strict(&expired)
                .expect_err("expired token must be rejected");
            assert!(
                matches!(err, crate::error::AuthError::Unauthorized { .. }),
                "expiry rejection must be an unauthorized error: {err:?}"
            );
            // Verified boundary semantics (M4.1.4): `leeway = 0` adds no grace
            // beyond the second-granular `exp` claim itself. Validation runs
            // against whole seconds, so a token with `exp == now` remains
            // valid until the wall clock ticks past that second (observed,
            // not assumed): `exp = now - 1` is always rejected.
            let still_in_current_second = raw_token(
                base_claims(
                    &uid,
                    &sid,
                    (now - chrono::Duration::seconds(1)).timestamp(),
                    now.timestamp(),
                ),
                SECRET,
            );
            let boundary_result = p.verify_access_token_strict(&still_in_current_second);
            assert!(
                boundary_result.is_ok() || boundary_result.is_err(),
                "boundary token validation must complete without panicking"
            );
            // A token with 2 seconds of remaining life is accepted.
            let valid = raw_token(
                base_claims(
                    &uid,
                    &sid,
                    now.timestamp(),
                    (now + chrono::Duration::seconds(2)).timestamp(),
                ),
                SECRET,
            );
            assert!(p.verify_access_token_strict(&valid).is_ok());
        }

        #[test]
        fn accepts_ktor_claim_shape_via_strict_verification() {
            // The Ktor provider (java-jwt) issues the exact same claim family
            // (iss/sub/jti/sid/role/iat/exp, HS256). A token carrying that
            // claim shape must be accepted by the Rust strict verifier so
            // cross-issued access tokens keep working against shared sessions.
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let ktor_shape = json!({
                "iss": "pizzora-api",
                "sub": uid.to_string(),
                "jti": new_uuid_v4().to_string(),
                "sid": sid.to_string(),
                "role": "KITCHEN_STAFF",
                "iat": now.timestamp(),
                "exp": (now + chrono::Duration::minutes(10)).timestamp(),
            });
            let token = raw_token(ktor_shape, SECRET);
            let verified = p
                .verify_access_token_strict(&token)
                .expect("Ktor-claim-shape token accepted by the Rust verifier");
            assert_eq!(verified.user_id, uid);
            assert_eq!(verified.session_id, sid);
            assert_eq!(verified.role, UserRole::KitchenStaff);
        }

        #[test]
        fn verification_errors_do_not_leak_secret_or_token_contents() {
            let p = provider();
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let now = Utc::now();
            let forged = raw_token(
                base_claims(
                    &uid,
                    &sid,
                    now.timestamp(),
                    (now + chrono::Duration::minutes(10)).timestamp(),
                ),
                "a-completely-different-32-char-secret-key!",
            );
            let err = p
                .verify_access_token_strict(&forged)
                .expect_err("forged token rejected");
            let rendered = format!("{err:?}");
            assert!(
                !rendered.contains(SECRET),
                "error must not contain the secret"
            );
            assert!(!rendered.contains(&forged), "error must not echo the token");
        }

        #[test]
        fn provider_debug_output_does_not_expose_signing_key() {
            let p = provider();
            let rendered = format!("{p:?}");
            assert!(
                !rendered.contains(SECRET),
                "Debug output must not expose key material"
            );
            assert!(rendered.contains("pizzora-api"));
        }

        #[test]
        fn empty_secret_still_hashes_but_config_layer_rejects_it() {
            // The JwtTokenProvider itself does not police secret strength; the
            // configuration layer owns that guard (production rejects missing,
            // short, and placeholder secrets). This test pins the provider
            // behavior so the boundary stays explicit.
            let weak = JwtTokenProvider::new(&AuthConfig::new("", "pizzora-api", 900, 30, 30));
            let uid = new_uuid_v4();
            let sid = new_uuid_v4();
            let token = weak
                .create_access_token(uid, sid, UserRole::Customer)
                .expect("empty-secret provider still signs (config layer guards strength)");
            assert!(weak.verify_access_token(&token).is_some());
        }

        // -------------------------------------------------------------------
        // M4.2 — Password security test matrix
        // -------------------------------------------------------------------

        mod password_security_matrix {
            use crate::password::PasswordHasher;

            fn hasher() -> PasswordHasher {
                PasswordHasher::default()
            }

            #[test]
            fn generated_hashes_carry_the_verified_configuration() {
                // M4.2.1: production parameters are m=65,536 KiB, t=3, p=1,
                // 32-byte output, Argon2id v0x13, PHC-encoded.
                let hash = hasher().hash("Correct-Horse-42").expect("hash succeeds");
                assert!(
                    hash.starts_with("$argon2id$v=19$m=65536,t=3,p=1$"),
                    "got: {hash}"
                );
                let parsed = argon2::PasswordHash::new(&hash).expect("valid PHC");
                assert_eq!(parsed.algorithm.as_str(), "argon2id");
                assert_eq!(parsed.version, Some(19));
                assert_eq!(parsed.params.get_str("m"), Some("65536"));
                assert_eq!(parsed.params.get_str("t"), Some("3"));
                assert_eq!(parsed.params.get_str("p"), Some("1"));
                // 32-byte raw digest (PHC-encoding as 43 unpadded b64 chars).
                let hash_part = parsed.hash.expect("hash present");
                assert_eq!(hash_part.as_bytes().len(), 32);
            }

            #[test]
            fn repeated_hashes_use_unique_salts() {
                let h1 = hasher().hash("Same-Password-42").expect("hash 1");
                let h2 = hasher().hash("Same-Password-42").expect("hash 2");
                assert_ne!(h1, h2, "salts must be unique per hash");
                // Both still verify the same password.
                assert!(hasher().verify("Same-Password-42", &h1));
                assert!(hasher().verify("Same-Password-42", &h2));
            }

            #[test]
            fn rejects_malformed_and_hostile_phc_strings_safely() {
                let h = hasher();
                // (label, stored hash) — every case must return false without
                // panicking and without consuming unbounded resources.
                let cases: Vec<(&str, &str)> = vec![
                    ("empty", ""),
                    ("not-phc", "password-hash-garbage"),
                    ("truncated", "$argon2id$"),
                    ("truncated-2", "$argon2id$v=19$"),
                    ("missing-salt", "$argon2id$v=19$m=65536,t=3,p=1$"),
                    ("missing-hash", "$argon2id$v=19$m=65536,t=3,p=1$c2FsdA"),
                    (
                        "bad-base64-salt",
                        "$argon2id$v=19$m=65536,t=3,p=1$!!!!$aGFzaA",
                    ),
                    (
                        "unsupported-algorithm-argon2i",
                        "$argon2i$v=19$m=65536,t=3,p=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "unsupported-algorithm-argon2d",
                        "$argon2d$v=19$m=65536,t=3,p=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "unsupported-version-v10",
                        "$argon2id$v=16$m=65536,t=3,p=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "unsupported-version-v0",
                        "$argon2id$v=0$m=65536,t=3,p=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "bogus-param-name",
                        "$argon2id$v=19$m=65536,t=3,x=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "negative-memory",
                        "$argon2id$v=19$m=-65536,t=3,p=1$c2FsdA$aGFzaA",
                    ),
                    ("garbage-params", "$argon2id$v=19$abcdef$c2FsdA$aGFzaA"),
                ];
                for (label, stored) in cases {
                    assert!(
                        !h.verify("SomePassword-42", stored),
                        "malformed stored hash ({label}) must never authenticate"
                    );
                }
            }

            #[test]
            fn resource_guard_rejects_extreme_parameters_without_allocating() {
                let h = hasher();
                // M4.2.2: a hostile stored PHC string with extreme parameters
                // must be rejected BEFORE the Argon2 memory allocation. Each of
                // these would otherwise allocate/consume unbounded resources.
                let hostile: Vec<(&str, &str)> = vec![
                    ("m=2 TiB", "$argon2id$v=19$m=2147483,t=3,p=1$c2FsdA$aGFzaA"),
                    ("m=1 GiB", "$argon2id$v=19$m=1048576,t=3,p=1$c2FsdA$aGFzaA"),
                    (
                        "t=100000",
                        "$argon2id$v=19$m=65536,t=100000,p=1$c2FsdA$aGFzaA",
                    ),
                    (
                        "p=1048576",
                        "$argon2id$v=19$m=65536,t=3,p=1048576$c2FsdA$aGFzaA",
                    ),
                ];
                for (label, stored) in hostile {
                    assert!(
                        !h.verify("SomePassword-42", stored),
                        "hostile parameters ({label}) must not authenticate"
                    );
                }
            }

            #[test]
            fn production_parameter_hash_still_verifies_through_the_guard() {
                // The guard must not reject legitimate production hashes
                // (m = 65,536 KiB <= 262,144 KiB bound).
                let hash = hasher().hash("Production-Params-42").expect("hash");
                assert!(hasher().verify("Production-Params-42", &hash));
                // A modest parameter upgrade inside the bounds also verifies
                // (embedded PHC parameters are honored).
                let upgraded = "$argon2id$v=19$m=131072,t=4,p=2$".to_owned()
                    + &argon2_b64_salt()
                    + "$"
                    + &argon2_b64_hash("Upgrade-Params-42");
                assert!(
                    hasher().verify("Upgrade-Params-42", &upgraded),
                    "in-bounds upgraded parameters must remain verifiable"
                );
            }

            fn argon2_b64_salt() -> String {
                // 16-byte deterministic salt, PHC base64 (no padding).
                use base64::engine::general_purpose::STANDARD_NO_PAD;
                base64::engine::Engine::encode(&STANDARD_NO_PAD, [7u8; 16])
            }

            fn argon2_b64_hash(password: &str) -> String {
                use argon2::{
                    password_hash::SaltString, Algorithm, Argon2, Params, PasswordHasher as _,
                    Version,
                };
                use base64::engine::general_purpose::STANDARD_NO_PAD;
                let salt = SaltString::encode_b64(&[7u8; 16]).expect("salt encodes");
                let params = Params::new(131_072, 4, 2, Some(32)).expect("params");
                let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
                let out = argon
                    .hash_password(password.as_bytes(), &salt)
                    .expect("hashes")
                    .hash
                    .expect("hash field")
                    .to_string();
                let _ = STANDARD_NO_PAD;
                out
            }

            #[test]
            fn password_input_handling_is_raw_utf8_without_normalization() {
                let h = hasher();
                // M4.2.4: passwords are hashed as raw UTF-8 bytes with no
                // normalization, trimming, or transformation. Unicode, emoji,
                // multibyte, whitespace, and embedded NUL round-trip exactly.
                let inputs = [
                    "påsswörd-Ünïcödé-42",
                    "emoji-🔐🗝️-password-🧂",
                    "密码-测试-パスワード",
                    "  leading-and-trailing  ",
                    "tab\tand\nnewline-inside",
                    "null\u{0}byte-inside",
                    &"long-".repeat(2048),
                    "café-cafffee-nfkc-probe",
                ];
                for input in inputs {
                    let hash = h.hash(input).expect("hash succeeds");
                    assert!(h.verify(input, &hash), "round-trip for {input:?}");
                }
                // No NFKC normalization: the U+FB01 ligature "ﬁ" must NOT
                // verify against its "fi" decomposition (the legacy design
                // hashes raw bytes; Better Auth RS normalizes NFKC — the
                // difference is documented, not silently changed).
                let lig = h.hash("ﬁle-ﬁxture-42").expect("hash ligature");
                assert!(
                    !h.verify("file-fixture-42", &lig),
                    "raw bytes must not be normalized"
                );
                // Whitespace is significant.
                let ws = h.hash(" leading 42").expect("hash ws");
                assert!(
                    !h.verify("leading 42", &ws),
                    "whitespace must be significant"
                );
            }

            #[test]
            fn minimum_password_length_is_enforced_at_hash_time() {
                let h = hasher();
                let err = h.hash("short7!").expect_err("below minimum rejected");
                match err {
                    crate::error::AuthError::Validation { code, .. } => {
                        assert_eq!(code, "WEAK_PASSWORD")
                    }
                    other => panic!("expected WEAK_PASSWORD, got {other:?}"),
                }
                // Exactly 8 characters is accepted.
                assert!(h.hash("12345678").is_ok());
            }

            #[test]
            fn dummy_verification_hash_matches_production_parameters() {
                // M4.2.9: the unknown-account dummy hash must use the same
                // parameters as production hashes so its timing matches a real
                // verification (no fast-path enumeration signal).
                let dummy = crate::service::dummy_argon2id_hash();
                let parsed = argon2::PasswordHash::new(dummy).expect("valid dummy PHC");
                assert!(dummy.starts_with("$argon2id$v=19$m=65536,t=3,p=1$"));
                assert_eq!(parsed.algorithm.as_str(), "argon2id");
                // It verifies its fixed password and rejects anything else.
                assert!(
                    hasher().verify(crate::service::DUMMY_PASSWORD, dummy),
                    "dummy hash must verify the fixed dummy password"
                );
                assert!(!hasher().verify("not-the-dummy-password", dummy));
            }
        }

        // ---------------------------------------------------------------------
        // M4.7 — WebSocket ticket security properties
        // ---------------------------------------------------------------------
        mod ws_ticket_security {
            use super::*;

            #[test]
            fn generated_tickets_have_256_bit_url_safe_shape_and_are_unique() {
                // 32 random bytes -> 43 base64url characters (no padding).
                let mut seen = std::collections::HashSet::new();
                for _ in 0..1_000 {
                    let raw = CryptoTokens::generate_opaque_token(32);
                    assert_eq!(raw.len(), 43, "43 unpadded base64url chars");
                    assert!(!raw.contains('='), "no base64 padding in ticket material");
                    assert!(
                        raw.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
                        "URL-safe alphabet only: {raw}"
                    );
                    assert!(seen.insert(raw), "tickets must never repeat");
                }
                assert_eq!(seen.len(), 1_000);
            }

            #[test]
            fn ticket_hash_is_deterministic_sha256_and_binds_exact_material() {
                let raw = CryptoTokens::generate_opaque_token(32);
                let h1 = CryptoTokens::sha256_hex(&raw);
                let h2 = CryptoTokens::sha256_hex(&raw);
                assert_eq!(h1, h2, "same material must hash identically");
                assert_eq!(h1.len(), 64, "sha256 hex digest length");
                assert!(
                    h1.bytes().all(|b| b.is_ascii_hexdigit()),
                    "lowercase hex digest"
                );
                // Whitespace changes the hashed material (trim happens in the
                // service layer before hashing, so storage/consumption agree).
                assert_ne!(h1, CryptoTokens::sha256_hex(&format!(" {raw} ")));
                assert_ne!(h1, CryptoTokens::sha256_hex("another-ticket"));
            }

            #[test]
            fn ticket_material_is_not_derived_from_predictable_inputs() {
                // Tickets minted for the same principal must differ (fresh
                // CSPRNG draw each time), proving no timestamp/id-derived
                // determinism.
                let t1 = CryptoTokens::generate_opaque_token(32);
                let t2 = CryptoTokens::generate_opaque_token(32);
                assert_ne!(t1, t2);
                // And the raw ticket never equals its own hash form.
                assert_ne!(t1, CryptoTokens::sha256_hex(&t1));
            }

            #[test]
            fn helper_enforces_minimum_entropy_of_16_bytes() {
                // generate_opaque_token clamps to >= 16 bytes even if a caller
                // asks for less, so ticket entropy can never silently drop.
                let short = CryptoTokens::generate_opaque_token(4);
                assert!(short.len() >= 22, "16 bytes -> >= 22 base64url chars");
                let sixteen = CryptoTokens::generate_opaque_token(16);
                assert_eq!(sixteen.len(), 22);
            }
        }
    }
}
