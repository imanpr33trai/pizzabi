mod common;

use std::time::Duration;

use pizzora_api::error::ApiErrorEnvelope;
use pizzora_auth::{
    AuthTokensResponse, ForgotPasswordRequest, LoginRequest, RefreshTokenRequest,
    ResetPasswordRequest, WsTicketResponse,
};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use sqlx::PgPool;

use common::{setup_pool, TestServer, TestWsClient, WsFrame};

async fn mint_ticket_via_api(srv: &TestServer, bearer: &str) -> WsTicketResponse {
    let resp = srv
        .client
        .post(srv.url("/api/v1/auth/ws-ticket"))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK, "ticket mint must succeed");
    resp.json().await.unwrap()
}

async fn wait_for_hub_count(srv: &TestServer, expected: usize) {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if srv.state.realtime_hub.connected_session_count() == expected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "timed out waiting for connected_session_count == {expected} (actual {})",
            srv.state.realtime_hub.connected_session_count()
        )
    });
}

async fn assert_closed_within(ws: &mut TestWsClient, window: Duration, context: &str) {
    let closed = tokio::time::timeout(window, async {
        loop {
            match ws.read_frame().await {
                Ok(WsFrame::Close(_)) => return true,
                Ok(_) => {}
                Err(_) => return true,
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for server close after {context}"));
    assert!(closed, "server must close the connection after {context}");
}

async fn assert_internal_error_without_disclosure(resp: reqwest::Response, context: &str) {
    let status = resp.status();
    let text = resp.text().await.unwrap();
    assert_eq!(
        status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "{context}: database failure must fail closed, body: {text}"
    );
    let envelope: ApiErrorEnvelope = serde_json::from_str(&text)
        .unwrap_or_else(|_| panic!("{context}: JSON error body: {text}"));
    assert_eq!(envelope.error.code, "INTERNAL_ERROR", "{context}");
    assert_eq!(
        envelope.error.message, "An unexpected server error occurred.",
        "{context}: must not disclose SQL or schema details"
    );
    for needle in [
        "user_sessions",
        "role_permissions",
        "does not exist",
        "SELECT",
        "UPDATE",
    ] {
        assert!(
            !text.contains(needle),
            "{context}: response leaked internals ({needle}): {text}"
        );
    }
}

/// M4.9 cross-cutting: a live PostgreSQL outage must fail closed during both
/// authentication (session check) and authorization (RBAC lookup), must not
/// partially consume refresh-token state, and both paths must recover once the
/// database is reachable again.
#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m49_database_failure_fails_closed_and_recovers() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("m49-db-{tag}"))
        .await;
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kds) = srv
        .create_and_login_kitchen_staff(&owner.access_token, tag)
        .await;

    // Baseline: both paths work before the injected outage.
    let baseline = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(baseline.status(), StatusCode::OK);

    // Admin connection to the configured (non-isolated) database, so it stays
    // usable while the isolated test database rejects connections.
    let admin_url = std::env::var("DATABASE_URL").expect("DATABASE_URL for admin connection");
    let admin = PgPool::connect(&admin_url)
        .await
        .expect("connect admin pool for outage injection");
    let db_name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .expect("current isolated test database name");

    // --- Authentication outage: database refuses connections. ---
    sqlx::query(&format!(
        "ALTER DATABASE \"{db_name}\" ALLOW_CONNECTIONS false"
    ))
    .execute(&admin)
    .await
    .expect("disable connections to isolated test database");
    sqlx::query(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
         WHERE datname = $1 AND pid <> pg_backend_pid()",
    )
    .bind(&db_name)
    .execute(&admin)
    .await
    .expect("terminate existing isolated test connections");

    let me_outage = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_internal_error_without_disclosure(me_outage, "bearer session check").await;

    let refresh_outage = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_internal_error_without_disclosure(refresh_outage, "refresh rotation").await;

    sqlx::query(&format!(
        "ALTER DATABASE \"{db_name}\" ALLOW_CONNECTIONS true"
    ))
    .execute(&admin)
    .await
    .expect("re-enable connections to isolated test database");

    let me_recovered = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        me_recovered.status(),
        StatusCode::OK,
        "authentication must recover after the database returns"
    );

    // The failed rotation must not have consumed the refresh token: the same
    // token still rotates successfully after recovery.
    let refresh_recovered = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(
        refresh_recovered.status(),
        StatusCode::OK,
        "refresh token must survive a fail-closed rotation attempt"
    );
    let rotated: AuthTokensResponse = refresh_recovered.json().await.unwrap();
    let rotated_me = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&rotated.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(rotated_me.status(), StatusCode::OK);

    // --- Authorization outage: session state is reachable, RBAC lookup is
    //     not. Rename the table and drop pooled prepared statements so the
    //     failure is deterministic. ---
    sqlx::query("ALTER TABLE role_permissions RENAME TO role_permissions_m49_offline")
        .execute(&pool)
        .await
        .expect("make role_permissions unavailable");
    sqlx::query(
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity \
         WHERE datname = $1 AND pid <> pg_backend_pid()",
    )
    .bind(&db_name)
    .execute(&admin)
    .await
    .expect("drop pooled connections so RBAC statements re-prepare");

    let kds_outage = srv
        .client
        .get(srv.url("/api/v1/kds/tickets"))
        .bearer_auth(&kds.access_token)
        .send()
        .await
        .unwrap();
    assert_internal_error_without_disclosure(kds_outage, "RBAC permission lookup").await;

    sqlx::query("ALTER TABLE role_permissions_m49_offline RENAME TO role_permissions")
        .execute(&pool)
        .await
        .expect("restore role_permissions");
    let kds_recovered = srv
        .client
        .get(srv.url("/api/v1/kds/tickets"))
        .bearer_auth(&kds.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(
        kds_recovered.status(),
        StatusCode::OK,
        "authorization must recover after the RBAC table returns"
    );

    admin.close().await;
}

/// M4.9 cross-cutting: logout revokes one session across every enforcement
/// point at once — protected HTTP, refresh rotation, and the live WebSocket
/// (bounded by the M4.7 heartbeat revalidation interval).
#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m49_logout_revocation_enforced_across_http_refresh_and_ws() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_with_options(
        pool,
        std::collections::HashMap::new(),
        false,
        Some(Duration::from_millis(50)),
    )
    .await;
    let baseline = srv.state.realtime_hub.connected_session_count();
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, _, customer) = srv
        .register_and_verify_customer(&format!("m49-logout-{tag}"))
        .await;
    let ticket = mint_ticket_via_api(&srv, &customer.access_token).await;
    let mut ws = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket.ticket),
        None,
    )
    .await
    .expect("connect websocket before logout");
    let _ = ws.next_text_frame().await.expect("initial heartbeat");
    wait_for_hub_count(&srv, baseline + 1).await;

    let logout = srv
        .client
        .post(srv.url("/api/v1/auth/logout"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(logout.status(), StatusCode::OK);

    let me = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(me.status(), StatusCode::UNAUTHORIZED);
    let me_err: ApiErrorEnvelope = me.json().await.unwrap();
    assert_eq!(me_err.error.code, "SESSION_REVOKED");

    let refresh = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(refresh.status(), StatusCode::UNAUTHORIZED);
    let refresh_err: ApiErrorEnvelope = refresh.json().await.unwrap();
    assert_eq!(refresh_err.error.code, "REFRESH_TOKEN_REUSED");

    assert_closed_within(&mut ws, Duration::from_secs(3), "logout").await;
    wait_for_hub_count(&srv, baseline).await;
}

/// M4.9 cross-cutting: a password reset revokes every pre-reset session and
/// live WebSocket, invalidates the old password, and leaves the new password
/// usable.
#[tokio::test]
#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]
async fn pg18_m49_password_reset_revokes_http_refresh_and_live_ws() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_with_options(
        pool,
        std::collections::HashMap::new(),
        false,
        Some(Duration::from_millis(50)),
    )
    .await;
    let baseline = srv.state.realtime_hub.connected_session_count();
    let tag = &new_uuid_v4().simple().to_string()[..8];

    let (_, email, customer) = srv
        .register_and_verify_customer(&format!("m49-reset-{tag}"))
        .await;
    let ticket = mint_ticket_via_api(&srv, &customer.access_token).await;
    let mut ws = TestWsClient::connect(
        srv.addr,
        &format!("/ws/v1/events?ticket={}", ticket.ticket),
        None,
    )
    .await
    .expect("connect websocket before reset");
    let _ = ws.next_text_frame().await.expect("initial heartbeat");
    wait_for_hub_count(&srv, baseline + 1).await;

    let forgot = srv
        .client
        .post(srv.url("/api/v1/auth/forgot-password"))
        .json(&ForgotPasswordRequest {
            email: email.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(forgot.status(), StatusCode::ACCEPTED);
    let reset_token = srv.unseal_latest_email_token(&email).await;
    let reset = srv
        .client
        .post(srv.url("/api/v1/auth/reset-password"))
        .json(&ResetPasswordRequest {
            token: reset_token,
            new_password: "NewPassword!2026".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(reset.status(), StatusCode::OK);

    let old_me = srv
        .client
        .get(srv.url("/api/v1/me"))
        .bearer_auth(&customer.access_token)
        .send()
        .await
        .unwrap();
    assert_eq!(old_me.status(), StatusCode::UNAUTHORIZED);
    let old_me_err: ApiErrorEnvelope = old_me.json().await.unwrap();
    assert_eq!(old_me_err.error.code, "SESSION_REVOKED");

    let old_refresh = srv
        .client
        .post(srv.url("/api/v1/auth/refresh"))
        .json(&RefreshTokenRequest {
            refresh_token: customer.refresh_token.clone(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(old_refresh.status(), StatusCode::UNAUTHORIZED);

    assert_closed_within(&mut ws, Duration::from_secs(3), "password reset").await;
    wait_for_hub_count(&srv, baseline).await;

    let old_password = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email: email.clone(),
            password: "CustomerPass!2026".to_owned(),
            device_name: "TestPhone".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(old_password.status(), StatusCode::UNAUTHORIZED);

    let new_password = srv
        .client
        .post(srv.url("/api/v1/auth/login"))
        .json(&LoginRequest {
            email,
            password: "NewPassword!2026".to_owned(),
            device_name: "TestPhone".to_owned(),
        })
        .send()
        .await
        .unwrap();
    assert_eq!(new_password.status(), StatusCode::OK);
}
