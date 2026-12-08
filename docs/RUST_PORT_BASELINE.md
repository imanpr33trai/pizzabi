# PIZZORA — Rust Port Technical Baseline Audit (`M0`)

> **Audit Date:** 2026-12-08  
> **Milestone Scope:** `M0` — Repository and Baseline Verification (`M0-01` .. `M0-14`)  
> **Modification Scope:** Documentation only (`PROGRESS.md`, `docs/RUST_PORT_BASELINE.md`). Zero code, SQL, Kotlin, Rust, or infrastructure files modified; zero Git/GitHub commands executed; zero databases/external services contacted.  
> **Post-M0 Synchronization Note (2026-12-08):** This historical M0 baseline snapshot captured `UD-09 / B-01` (Better Auth vs Custom JWT) while it was `OWNER_DECISION_REQUIRED`. Subsequent owner decisions (`AD-01`..`AD-07`) registered in [`/PROGRESS.md`](/PROGRESS.md) and [`/docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) formally **`RESOLVED` `UD-09 / B-01`** in favor of **Custom Rust authentication (`pizzora-auth`)** and **`REJECTED` Better Auth**.

---

## 1. Evidence Classification Legend

Every finding in this baseline is labeled using the strict evidentiary discipline required by M0:

- **`VERIFIED`**: Directly inspected in repository files or directly observed from safe local CLI checks in the current workspace.
- **`PRIOR_EVIDENCE`**: Stated in existing repository documents (`docs/RUST_PORT_ARCHITECTURE.md`, `docs/RUST_PORT_M3_REPORT.md`, `docs/RUST_BACKEND_PORT_ROADMAP.html`, CI workflows) whose underlying run logs, artifacts (`qa-artifacts/`), or referenced reports (`docs/RUST_PORT_M1_REPORT.md`, `docs/RUST_PORT_M2_REPORT.md`) are absent from the current workspace or unexecuted in this session.
- **`INFERRED`**: Logical engineering conclusion derived from verified facts across multiple files, flagged explicitly rather than treated as runtime proof.
- **`UNVERIFIED`**: Runtime/compiler/database/Android behavior that could not be executed in the current environment (`cargo`/`rustc`, Docker, PostgreSQL 18.6, Redis 7, Android SDK/Gradle execution not available or not executed).
- **`BLOCKED`**: Cannot proceed cleanly without an external prerequisite (e.g., Rust toolchain, isolated PostgreSQL 18.6, Redis, or closed upstream dependency).
- **`OWNER_DECISION_REQUIRED`**: Product, architectural, contractual, or operational ambiguity that must be explicitly decided by the project owner rather than silently assumed by engineering.

---

## 2. Executive Summary & M1 Readiness Determination

### 2.1 Reality Check on Existing Repository State (`VERIFIED`)

Contrary to a greenfield assumption, this repository already contains a **substantial pre-existing Rust implementation** alongside the authoritative Kotlin/Ktor backend and Kotlin/Compose Android app:

1. **All 8 target Rust crates exist** under `rust/crates/` (`pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`), pinned to `rust-toolchain.toml` channel `1.88.0`.
2. **All 103 HTTP route method handlers + 1 WebSocket upgrade route** from the Ktor backend (`backend/`) are mirrored in `rust/crates/pizzora-api/src/router.rs` (82 Axum `.route(...)` registrations covering `/api/v1/**`, `/ws/v1/events`, and `/metrics`).
3. **All 4 background worker loops** from Ktor `WorkerMain.kt` exist in `rust/crates/pizzora-workers` (`sequencer`, `dispatcher`, `expiry_sweep`, `reconciler`), plus encrypted email outbox dispatch (`outbox_crypto.rs`).
4. **All 11 SQLx migrations (`0001`–`0011`)** exist in `rust/crates/pizzora-db/migrations/`, where `0001`–`0003` are byte-for-byte SHA-256 identical to immutable Flyway `V1`–`V3`.
5. **Pre-existing Rust port documents exist in `docs/`** (`docs/RUST_PORT_ARCHITECTURE.md`, `docs/RUST_PORT_M3_REPORT.md`, `docs/RUST_BACKEND_PORT_ROADMAP.html`, `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`, `docs/PHASE9_*.md`), **however**:
   - Several referenced historical documents (`docs/RUST_PORT_M1_REPORT.md`, `docs/RUST_PORT_M2_REPORT.md`, `docs/M2_OWNER_PREREQUISITES_GUIDE.md`, and `qa-artifacts/phase8/parity/...`) are **missing** from the workspace file tree (`VERIFIED`).
   - `docs/RUST_PORT_ARCHITECTURE.md` (§6.2) claims `EXPECTED_PHASE8_CONSTRAINTS` (19 constraints) is implemented in `migrator.rs`, yet direct inspection of `/rust/crates/pizzora-db/src/migrator.rs` confirms **`EXPECTED_PHASE8_CONSTRAINTS` is NOT present** in this file tree (`VERIFIED`).
   - Direct code inspection uncovered **additional active contract mismatches** beyond previously documented lists (e.g., `ReorderItemDto` / `ReorderUnavailableDto` serializing `snake_case` instead of `camelCase` required by `shared/contracts/OrderDto.kt`; `AdjustInventoryRequest.reason` missing `#[serde(default)]`; `pizzora-payments` missing `PAYMENT_AMOUNT_MISMATCH` audit row before rejection).

### 2.2 Critical Gaps & M1 Readiness Verdict

- **Can M1 (`Architecture and contract closure`) start next?** **YES — `READY` (with conditions).** M0 reconnaissance and codebase/contract evidence collection are complete at file-inspection depth (`VERIFIED`). M1 is primarily an architecture, API contract, and owner-decision closure milestone that does not require immediate runtime execution to initiate.
- **What blocks later milestones (`M2`–`M12`) immediately unless resolved in M1 or provisioned?**
  1. **Better Auth Absence (`OWNER_DECISION_REQUIRED`, Critical — `M1-05` / `M4-01`):** Master target architecture names **Better Auth**, whereas 0 Better Auth SDK/provider/token files exist anywhere in `rust/`, `backend/`, `app/`, or `.railway/` (`VERIFIED`). Both Ktor and Rust currently implement an identical custom HS256 JWT (`iss = "pizzora-api"`) + Argon2id identity authority.
  2. **API-vs-Worker Topology & Phase 9 Conflict (`OWNER_DECISION_REQUIRED`, High):** Master architecture & `.railway/railway.ts` / `docker-compose.prod.yml` / `Dockerfile.rust` run two separate Rust binaries (`pizzora-api` and `pizzora-workers`), whereas `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` (`D9-05`/`D9-07`) proposes merging them into one service. Needs explicit architectural lock in M1.
  3. **Toolchain & Runtime Environment Absence (`BLOCKED` for `M2`–`M12` compilation/tests):** In the current Gemini Studio container, `cargo` and `rustc` are **not installed** (`VERIFIED`), and live PostgreSQL 18.6, Redis 7, and Android emulator/SDK runtime tests were **not executed** (`UNVERIFIED`). Prior Cargo test counts (`84 passed / 0 failed / 22 ignored`) remain `PRIOR_EVIDENCE` until re-executed in an authorized environment with Rust `1.88.0`.

---

## 3. Existing System Architecture & Precedence Reality (`M0-01`)

### 3.1 Multi-Module Repository Structure (`VERIFIED`)

| Module / Directory | Technology | Authoritative Role Today | Target Migration Role | Evidence |
|---|---|---|---|---|
| `shared/contracts/` | Kotlin Multiplatform / JVM + `kotlinx.serialization` | Authoritative shared DTOs, enums, state machines, causal tracker, pricing engine (`Money`, `PricingEngine`, `OrderStateMachine`, `PaymentStateMachine`) | Reference parity oracle during migration until retired/aligned (`M9`–`M12`) | `VERIFIED` (`shared/contracts/src/main/kotlin/com/pizzora/contracts/`) |
| `backend/` | Kotlin + Ktor + Exposed + HikariCP + Flyway + Jedis | **Currently authoritative production HTTP API & Worker (`WorkerMain`)** | Retained untouched until Rust passes all gates and separate M12 retirement approval | `VERIFIED` (`Application.kt`, `WorkerMain.kt`, `DatabaseFactory.kt`) |
| `rust/` | Rust workspace (`rustc 1.88.0`, 8 crates, Axum, Tokio, Tower, SQLx, UniFFI, Argon2, Lettre) | Partial-to-extensive Rust backend port + active core/uniffi workspace | **Target authoritative HTTP API, workers, DB migrator, shared core** | `VERIFIED` (`rust/Cargo.toml`, `rust/rust-toolchain.toml`) |
| `app/` | Android Kotlin + Jetpack Compose + Room (`v3`) + Ktor Client + DataStore + Android Keystore + Razorpay SDK | Production Android client (Customer, KDS, Owner modes in one app) | Preserved; points to Rust API after M9 parity verification; consumes repaired `pizzora-uniffi` | `VERIFIED` (`app/build.gradle.kts`, `PizzoraApiClient.kt`, `PizzoraDatabase.kt`) |
| `tools/golden-vectors/` | JSON parity fixtures (7 files) | Cross-language determinism fixtures | Shared parity contract gate between Kotlin & Rust | `VERIFIED` (`tools/golden-vectors/*`) |
| `infra/` & `.railway/` | Dockerfiles, Compose stacks, Caddy, Nginx, Prometheus/Alerts, Railway TypeScript IaC, shell scripts | Prod/staging/rollback orchestration & security policy scripts | Hardened & pinned for Rust staging (`M10`–`M11`) and cutover (`M12`) | `VERIFIED` |
| `.github/workflows/` | GitHub Actions (`security-and-ci.yml`, `publish-backend.yml`, `publish-rust-backend.yml`) | Tiered CI, security check, GHCR multi-image publishing | Enforced exact-HEAD release verification gates | `VERIFIED` |
| `docs/` | Markdown contracts, Phase 8/9 specs, prior M3/Architecture docs, HTML roadmap | Contract history & earlier port docs | Must reconcile with verified code reality (`M1`) | `VERIFIED` |

### 3.2 Precedence & Document Conflict Observation (`VERIFIED`)

Direct comparison of `docs/` reveals overlapping authority claims that M1 must cleanly govern:
1. **Verified source code wins over historical summaries:** Claims in `docs/RUST_PORT_ARCHITECTURE.md` / `docs/RUST_PORT_M3_REPORT.md` / `docs/RUST_BACKEND_PORT_ROADMAP.html` are treated as `PRIOR_EVIDENCE` whenever they cite missing files (`RUST_PORT_M1_REPORT.md`, `RUST_PORT_M2_REPORT.md`, `qa-artifacts/`, `app/schemas/.../4.json`) or contradict current source (`migrator.rs` lacks `EXPECTED_PHASE8_CONSTRAINTS`).
2. **Ktor & accepted `shared/contracts` + `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` represent the current behavioral baseline** (`AD-03`), except where the master target architecture explicitly mandates a target change subject to owner approval (e.g., Better Auth `M1-05`/`M4-01`).
3. **Database migration history (`V1`–`V3` and canonical `0001`–`0011`)** is preserved; `0020`–`0027` and `V12`–`V19` do not exist in the filesystem (`VERIFIED`) and remain unapproved proposals.

---

## 4. Complete Inventory of All 8 Rust Crates (`M0-02`)

`rust/Cargo.toml` defines workspace resolver `2` with all 8 crates (`VERIFIED`), locked `Cargo.lock`, and `rust-toolchain.toml` (`channel = "1.88.0"`, targets `aarch64-linux-android`, `x86_64-linux-android`, `x86_64-unknown-linux-gnu`).

| # | Crate | Modules / Key Files | Responsibilities | Public Interfaces | Key External Dependencies | Implementation Status & Verified Gaps | Tests (`#[test]` / ignored) |
|---|---|---|---|---|---|---|---|
| 1 | `pizzora-core` | `lib.rs`, `money.rs`, `enums.rs`, `pricing.rs`, `cart_validation.rs`, `cart_sync.rs`, `coupons.rs`, `order_state.rs`, `payment_state.rs`, `causal_tracker.rs`, `storage_keys.rs` | Pure deterministic domain logic: integer-paise money & ROUND_HALF_UP bps math, Phase 8 modifier pricing & half-and-half rules, cart validation & canonical order-insensitive config identity, coupon evaluation, order/payment/KDS FSMs, causal sequence tracker, object key sanitization | Rust structs/enums/functions exported cleanly (`CartValidationIssueCode::as_str()`, `OrderStateMachine`, `PaymentStateMachine`, `PricingEngine`, etc.) | `serde`, `thiserror`, `uuid` (zero I/O, DB, HTTP, or env deps — `VERIFIED`) | **Implemented (`VERIFIED`)**; prior M3 parity work present (`m3_core_parity_tests.rs`, `m3_business_rule_tests.rs`, `phase8_golden_parity_tests.rs`). Unit/golden runtime **UNVERIFIED** here (`cargo` absent). | **36** total (**36** active / **0** ignored) |
| 2 | `pizzora-uniffi` | `lib.rs` (3,163 lines), `bin/uniffi-bindgen.rs` | UniFFI `cdylib` + proc-macro scaffolding (`uniffi::setup_scaffolding!()`) exposing `pizzora-core` domain helpers to Kotlin/Android + host `uniffi-bindgen` generator CLI | **21 `#[uniffi::export]` functions (`VERIFIED`):** `pizzora_core_version`, `money_bps_of`, `money_format_inr`, `pricing_calculate_*` (5 fns), `cart_validate_with_modifiers`, `catalog_check_modifier_availability`, `reorder_validate_items`, `coupon_normalize_code`, `order_can_*`/`order_can_transition`/`order_next_kds_status` (5 fns), `payment_can_transition_*` (2 fns), `cart_plan_sync`, `cart_fallback_on_replace_http_error`, `storage_validate_object_key` | `pizzora-core`, `uniffi 0.28.3`, `uuid`, `thiserror` | **Implemented (`VERIFIED`)**; includes `half_and_half_left_topping_ids` / `right_topping_ids` on `FfiPricedLineInputExtended` and SCREAMING_SNAKE_CASE issue codes. **Gap:** Android Gradle/JNI provenance and `PlatformRustDomainBridgeProvider` activation are unproven; Android runtime falls back to Kotlin (`kotlinFallback`). | **13** total (**13** active / **0** ignored) |
| 3 | `pizzora-config` | `lib.rs` (842 lines) | Centralized env var parsing, `SecretString` / `Zeroizing<String>` wrapping, log redaction, production fail-fast secret checks (`JWT_SECRET`, `DATABASE_PASSWORD`, `OUTBOX_EMAIL_KEYS`, `RAZORPAY_*`, `S3_*`) | `AppConfig::from_env()`, `DatabaseConfig`, `RedisConfig`, `AuthConfig`, `RazorpayConfig`, `StorageConfig`, `SmtpConfig`, `OutboxCryptoConfig`, `SecurityConfig`, `WorkerConfig` | `thiserror`, `url`, `base64`, `zeroize` | **Implemented (`VERIFIED`)**. **Gap:** `SMTP_HOST` / `SMTP_PORT` / `SMTP_FROM` default to `localhost:1025` even in `production` without fail-fast (`VERIFIED` by code structure review); zero Better Auth env config (`VERIFIED`). | **5** total (**5** active / **0** ignored) |
| 4 | `pizzora-db` | `lib.rs`, `migrator.rs` (1,319 lines), `error.rs`, `audit.rs`, `cache.rs`, `coupons.rs`, `inventory.rs`, `notifications.rs`, `orders.rs` (1,562 lines), `outbox.rs`, `pg_utils.rs`, `users.rs`, `ws_tickets.rs` | Sole SQLx Postgres layer + migration engine (`sqlx 0.8`), advisory lock `884_210_001`, Flyway V1–V3 CRC32 adoption check, 51-table / 25-index verification, domain repositories | `Migrator` CLI/API, `OrderService`, `InventoryService`, `CouponService`, `OutboxRepository`, `UserRepository`, `WsTicketStore`, `NotificationService`, `EphemeralCacheStore` | `pizzora-core`, `pizzora-config`, `sqlx`, `tokio`, `chrono`, `uuid`, `serde`, `redis` | **Implemented (`VERIFIED`)**, with **3 critical verified gaps:** (1) `EXPECTED_PHASE8_CONSTRAINTS` absent from `migrator.rs`; (2) `AdjustInventoryRequest.reason` has no default (`inventory.rs:135`); (3) `ReorderItemDto` & `ReorderUnavailableDto` (`orders.rs:1409-1448`) serialize `snake_case` instead of `camelCase`, and `reorder()` uses nil-UUID/partial fallback differing from Kotlin `OrderService.kt`. | **10** total (**7** active / **3** ignored) |
| 5 | `pizzora-auth` | `lib.rs` (790 lines) | Password hashing (`argon2`), HS256 JWT (`jsonwebtoken`, `iss = "pizzora-api"`, 900s access), opaque SHA-256 refresh tokens (30d) w/ reuse-detection family revocation, email verify & password reset tokens, AES-GCM encrypted email outbox (`outbox_crypto`), Lettre SMTP sender, RBAC permission loader, WS one-time ticket mint/redeem | `AuthService`, `RbacService`, `WsTicketService`, `OutboxEmailCrypto`, `EmailSender`, auth DTOs | `pizzora-core`, `pizzora-config`, `pizzora-db`, `argon2`, `jsonwebtoken`, `aes-gcm`, `lettre`, `sha2`, `hmac` | **Implemented (`VERIFIED`)**. **Critical Gap (`OWNER_DECISION_REQUIRED`):** Zero Better Auth integration; implements custom JWT/Argon2id instead. Also dispatches verification/reset emails via encrypted outbox queue rather than Ktor's synchronous inline `EmailDeliveryProvider` (`AuthService.kt`). | **7** total (**6** active / **1** ignored) |
| 6 | `pizzora-payments` | `lib.rs` (284 lines), `capture.rs`, `client.rs`, `dto.rs`, `error.rs`, `failed_webhook.rs`, `receipts.rs`, `reconcile.rs`, `refunds.rs`, `repo.rs`, `retry_and_verify.rs`, `service.rs`, `signatures.rs`, `webhook.rs` | Razorpay gateway client, receipt formatter (`rcpt_...`), raw-body HMAC-SHA256 webhook signature verify, client verify, capture commit (inventory + coupon + slot), payment retry & idempotency, async/sync refunds, stuck-payment reconciliation, failed webhook capture | `PaymentService`, `WebhookService`, `RazorpayClient`, `verify_webhook_signature`, `verify_checkout_signature`, `format_razorpay_receipt` | `pizzora-core`, `pizzora-config`, `pizzora-db`, `reqwest`, `hmac`, `sha2`, `subtle`, `sqlx` | **Implemented (`VERIFIED`)**. **Verified Divergences:** `capture.rs:113-128` rejects `PAYMENT_AMOUNT_MISMATCH` without writing the audit log row before erroring (unlike Ktor `PaymentService.kt`); gateway-order creation outside DB tx has unclosed crash recovery window (`B-09`). | **8** total (**6** active / **2** ignored) |
| 7 | `pizzora-workers` | `lib.rs`, `bin/pizzora-workers.rs`, `runtime.rs` (214 lines), `sequencer.rs`, `dispatcher.rs`, `email_dispatch.rs`, `expiry_sweep.rs`, `reconciler.rs`, `broadcast.rs`, `health.rs`, `metrics.rs` | Dedicated background worker binary running 4 polling loops, Redis pub/sub broadcast, encrypted email SMTP delivery, Prometheus `/metrics` & `/health/worker` on port `8081` | `WorkerRuntime`, `WorkerConfig` loop tasks, `/health/worker`, `/metrics` | `pizzora-core`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `axum`, `tokio`, `tokio-util`, `redis` | **Implemented (`VERIFIED`)**. **Verified Gaps:** `runtime.rs:134-180` spawns the 4 loops directly on `tokio::spawn` with **no per-loop panic-restart supervisor**; dispatcher concurrency is hardcoded to `4`; shutdown uses cancellation token + sleep without strictly joining every worker future error loudly. | **8** total (**4** active / **4** ignored) |
| 8 | `pizzora-api` | `lib.rs`, `main.rs`, `router.rs` (327 lines), `state.rs`, `middleware.rs`, `rate_limit.rs`, `extractors.rs`, `error.rs`, `storage.rs`, `dto.rs`, `routes/*.rs` (10 files), `services/*.rs` (catalog, cart, pricing, checkout, owner, kitchen, recipes, zones, slots, etc.) | Axum HTTP+WS API server, `--migrate-only` / `--preflight-only` / `--bootstrap-owner` CLI modes, Tower security headers, correlation ID, body limits, rate limiting, Prometheus metrics, S3/R2 object storage signing, OpenAPI stub | `build_router(AppState)`, binary `pizzora-api` | All internal crates except `pizzora-workers`, plus `axum`, `tower`, `tower-http`, `axum-extra`, `aws-sdk-s3` (or reqwest signing), `metrics-exporter-prometheus` | **Implemented (`VERIFIED`)**. **Verified Gaps:** (1) `CorsLayer::allow_origin(Any)` in `router.rs:36`; (2) `/metrics` exposed on public API port without auth/IP filter (`router.rs:58`); (3) `main.rs:122-146` auto-bootstraps owner if `BOOTSTRAP_OWNER_*` env vars remain set; (4) `B-20` cart rules (`ensure_half_and_half_config_matches` + `is_active = TRUE` lookup filter); (5) sparse OpenAPI (`ops::openapi_json`). | **19** total (**7** active / **12** ignored) |

**Workspace Test Marker Totals (`VERIFIED` via `grep` across `rust/crates/`):** **106 total tests** (`84` non-ignored + `22` `#[ignore = "Requires live PostgreSQL 18.6..."]`). **0 executed in M0** (`cargo` unavailable).

---

## 5. Complete Ktor Route Inventory & Ktor-to-Rust Route Mapping (`M0-03`, `M0-04`)

Inspection of `backend/src/main/kotlin/com/pizzora/backend/Application.kt` + all 22 `*Routes.kt` files (`VERIFIED`) vs `rust/crates/pizzora-api/src/router.rs` (`VERIFIED`) shows **103 HTTP method handlers + 1 WebSocket route = 104 route endpoints** (`VERIFIED`), with **100% path & method parity registered in `router.rs`**, and **documented behavioral/wire parity divergences** on specific handlers.

### 5.1 Operational, Realtime, Auth, User & Staff Routes

| Method & Path | Ktor Source | Auth / Permission (Ktor & Rust) | Rust Handler (`pizzora-api`) | Parity Status & Divergences |
|---|---|---|---|---|
| `GET /api/v1/health/live` | `Application.kt` | Public | `ops::health_live` | `IMPLEMENTED` (`VERIFIED`) — check JSON field equivalence in M1/M8 |
| `GET /api/v1/health/ready` | `Application.kt` | Public | `ops::health_ready` | `IMPLEMENTED` (`VERIFIED`) — DB + Redis probes |
| `GET /api/v1/openapi.json` | `Application.kt` | Public | `ops::openapi_json` | `PARTIAL` (`PRIOR_EVIDENCE`/`VERIFIED` stub/sparse spec; needs M1-02 expansion) |
| `GET /metrics` | `Application.kt` | Public in app router | `ops::metrics_scrape` | `IMPLEMENTED` (`VERIFIED`) — security risk on Railway without edge block |
| `POST /api/v1/auth/register` | `AuthRoutes.kt` | Public + IP rate limit | `auth::register` | `PARTIAL — CONTRACT_MISMATCH` (`VERIFIED`): Ktor sends email inline sync; Rust queues encrypted outbox row (`B-06`) |
| `POST /api/v1/auth/verify-email` | `AuthRoutes.kt` | Public | `auth::verify_email` | `IMPLEMENTED` (`VERIFIED`) |
| `POST /api/v1/auth/resend-verification` | `AuthRoutes.kt` | Public + IP rate limit | `auth::resend_verification` | `PARTIAL — CONTRACT_MISMATCH` (`VERIFIED`): inline sync vs queued outbox (`B-06`) |
| `POST /api/v1/auth/login` | `AuthRoutes.kt` | Public + IP rate limit | `auth::login` | `IMPLEMENTED` (`VERIFIED` HS256/Argon2id parity) |
| `POST /api/v1/auth/refresh` | `AuthRoutes.kt` | Public (refresh token body) | `auth::refresh` | `IMPLEMENTED` (`VERIFIED` rotation + reuse family revocation) |
| `POST /api/v1/auth/forgot-password` | `AuthRoutes.kt` | Public + IP rate limit | `auth::forgot_password` | `PARTIAL — CONTRACT_MISMATCH` (`VERIFIED`): inline sync vs queued outbox (`B-06`) |
| `POST /api/v1/auth/reset-password` | `AuthRoutes.kt` | Public | `auth::reset_password` | `IMPLEMENTED` (`VERIFIED`) |
| `POST /api/v1/auth/logout` | `AuthRoutes.kt` | Auth JWT | `auth::logout` | `IMPLEMENTED` (`VERIFIED`) |
| `POST /api/v1/auth/ws-ticket` | `AuthRoutes.kt` | Auth JWT | `auth::mint_ws_ticket` | `IMPLEMENTED` (`VERIFIED`) |
| `GET /api/v1/me` | `UsersRoutes.kt` | Auth JWT | `users::get_me` | `IMPLEMENTED` (`VERIFIED`) |
| `PATCH /api/v1/me` | `UsersRoutes.kt` | Auth JWT | `users::update_me` | `IMPLEMENTED` (`VERIFIED`) |
| `GET /api/v1/me/addresses` | `UsersRoutes.kt` | Auth JWT | `users::list_my_addresses` | `IMPLEMENTED` (`VERIFIED`) |
| `POST /api/v1/me/addresses` | `UsersRoutes.kt` | Auth JWT | `users::create_my_address` | `IMPLEMENTED` (`VERIFIED`) |
| `PATCH /api/v1/me/addresses/{id}` | `UsersRoutes.kt` | Auth JWT + ownership | `users::update_my_address` | `IMPLEMENTED` (`VERIFIED`) |
| `DELETE /api/v1/me/addresses/{id}` | `UsersRoutes.kt` | Auth JWT + ownership | `users::delete_my_address` | `IMPLEMENTED` (`VERIFIED`) |
| `GET /api/v1/owner/staff` | `UsersRoutes.kt` | `owner:staff_manage` | `users::list_staff` | `IMPLEMENTED` (`VERIFIED`) |
| `POST /api/v1/owner/staff` | `UsersRoutes.kt` | `owner:staff_manage` | `users::create_staff` | `IMPLEMENTED` (`VERIFIED`) |
| `PATCH /api/v1/owner/staff/{userId}` | `UsersRoutes.kt` | `owner:staff_manage` | `users::update_staff` | `IMPLEMENTED` (`VERIFIED`) |
| `GET /api/v1/events/replay` | `RealtimeRoutes.kt` | Auth JWT | `realtime::replay_events` | `IMPLEMENTED` (`VERIFIED`) |
| `GET/WS /ws/v1/events` | `RealtimeRoutes.kt` | WS one-time `ticket` query | `realtime::ws_events` | `IMPLEMENTED` (`VERIFIED`) |

### 5.2 Public Discovery, Catalog, Cart, Pricing, Checkout & Owner Catalog/Inventory Routes

| Group | Methods & Normalized Paths | Ktor Source | Rust Handler Module (`router.rs` lines) | Parity Status & Divergences |
|---|---|---|---|---|
| Public Config & Discovery (5) | `GET /api/v1/config/public`, `GET /api/v1/delivery-zones/check`, `GET /api/v1/slots`, `GET /api/v1/catalog/categories`, `GET /api/v1/catalog/menu` | `RestaurantConfigRoutes.kt`, `DeliveryZoneRoutes.kt`, `ScheduledSlotRoutes.kt`, `CategoriesRoutes.kt`, `CatalogRoutes.kt` | `owner_ops::*`, `catalog::*` (`router.rs:88-98`) | `IMPLEMENTED` (`VERIFIED`) |
| Cart, Coupons, Quote, Checkout (6) | `GET /api/v1/cart`, `PUT /api/v1/cart`, `POST /api/v1/cart/validate`, `GET /api/v1/coupons/available`, `POST /api/v1/pricing/quote`, `POST /api/v1/checkout` | `CartRoutes.kt`, `CouponRoutes.kt`, `PricingRoutes.kt`, `CheckoutRoutes.kt` | `commerce::*` (`router.rs:100-110`) | `PARTIAL — B-20` (`VERIFIED`): `PUT /api/v1/cart` has Rust-only `ensure_half_and_half_config_matches` + `is_active = TRUE` lookup filter altering hard-write error codes (`B-20`) |
| Customer Orders & Payments & Webhook (9) | `GET /api/v1/orders`, `GET /api/v1/orders/{id}`, `POST /api/v1/orders/{id}/cancel`, `GET /api/v1/orders/{id}/payment`, `POST /api/v1/orders/{id}/payments/retry`, `POST /api/v1/orders/{id}/payments/fail`, `POST /api/v1/orders/{id}/reorder`, `POST /api/v1/payments/razorpay/verify`, `POST /api/v1/webhooks/razorpay` | `OrdersRoutes.kt`, `PaymentsRoutes.kt` | `orders_payments::*` (`router.rs:112-142`) | `PARTIAL — CONTRACT_MISMATCH` (`VERIFIED`): (1) `reorder` lacks Ktor name-matching fallback & serializes `ReorderItemDto`/`ReorderUnavailableDto` as `snake_case` vs Kotlin `@SerialName` `camelCase` (`orders.rs:1409-1452`); (2) `verify` & `webhook` omit `PAYMENT_AMOUNT_MISMATCH` audit row before rejection (`capture.rs:113-128`) |
| Notifications (5) | `GET /api/v1/notifications`, `POST /api/v1/notifications/{id}/read`, `POST /api/v1/notifications/read-all`, `GET/PUT /api/v1/notifications/preferences` | `NotificationsRoutes.kt` | `owner_ops::*` (`router.rs:144-157`) | `IMPLEMENTED` (`VERIFIED`) |
| KDS Operations (7) | `GET /api/v1/kds/tickets`, `POST /api/v1/kds/orders/{id}/{ack,start-prep,ready,dispatch,complete}`, `PATCH /api/v1/kds/orders/{id}/priority` | `KitchenRoutes.kt` | `kitchen::*` (`router.rs:162-180`) | `IMPLEMENTED` (`VERIFIED`) |
| Owner Ops, Catalog, Images, Zones, Slots, Coupons, Reports, Audit (48) | `GET /owner/dashboard`, `GET/PUT /owner/settings`, `GET /owner/orders`, `PATCH /owner/orders/{id}/status`, `POST /owner/orders/{id}/refund`, `GET/POST/PATCH/DELETE /owner/categories*`, `GET/POST/PATCH/DELETE /owner/products*`, `POST /owner/products/{id}/variants`, `PATCH /owner/variants/{id}`, `POST /owner/products/{id}/images/{presign,confirm}`, `DELETE /owner/products/{id}/images/{imgId}`, `GET/POST/PATCH /owner/{crusts,toppings}*`, `GET/POST/PATCH/DELETE /owner/{coupons,delivery-zones,slots}*`, `GET/POST/PATCH /owner/inventory*`, `POST /owner/inventory/adjust`, `GET /owner/inventory/ledger`, `GET/PUT /owner/recipes`, `GET /owner/reports/{sales,operations}`, `GET /owner/audit-logs` | `OwnerRoutes.kt`, `OrdersRoutes.kt`, `PaymentsRoutes.kt`, `RestaurantConfigRoutes.kt`, `CategoriesRoutes.kt`, `CatalogRoutes.kt`, `ProductImagesRoutes.kt`, `CouponRoutes.kt`, `DeliveryZoneRoutes.kt`, `ScheduledSlotRoutes.kt`, `InventoryRoutes.kt`, `RecipeRoutes.kt`, `ReportingRoutes.kt`, `AuditRoutes.kt` | `owner_ops::*`, `catalog::*`, `commerce::*`, `orders_payments::*` (`router.rs:182-303`) | `PARTIAL — CONTRACT_MISMATCH` (`VERIFIED`): `POST /api/v1/owner/inventory/adjust` requires explicit `reason` in `pizzora-db::AdjustInventoryRequest` (`inventory.rs:135`), whereas Kotlin `InventoryDto.kt:42` defaults omitted `reason` to `MANUAL_ADJUST` |

**Total Verified Route Parity Count:** **104/104** route path+method pairs present (`router.rs`), **0 unmapped/missing Ktor routes**, **0 stale nightly-only routes** (`/pizza-builder/quote`, `/owner/size-rules` do not exist), **8+ verified behavioral/wire discrepancies** requiring resolution/fix (`B-06`, `B-16`, `B-20`, plus `ReorderItemDto`/`ReorderUnavailableDto` camelCase mismatch newly confirmed in M0).

---

## 6. Worker Inventory & Rust Worker Mapping (`M0-05`, `M0-06`)

### 6.1 Side-by-Side Comparison (`VERIFIED`)

| Ktor Worker (`backend/.../worker/`) | Rust Equivalent (`pizzora-workers/src/`) | Core Responsibilities | Parity & Verified Gaps |
|---|---|---|---|
| `WorkerMain.kt` (port `8081`, `/health/worker`, `/metrics`) | `bin/pizzora-workers.rs` + `runtime.rs` + `health.rs` + `metrics.rs` | Boots PG pool, optional Redis, HTTP health/metrics server (`WORKER_HEALTH_PORT=8081`), runs 4 loops | **Implemented (`VERIFIED`)**. **Gaps:** `runtime.rs:134-180` lacks per-loop panic-restart supervisor (any panic silently kills a single loop without restarting or failing readiness cleanly). Shutdown relies on `CancellationToken` + bounded wait rather than `JoinSet`/strict join verification. |
| `EventSequencerWorker.kt` (`150ms` poll, lock `748291041`) | `sequencer.rs` (lock `748291041`) | Assigns monotonic `event_sequence` to pending `outbox_events`, inserts `realtime_events`, broadcasts over Redis Pub/Sub (`broadcast.rs`) | **Implemented (`VERIFIED`)**; identical advisory lock ID `748291041`. |
| `OutboxDispatcherWorker.kt` (`150ms` poll, `SKIP LOCKED` lease) | `dispatcher.rs` + `email_dispatch.rs` | Polls leased outbox events, routes payment/refund gateway dispatches, notification side-effects, and (Rust-only) AES-GCM encrypted `EMAIL_DELIVERY_REQUESTED` SMTP sends | **Implemented (`VERIFIED`)** with **CRITICAL COEXISTENCE HAZARD (`B-05`)**: Ktor `RealtimeEventMapper.kt` / worker filter only handles `PAYMENT_GATEWAY_ORDER_REQUESTED` and `REFUND_REQUESTED`. Running Ktor worker against a DB containing Rust `EMAIL_DELIVERY_REQUESTED` rows causes Ktor to mark email rows dispatched without sending SMTP. Also Rust dispatcher concurrency is hardcoded to `4`. |
| `ExpirySweepWorker.kt` (`15,000ms` sweep) | `expiry_sweep.rs` | Expires unpaid `PENDING_PAYMENT` orders past `expires_at`, releases inventory reservations (`EXPIRE_RELEASE`), releases slot/coupon holds, sweeps expired WS tickets/tokens | **Implemented (`VERIFIED`)**; runtime proof `UNVERIFIED`. |
| `RazorpayReconciliationWorker.kt` (`30,000ms` poll) | `reconciler.rs` + `pizzora-payments::reconcile` | Queries Razorpay Orders/Payments API for stale/ambiguous payment attempts and reconciles capture/fail/refund states | **Implemented (`VERIFIED`)**; sandbox/live runtime `UNVERIFIED`. |

---

## 7. Database & Migration Reconciliation Audit (`M0-07`)

### 7.1 Immutable Flyway V1–V3 vs SQLx 0001–0011 (`VERIFIED`)

Exact SHA-256 checksums computed in this session confirm byte-for-byte identity between Flyway (`backend/src/main/resources/db/migration/`) and SQLx (`rust/crates/pizzora-db/migrations/`):

| Flyway File | SQLx File | Verified SHA-256 | Role |
|---|---|---|---|
| `V1__core_schema.sql` | `0001_core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | Core schema (46 tables) |
| `V2__seed_rbac_and_settings.sql` | `0002_seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | Seed RBAC roles/permissions & restaurant settings |
| `V3__hot_path_indexes.sql` | `0003_hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | Hot-path indexes (13 indexes) |

Additional SQLx migrations present in `rust/crates/pizzora-db/migrations/` (`VERIFIED`):
- `0004_product_toppings.sql`
- `0005_cheeses.sql`
- `0006_sauces.sql`
- `0007_standard_toppings.sql`
- `0008_half_and_half.sql`
- `0009_cart_modifier_columns.sql`
- `0010_order_modifier_columns.sql`
- `0011_modifier_indexes.sql`

### 7.2 Migration Engine & Proposal Reconciliation (`VERIFIED` + `BLOCKED`)

1. **Advisory Lock & Invariants (`migrator.rs`):** Holds PostgreSQL advisory lock `884_210_001`. Verifies Flyway CRC32 checksum oracle (`V1`–`V3`) during Flyway-to-SQLx adoption, verifies `51` `EXPECTED_TABLES` (`46` baseline + `5` Phase 8 tables: `product_toppings`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`), and verifies `25` indexes (`13` V3 + `12` Phase 8 modifier indexes).
2. **Missing Constraint Verification (`VERIFIED` discrepancy vs docs):** `docs/RUST_PORT_ARCHITECTURE.md` (§6.2) claims `EXPECTED_PHASE8_CONSTRAINTS` (19 constraints) is implemented in `migrator.rs`; direct inspection confirms `EXPECTED_PHASE8_CONSTRAINTS` does **NOT** exist in `rust/crates/pizzora-db/src/migrator.rs`. Must be implemented/verified in M2!
3. **Runbook Drift (`VERIFIED`):** `infra/RUNBOOK.md` §12.2 expects `applied_or_verified_versions: [1, 2, 3]` and V1–V3 parity only, whereas `migrator.rs` tracks versions `1..=11`.
4. **Proposals `0020`–`0027` / `V12`–`V19` / nightly `0004_custom_pizza_builder.sql`:** **0 files** exist in `backend/` or `rust/crates/pizzora-db/migrations/`. They represent rejected/unadopted proposals (`RUST_PORT_ARCHITECTURE.md` §6.2) and remain out of scope unless owner-amended.
5. **Startup Separation (`VERIFIED`):** `backend` (`Application.kt`) and `pizzora-api` (`main.rs`) both support `--migrate-only` and `RUN_MIGRATIONS_ON_STARTUP=false` read-only schema checks. Ktor `DatabaseFactory.kt:69-75` fails if any Flyway migrations remain pending, and `infra/docker-compose.ktor-rollback.yml:6` enforces `RUN_MIGRATIONS_ON_STARTUP=false` on rollback so Flyway does not choke on additive `0004`–`0011` objects.
6. **Applied History Unknown (`BLOCKED` — `UD-06` / `B-04`):** Shared/production PostgreSQL applied migration state has not been collected (`UNVERIFIED` / `BLOCKED` pending owner/DBA attestation).

---

## 8. Android API Client, Contracts & UniFFI Integration Audit (`M0-08`, `M0-09`)

### 8.1 Android Networking, Persistence & Contracts (`VERIFIED`)

- **`PizzoraApiClient.kt` (1,047 lines):** Uses Ktor HTTP client against `BuildConfig.API_BASE_URL` (release default `https://api.pizzora.app`), expects `access_token` / `refresh_token` (`snake_case` via `AuthDto.kt`), implements single-flight token refresh on `/api/v1/auth/refresh`, passes `Idempotency-Key` headers on checkout/retry/refund, and consumes **77 distinct normalized HTTP/WS endpoints** matching the 104-handler Ktor/Axum surface (`VERIFIED`).
  - **Gap (`B-09`):** Customer payment retry / refund idempotency keys in Android UI/repositories use ephemeral per-request UUIDs rather than durable Room-persisted intent keys across process death (`PRIOR_EVIDENCE` / `INFERRED` — needs M6/M9 hardening).
- **`WebSocketEventClient.kt`:** Exchanges JWT via `POST /api/v1/auth/ws-ticket`, connects to `/ws/v1/events?ticket=...&since_seq=...`, handles ping/pong and replay cursor via `GET /api/v1/events/replay?since_seq=...&limit=...`.
- **`TokenManager.kt`:** Stores tokens in Jetpack DataStore encrypted with Android Keystore AES-256-GCM (`pizzora_secure_prefs.preferences_pb`), excluded from backup/cloud extraction rules (`infra/security-check.sh:45-50`).
- **Room Database (`PizzoraDatabase.kt`, `app/schemas/`):** Committed source declares `version = 3`, and `app/schemas/.../` contains **only `2.json` and `3.json`** (`VERIFIED` — no `4.json` exists in this workspace). Session transition coordinator isolates/wipes cached cart and notifications on user switch.
- **DTO Serialization (`shared/contracts`):** Uses `kotlinx.serialization` with explicit `@SerialName` (`snake_case` for most DTOs, **except Phase 8 `ReorderResponseDto` / `ReorderItemDto` / `ReorderUnavailableDto` which require `camelCase` per `OrderDto.kt:193-229`** — where Rust currently mismatches `OrderDto.kt`!).

### 8.2 UniFFI Integration (`app/build.gradle.kts`, `DomainBridge.kt`, `pizzora-uniffi`) (`VERIFIED`)

- **`DomainBridge.kt` & `UniffiRustDomainBridge.kt`:** Android abstracts domain logic behind `DomainBridge`. `PlatformRustDomainBridgeProvider` attempts reflection/load of native `pizzora_uniffi` + UniFFI-generated bindings and falls back to `KotlinContractsDomainBridge` (`return null` -> fallback) when native libs or bindings are unavailable (`VERIFIED`).
- **`pizzora-uniffi/src/lib.rs` (3,163 lines):** Already exports **21 `#[uniffi::export]` functions**, including the Phase 8 functions (`pricing_calculate_unit_price_paise`, `pricing_calculate_standard_toppings_extra_paise`, `pricing_validate_half_and_half`, `cart_validate_with_modifiers`, `catalog_check_modifier_availability`, `reorder_validate_items`), with `half_and_half_left/right_topping_ids` ID-keyed fields and `CartValidationIssueCode::as_str()` SCREAMING_SNAKE_CASE mapping (`VERIFIED` — confirming `M3` fixes are present in source).
- **Remaining UniFFI Gaps (`B-07` / `B-11`):**
  1. `UniffiRustDomainBridge.kt` does **not** yet wire/consume the 6 Phase 8 modifier/reorder FFI functions in Android (`B-07`, M9 task).
  2. Native `.so` compilation (`cargo-ndk` / `rust:1.88.0` Android targets) and runtime `UniffiRustDomainBridge` activation (vs silent Kotlin fallback) are **unproven (`UNVERIFIED`)** in this environment.

---

## 9. Authentication & Better Auth Audit (`M0-10`)

- **Target mandate:** Target architecture designates **Better Auth**.
- **Repository reality (`VERIFIED`):** Workspace-wide searches confirm **0 Better Auth dependencies, SDKs, routes, tables, schemas, or client integration flows** anywhere in `rust/`, `backend/`, `app/`, `.railway/`, or `infra/`.
- **Implemented Auth in Both Stacks (`VERIFIED`):**
  - `backend/` (`AuthService.kt`, `JwtTokenProvider.kt`, `PasswordHasher.kt`, `AuthorizationService.kt`) and `rust/crates/pizzora-auth/src/lib.rs` implement an identical custom auth protocol:
    - Passwords hashed with Argon2id (verified by golden fixture `tools/golden-vectors/ktor_argon2id_fixtures.json`).
    - Access tokens signed HS256 (`iss = "pizzora-api"`, `ttl = 900s`, claims `sub`, `sid`, `role`, `jti`, `iat`, `exp`).
    - Refresh tokens: opaque 32-byte random base64url stored as SHA-256 hex in `refresh_tokens`, rotated with reuse-detection revoking the entire session family (`30d` TTL).
    - WS tickets: 30s single-use tokens in Redis/Postgres (`ws_tickets`).
    - 3 RBAC roles (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`) mapped to DB `role_permissions` (e.g., `orders:read_own`, `kds:operate`, `owner:catalog_manage`, `owner:refund_execute`).
- **Key Divergences (`VERIFIED`):**
  1. **Better Auth Gap (`UD-09` / `B-01`, Critical `OWNER_DECISION_REQUIRED`):** Must decide in `M1-05` whether to (Path A) introduce Better Auth as an external/sidecar identity service + update Android/Rust contracts before `M4`, or (Path B) formally amend the target architecture to ratify the shared custom HS256+Argon2id `pizzora-auth` service as authoritative.
  2. **Email Delivery Mode (`B-06`, rows 1–3):** Ktor delivers verification/resend/password-reset emails synchronously during the HTTP request (`EmailDeliveryProvider`), whereas Rust `pizzora-auth` writes AES-GCM encrypted `EMAIL_DELIVERY_REQUESTED` rows into `outbox_events` for asynchronous `pizzora-workers` SMTP dispatch.

---

## 10. Razorpay Payments & Audit Lifecycle Audit (`M0-11`)

- **Receipt Format:** `pizzora-payments/src/receipts.rs` vs `backend/.../razorpay/RazorpayReceiptFormatter.kt`, backed by `tools/golden-vectors/razorpay_receipts.json` (`VERIFIED` present; execution `UNVERIFIED`).
- **Signatures:** `pizzora-payments/src/signatures.rs` & `webhook.rs:25-75` verify `X-Razorpay-Signature` HMAC-SHA256 over **raw request bytes before JSON parsing** (`VERIFIED`), log `RAZORPAY_WEBHOOK_INVALID_SIGNATURE` audit rows, and handle idempotent `payment_events` insertion.
- **Capture, Retries, Refunds, Reconciliation:** Implemented in `pizzora-payments/src/{capture,retry_and_verify,refunds,reconcile,failed_webhook}.rs`, reserving/committing/restoring inventory (`InventoryService`) and updating coupons/slots/order state atomically.
- **Verified Gaps & Divergences (`VERIFIED`):**
  1. **Capture Amount Mismatch Audit Parity (`B-06` rows 6–7):** In `pizzora-payments/src/capture.rs:113-128`, when captured/verified amount disagrees with expected order amount, Rust immediately returns `PaymentError::Conflict("PAYMENT_AMOUNT_MISMATCH")` **without** recording a `PAYMENT_AMOUNT_MISMATCH` row in `audit_logs` (unlike Ktor `PaymentService.kt:479-485`, which logs the anomaly first).
  2. **Crash Window & Durable Intent Keys (`B-09`):** External Razorpay order creation HTTP call occurs outside DB transaction lock; crash before persisting `gateway_order_id` lacks a documented orphan recovery rule, and Android ephemeral retry/refund keys need durable client intent persistence (`M6`/`M9`).

---

## 11. Railway, Docker, Monitoring & CI/CD Audit (`M0-12`)

- **Dockerfiles (`VERIFIED`):**
  - `infra/Dockerfile.rust`: Multi-stage `cargo-chef` build pinned to `rust:1.88.0-bookworm`, builds both `pizzora-api` and `pizzora-workers` release binaries using `--locked`, runs as non-root user `pizzora` on minimal Debian runtime.
  - `infra/Dockerfile.backend`: Preserved Kotlin/Ktor image build.
- **Compose Stacks (`VERIFIED`):**
  - `infra/docker-compose.prod.yml`: PG 18, Redis 7, `migrate` (`pizzora-api --migrate-only`), `backend` (`pizzora-api`, `RUN_MIGRATIONS_ON_STARTUP=false`, port `8080`), `worker` (`pizzora-workers`, port `8081`), Caddy `2.9`, Prometheus `v3.2.1` (`monitoring` profile).
  - `infra/docker-compose.rust-staging.yml`: Isolated staging compose stack with PG 18 (`5433`), Redis (`6380`), Mailpit (`1026`/`8026`), `rust-migrate`, `rust-api`, `rust-worker` (separate staging secrets).
  - `infra/docker-compose.ktor-rollback.yml`: Restores both Ktor `backend` AND Ktor `worker` (`WorkerMainKt`), enforcing `RUN_MIGRATIONS_ON_STARTUP=false`.
- **Railway IaC (`.railway/*.ts`) (`VERIFIED`):**
  - `.railway/railway.ts`: Targets existing live project `bubbly-peace` with services `pizzabi` + `pizzabi-worker` (must NOT be modified/applied until M12 cutover approval).
  - `.railway/railway.template.ts`: Deploys `pizzabi` + `pizzabi-worker` + Mailpit pointing to mutable GitHub `branch: "main"` (`B-13` — should pin immutable digest for production/staging gates).
  - `.railway/railway.ktor-rollback.ts`: **CRITICAL DEFECT (`B-14`)** — Rollback Railway template restores only the Ktor API (`pizzabi`) and **omits the Ktor worker service (`pizzabi-worker`)**, plus has no quarantine policy for Rust-authored `EMAIL_DELIVERY_REQUESTED` outbox rows (`B-05`).
- **Smoke Script & Edge Hardening (`VERIFIED`):**
  - `infra/scripts/verify-production-cutover.sh`: **DEFECTIVE (`B-15`)** — Checks `accessToken`/`refreshToken` (`camelCase`) and top-level `code`/`message`, whereas actual API wire format is `access_token`/`refresh_token` and nested `{error:{code,message}}`. Also allows auth/worker checks to be skipped.
  - `infra/RUNBOOK.md`: §12.2 still checks `applied_or_verified_versions: [1, 2, 3]` instead of `0001`–`0011` (`VERIFIED`).
  - **Single-Service vs Two-Service Topology Conflict (`OWNER_DECISION_REQUIRED`):** `.railway/railway.ts`, `docker-compose.prod.yml`, and `Dockerfile.rust` keep `pizzora-api` and `pizzora-workers` as two separate services (`B-2`), whereas `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` (`D9-05`/`D9-07`) mandates single-service consolidation. Must be resolved in `M1`.
  - **CI Workflows (`VERIFIED`):**
    - `.github/workflows/security-and-ci.yml`: Implements fast-tier vs nightly/full-tier (`cron: '17 2 * * *'`) running `infra/security-check.sh`, Kotlin backend/contract tests, Android unit/Robolectric tests, Rust `fmt`/`clippy`/hermetic + PG 18/Redis 7 ignored integration tests, and Docker build smoke.
    - `.github/workflows/publish-rust-backend.yml` & `.github/workflows/publish-backend.yml`: GHCR image validation & publishing workflows.

---

## 12. Existing Test Suites, Golden Vectors & Historical Evidence Classification (`M0-13`)

### 12.1 Repository Test & Golden Vector Inventory (`VERIFIED`)

| Suite / Fixture | Verified File / Test Count | Execution in M0 | Status Classification |
|---|---|---|---|
| `rust/crates/*` tests | **106** `#[test]`/`#[tokio::test]` markers (`84` non-ignored + `22` `#[ignore]` PG 18.6 integration tests) | **NOT EXECUTED** (`cargo` / `rustc` missing in container) | `UNVERIFIED` locally; prior M3 run claims `84/0/22` & `22/0` are `PRIOR_EVIDENCE` |
| `backend/src/test` (Kotlin/Ktor) | **31** `.kt` test files (`Phase2`–`Phase20`, `M3CartParityVectorTest`, `SmokeTest`, etc.) | **NOT EXECUTED** (requires Gradle/PG/Docker) | `UNVERIFIED` locally |
| `shared/contracts/src/test` | **8** `.kt` test files (`ContractsFoundationTest`, `GoldenVectorParityExportTest`, `M3IssueCodeSerialNameParityTest`, `PricingEngineTest`, `OrderStateMachineTest`, `PaymentStateMachineTest`, `OrderCausalTrackerTest`, `Phase8SerializationTest`) | **NOT EXECUTED** (`PRIOR_EVIDENCE`: 41/0) | `UNVERIFIED` locally |
| `app/src/test` (Android JVM / Robolectric) | **42** `.kt` files (`Phase1`–`Phase20`, `RazorpayCheckoutIntegrationTest`, `Phase4UniFfiDomainBridgeRobolectricTest`, etc.) | **NOT EXECUTED** | `UNVERIFIED` locally (`PRIOR_EVIDENCE` notes 1 intermittent coroutine failure in `Phase16NotificationsRobolectricTest`) |
| `app/src/androidTest` (Instrumentation) | **2** `.kt` files (`ExampleInstrumentedTest`, `UpdateSystemInstrumentedTest`) | **NOT EXECUTED** (no Android emulator/device) | `UNVERIFIED` |
| `tools/golden-vectors/` | **7** JSON fixtures (`flyway_11_3_4_checksums.json`, `ktor_argon2id_fixtures.json`, `pizzora_core_parity.json`, `pizzora_m3_core_parity.json`, `pizzora_phase8_modifier_vectors.json`, `razorpay_receipts.json`, `storage_key_parity.json`) | Verified present (`VERIFIED`); fixtures not executed | Fixtures `VERIFIED` on disk; parity execution `UNVERIFIED` in M0 |
| Historical Docs (`RUST_PORT_ARCHITECTURE.md`, `RUST_PORT_M3_REPORT.md`, `RUST_BACKEND_PORT_ROADMAP.html`) | Read completely / queried (`VERIFIED` files exist) | Inspected; missing `M1`/`M2` reports & `qa-artifacts/` noted | Test/run numbers inside are `PRIOR_EVIDENCE` only; `EXPECTED_PHASE8_CONSTRAINTS` claim in `RUST_PORT_ARCHITECTURE.md` is **contradicted** by `migrator.rs` (`VERIFIED`) |

---

## 13. Comprehensive Divergences, Blockers & Owner Decisions Register

### 13.1 Active Technical Blockers & Divergences

| ID | Category | Severity | Verified Evidence / Description | Target Milestone |
|---|---|---|---|---|
| **BL-01** | Toolchain (`M0`) | High | `cargo` and `rustc` are not installed in the Gemini Studio runtime (`cargo: not found`), preventing compilation, clippy, and hermetic Rust unit tests in this environment. | M2–M12 gates |
| **BL-02** | Missing Prior Artifacts | Medium | `docs/RUST_PORT_M1_REPORT.md`, `docs/RUST_PORT_M2_REPORT.md`, `docs/M2_OWNER_PREREQUISITES_GUIDE.md`, and `qa-artifacts/phase8/parity/...` referenced by existing docs do not exist in the workspace. | M0 / M1 |
| **BL-03** | Migrator Constraint Drift | Critical | `migrator.rs` does **not** contain `EXPECTED_PHASE8_CONSTRAINTS` despite `docs/RUST_PORT_ARCHITECTURE.md` §6.2 claiming it is implemented. | M2 |
| **BL-04** | Shared DB History (`UD-06` / `B-04`) | Critical | Zero read-only applied-history evidence collected from shared staging/production DBs; production/shared PostgreSQL must never be touched without DBA attestation. | M2 / M11 |
| **BL-05** | Reorder Wire & Fallback Parity (`B-16`) | High | (1) `ReorderItemDto` & `ReorderUnavailableDto` (`orders.rs:1409-1448`) serialize `snake_case` instead of `camelCase` (`OrderDto.kt:193-220`); (2) `orders.rs:316-318` maps malformed UUIDs to nil UUID and lacks full name-matching fallback for historical orders. | M1 / M6 / M8 |
| **BL-06** | Inventory Adjust Default (`B-06`) | Medium | `AdjustInventoryRequest.reason` (`inventory.rs:135`) lacks `#[serde(default = MANUAL_ADJUST)]` matching `InventoryDto.kt:42`. | M1 / M8 |
| **BL-07** | Payment Capture Audit (`B-06`) | High | `pizzora-payments/src/capture.rs:113-128` omits writing `PAYMENT_AMOUNT_MISMATCH` audit log row before rejecting mismatch. | M6 |
| **BL-08** | Rust-Only Cart Rules (`B-20`) | Medium | `ensure_half_and_half_config_matches` + `is_active = TRUE` lookup filter alter hard-write validation codes compared to Kotlin `CartService`. | M5 |
| **BL-09** | Mixed Worker Outbox Hazard (`B-05`) | Critical | Ktor `WorkerMain` ignores `EMAIL_DELIVERY_REQUESTED`; mixed Ktor/Rust workers on one DB silently drop encrypted Rust emails. | M7 / M10 / M12 |
| **BL-10** | Worker Supervision & Concurrency (`B-08`) | High | `pizzora-workers/src/runtime.rs` lacks per-loop panic-restart supervision and hardcodes dispatcher concurrency `4`. | M7 |
| **BL-11** | Public `/metrics` & CORS `Any` & Bootstrap (`pizzora-api`) | High | `router.rs:36` (`CorsLayer::allow_origin(Any)`), `router.rs:58` (unauthenticated `/metrics`), and `main.rs:122-146` (`BOOTSTRAP_OWNER_*` running on normal API boot if env vars stay set). | M8 / M10 |
| **BL-12** | Defective Rollback IaC & Cutover Script (`B-14`, `B-15`) | Critical | `.railway/railway.ktor-rollback.ts` omits `pizzabi-worker`; `verify-production-cutover.sh` checks `camelCase` `accessToken` + top-level error JSON; `infra/RUNBOOK.md` §12.2 checks V1–V3 only. | M10 |
| **BL-13** | UniFFI Unwired Phase 8 & Native Provenance (`B-07`, `B-11`) | High | `UniffiRustDomainBridge.kt` does not invoke the 6 Phase 8 FFI functions and `PlatformRustDomainBridgeProvider` silently falls back to Kotlin; native `.so` build provenance unverified. | M9 |

### 13.2 Owner Decisions Required (`OWNER_DECISION_REQUIRED`)

| Decision ID | Topic | Open Question & Options | Affected Milestones |
|---|---|---|---|
| **UD-09 / B-01** | **Better Auth vs Custom JWT (`M1-05`)** | **Path A:** Integrate Better Auth as identity authority (add SDK/service/tables, migrate Android & Rust routes before M4) **OR Path B:** Formally amend target charter to keep shared custom HS256 JWT + Argon2id (`pizzora-auth`) as single identity authority. | M1, M4, M9 |
| **OD-ARCH-01** | **API + Worker Service Topology** | Confirm 2 separate services (`pizzora-api` + `pizzora-workers`, per master architecture, `Dockerfile.rust`, `.railway/railway.ts`, `M7`) **vs** Phase 9 doc `D9-05`/`D9-07` single-service consolidation. | M1, M7, M10 |
| **OD-15 / B-06** | **Auth Email Delivery Mode** | Retain synchronous inline SMTP (`AuthService.kt` parity) **vs** ratify Rust's AES-GCM encrypted outbox + async worker SMTP (`pizzora-auth` + `pizzora-workers`) with defined retry/DLQ policy. | M1, M4, M7 |
| **UD-05 / UD-06** | **DB Lineage Confirmation & Shared History** | Confirm SQLx `0001`–`0011` permanently over unadopted `0020`–`0027`/`V12`–`V19` proposals (`UD-05`), and supply read-only applied-history attestation for staging/production (`UD-06`). | M1, M2, M11 |
| **UD-01..UD-04** | **Pizza Builder & Inventory Policy** | Whether to keep Phase 8 `ui-ux-changes` rules permanently (frozen in M3 tests) vs ever importing nightly `0004_custom_pizza_builder` / recipe scaling policies. | M1, M3, M5 |
| **UD-07 / B-12** | **Android Room Schema Policy** | Confirm Room `v3` remains baseline or specify `MIGRATION_3_4` + v4 export requirements. | M1, M9 |
| **B-09 / UD-10 / UD-11** | **Payment Crash Recovery, Quote Identity & Durable Intents** | Approve orphan Razorpay gateway order recovery rule, server quote identity/expiry rules, and Room-persisted client payment/refund idempotency keys. | M1, M5, M6, M9 |
| **B-17 / UD-13** | **Production Cutover & Protected Data** | Staging provisioning approval (`M11`), separate production cutover approval, protected auth/payment data disposition (`UD-13`), and separate post-soak Ktor retirement approval (`M12`). | M11, M12 |

---

## 14. M1 Readiness Checklist (`M0-14`)

- [x] Overall system architecture, module boundaries, and precedent conflicts audited (`M0-01`).
- [x] All 8 Rust crates (`Cargo.toml`, `src/`, tests, gaps) inventoried (`M0-02`).
- [x] All 104 Ktor HTTP/WS endpoints inventoried and mapped 1:1 against `pizzora-api/src/router.rs` (`M0-03`, `M0-04`).
- [x] All 4 Ktor workers inventoried and mapped against `pizzora-workers` (`M0-05`, `M0-06`).
- [x] Flyway `V1`–`V3` (SHA-256 verified) vs SQLx `0001`–`0011` and `migrator.rs` reconciled (`M0-07`).
- [x] Android API client (77 endpoints), DTOs (`shared/contracts`), Room `v3`, and `pizzora-uniffi` audited (`M0-08`, `M0-09`).
- [x] Custom auth vs Better Auth gap audited (`M0-10`).
- [x] Razorpay payment lifecycle, webhook raw-body HMAC, and capture audit gap audited (`M0-11`).
- [x] Railway IaC, Dockerfiles, Compose stacks, monitoring, runbook, smoke script, and CI workflows audited (`M0-12`).
- [x] Existing test suites and golden vectors inventoried and separated into `VERIFIED` vs `PRIOR_EVIDENCE` vs `UNVERIFIED` (`M0-13`).
- [x] Persistent `PROGRESS.md` created and `docs/RUST_PORT_BASELINE.md` finalized (`M0-14`).

**M0 Conclusion:** Repository reconnaissance is complete. **Next Task: `M1-01` (Complete route responsibility matrix)** followed immediately by `M1-02`..`M1-09` (including presenting the **OWNER_DECISION_REQUIRED** items above before any `M2`+ implementation/schema/auth changes).
