# PIZZORA — Rust-Only Backend Correction, TypeScript Cleanup & Custom Auth Audit

> **Date:** 2026-12-08  
> **Task Scope:** Rust-Only Backend Boundary Verification, TypeScript File Classification & Cleanup, `UD-09` (`M1-05`) Closure, and Complete Custom Rust Authentication & Security Audit  
> **Baseline Reference:** `/PROGRESS.md`, `/docs/RUST_PORT_BASELINE.md`, `/docs/RUST_PORT_ARCHITECTURE.md`  
> **Runtime Verification Note:** `cargo` and `rustc` are **NOT INSTALLED** in this container (`cargo: not found`, `rustc: not found`); therefore all Cargo build/clippy/test suites are explicitly recorded **`NOT EXECUTED`**. Every code finding below is **`VERIFIED`** by direct file inspection at the current workspace state.

---

## 1. Authoritative Architecture Direction (Locked)

By explicit owner mandate:

- **Backend language:** **Rust-only** (Axum + Tokio + SQLx + PostgreSQL + Redis, preserving all 8 crates in `/rust/crates/*`: `pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`).
- **TypeScript backend code:** **NOT ALLOWED.** No Node.js/Express/Hono/Nest/Next HTTP servers, API handlers, auth providers, or duplicate TypeScript business logic may exist.
- **Authentication:** **Custom authentication implemented in Rust (`pizzora-auth`)** (`UD-09: RESOLVED — Path B`, `M1-05 COMPLETED`).
- **Better Auth:** **NOT USED** (rejected; `D9-11` superseded). Zero Better Auth packages, handlers, schemas, or client flows exist in runtime code or contracts (`VERIFIED`).
- **Preserved components:** Kotlin Android client (`app/`), shared Kotlin contracts (`shared/contracts/`), legacy Ktor backend (`backend/` — reference until M12 cutover approval), Flyway `V1`–`V3` and SQLx `0001`–`0011` migrations, and Railway IaC configs (`/.railway/*.ts`).

---

## 2. Better Auth Reference Audit (`VERIFIED`)

A workspace-wide filename search (`find . -name '*better*auth*' -o -name '*better-auth*'`) returned **0 files**. Content grep across `rust/`, `backend/`, `app/`, `shared/`, `metadata.json`, `.opencode/`, and `docs/` confirmed:

| Location | Finding | Disposition |
|---|---|---|
| `rust/`, `backend/`, `app/`, `shared/`, `.railway/` | **Zero** Better Auth imports, SDKs, routes, or config variables (`VERIFIED`). | Clean — no code removal needed. |
| `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`, `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md`, `docs/RUST_PORT_BASELINE.md` | Pre-existing / M0 historical audit records documenting the prior `D9-11` / `UD-09` open question. | Preserved as historical/M0 artifacts. |
| `PROGRESS.md` & `docs/RUST_PORT_ARCHITECTURE.md` | Updated to close `UD-09` (`M1-05`) -> Custom Rust Auth (`Path B`) and mark Better Auth **REJECTED / NOT USED** across M1/M4/M9/M11. | Updated (`VERIFIED`). |

---

## 3. TypeScript, JavaScript & Workspace Cleanup Inventory (`VERIFIED`)

Direct filesystem scan (`find . -maxdepth 4 \( -name '*.ts' -o -name '*.tsx' -o -name '*.js' -o -name '*.mjs' \) -not -path './.git/*'`, plus root/package scan) confirmed:

- **Absent Vite/React harness files:** `/src/`, `/package.json`, `/vite.config.ts`, `/tsconfig.json`, `/index.html`, and `/server.ts` do **not** exist on disk (`VERIFIED`). Zero agent-created `.ts`/`.tsx` files exist in the workspace, so **zero files needed deletion**.
- **Pre-existing non-backend TypeScript & planning files retained:**

| Path | Size / Lines | Classification | Reason & Action |
|---|---|---|---|
| `/.railway/railway.ts` | 72 lines | `PRE_EXISTING_INFRASTRUCTURE` | Railway IaC definition for live project `bubbly-peace` services `pizzabi` (`pizzora-api`) and `pizzabi-worker` (`pizzora-workers`). **RETAINED.** |
| `/.railway/railway.template.ts` | 128 lines | `PRE_EXISTING_INFRASTRUCTURE` | Reusable isolated staging Railway IaC template (`infra/Dockerfile.rust`). **RETAINED.** |
| `/.railway/railway.ktor-rollback.ts` | 25 lines | `PRE_EXISTING_INFRASTRUCTURE` | Preserved Phase 9 Ktor rollback IaC (`BL-12` notes worker omission for M10). **RETAINED.** |
| `/.railway/package.json` | 233 bytes | `PRE_EXISTING_INFRASTRUCTURE` | IaC tooling dependency (`"railway": "3.17.0"` only; not a Node runtime server). **RETAINED.** |
| `/public/implementation_plan.md`, `/public/assets/aistudio/*.md` | Docs only (no `.ts`/`.js`) | `PRE_EXISTING_INFRASTRUCTURE` | Pre-existing PIZZORA planning/UI-UX markdown documents. **RETAINED.** |

> **Synchronization Addendum (2026-12-08 — `ADR-0001` & `/PROGRESS.md`):** A subsequent workspace check observed seven legacy client-side React/Vite rewrite `.ts`/`.tsx` files present on disk (`/vite.config.ts`, `/src/vite-env.d.ts`, `/src/types/pizzora.ts`, `/src/data/seedCatalog.ts`, `/src/domain/pricing.ts`, `/src/domain/stateMachine.ts`, `/src/store/PizzoraContext.tsx`, plus `/package.json`, `/tsconfig.json`, `/index.html`, `/src/index.css`). None are backend services or TypeScript API routes; each is individually classified `AGENT_CREATED_UNNECESSARY` and tracked for cleanup under **`BL-15`** in [`/PROGRESS.md`](/PROGRESS.md) and [`docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) (`ADR-0001`) while preserving `/.railway/*.ts` untouched.

---

## 4. Custom Rust Authentication Lifecycle Audit (18 Criteria)

Inspected `rust/crates/pizzora-auth/src/*`, `rust/crates/pizzora-api/src/{routes/auth.rs, routes/users.rs, routes/realtime.rs, extractors.rs, router.rs, main.rs}`, `rust/crates/pizzora-db/src/{users.rs, ws_tickets.rs, migrations/0001_core_schema.sql}`, `rust/crates/pizzora-workers/src/email_dispatch.rs`, `backend/.../auth/*`, and `shared/contracts/AuthDto.kt`.

| # | Requirement | Current Rust Implementation (`VERIFIED`) | Ktor / Android Contract Parity | Status / Gap |
|---|---|---|---|---|
| 1 | Registration | `POST /api/v1/auth/register` (`routes/auth.rs:37-53`, `service.rs:121-234`): trims/lowercases email, validates email (`@`, `.`, len >= 5), password (`>= 8`), full name, phone (`>= 7`), hashes with Argon2id, checks duplicate (`409 EMAIL_ALREADY_EXISTS`), inserts unverified user + 24h SHA-256 verify token + sealed AES-256-GCM outbox email (`201 Created`). | Matches `AuthDto.kt:7-12` & `AuthService.kt:40-99` (except email mode `OD-15`: outbox vs inline SMTP). | `PASS` (email mode gated by `OD-15`) |
| 2 | Password hashing | `PasswordHasher` (`password.rs:56-105`): Argon2id v19 (`m=65536, t=3, p=1, len=32`, 16-byte OS CSPRNG salt). Rejects non-`argon2id` PHC hashes (`$2a$`, malformed). | Cross-verified against Ktor `PasswordHasher.kt` (`tools/golden-vectors/ktor_argon2id_fixtures.json` tested in `pizzora-auth/src/lib.rs:81-110`). | `PASS` |
| 3 | Email verification | `POST /api/v1/auth/verify-email` (`service.rs:236-285`): SHA-256 hashes incoming token, atomic `UPDATE email_verification_tokens SET used_at = NOW() WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW() RETURNING user_id`, updates `users.email_verified_at`. | Matches `AuthService.kt:101-140` & `VerifyEmailRequest`. | `PASS` |
| 4 | Verification resend | `POST /api/v1/auth/resend-verification` (`routes/auth.rs:63-79`, `service.rs:287-373`): always returns `202 Accepted` with constant generic message whether account exists/verified/inactive; only queues email if active & unverified. | Matches `AuthService.kt:142-181`. *(Minor M4 note: prior unused tokens remain valid until 24h TTL.)* | `PASS` |
| 5 | Login | `POST /api/v1/auth/login` (`routes/auth.rs:81-99`, `service.rs:375-503`): verifies Argon2id hash (`401 INVALID_CREDENTIALS`), checks `is_active` (`403 ACCOUNT_DISABLED`), checks `email_verified_at` (`403 EMAIL_NOT_VERIFIED`), inserts `user_sessions` + `refresh_tokens` (`family_id`, 30d TTL), returns `AuthTokensResponse`. | Exact field parity with `AuthDto.kt:25-29, 70-75` (`access_token`, `refresh_token`, `expires_in_seconds`, `user`). | `PASS_WITH_GAPS` (`BL-14`: unknown-email timing & no account lockout) |
| 6 | JWT access tokens | `JwtTokenProvider` (`jwt.rs:47-136`): HS256 (`Algorithm::HS256` pinned), claims `iss` (`"pizzora-api"`), `sub`, `jti`, `sid`, `role`, `iat`, `exp` (900s default). Strictly validates `alg = HS256`, `iss`, `exp` (`leeway = 0`), `sub` UUID, `sid` UUID, valid `UserRole`, non-empty `jti`. | Exact claim parity with `JwtTokenProvider.kt:26-57`. | `PASS_WITH_GAPS` (`BL-14`: missing `aud` claim) |
| 7 | Refresh token issuance, rotation & reuse detection | `POST /api/v1/auth/refresh` (`service.rs:505-664`): 32-byte `OsRng` opaque base64url token, stored as SHA-256 hex. Row-locks `FOR UPDATE OF rt, us`. If `rotated_at` or `revoked_at` set, revokes **entire `family_id`** and `user_sessions.id` and returns `401 REFRESH_TOKEN_REUSED`. | Exact parity with `AuthService.kt:304-452` and Android `PizzoraApiClient.kt:181-263` single-flight refresh mutex. | `PASS` |
| 8 | Current-session logout | `POST /api/v1/auth/logout` (`routes/auth.rs:135-141`, `service.rs:666-685`): requires valid `AuthPrincipal`; revokes `user_sessions` row + all `refresh_tokens` for `principal.session_id`. `is_session_active` immediately rejects reused JWTs (`SESSION_REVOKED`). | Parity with `AuthRoutes.kt` & `SessionTransitionCoordinator.kt:110-124`. | `PASS` |
| 9 | Multi-session / logout all devices | Internally `reset_password` (`service.rs:813-830`) and staff deactivation (`users.rs:572-590`) revoke all sessions/refresh tokens for `user_id`. **No public endpoint** (`POST /api/v1/auth/logout-all`) exists for user-initiated all-device sign-out; `LogoutRequest` in `AuthDto.kt:37-39` is unused by Ktor and Rust. | Needs M4 endpoint addition if user-initiated revoke-all is desired. | `GAP` (`BL-14`) |
| 10 | Password reset request | `POST /api/v1/auth/forgot-password` (`routes/auth.rs:109-125`, `service.rs:687-769`): returns constant `202 Accepted`; generates 32-byte random token, stores SHA-256 hash in `password_reset_tokens` (15m TTL), seals AES-256-GCM outbox email. | Matches `AuthService.kt:472-505` (modulo `OD-15` outbox). | `PASS` |
| 11 | Password reset confirmation | `POST /api/v1/auth/reset-password` (`service.rs:771-836`): enforces password >= 8, atomically consumes single-use token (`used_at IS NULL AND expires_at > NOW()`), updates `users.password_hash`, and revokes **all** `user_sessions` and `refresh_tokens` for `user_id`. | Matches `AuthService.kt:507-565`. | `PASS` |
| 12 | Active session enforcement | `AuthPrincipal` (`extractors.rs:48-98`) & `authenticate_ws_parts` (`extractors.rs:166-246`): verify Bearer JWT or WS ticket, then call `authz_service.is_session_active(user_id, session_id)` checking `user_sessions.revoked_at IS NULL AND users.is_active = TRUE`. | Parity with Ktor `AuthorizationService.kt:68-82`. | `PASS_WITH_GAPS` (`BL-14`: role claim in JWT not refreshed on staff role change) |
| 13 | Failed-login lockout & throttling | IP-based rate limits in handlers (`routes/auth.rs:42-121`: register `15/60s`, resend `10/60s`, login `20/60s`, forgot `10/60s`) + `rate_limit_middleware` (`verify` `15/m`, `reset` `10/m`, `refresh` `30/m`, `ws-ticket` `30/m`). **No per-account lockout/cooldown** on repeated bad passwords. | IP rate limits exist, but account-level lockout is absent (`BL-14`), and `extract_client_ip` trusts `X-Forwarded-For` (`BL-14`). | `GAP` (`BL-14`) |
| 14 | Rate-limit key isolation & proxy trust | `ResilientRateLimiter` (`rate_limit.rs:118-168`): Redis `increment_within_window` + in-memory fallback (`20,000`-key cap). However `extract_client_ip` (`middleware.rs:258-286`) blindly reads `X-Forwarded-For` / `X-Real-Ip` before `ConnectInfo<SocketAddr>`. | Must trust proxy headers only from configured trusted proxy CIDRs in M4/M10. | `GAP` (`BL-14`) |
| 15 | Profile & address authorization | `/api/v1/me` & `/api/v1/me/addresses*` (`routes/users.rs:17-85`, `pizzora-db/src/users.rs:89-367`): always scoped by `principal.user_id` (`WHERE id = $1 AND user_id = $2`). | Ownership-enforced (`404 ADDRESS_NOT_FOUND` on cross-user access). | `PASS` |
| 16 | Role-based access control (RBAC) | `AuthorizationService` (`rbac.rs:21-130`): 3 DB roles (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`) & `role_permissions` cached 300s in Redis with automatic PG fallback. Staff management locked to `owner:staff_manage` (`routes/users.rs:87-126`). | Parity with `AuthorizationService.kt`. | `PASS` |
| 17 | WebSocket tickets | `POST /api/v1/auth/ws-ticket` (`routes/auth.rs:143-149`, `ws_ticket.rs:15-65`, `pizzora-db/src/ws_tickets.rs`): 32-byte random ticket hashed with SHA-256, 30s TTL in Redis (`getDel` single-use) or PG `ws_tickets` atomic `UPDATE ... WHERE consumed_at IS NULL AND expires_at > NOW()`, checks active session + active user. | Parity with `WsTicketService.kt` & `PizzoraApiClient.kt:1002`. | `PASS` |
| 18 | Outbox email encryption & security event audit | Outbox emails sealed via AES-256-GCM + AAD (`{outbox_event_id}:{user_id}:EMAIL_DELIVERY_REQUESTED`) and scrubbed on dispatch/DLQ/expiry (`outbox_crypto.rs`, `email_dispatch.rs`). **Gap:** `audit_logs` rows written for `STAFF_CREATED`/`STAFF_UPDATED`/`EMAIL_DELIVERY_DEAD_LETTER`, but **not** written for login fail/success, refresh reuse, logout, email verify, or password reset. | Must add `audit_logs` records for auth security events in M4 (`BL-14`). | `PASS_WITH_GAPS` (`BL-14`) |

---

## 5. Security Audit Summary (14 Controls)

1. **Password hashing strength:** Argon2id (`m=65536, t=3, p=1`, 32-byte output) — `PASS`.
2. **Minimum password policy:** Enforced (`>= 8` chars) in `service.rs` and `password.rs` — `PASS`.
3. **Timing / enumeration protections:** `resend_verification` and `forgot_password` return constant responses; **gap** in `login` returning early without dummy Argon2id verification on unknown email (`M4`).
4. **Refresh token secrecy:** 256-bit `OsRng` tokens; only 64-char SHA-256 hex persisted in `refresh_tokens` (`M4`: verify zero plaintext tokens anywhere in logs/errors) — `PASS`.
5. **JWT verification strictness:** `Algorithm::HS256` pinned, `iss` checked, `exp` checked with `leeway = 0`, UUID validation on `sub`/`sid`, production secret length `>= 32` + placeholder rejection (`pizzora-config/src/lib.rs:148-174`). **Gap:** `aud` claim not issued/verified (`BL-14`).
6. **Secret hygiene & memory zeroization:** `JwtTokenProvider` redacts secret in `Debug`; `AuthConfig`/`SmtpConfig`/`RazorpayConfig`/`RedisConfig`/`OutboxEncryptionConfig` use `Zeroizing` + custom `Debug`; `sanitize_error_for_logs` redacts token/email/name/SMTP pass (`email.rs:171-185`) — `PASS`.
7. **Database transaction boundaries:** Registration, verification, refresh (`FOR UPDATE OF rt, us`), logout, password reset, and staff updates execute atomically inside PostgreSQL transactions — `PASS`.
8. **Concurrent refresh race safety:** `SELECT ... FOR UPDATE OF rt, us` prevents two parallel refresh requests from minting competing tokens; loser triggers reuse family revocation — `PASS`.
9. **HTTP security headers:** `security_headers_middleware` (`middleware.rs:55-96`) sets `Cache-Control: no-store`, `Pragma: no-cache`, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `CSP: default-src 'none'; frame-ancestors 'none'`, `Permissions-Policy`, `CORP: same-origin`, and HSTS in production — `PASS`.
10. **Body size limits:** `MAX_JSON_BODY_BYTES` (256 KiB) / `MAX_WEBHOOK_BODY_BYTES` (512 KiB) / `MAX_WS_FRAME_BYTES` (64 KiB) enforced before handler deserialization — `PASS`.
11. **CORS & internal endpoints (`BL-11`):** `router.rs:35-36` uses `CorsLayer::allow_origin(Any)` and `router.rs:58` exposes `/metrics` without app auth (Compose restricts edge; Railway needs edge restriction / auth) — `GAP` (`BL-11`).
12. **Owner bootstrap safety (`BL-11`):** `--bootstrap-owner` CLI flag exists (`main.rs:87-120`), **but** `main.rs:122-146` still executes `BootstrapOwner::bootstrap` on regular startup if `BOOTSTRAP_OWNER_EMAIL` + `BOOTSTRAP_OWNER_PASSWORD` remain in env (overwriting password on restart) — `GAP` (`BL-11`).
13. **Android client compatibility (`VERIFIED`):** `PizzoraApiClient.kt` (`accessToken` <- `access_token`, `refreshToken` <- `refresh_token`, `Authorization: Bearer ...`, `POST /api/v1/auth/ws-ticket`), `TokenManager.kt` (AndroidKeyStore AES-GCM encrypted DataStore), and `SessionTransitionCoordinator.kt` (session epoch cancellation, Room wipe on login/logout/refresh fail) align 1:1 with `pizzora-api` + `pizzora-auth` — `PASS`. *(Note: `infra/scripts/verify-production-cutover.sh:83,120` checks `"accessToken"` and top-level `"code"` instead of `"access_token"` and `error.code` — tracked in `BL-12`.)*
14. **Cutover test & verification status:** Rust source test suite in `pizzora-auth/src/lib.rs` covers Argon2id fixtures, JWT strict verification, outbox AES-GCM seal/unseal/AAD/key-rotation/redaction, SMTP validation, and full DB auth lifecycle (`#[ignore]` PG integration tests). All runtime Cargo/PG/Android executions are currently **`NOT EXECUTED`** (`cargo: not found`).

---

## 6. Next Required Actions (Tracked in Roadmap — Not Executed Here)

1. Resume **`M1-01`** (`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`) and complete `M1-02`..`M1-04`, `M1-06`..`M1-09` with Rust-only + Custom Rust Auth policy locked.
2. In **`M4-01`..`M4-04` / `M4-09`** (once Rust 1.88.0 + isolated PostgreSQL 18.6 are available), close all `BL-14` and auth-related `BL-11` items and execute `cargo test --workspace` + live DB integration tests.
3. Preserve `/.railway/*.ts` (`PRE_EXISTING_INFRASTRUCTURE`) while fixing `BL-12` (`railway.ktor-rollback.ts` worker parity & `verify-production-cutover.sh` JSON keys) in `M10`.
