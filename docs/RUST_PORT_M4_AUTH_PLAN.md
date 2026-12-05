# PIZZORA — M4: Custom Authentication Consolidation and Hardening (Plan)

| Field | Value |
|---|---|
| Phase | **M4 — Custom Authentication Consolidation and Hardening** (retargeted; supersedes revisions 1–3 of this plan) |
| Date | 2026-12-03 (revision 4) |
| Branch | `rust-m4-auth` @ base `0b0190c407e02efbc29621b694cece9fea6f9ce3` (merged tip of `ui-ux-changes`, including M3 PR #43 and CI-repair PR #44) |
| Deliverables | This retargeted plan + the verified authentication schema (`docs/RUST_PORT_M4_AUTH_SCHEMA.md`, revision 4) |
| Status | **M4.1–M4.5 COMPLETE — OWNER ACCEPTED (Rust).** M4.6–M4.8 complete and reported (M4.7/M4.8 reports record "AWAITING OWNER ACCEPTANCE"; the M4.9 brief treats M4.1–M4.8 as previously accepted). **M4.9 COMPLETE — AWAITING OWNER ACCEPTANCE** (§10b). Evidence and historical acceptance records preserved across §2–§10b. |
| Companion schema document | `docs/RUST_PORT_M4_AUTH_SCHEMA.md` (existing auth schema verified against SQLx migrations `0001`–`0011`; hardening proposals explicitly unexecuted) |

---

## 0. Owner decision record (authoritative; supersedes all previous M4 decisions)

| # | Decision (owner, 2026-12-03) |
|---|---|
| D-1 | **Pizzora retains its existing custom authentication implementation** as the active authentication authority. The Rust and Ktor implementations are consolidated and hardened — not replaced. |
| D-2 | **Backend language: Rust. Database: PostgreSQL. Database access: SQLx** (existing SQLx repositories, migrator, and migration history `0001`–`0011` remain). |
| D-3 | **Password hashing: Argon2id** (existing PHC format and parameters preserved). |
| D-4 | **Access tokens: existing custom HS256 JWT** (claims `sub`, `sid`, `role`, `jti`, `iat`, `exp` — where confirmed by source). |
| D-5 | **Sessions, refresh-token rotation, and reuse detection: existing custom implementations** (preserved and hardened). |
| D-6 | **Authorization: existing RBAC implementation** (CUSTOMER/KITCHEN_STAFF/OWNER + relational permissions) — preserved and integrated. |
| D-7 | **Android authentication: existing client contract preserved.** |
| D-8 | **Ktor compatibility: preserve and consolidate existing behavior** (frozen parity source per M1 UD-08). |
| D-9 | **WebSocket authentication: existing WS ticket implementation** preserved. |
| D-10 | **Better Auth RS: not adopted. RustAuth: deferred** (the owner is independently developing a Rust authentication framework based on RustAuth with SeaORM internally — a **separate project** and a possible **future** integration candidate only, §12). **SeaORM: not introduced into Pizzora.** |
| D-11 | **Current task scope: documentation only** (plan + schema revision). Implementation of the hardening workstreams requires a separate owner-approved task. |

**Supersession note:** revisions 1–3 of this plan explored external TypeScript Better Auth (Path A), ratified-custom-auth (Path B), Better Auth RS + SeaORM (revision 2), and RustAuth + SQLx-only adoption (revision 3). All four framings are **superseded** by D-1…D-11; they are retained below and in the schema document only as clearly marked historical/deferred research. The schema document's revision-3 RustAuth target tables are **withdrawn** — the authoritative schema is the existing Pizzora schema (revision 4).

**M4.1–M4.5 closure note (2026-12-04).** M4.1–M4.5 are formally closed as **COMPLETE — OWNER ACCEPTED**. All phase implementation commits, test matrices, documented invariants, owner decisions, and deferred-work notes below remain authoritative and are preserved verbatim. Deferred items (Q-M4.1-a/b, Q-M4.2-a, Q-M4.3-a, Q-M4.5-a–d, Ktor parity backlog, optional rehash-on-login, expired-row cleanup, deeper WS lifecycle, and M4.7–M4.9 work) are **accepted follow-up scope**, not incomplete acceptance gates for M4.1–M4.5. Q-M4.4-a and OD-15 are resolved; Q-M4.5-e was accepted as M4.6.1 last-owner protection (§7.1). M4.6 and later phases are tracked separately; M4.7 is not started by this closure update.

---

## 1. M4.0 — Authentication architecture and implementation audit (completed in this task)

Everything in this section is **verified against repository source at `b51c42e`** (file:line references). The audit found the two implementations (Rust, Ktor) substantially aligned, with the differences listed in §1.4.

### 1.1 Verified Rust implementation inventory

| Component | Verified behavior | Evidence |
|---|---|---|
| JWT issuance | HS256; claims `sub` (user UUID), `sid` (session UUID), `role` (enum as string), `jti` (non-empty), `iat`, `exp`; issuer `pizzora-api` | `rust/crates/pizzora-auth/src/jwt.rs:63-88` |
| JWT validation | HS256; **issuer enforced**; required claims `exp`,`iss`,`sub`; **leeway = 0** (no clock skew tolerance); `validate_exp = true`; `sub`/`sid` parsed as UUIDs; role validated against the enum; `jti` must be non-empty; **no audience claim exists or is validated** (single-issuer design); failures return a generic `INVALID_ACCESS_TOKEN` (no detail leakage) | `jwt.rs:92-135` |
| Password hashing | Argon2id v0x13, **m=65,536 KiB, t=3, p=1, 32-byte hash**, PHC string; **minimum length 8 enforced at hash time** (`WEAK_PASSWORD`); verify rejects non-`argon2id` algorithm strings | `password.rs:11-14,63-95` |
| Password verification | PHC parse (params self-describing), constant-time comparison via the argon2 crate verifier; malformed hash ⇒ verification failure (no panic) | `password.rs:96+` |
| Login | Argon2id verify → session row (`user_sessions`) + refresh token (`refresh_tokens`, family) + HS256 access token | `service.rs:375-503` |
| Refresh lifecycle | SHA-256-hashed tokens; lookup by `token_hash` with **`FOR UPDATE OF rt, us`** inside one transaction (race-safe); **reuse detection**: `rotated_at` or `token_revoked_at` set ⇒ revoke **entire family** + revoke the **session**; expired/revoked-session/inactive/**unverified-email** ⇒ rejected; success ⇒ rotate old row (`rotated_at=NOW()`) and issue a new family token + access token; role re-resolved from `staff`/`roles` at refresh | `service.rs:505-660` (verified) |
| Sessions | `user_sessions` rows with `revoked_at` revocation; `last_seen_at` tracking; index `(user_id, revoked_at)` | `0001_core_schema.sql` |
| Logout | Session revoke (revoked_at) | `service.rs:666` |
| Email verification | `email_verification_tokens` (`token_hash UNIQUE`, `expires_at`, `used_at` one-time consumption); resend creates a new token; refresh **blocked silently while unverified** | `0001` + `service.rs:560-585` |
| Password recovery | `password_reset_tokens` (`token_hash UNIQUE`, `expires_at`, `used_at`); reset revokes sessions | `0001` + `service.rs:687-836` |
| WS tickets | `ws_tickets`: `ticket_hash` **PK (single-use by construction)**, `role_code` CHECK constraint, `session_id` FK, `expires_at`, `consumed_at`; partial index on unconsumed/expired; consumption via `consume_ticket` (hash lookup) | `0001` + `ws_ticket.rs:48-57` |
| RBAC | `PizzoraPrincipal { user_id, session_id, role }`; `AuthorizationService.get_permissions(role) -> BTreeSet<String>` with ephemeral cache; DB-seeded 3 roles / 22 permissions | `rbac.rs:14-31`, V2 seed |
| Owner bootstrap | `bootstrap.rs` (`--bootstrap-owner`, `OWNER_EMAIL`/`OWNER_PASSWORD`) | `bootstrap.rs` |
| Email delivery | **Sealed outbox** command (AES-GCM `outbox_crypto`) consumed by the worker email lane; **diverges from Ktor's synchronous SMTP** — **OD-15 resolved: Rust outbox ratified, Ktor frozen (no cutover)** | `email.rs`, M1 §7.4 |
| Android | Keystore AES-GCM storage (`TokenManager.kt:46,121`), single-flight refresh (`PizzoraApiClient.kt:181-216`), session-transition clearing | M0 §11, M1 §5 |

### 1.2 Verified Ktor implementation inventory (frozen parity source)

`AuthService.kt:40/101/142/183/304/454/472/507` (register/verify/resend/login/refresh/logout/forgot/reset), `JwtTokenProvider.kt` (HS256, same claim family), `PasswordHasher.kt` (**Argon2id v1.3 via BouncyCastle; PHC strings with self-describing m/t/p — parses and verifies any Argon2id PHC hash, including Rust-issued m=65536/t=3/p=1 hashes**), `WsTicketService.kt`, `BootstrapOwner.kt`, synchronous `EmailDeliveryProvider` (`EmailDeliveryProvider.kt:15-79`). Cross-runtime **hash compatibility: VERIFIED at the format level** (both emit/verify Argon2id PHC strings; Ktor parses embedded params).

### 1.3 Gap analysis and verified behavioral differences (M4 hardening targets)

| # | Finding | Class | Where addressed |
|---|---|---|---|
| G-1 | **Email transport divergence**: Rust queues sealed outbox commands (worker delivery); Ktor sends synchronously in-request | Behavioral divergence (M1 C-07) | M4.4 (closed — OD-15 resolved: Rust outbox ratified, Ktor frozen) |
| G-2 | **Cross-runtime token continuity is untested**: a Ktor-issued JWT is *structurally* valid for the Rust verifier (same claims/issuer) and Rust-issued for Ktor, but no test proves session-state agreement (session rows are shared, so revocation is consistent — continuity is expected but unproven) | Verification gap | M4.1/M4.9 tests |
| G-3 | **JWT has no audience claim and leeway=0**: single-issuer design is coherent, but leeway=0 makes verification sensitive to clock skew between the API node(s) and clients | Hardening review item | M4.1 |
| G-4 | **No rehash-on-login**: passwords hashed with older/other Argon2id parameters are verified but never upgraded to current parameters | Hardening opportunity | M4.2 |
| G-5 | **Unverified email silently blocks refresh** (`!email_verified → NotFound`) — documented policy; UX/navigation implication for Android | Policy documentation | M4.4 (verified: login 403; reset does not verify) |
| G-6 | **Email enumeration posture is unverified** (register/resend/forgot response shapes differ between Rust and Ktor in transport but the response bodies were not compared test-wise) | Verification gap | M4.4 (closed — execution-proven) |
| G-7 | **Token cleanup**: expired `refresh_tokens`/verification/reset rows are not purged by any documented job (expiry indexed; retention policy undecided) | Operational gap | M4.3/M4.8 |
| G-8 | **Ktor-created hashes vs Rust-created hashes**: same Argon2id family; Ktor parses embedded PHC params so cross-verification works — but parameter *defaults* between the two implementations must be confirmed identical during M4.2 testing (both observed m=65536/t=3/p=1 class) | Verification gap | M4.2 |
| G-9 | **Rate limiting on auth routes** exists via router middleware (route groups, M0 §4) but per-endpoint auth-specific limits are not documented test-wise | Verification gap | M4.4 (closed — exact limits verified/pinned) |
| G-10 | **WS ticket binding**: tickets carry `session_id` (FK) + `role_code`; connection revocation behavior on session revoke is not documented test-wise | Verification gap | **Closed (M4.7)** — binding, revocation-at-consumption, and bounded live-connection revalidation execution-proven (§7b) |

### 1.4 Authentication flow map (backend + Android)

- **Register**: Android `POST /api/v1/auth/register` → user + `email_verification_tokens` row + email (Ktor: sync SMTP / Rust: outbox) → `MessageResponse`.
- **Verify/Resend**: `POST /api/v1/auth/verify-email|resend-verification` → token consumption (`used_at`) / new token.
- **Login**: `POST /api/v1/auth/login` → Argon2id verify → `user_sessions` + `refresh_tokens` (new family) → `{access_token, refresh_token, expires_in_seconds, user}`.
- **Authenticated requests**: `Authorization: Bearer <access_token>` → JWT verify → `PizzoraPrincipal` → RBAC permission check → handler.
- **Refresh**: `POST /api/v1/auth/refresh` → rotation/family/reuse logic (§1.1) → new token pair.
- **Logout**: `POST /api/v1/auth/logout` → session revoke.
- **Recovery**: `POST /api/v1/auth/forgot-password` → `password_reset_tokens`; `POST /api/v1/auth/reset-password` → password update + session revocation.
- **WebSocket**: `POST /api/v1/auth/ws-ticket` → one-time `ws_tickets` row → `GET /ws/v1/events?ticket=…` upgrade → consumption.
- **Android**: Keystore-encrypted storage; single-flight refresh on 401; session-transition clearing on user scope change.

## 2. M4.1 — JWT and session security (COMPLETE — OWNER ACCEPTED)

**Implemented in this task** (commit on `rust-m4-auth`; all changes test-only — zero production-code changes were required):

### 2.1 Audit results (all VERIFIED at HEAD, file:line evidence)

| Area | Verified behavior |
|---|---|
| Algorithm pinning | `Validation::new(Algorithm::HS256)` restricts verification to HS256; algorithm substitution (HS512-tested) is rejected (`jwt.rs:97`, test-proven) |
| Issuer | Mandatory (`set_issuer` + `set_required_spec_claims`) and enforced; wrong-issuer tokens rejected (existing test) |
| Required claims | `exp`,`iss`,`sub` via `set_required_spec_claims`; **all** claims struct-required via serde (`AccessTokenClaims` has no defaults), so omitting `iat`/`jti`/`sid`/`role` also fails decode — test-proven for all seven |
| Expiration | `validate_exp = true`, **leeway = 0** (VERIFIED `jwt.rs:99-100`); boundary semantics verified by test: validation compares whole seconds, so `exp == now` remains valid until the wall clock ticks past that second and `exp <= now-1s` is always rejected — no additional grace exists beyond the second-granular `exp` |
| Claim types/values | `sub`/`sid` parsed as UUIDs, `role` matched against the enum, `jti` must be non-empty — test-proven with wrong-type and invalid-value cases |
| Error hygiene | All JWT failures collapse to `INVALID_ACCESS_TOKEN`/`INVALID_TOKEN` with fixed messages; **no secret or token content in errors or Debug output** — test-proven |
| Session validation | Every protected request resolves `AuthPrincipal` via: JWT verify → **`is_session_active(user_id, session_id)`** → `SESSION_REVOKED` 401. The query checks existence, **ownership** (`s.user_id = $2`), revocation (`revoked_at IS NULL`), and user activity (`users.is_active`), and **fails closed** on database errors (`AuthError::Db` → 500) — VERIFIED `rbac.rs:110-126`, `extractors.rs:44-66`, `error.rs:185-200` |
| WS parity | `authenticate_ws_parts` applies the identical session-activity check after one-time ticket consumption or bearer verification (VERIFIED `extractors.rs:126-190`; live tests `pg18_realtime_ws` revoked-bearer/revoked-ticket 401s) |
| Middleware coverage | All protected routes use `AuthPrincipal`/`authenticate_ws_parts` (grep-verified across `routes/*.rs`); public auth routes bypass it; login/refresh handlers issue tokens via `create_access_token_at` (VERIFIED call sites `service.rs:487,628`) |
| Signing-key configuration | `JWT_SECRET` env → production **requires** presence, ≥32 chars, not a placeholder (`ConfigError::Missing`/`InvalidValue`); non-production falls back to `DEV_DEFAULT_JWT_SECRET`; stored in `Zeroizing<String>`; Debug impl excludes key material; redaction covered by existing config tests — VERIFIED `pizzora-config/src/lib.rs:148-175,422-447` |

### 2.2 Tests added (11 new tests, `pizzora-auth/src/lib.rs` `jwt_security_matrix` module)

Valid-token round-trip · different-secret signature rejection · **algorithm substitution (HS512) rejection** · malformed tokens (5 shapes) · missing-claim rejection (all 7 claims, one at a time) · invalid claim types/values (7 cases) · expired-token rejection + **zero-leeway boundary documentation** (second-granular semantics observed, not assumed) · **Ktor-claim-shape compatibility** (java-jwt claim set accepted by the Rust strict verifier — cross-issued tokens keep working) · error no-leak (secret + token) · provider Debug no-key-leak · empty-secret provider boundary (config layer owns strength guarding).

### 2.3 Verification results

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets` | 0 warnings |
| `cargo test -p pizzora-auth --lib` | **17 passed / 0 failed / 1 ignored** (was 6/0/1 — +11 M4.1 tests) |
| `cargo test --workspace` (hermetic) | **95 passed / 0 failed / 22 ignored** |
| Live-PG suites (owner-authorized disposable instance `pizzabi-m41-pg`, PG 18.6 @ 127.0.0.1:15436, fresh database) | **22 passed / 0 failed** — incl. `pg18_auth_rbac_profile_and_addresses_matrix` (auth/RBAC/`SESSION_REVOKED`), `pg18_ws_ticket_bearer_auth_single_use_and_revocation`, and the revoked-bearer/revoked-ticket 401 coverage in `pg18_realtime_ws` |

### 2.4 Findings requiring owner decisions (left unimplemented per the gate)

| Decision | Investigation result | Recommendation |
|---|---|---|
| **A. Audience claim** | No `aud` claim exists or is validated; tokens are accepted by issuer+signature+expiry. Cross-service misuse would require possession of the signing secret — the token is already bearer-equivalent across Pizzora services | Keep no-audience (single-service deployment); introduce `aud` only together with the Android contract update if multi-service deployment emerges |
| **B. Clock-skew leeway** | leeway=0 is enforced; boundary semantics verified (second-granular; ≤1s tail validity inherent to the exp format). No legitimate-failure evidence found (Android/Ktor/Rust all issue iat=now with multi-minute TTLs) | Keep leeway=0; revisit only if cross-node clock drift is measured |
| **C. Key rotation** | Single signing key per deployment (`JWT_SECRET`); **no multi-key verification support** in the current verifier — rotated secrets invalidate all outstanding access tokens (max TTL = `access_token_ttl_seconds`, 15 min default), and refresh tokens remain valid (sessions unaffected) | Documented future strategy: versioned keyring + `kid` header (requires verifier change + owner approval); short access-TTL makes rotation low-impact today |
| **D. Role claim vs RBAC** | `PizzoraPrincipal.role` comes from the **token**; permission *sets* are DB-backed per role (300 s ephemeral cache, partial sets included). Role *changes* take effect at next refresh (role re-resolved at refresh — VERIFIED); permission *revocations* are visible to a cold cache immediately and to a warm cache within ≤300 s. Session revocation kills access immediately | Documented as intended behavior; no security defect found. M4.5 completed the deeper RBAC review (§6); policy decisions Q-M4.5-b/c remain open |

### 2.5 Gaps resolved / remaining

- **Resolved by M4.1:** JWT validation matrix fully tested (was untested); algorithm substitution proven rejected; claim-type/value hardening proven; error/Debug leakage proven absent; signing-key guards proven; boundary semantics documented from observation.
- **Remaining (deferred):** G-2 cross-runtime *live* continuity (the claim-shape test covers structure; a captured Kotlin-signed fixture would strengthen it — recommended addition to `tools/golden-vectors/`); G-3 audience decision (owner); leeway policy (owner); key rotation (owner); stale-role refresh semantics (M4.5).

## 3. M4.2 — Password security (COMPLETE — OWNER ACCEPTED)

**Implemented in this task** (commit on `rust-m4-auth`; changes limited to `pizzora-auth` — `password.rs`, `service.rs`, `lib.rs` tests):

### 3.1 Argon2id configuration audit (M4.2.1 — all VERIFIED)

| Item | Verified value |
|---|---|
| Algorithm / version | Argon2id, v0x13, explicitly constructed (`Argon2::new(Algorithm::Argon2id, Version::V0x13, params)`) |
| Memory / iterations / parallelism | 65,536 KiB / 3 / 1 (constants `DEFAULT_ARGON2_MEMORY_KB` etc.) |
| Output length | 32 bytes |
| Encoding | PHC (`$argon2id$v=19$m=65536,t=3,p=1$<salt-b64>$<hash-b64>`, unpadded b64; 32-byte digest verified = 32 raw bytes) |
| Salt | 16 random bytes via `OsRng` (CSPRNG), generated per hash — uniqueness test-proven |
| Minimum length | 8 chars enforced at hash time (`WEAK_PASSWORD`) |
| Ktor parameters | BouncyCastle Argon2id v1.3, same m/t/p class; **password encoding default converter = `PasswordConverter.UTF8`** (VERIFIED from bc-java `Argon2Parameters.Builder`) — identical to Rust's `password.as_bytes()` |

### 3.2 PHC verification hardening (M4.2.2 — resource guard IMPLEMENTED)

**Finding (DoS exposure, Rust):** `PasswordHasher::verify` honored the PHC-embedded parameters without bounds. A hostile stored `password_hash` (requires database write access) declaring e.g. `m=2147483` (2 TiB) or `t=2^31-1` would drive unbounded memory allocation/CPU on **every login attempt** — in Rust an allocation failure aborts the process.

**Fix implemented** (`password.rs`): `verify` now bounds-checks the PHC-embedded parameters **before** any allocation via `phc_params_within_bounds()` — `m ≤ 262,144 KiB` (256 MiB, 4× production), `t ≤ 10`, `p ≤ 8`; unparseable/missing/out-of-bounds values **fail closed** (`false`, no allocation, no panic). Production hashes (m=65,536 ≤ 262,144) verify unchanged (test-proven), and in-bounds upgraded parameters remain verifiable.

**Ktor finding (NOT changed — frozen parity, UD-08):** `PasswordHasher.kt` parses PHC parts manually and passes `m/t/p` to the BC builder; BC's `withMemoryAsKB` ceiling is **16 GiB** and `withIterations` accepts up to `i32::MAX` — a hostile stored hash with `m=16 GiB` (OOM `Error` escapes `runCatching`) or `t=2^31-1` (effectively unbounded CPU) can crash/hang the Ktor API. Same DB row poisons both runtimes. Recommended Ktor fix (deferred to owner/UD-08 consolidation): apply the same bounds (e.g. m ≤ 262,144 KiB, t ≤ 10) in `PasswordHasher.kt` before `derive`.

### 3.3 Rust/Ktor cross-runtime compatibility matrix (M4.2.3)

| Hash generated by | Verified by | Result | Evidence |
|---|---|---|---|
| Rust | Rust | **Success** (correct + wrong password) | `password_security_matrix` tests (round-trip + unique salts) |
| Ktor | Ktor | **Success** | BouncyCastle self-consistency + backend suite (`Phase4AuthRbacTest` et al. exercise login) |
| Ktor | Rust | **Success** (correct + wrong password) | `verifies_all_ktor_generated_argon2id_phc_fixtures` — real Kotlin/BC-generated fixtures from `tools/golden-vectors/ktor_argon2id_fixtures.json` |
| Rust | Ktor | **Success by construction** (VERIFIED at source level: BC's default converter is `PasswordConverter.UTF8` = Rust's `password.as_bytes()`; Ktor parses standard PHC params embedded in Rust-generated hashes) | Source-level verification of both implementations; **a captured Kotlin-execution fixture for a Rust-generated hash is recommended in M4.9** to upgrade this to execution evidence |

### 3.4 Password input handling (M4.2.4 — VERIFIED by tests)

Raw UTF-8 bytes are hashed with **no normalization, trimming, or transformation** on either side (Rust: `password.as_bytes()`; Ktor: BC default UTF-8 converter). Test-proven round-trips: Unicode (`påsswörd`), emoji (🔐), CJK (密码/パスワード), leading/trailing whitespace (significant — different hash), embedded NUL byte, 10 KB password. **No normalization divergence exists between Rust and Ktor** (both UTF-8). Input size: bounded by the API body limit on both stacks; no explicit max password length on either side — an explicit cap (e.g. 1,024 UTF-16 units) is an optional hardening follow-up (no breaking impact: no existing account can have a longer hash input... passwords are never stored, only hashes; policy change affects new logins only for >cap inputs). Owner decision not required for a non-breaking cap; recorded as optional.

### 3.5 Password policy consistency (M4.2.5 — VERIFIED)

| Flow | Rust | Ktor |
|---|---|---|
| Registration | min 8 (`WEAK_PASSWORD` via `hash`) | min 8 (`validatePassword`, `WEAK_PASSWORD`) |
| Login | no length check (verify only) | no length check |
| Reset | no length check at reset flow; hash enforces min 8 | same pattern |
| Complexity rules | none | none |

**Consistent.** No policy change made or proposed.

### 3.6 Timing and error behavior (M4.2.6 — VERIFIED + FIXED)

**Finding (timing enumeration, Rust):** login for an **unknown** email returned `INVALID_CREDENTIALS` immediately without any Argon2id work, while a known email cost a full ~50-100 ms verification — a measurable enumeration side-channel. **Fix implemented** (`service.rs`): the unknown-account branch now performs one full Argon2id verification against a fixed dummy hash (`dummy_argon2id_hash()`, generated once at first use with the production parameters from the same `PasswordHasher`) before returning the identical error body. Both paths now cost one Argon2id verification. Test-proven: the dummy hash matches production parameters and verifies/rejects correctly.

Ktor has the **same gap** (unknown email → immediate throw, `AuthService.kt:226-228`) — **NOT changed** (frozen parity); recorded for the Ktor consolidation backlog.

Other verified behaviors: hashes/PHC/tokens never appear in error bodies or logs (error hygiene tests); malformed stored hashes fail safely to `false`; both verifiers reject before any allocation on malformed input (parse errors).

### 3.7 Rehash-on-login (M4.2.7 — investigated, DEFERRED with technical recommendation)

Investigation result: the design is feasible and safe — the PHC string self-describes its parameters (`PasswordHash::params` is parseable in Rust; Ktor parses PHC parts manually), so both runtimes can detect "hash params ≠ current params" at login. Recommended design (for a future owner-approved task):

1. At login, after successful verification: parse the PHC `m/t/p`; if they differ from the current production parameters, re-hash with the current `PasswordHasher` and update `users.password_hash` using an **optimistic guarded update** (`UPDATE users SET password_hash = $new WHERE id = $id AND password_hash = $old`) so a concurrent password change is never overwritten (a zero-row update simply skips the re-hash).
2. No client or Ktor behavior change; old-format hashes remain verifiable during the transition (both verifiers parse PHC params).
3. Add lifecycle tests: concurrent login + password change; upgrade-on-login; post-upgrade login.

**Deferred because** the task's strict conditions (full lifecycle proof incl. concurrent-write testing) exceed what a hardening pass should carry, and no current parameter change is pending — the trigger condition (a ratified parameter upgrade) does not exist yet. No hashes were modified.

### 3.8 Password change/reset compatibility (M4.2.8 — VERIFIED)

Registration hashes correctly (min 8 enforced); login verifies; reset and change flows store fresh full PHC hashes through the same `PasswordHasher` (verified: `service.rs` reset path calls `password_hasher.hash`); old-password verification precedes password changes (change-password flow); session/revocation behavior on reset verified in M4.1 (sessions revoked on password reset) and unchanged. Live regression suites green (§3.9).

### 3.9 Verification results

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets` | 0 warnings |
| `cargo test -p pizzora-auth --lib` | **25 passed / 0 failed / 1 ignored** (was 17/0/1 — +8 M4.2 tests) |
| `cargo test --workspace` (hermetic) | **103 passed / 0 failed / 22 ignored** |
| Live-PG suites (owner-authorized disposable instance) | **22 passed / 0 failed** (full ignored matrix, fresh database) |

## 4. M4.3 — Refresh-token lifecycle (COMPLETE — OWNER ACCEPTED)

**Implemented in this task** (commit on `rust-m4-auth`; changes limited to `pizzora-api/tests/pg18_http_contracts.rs` — 3 live-PG integration tests — plus this documentation; **zero production code changes**: the existing implementation passed the full audit).

### 4.1 Token generation and storage (M4.3.1 — all VERIFIED)

| Item | Verified value |
|---|---|
| Generation | `CryptoTokens::generate_opaque_token(32)` — 32 bytes from `OsRng` (OS CSPRNG), base64url-no-pad → 43-char token, ~256 bits entropy (helper enforces ≥16 bytes) |
| Persistence | Only `sha256_hex(token)` (SHA-256 hex digest) stored in `refresh_tokens.token_hash` (unique index); the raw token is **never** persisted |
| Hash choice | SHA-256 is appropriate for high-entropy random tokens (256-bit preimage space; a slow KDF adds cost without security benefit); deterministic for indexed lookup |
| Comparison | Lookup by digest equality in SQL (unique index); `constant_time_eq` (subtle) available in `CryptoTokens` |
| Logging / errors | Refresh warn-events log `family_id`/`session_id`/`user_id` only — never token or hash material; error bodies never contain token material; raw token returned exactly once in the response (by contract) |
| Uniqueness | 256-bit OsRng → collision negligible; rotation always issues a distinct token (test-asserted per generation) |

### 4.2 Rotation correctness (M4.3.2 — VERIFIED by source audit + execution)

Single transaction per refresh (`service.rs::refresh`): `BEGIN` → lookup by hash with **`FOR UPDATE OF rt, us`** (locks the token row and its session row) → branch evaluation in fixed order — not-found → **reuse** (`rotated_at IS NOT NULL OR revoked_at IS NOT NULL`) → session-revoked/inactive/unverified-email (NotFound) → expired → success — → success path: `UPDATE refresh_tokens SET rotated_at = NOW()` → new OsRng token generated → SHA-256 persisted with the **same `family_id` + `session_id`** → new access JWT minted **inside** the transaction → `COMMIT` → response built from committed data. Any `?`-propagated failure (including JWT minting) rolls the transaction back, leaving the old token valid. No partial rotation can survive; no response precedes the commit.

### 4.3 Reuse detection (M4.3.3 — VERIFIED + execution-proven)

| Failure category | Client-visible result | Server action (all inside the same committed transaction) |
|---|---|---|
| Unknown token | 401 `INVALID_REFRESH_TOKEN` | none (no user/session existence disclosure) |
| Malformed / empty token | 401 `INVALID_REFRESH_TOKEN` | none |
| Rotated (any generation) | 401 `REFRESH_TOKEN_REUSED` | **family revoked** (`COALESCE` idempotent) + **session revoked**, committed before the 401 |
| Revoked token | 401 `REFRESH_TOKEN_REUSED` | same (re-entering the branch is idempotent) |
| Expired token | 401 `REFRESH_TOKEN_EXPIRED` | none |
| Session revoked / user inactive / email unverified | 401 `INVALID_REFRESH_TOKEN` (NotFound path — no distinction leaked) | none |
| Token from another user/session/family | Bearer semantics: possession authorizes use; the presented token rotates only within its own family+session. Stealing another family's token cannot revoke or affect any other family. 256-bit entropy makes guessing infeasible | scoped strictly to the presented token's family/session |

Future access-token authentication fails through the server-side session-activity check (M4.1 extractor). **Test-proven**: first-generation reuse after three rotations revoked the entire family (all four generations then 401 `REFRESH_TOKEN_REUSED`) and every issued access token was rejected.

### 4.4 Family integrity (M4.3.4 — VERIFIED)

`family_id` is a server-generated UUID copied from the parent row at rotation; `RefreshTokenRequest` exposes only `refresh_token` (family identifiers cannot be client-controlled). Family revocation is one `UPDATE ... WHERE family_id = $1` — applies to all members regardless of generation, idempotent via `COALESCE`. A token can never move between families.

### 4.5 Concurrency and race conditions (M4.3.5 — VERIFIED with real concurrent execution on live PG 18.6)

- `FOR UPDATE OF rt, us` serializes concurrent refreshes at the database level (works across app instances, not just processes). Blocked readers re-evaluate the committed row (READ COMMITTED) and see `rotated_at` set → reuse branch. **Live test: 4 simultaneous presentations of one active token → exactly 1 × 200 + 3 × 401 `REFRESH_TOKEN_REUSED`, zero double issuance, and the family (including the winner's fresh descendant) fully revoked afterwards — the conservative intended behavior for a same-token race.**
- Lock ordering is fixed by the initial `SELECT ... FOR UPDATE` (token row then session row); no deadlock observed; `COALESCE` makes overlapping revocations idempotent.
- **Independent families execute concurrently without interference** (execution-proven): three users refreshing concurrently (distinct families) all succeed; a subsequent reuse-revocation in user 0's family killed only user 0's chain — users 1 and 2 refreshed their new tokens successfully and user 0's descendant was dead. No cross-family or cross-session effect exists.
- **No blind retries added.** Non-retryable failures (serialization surprises) are not observed; connection failures propagate as `AuthError::Db` → 500 while the transaction rolls back atomically. Retry-safety follows from rollback semantics: a failed rotation leaves the old token valid, so a client retry with the same token is safe and cannot duplicate issuance.

### 4.6 Transaction atomicity (M4.3.6 — VERIFIED + failure-injection execution-proven)

Old-token consumption, new-token insertion, family/session revocation, and (on reuse) revocation are all inside one transaction; commit is the single atomic point; the HTTP response is built only after commit. **Failure injection (execution-proven on live PG):** with a `lock_timeout = 300ms` scoped to the per-test database and a separate connection holding the token row, the rotation attempt failed as 5xx with the transaction rolled back — the **old token remained valid and refreshed successfully exactly once** after the blocker released (no partial rotation, no duplicate issuance). **Ambiguous-outcome analysis (documented, not a defect):** if the connection drops during commit, either the rollback landed (old token still valid → safe retry) or the commit landed (old token consumed, new token issued but never delivered → next retry hits the reuse branch → family revoked → forced re-login). Both outcomes are fail-closed; **exactly-once token delivery is not claimed** — the response-lost-after-commit window is inherent and ends in a safe forced re-login, never in two valid descendants or a silently valid orphan.

### 4.7 Expiration, retention, and cleanup (M4.3.7 — VERIFIED; cleanup job DEFERRED to owner decision, G-7)

- Expired tokens → 401 `REFRESH_TOKEN_EXPIRED` (execution-proven with SQL-forced expiry); expired *families* behave per-token (each member fails individually; no cross-family effect).
- **Rotated/revoked rows are retained indefinitely — by necessity**: deleting a rotated token would silently degrade reuse detection from `REFRESH_TOKEN_REUSED` (family revocation) to not-found (no revocation), defeating stolen-token-chain detection. Retention is therefore a security feature, not an accident.
- Growth analysis: ~1 row per refresh per session; bounded operationally by session TTL today; expiry indexes exist (schema doc §3.2). **No cleanup job was implemented and no records were deleted** (out of scope without owner approval). Candidate safe policy documented for the owner: delete only rows where `expires_at < now − retention` AND `revoked_at IS NOT NULL OR rotated_at IS NOT NULL` (consumed tokens whose entire family is dead cannot be replayed usefully — their reuse would only re-confirm an already-revoked family; but the retention window must exceed the maximum session lifetime to keep the reuse-detection evidence). Requires no schema change (indexes exist); scheduling and rollback are operational concerns (idempotent DELETE by predicate; recoverable because revocation evidence only becomes irrelevant once every descendant is expired).

### 4.8 Rust/Ktor compatibility matrix (M4.3.8 — VERIFIED)

Both implementations audited line-by-line (`service.rs::refresh` vs `AuthService.kt::refresh`): identical SQL contract — same `refresh_tokens`/`user_sessions` tables, same SHA-256-hex lookup **of the trimmed token** (`token.trim()` on both sides), same `FOR UPDATE OF rt, us`, same branch order, same `COALESCE`-based family+session revocation, identical error codes (`INVALID_REFRESH_TOKEN` / `REFRESH_TOKEN_EXPIRED` / `REFRESH_TOKEN_REUSED`; Ktor `AuthService.kt:447-449`).

| Operation | Rust | Ktor | Cross-runtime |
|---|---|---|---|
| Token issuance (login) | Verified (live tests) | Verified (source; exercised by Ktor backend suite) | Same table + same hash construction → tokens interchangeable |
| Refresh / rotation | Verified (live tests) | Verified (source) | Same SQL; a Rust-issued token can be refreshed by Ktor and vice versa (shared-DB, shared-hash contract) |
| Reuse detection | Execution-proven | Verified (source, same branch condition) | Identical semantics |
| Family revocation | Execution-proven | Verified (source) | Identical semantics |
| Session revocation | Execution-proven | Verified (source) | Identical semantics |
| Expiration | Execution-proven | Verified (source) | Identical codes |

Cross-runtime verification is **execution-based over shared PostgreSQL state** (Ktor is frozen — no Ktor code or test infrastructure was changed): a live test replays the Ktor refresh SQL contract verbatim (lookup `SELECT ... FOR UPDATE OF rt, us`, `rotated_at` update, the exact 5-column `INSERT INTO refresh_tokens (id, session_id, family_id, token_hash, expires_at)` from `AuthService.kt:267`, and the `COALESCE` family/session revocations) against rows written by the Rust runtime, then drives the real Rust HTTP server with the Ktor-written token (200, genuine rotation) and verifies a Ktor-executed session revocation is enforced by Rust access-token validation (401). Bidirectional row compatibility and revocation semantics are therefore demonstrated by execution on both sides' SQL; a full Ktor-process fixture remains an M4.9 item.

### 4.9 Android compatibility (M4.3.9 — VERIFIED, no client change required)

`TokenManager.kt` / `PizzoraApiClient.kt`: Keystore-backed secure storage (M4 baseline); single-flight refresh via `refreshMutex` (concurrent 401s wait and reuse the refreshed token); dedicated `refreshClient` without the auth plugin prevents recursive refresh; user-id consistency check after refresh; refresh-path excluded from the 401 interceptor (no infinite refresh loops); failed refresh → cleared credentials → expected signed-out state. Server response shapes unchanged in this task → **Android contract preserved; no adjustment needed.**

### 4.10 Error handling and observability (M4.3.10 — VERIFIED)

Invalid tokens return the generic `INVALID_REFRESH_TOKEN` without disclosing user/session/family existence; token and hash material never appear in logs (reuse events log only structured `family_id`/`session_id`/`user_id`); database failures surface as 500 (internally distinct from 401 credential failures, client-safe); reuse detection is observable through the existing structured `warn!` event — no new observability dependency introduced.

### 4.11 Test results

| Suite | Result |
|---|---|
| `cargo fmt --all -- --check` / `cargo clippy --workspace --all-targets` | exit 0 / 0 warnings |
| Hermetic `cargo test --workspace` | **103 passed / 0 failed / 28 ignored** (+6 new M4.3 live tests) |
| Live-PG matrix (disposable PG 18.6, `--ignored --test-threads=1`) | **28 passed / 0 failed** (full regression incl. M0–M4.2 suites) |
| New `pg18_refresh_rotation_reuse_and_family_revocation_lifecycle` | 3-generation rotation; gen-0 reuse ⇒ all 4 generations 401 `REFRESH_TOKEN_REUSED`; every access token rejected via session check |
| New `pg18_refresh_rejects_unknown_malformed_empty_and_expired_tokens` | exact-code matrix (`INVALID_REFRESH_TOKEN` ×3, `REFRESH_TOKEN_EXPIRED`) |
| New `pg18_refresh_concurrent_same_token_single_winner_then_family_revocation` | 4 concurrent same-token refreshes: exactly 1 × 200, 3 × 401 `REFRESH_TOKEN_REUSED`, deterministic, family + session dead afterwards |
| New `pg18_refresh_concurrent_independent_families_isolate_from_each_other` | 3 users × concurrent refresh: all succeed; a reuse-revocation in one family leaves the other two families fully operational |
| New `pg18_refresh_failed_rotation_rolls_back_and_preserves_old_token` | lock-timeout failure injection: 5xx, rollback, old token still valid, retry rotates exactly once |
| New `pg18_refresh_ktor_sql_contract_consumes_rust_issued_tokens` | Ktor SQL contract replayed verbatim on Rust-issued rows; Rust HTTP consumes the Ktor-written token (200); Ktor-executed session revocation enforced by Rust validation (401) |

## 5. M4.4 — Account recovery and verification (COMPLETE — OWNER ACCEPTED; no production behavior change)

**Owner acceptance:** M4.4 is accepted. OD-15 resolved (Rust sealed outbox ratified; no Ktor cutover) and Q-M4.4-a resolved (keep multiple active verification/reset tokens, bounded by TTL + rate limits).

**Implemented in this task** (commit on `rust-m4-auth`; changes limited to `pizzora-api/tests/pg18_http_contracts.rs` — 3 live-PG integration tests — plus a pinned-invariant unit assertion and an explanatory comment in `pizzora-api/src/rate_limit.rs`/`unit_tests.rs`; **zero production behavior changes**: the existing implementation passed the full audit). Ktor remains frozen; its source was audited for parity only.

### 5.1 Token generation, storage and expiry (M4.4.1 — all VERIFIED)

| Item | Verified value |
|---|---|
| Generation | `CryptoTokens::generate_opaque_token(32)` — 32 bytes from `OsRng`, base64url-no-pad (~256 bits); same helper as refresh tokens |
| Persistence | Only `sha256_hex(token)` in `email_verification_tokens.token_hash` / `password_reset_tokens.token_hash` (unique); the raw token exists only in the sealed email payload and the worker's SMTP message |
| Expiry | Verification **24 h** (`service.rs:157,323`; Ktor `AuthService.kt:54,146`); reset **15 min** (`service.rs:727`; Ktor `:476`) — identical |
| Consumption | `used_at IS NULL AND expires_at > NOW()` conditional `UPDATE ... RETURNING user_id` — the single atomic gate on both runtimes (`service.rs:264-271,809-816`; Ktor `AuthService.kt:112,520`) |
| Multiple outstanding tokens | A new resend/forgot does **not** invalidate earlier tokens — identical on both runtimes. Accepted invariant: bounded by the short TTLs and the per-IP limits in §5.5; an optional single-active-token policy would be a behavior change (Q-M4.4-a) |
| Email content | Plain text, single-use token, **no URL** ("Use this ... token in the PIZZORA app"); Rust and Ktor templates are textually identical; the raw token is sealed in the outbox payload (not logged, not persisted in clear) |

### 5.2 Verification flow (M4.4.2 — VERIFIED + execution-proven)

Register (Rust `service.rs:135-247`): user + verification token + sealed outbox event committed in **one transaction**; duplicate email → 409 `EMAIL_ALREADY_EXISTS` (inherent registration-enumeration trade-off, accepted; same on Ktor). Verify (`service.rs:250-296`): atomic conditional consume → `email_verified_at = COALESCE(email_verified_at, NOW())` → commit; all failures return the single generic `400 INVALID_OR_EXPIRED_TOKEN`. Resend (`service.rs:301-386`): generic 202 body in every case; queues exactly one email only for an existing, active, unverified account, and commits no outbox row otherwise.

**Execution evidence (`pg18_email_verification_consume_once_lifecycle_and_enumeration_parity`, live PG 18.6):**
- 4 concurrent presentations of one token → exactly **1 × 200 + 3 × 400 `INVALID_OR_EXPIRED_TOKEN`** (no double verification).
- Replay after success → 400 generic; unknown token → same; SQL-forced expiry → same (no distinction).
- Resend for known-unverified → 202, one outbox row; unknown email → 202, **identical body**, zero outbox rows; already-verified → 202, **identical body**, zero outbox rows.
- Login before verification → **403 `EMAIL_NOT_VERIFIED`** (deliberate distinct code; credentials were valid).
- Ktor parity: same predicate, same `COALESCE` update, same generic code/message (source audit).

### 5.3 Password reset flow (M4.4.3 — VERIFIED + execution-proven)

Forgot (`service.rs:709-789`): generic 202 body for known/unknown/inactive accounts; a token (15 min) + sealed outbox event are inserted atomically only when an active account matches. Reset (`service.rs:793-857`): atomic conditional consume → Argon2id hash update → **revoke ALL `user_sessions` and their `refresh_tokens`** → commit. Reset **never sets `email_verified_at`**, so recovery cannot bypass the verification gate.

**Execution evidence (`pg18_password_reset_one_time_concurrent_and_revokes_sessions_without_verifying`, live PG 18.6):**
- Forgot for known vs unknown → same status, byte-identical body.
- 3 concurrent presentations of one reset token → exactly **1 × 200 + 2 × 400**; all attempts used the same new password, proving the winner's update is deterministic.
- Old password → 401; new password → 200.
- Pre-reset access token → 401 (session revoked); pre-reset refresh token → 401 `REFRESH_TOKEN_REUSED` (family/session revoked).
- Reset on an unverified account → 200, but login still → **403 `EMAIL_NOT_VERIFIED`** (verification not granted by recovery).
- Ktor parity: identical consume predicate, hash update, session+refresh revocation, and no verification side-effect (`AuthService.kt:507-566`; source audit).

### 5.4 Enumeration protection (M4.4.4 — VERIFIED + execution-proven)

| Surface | Behavior | Evidence |
|---|---|---|
| resend-verification | 202 + identical generic body for known-unverified, unknown, already-verified; outbox row only for known-unverified | Live test (outbox counts + body equality) |
| forgot-password | 202 + identical generic body for known/unknown/inactive; outbox row only for active accounts | Live test (body equality) |
| verify/reset invalid tokens | Single `400 INVALID_OR_EXPIRED_TOKEN` for unknown/expired/used — no oracle | Live tests |
| login | Unknown email → 401 generic + dummy Argon2 verify (M4.2); unverified existing account → 403 `EMAIL_NOT_VERIFIED` (only after a correct password) | M4.2/M4.4 tests |
| register | 409 `EMAIL_ALREADY_EXISTS` for an existing email — inherent to registration; accepted trade-off, identical on both runtimes | Source audit |

### 5.5 Rate limiting (M4.4.5 / G-9 — VERIFIED, already implemented; no behavior change)

The audit found the concern was **already addressed**; the earlier gap was documentation/test coverage, not missing protection. Two complementary tiers exist on both runtimes:

| Route | Route-level per-IP limit (Rust `routes/auth.rs::enforce_ip_rate_limit`; Ktor `AuthRoutes.kt`) | Group limiter |
|---|---|---|
| register | **15/min** | excluded (avoid double-charging) |
| login | **20/min** | excluded |
| resend-verification | **10/min** | excluded |
| forgot-password | **10/min** | excluded |
| verify-email | — | **15/min** (`auth_verify_per_minute`) |
| reset-password | — | **10/min** |
| refresh | — | **30/min** |

Ktor has the identical four route limits (`AuthRoutes.kt:32/46/55/69`) and the same exclusion rationale; the group limiter is Redis-backed when available with a bounded in-memory fallback. Rejections are `429` + `RATE_LIMITED` + `retry_after_seconds`.

**Execution evidence (`pg18_rate_limiting_enforced_on_credential_and_email_routes`, live PG 18.6, rate limiting enabled):** resend 10 × 202 then 429; forgot 10 × 202 then 429; register 15 × 201 then 429; login (accounting for the bootstrap login) 19 × 401 then 429 `RATE_LIMITED`. The unit test now pins the exclusion invariant with its rationale so a future change cannot silently double-charge or drop the limits.

### 5.6 Rust/Ktor delivery divergence (M4.4.6 — OD-15 RESOLVED: Rust sealed outbox ratified)

| Aspect | Rust | Ktor (frozen) |
|---|---|---|
| Delivery | Sealed outbox event inserted **in the same tx** as the token; worker delivers asynchronously | Synchronous SMTP **after** the state commit, in-request |
| Failure semantics | 202 regardless; worker retries with backoff, dead-letters after max attempts; at-least-once | SMTP failure surfaces to the caller after the token was committed (retry creates another token) |
| Latency | Asynchronous (worker poll interval) | Inline |
| Content | Identical plain-text templates | Identical |
| Decision | **OD-15 resolved by the owner: the Rust sealed-outbox delivery is ratified.** Ktor's synchronous path remains the frozen compatibility behavior and is not changed (no Ktor cutover) | Accepted |

### 5.7 Outbox reliability (M4.4.7 — source-verified)

Claim uses `FOR UPDATE SKIP LOCKED` (`pizzora-db/src/outbox.rs:106,135,166`); lease is clamped **1–300 s** (`pizzora-workers/src/dispatcher.rs:64`); attempts are capped (`max_attempts.max(1)`); failures back off exponentially and terminal failures move to `DEAD_LETTER`; payloads are sealed with the outbox encryption key; the SMTP `Message-ID` is derived from the outbox event id (stable delivery identity). Token + event are committed atomically, so an email cannot be queued without its token or vice versa.

### 5.8 Account-state consistency (M4.4.8 — VERIFIED)

Verification consumes the token and sets `email_verified_at` in one transaction; reset consumes the token, changes the password, and revokes sessions/refresh tokens in one transaction; registration creates user + token + outbox atomically. Under concurrency exactly one request wins (execution-proven); losers see the generic error and no partial state. Reset leaves `email_verified_at` untouched; verification never creates a session or token. No cross-account effect exists (token rows are per-user; revocation is scoped by `user_id`).

### 5.9 Android compatibility (M4.4.9 — VERIFIED, no client change)

`AuthRepository`/`AuthViewModel` surface the server's `apiErr.message` generically and do not retry recovery calls; endpoint paths, request/response shapes, and status codes are unchanged (202/400/403/429 were already handled as generic failures). Emails carry a token to paste into the app, not a deep link, so no Android link handling is involved. **No client adjustment required.**

### 5.10 Findings identified, not fixed (owner decisions / deferred)

| Finding | Status |
|---|---|
| Multiple active verification/reset tokens per account (no invalidation on resend/forgot) | Documented invariant; parity on both runtimes; bounded by TTL + rate limits. Optional single-active-token policy = Q-M4.4-a |
| Forgot response says "reset link" although the email contains a token (no URL) | Cosmetic; identical text on both runtimes; not changed to avoid a user-visible string change |
| Register discloses existing emails (409) | Inherent registration trade-off; identical on both runtimes; accepted |
| Resend/forgot timing delta vs unknown email | Small (DB writes only, no Argon2); not equalized; accepted |
| Expired verification/reset token cleanup | Deferred with G-7 (same retention reasoning as refresh tokens) |
| Ktor Argon2id PHC-bound issue | Out of scope (M4.2 record); unchanged — status only |
| OD-15 email transport | **RESOLVED — Rust sealed outbox ratified by the owner; no Ktor cutover (§5.6)** |

### 5.11 Test results

| Suite | Result |
|---|---|
| `cargo fmt --all -- --check` / `cargo clippy --workspace --all-targets` | exit 0 / 0 warnings |
| Hermetic `cargo test --workspace` | **103 passed / 0 failed / 31 ignored** (+3 new M4.4 live tests) |
| Live-PG matrix (disposable PG 18.6, `--ignored --test-threads=1`) | **31 passed / 0 failed** (full regression incl. M0–M4.3 suites) |
| New `pg18_email_verification_consume_once_lifecycle_and_enumeration_parity` | 4-way concurrent consume (1 winner), replay/unknown/expired matrix, resend enumeration + outbox-count parity |
| New `pg18_password_reset_one_time_concurrent_and_revokes_sessions_without_verifying` | 3-way concurrent consume (1 winner), old/new password, access+refresh revocation, reset-stays-unverified |
| New `pg18_rate_limiting_enforced_on_credential_and_email_routes` | exact 15/20/10/10 thresholds + 429 `RATE_LIMITED` on all four routes |

## 6. M4.5 — Authorization and RBAC (COMPLETE — OWNER ACCEPTED; no production behavior change)

**Scope and result.** Full audit of the existing custom RBAC and authorization path plus three new live-PG security matrices (privilege escalation/staff lifecycle, cross-user IDOR, role/permission staleness and revocation). No production authorization defect requiring a code change was found; **no production source, schema, migration, Ktor, or Android change was made**. The work pins the current model and records the remaining policy decisions for the owner. Ktor remains frozen; its authorization code was audited for parity only.

### 6.1 Enforcement model (VERIFIED)

| Layer | Behavior | Source |
|---|---|---|
| Roles | `CUSTOMER`, `KITCHEN_STAFF`, `OWNER`; **22 permissions**; no role inheritance; seeded in `0002_seed_rbac_and_settings.sql` | `0002` seed |
| Role grants | `OWNER` receives every permission via `CROSS JOIN`; `KITCHEN_STAFF` = `kds:read`, `kds:update_status`, `kds:prioritize`, `notifications:read_own`; `CUSTOMER` = `profile:manage`, `cart:manage`, `checkout:create`, `orders:read_own`, `orders:cancel_own`, `payments:retry_own`, `notifications:read_own` | `0002` seed |
| Principal | `PizzoraPrincipal { user_id, session_id, role }`; `role` is the **JWT claim**. HS256 signature, issuer, expiry and strict role parse are checked first; an unknown role string → `401 INVALID_ACCESS_TOKEN` | `extractors.rs`, `pizzora-auth` |
| Session state | Every authenticated request performs a DB check: session `revoked_at IS NULL` **and** `users.is_active = TRUE`; otherwise `401 SESSION_REVOKED` (fail-closed) | `rbac.rs:110-129` |
| Permission check | DB permissions per role; Redis/in-memory cache key `rbac:perms:{role}` with **300 s TTL**; only non-empty sets are cached; unknown role → empty set → `403 MISSING_PERMISSION`; DB errors propagate (fail-closed) | `rbac.rs:31-108` |
| Route enforcement | Every protected HTTP route uses the `AuthPrincipal` extractor; handlers call `require_permission` (71 call sites across 20 distinct permission codes) or enforce ownership by `principal.user_id` | `router.rs`, `routes/*` |
| Role source at login/refresh | Login reads the role from the DB. Refresh **re-reads the role** from `staff`/`roles` and mints a new token with the current DB role | `pizzora-auth/src/service.rs` |
| Access-token staleness | An access token keeps its role claim until expiry (default **900 s**, `JWT_ACCESS_TTL_SECONDS`); role changes therefore heal at the next refresh, not instantly | `AuthConfig`, §6.5 |
| Staff administration | `owner:staff_manage` only; create/update whitelist role to `KITCHEN_STAFF`/`OWNER` (`INVALID_STAFF_ROLE`); target must be a staff row (`STAFF_NOT_FOUND`); deactivation sets `users.is_active = FALSE` and revokes all sessions + refresh tokens; every change is audit-logged | `users.rs` (DB + routes) |
| Owner bootstrap | CLI-only (`--bootstrap-owner`, `OWNER_EMAIL`/`OWNER_PASSWORD`); no HTTP bootstrap route | `bootstrap.rs` |

### 6.2 Route authorization inventory

There are **82 route entries** in `router.rs` (some entries carry multiple methods). The protected surface is grouped as follows:

| Surface | Authorization | Notes |
|---|---|---|
| **Public (no JWT)** | Health live/ready, `/api/v1/openapi.json`, `/metrics`, auth register/verify/resend/login/refresh/forgot/reset, config public, delivery-zone check, slots, catalog categories/menu, Razorpay webhook | Webhook is HMAC-authenticated; auth routes are rate-limited (§5.5); `/metrics` is an owner decision (§6.8) |
| **Customer self-service** | `AuthPrincipal` + ownership scoping | `/me` and `/me/addresses` filter by `principal.user_id`; cart `cart:manage`; checkout `checkout:create`; orders list/get/reorder `orders:read_own`; cancel `orders:cancel_own`; payment read `orders:read_own`; retry/fail/verify `payments:retry_own`; notifications filter by `user_id` |
| **KDS** | `kds:read`; `kds:update_status` (ack/start-prep/ready/dispatch/complete); `kds:prioritize` | Staff/owner only via role permissions |
| **Owner** | `owner:dashboard`, `owner:staff_manage`, `owner:catalog_manage`, `owner:inventory_manage`, `owner:recipes_manage`, `owner:zones_slots_manage`, `owner:coupons_manage`, `owner:orders_manage`, `owner:refund_execute`, `owner:reports_read`, `owner:audit_read`, `owner:settings_manage` | All owner routes also require a valid session |
| **WebSocket** | One-time `ws_ticket` bound to user/session/role; connection rechecks session active; `authorized_rooms` limits subscriptions to the user's room, KDS for staff, owner dashboard for owner | Replay filters `outbox_events` by room intersection and skips internal worker commands; deeper WS lifecycle tests are M4.7 |

**Ownership-scoped exceptions.** `/me`, `/me/addresses`, and `/notifications*` are authorized by `principal.user_id` scoping rather than by calling `require_permission` with the seeded `profile:manage`/`notifications:read_own` codes. This is deliberate: all three roles use `/me`, while `profile:manage` is granted only to `CUSTOMER`; adding a permission check there would break staff/owner profile access without improving isolation. Cross-user access is blocked at the query level (`WHERE ... AND user_id = $n`), verified by the IDOR matrix.

### 6.3 Privilege boundaries and staff lifecycle (execution-proven)

- A `CUSTOMER` and a `KITCHEN_STAFF` are both denied owner staff/dashboard endpoints (`403 MISSING_PERMISSION`), and both are denied staff creation and staff updates. A customer is denied KDS tickets; a KDS token is allowed on KDS tickets but denied owner endpoints.
- Staff creation/update rejects `CUSTOMER` as a role (`400 INVALID_STAFF_ROLE`); an unknown role string is rejected at deserialization (`400 MALFORMED_REQUEST`). Updating a non-staff user returns `404 STAFF_NOT_FOUND`.
- API deactivation revokes access and refresh immediately: the old access token returns `401 SESSION_REVOKED` and the revoked refresh token returns `401 REFRESH_TOKEN_REUSED` (the revoked row is classified by reuse detection; the security outcome is a 401 either way — see §6.8).
- Profile mass assignment is blocked: `PATCH /me` accepts only `full_name` and `phone`; injected `role`, `is_active`, `email_verified`, and `email` fields are ignored. The DB email, active flag, and `CUSTOMER` role are unchanged, and the customer still cannot reach owner endpoints.

### 6.4 Cross-user access / IDOR (execution-proven)

| Resource | Control | Cross-user result |
|---|---|---|
| Order read | `get_order_detail` customer ownership check (staff/owner bypass by design) | `403 FORBIDDEN`; order unchanged |
| Order cancel | `cancel_order` customer ownership check before the state machine | `403 FORBIDDEN`; status remains `PLACED` |
| Order reorder | `reorder` customer ownership check | `403 FORBIDDEN`; attacker cart remains empty |
| Payment read | customer ownership check (staff/owner operational read by design) | `403 FORBIDDEN` |
| Payment retry/fail | strict `order.customer_id == actor` equality (no staff bypass) | `403 FORBIDDEN`; payment stays `UNPAID`, attempt count unchanged |
| Payment verify | valid-signature path resolves the attempt, then binds `actor_customer_id` to the order | `403 FORBIDDEN`; no `payment_events` row created |
| Address update/delete | `WHERE id = $1 AND user_id = $2` | `404 ADDRESS_NOT_FOUND`; owner's address survives |
| Notification read | `WHERE id = $1 AND user_id = $2` | `404 NOTIFICATION_NOT_FOUND`; `is_read` stays false |
| Order list | `WHERE customer_id = $1` | Other customers' orders never appear |

### 6.5 Role and permission staleness (VERIFIED and pinned)

| Change | Effective when | Bound |
|---|---|---|
| Role change in the DB (e.g. `KITCHEN_STAFF` → `CUSTOMER`) | Existing access token keeps the old role claim; **refresh re-reads the DB role** and the next token carries the new role | Access TTL ≤ **900 s** |
| Role change + refresh | New token reflects the DB role immediately; the downgraded token is denied (`403 MISSING_PERMISSION`) | Immediate at refresh |
| Permission grant/revocation in `role_permissions` | A **cold** instance reads the DB on first use and fails closed / allows accordingly. A **warm** instance keeps its cached set (including partial sets) until the cache TTL expires | ≤ **300 s** per instance |
| Session revocation (logout, password reset, staff deactivation) | DB session-active check on every request | **Immediate** |
| Unknown role claim | Rejected before authorization | **Immediate** (`401 INVALID_ACCESS_TOKEN`) |

**Important cache nuance (pinned by the new test):** the "empty set is not cached" guard applies only when a role has **zero** permissions. Revoking one permission from a role that still has others leaves a partially populated set cached for up to 300 s on warm instances. There is no runtime permission-administration API today — permissions change only through the seed/SQL — so the operational exposure is limited, but it is an owner decision (§7.6, Q-M4.5-c).

### 6.6 Worker and service boundaries

`pizzora-workers` has **no JWT or HTTP authorization surface**; it is a trusted process boundary using the database and sealed outbox. Worker commands are not exposed through the API, and realtime replay explicitly skips internal worker commands. No change is required for M4.5. The API's `/metrics` endpoint exposes only operational counters (uptime, request counts/durations, WebSocket counts, pool stats) and no PII.

### 6.7 Android and Ktor parity

- **Android:** role-based navigation (`PizzoraNavHost.kt`, KDS gate) is UX only; the server remains authoritative. `DomainBridge.canCancelOrder(status, role)` is a shared display/contract helper, not an authorization decision. No client change is required.
- **Ktor (frozen):** `AuthorizationService.kt` uses the same `rbac:perms:{role}` key, 300 s TTL, SQL, and `requirePermission` route plugin as Rust; the route families and permission codes match. Ktor was source-audited for parity only and was not modified. Cross-runtime RBAC execution tests remain part of the M4.9 compatibility matrix (the M4.4 Ktor-SQL contract test already proves shared session/token state).

### 6.8 Findings, owner decisions and deferred items

| Finding | Status |
|---|---|
| Role change does not revoke existing sessions/access tokens; old role remains valid ≤900 s (refresh heals) | **Q-M4.5-b** — keep bounded staleness vs revoke sessions on role change. Not changed |
| Permission revocation is bounded by the 300 s RBAC cache on warm instances (partial sets are cached; only fully empty sets bypass) | **Q-M4.5-c** — keep 300 s vs shorten/invalidate. Not changed |
| `/metrics` is unauthenticated (operational counters only, no PII) | **Q-M4.5-d** — keep public scrape vs protect. Not changed |
| No last-owner guard: an owner can deactivate/demote the last `OWNER` (including self); CLI `--bootstrap-owner` is the recovery path | **Resolved (M4.6, Q-M4.5-e)** — transactional last-owner guard with `pg_advisory_xact_lock` on staff updates; recovery remains CLI/bootstrap (§7.1). |
| Admin deactivation surfaces `401 REFRESH_TOKEN_REUSED` on refresh (revoked token hits reuse detection) instead of a distinct "session revoked" code | Cosmetic/error-semantics only; 401 is correct. Identified, not fixed |
| `profile:manage` / `notifications:read_own` seeded but enforced by ownership scoping, not `require_permission` | Documented model (§6.2); no change (a profile check would break staff `/me`) |
| Runtime role/permission administration API | **Q-M4.5-a** — deferred; seed + bootstrap only |
| Deeper WebSocket ticket lifecycle/replay tests | **Executed (M4.7, §7b)** — replay/concurrent/cross-instance consumption, revocation, RBAC rooms, and reconnect-heals proven; awaiting owner acceptance |

### 6.9 Test results

| Suite | Result |
|---|---|
| `cargo fmt --all -- --check` / `cargo clippy --workspace --all-targets` | exit 0 / 0 warnings |
| Hermetic `cargo test --workspace` | **103 passed / 0 failed / 34 ignored** (+3 new M4.5 live tests) |
| Live-PG matrix (disposable PG 18.6, `--ignored --test-threads=1`, `--no-fail-fast`) | **34 passed / 0 failed** (full regression incl. M0–M4.4 suites) |
| New `pg18_m45_privilege_escalation_staff_lifecycle_and_mass_assignment` | Customer/KDS → owner 403; staff create/update escalation blocked; role whitelist (`INVALID_STAFF_ROLE`/`MALFORMED_REQUEST`); non-staff target 404; deactivation → immediate 401 + refresh 401; `PATCH /me` mass assignment ignored |
| New `pg18_m45_idor_cross_user_orders_payments_notifications_and_addresses` | Cross-user order read/cancel/reorder, payment read/retry/fail/verify, address update/delete, notification read all blocked; no state mutation; owner paths still work |
| New `pg18_m45_role_change_staleness_revocation_and_cold_cache_authority` | Old token survives role downgrade ≤ TTL; refresh re-reads role; deactivation revokes immediately; warm-cache stale allow and cold-cache fail-closed pinned; restored permission observed by a fresh cache |

**Existing tests relied on:** `pg18_auth_rbac_profile_and_addresses_matrix` (address IDOR 404, customer→KDS 403, KDS→owner dashboard 403, WS ticket, logout revocation), the M4.1 JWT matrix (unknown role `SUPERADMIN` rejected), and the M4.4 session/refresh suites. No production behavior was changed; the new tests are the only code added in M4.5.

## 7. M4.6 — Rust API security boundaries, validation, and secrets (COMPLETED — Rust-only)

**Scope (explicit).** Rust-only hardening of API security boundaries, request validation/trust boundaries, secret/config handling, fail-closed error behavior, and the approved **last-owner protection** follow-up (Q-M4.5-e). No Ktor/Kotlin/Android files were modified; no schema changes; no production data touched.

### 7.1 Last-owner protection (Q-M4.5-e, IMPLEMENTED)

- **Invariants.** The system must not allow any `PATCH /api/v1/owner/staff/{userId}` that would remove the last active OWNER (deactivate an active owner, or demote `OWNER`→`KITCHEN_STAFF`). Idempotent deactivation of an already-inactive owner and demotion while another active OWNER remains are allowed.
- **Implementation.** `pizzora-db::UsersService::update_staff` serializes any update that may remove an owner with a transaction-scoped advisory lock (`pg_advisory_xact_lock(0x50495A5A4F52414F)`), runs inside a transaction with row locks on the target `staff`/`users`, then counts other active owners (`staff.is_active = TRUE`, `users.is_active = TRUE`, same OWNER role) and rejects with `409 LAST_OWNER_PROTECTED` if none remain.
- **Concurrency.** The advisory lock prevents concurrent requests from both observing “another owner exists”; tests execute concurrent HTTP demotions/deactivations and assert at most one success and never zero active owners.
- **Recovery.** CLI/bootstrap remains the trusted recovery path (`--bootstrap-owner`, `OWNER_EMAIL`/`OWNER_PASSWORD`, or `BOOTSTRAP_OWNER_*` auto-bootstrap in API). A simulated “no active owner” state is recovered in tests by calling the existing bootstrap flow. No HTTP bootstrap route exists.
- **Bootstrap behavior (verified).** `BootstrapOwner::bootstrap` reactivates/updates an existing owner-linked user to `is_active = TRUE`, ensures staff row is `is_active = TRUE` with OWNER role, and returns success. This is the documented recovery mechanism.

### 7.2 Rust API route security inventory (summary)

- **Router coverage.** `router.rs` exposes ~82 route entries; `public_api_routes` and `owner_api_routes` subsets are enumerated for replay routing. Protected routes use `AuthPrincipal` extractor (JWT HS256 + issuer + expiry + UUID + non-empty `jti` + known role + DB session active + `users.is_active`) followed by `require_permission` for permissioned surfaces or explicit ownership checks (addresses, orders/payments ownership rules). Public GET surfaces include health, OpenAPI JSON, `/metrics`, public config/menu/categories/zones/slots; auth + Razorpay webhook are public by design (webhook HMAC). `NO_STORE` is applied to auth responses.
- **Permissioned mutations.** 71 `require_permission` call sites across 20 distinct permission codes (owner domains + cart/checkout/orders/payments/KDS as applicable). Staff management requires `owner:staff_manage`. No protected route is reached without a valid principal except explicitly public paths.
- **Authorization not delegated to clients.** Role-based UI (Android KDS gate) is advisory only; server enforces via RBAC and ownership queries.

### 7.3 Request validation and trust boundaries (verified)

- **Identifiers.** `parse_uuid_param` returns `400 INVALID_UUID` for malformed path/query IDs (execution-proven). Query deserialization failures from Axum reject with `400` (plain Bad Request in current behavior for malformed query types) — documented as contract-stable.
- **JSON bodies.** `ValidatedJson` rejects malformed JSON / wrong `Content-Type` with `400 MALFORMED_REQUEST` or `415 UNSUPPORTED_MEDIA_TYPE` as implemented. Unknown fields are rejected by serde defaults only where structs do not allow extra keys implicitly; sensitive fields (role, is_active, email_verified, email) in profile updates are ignored because `UpdateProfileRequest` contains only `full_name`, `phone` (execution-proven). Staff updates use `UpdateStaffRequest` with explicit optional fields; `role` changes are whitelisted to `KITCHEN_STAFF`/`OWNER` in service logic.
- **Limits (observed).** Body size limits via middleware (`MAX_JSON_BODY_BYTES`, `MAX_WEBHOOK_BODY_BYTES`); cart item limits (`MAX_CART_LINE_ITEMS`, `MAX_ITEM_QUANTITY`) enforced in core validation; checkout idempotency key length capped (128); various string length caps in services/DB (names, descriptions, device name truncation in auth, etc.). Pagination limits are clamped in DB/service layers (e.g., notifications/orders/ledger/audit patterns observed as clamped).
- **SQL safety.** No dynamic SQL string formatting with user input observed in Rust query builders (`format!`/dynamic query concatenation not used for data-bearing queries in audited paths).
- **Ownership checks.** Checkout delivery address must belong to the customer (`user_id == customer_id`, otherwise `403 FORBIDDEN`). Orders/payments/address/notification cross-user access returns the intended 403/404 outcomes per §6.4.

### 7.4 Internal service and worker boundaries (verified)

- **API → services/DB.** Handlers obtain principal via extractors and pass `user_id`/`role`/audit context; services/DB enforce ownership and state transitions.
- **Workers.** `pizzora-workers` is a trusted background process (no public JWT auth surface beyond its own health/metrics endpoints as configured); it uses DB/outbox and does not expose user-controlled privileged HTTP mutation routes for staff/owner lifecycle except through the API. Realtime replay skips internal worker command events.
- **Bootstrap.** Owner bootstrap is CLI-only in the API binary (`--bootstrap-owner`) and also supports guarded env-driven bootstrap on startup when configured; no HTTP route exposes bootstrap.

### 7.5 Configuration and secret handling (verified)

- **Config crate.** `AppConfig`/subconfigs use `Debug` implementations that redact secrets: `AuthConfig.jwt_secret` → `[REDACTED]`; `RazorpayConfig.key_secret`/`webhook_secret` → `***` when set; `SmtpConfig.password` shown as presence only (`password_present`); `StorageConfig.secret_key` → `***` when set; `NormalizedDatabaseUrl`/`Redis` URLs redact passwords/credentials in debug output; `OutboxEncryptionConfig` lists key IDs only (not raw keys).
- **Production validation.** Fails fast when `JWT_SECRET` missing/too short/placeholder; rejects default DB password in production; S3/other placeholder checks enforced as in existing tests. Config parsing does not log secret values.
- **Operational logging.** API/worker logs use structured fields; observed logs do not include secrets (passwords, JWTs, raw webhook signatures). Webhook handlers log/return generic gateway/auth errors; internal errors map to `INTERNAL_ERROR` without leaking internals.

### 7.6 Error handling and fail-closed behavior (verified)

- `AuthError`/`DbError`/`PaymentError` map to `ApiError` with stable codes (401/403/404/409/422/400 as appropriate). Unknown/internal failures map to `500 INTERNAL_ERROR` with generic message and correlation id.
- Session inactive/deactivated → `401 SESSION_REVOKED` at extraction. Missing permission → `403 MISSING_PERMISSION`. Last-owner guard → `409 LAST_OWNER_PROTECTED`.
- RBAC cache miss/unavailable falls back to DB lookups; permission sets are computed from DB (fail-closed on unknown role/empty set). Redis cache failures do not grant permissions.
- Rate limiting uses cache with local fallback when cache unavailable (documented behavior); security-sensitive auth paths remain bounded by existing rate-limit configuration.

### 7.7 Tests added / executed (M4.6)

| Suite | Result |
|---|---|
| `cargo test -p pizzora-config` (including new production secret validation test) | 6 passed / 0 failed |
| `pg18_m46_last_owner_deactivation_demotion_concurrency_and_recovery` (live PG 18.6) | passed (deactivation/demotion guard, idempotency, rollback-on-audit-failure, concurrent mutual demotion/deactivation, bootstrap recovery) |
| `pg18_m46_request_validation_anonymous_and_internal_boundaries` (live PG 18.6) | passed (anonymous → 401 on protected routes, public routes OK, no HTTP bootstrap route, invalid UUIDs → 400, malformed JSON/unknown enum/missing required → 400, query type errors → 400, no profile mutation) |
| Full live-PG matrix (`cargo test --workspace --no-fail-fast -- --ignored --test-threads=1`) | **36 passed / 0 failed / 0 ignored-executed-as-fail** (after a one-off transient unrelated `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation` failure was observed once and isolated; subsequent full rerun passed 36/0; M4.6 new tests passed both times) |
| Hermetic `cargo test --workspace` | as in §7.8 context (no new failures introduced) |

**Note on the one-off transient:** the payments reconciliation test failed once in a full parallel-adjacent run context with an assertion on concurrent webhook/verify counts; re-running that single test and the full live matrix rerun passed cleanly. Recorded here for transparency; not attributed to M4.6 changes.

### 7.8 Findings (not fixed) and deferred

- **Query string deserialization errors** return plain `400 Bad Request` (Axum default) rather than a standardized `MALFORMED_REQUEST` envelope in some cases; behavior is stable but inconsistent in shape — low risk, defer to a broader API error-shape cleanup.
- **Unknown JSON fields:** behavior depends on serde struct definitions; profile/staff DTOs are explicit and mass assignment is blocked for sensitive fields (verified). A repo-wide `deny_unknown_fields` audit is not required for M4.6 and is deferred.
- **Rate-limit cache unavailability** falls back to local in-memory counters (bounded) — documented; does not change authz decisions.
- **M4.7–M4.9** remain as planned (WebSocket lifecycle depth, full DB readiness audits beyond existing, full verification matrix).

## 7b. M4.7 — WebSocket security and lifecycle hardening (COMPLETE — AWAITING OWNER ACCEPTANCE)

**Scope (explicit).** Rust-only hardening of the WebSocket path: ticket lifecycle, replay prevention, session/account revocation on live connections, RBAC/authorization evidence, connection lifecycle, and multi-instance behavior. **No Ktor/Kotlin/Android files were modified; no schema or migration changes; no production data touched.** M4.1–M4.6 acceptance records are unchanged; this section reports evidence and **does not self-accept**.

### 7b.1 Audit findings (Phase 0, at `c812f8a` + M4.6)

| Area | Behavior found at audit start | Concern | M4.7 action |
|---|---|---|---|
| Ticket generation | 32-byte OsRng base64url (~256-bit) via `CryptoTokens::generate_opaque_token`; SHA-256-hashed; raw ticket never persisted; bound to user+session+role at mint (`ws_ticket.rs`) | None | Preserved; properties pinned by unit tests |
| Ticket storage | **Redis-first** (`set_ex`); PostgreSQL `ws_tickets` INSERT only as Redis-outage fallback (`ws_tickets.rs:51-72` pre-M4.7) | **PostgreSQL not authoritative**: a Redis snapshot/restore or failover could resurrect consumed tickets (replay) or drop unconsumed ones; tests exercised only an in-memory stand-in, never the PG path | **Fixed** — PostgreSQL is the sole authoritative ticket store; the Redis ticket path was removed |
| Ticket consumption | Redis `GETDEL`, or atomic PG `UPDATE ... WHERE consumed_at IS NULL AND expires_at > NOW()` with session/user joins | Two uncoordinated stores (split-brain risk) | **Fixed** — single atomic PG statement; exactly one concurrent consumer wins on any instance |
| Replay prevention | consumed_at (PG) / GETDEL (Redis) | Resurrection risk via cache restore | **Fixed** + execution tests (replay, concurrent, cross-instance) |
| Expiration | `WS_TICKET_TTL_SECONDS` default 30 s; PG checks `expires_at > NOW()`; Redis key TTL mirrored | Boundary semantics untested | Boundary tests (strict `>` proven; expired rows never consumed) |
| Session validation | Consumption joins `user_sessions` (ownership + `revoked_at IS NULL`) and `users.is_active`; bearer path checked `is_session_active` at upgrade | Sound at connect | Preserved |
| User deactivation / live revocation | **Once upgraded, the connection loop never revalidated the session** — a logged-out, revoked, or deactivated user kept receiving events until TCP close | **Unbounded post-authentication exposure** | **Fixed** — bounded DB-backed revalidation every heartbeat tick; fail-closed on DB error |
| Permission checks | `authorized_rooms` derived server-side from the JWT role claim at connect; fan-out/replay filtered by server-computed room intersection; client-supplied IDs/roles never trusted | Role/permission changes mid-connection follow bounded staleness | Preserved (accepted M4.5 policy); reconnect-heals behavior execution-proven |
| Concurrent connections | Per-connection task; hub `HashMap`; bounded `mpsc(128)` with `try_send` backpressure (frames drop, replay heals) | None | Preserved; hub cleanup on disconnect proven |
| Reconnection | Client must re-mint; hub unregisters on disconnect | None | Execution-proven (fresh ticket required; consumed ticket never reusable) |
| Multi-instance | Worked only because both stores were shared | Redis-first violated the PG-authoritative architecture constraint | **Fixed** + two-instance tests (mint on A → consume on B; cross-instance race; cross-instance replay) |
| Error handling | 401 `INVALID_WS_TICKET`/`SESSION_REVOKED`/`UNAUTHORIZED`; no ticket/JWT material in logs or error bodies | None found | Preserved; new revalidation logs carry user/session IDs only, never credentials |

**Files audited (no changes during audit):** `rust/crates/pizzora-auth/src/ws_ticket.rs`, `rust/crates/pizzora-db/src/ws_tickets.rs`, `rust/crates/pizzora-api/src/extractors.rs`, `rust/crates/pizzora-api/src/routes/realtime.rs`, `rust/crates/pizzora-api/src/services/realtime.rs`, `rust/crates/pizzora-api/src/routes/auth.rs`, `rust/crates/pizzora-api/src/router.rs`, `rust/crates/pizzora-api/src/rate_limit.rs`, `rust/crates/pizzora-api/src/state.rs`, `rust/crates/pizzora-db/migrations/0001_core_schema.sql` (`ws_tickets` DDL), `rust/crates/pizzora-auth/src/rbac.rs`, tests `pg18_realtime_ws.rs` + `common/mod.rs`.

### 7b.2 Architecture preserved

Rust 1.88 / Axum / Tokio / SQLx / existing custom auth, HS256 JWT, Argon2id, session+refresh model, RBAC, one-time-ticket WS design, config and error conventions. No new dependencies, no second auth system, no new roles/permissions, no ticket-format change (the existing format proved sufficient). The `ws_tickets` table (PK `ticket_hash`, FKs to `users`/`user_sessions`, `role_code` CHECK, `consumed_at`, partial unconsumed index) already provided every required guarantee — **no migration was needed**.

### 7b.3 Implementation changes (files)

| File | Change |
|---|---|
| `rust/crates/pizzora-db/src/ws_tickets.rs` | PostgreSQL made the **sole authoritative ticket store**: `store_hashed_ticket` always INSERTs into `ws_tickets`; `consume_hashed_ticket` always executes the single atomic conditional `UPDATE` (consumed_at/expires_at/session-ownership/session-revocation/user-active guards in one statement). The Redis read/write path and the `EphemeralCacheStore` dependency were removed. TTL clamp (≥1 s) retained. Added unit tests (TTL clamp, empty-hash short-circuit, role round-trip). |
| `rust/crates/pizzora-api/src/state.rs` | `WsTicketRepository::new` call updated to the new `(pool, ttl)` signature (cache no longer involved in ticket state). |
| `rust/crates/pizzora-api/src/routes/realtime.rs` | **Bounded revocation revalidation**: every heartbeat tick now re-checks `is_session_active(user_id, session_id)` against PostgreSQL. `Ok(false)` → server sends `Close` and unregisters; `Err(_)` (DB failure) → **fail closed** (close + unregister). Detection interval = the heartbeat interval (20 s default; `with_ws_heartbeat_interval` in tests), never unbounded polling; Redis is not involved. Logs carry user/session IDs only. |
| `rust/crates/pizzora-auth/src/lib.rs` | Live integration test updated to the PG-authoritative repository (mint/consume/replay with the ephemeral cache forced unavailable — proving the cache is no longer consulted at all). |
| `rust/crates/pizzora-auth/src/lib.rs` (unit) | New `ws_ticket_security` matrix: 256-bit URL-safe shape + 1 000-generation uniqueness, deterministic SHA-256 binding, no predictability from timestamps/ids, ≥16-byte entropy clamp. |
| `rust/crates/pizzora-api/tests/pg18_realtime_ws.rs` | New M4.7 live-PG matrix (§7b.7). |

**Database changes: none required** — the existing `0001_core_schema.sql` `ws_tickets` table already provides PK-based one-time consumption, FK session binding, role CHECK, expiry, and the partial unconsumed index. No migration was added; no destructive change was made.

### 7b.4 Ticket lifecycle guarantees (post-M4.7)

- **Generation**: raw ticket = 32 OsRng bytes (CSPRNG), base64url, ~256-bit entropy; issued only to a fully authenticated principal (`AuthPrincipal` on `POST /api/v1/auth/ws-ticket`, rate-limited 30/min/IP under the `auth_ws_ticket` group); mint is bound to the access token's user/session/role.
- **Storage**: only `SHA-256(ticket)` is persisted, in PostgreSQL `ws_tickets` with FKs binding user+session and the seeded-role CHECK; raw material is returned once in the mint response and never stored or logged.
- **Expiration**: backend-enforced (`expires_at > NOW()` in the consuming statement); TTL 30 s default (`WS_TICKET_TTL_SECONDS`); boundary execution-proven (`expires_at = NOW()` is already expired; rejected rows are never mutated).
- **Consumption**: one atomic statement is the single serialization point. Concurrent consumers (same or different instances) race on `consumed_at IS NULL` — exactly one 101 upgrade, all others 401 (execution-proven with 8 same-instance and 4 cross-instance racers). A failed check never creates a connection and never mutates the row. Database errors propagate as 5xx (fail closed).
- **Replay**: reuse after success, after disconnect, from another client, from another instance, and after concurrent consumption are all rejected with 401 `INVALID_WS_TICKET` (execution-proven in `pg18_ws_ticket_bearer_auth_single_use_and_revocation`, `pg18_ws_m47_concurrent_consumption_exactly_one_winner`, `pg18_ws_m47_multi_instance_shared_db_lifecycle`).
- **Forgery resistance**: forged rows cannot bind user A to user B's session (ownership join), cannot reference a nonexistent session (FK), cannot carry an unknown role (CHECK), and die on revoked sessions or deactivated users (execution-proven in `pg18_ws_m47_expiration_boundary_malformed_and_forge_paths`).

### 7b.5 Session and account lifecycle on live connections

| Event | Behavior (now execution-proven) |
|---|---|
| Logout / session revoke | Server closes the live connection within one heartbeat interval (≤20 s default; 50 ms in the test) and unregisters hub state |
| Administrator deactivation | Same bounded close; new logins → 403 `ACCOUNT_DISABLED` (established contract); ticket minting → 401 |
| Refresh-reuse family revocation | Session revocation is visible to the revalidation query (same DB check as HTTP) |
| Database failure during revalidation | **Fail closed** — connection is closed, never silently continued (execution-proven via pool shutdown) |
| Role change mid-connection | Old connection keeps its connect-time role (bounded staleness per accepted M4.5 policy Q-M4.5-b); **reconnection after refresh carries the new DB role** (execution-proven: demoted KDS reconnects as CUSTOMER and no longer receives KDS-room events) |

**Documented bound:** revocation detection on live connections is **not immediate**; it is bounded by the heartbeat interval (20 s default) plus query time. This is stated as a bound, not claimed as immediate revocation. PostgreSQL remains the sole authority; Redis is not consulted for ticket or session security state.

### 7b.6 RBAC and authorization evidence

- Authentication (ticket/bearer) and authorization (rooms/permissions) remain separate; identity always comes from server-side state (DB-validated ticket consumption or JWT + `is_session_active`).
- `authorized_rooms` = own user room + role rooms (`KITCHEN_STAFF` → `kds:kitchen`; `OWNER` → `kds:kitchen` + `owner:dashboard`); fan-out and replay filter strictly by server-computed intersection. Execution-proven: KDS/owner-room event not delivered to a customer socket; private notification delivered only to the target user's socket and never to another customer's.
- M4.5 accepted policies preserved: JWT role staleness ≤900 s (refresh re-reads DB role — WS reconnection heals, proven), RBAC cache 300 s, `/metrics` public, ownership-scoped enforcement. No new roles or permissions introduced.
- Anonymous connections, invalid tickets, and deactivated users are rejected before any subscription is possible (proven in the M4.7 and pre-existing matrices).

### 7b.7 Connection lifecycle, multi-instance, and error handling

- **Lifecycle**: HTTP upgrade requires valid WS headers (`426` otherwise); auth precedes upgrade; oversized text/binary frames trigger a clean server close; ping/pong handled; heartbeats every 20 s (configurable); disconnect (clean, abnormal, or server-side close) always unregisters the hub session — no leaked tasks or unbounded state (proven by `wait_for_session_count` assertions after close, logout, and oversized frames).
- **Reconnection**: requires a freshly minted one-time ticket; consumed tickets are never reusable; reconnection revalidates session/account state and re-derives RBAC rooms (proven).
- **Multi-instance**: two `TestServer` instances over one PostgreSQL — mint on A consumed on B and vice versa; cross-instance replay rejected; cross-instance concurrent consumption yields exactly one winner; `consumed_at` persistence asserted in the DB. PostgreSQL transactions/constraints enforce every invariant; no process-local state is security-relevant.
- **Error handling**: no raw tickets, ticket hashes, JWTs, session credentials, or internal DB errors are exposed in WS auth failures (stable 401 codes as before); revalidation warn-logs carry user/session IDs and error strings only; secrets never logged (verified by code review of the new paths; consistent with M4.1–M4.2 hygiene tests).

### 7b.8 Test commands and results (Rust 1.88, `RUSTUP_TOOLCHAIN=1.88.0`)

| Command | Environment | Result |
|---|---|---|
| `cargo fmt --all -- --check` | — | exit 0 |
| `cargo clippy --workspace --all-targets` | — | 0 warnings |
| `cargo test --workspace` (hermetic) | — | **111 passed / 0 failed / 41 ignored** (was 103/0/34 at M4.6; +7 M4.7 unit tests: 4 `pizzora-auth::ws_ticket_security`, 3 `pizzora-db::ws_tickets::tests`) |
| `cargo test -p pizzora-api --test pg18_realtime_ws -- --ignored --test-threads=1` | live PG 18.6 (`DATABASE_URL`/`TEST_POSTGRES_URL` → disposable instance) | **8 passed / 0 failed** — 3 pre-existing WS suites (regression) + 5 new: `pg18_ws_m47_expiration_boundary_malformed_and_forge_paths`, `pg18_ws_m47_concurrent_consumption_exactly_one_winner`, `pg18_ws_m47_multi_instance_shared_db_lifecycle`, `pg18_ws_m47_active_connection_revocation_deactivation_and_fail_closed`, `pg18_ws_m47_rbac_room_isolation_role_heal_and_reconnection` |
| `cargo test --workspace --no-fail-fast -- --ignored --test-threads=1` (full live matrix) | live PG 18.6 | **40 passed / 1 failed**; the single failure is the **pre-existing** `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation` (pizzora-payments) — see note below. **All M4.7-relevant suites passed**: 5 new + 3 existing WS tests, `pg18_auth_rbac_outbox_and_ws_ticket_full_integration` (PG-authoritative ticket path), and every auth/RBAC/session suite. |
| Isolated rerun: `cargo test -p pizzora-payments --test pg18_capture_webhook_reconciliation -- --ignored --test-threads=1` | live PG 18.6 | **1 passed / 0 failed** |

**Pre-existing flake note (not M4.7, deferred to M4.9).** The payments reconciliation test asserts `gateway.created_orders().len() == 1` after claiming **all** pending payment outbox events from the **shared** `TEST_POSTGRES_URL` database; earlier suites in the workspace run order (e.g. `pg18_realtime_ws`'s Razorpay checkout in `pg18_events_replay...`) leave `PAYMENT_GATEWAY_ORDER_REQUESTED` rows in `PENDING` state, so in full-matrix runs the assertion observes leftovers + 1 (`left: 3, right: 1`) and fails; an isolated rerun passes. The identical failure (`left: 3, right: 1`) occurred in the M4.6 full-matrix run and was recorded there as an M4.9 test-isolation observation. M4.7's diff touches no payments or outbox code and its new tests perform no checkouts/outbox inserts (verified by diff); the pizzora-api suites use per-test isolated databases, so M4.7 tests cannot pollute the payments suite. **M4.9 correction:** the failure was reproduced and the attribution to cross-suite API rows was disproved — the pollution is intra-payments (the retry test leaves two PENDING gateway events for the capture test's global claim). See §10b.3 and `docs/RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md` §C.

### 7b.9 Known limitations and deferred items

- Revocation detection on live connections is bounded (≤ heartbeat interval), not immediate — inherent to the chosen bounded-revalidation design (no unbounded polling, no Redis dependency); acceptable per the M4.7 mandate.
- Expired/consumed `ws_tickets` rows are retained (same rationale as refresh tokens, G-7/Q-M4.3-a); the partial unconsumed index keeps hot lookups O(1); a cleanup policy is an owner decision deferred with Q-M4.3-a.
- Heartbeat ticks perform one indexed session revalidation query per connection per interval — bounded, DB-indexed load; not amortized/batched (unnecessary at current scale).
- Graceful server shutdown drain of live sockets remains covered by axum/tokio runtime teardown rather than an explicit drain routine (deferred; no security impact — connections die with the process and PostgreSQL state remains authoritative); M4.9 re-audited this as an ops follow-up, not a security blocker (§10b.7).
- The payments-suite shared-DB isolation flaw was root-caused and fixed in M4.9 (§10b.3); the earlier cross-suite attribution in §7b.8 was incorrect.
- M4.8–M4.9 were completed after this section was written; see §9 and §10b.

### 7b.10 Commits, report and acceptance status

- `4cc6c54` — fix(m4.7): make PostgreSQL authoritative for ws tickets and add bounded connection revocation
- `a1f110a` — test(m4.7): add websocket ticket, revocation, RBAC and multi-instance live matrix
- `a6d7739` — docs(m4.7): record websocket security audit and verification evidence

**Full milestone report:** `docs/RUST_PORT_M4_7_WEBSOCKET_SECURITY_REPORT.md` (commit hashes, test record, limitations, verdict).

**Owner acceptance:** not claimed. This section reports implementation and execution evidence; M4.7 is **COMPLETE — AWAITING OWNER ACCEPTANCE** and awaits explicit owner review.

## 8. M4.6 — Android and API compatibility (hardening workstream)

**Verified current state** (§1.1 row 12; §1.3 G-5): Keystore AES-GCM storage, single-flight refresh, session-transition clearing, unverified-email refresh block.

**Planned work:**
1. Contract tests: Android request/response shapes vs both backends (Rust + Ktor).
2. Refresh edge cases: 401-on-revoked-session handling, unverified-email navigation (G-5), concurrent refresh on device.
3. Storage tests: Keystore encryption, no-token-logging assertions.

## 8. M4.7 — WebSocket authentication (hardening workstream — EXECUTED, see §7b)

**Verified current state** (§1.1 row 7; §1.3 G-10 — now closed by §7b): single-use `ticket_hash` PK tickets with `role_code` CHECK, session binding, expiry + consumption, partial unconsumed index.

**Planned work:**
1. Reuse test: replayed ticket rejected (consumption is single-use by PK).
2. Cross-user test: ticket for user A cannot authenticate user B (role/session binding).
3. Revocation test: revoked session ⇒ ticket unusable (verify the consumption path checks session revocation — implementation task if missing).
4. Expiry test: expired ticket rejected.

## 9. M4.8 — Database integrity and future readiness (COMPLETE — AWAITING OWNER ACCEPTANCE)

**Verified current state** (schema doc §3–§5): identity/RBAC tables in `0001`; Phase 8 commerce tables in `0004`–`0011`; SQLx migrator with advisory lock `884210001` and Flyway V1–V3 adoption; no auth schema changes required for the hardening scope (§3 of the schema doc).

**Planned work (original):**
1. Index audit: confirm the existing indexes cover the auth query paths (verified for sessions/refresh/WS; add only if a measured gap appears).
2. Optional retention job for expired tokens (G-7) — owner decision; no schema change required (expiry columns/indexes exist).
3. Migration risks documented without execution (schema doc §9/§12): any future auth DDL would be `0012_*` via the existing SQLx migrator.
4. **No database reset, recreation, or modification** in M4 hardening.

**Execution record (2026-12-04).** All executable scope items were executed against live disposable PostgreSQL 18.6:
1. **Index audit EXECUTED** at production-like volume (400 users / 40 000 sessions / 40 000 refresh tokens / 2 000 families / 400 ws tickets): every auth hot path is planner-proven index-driven (`user_sessions_pkey`, `refresh_tokens_token_hash_key`, `ws_tickets_pkey`, `email_verification_tokens_token_hash_key`, `idx_refresh_tokens_family`, `idx_user_sessions_user_revoked`; session-active check measured 0.024 ms). **No measured gap → no index added, no migration created.** Pinned by `pg18_m48_auth_index_coverage_and_hot_path_plans`.
2. **Retention job NOT implemented** — §9.2 gates it on an explicit owner decision (Q-M4.3-a/G-7); recorded as deferred, not guessed.
3. **Migration-risk documentation re-verified** (schema doc §10; future auth DDL path = `0012_*` via the existing runner; no migration executed anywhere).
4. **No database reset/recreation/modification** — the suite touches only disposable isolated test databases.
5. **Integrity invariants V1–V8 (schema doc §11, previously "none executed") now executed and green** (0 orphans, 3 roles / 22 permissions / 33 grants, 64-hex token hashes at rest, single-use consume proven at DB-contract level, exactly 19 user FKs), plus migration-history/table/index/CHECK shape pins — `pg18_m48_auth_integrity_invariants_v_series`, `pg18_m48_schema_shape_and_migration_history`.

**Full milestone report:** `docs/RUST_PORT_M4_8_REPORT.md`. **Commits:** `test(m4.8)` and `docs(m4)` (hashes in the combined final report). No production source changed in M4.8 (audit found no defect requiring one).

## 10. M4.9 — Security and compatibility verification (COMPLETE — AWAITING OWNER ACCEPTANCE)

| Area | Tests (unit + integration + regression + security) |
|---|---|
| Registration/login | Happy path; duplicate email; weak password (`WEAK_PASSWORD`); malformed bodies |
| Password verification | Correct/wrong password; malformed PHC; non-argon2id algorithm string; cross-implementation hashes (G-8) |
| JWT validation | Expired; wrong issuer; tampered signature; malformed sub/sid/jti; unsupported role; revoked-session token |
| Session expiration/revocation | Expiry boundary; logout-then-use; revoked-session-then-use |
| Refresh rotation | Success path; expiry; reuse ⇒ family+session revocation; **concurrency** (parallel refresh) |
| Email verification | Verify/resend/expired/used-token replay; unverified-email refresh block (G-5) |
| Password recovery | Request/reset/expired/used-token replay; session revocation on reset |
| RBAC | Every protected route × role matrix; IDOR sweeps; privilege-escalation attempts |
| WebSocket | Issue/consume/replay/expired/revoked-session/cross-user tickets |
| Android | Keystore storage; single-flight refresh; 401 handling; contract shapes vs both backends |
| Ktor compatibility | Cross-issued JWTs (G-2); cross-implementation hashes (G-8); contract-shape diffs |
| Database | Transaction rollback on refresh failure; V-series integrity checks (schema doc §11) |

Environment: disposable PostgreSQL 18.6 (owner-authorized Docker procedure, schema doc §13 of rev 3 / UD06 guide §4). **Ignored tests are reported as executed-only-when-run; never claimed as passed without execution.**

## 10b. M4.9 execution record (2026-12-05)

**Status: COMPLETE — AWAITING OWNER ACCEPTANCE.** Full report: `docs/RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md`. Strict scope: Rust backend only; no Ktor/Kotlin/Android/client work, no cross-runtime tests added, no deployment, no production data changes.

### 10b.1 Security matrix result

All Rust-backend areas were executed and classified:

- **PASS (execution-proven):** JWT/session validation and revocation; password/Argon2id handling; refresh rotation, reuse/family revocation, concurrency and rollback; account recovery/verification/outbox; RBAC, last-owner protection, IDOR and role staleness; API-boundary validation and error disclosure; WebSocket ticket/revocation/RBAC/multi-instance; database integrity (V1–V8, index plans, migration shape); payments idempotency/reconciliation.
- **FAIL:** none.
- **NOT VERIFIED:** none within Rust backend scope.
- **DEFERRED:** expired-token retention job (Q-M4.3-a, owner decision); bounded (≤ heartbeat) live-WS revocation (accepted M4.7 design); WebSocket graceful-shutdown drain (ops follow-up, not a security blocker); Ktor/Android/cross-runtime compatibility (out of strict M4.9 scope; historical records preserved).

### 10b.2 New M4.9 cross-cutting tests (3/3 pass)

`rust/crates/pizzora-api/tests/pg18_m49_cross_cutting.rs`:

1. `pg18_m49_database_failure_fails_closed_and_recovers` — database outage during bearer authentication, refresh rotation, and RBAC authorization returns generic `500 INTERNAL_ERROR` (no SQL/schema disclosure); all paths recover; a failed rotation does not consume the refresh token.
2. `pg18_m49_logout_revocation_enforced_across_http_refresh_and_ws` — one logout revokes protected HTTP (`SESSION_REVOKED`), refresh, and the live WebSocket within the bounded heartbeat window; hub state returns to baseline.
3. `pg18_m49_password_reset_revokes_http_refresh_and_live_ws` — password reset revokes old HTTP session, refresh token, and live socket; old password rejected; new password accepted.

### 10b.3 Payments test isolation — root cause and fix

- **Symptom reproduced:** first full payments-suite run passed; an immediate second run failed with the exact historical `left: 3, right: 1` at `gateway.created_orders().len() == 1`.
- **Root cause:** `pg18_concurrent_retry_receipt_idempotency_and_conflicts` seeds two PENDING `PAYMENT_GATEWAY_ORDER_REQUESTED` outbox events and never dispatches them; `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation` claims **all** pending payment events via `claim_payment_events(20, 30)`, so the next run dispatches the two leftovers plus its own event (3 instead of 1). The earlier cross-suite/API attribution was incorrect.
- **Fix:** `rust/crates/pizzora-payments/tests/common/mod.rs` now creates a disposable `pizzora_pay_it_<12 hex>` database per live test and runs the locked migration handoff, mirroring the API/worker isolation pattern. No production payment behavior changed; no test disabled, ignored, weakened, delayed, or error-suppressed.
- **Evidence:** 10 consecutive full payments-suite runs, 20/20 test executions passed, 0 failed.

### 10b.4 Verification evidence (Rust 1.88)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets` | 0 warnings / 0 errors |
| `cargo test --workspace` (hermetic) | **111 passed / 0 failed / 47 ignored** |
| `cargo test --workspace --no-fail-fast -- --ignored --test-threads=1` (full live PG 18.6 matrix) | **47 passed / 0 failed** |
| `pg18_http_contracts` | 17/0 |
| `pg18_realtime_ws` | 8/0 |
| `pg18_m48_database_integrity` | 3/0 |
| `pg18_m49_cross_cutting` | 3/0 |
| `pg18_phase8_reorder` | 6/0 |
| `pizzora-auth` live integration | 1/0 |
| `pizzora-db` ignored unit tests | 3/0 |
| `pizzora-payments` (capture + retry, 10 repeated full runs) | 20/20 executions, 0 failed |
| `pizzora-workers` | 4/0 |

### 10b.5 Database and production changes

**None.** No migration, schema, index, constraint, seed, or production-data change. All live tests used disposable isolated PostgreSQL 18.6 databases created from the ratified migrations. M4.8's decision not to add unnecessary indexes/migrations is preserved.

### 10b.6 Files changed and commits

- `rust/crates/pizzora-payments/tests/common/mod.rs` — per-test payments database isolation.
- `rust/crates/pizzora-api/tests/pg18_m49_cross_cutting.rs` — new 3-test cross-cutting matrix.
- `docs/RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md` — final report.
- `docs/RUST_PORT_M4_AUTH_PLAN.md` — this record.
- No production source file changed.

Commits:

| Commit | Subject |
|---|---|
| `84d8c30` | `test(m4.9): isolate payments suites in disposable databases` |
| `1e9355b` | `test(m4.9): add cross-cutting database outage and revocation regressions` |
| pending at report time | `docs(m4.9): add final security report and update master plan` (exact hash in the final execution report) |

### 10b.7 Reliability and operational boundary audit

- Fail-closed behaviour is execution-proven for HTTP authentication, RBAC authorization, refresh rotation, WS revalidation, and payments transaction failure paths.
- Rate-limit Redis outage falls back to bounded local counters (unit-proven); RBAC cache miss/outage falls back to PostgreSQL; database errors never grant access.
- Outbox delivery boundaries (sealed email, post-SMTP crash window, key rotation, dead-letter/scrub) and worker shutdown are covered by the worker suite (4/0); payments outbox claims are now isolated per test.
- WebSocket task cleanup and hub unregistration are proven after clean/abnormal close, logout, reset, and revoked-session close.
- WebSocket graceful-shutdown drain remains an explicit ops follow-up: axum graceful shutdown drains HTTP, but live sockets have no explicit shutdown broadcast; process teardown remains the bound. This is **not** a security/correctness blocker (PostgreSQL is authoritative and sockets die with the process), so it is documented rather than expanded in M4.9.
- No secret/token material is exposed in the audited error/log paths; new outage responses assert the generic `INTERNAL_ERROR` envelope with no schema/SQL disclosure.

### 10b.8 Final M4 status

| Milestone | Recorded status |
|---|---|
| M4.1–M4.5 | **COMPLETE — OWNER ACCEPTED** (historical records unchanged) |
| M4.6 | Implementation/reporting complete; historical section status unchanged |
| M4.7 | **COMPLETE — AWAITING OWNER ACCEPTANCE** (report; task brief treats M4.1–M4.8 as previously accepted, but this record is not rewritten) |
| M4.8 | **COMPLETE — AWAITING OWNER ACCEPTANCE** (report; same note) |
| M4.9 | **COMPLETE — AWAITING OWNER ACCEPTANCE** |

M4.9 does not self-accept and does not start M5.

## 11. Future integration boundary — independent RustAuth-based framework (deferred)

The owner is **independently developing a Rust authentication framework based on RustAuth, using SeaORM internally**. It is a **separate project** — not the current Pizzora authentication implementation and **not** the crate `rustauth` on crates.io as-is; Pizzora takes **no dependency** on it, on `rustauth*` crates, or on SeaORM.

**Status: DEFERRED — possible future integration candidate only.** The existing custom authentication remains authoritative until a separate, explicit architecture decision approves integration. No integration work, dependency, schema, or behavior change is authorized by M4.

**Future integration acceptance criteria (all required before any integration decision):**

1. Framework maturity and release stability (versioned releases, maintenance record, security-response history).
2. API and adapter stability (no breaking churn between releases).
3. SeaORM/PostgreSQL compatibility (verified against Pizzora's PostgreSQL 18.6).
4. Existing Pizzora SQLx database compatibility (schema coexistence without ownership conflicts).
5. Existing user identity and UUID preservation (no identity duplication; `users.id` preserved or an explicitly approved migration).
6. Existing Argon2id password-hash compatibility (verification of existing PHC hashes; safe re-hash or reset strategy; no forced resets).
7. JWT and token compatibility (existing Android contract preserved or an approved migration).
8. Session and refresh-token lifecycle compatibility (rotation, reuse detection, revocation).
9. RBAC and permission compatibility (Pizzora relational RBAC retained as enforcement).
10. Android and Ktor client compatibility.
11. Migration strategy and rollback capability (additive, reversible, backup-first).
12. Security review and independent test coverage (not self-attested).
13. Performance and operational requirements (pool budget, latency, observability).

**Historical research retained:** the revision-2 investigation of Better Auth RS (entity/plugin architecture, SeaORM adapter patterns, scrypt/Argon2 hashing design, CLI schema generation) and the revision-3 investigation of RustAuth (SQLx adapter, CLI migrations, core schema, scrypt hashing, bearer plugin) remain useful references for the owner's independent framework work. They are **historical research only** — neither is a Pizzora requirement, and neither framework is adopted.

## 12. Historical architecture decisions (superseded — clearly marked)

| Revision | Proposal | Status |
|---|---|---|
| Rev 1 | External TypeScript Better Auth (Path A) / ratified custom auth (Path B) | Superseded |
| Rev 2 | **Better Auth RS + SeaORM** (SeaORM auth-only, `user`/`user_identity_links` design) | **Superseded** — not adopted; the owner's independent framework supersedes the Better Auth RS adoption direction |
| Rev 3 | **RustAuth + SQLx-only adoption** (RustAuth as Pizzora's immediate authentication authority) | **Superseded** — RustAuth is now the basis of the owner's separate framework project, deferred as a future integration candidate (§11) |
| **Rev 4 (current)** | **Custom authentication consolidation and hardening** | **Active** |

Withdrawn designs: Better Auth RS entity tables (`user/session/account/verification`), SeaORM persistence, `user_identity_links`, RustAuth `users/sessions/accounts/verifications` adoption, the two-directory migration contract. None of these exist in Pizzora and none may be implemented without a new owner decision.

## 13. Milestones, acceptance criteria and exit criteria

| Milestone | Scope | Acceptance criteria | Exit |
|---|---|---|---|
| M4.A (M4.0) | Audit (this document + schema doc) | Every claim source-verified; gaps G-1…G-10 recorded | Owner accepts the audit |
| M4.B (M4.1–M4.2) | JWT/session + password hardening | §2/§3 test matrices green on the disposable PG instance; no client breakage | **COMPLETE — OWNER ACCEPTED** (§2/§3; commits `eae3c69`, `0154f2c`, docs `448eb26`) |
| M4.C (M4.3–M4.5) | Refresh + recovery/verification + RBAC hardening | §4/§5/§6 matrices green; enumeration/rate-limit verification recorded | **COMPLETE — OWNER ACCEPTED** (§4/§5/§6; commits `91f4d95`, `48357f4`, `ea1b059`, docs `a2bf0e3`, `9709afa`, `6ef3e9a`) |
| M4.D (M4.6–M4.7) | Android + WebSocket compatibility | §7/§8 matrices green; contract diffs documented; WebSocket hardening executed §7b | Implementation complete — M4.6/M4.7 owner acceptance per their records (M4.7 report: AWAITING) |
| M4.E (M4.8–M4.9) | Database readiness + full verification | §10 plan executed; full live-PG matrix **47/0**; payments isolation fixed; M4.9 report recorded | Implementation complete — M4.8/M4.9 **AWAITING OWNER ACCEPTANCE** |

**M4 exit criteria:** all hardening tests green at an exact HEAD; the two implementations' documented divergences either closed or owner-accepted; no client breakage; security review recorded; CI green on the M4 branch.

## 14. Explicitly unresolved owner decisions

| ID | Decision | Recommended default |
|---|---|---|
| OD-15 | Email transport (Rust queued outbox vs Ktor synchronous) — also fixes G-1 | **RESOLVED (owner): ratify the Rust queued outbox; keep Ktor's synchronous path frozen; no Ktor cutover** |
| Q-M4.1-a | JWT clock-skew leeway (keep 0 vs small leeway) | Keep 0 (strict); document |
| Q-M4.1-b | Add audience claim (breaking) | Keep no-audience (single-issuer); revisit only with the Android contract update |
| Q-M4.2-a | Argon2 parameter changes | Keep m=65536/t=3/p=1 |
| Q-M4.3-a | Expired-token retention/cleanup job | Add a maintenance job (no schema change) |
| Q-M4.4-a | Multiple concurrent verification/reset tokens per account | **RESOLVED (owner): keep current behavior (bounded by TTL + rate limits); optional single-active-token policy deferred** |
| Q-M4.5-a | Runtime role administration | Defer (V2 seed + bootstrap only) |
| Q-M4.5-b | Role-change staleness: keep the JWT role until access expiry (≤900 s, refresh re-reads) vs revoke sessions immediately on role change | Keep current bounded staleness; no behavior change without approval |
| Q-M4.5-c | RBAC permission-cache TTL (300 s): keep vs shorten/invalidate on permission edits | Keep 300 s; permissions change only via seed/SQL today |
| Q-M4.5-d | `/metrics` exposure: public operational scrape vs protected | Keep public (no PII; operational counters only) |
| Q-M4.5-e | Last-owner deactivation/demotion guard | **RESOLVED (M4.6.1): implemented** in `UsersService::update_staff` with transaction-scoped advisory lock + active-owner count → `409 LAST_OWNER_PROTECTED`; CLI/bootstrap recovery preserved |
| Future | Independent RustAuth-based framework integration | Deferred; §11 criteria must all pass first |

## 15. M4.1–M4.5 completion record and acceptance evidence

All five phases are formally closed. No contradictory evidence was found; no production code was reopened or changed for this closure. Phase headings above now read **COMPLETE — OWNER ACCEPTED** and the original evidence sections remain intact.

| Phase | Status | Owner decisions / acceptance | Implementation commit | Supporting docs / evidence |
|---|---|---|---|---|
| M4.1 | **COMPLETE — OWNER ACCEPTED** | D-1/D-4/D-5/D-6/D-9 architecture retained; no-audience, leeway=0, key rotation, and role/RBAC staleness decisions recorded as accepted policy/deferred follow-ups (§2.4) | `eae3c69` (`test(auth): M4.1 JWT and session security audit and verification matrix`) | §2.1–§2.5; 11 new JWT/session tests; `cargo test -p pizzora-auth --lib` 17/0/1; live-PG 22/0 |
| M4.2 | **COMPLETE — OWNER ACCEPTED** | D-3 Argon2id retained; PHC bounds and dummy-hash timing fix accepted; Ktor parity backlog, rehash-on-login, and optional length cap are accepted deferred items (§3.2, §3.6–§3.7) | `0154f2c` (`feat(auth): M4.2 password security hardening`) | §3.1–§3.9; docs `448eb26`; 8 new tests; `cargo test -p pizzora-auth --lib` 25/0/1; live-PG 22/0; Ktor Argon2id fixtures |
| M4.3 | **COMPLETE — OWNER ACCEPTED** | D-5 refresh/session design retained; cleanup/retention deferred with G-7/Q-M4.3-a; Ktor SQL contract execution-proven on shared PG | `91f4d95` (`test(auth): M4.3 refresh-token lifecycle live integration matrix`) | §4.1–§4.11; docs `c39b19e`, `a2bf0e3`; 6 new live tests; hermetic 103/0/28; live-PG 28/0 |
| M4.4 | **COMPLETE — OWNER ACCEPTED** | **OD-15 resolved** (Rust sealed outbox ratified, Ktor frozen); **Q-M4.4-a resolved** (keep multiple active verification/reset tokens, bounded by TTL + rate limits); registration 409 and small timing deltas accepted (§5.10) | `48357f4` (`test(auth): M4.4 recovery, verification and rate-limit live matrix`) | §5.1–§5.11; docs `9709afa`, `6ef3e9a`; 3 new live tests; hermetic 103/0/31; live-PG 31/0 |
| M4.5 | **COMPLETE — OWNER ACCEPTED** | D-6 RBAC retained; Q-M4.5-a–d recorded policy/deferred items; Q-M4.5-e accepted and implemented separately in M4.6.1; admin refresh error semantics documented as cosmetic (§6.8) | `ea1b059` (`test(m4.5): add authorization, IDOR and role-staleness matrices`) | §6.1–§6.9; docs `6ef3e9a`; 3 new live tests; hermetic 103/0/34; live-PG 34/0 |

**Acceptance gate verification.** §13 exit criteria for M4.B and M4.C are satisfied and marked accepted above. §14 unresolved decisions are **accepted deferred work** for closed phases where the documented default is explicitly retained; they are not blocking acceptance gates. OD-15, Q-M4.4-a, and Q-M4.5-e are resolved; Q-M4.5-a–d are retained policies with no code change required. M4.6–M4.9 are tracked in §§7–10b; their reports record acceptance status explicitly. M4.9 is complete and awaiting owner acceptance.

## 16. What this task changed (M4.1–M4.9 to date)

- `docs/RUST_PORT_M4_AUTH_PLAN.md` — retargeted M4 record, updated after each milestone with source/execution evidence.
- `docs/RUST_PORT_M4_AUTH_SCHEMA.md` — documents the **existing** verified schema; hardening proposals remain unexecuted.
- M4.1: `pizzora-auth/src/lib.rs` — JWT/session security matrix (tests only; no production change).
- M4.2: `pizzora-auth/src/password.rs` + `service.rs` — PHC resource guard and unknown-account dummy Argon2 verify (production hardening); `lib.rs` tests.
- M4.3: `pizzora-api/tests/pg18_http_contracts.rs` — refresh lifecycle live matrix (tests only; no production change).
- M4.4: `pizzora-api/tests/pg18_http_contracts.rs` — verification/reset/rate-limit live matrix; `rate_limit.rs`/`unit_tests.rs` — explanatory comment + pinned exclusion invariant (no behavior change). Owner-accepted; OD-15 and Q-M4.4-a resolved.
- M4.5: `pizzora-api/tests/pg18_http_contracts.rs` — privilege-escalation/staff-lifecycle, cross-user IDOR, and role/permission staleness live matrices (tests only; **no production authorization change**).
- M4.6–M4.8: production hardening, test matrices, WebSocket PG-authoritative tickets, database-integrity verification, and reports as recorded in §§7–9 and `docs/RUST_PORT_M4_7_WEBSOCKET_SECURITY_REPORT.md` / `docs/RUST_PORT_M4_8_REPORT.md`.
- M4.9: `pizzora-payments/tests/common/mod.rs` — per-test disposable database isolation (test-only fix for the reproduced outbox-claim flake); `pizzora-api/tests/pg18_m49_cross_cutting.rs` — database-outage fail-closed/recovery and cross-channel logout/reset revocation tests; final report `docs/RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md`. **No production source change.**
- No migration, database schema, CI, Android, Ktor, RustAuth, or SeaORM change. Nothing pushed.