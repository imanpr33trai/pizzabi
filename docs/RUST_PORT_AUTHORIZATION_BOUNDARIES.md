# PIZZORA — Authentication & Authorization Boundaries (`M1-06`)

> **Task ID:** `M1-06` — Define authentication and authorization boundaries  
> **Date:** 2026-12-08  
> **Modification Scope:** Documentation only (`/docs/RUST_PORT_AUTHORIZATION_BOUNDARIES.md`, `/PROGRESS.md`). Zero `.rs`, `.kt`, `.sql`, `.ts`, `.tsx`, Docker, Railway, or CI files modified or deleted.  
> **Authoritative Architecture Decisions (`AD-01`..`AD-07`, `ADR-0001`):**
> - **Rust-only backend security authority (`AD-01`, `AD-03`):** All HTTP/WebSocket authentication, RBAC enforcement, ownership checks, rate limits, and webhook HMAC verification reside exclusively in Rust (`pizzora-auth`, `pizzora-api`, `pizzora-db`, `pizzora-payments`, `pizzora-config`, `pizzora-workers`). TypeScript backend code is prohibited.
> - **Custom Rust authentication (`AD-02`, `UD-09 / B-01 RESOLVED`):** Identity and token lifecycle are owned by `pizzora-auth` (HS256 JWT + Argon2id + SHA-256 single-use refresh token rotation + 30s single-use WS tickets + PostgreSQL RBAC). **Better Auth is `REJECTED` / NOT USED.**
> - **Legacy Ktor & Android client boundaries (`AD-04`, `AD-05`, `AD-07`):** `backend/` (`AuthorizationService.kt`, `AuthService.kt`, `*Routes.kt`) remains untouched as the reference/rollback backend until cutover; Android (`app/` — `PizzoraApiClient.kt`, `TokenManager.kt`, `SessionTransitionCoordinator.kt`, `WebSocketEventClient.kt`) remains Kotlin/Compose.
> - **Runtime Verification Status:** Static source and contract audit is **`VERIFIED`** across all workspace files inspected; Cargo, PostgreSQL, Redis, and Android runtime checks remain **`NOT_EXECUTED`** (`BL-01`: `cargo`/`rustc` absent in container).

---

## 1. Authentication Architecture (`AD-02`)

This section separates **Implemented Behavior** (currently verified in `rust/crates/pizzora-auth`, `pizzora-api`, `pizzora-db`, `pizzora-config`) from **Documented Target Behavior** (additions/hardening scheduled for `M4` / `M10` under `BL-11` and `BL-14`).

### 1.1 Identity Authority & User Identity Model

| Concern | Implemented Behavior (`VERIFIED`) | Documented Target Behavior (`M4` / `M10`) |
|---|---|---|
| **Identity Authority** | `pizzora-auth::AuthService` backed by PostgreSQL tables `users`, `roles`, `permissions`, `role_permissions`, `staff`, `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, and `ws_tickets` (Redis cache + PG fallback). No external IdP; Better Auth `REJECTED`. | Unchanged (`pizzora-auth` remains sole identity authority; `BL-14` adds auth security audit rows and optional `logout-all`). |
| **Primary User Identity** | `users.id` (UUID), unique trimmed lowercase `email` (`pizzora-auth/src/service.rs:124,380,906`), `password_hash` (`Argon2id`), `full_name`, `phone`, `role_id` (`FK -> roles.id`), `is_active` (bool), `email_verified_at` (nullable `TIMESTAMPTZ`). | Unchanged. |
| **Role Binding** | 1:1 `users.role_id -> roles.id` with fixed seeded enum codes (`0002_seed_rbac_and_settings.sql:4-8`): `CUSTOMER`, `KITCHEN_STAFF`, `OWNER`. `KITCHEN_STAFF` and `OWNER` rows created/managed via staff endpoints also have a row in `staff(user_id, employee_code, role_id, is_active)` (`pizzora-auth/src/service.rs:841-897`, `pizzora-db/src/users.rs:369-610`). | On `PATCH /api/v1/owner/staff/{userId}` (`R-022`), role changes must either revoke active sessions (`user_sessions` + `refresh_tokens`) or re-read live `users.role_id` so downgraded privileges take effect immediately (`BL-14`). |
| **Android Client Identity Storage** | `TokenManager.kt` persists `accessToken`, `refreshToken`, `userProfileJson`, and `sessionEpoch` in Jetpack DataStore encrypted with `AndroidKeyStore` AES-256-GCM (`aesgcm:` prefix; `plain:` allowed only in Robolectric unit tests). `SessionTransitionCoordinator.kt` cancels in-flight coroutines, bumps `sessionEpoch`, and wipes Room cart/notification caches on login/logout/refresh failure. | Unchanged (`M9` verifies against staging Rust backend). |

### 1.2 Password Authentication & Verification

- **Algorithm (`pizzora-auth/src/password.rs:12-15,56-105`):** Argon2id v19 (`m = 65536` KiB, `t = 3`, `p = 1`, `len = 32` bytes, 16-byte `OsRng` salt).
- **Minimum Policy:** `>= 8` characters enforced in `PasswordHasher::hash` (`password.rs:72-76`), rejecting shorter passwords with `400 WEAK_PASSWORD`.
- **PHC Prefix Enforcement:** `PasswordHasher::verify` (`password.rs:88-96`) strictly accepts `$argon2id$` PHC strings and rejects legacy/foreign hashes (`$2a$`, malformed strings). Cross-verified in Rust unit tests against `tools/golden-vectors/ktor_argon2id_fixtures.json` (`pizzora-auth/src/lib.rs:81-110`).
- **Implemented Gap (`BL-14`):** `AuthService::login` (`pizzora-auth/src/service.rs:384-399`) returns `401 INVALID_CREDENTIALS` immediately when the email does not exist without running a dummy Argon2id verification, creating a measurable email-enumeration timing side channel. Furthermore, there is no per-account failed-attempt counter/lockout (`M4-03`).
- **Target (`M4-03`):** Perform constant-time dummy Argon2id hash verify on unknown emails, add per-account progressive cooldown/lockout alongside IP rate limiting, and record login success/failure events in `audit_logs`.

### 1.3 Access-Token Lifecycle (JWT)

- **Signing & Claims (`pizzora-auth/src/jwt.rs:11-136`):**
  - Algorithm strictly pinned to **`HS256`** (`Algorithm::HS256`).
  - Claims: `iss` (default `"pizzora-api"` via `JWT_ISSUER`), `sub` (user UUID), `jti` (token UUID), `sid` (`user_sessions.id` UUID), `role` (`CUSTOMER` | `KITCHEN_STAFF` | `OWNER`), `iat` (epoch secs), `exp` (`iat + JWT_ACCESS_TTL_SECONDS`, default `900s` / 15m).
  - Secret enforcement (`pizzora-config/src/lib.rs:148-174`): `PIZZORA_ENV=production` requires non-empty `JWT_SECRET` `>= 32` chars not matching known dev placeholders (`DEV_DEFAULT_JWT_SECRET`, `"dev-only-change-before-production-32bytes"`, `"changeme"`, `"secret"`). Held in `Zeroizing<String>` and redacted in `Debug`.
  - Strict Verification (`jwt.rs:94-135`): sets `leeway = 0`, requires `exp`, `iss`, `sub`; parses `sub` and `sid` as UUIDs, validates `jti` non-empty, validates `role` against `UserRole`.
- **Implemented vs Target Gaps (`BL-14`):**
  - `aud` claim is **not** currently issued or validated (`jwt.rs:97-101`). Target (`M4-01`): add configurable/canonical `aud` (e.g., `"pizzora-clients"`) with explicit `Validation::set_audience`.
  - `AuthPrincipal` (`extractors.rs:95`) constructs `PizzoraPrincipal.role` from the JWT `role` claim rather than live `users.role_id` (`R-022` stale role window up to 15m unless sessions are revoked on role update).

### 1.4 Refresh-Token Lifecycle, Rotation & Reuse Detection

- **Implemented Behavior (`pizzora-auth/src/service.rs:451-664`):**
  - Opaque 32-byte `OsRng` random secret encoded as unpadded base64url; **only** its 64-char lowercase SHA-256 hex digest (`sha256_hex`) is stored in `refresh_tokens.token_hash`.
  - TTL: `REFRESH_TOKEN_TTL_DAYS` (default `30` days, `pizzora-config/src/lib.rs:185`).
  - Each login creates a new `user_sessions` row (`id = session_id`) and root `refresh_tokens` row with `family_id = new_uuid_v4()`.
  - **Single-Use Rotation & Race Safety:** `POST /api/v1/auth/refresh` (`R-009`) executes inside a PostgreSQL transaction locking the row with `SELECT ... FROM refresh_tokens rt JOIN user_sessions us ... FOR UPDATE OF rt, us` (`service.rs:514-540`). Concurrent refresh callers serialize on this lock; the winner sets `rotated_at = NOW()`, issues a new access JWT + new refresh token under the **same `family_id`** and sets `replaced_by_id`.
  - **Reuse Detection (`service.rs:556-590`):** If `rotated_at.is_some()` or `token_revoked_at.is_some()`, Rust immediately updates **all** rows sharing `family_id` (`revoked_at = NOW()`), revokes the `user_sessions` row, commits the revocation transaction, and returns `401 REFRESH_TOKEN_REUSED`.
  - **Session/Account Checks:** Also verifies `session_revoked_at IS NULL`, `user_is_active == TRUE` (`403 ACCOUNT_DISABLED`), `email_verified_at IS NOT NULL` (`403 EMAIL_NOT_VERIFIED`), and `expires_at > NOW()` (`401 REFRESH_TOKEN_EXPIRED`).
  - **Android Parity:** `PizzoraApiClient.kt:181-263` uses a dedicated `refreshClient` + single-flight `Mutex` (`tokenRefreshMutex`) so parallel `401` calls trigger only one `/auth/refresh` call and avoid spurious reuse detection.
- **Target (`M4` / `BL-14`):** Emit `REFRESH_TOKEN_REUSED` and `SESSION_REVOKED` security rows to `audit_logs` upon detection (currently missing).

### 1.5 Session Revocation & Logout Behavior

| Trigger | Implemented Behavior (`VERIFIED`) | Gap / Target Behavior (`M4`) |
|---|---|---|
| **`POST /api/v1/auth/logout` (`R-012`)** | `routes/auth.rs:135-141`, `service.rs:666-685`: Requires valid `AuthPrincipal`. Revokes **only** `principal.session_id` (`user_sessions.revoked_at = NOW()`) and its active `refresh_tokens`. Returns `200 OK` `MessageResponse`. Next request with that access JWT fails `AuthPrincipal` via `is_session_active` -> `401 SESSION_REVOKED`. | Does not log `USER_LOGOUT` in `audit_logs` (`BL-14`). Target: record audit entry; note `200 OK` matches Android expectation (Ktor had historical `204`/`200` note). |
| **User-Initiated Logout-All** | **NOT IMPLEMENTED.** `LogoutRequest` in `shared/contracts/.../AuthDto.kt` is unused in both Ktor and Rust. | **Target (`BL-14`, `M4-02`):** Add `POST /api/v1/auth/logout-all` (or `all_sessions` handling if coordinated with Android) revoking all `user_sessions` and `refresh_tokens` for `principal.user_id`. |
| **Password Reset (`R-011`)** | `service.rs:813-830`: Atomically sets new `password_hash` and revokes **all** `user_sessions` and `refresh_tokens` for `user_id`. | Add `PASSWORD_RESET_COMPLETED` audit event (`BL-14`). |
| **Staff Deactivation (`R-022`)** | `pizzora-db/src/users.rs:572-590`: When `is_active` transitions to `false`, revokes **all** `user_sessions` and `refresh_tokens` for `target_user_id` and audits `STAFF_UPDATED`. | Also revoke all sessions/refresh tokens when `PATCH /owner/staff/{userId}` mutates `role_id` (`users.rs:532-542`, `BL-14`). |

### 1.6 Password Reset & Email Verification Lifecycles

- **Registration (`R-005`, `POST /api/v1/auth/register`):** Validates trimmed email, password `>= 8`, name, phone `>= 7`; rejects existing email (`409 EMAIL_ALREADY_EXISTS`); inserts unverified `CUSTOMER` user, SHA-256 24h verification token in `email_verification_tokens`, and seals `{to_email, full_name, raw_token}` into `outbox_events` (`EMAIL_DELIVERY_REQUESTED`, AES-256-GCM with AAD `{outbox_event_id}:{user_id}:EMAIL_DELIVERY_REQUESTED`, `outbox_crypto.rs:78-251`). Returns `201 Created`.
- **Email Verification (`R-006`, `POST /api/v1/auth/verify-email`):** SHA-256 hashes token; rejects empty/malformed token (`400 INVALID_TOKEN`); atomic `UPDATE email_verification_tokens SET used_at = NOW() WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW() RETURNING user_id`; if missing/expired -> `400 INVALID_OR_EXPIRED_TOKEN`; sets `users.email_verified_at = COALESCE(email_verified_at, NOW())`.
- **Resend Verification (`R-007`, `POST /api/v1/auth/resend-verification`):** Always returns `202 Accepted` with constant generic `MessageResponse` regardless of whether email exists, is disabled, or is already verified (`service.rs:287-373`); queues encrypted outbox email only when user exists, is active, and is unverified. Prior unconsumed verification tokens remain valid until their 24h TTL.
- **Forgot Password (`R-010`, `POST /api/v1/auth/forgot-password`):** Always returns `202 Accepted` with constant generic `MessageResponse`; for active verified users, stores 15m SHA-256 reset token in `password_reset_tokens` and seals encrypted `EMAIL_DELIVERY_REQUESTED` outbox event (`service.rs:687-769`).
- **Reset Password (`R-011`, `POST /api/v1/auth/reset-password`):** Enforces password `>= 8`, rejects blank token (`400 INVALID_TOKEN`), atomically consumes single-use token (`used_at IS NULL AND expires_at > NOW()`), updates `users.password_hash`, revokes all `user_sessions` and `refresh_tokens`, returns `200 OK`.
- **Pending Behavioral Decision (`OD-15` / `B-06`):** Ktor dispatches verification/reset emails inline via synchronous SMTP during the HTTP call, whereas Rust queues AES-GCM encrypted `EMAIL_DELIVERY_REQUESTED` rows processed asynchronously by `pizzora-workers` (`email_dispatch.rs`). Note `BL-09`: if legacy Ktor `WorkerMain.kt` runs against a Rust-populated outbox, Ktor drops unknown `EMAIL_DELIVERY_REQUESTED` events without sending auth emails.

### 1.7 WebSocket Ticket Lifecycle (`R-013`, `R-085`)

- **Mint (`R-013`, `POST /api/v1/auth/ws-ticket`):** Requires valid `AuthPrincipal`. Generates 32-byte `OsRng` unpadded base64url ticket, stores SHA-256 hash (`30s` TTL via `WS_TICKET_TTL_SECONDS`, `ws_ticket.rs:15-65`) in Redis (`ws_ticket:{hash}` = `{user_id}|{session_id}|{ROLE}`) or falls back to PostgreSQL `ws_tickets(token_hash, user_id, session_id, role_code, expires_at)` (`pizzora-db/src/ws_tickets.rs`). Returns `200 OK` `{ "ticket": "...", "expires_in_seconds": 30 }`.
- **Consume (`R-085`, `GET/WS /ws/v1/events`):** `authenticate_ws_parts` (`extractors.rs:166-199`) prefers `?ticket=`, atomically consumes it via Redis `GETDEL` or PG `UPDATE ws_tickets SET consumed_at = NOW() WHERE token_hash = $1 AND consumed_at IS NULL AND expires_at > NOW() RETURNING ...`, then verifies `authz_service.is_session_active(user_id, session_id)`. Falls back to `Authorization: Bearer <jwt>` when `?ticket=` is omitted (`extractors.rs:201-245`).

### 1.8 Authentication Failure Handling (`ERR-13` Reconciliation)

- **Implemented Rust Behavior (`extractors.rs`, `pizzora-auth`):**
  - Missing or malformed `Authorization: Bearer` header -> `401 UNAUTHORIZED`
  - Malformed, wrong-issuer, bad-signature, or expired access JWT -> `401 INVALID_TOKEN`
  - Revoked session or deactivated user -> `401 SESSION_REVOKED`
  - Missing, expired, or already-consumed `?ticket=` -> `401 INVALID_WS_TICKET`
  - Bad email/password on login -> `401 INVALID_CREDENTIALS`
  - Unknown/malformed refresh token -> `401 INVALID_REFRESH_TOKEN`; expired -> `401 REFRESH_TOKEN_EXPIRED`; rotated/revoked token replay -> `401 REFRESH_TOKEN_REUSED`
  - Disabled user on login/refresh -> `403 ACCOUNT_DISABLED`; unverified email on login/refresh -> `403 EMAIL_NOT_VERIFIED`
  - Malformed verify-email / reset-password token -> `400 INVALID_TOKEN`; expired/used -> `400 INVALID_OR_EXPIRED_TOKEN`
- **Ktor Difference (`ERR-13`):** Ktor `StatusPages status(401)` collapses missing/bad JWT, revoked session, and invalid WS ticket uniformly into `401 UNAUTHORIZED`. Per [`docs/RUST_PORT_ERROR_CONTRACTS.md`](RUST_PORT_ERROR_CONTRACTS.md) (`ERR-13`), Rust's more specific `401` codes are **retained** because Android `PizzoraApiClient.kt` intercepts refresh triggers strictly on HTTP `statusCode == 401`, not on `error.code == "UNAUTHORIZED"`.

---

## 2. Role, Actor & Permission Matrix

### 2.1 Actor Classification

| Actor / Identity | Authority / Source | Scope & Constraints |
|---|---|---|
| **`PUBLIC` / `ANONYMOUS`** | No `AuthPrincipal` | Storefront discovery (`config/public`, `delivery-zones/check`, `slots`, `catalog/categories`, `catalog/menu`), public health/OpenAPI/metrics (`BL-11` on `/metrics`), and unauthenticated auth endpoints (`register`, `verify-email`, `resend-verification`, `login`, `refresh`, `forgot-password`, `reset-password`). |
| **`CUSTOMER`** | `roles.code = 'CUSTOMER'` (`00000000-0000-7000-8000-000000000001`) | Self-registered users. Restricted to customer shopping, own profile/addresses, own orders/cancellations/payment retries, own notifications, and `user:{user_id}` realtime room. |
| **`KITCHEN_STAFF`** | `roles.code = 'KITCHEN_STAFF'` (`00000000-0000-7000-8000-000000000002`) | Created via `POST /api/v1/owner/staff` (`R-021`). Pre-verified active accounts linked to `staff`. Permitted KDS operations (`kds:*`), global order detail/payment reads where role permits, `user:{user_id}` + `kds:kitchen` WS rooms, and **unintended** `/me*` access due to missing `profile:manage` route guard (see §2.2). |
| **`OWNER`** | `roles.code = 'OWNER'` (`00000000-0000-7000-8000-000000000003`) | Bootstrapped via CLI/startup (`BootstrapOwner`) or seeded. Holds **all 22 seeded permissions**, `user:{user_id}` + `kds:kitchen` + `owner:dashboard` WS rooms, and staff/catalog/pricing/order/refund/inventory/recipe/report/audit administration. |
| **`RAZORPAY_WEBHOOK` (`SYSTEM`)** | Raw-body `X-Razorpay-Signature` HMAC-SHA256 (`WebhookService`, `pizzora-payments/src/webhook.rs:32-74`) | External payment gateway S2S caller on `POST /api/v1/webhooks/razorpay` (`R-077`). Authenticated cryptographically using `RAZORPAY_WEBHOOK_SECRET`; audit records stamped `actor_role = "SYSTEM"`. |
| **`INTERNAL_WORKER` / `BOOTSTRAP_OWNER`** | Separate binary `pizzora-workers` (`:8081`) & CLI `--bootstrap-owner` (`pizzora-api/src/main.rs:87-146`) | Workers have direct DB/Redis/SMTP/Razorpay credentials without HTTP Bearer tokens; worker `:8081/health/worker` and `:8081/metrics` are unauthenticated internal endpoints. Startup auto-bootstrap via `BOOTSTRAP_OWNER_*` env vars is a `BL-11` hardening hazard. |

### 2.2 Complete Seeded Permission Matrix (22 Permissions)

Every permission below comes verbatim from `rust/crates/pizzora-db/migrations/0002_seed_rbac_and_settings.sql:11-71` (matching Ktor Flyway `V2__seed_rbac_and_settings.sql`). **Zero unseeded permissions exist or are invented.**

| # | Permission Identifier | Seeded UUID (`0002`) | Intended Action | Allowed Roles (Seeded in `0002`) | Existing Enforcement Location (Rust & Ktor) | Current Rust Status | Known Gaps |
|---:|---|---|---|---|---|---|---|
| 1 | `profile:manage` | `...8100-000000000001` | Read/update own profile & delivery addresses (`/api/v1/me*`) | `CUSTOMER`, `OWNER` *(NOT `KITCHEN_STAFF`)* | **Neither Rust nor Ktor calls `require_permission`** (`routes/users.rs:17-85`; `UsersRoutes.kt:34-72`). Only `AuthPrincipal` + `user_id` scoping enforced. | **`SEEDED_NOT_ENFORCED`** (`PARTIAL`) | `KITCHEN_STAFF` lacks `profile:manage` in `0002` yet can call `/api/v1/me*` because handler omits `require_permission(&state, &principal, "profile:manage")`. Preserve parity or confirm policy in M4. |
| 2 | `cart:manage` | `...8100-000000000002` | Read/replace/validate cart, view coupons, request pricing quote | `CUSTOMER`, `OWNER` | Rust `routes/commerce.rs:27,37,50,60,73`; Ktor `CartRoutes.kt`, `CouponRoutes.kt`, `PricingRoutes.kt`. | **`ENFORCED`** | `POST /cart/validate` (`R-059`) checks permission only (stateless payload validation, no DB ownership needed). |
| 3 | `checkout:create` | `...8100-000000000003` | Place order via `POST /api/v1/checkout` | `CUSTOMER`, `OWNER` | Rust `routes/commerce.rs:88`; Ktor `CheckoutRoutes.kt`. | **`ENFORCED`** | Enforces address ownership (`403`) & user cart scoping. |
| 4 | `orders:read_own` | `...8100-000000000004` | List orders, view order detail, reorder check, read order payment status | `CUSTOMER`, `OWNER` | Rust `routes/orders_payments.rs:39,53,91,256`; Ktor `OrdersRoutes.kt`, `PaymentsRoutes.kt`. | **`ENFORCED`** | On `R-068`/`R-073`, `orders.rs:268` and `payments/src/service.rs:71` block `Customer` on non-owned orders (`403`) while allowing `KitchenStaff`/`Owner`; however `KitchenStaff` lacks `orders:read_own` at route guard so `KitchenStaff` receives `403 MISSING_PERMISSION`. |
| 5 | `orders:cancel_own` | `...8100-000000000005` | Cancel own eligible order (`POST /api/v1/orders/{id}/cancel`) | `CUSTOMER`, `OWNER` | Rust `routes/orders_payments.rs:69`; Ktor `OrdersRoutes.kt`. | **`ENFORCED`** | Enforces ownership for `Customer` (`orders.rs:602`). |
| 6 | `payments:retry_own` | `...8100-000000000006` | Retry payment, report payment attempt failure, verify client Razorpay capture | `CUSTOMER`, `OWNER` | Rust `routes/orders_payments.rs:108,132,149`; Ktor `PaymentsRoutes.kt`. | **`ENFORCED`** | Strict `order.customer_id == principal.user_id` ownership check (`403`) even for `OWNER` on these customer payment flows. |
| 7 | `notifications:read_own` | `...8100-000000000007` | List notifications, mark read / read-all, read/update preferences (`/api/v1/notifications*`) | `CUSTOMER`, `KITCHEN_STAFF`, `OWNER` *(All 3 roles)* | **Neither Rust nor Ktor calls `require_permission`** (`routes/owner_ops.rs:361-420`; `NotificationsRoutes.kt`). Only `AuthPrincipal` + `user_id` scoping enforced. | **`SEEDED_NOT_ENFORCED`** (`PARTIAL`) | All 3 roles are seeded with `notifications:read_own` in `0002`; lacking explicit `require_permission` causes zero privilege escalation today but breaks RBAC explicitness (`BL-14`/M4). |
| 8 | `kds:read` | `...8100-000000000008` | List active/completed kitchen tickets (`GET /api/v1/kds/tickets`) | `KITCHEN_STAFF`, `OWNER` | Rust `routes/kitchen.rs:29`; Ktor `KitchenRoutes.kt`. | **`ENFORCED`** | `query.status` raw `Query<KdsTicketsQuery>` returns plain `text/plain` 400 on bad types (`ERR-12`). |
| 9 | `kds:update_status` | `...8100-000000000009` | Advance kitchen lifecycle (`ack`, `start-prep`, `ready`, `dispatch`, `complete`) | `KITCHEN_STAFF`, `OWNER` | Rust `routes/kitchen.rs:55,80,105,130,155`; Ktor `KitchenRoutes.kt`. | **`ENFORCED`** | Enforces `OrderStateMachine` transitions inside TX (`orders.rs`). |
| 10 | `kds:prioritize` | `...8100-000000000010` | Toggle order kitchen priority (`PATCH /api/v1/kds/orders/{id}/priority`) | `KITCHEN_STAFF`, `OWNER` | Rust `routes/kitchen.rs:180`; Ktor `KitchenRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 11 | `owner:dashboard` | `...8100-000000000011` | Read owner operations dashboard KPIs (`GET /api/v1/owner/dashboard`) | `OWNER` | Rust `routes/owner_ops.rs:65`; Ktor `OwnerRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 12 | `owner:catalog_manage` | `...8100-000000000012` | Manage owner categories, products, variants, crusts, toppings, product images | `OWNER` | Rust `routes/catalog.rs:41..305` (all 19 owner handlers); Ktor `CategoriesRoutes.kt`, `CatalogRoutes.kt`, `ProductImagesRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 13 | `owner:inventory_manage` | `...8100-000000000013` | Read/create/update/adjust ingredients and view ledger (`/api/v1/owner/inventory*`) | `OWNER` | Rust `routes/owner_ops.rs:257,268,284,300,314`; Ktor `InventoryRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 14 | `owner:recipes_manage` | `...8100-000000000014` | Read and overwrite ingredient recipes for variants/crusts/toppings | `OWNER` | Rust `routes/owner_ops.rs:336,347`; Ktor `RecipeRoutes.kt`. | **`ENFORCED`** | Parity verified (`ERR-07` captures error code delta only). |
| 15 | `owner:coupons_manage` | `...8100-000000000015` | List/create/update/delete owner coupons (`/api/v1/owner/coupons*`) | `OWNER` | Rust `routes/commerce.rs:109,120,133,149`; Ktor `CouponRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 16 | `owner:orders_manage` | `...8100-000000000016` | List all store orders & transition any order status (`/api/v1/owner/orders*`) | `OWNER` | Rust `routes/orders_payments.rs:181,205`; Ktor `OwnerRoutes.kt`, `OrdersRoutes.kt`. | **`ENFORCED`** | Allows `OWNER` across all `customer_id` records. |
| 17 | `owner:refund_execute` | `...8100-000000000017` | Initiate/retry manual Razorpay refund (`POST /api/v1/owner/orders/{id}/refund`) | `OWNER` | Rust `routes/orders_payments.rs:231`; Ktor `PaymentsRoutes.kt`. | **`ENFORCED`** | Scopes `idempotency_key` to `owner_refund:{order_id}:{key}`; `audit_logs` records `OWNER_REFUND_*`. |
| 18 | `owner:staff_manage` | `...8100-000000000018` | List/create/update kitchen/owner staff (`/api/v1/owner/staff*`) | `OWNER` | Rust `routes/users.rs:91,102,118`; Ktor `UsersRoutes.kt`. | **`ENFORCED`** | `R-022` role update leaves existing active sessions/JWT valid until 15m TTL expiry (`BL-14`). |
| 19 | `owner:zones_slots_manage` | `...8100-000000000019` | Manage delivery zones & scheduled fulfillment slots | `OWNER` | Rust `routes/owner_ops.rs:90,101,114,130,179,209,222,238`; Ktor `DeliveryZoneRoutes.kt`, `ScheduledSlotRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 20 | `owner:settings_manage` | `...8100-000000000020` | Read/update singleton store settings (`/api/v1/owner/settings`) | `OWNER` | Rust `routes/owner_ops.rs:41,52`; Ktor `RestaurantConfigRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 21 | `owner:reports_read` | `...8100-000000000021` | Read sales and operations reports (`/api/v1/owner/reports/*`) | `OWNER` | Rust `routes/owner_ops.rs:444,457`; Ktor `ReportingRoutes.kt`. | **`ENFORCED`** | Parity verified. |
| 22 | `owner:audit_read` | `...8100-000000000022` | Read paginated immutable audit trail (`/api/v1/owner/audit-logs`) | `OWNER` | Rust `routes/owner_ops.rs:470`; Ktor `AuditRoutes.kt`. | **`ENFORCED`** | Missing auth event audit rows (`BL-14`) & payment mismatch audit row (`BL-07`). |

---

## 3. Complete Route Authorization Matrix (`R-001`..`R-103`)

Every route ID matches [`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`](RUST_PORT_RESPONSIBILITY_MATRIX.md) verbatim. Global body limits (`256 KiB` API JSON / `512 KiB` webhooks) apply to all non-GET/HEAD/OPTIONS routes unless noted (`middleware.rs:110-120`).

### 3.1 Operational & Observability (`R-001`..`R-004`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit / Abuse Control (`rate_limit.rs`) | Ktor vs Rust Differences | Target Hardening (`M4`/`M10`) |
|---|---|---|---|---|---|---|---|
| `R-001` | `GET /api/v1/health/live` | Public (`None`) | None | None | Bypassed (`rate_limit.rs:44`); access-log skipped (`middleware.rs:237`) | Exact auth parity (`service` label diff only) | Keep public for Railway/Docker liveness probes |
| `R-002` | `GET /api/v1/health/ready` | Public (`None`) | None | None (PG/Redis/S3 readiness probes) | Bypassed (`rate_limit.rs:45`) | Exact auth parity | Keep public for readiness probes |
| `R-003` | `GET /api/v1/openapi.json` | Public (`None`) | None | None | Bypassed (`rate_limit.rs:46`) | Exact auth parity (`openapi.rs` sparse stub) | Consider edge/auth policy review if spec restricted in prod |
| `R-004` | `GET /metrics` | Public (`None`) in Rust app (`BL-11`) | None | Exposes process/HTTP/PG/WS gauges | Bypassed (`rate_limit.rs:43`: not `/api/v1/`) | Both Ktor & Rust serve `/metrics` on main app port | **`BL-11` (`M10-10`):** Restrict `/metrics` via network edge, internal port, or bearer/basic scrape guard |

### 3.2 Authentication & WS Ticket Exchange (`R-005`..`R-013`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit / Abuse Control | Ktor vs Rust Differences | Target Hardening (`M4`/`M10`) |
|---|---|---|---|---|---|---|---|
| `R-005` | `POST /api/v1/auth/register` | Public (`None`) | Assigns `CUSTOMER` role only (`service.rs:144`) | Uniqueness on lowercased `email` (`409 EMAIL_ALREADY_EXISTS`) | Handler IP limit `15 / 60s` (`auth_register`, `routes/auth.rs:42-49`); global group skipped | `OD-15`: Rust uses encrypted async outbox vs Ktor inline SMTP | **`BL-14`:** Trusted proxy CIDRs for `extract_client_ip`, audit row on register |
| `R-006` | `POST /api/v1/auth/verify-email` | Public (`None`) + 32B verify token | None | Single-use SHA-256 token matches `user_id` (`used_at IS NULL AND expires_at > NOW()`) | Global group `auth_verify`: `15 / 60s` (`rate_limit.rs:64`) | Parity | **`BL-14`:** Record `EMAIL_VERIFIED` audit log |
| `R-007` | `POST /api/v1/auth/resend-verification` | Public (`None`) | None | Constant `202` response; dispatches only if active & unverified | Handler IP limit `10 / 60s` (`auth_resend`, `routes/auth.rs:68-75`) | `OD-15` async outbox vs inline SMTP | **`BL-14`:** Trusted proxy CIDRs; optionally invalidate prior unused verify tokens |
| `R-008` | `POST /api/v1/auth/login` | Public (`None`) + email/password | Any active verified role (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`) | Verifies Argon2id hash, `is_active = TRUE`, `email_verified_at IS NOT NULL` | Handler IP limit `20 / 60s` (`auth_login`, `routes/auth.rs:86-93`) | Parity on payload (`aud` missing in JWT) | **`BL-14` (`M4-01`/`M4-03`):** Per-account failed-login lockout, dummy Argon2id on unknown email, JWT `aud`, login `audit_logs` |
| `R-009` | `POST /api/v1/auth/refresh` | Public + opaque 32B refresh token | Preserves user's live DB role on new JWT (`service.rs:519,619`) | `FOR UPDATE OF rt, us`; checks active user/session, expiry, and `family_id` reuse revocation | Global group `auth_refresh`: `30 / 60s` (`rate_limit.rs:74`) | Refresh already reads live `users.role_id` (`service.rs:519`), unlike access JWT | **`BL-14`:** Emit `REFRESH_TOKEN_REUSED` / `SESSION_REVOKED` audit logs; JWT `aud` |
| `R-010` | `POST /api/v1/auth/forgot-password` | Public (`None`) | None | Constant `202` response; creates 15m SHA-256 reset token only if active verified user | Handler IP limit `10 / 60s` (`auth_forgot`, `routes/auth.rs:114-121`) | `OD-15` async outbox vs inline SMTP | **`BL-14`:** Trusted proxy CIDRs + reset-request audit event (without PII leak) |
| `R-011` | `POST /api/v1/auth/reset-password` | Public (`None`) + 32B reset token | None | Single-use reset token -> updates password and revokes **all** `user_sessions` & `refresh_tokens` | Global group `auth_reset`: `10 / 60s` (`rate_limit.rs:69`) | Parity | **`BL-14`:** Emit `PASSWORD_RESET_COMPLETED` audit event |
| `R-012` | `POST /api/v1/auth/logout` | `AuthPrincipal` (Bearer JWT + active DB session) | Any authenticated active role | Revokes `principal.session_id` + its `refresh_tokens` | Global group `api`: `240 / 60s` (`rate_limit.rs:109`) | Rust returns `200 OK`; matches Android | **`BL-14` (`M4-02`):** Add `POST /api/v1/auth/logout-all` and logout audit event |
| `R-013` | `POST /api/v1/auth/ws-ticket` | `AuthPrincipal` (Bearer JWT + active DB session) | Any authenticated active role | Binds ticket to `principal.user_id`, `principal.session_id`, `principal.role` (`30s` TTL) | Global group `auth_ws_ticket`: `30 / 60s` (`rate_limit.rs:79`) | `ERR-13`: Rust distinguishes `INVALID_TOKEN` / `SESSION_REVOKED` vs Ktor `UNAUTHORIZED` | Maintain Redis primary + PG fallback single-use guarantee |

### 3.3 Customer Profile, Addresses & Owner Staff (`R-014`..`R-022`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-014` | `GET /api/v1/me` | `AuthPrincipal` | **None checked** (`profile:manage` seeded in `0002` only) | Strict `WHERE u.id = principal.user_id` | `api` (`240 / 60s`) | Identical omission of `requirePermission("profile:manage")` in both stacks | Decide whether to enforce `profile:manage` (`M4`) or retain staff `/me` read parity |
| `R-015` | `PATCH /api/v1/me` | `AuthPrincipal` | **None checked** (`profile:manage` seeded only) | Strict `WHERE id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Same as `R-014` |
| `R-016` | `GET /api/v1/me/addresses` | `AuthPrincipal` | **None checked** (`profile:manage` seeded only) | Strict `WHERE user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Same as `R-014` |
| `R-017` | `POST /api/v1/me/addresses` | `AuthPrincipal` | **None checked** (`profile:manage` seeded only) | Inserts with `user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Same as `R-014` |
| `R-018` | `PATCH /api/v1/me/addresses/{id}` | `AuthPrincipal` | **None checked** (`profile:manage` seeded only) | Strict `WHERE id = $1 AND user_id = $2` -> `404 ADDRESS_NOT_FOUND` on foreign address | `api` (`240 / 60s`) | Identical `404` masking in both stacks | Same as `R-014` |
| `R-019` | `DELETE /api/v1/me/addresses/{id}` | `AuthPrincipal` | **None checked** (`profile:manage` seeded only) | Strict `WHERE id = $1 AND user_id = $2` -> `404 ADDRESS_NOT_FOUND` on foreign address | `api` (`240 / 60s`) | Identical to Ktor | Same as `R-014` |
| `R-020` | `GET /api/v1/owner/staff` | `AuthPrincipal` | `owner:staff_manage` (`OWNER` only) | Global staff roster | `ops` (`240 / 60s`) | Parity verified | Parity maintained |
| `R-021` | `POST /api/v1/owner/staff` | `AuthPrincipal` | `owner:staff_manage` (`OWNER` only) | Rejects `CUSTOMER` role (`400 INVALID_STAFF_ROLE`) & `OWNER` unless allowed by `users.rs` (`INVALID_STAFF_ROLE` only permits `KITCHEN_STAFF` / `OWNER`? Checked: `pizzora-db/src/users.rs:398` rejects non-staff) | `ops` (`240 / 60s`) | Parity verified; records `STAFF_CREATED` audit | Parity maintained |
| `R-022` | `PATCH /api/v1/owner/staff/{userId}` | `AuthPrincipal` | `owner:staff_manage` (`OWNER` only) | Revokes all `user_sessions` + `refresh_tokens` ONLY when `is_active = false`; audits `STAFF_UPDATED` | `ops` (`240 / 60s`) | Both Ktor & Rust omit session revocation when changing `role_id` alone | **`BL-14` (`M4-08`):** Revoke all sessions on `role_id` mutation or verify live `users.role_id` per request |

### 3.4 Storefront Config, Delivery Zones & Scheduled Slots (`R-023`..`R-035`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-023` | `GET /api/v1/config/public` | Public (`None`) | None | Singleton `restaurant_settings.id = 1` (public subset) | `public` (`300 / 60s`) | Parity verified | None |
| `R-024` | `GET /api/v1/owner/settings` | `AuthPrincipal` | `owner:settings_manage` (`OWNER`) | Singleton store config (`id = 1`) | `ops` (`240 / 60s`) | Rust returns `404 RESTAURANT_SETTINGS_MISSING` if row 1 absent | None |
| `R-025` | `PUT /api/v1/owner/settings` | `AuthPrincipal` | `owner:settings_manage` (`OWNER`) | Singleton store config (`FOR UPDATE`); audits `RESTAURANT_SETTINGS_UPDATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-026` | `GET /api/v1/delivery-zones/check` | Public (`None`) | None | Active zone lookup by `?pincode=` | `public` (`300 / 60s`) | Parity verified | None |
| `R-027` | `GET /api/v1/owner/delivery-zones` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Global store delivery zones | `ops` (`240 / 60s`) | Parity verified | None |
| `R-028` | `POST /api/v1/owner/delivery-zones` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Audits zone creation | `ops` (`240 / 60s`) | `ERR-09` (`INVALID_ETA` vs `INVALID_ESTIMATED_MINS`) | Parity in M5 |
| `R-029` | `PATCH /api/v1/owner/delivery-zones/{id}` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Audits zone update | `ops` (`240 / 60s`) | `ERR-09` (`ZONE_NOT_FOUND` vs `DELIVERY_ZONE_NOT_FOUND`) | Parity in M5 |
| `R-030` | `DELETE /api/v1/owner/delivery-zones/{id}` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Audits zone deletion | `ops` (`240 / 60s`) | Parity verified | None |
| `R-031` | `GET /api/v1/slots` | Public (`None`) | None | Public active upcoming slots | `public` (`300 / 60s`) | Rust also accepts `?fulfillment_type=` alias | None |
| `R-032` | `GET /api/v1/owner/slots` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Global store slots | `ops` (`240 / 60s`) | Parity verified | None |
| `R-033` | `POST /api/v1/owner/slots` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Audits slot creation | `ops` (`240 / 60s`) | Parity verified | None |
| `R-034` | `PATCH /api/v1/owner/slots/{id}` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Audits slot update | `ops` (`240 / 60s`) | Parity verified | None |
| `R-035` | `DELETE /api/v1/owner/slots/{id}` | `AuthPrincipal` | `owner:zones_slots_manage` (`OWNER`) | Checks active reservations/orders; audits slot deletion | `ops` (`240 / 60s`) | Parity verified | None |

### 3.5 Catalog, Categories, Modifiers & Product Images (`R-036`..`R-056`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-036` | `GET /api/v1/catalog/categories` | Public (`None`) | None | Active categories only | `public` (`300 / 60s`) | Parity verified | None |
| `R-037` | `GET /api/v1/catalog/menu` | Public (`None`) | None | Active catalog & Phase 8 modifiers | `public` (`300 / 60s`) | Parity verified | None |
| `R-038` | `GET /api/v1/owner/categories` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | All categories | `ops` (`240 / 60s`) | Parity verified | None |
| `R-039` | `POST /api/v1/owner/categories` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits `CATEGORY_CREATED` | `ops` (`240 / 60s`) | `ERR-09` (`CATEGORY_EXISTS` vs `CATEGORY_NAME_EXISTS`) | Error code alignment (`M5`) |
| `R-040` | `PATCH /api/v1/owner/categories/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits `CATEGORY_UPDATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-041` | `DELETE /api/v1/owner/categories/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits delete/deactivate | `ops` (`240 / 60s`) | `ERR-08`: soft-deactivate `204` vs Ktor `409 CATEGORY_IN_USE` | Reconcile in M5 |
| `R-042` | `GET /api/v1/owner/products` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | All products & images | `ops` (`240 / 60s`) | Parity verified | None |
| `R-043` | `POST /api/v1/owner/products` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits product creation | `ops` (`240 / 60s`) | Parity verified | None |
| `R-044` | `PATCH /api/v1/owner/products/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits product update | `ops` (`240 / 60s`) | Parity verified | None |
| `R-045` | `DELETE /api/v1/owner/products/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits product delete/deactivate | `ops` (`240 / 60s`) | Parity verified | None |
| `R-046` | `POST /api/v1/owner/products/{id}/variants` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits variant creation | `ops` (`240 / 60s`) | `ERR-09` (`VARIANT_EXISTS` vs `VARIANT_SIZE_EXISTS`) | Error code alignment (`M5`) |
| `R-047` | `PATCH /api/v1/owner/variants/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits variant update | `ops` (`240 / 60s`) | Parity verified | None |
| `R-048` | `GET /api/v1/owner/crusts` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | All crust options | `ops` (`240 / 60s`) | Parity verified | None |
| `R-049` | `POST /api/v1/owner/crusts` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits crust creation | `ops` (`240 / 60s`) | `ERR-09` (`CRUST_EXISTS` vs `CRUST_NAME_EXISTS`) | Error code alignment (`M5`) |
| `R-050` | `PATCH /api/v1/owner/crusts/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits crust update | `ops` (`240 / 60s`) | Parity verified | None |
| `R-051` | `GET /api/v1/owner/toppings` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | All toppings | `ops` (`240 / 60s`) | Parity verified | None |
| `R-052` | `POST /api/v1/owner/toppings` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits topping creation | `ops` (`240 / 60s`) | `ERR-09` (`TOPPING_EXISTS` vs `TOPPING_NAME_EXISTS`) | Error code alignment (`M5`) |
| `R-053` | `PATCH /api/v1/owner/toppings/{id}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Audits topping update | `ops` (`240 / 60s`) | Parity verified | None |
| `R-054` | `POST /api/v1/owner/products/{id}/images/presign` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Verifies product exists; creates scoped `product_images` (`PENDING`, `uploaded_by = principal.user_id`); validates key safety (`StorageKeyValidator`); audits `PRODUCT_IMAGE_PRESIGNED` | `ops` (`240 / 60s`) | Parity verified | Ensure S3 presigned URLs stay short-lived |
| `R-055` | `POST /api/v1/owner/products/{id}/images/confirm` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Verifies `image_id` belongs to `product_id`, inspects S3 magic bytes (`422 INVALID_IMAGE_SIGNATURE` if spoofed), audits `PRODUCT_IMAGE_CONFIRMED`/`REJECTED` | `ops` (`240 / 60s`) | Parity verified | Parity maintained |
| `R-056` | `DELETE /api/v1/owner/products/{id}/images/{imgId}` | `AuthPrincipal` | `owner:catalog_manage` (`OWNER`) | Verifies `imgId` belongs to `product_id`; marks `DELETED`; audits `PRODUCT_IMAGE_DELETED` | `ops` (`240 / 60s`) | Parity verified | Parity maintained |

### 3.6 Cart, Coupons, Pricing Quote & Checkout (`R-057`..`R-066`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-057` | `GET /api/v1/cart` | `AuthPrincipal` | `cart:manage` (`CUSTOMER`, `OWNER`) | Strict `carts.user_id = principal.user_id` | `api` (`240 / 60s`) | Parity verified | None |
| `R-058` | `PUT /api/v1/cart` | `AuthPrincipal` | `cart:manage` (`CUSTOMER`, `OWNER`) | Strict `carts.user_id = principal.user_id` | `api` (`240 / 60s`) | `BL-08`: Rust extra half-and-half & active checks | Align in `M5-02`/`M5-03` |
| `R-059` | `POST /api/v1/cart/validate` | `AuthPrincipal` | `cart:manage` (`CUSTOMER`, `OWNER`) | Stateless validation of supplied payload against public catalog (no DB cart write) | `api` (`240 / 60s`) | Parity verified | None |
| `R-060` | `GET /api/v1/coupons/available` | `AuthPrincipal` | `cart:manage` (`CUSTOMER`, `OWNER`) | Filters per-user usage/reservation caps for `principal.user_id` | `api` (`240 / 60s`) | Parity verified (`ERR-12` raw query on `subtotal_paise`) | Wrap query in `ValidatedQuery` (`ERR-12`) |
| `R-061` | `POST /api/v1/pricing/quote` | `AuthPrincipal` | `cart:manage` (`CUSTOMER`, `OWNER`) | Checks saved `address_id` ownership (`403 FORBIDDEN` in `services/pricing.rs:110-115`), loads `principal.user_id` cart if omitted | `api` (`240 / 60s`) | `ERR-02` (`EMPTY_CART`/`DELIVERY_MIN_ORDER_NOT_MET` omitted), `UD-10` server quote | Close `ERR-02` & `UD-10` in M5 |
| `R-062` | `POST /api/v1/checkout` | `AuthPrincipal` | `checkout:create` (`CUSTOMER`, `OWNER`) | Scopes idempotency, cart (`principal.user_id`), saved `address_id` ownership (`403 FORBIDDEN`, `checkout.rs:173`), per-user coupon limits; audits checkout | **`checkout_payments` (`80 / 60s`)** | Recompute-all totals server-side; parity structure verified | Close `B-09`/`UD-10` before staging signoff |
| `R-063` | `GET /api/v1/owner/coupons` | `AuthPrincipal` | `owner:coupons_manage` (`OWNER`) | All store coupons | `ops` (`240 / 60s`) | Parity verified | None |
| `R-064` | `POST /api/v1/owner/coupons` | `AuthPrincipal` | `owner:coupons_manage` (`OWNER`) | Audits `COUPON_CREATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-065` | `PATCH /api/v1/owner/coupons/{id}` | `AuthPrincipal` | `owner:coupons_manage` (`OWNER`) | Audits `COUPON_UPDATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-066` | `DELETE /api/v1/owner/coupons/{id}` | `AuthPrincipal` | `owner:coupons_manage` (`OWNER`) | Audits delete/deactivate | `ops` (`240 / 60s`) | Parity verified | None |

### 3.7 Orders, Reorder & Razorpay Payments (`R-067`..`R-078`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-067` | `GET /api/v1/orders` | `AuthPrincipal` | `orders:read_own` (`CUSTOMER`, `OWNER`) | Strict `WHERE customer_id = principal.user_id` | `api` (`240 / 60s`) | Parity (`ERR-12` raw query `limit`) | `ValidatedQuery` (`M6`) |
| `R-068` | `GET /api/v1/orders/{id}` | `AuthPrincipal` | `orders:read_own` (`CUSTOMER`, `OWNER`) | `Customer` blocked with `403 FORBIDDEN` if `order.customer_id != principal.user_id` (`orders.rs:268`); `Owner` allowed across orders | `api` (`240 / 60s`) | `KITCHEN_STAFF` lacks `orders:read_own` at route check -> `403 MISSING_PERMISSION` | Parity maintained |
| `R-069` | `POST /api/v1/orders/{id}/reorder` | `AuthPrincipal` | `orders:read_own` + flag `PIZZORA_FEATURE_REORDER` | Same `Customer` ownership check (`403 FORBIDDEN` `orders.rs:301`); read-only against catalog | `api` (`240 / 60s`) | `BL-05` parity gaps & `ERR-06` (`404` vs `400 FEATURE_DISABLED`) | Fix `BL-05` & `ERR-06` (`M6-04`) |
| `R-070` | `POST /api/v1/orders/{id}/cancel` | `AuthPrincipal` | `orders:cancel_own` (`CUSTOMER`, `OWNER`) | `Customer` blocked with `403 FORBIDDEN` if `order.customer_id != principal.user_id` (`orders.rs:602`); state transition check; audits cancel | `api` (`240 / 60s`) | Parity structure verified | Runtime PG tests (`M6`) |
| `R-071` | `GET /api/v1/owner/orders` | `AuthPrincipal` | `owner:orders_manage` (`OWNER`) | Global store orders | `ops` (`240 / 60s`) | Parity verified (`ERR-12` raw query) | `ValidatedQuery` (`M6`) |
| `R-072` | `PATCH /api/v1/owner/orders/{id}/status` | `AuthPrincipal` | `owner:orders_manage` (`OWNER`) | Global order status transition via `OrderStateMachine`; audits `ORDER_STATUS_CHANGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-073` | `GET /api/v1/orders/{id}/payment` | `AuthPrincipal` | `orders:read_own` (`CUSTOMER`, `OWNER`) | `Customer` blocked with `403 FORBIDDEN` if `detail.customer_id != principal.user_id` (`pizzora-payments/src/service.rs:71`) | `api` (`240 / 60s`) | Exact parity | None |
| `R-074` | `POST /api/v1/orders/{id}/payments/retry` | `AuthPrincipal` | `payments:retry_own` (`CUSTOMER`, `OWNER`) | Strict `order.customer_id == principal.user_id` (`403 FORBIDDEN` even for `OWNER`); audits `PAYMENT_RETRY_INITIATED` | **`checkout_payments` (`80 / 60s`)** | Exact parity; `B-09` crash-window/client idempotency open | Close `B-09` (`M6`/`M9`) |
| `R-075` | `POST /api/v1/orders/{id}/payments/fail` | `AuthPrincipal` | `payments:retry_own` (`CUSTOMER`, `OWNER`) | Strict `order.customer_id == principal.user_id` (`403 FORBIDDEN`); audits `PAYMENT_ATTEMPT_FAILED` | **`checkout_payments` (`80 / 60s`)** | Exact parity | None |
| `R-076` | `POST /api/v1/payments/razorpay/verify` | `AuthPrincipal` | `payments:retry_own` (`CUSTOMER`, `OWNER`) | Verifies Razorpay checkout HMAC (`PAYMENT_SIGNATURE_INVALID` audited); strict `order.customer_id == principal.user_id` (`403`, `capture.rs:67-79`) | **`checkout_payments` (`80 / 60s`)** | **`BL-07` (`ERR-14`):** `capture.rs:121` omits `PAYMENT_AMOUNT_MISMATCH` audit row | **`BL-07` (`M6-06`):** Write audit row before returning `409` |
| `R-077` | `POST /api/v1/webhooks/razorpay` | Public + **raw-body HMAC-SHA256** (`X-Razorpay-Signature`) | `SYSTEM` webhook actor (`WebhookService`) | Signature checked on raw `Bytes` (`MAX_WEBHOOK_BODY_BYTES = 512 KiB`) **before JSON parse**; invalid sig audited (`RAZORPAY_WEBHOOK_INVALID_SIGNATURE`) + `401`; event dedup in `payment_events` | **`webhooks` (`120 / 60s`)** | Same `BL-07` missing `PAYMENT_AMOUNT_MISMATCH` audit row via `capture.rs` | **`BL-07` (`M6-07`):** Fix `capture.rs` audit insert |
| `R-078` | `POST /api/v1/owner/orders/{id}/refund` | `AuthPrincipal` | `owner:refund_execute` (`OWNER`) | Global order refund (`owner_refund:{order_id}:{idemp_key}`); audits `OWNER_REFUND_*` | `ops` (`240 / 60s`) | Parity verified | Sandbox runtime test (`M6`) |

### 3.8 Notifications & Preferences (`R-079`..`R-083`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-079` | `GET /api/v1/notifications` | `AuthPrincipal` | **None checked** (`notifications:read_own` seeded for all 3 roles) | Strict `WHERE user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor (`ERR-12` raw query) | Add explicit `require_permission` + `ValidatedQuery` (`M4`/`M8`) |
| `R-080` | `POST /api/v1/notifications/{id}/read` | `AuthPrincipal` | **None checked** (`notifications:read_own` seeded only) | Strict `WHERE id = $1 AND user_id = $2` | `api` (`240 / 60s`) | Identical to Ktor | Add explicit `require_permission` (`M4`) |
| `R-081` | `POST /api/v1/notifications/read-all` | `AuthPrincipal` | **None checked** (`notifications:read_own` seeded only) | Strict `WHERE user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Add explicit `require_permission` (`M4`) |
| `R-082` | `GET /api/v1/notifications/preferences` | `AuthPrincipal` | **None checked** (`notifications:read_own` seeded only) | Strict `WHERE user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Add explicit `require_permission` (`M4`) |
| `R-083` | `PUT /api/v1/notifications/preferences` | `AuthPrincipal` | **None checked** (`notifications:read_own` seeded only) | Strict `WHERE user_id = principal.user_id` | `api` (`240 / 60s`) | Identical to Ktor | Add explicit `require_permission` (`M4`) |

### 3.9 Realtime Replay & WebSocket (`R-084`..`R-085`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-084` | `GET /api/v1/events/replay` | `AuthPrincipal` | Any active authenticated role; **room-filtered by role** | `Customer`: only events whose `orders.customer_id == principal.user_id`; `KitchenStaff`/`Owner`: global KDS/ops feed; **all** roles strip internal worker commands (`realtime.rs:29-42,188-255`) | `api` (`240 / 60s`) | Parity verified (`ERR-12` raw query) | `ValidatedQuery` (`M8`) |
| `R-085` | `GET/WS /ws/v1/events` | `authenticate_ws_parts` (prefers 30s single-use `?ticket=`, fallback Bearer JWT) + active session/user check | Any active authenticated role; **room-bound on register** (`realtime.rs:52-66`) | `Customer` -> `user:{id}`; `KitchenStaff` -> `user:{id}`, `kds:kitchen`; `Owner` -> `user:{id}`, `kds:kitchen`, `owner:dashboard`; internal worker commands never broadcast; max inbound frame `64 KiB` | **Unthrottled** (`rate_limit.rs:43`: path does not start with `/api/v1/`); ticket minting limited (`30/60s`) | `ERR-14`: closes with `Close(None)` vs Ktor `CloseReason` | Add WS upgrade rate limit / connection cap, close reason codes (`ERR-14`), & periodic session/role check (`BL-14`) |

### 3.10 Kitchen Display System (`R-086`..`R-092`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-086` | `GET /api/v1/kds/tickets` | `AuthPrincipal` | `kds:read` (`KITCHEN_STAFF`, `OWNER`) | Store-wide kitchen queue | `ops` (`240 / 60s`) | `ERR-09` (`INVALID_STATUS` vs `INVALID_STATUS_FILTER`), `ERR-12` raw query | Align error code + `ValidatedQuery` (`M8`) |
| `R-087` | `POST /api/v1/kds/orders/{id}/ack` | `AuthPrincipal` | `kds:update_status` (`KITCHEN_STAFF`, `OWNER`) | Store-wide order; `OrderStateMachine`; audits `KITCHEN_ACKNOWLEDGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-088` | `POST /api/v1/kds/orders/{id}/start-prep` | `AuthPrincipal` | `kds:update_status` (`KITCHEN_STAFF`, `OWNER`) | `OrderStateMachine`; audits `ORDER_STATUS_CHANGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-089` | `POST /api/v1/kds/orders/{id}/ready` | `AuthPrincipal` | `kds:update_status` (`KITCHEN_STAFF`, `OWNER`) | `OrderStateMachine`; audits `ORDER_STATUS_CHANGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-090` | `POST /api/v1/kds/orders/{id}/dispatch` | `AuthPrincipal` | `kds:update_status` (`KITCHEN_STAFF`, `OWNER`) | `OrderStateMachine`; audits `ORDER_STATUS_CHANGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-091` | `POST /api/v1/kds/orders/{id}/complete` | `AuthPrincipal` | `kds:update_status` (`KITCHEN_STAFF`, `OWNER`) | `OrderStateMachine`; audits `ORDER_STATUS_CHANGED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-092` | `PATCH /api/v1/kds/orders/{id}/priority` | `AuthPrincipal` | `kds:prioritize` (`KITCHEN_STAFF`, `OWNER`) | Store-wide order; audits priority change | `ops` (`240 / 60s`) | Parity verified | None |

### 3.11 Owner Dashboard, Inventory, Recipes, Reports & Audit Logs (`R-093`..`R-103`)

| Route ID | Method & Path | Auth Requirement | Required Role / Permission | Ownership / Resource Check | Rate Limit Group | Ktor vs Rust Differences | Target Hardening |
|---|---|---|---|---|---|---|---|
| `R-093` | `GET /api/v1/owner/dashboard` | `AuthPrincipal` | `owner:dashboard` (`OWNER`) | Store-wide KPIs | `ops` (`240 / 60s`) | Parity verified | None |
| `R-094` | `GET /api/v1/owner/inventory` | `AuthPrincipal` | `owner:inventory_manage` (`OWNER`) | Store-wide inventory | `ops` (`240 / 60s`) | Parity verified | None |
| `R-095` | `POST /api/v1/owner/inventory` | `AuthPrincipal` | `owner:inventory_manage` (`OWNER`) | Audits `INGREDIENT_CREATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-096` | `PATCH /api/v1/owner/inventory/{id}` | `AuthPrincipal` | `owner:inventory_manage` (`OWNER`) | Audits `INGREDIENT_UPDATED` | `ops` (`240 / 60s`) | Parity verified | None |
| `R-097` | `POST /api/v1/owner/inventory/adjust` | `AuthPrincipal` | `owner:inventory_manage` (`OWNER`) | Idempotent ledger via `operation_id`; audits `INVENTORY_ADJUSTED` | `ops` (`240 / 60s`) | `BL-06` (`reason` default) | Fix `BL-06` (`M8-11`) |
| `R-098` | `GET /api/v1/owner/inventory/ledger` | `AuthPrincipal` | `owner:inventory_manage` (`OWNER`) | Store-wide ledger | `ops` (`240 / 60s`) | `ERR-12` raw query | `ValidatedQuery` (`M8`) |
| `R-099` | `GET /api/v1/owner/recipes` | `AuthPrincipal` | `owner:recipes_manage` (`OWNER`) | Store-wide recipe bindings | `ops` (`240 / 60s`) | Parity verified | None |
| `R-100` | `PUT /api/v1/owner/recipes` | `AuthPrincipal` | `owner:recipes_manage` (`OWNER`) | Audits `RECIPE_UPDATED` | `ops` (`240 / 60s`) | `ERR-07` error codes & dup ingredient handling | Resolve in `M8-11` |
| `R-101` | `GET /api/v1/owner/reports/sales` | `AuthPrincipal` | `owner:reports_read` (`OWNER`) | Store-wide financial/sales aggregates | `ops` (`240 / 60s`) | Extra `CouponRoiDto` fields (`R-101`), `ERR-12` raw query | `ValidatedQuery` (`M8`) |
| `R-102` | `GET /api/v1/owner/reports/operations` | `AuthPrincipal` | `owner:reports_read` (`OWNER`) | Store-wide ops metrics | `ops` (`240 / 60s`) | `ERR-12` raw query | `ValidatedQuery` (`M8`) |
| `R-103` | `GET /api/v1/owner/audit-logs` | `AuthPrincipal` | `owner:audit_read` (`OWNER`) | Store-wide immutable audit feed | `ops` (`240 / 60s`) | `ERR-12` raw query | `ValidatedQuery` (`M8`) |

### 3.12 Global Fallbacks & Internal Worker Surface

- **`json_not_found` / `json_method_not_allowed` (`router.rs:20-32,304-305`):** Public unauthenticated catch-alls returning `404 NOT_FOUND` and `405 METHOD_NOT_ALLOWED` as `ApiErrorEnvelope` with `X-Request-Id`.
- **`pizzora-workers` HTTP (`pizzora-workers/src/http.rs`, `:8081`):** `GET /health/worker` and `GET /metrics` bind unauthenticated on worker health port; must remain isolated on private/internal network (`OD-ARCH-01` tracks 2-service vs 1-service topology).

---

## 4. Authorization Enforcement Boundaries

1. **Edge & Transport Middleware (`listener.rs`, `router.rs:306-324`, `middleware.rs`):**
   - `HttpValidationListener` rejects malformed `Content-Length` before Axum routing (`400 INVALID_CONTENT_LENGTH`).
   - `CorsLayer::new().allow_origin(Any)` (`router.rs:35-36`) currently allows all origins (`BL-11`).
   - `correlation_id_middleware` reads inbound `X-Request-Id` (`^[A-Za-z0-9._-]{8,64}$`, `middleware.rs:288-296`) and resolves `ClientIp`.
   - `body_size_limit_middleware` (`256 KiB` JSON / `512 KiB` webhooks) and `rate_limit_middleware` execute **before** route handlers and `AuthPrincipal`.
2. **Authentication Boundary (`extractors.rs::AuthPrincipal` & `authenticate_ws_parts`):**
   - Validates Bearer HS256 JWT (`leeway = 0`, `iss = "pizzora-api"`, valid UUIDs `sub`/`sid`, valid `UserRole`) **and** queries `AuthorizationService::is_session_active(user_id, session_id)` against PostgreSQL (`user_sessions.revoked_at IS NULL AND users.is_active = TRUE`).
   - **Boundary Gap (`BL-14`):** `AuthPrincipal` trusts `verified.role` from the JWT claim without comparing against `users.role_id` on each request, creating a 15m privilege-staleness window if `PATCH /owner/staff/{userId}` updates `role_id` without revoking sessions.
3. **RBAC Boundary (`extractors.rs::require_permission` & `pizzora-auth/src/rbac.rs`):**
   - Explicit handler call `require_permission(&state, &principal, "<perm>")` backed by `roles` + `permissions` + `role_permissions` (Redis 300s cache + PG fallback). Denials return `403 MISSING_PERMISSION`.
   - **Verified Unguarded Routes:** `/api/v1/me*` (`R-014`..`R-019`) and `/api/v1/notifications*` (`R-079`..`R-083`) skip `require_permission` in both Ktor and Rust; ownership (`user_id = principal.user_id`) is the sole authorization boundary on those 11 endpoints.
4. **Resource Ownership & IDOR Boundary (Service / SQL Layer):**
   - **Strict Owner-Only Masking (`404 ADDRESS_NOT_FOUND`):** `users.rs:294-348` queries `WHERE id = $1 AND user_id = $2` for `/me/addresses/{id}` (`R-018`, `R-019`) and `notifications.rs` does likewise for `/notifications/{id}/read` (`R-080`). Foreign IDs do not leak resource existence (`404`).
   - **Explicit `403 FORBIDDEN` Ownership Guards:** `pricing.rs:110-115` (`R-061`), `checkout.rs:173` (`R-062`), `orders.rs:268,301,602` (`R-068`..`R-070`), `payments/src/service.rs:71` (`R-073`), `payments/src/capture.rs:67-79` (`R-076`), and `retry_payment`/`report_attempt_failure` (`R-074`, `R-075`) explicitly reject cross-user access with `403 FORBIDDEN`. Note that `R-068`, `R-070`, and `R-073` check `actor_role == UserRole::Customer` (allowing `Owner` cross-order inspection), whereas `R-074`, `R-075`, `R-076` require `order.customer_id == actor_customer_id` unconditionally.
   - **Stateless Validation Exception:** `POST /api/v1/cart/validate` (`R-059`) checks `cart:manage` and validates request payload items only without DB ownership state.
5. **Trusted vs Untrusted Headers (`BL-14`):**
   - **CRITICAL:** `extract_client_ip` (`middleware.rs:258-286`) blindly trusts the leftmost IP of `X-Forwarded-For`, then `X-Real-Ip`, before `ConnectInfo<SocketAddr>`. An unauthenticated caller can spoof `X-Forwarded-For: <random-ip>` on every request to bypass all IP rate limits (`register`, `login`, `resend`, `forgot`, global groups) and pollute `audit_logs.ip_address`.
   - **Target (`M4`/`M10`):** Restrict proxy header extraction strictly to configured trusted reverse-proxy CIDRs (e.g., Railway ingress / nginx proxy), falling back to peer `ConnectInfo<SocketAddr>`.
6. **Bootstrap & Worker Trust Boundaries (`BL-11`):**
   - `pizzora-api/src/main.rs:87-146` exposes `--bootstrap-owner`, **but** also runs `BootstrapOwner::bootstrap` automatically on regular HTTP startup whenever `BOOTSTRAP_OWNER_EMAIL` + `BOOTSTRAP_OWNER_PASSWORD` exist in process env, overwriting password/active status of that owner on every container restart (`BL-11`).
   - Target (`M10`): Disable automatic HTTP startup bootstrap when `--bootstrap-owner` is not passed (or require explicit one-shot CLI invocation).
7. **Audit Trail Boundary (`BL-14`, `BL-07`):**
   - `audit_logs` records all owner catalog/zone/slot/coupon/inventory/recipe/staff/settings/refund actions, KDS transitions, customer cancels/retries/failures, and invalid Razorpay webhooks/signatures.
   - **Missing Audit Coverage:** `pizzora-auth` does **not** record `audit_logs` rows for auth events (`login` success/fail, `register`, `verify-email`, `logout`, `refresh` reuse detection, `password_reset`) (`BL-14`), and `capture.rs:121` omits `PAYMENT_AMOUNT_MISMATCH` audit insertion (`BL-07`).

---

## 5. WebSocket Security (`R-013`, `R-084`, `R-085`)

1. **Ticket Minting & Single-Use Handshake (`pizzora-auth/src/ws_ticket.rs`, `pizzora-db/src/ws_tickets.rs`):**
   - Clients call `POST /api/v1/auth/ws-ticket` (`R-013`) with a Bearer JWT; server returns a 32-byte random opaque ticket (`30s` TTL, SHA-256 hashed in Redis `ws_ticket:{hash}` or PG `ws_tickets`).
   - `GET/WS /ws/v1/events` (`R-085`, `routes/realtime.rs:41-75`) calls `authenticate_ws_parts` **before** `WebSocketUpgrade::from_request_parts`:
     - `?ticket=` is consumed atomically (single-use via Redis `GETDEL` or PG `UPDATE ... RETURNING`) and verified against live `is_session_active(user_id, session_id)`.
     - Fallback `Authorization: Bearer <jwt>` is supported if `?ticket=` is omitted (`extractors.rs:201-245`).
     - Auth failures return **HTTP `401` JSON `ApiErrorEnvelope`** (`INVALID_WS_TICKET`, `SESSION_REVOKED`, `UNAUTHORIZED`, `INVALID_TOKEN`) with `X-Request-Id`.
     - Requests authenticated cleanly *without* valid WebSocket `Upgrade` headers return **`426 Upgrade Required`** (`text/plain`: `"WebSocket upgrade headers are required."`).
2. **Room Authorization & Role-Based Replay Filtering (`services/realtime.rs:29-108,188-255,357-397`):**
   - **Authorized Rooms (`RealtimeHub::register_session`, `realtime.rs:52-66`):**
     - `UserRole::Customer`: `["user:{user_id}"]`
     - `UserRole::KitchenStaff`: `["user:{user_id}", "kds:kitchen"]`
     - `UserRole::Owner`: `["user:{user_id}", "kds:kitchen", "owner:dashboard"]`
   - **Internal Event Suppression (`realtime.rs:29-42`):** `is_internal_worker_command` strips `PAYMENT_GATEWAY_ORDER_REQUESTED`, `REFUND_REQUESTED`, and `EMAIL_DELIVERY_REQUESTED` (which carry AES-GCM encrypted customer email blobs) from **both** HTTP `GET /api/v1/events/replay` (`R-084`) and WS live/catchup frames (`R-085`).
   - **Customer Ownership Isolation on Replay & Live Catchup:** When `Customer` queries `R-084` (`?since_seq=`) or upgrades with `?since_seq=`, `replay_events` filters `outbox_events` via payload/order lookup (`orders.customer_id == principal.user_id`), guaranteeing cross-customer event non-disclosure.
3. **Frame Caps, Close Behavior & Mid-Session Gaps:**
   - **Inbound Cap:** `routes/realtime.rs:68-69,184-194` enforces `MAX_WS_FRAME_BYTES` (`64 KiB` default) on `Text` and `Binary` frames, closing oversized senders.
   - **Close Frame Gap (`ERR-14`):** `routes/realtime.rs:94,185,191` sends `Message::Close(None)` (empty close frame) instead of Ktor's `CloseReason.Codes.VIOLATED_POLICY` / `INTERNAL_ERROR`.
   - **Mid-Session Revocation & Role Drift (`BL-14`):** `RealtimeHub` binds `authorized_rooms` at socket upgrade time (`handle_ws_connection`, `realtime.rs:142`) and does **not** re-check `is_session_active` or `users.role_id` while the socket stays open. Target (`M4`/`M8`): close active WS sessions on explicit session revocation/password reset/staff role downgrade, or revalidate periodically inside the heartbeat tick.
   - **Missing Upgrade Rate Limit:** `/ws/v1/events` does not match `/api/v1/` in `rate_limit.rs:43`; ticket minting (`auth_ws_ticket` `30/60s`) throttles ticket creation, but Bearer-based WS reconnect storms remain unthrottled (`M8`).

---

## 6. Consolidated Security Gap Register

| Gap ID | Severity | Affected Area / Routes | Concrete Source Finding (`VERIFIED`) | Required Closure Milestone & Action |
|---|---|---|---|---|
| **`BL-14.1`** | High | `pizzora-api/src/middleware.rs:258-286`, `R-005`, `R-007`, `R-008`, `R-010`, all route limits | `extract_client_ip` blindly trusts client-supplied `X-Forwarded-For` / `X-Real-Ip` ahead of `ConnectInfo<SocketAddr>`, enabling rate-limit bypass and IP audit spoofing. | **`M4-03` / `M10`:** Gate forwarded-header trust behind configured `TRUSTED_PROXY_CIDRS`. |
| **`BL-14.2`** | High | `pizzora-auth/src/service.rs:384-399`, `R-008` | No per-account failed-login lockout/cooldown; unknown email skips Argon2id verify (timing discrepancy). | **`M4-03`:** Dummy Argon2id on unknown email + per-account failure cooldown/lockout. |
| **`BL-14.3`** | Medium | `pizzora-auth/src/jwt.rs:97-101`, `R-008`, `R-009`, `R-013`, `R-085` | HS256 JWT neither emits nor validates `aud` (`audience`) claim. | **`M4-01`:** Issue & validate canonical `aud` claim (`set_audience`). |
| **`BL-14.4`** | High | `pizzora-db/src/users.rs:532-542`, `extractors.rs:95`, `R-022`, `R-085` | `PATCH /owner/staff/{userId}` changing `role_id` without `is_active=false` leaves active JWT (`role` claim) and open WS `authorized_rooms` valid until expiry/disconnect. | **`M4-08`:** Revoke all sessions + refresh tokens on role change (or load live DB role in `AuthPrincipal`) + evict WS hub sessions. |
| **`BL-14.5`** | Medium | `routes/auth.rs`, `pizzora-auth/src/service.rs`, `R-012` | No `POST /api/v1/auth/logout-all` endpoint; `LogoutRequest` unused across both stacks. | **`M4-02`:** Implement user-initiated `logout-all` revoking all `user_sessions`/`refresh_tokens` for `user_id` (coordinating Android support if needed). |
| **`BL-14.6`** | Medium | `pizzora-auth/src/service.rs` (`R-005`..`R-012`) | Zero `audit_logs` inserts for auth security events (login success/fail, refresh reuse revocation, logout, verify, password reset). | **`M4`:** Insert `audit_logs` rows for auth lifecycle & reuse-detection events. |
| **`BL-11.1`** | High | `router.rs:35-36`, `R-004` (`GET /metrics`), worker `:8081` | `CorsLayer::allow_origin(Any)` permissive CORS; `/metrics` exposed unauthenticated on public API port. | **`M10-10` / `M10-13`:** Configure `CORS_ALLOWED_ORIGINS` and protect `/metrics` at edge or dedicated internal port/token. |
| **`BL-11.2`** | High | `pizzora-api/src/main.rs:122-146` | Automatic owner bootstrap runs on regular API startup if `BOOTSTRAP_OWNER_*` env vars remain present, risking password/role overwrite on restart. | **`M10`:** Restrict bootstrap execution to explicit `--bootstrap-owner` CLI mode (or one-shot flag). |
| **`BL-07`** | High | `pizzora-payments/src/capture.rs:113-128`, `R-076`, `R-077` | Rejects `PAYMENT_AMOUNT_MISMATCH` (`409`) without writing `audit_logs` row (unlike Ktor `PaymentService.kt:479-485`). | **`M6-06` / `M6-07`:** Persist `PAYMENT_AMOUNT_MISMATCH` audit log before `409` rejection. |
| **`ERR-13`** | Low (`KEEP`) | `extractors.rs`, `R-009`, `R-013`, `R-085` | Rust returns granular `INVALID_TOKEN`, `SESSION_REVOKED`, `INVALID_WS_TICKET` vs Ktor uniform `UNAUTHORIZED`. | Keep Rust behavior (`ERR-13`); Android keys on HTTP `401`. |
| **Unguarded Seeded Perms** | Low | `routes/users.rs:17-85` (`R-014`..`R-019`), `routes/owner_ops.rs:361-420` (`R-079`..`R-083`) | `profile:manage` and `notifications:read_own` are seeded in `0002` (`profile:manage` excluded from `KITCHEN_STAFF`) yet unguarded by `require_permission` in both Ktor and Rust. | **`M4`:** Add explicit `require_permission` (or confirm whether `KITCHEN_STAFF` should receive `profile:manage` before enforcing). |
| **`OD-15 / BL-09`** | `OWNER_DECISION_REQUIRED` | `R-005`, `R-007`, `R-010`, `outbox_events` | Rust queues AES-GCM encrypted `EMAIL_DELIVERY_REQUESTED`; Ktor sends inline SMTP and Ktor worker drops Rust auth email events (`BL-09`). | **`M1-09` (`UD` closure) + `M4` / `M7`:** Confirm async outbox auth email contract and isolate Ktor vs Rust worker coexistence. |
| **WS Abuse / `ERR-14`** | Low–Med | `routes/realtime.rs:94,185,191`, `rate_limit.rs:43`, `R-085` | WS upgrade bypasses `rate_limit_middleware`; oversized/closed sockets send empty `Close(None)` frame instead of WebSocket close reason code. | **`M8-07`:** Add WS upgrade throttling + explicit close codes (`ERR-14`). |

---

## 7. `M1-06` -> `M4` / `M11` Acceptance Criteria

### 7.1 `M4` Security & Auth Implementation Gate

- [ ] **Trusted Proxy IP Extraction (`BL-14.1`):** Integration test proving spoofed `X-Forwarded-For` from untrusted peer socket does **not** bypass auth/API rate limits or alter `audit_logs.ip_address`.
- [ ] **Account Lockout & Constant-Time Login (`BL-14.2`):** Unknown-email login executes constant-cost Argon2id work; repeated bad passwords trigger account-keyed lockout/cooldown even across rotating client IPs.
- [ ] **JWT `aud` Enforcement (`BL-14.3`):** Tokens without or with wrong `aud` claim are rejected with `401 INVALID_TOKEN`.
- [ ] **Staff Role Update Revocation (`BL-14.4`):** Updating `staff.role_id` via `R-022` immediately invalidates active access/refresh sessions (next API request returns `401 SESSION_REVOKED`) and drops active WS privileges.
- [ ] **Auth Security Audit Trail (`BL-14.6` & `BL-07`):** `audit_logs` records login failure/success, refresh-token family reuse revocation, password reset, logout, and `PAYMENT_AMOUNT_MISMATCH`.
- [ ] **RBAC Route-Permission Parity:** Decide and test `profile:manage` (`KITCHEN_STAFF` allow vs deny) and `notifications:read_own` guard alignment; verify **all 22** permissions in `0002` deny unauthorized roles with `403 MISSING_PERMISSION`.
- [ ] **Refresh Concurrency & Reuse Proof:** Isolated PostgreSQL test firing parallel `/auth/refresh` with identical token confirms exactly one `200`, family revocation on replay, and `401 REFRESH_TOKEN_REUSED` (`NOT_EXECUTED`).

### 7.2 `M10` / `M11` Production Hardening & Release Gate

- [ ] **`/metrics` & CORS Lockdown (`BL-11.1`):** Production profile rejects wildcard `CorsLayer::Any` origins and blocks public unauthenticated internet scraping of `/metrics`.
- [ ] **Bootstrap Hardening (`BL-11.2`):** Regular `pizzora-api` server startup does not mutate/reset existing `OWNER` credentials from environment variables (`--bootstrap-owner` CLI only).
- [ ] **Full 103-Route Negative Auth Matrix (`M11`):** Automated staging suite verifies every `R-001`..`R-103` route against Anonymous, `CUSTOMER` (same-user & cross-user IDOR), `KITCHEN_STAFF`, and `OWNER` tokens (`NOT_EXECUTED` until `M4`/`M11`).
- [ ] **WebSocket Security E2E (`M8-07` / `M11`):** Verifies single-use 30s ticket consumption, replay resistance (`401 INVALID_WS_TICKET`), `Customer` isolation (`user:{id}` only), zero leakage of `EMAIL_DELIVERY_REQUESTED` encrypted payloads, and `426` on plain GET (`NOT_EXECUTED`).
