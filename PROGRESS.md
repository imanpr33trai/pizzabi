# PIZZORA — Autonomous Ktor-to-Rust Backend Migration Progress

> **Last Updated:** 2026-12-08T02:06:00-08:00  
> **Status Vocabulary:** `NOT_STARTED` | `PLANNED` | `READY` | `IN_PROGRESS` | `COMPLETED` | `BLOCKED` | `OWNER_DECISION_REQUIRED` | `DEFERRED` | `CANCELLED`

---

## A. Project Overview

- **Project Name:** PIZZORA
- **Migration Objective:** Migrate the authoritative PIZZORA backend from Kotlin/Ktor to Rust (Axum/Tokio/SQLx) while preserving business behavior, API compatibility, database integrity, authentication, Razorpay payments, background workers, and Android + UniFFI integration.
- **Source Architecture:** Kotlin/Ktor (`backend/`), Exposed + Flyway V1–V3 (`backend/src/main/resources/db/migration/`), shared Kotlin contracts (`shared/contracts/`), Android Jetpack Compose (`app/`, Room v3) with optional/fallback Rust UniFFI bridge (`rust/crates/pizzora-uniffi`), Railway deployment.
- **Target Architecture:**
  - Android: Kotlin and Jetpack Compose (`app/`)
  - Shared domain logic: Rust with UniFFI (`pizzora-core`, `pizzora-uniffi`)
  - HTTP backend: Rust with Axum (`pizzora-api`)
  - Async runtime: Tokio
  - Middleware: Tower
  - Database: PostgreSQL
  - Database access and migrations: SQLx (`pizzora-db`)
  - Cache and event infrastructure: Redis
  - Authentication: Better Auth *(Target charter mandate; currently `OWNER_DECISION_REQUIRED` `UD-09` because zero Better Auth implementation exists in repo)*
  - Payments: Razorpay (`pizzora-payments`)
  - Background workers: Rust (`pizzora-workers`)
  - Deployment: Railway
  - Existing Ktor backend: Retained until Rust passes all required verification and receives explicit production cutover approval.
- **Current Migration Phase:** Phase 0 Complete — Ready for Phase 1 (Architecture & Contract Closure)
- **Current Milestone:** `M0` (`COMPLETED`) -> Next: `M1` (`READY`)
- **Current Task:** `M0-01` .. `M0-14` (`COMPLETED`); next task `M1-01` (`READY`)
- **Overall Migration Status:** `IN_PROGRESS` (M0 baseline audit complete; M1 contract/architecture closure ready; M2–M12 gated on toolchain, live PG 18.6, and owner decisions)

---

## B. Architecture Decisions

- **AD-01 (Baseline Workspace Structure):** Preserve the existing 8-crate Rust workspace (`pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`) unless an explicit owner decision alters topology. *(Status: `VERIFIED` in `rust/Cargo.toml`; service consolidation between `pizzora-api` and `pizzora-workers` vs separate binaries requires M1 reconciliation `OD-ARCH-01`).*
- **AD-02 (Immutable Migration History):** Flyway `V1__core_schema.sql` through `V3__hot_path_indexes.sql` (`backend/src/main/resources/db/migration/`) and SQLx `0001`–`0003` (`rust/crates/pizzora-db/migrations/`) are byte-for-byte SHA-256 identical (`VERIFIED`) and immutable; additive lineage `0004`–`0011` is present in `pizzora-db` while proposed `0020`–`0027`/`V12`–`V19` are absent (`VERIFIED`). Note: `docs/RUST_PORT_ARCHITECTURE.md` §6.2 claims `EXPECTED_PHASE8_CONSTRAINTS` exists in `migrator.rs`, which is contradicted by current source (`VERIFIED` absent).
- **AD-03 (Retained Ktor Backend Until Cutover):** Existing Ktor backend (`backend/`) remains production-authoritative until Rust passes all required verification (`M2`–`M11`) and receives explicit production cutover + separate Ktor retirement approvals (`M12`). *(Status: `VERIFIED` mandatory rule).*
- **AD-04 (Identity Authority Baseline & Better Auth Conflict):** Both Ktor (`AuthService.kt`/`JwtTokenProvider.kt`) and Rust (`pizzora-auth`) currently implement custom HS256 JWT (`iss = "pizzora-api"`) + Argon2id (`VERIFIED`), with **zero** Better Auth code in repository (`VERIFIED`). Custom auth cannot be silently relabeled as Better Auth; `M1-05` (`UD-09` / `B-01`) must settle Path A vs Path B with owner sign-off.
- **AD-05 (Wire Compatibility Rules):** API responses use nested `{error:{code,message,details},correlation_id,timestamp}` error envelopes and `snake_case` DTOs, except Phase 8 reorder DTOs (`ReorderResponseDto`, `ReorderItemDto`, `ReorderUnavailableDto`) which require `camelCase` per `shared/contracts/OrderDto.kt` (`VERIFIED`). Rust `pizzora-db/src/orders.rs:1409-1448` currently serializes `ReorderItemDto`/`ReorderUnavailableDto` as `snake_case` and must be fixed.
- **AD-06 (Mixed Worker Outbox Prohibition):** Ktor `WorkerMain` ignores `EMAIL_DELIVERY_REQUESTED` rows produced by Rust `pizzora-auth` (`B-05`). Ktor and Rust workers must never consume the same database outbox concurrently, and Railway Ktor rollback must restore Ktor worker alongside Ktor API (`B-14`).

---

## C. Complete Migration Roadmap (M0–M12)

### M0 — Repository and baseline verification
**Milestone Status:** `COMPLETED` *(Inspection & documentation completed; Rust/Gradle/DB runtime tests NOT EXECUTED due to missing `cargo`/PG/Android SDK — see Section F & G)*

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M0-01 | Inspect the existing architecture | Understand overall system topology and module boundaries | Inspect root configs, `shared/contracts`, `backend/`, `rust/`, `app/`, `infra/`, and existing `docs/`. | None | P0 | `COMPLETED` | Architecture components and boundaries documented with evidence classification. | File inspection across modules. | None | `docs/RUST_PORT_BASELINE.md` §3, `Application.kt`, `WorkerMain.kt`, `rust/Cargo.toml` |
| M0-02 | Inventory all eight Rust crates | Document exact implementation status of every Rust crate | Inspect `Cargo.toml` and `src/` for `pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`. | M0-01 | P0 | `COMPLETED` | Each crate documented with responsibilities, modules, public interfaces, deps, gaps, tests, limitations. | File inspection + toolchain check (`cargo` not installed). | BL-01 (`cargo` absent for runtime test execution) | `docs/RUST_PORT_BASELINE.md` §4; `rust/crates/*/Cargo.toml`, `src/` |
| M0-03 | Inventory Ktor routes | Catalog every HTTP and WebSocket route in Ktor backend | Inspect all `*Routes.kt` and `Application.kt` in `backend/src/main/kotlin/`. | M0-01 | P0 | `COMPLETED` | Complete list of Ktor endpoints, methods, auth guards, and handlers. | File inspection of Ktor route files. | None | `docs/RUST_PORT_BASELINE.md` §5; `Application.kt` + 22 `*Routes.kt` (104 endpoints) |
| M0-04 | Map Ktor routes to Rust equivalents | Compare Ktor routes against existing `pizzora-api` routes | Inspect `rust/crates/pizzora-api/src/routes/` and `router.rs` against Ktor routes. | M0-02, M0-03 | P0 | `COMPLETED` | Every Ktor route mapped as implemented, partial, stubbed, or missing in Rust. | Cross-reference Ktor and Axum route trees. | None | `docs/RUST_PORT_BASELINE.md` §5; `router.rs` (82 routes / 104 handlers + discrepancies) |
| M0-05 | Inventory Ktor workers | Catalog all Ktor background workers and scheduling | Inspect `backend/src/main/kotlin/com/pizzora/backend/worker/`. | M0-01 | P0 | `COMPLETED` | All Ktor worker loops, leases, outbox/reconciliation/expiry logic documented. | File inspection of `worker/*.kt`. | None | `docs/RUST_PORT_BASELINE.md` §6; `WorkerMain.kt` + 4 worker `.kt` files |
| M0-06 | Map worker responsibilities to Rust | Compare Ktor workers against `pizzora-workers` | Inspect `rust/crates/pizzora-workers/src/` and map parity/gaps. | M0-02, M0-05 | P0 | `COMPLETED` | Side-by-side worker responsibility mapping and gap list. | Cross-reference Ktor workers and `pizzora-workers`. | None | `docs/RUST_PORT_BASELINE.md` §6; `runtime.rs`, `sequencer.rs`, `dispatcher.rs`, `expiry_sweep.rs`, `reconciler.rs` |
| M0-07 | Audit SQLx migrations and Flyway history | Reconcile Flyway V1–V3 and SQLx 0001–0011+ migrations | Inspect `backend/src/main/resources/db/migration/` and `rust/crates/pizzora-db/migrations/` and migrator code. | M0-01 | P0 | `COMPLETED` | Exact inventory of Flyway and SQLx migration files, tracking tables, locks, and discrepancies. | File inspection + SHA-256 check on V1–V3/0001–0003. | BL-03 (`EXPECTED_PHASE8_CONSTRAINTS` missing), BL-04 (`UD-06` shared DB history) | `docs/RUST_PORT_BASELINE.md` §7; `migrator.rs`, `DatabaseFactory.kt`, `migrations/` |
| M0-08 | Inspect Android API clients and DTOs | Identify Android network expectations and Room/contract dependencies | Inspect `PizzoraApiClient.kt`, `WebSocketEventClient.kt`, `TokenManager.kt`, `OrderSyncWorker.kt`, `shared/contracts`. | M0-01 | P0 | `COMPLETED` | Android endpoint expectations, headers, DTOs, and auth flow documented. | File inspection of Android network & contracts. | None | `docs/RUST_PORT_BASELINE.md` §8; `PizzoraApiClient.kt`, `PizzoraDatabase.kt` (v3), `OrderDto.kt` |
| M0-09 | Inspect UniFFI integration | Verify current UniFFI bindings, fallback, and Gradle wiring | Inspect `app/build.gradle.kts`, `pizzora-uniffi`, `uniffiBridge`, `uniffiFallback`, `DomainBridge.kt`. | M0-01, M0-02 | P0 | `COMPLETED` | UniFFI build/fallback paths, exported functions, and parity status documented. | File inspection of Gradle + UniFFI sources. | None | `docs/RUST_PORT_BASELINE.md` §8.2; `pizzora-uniffi/src/lib.rs` (21 exports), `UniffiRustDomainBridge.kt` |
| M0-10 | Audit Better Auth | Check current auth implementation vs Better Auth target | Inspect `pizzora-auth`, `AuthRoutes.kt`, `AuthService.kt`, `JwtTokenProvider.kt`, and `docs/`. | M0-01, M0-02 | P0 | `COMPLETED` | Current custom JWT/Argon2id auth vs Better Auth references/gaps documented. | File inspection of auth code and docs. | `UD-09` (`OWNER_DECISION_REQUIRED`) | `docs/RUST_PORT_BASELINE.md` §9; `pizzora-auth/src/lib.rs`, `AuthService.kt` |
| M0-11 | Audit Razorpay | Verify Razorpay payment, webhook, signature, and reconciliation logic | Inspect `pizzora-payments` and `backend/.../payments/` + `razorpay/`. | M0-01, M0-02 | P0 | `COMPLETED` | Payment lifecycle parity, signature checks, receipt formatting, and gaps documented. | File inspection of Kotlin and Rust payment modules. | None | `docs/RUST_PORT_BASELINE.md` §10; `webhook.rs`, `capture.rs`, `receipts.rs` |
| M0-12 | Audit Railway and CI/CD | Inspect Railway templates, Dockerfiles, Caddy/Nginx, and GitHub workflows | Inspect `.railway/`, `infra/`, `.github/workflows/`, `.env.example`, `release-policy.json`. | M0-01 | P0 | `COMPLETED` | Deployment topology, env vars, health checks, rollback scripts, and CI gates documented. | File inspection of infra & CI files. | None | `docs/RUST_PORT_BASELINE.md` §11; `.railway/*`, `infra/*`, `.github/workflows/*` |
| M0-13 | Review existing tests and historical evidence | Inventory existing test suites, golden vectors, and prior docs | Inspect `tools/golden-vectors/`, `docs/`, `backend/src/test`, `rust/**/tests`, `app/src/test`. | M0-01 | P0 | `COMPLETED` | Test inventory and historical docs classified as `VERIFIED` vs `PRIOR_EVIDENCE` vs `UNVERIFIED`. | Test file/marker counts via CLI + doc inspection (`cargo` absent). | BL-01 (`cargo` absent), BL-02 (missing prior M1/M2 reports & `qa-artifacts/`) | `docs/RUST_PORT_BASELINE.md` §12 |
| M0-14 | Produce RUST_PORT_BASELINE.md | Write complete technical baseline audit and determine M1 readiness | Synthesize M0-01..M0-13 into `docs/RUST_PORT_BASELINE.md` and update `PROGRESS.md`. | M0-01..M0-13 | P0 | `COMPLETED` | `docs/RUST_PORT_BASELINE.md` and updated `PROGRESS.md` complete with evidence tags and M1 readiness. | Audit completeness review against Section 4 & Section 14. | None | `docs/RUST_PORT_BASELINE.md`, `PROGRESS.md` |

### M1 — Architecture and contract closure
**Milestone Status:** `READY` *(Next milestone; M1-01 ready to start in fresh session)*

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M1-01 | Complete route responsibility matrix | Establish authoritative ownership of every endpoint | Produce complete route responsibility matrix mapping Ktor, Rust, and Better Auth ownership. | M0-14 | P0 | `READY` | Every route assigned single owner, auth policy, and target status. | Cross-checked against Ktor & Android clients. | None | — |
| M1-02 | Define Rust API contracts | Lock HTTP routes, query params, headers, and pagination/envelope rules | Document canonical API contracts in `docs/RUST_PORT_API_CONTRACTS.md`. | M1-01 | P0 | `NOT_STARTED` | All API endpoints and envelopes specified without ambiguity. | Contract parity review against `shared/contracts`. | None | — |
| M1-03 | Define request and response DTOs | Ensure JSON field names, types, and nullability match expectations | Align Rust `dto.rs` specs with Kotlin `shared/contracts` and Android expectations. | M1-02 | P0 | `NOT_STARTED` | Complete DTO schema inventory and mismatch list resolved. | Golden JSON schema comparison. | None | — |
| M1-04 | Define HTTP status and error contracts | Standardize error codes, envelopes, and status mappings | Align `ApiEnvelope`, `error.rs`, and Ktor `ErrorHandling.kt`. | M1-02 | P0 | `NOT_STARTED` | Error codes and HTTP status mappings documented and reconciled. | Cross-check error handling paths. | None | — |
| M1-05 | Resolve Better Auth architecture | Finalize Better Auth integration boundary and identity authority | Define how Better Auth issues/verifies sessions & tokens vs Rust API/DB tables. | M0-10, M1-01 | P0 | `OWNER_DECISION_REQUIRED` | Better Auth ownership, token/session format, and user table linkage approved. | Architecture review + owner decision closure. | `UD-09` (`B-01`: Better Auth absent in repo) | `docs/RUST_PORT_BASELINE.md` §9 |
| M1-06 | Define authentication and authorization boundaries | Lock RBAC roles, route guards, WS tickets, and ownership checks | Document Customer, Staff, Kitchen, Owner RBAC rules and extractors. | M1-05 | P0 | `NOT_STARTED` | RBAC matrix covering every endpoint and WebSocket channel. | Review against `AuthorizationService.kt` & `rbac.rs`. | None | — |
| M1-07 | Resolve database ownership | Establish single migration authority and schema ownership | Document PostgreSQL schema ownership, migration runner separation, and Flyway->SQLx transition. | M0-07 | P0 | `NOT_STARTED` | Database ownership model documented in `docs/RUST_PORT_DATABASE_MIGRATION.md`. | Schema and runner audit. | None | — |
| M1-08 | Document Android integration requirements | Capture Android API, WS, UniFFI, Razorpay, and update requirements | Document client-side compatibility constraints and required updates for M9. | M0-08, M0-09, M1-02 | P1 | `NOT_STARTED` | All Android integration contracts and UniFFI constraints documented. | Review against `PizzoraApiClient.kt` & `app/build.gradle.kts`. | None | — |
| M1-09 | Resolve outstanding owner decisions | Surface and close architectural/product decisions blocking M2+ | List all `OWNER_DECISION_REQUIRED` items (e.g., UD-*, Better Auth topology, DB cutover). | M1-01..M1-08 | P0 | `NOT_STARTED` | All open owner decisions documented with options and recommendations; required approvals obtained. | Owner review sign-off. | None | — |

### M2 — Database and migration foundation
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M2-01 | Verify immutable Flyway V1–V3 | Confirm V1–V3 files and checksums remain untouched | Validate `V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, `V3__hot_path_indexes.sql` against checksum oracle. | M1-07 | P0 | `NOT_STARTED` | V1–V3 verified unchanged; checksum match confirmed. | Checksum verification against `flyway_11_3_4_checksums.json`. | None | — |
| M2-02 | Verify canonical nightly SQLx V4 | Confirm canonical nightly SQLx V4 migration integrity | Audit `0004_product_toppings.sql` (and related V4–V11 migrations) against canonical schema. | M2-01 | P0 | `NOT_STARTED` | Canonical SQLx baseline verified immutable and consistent. | SQL inspection & schema diff. | None | — |
| M2-03 | Reconcile proposed 0020–0027 migrations with the actual schema | Identify conflicts, duplicates, or missing migrations | Compare any proposed/referenced 0020–0027 migrations in docs/plans with actual `rust/crates/pizzora-db/migrations/`. | M2-02 | P0 | `NOT_STARTED` | Reconciliation table documenting exact migration sequence and schema deltas. | Inspection of all SQL files and historical plans. | None | — |
| M2-04 | Resolve UD-02 through UD-06 dependencies | Close unresolved database design/owner dependencies UD-02..UD-06 | Inspect references to UD-02..UD-06 in docs and resolve schema/product implications. | M1-09, M2-03 | P0 | `NOT_STARTED` | Each UD item resolved with documented schema decision. | Owner sign-off where required. | None | — |
| M2-05 | Define a fresh Rust-owned staging database | Specify isolated disposable staging Postgres setup | Define provisioning, credentials isolation, and initialization steps for Rust staging DB. | M2-03, M2-04 | P0 | `NOT_STARTED` | Staging DB specification documented without touching production. | Config & infra script review. | None | — |
| M2-06 | Verify table invariants | Confirm all tables, column types, defaults, and nullability | Audit every table across `V1..V3` and `0001..0011+` and Rust SQLx queries. | M2-03 | P0 | `NOT_STARTED` | Zero column/type mismatches between migrations and SQLx models. | Schema audit & `sqlx` compile/check verification. | None | — |
| M2-07 | Verify foreign keys | Confirm all FK relationships and `ON DELETE`/`ON UPDATE` rules | Audit foreign keys across schema migrations. | M2-06 | P0 | `NOT_STARTED` | All FKs verified intact and consistent with business rules. | Schema inspection & isolated DB verification. | None | — |
| M2-08 | Verify indexes | Confirm hot-path and modifier indexes exist and match queries | Audit V3 and `0011_modifier_indexes.sql` against hot queries. | M2-06 | P0 | `NOT_STARTED` | Required unique/query indexes present and verified. | Schema inspection & query review. | None | — |
| M2-09 | Verify constraints | Confirm CHECK, UNIQUE, and NOT NULL constraints | Audit domain constraints (money >= 0, enums, uniqueness). | M2-06 | P0 | `NOT_STARTED` | All data-integrity constraints documented and verified. | Schema inspection & constraint tests. | None | — |
| M2-10 | Test migration locking | Verify PostgreSQL advisory lock behavior in `migrator.rs` | Inspect and test migration advisory locking to avoid race conditions. | M2-05 | P0 | `NOT_STARTED` | Advisory lock verified in isolated PostgreSQL test. | Isolated PostgreSQL migration lock test. | Isolated DB availability | — |
| M2-11 | Prevent concurrent migration execution | Ensure API/worker startup and concurrent runners cannot collide | Verify separate migration execution path and lock timeout handling. | M2-10 | P0 | `NOT_STARTED` | Concurrent migration invocations serialize or fail safely without corruption. | Concurrency test on isolated PostgreSQL. | Isolated DB availability | — |
| M2-12 | Test fresh database migration | Run full migration suite on empty disposable PostgreSQL | Execute full SQLx migrations against clean disposable PostgreSQL instance. | M2-10 | P0 | `NOT_STARTED` | Fresh DB reaches target schema cleanly with 0 errors. | Live isolated PostgreSQL test run. | Isolated DB availability | — |
| M2-13 | Test migration recovery | Verify rollback/forward-fix and dirty-migration handling | Test failed migration behavior, `_sqlx_migrations` state, and recovery runbook. | M2-12 | P1 | `NOT_STARTED` | Recovery procedure tested and documented. | Isolated DB failure-injection test. | Isolated DB availability | — |
| M2-14 | Document database ownership and migration handoff | Finalize `docs/RUST_PORT_DATABASE_MIGRATION.md` | Document schema ownership, Flyway->SQLx boundary, and migration runbook. | M2-01..M2-13 | P0 | `NOT_STARTED` | Complete database migration doc reviewed and signed off. | Documentation & verification audit. | None | — |

### M3 — Rust core and business rules
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M3-01 | Audit canonical nightly pizza-builder behavior | Establish ground truth for Phase 8 pizza builder rules | Audit Kotlin `PizzaBuilderScreen`, `PricingEngine.kt`, `Phase8Modifiers.kt`, and golden vectors. | M1-03 | P0 | `NOT_STARTED` | Canonical modifier/builder rules documented. | Cross-file audit. | None | — |
| M3-02 | Implement or verify pricing calculations | Ensure `pizzora-core/src/pricing.rs` matches Kotlin `PricingEngine.kt` | Audit and update pricing calculations for all items, sizes, crusts, and modifiers. | M3-01 | P0 | `NOT_STARTED` | 100% numeric parity (paise/integer money) with Kotlin. | Unit + golden vector tests. | None | — |
| M3-03 | Implement cart validation | Ensure `cart_validation.rs` & `cart_sync.rs` enforce all cart rules | Audit item availability, modifier limits, max quantities, and reconciliation. | M3-01 | P0 | `NOT_STARTED` | All cart validation error codes match `M3IssueCodeSerialNameParityTest`. | Hermetic unit & parity tests. | None | — |
| M3-04 | Implement configuration identity | Ensure deterministic cart/pizza configuration key/hash parity | Verify identical item+modifier selections merge identically across Kotlin and Rust. | M3-01 | P0 | `NOT_STARTED` | Deterministic config key parity across all test vectors. | Golden parity tests. | None | — |
| M3-05 | Verify cheese rules | Validate cheese options, defaults, extra cheese, and pricing | Test cheese selection constraints and price deltas. | M3-02, M3-03 | P0 | `NOT_STARTED` | Cheese rules pass all Kotlin/Rust parity vectors. | Unit & golden vector tests. | None | — |
| M3-06 | Verify sauce rules | Validate sauce selection, base sauce requirements, and pricing | Test sauce constraints and price deltas. | M3-02, M3-03 | P0 | `NOT_STARTED` | Sauce rules pass all parity vectors. | Unit & golden vector tests. | None | — |
| M3-07 | Verify topping rules | Validate standard/premium toppings, max limits, and exclusions | Test topping counts, substitutions, and availability validation. | M3-02, M3-03 | P0 | `NOT_STARTED` | Topping rules pass all parity vectors. | Unit & golden vector tests. | None | — |
| M3-08 | Verify half-and-half calculations | Validate split-pizza pricing and modifier rules | Test left/right half toppings, rounding/split pricing rules, and validation. | M3-02, M3-07 | P0 | `NOT_STARTED` | Half-and-half pricing and validation match Kotlin exactly. | Phase 8 modifier vector tests. | None | — |
| M3-09 | Verify coupon calculations | Validate percentage, flat, min-order, and cap discount rules | Test coupon applicability, stacking/exclusivity, and rounding. | M3-02 | P0 | `NOT_STARTED` | Coupon calculation parity verified across edge cases. | Unit & parity tests. | None | — |
| M3-10 | Verify delivery calculations | Validate zone delivery fee, free-delivery thresholds, and tax interactions | Test delivery fee calculations across zones and cart totals. | M3-02 | P0 | `NOT_STARTED` | Delivery fee logic matches Ktor `PricingService.kt`. | Unit & parity tests. | None | — |
| M3-11 | Verify checkout calculations | Validate subtotal, discount, tax/GST, delivery, packaging, and grand total | Verify end-to-end quote and checkout totals in paise. | M3-09, M3-10 | P0 | `NOT_STARTED` | Checkout totals match golden vectors to exact integer unit. | Golden parity tests. | None | — |
| M3-12 | Verify order state transitions | Validate `order_state.rs` and `causal_tracker.rs` against Kotlin | Verify all valid/invalid state transitions, role constraints, and causal ordering. | M3-01 | P0 | `NOT_STARTED` | 100% transition parity with `OrderStateMachine.kt` and `OrderCausalTracker.kt`. | State machine & causal tracker tests. | None | — |
| M3-13 | Run Kotlin/Rust golden parity tests | Execute full `pizzora-core` golden vector suite | Run all golden parity test suites (`pizzora_core_parity.json`, `pizzora_m3_core_parity.json`, `pizzora_phase8_modifier_vectors.json`, `storage_key_parity.json`, `razorpay_receipts.json`). | M3-02..M3-12 | P0 | `NOT_STARTED` | All golden vector parity tests pass with zero skipped/failing cases. | `cargo test -p pizzora-core --locked` | Rust toolchain availability | — |

### M4 — Authentication and authorization
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M4-01 | Integrate Better Auth as the identity authority | Connect Rust backend to Better Auth identity model | Implement Better Auth session/token validation and user mapping per M1-05 architecture. | M1-05, M2-12 | P0 | `NOT_STARTED` | Better Auth recognized as single source of truth for identity. | Integration & contract tests. | M1-05 closure | — |
| M4-02 | Remove competing custom identity control-plane behavior | Eliminate conflicting custom auth authority logic if superseded by Better Auth | Audit and retire/adapt conflicting password/token issuance paths per M1-05. | M4-01 | P0 | `NOT_STARTED` | No competing unapproved identity control plane remains. | Code audit & auth test suite. | None | — |
| M4-03 | Implement session verification | Validate Better Auth / active sessions on protected routes | Verify session lookup, expiration, revocation, and DB/Redis checks. | M4-01 | P0 | `NOT_STARTED` | Valid sessions accepted; expired/revoked sessions rejected with 401. | Auth unit & integration tests. | None | — |
| M4-04 | Implement token verification | Verify bearer/JWT/WS-ticket validation | Verify signature, issuer, audience, TTL, and claim extraction. | M4-01 | P0 | `NOT_STARTED` | Invalid/expired/tampered tokens consistently rejected. | Security & unit tests. | None | — |
| M4-05 | Implement customer permissions | Enforce customer RBAC and resource ownership | Ensure customers only access own carts, orders, addresses, notifications. | M4-03, M4-04 | P0 | `NOT_STARTED` | Cross-tenant/IDOR access returns 403/404 as specified. | RBAC permission test matrix. | None | — |
| M4-06 | Implement staff permissions | Enforce staff RBAC across allowed operational routes | Validate staff role boundaries vs owner-only actions. | M4-03, M4-04 | P0 | `NOT_STARTED` | Staff permissions match Ktor `AuthorizationService`. | RBAC permission test matrix. | None | — |
| M4-07 | Implement kitchen permissions | Enforce KDS role access controls | Restrict kitchen queue/bump endpoints to kitchen/staff/owner as specified. | M4-03, M4-04 | P0 | `NOT_STARTED` | Unauthorized roles blocked from KDS mutations. | RBAC permission test matrix. | None | — |
| M4-08 | Implement owner permissions | Enforce owner-only administrative endpoints | Lock catalog, coupons, reports, audit logs, users, and config to owner role. | M4-03, M4-04 | P0 | `NOT_STARTED` | Non-owner roles receive 403 on owner endpoints. | RBAC permission test matrix. | None | — |
| M4-09 | Verify login | End-to-end verification of login flow | Test credential validation, lockouts, response DTOs, and session/token issuance. | M4-01..M4-04 | P0 | `NOT_STARTED` | Login matches API contract and Better Auth spec. | Integration test. | None | — |
| M4-10 | Verify registration | End-to-end verification of user registration flow | Test duplicate email handling, validation, role assignment, and email verification trigger. | M4-01..M4-04 | P0 | `NOT_STARTED` | Registration creates valid user and returns contract response. | Integration test. | None | — |
| M4-11 | Verify email verification | Verify email token issuance, verification endpoint, and outbox integration | Test valid, expired, and replayed verification tokens. | M4-10 | P1 | `NOT_STARTED` | Verification updates user status and rejects replay. | Integration test. | None | — |
| M4-12 | Verify refresh | Verify token/session refresh and rotation | Test refresh rotation, reuse detection, and revocation. | M4-03, M4-04 | P0 | `NOT_STARTED` | Refresh rotates safely and rejects reused/revoked tokens. | Integration & security test. | None | — |
| M4-13 | Verify logout | Verify session/refresh invalidation on logout | Test single-session and/or all-session logout and immediate rejection afterwards. | M4-03, M4-04 | P0 | `NOT_STARTED` | Logged-out token/session immediately rejected. | Integration test. | None | — |
| M4-14 | Verify password recovery | Verify forgot-password and reset-password flows | Test reset token generation, expiry, single-use, and outbox email dispatch. | M4-01 | P1 | `NOT_STARTED` | Password recovery works end-to-end without token leakage. | Integration test. | None | — |
| M4-15 | Audit rate limiting | Verify auth/API rate limiting behavior and bypass prevention | Inspect `rate_limit.rs` and Ktor `SecurityHardening.kt` for parity and IP/user keying. | M4-09..M4-14 | P0 | `NOT_STARTED` | Rate limits enforced on sensitive endpoints and return 429 cleanly. | Rate limit tests. | None | — |
| M4-16 | Audit token storage | Verify hashed refresh tokens, WS tickets, and encryption at rest | Audit DB/Redis token persistence and key handling (`outbox_crypto.rs`, etc.). | M4-03, M4-04 | P0 | `NOT_STARTED` | No plaintext refresh tokens, secrets, or unhashed reset tokens stored. | Security code audit & DB inspection. | None | — |
| M4-17 | Audit sensitive logging | Ensure PII, passwords, tokens, and secrets never appear in logs | Audit `tracing` spans, `middleware.rs`, and error logs. | M4-01..M4-16 | P0 | `NOT_STARTED` | Zero secrets/tokens/passwords logged at any log level. | Log inspection & negative tests. | None | — |

### M5 — Catalog, cart and commerce APIs
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M5-01 | Catalog and product APIs | Achieve full Ktor parity for categories, products, modifiers, and images | Verify/implement customer & public catalog routes, caching, and Phase 8 modifiers. | M2-12, M3-01, M4-05 | P0 | `NOT_STARTED` | Catalog endpoints match Ktor responses, filtering, and cache invalidation. | Contract & integration tests. | None | — |
| M5-02 | Cart create, update, read and delete | Achieve full parity for cart CRUD endpoints | Verify/implement cart read, add item, update item, remove item, clear cart. | M3-03, M4-05 | P0 | `NOT_STARTED` | Cart CRUD matches Ktor behavior and DTOs. | Contract & integration tests. | None | — |
| M5-03 | Cart validation and persistence | Persist modifier selections, half-and-half, and availability reconciliation | Verify DB persistence (`0009_cart_modifier_columns.sql`) and unavailable item flags. | M3-03..M3-08, M5-02 | P0 | `NOT_STARTED` | Unavailable items/modifiers flagged accurately without silent loss. | Isolated DB integration tests. | None | — |
| M5-04 | Pricing quote APIs | Implement/verify `/pricing/quote` and checkout preview parity | Connect `pizzora-core` pricing engine with DB product/coupon/zone lookups. | M3-11, M5-01 | P0 | `NOT_STARTED` | Quote endpoint matches Ktor `PricingRoutes` across all scenarios. | Parity & integration tests. | None | — |
| M5-05 | Coupons and discounts | Implement/verify coupon validation, usage limits, and owner coupon CRUD | Enforce per-user and global redemption caps, validity windows, and min spend. | M3-09, M4-08, M5-04 | P0 | `NOT_STARTED` | Coupon endpoints and concurrency-safe usage caps verified. | Integration tests. | None | — |
| M5-06 | Delivery zones and scheduled slots | Implement/verify delivery zone lookup and scheduled time-slot capacity | Enforce active zones, serviceability, slot windows, and slot capacity limits. | M3-10, M4-05 | P0 | `NOT_STARTED` | Zone/slot endpoints enforce capacities and cutoffs accurately. | Integration tests. | None | — |
| M5-07 | Checkout and order creation | Implement/verify transactional checkout, inventory deduction, and idempotency | Validate quote integrity, atomic order creation, outbox event emission, and cart clearing. | M5-03..M5-06 | P0 | `NOT_STARTED` | Checkout is atomic, idempotent, and prevents overselling/tampered totals. | Transactional & concurrency DB tests. | None | — |
| M5-08 | API contract tests | Verify JSON schemas, status codes, and error envelopes for M5 | Run contract tests comparing Rust outputs against `shared/contracts` expectations. | M5-01..M5-07 | P0 | `NOT_STARTED` | All M5 contract tests pass. | Automated contract test suite. | None | — |
| M5-09 | Integration tests | Verify full M5 commerce flows against PostgreSQL and Redis | Run isolated PG + Redis integration tests for catalog->cart->quote->checkout. | M5-07, M5-08 | P0 | `NOT_STARTED` | Full commerce flow passes in isolated environment. | Isolated PG + Redis tests. | None | — |

### M6 — Orders and Razorpay payments
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M6-01 | Order history | Implement/verify customer order listing with pagination and filters | Preserve historical order display including Phase 8 modifier snapshots. | M5-07 | P0 | `NOT_STARTED` | Order history matches Ktor DTOs and pagination. | Contract & DB tests. | None | — |
| M6-02 | Order detail APIs | Implement/verify single-order detail view with ownership check | Return full breakdown, payment status, timeline, and modifier snapshot. | M6-01 | P0 | `NOT_STARTED` | Order detail returns exact structure and blocks unauthorized users. | RBAC & contract tests. | None | — |
| M6-03 | Order cancellation | Implement/verify customer/staff cancellation rules and side effects | Enforce cancellable states, inventory restoration, and refund trigger if paid. | M3-12, M6-02 | P0 | `NOT_STARTED` | Invalid state cancellations rejected; valid ones update state & trigger refund/stock release. | State-transition & DB tests. | None | — |
| M6-04 | Reorder | Implement/verify reorder endpoint with unavailable modifier reconciliation | Rehydrate cart from historical order while reconciling disabled/modified items. | M5-03, M6-02 | P0 | `NOT_STARTED` | Reorder matches `Phase8ReorderApiTest` semantics. | Parity & integration tests. | None | — |
| M6-05 | Razorpay payment creation | Implement/verify payment order creation & receipt formatting | Verify `receipts.rs` vs `RazorpayReceiptFormatter.kt` and `razorpay_receipts.json`. | M5-07 | P0 | `NOT_STARTED` | Razorpay order creation and receipt format 100% parity. | Unit + mock gateway tests. | None | — |
| M6-06 | Payment verification | Implement/verify client payment signature verification and capture | Verify HMAC-SHA256 payment signature, amount/currency match, and state update. | M6-05 | P0 | `NOT_STARTED` | Tampered signatures or mismatched amounts rejected; valid ones transition order/payment. | Signature & DB integration tests. | None | — |
| M6-07 | Webhook signature verification | Verify Razorpay webhook HMAC verification on raw request body | Verify exact raw-body HMAC check before JSON parsing and safe error handling. | M6-05 | P0 | `NOT_STARTED` | Invalid webhook signatures rejected with 400/401; raw body preserved. | Webhook contract & security tests. | None | — |
| M6-08 | Payment retries | Implement/verify safe payment retry semantics on failed/pending attempts | Ensure retry respects order state, expiry, and existing Razorpay order reuse/recreation. | M6-05, M6-06 | P0 | `NOT_STARTED` | Retries do not double-charge or corrupt payment state. | `pg18_retry_idempotency` tests. | None | — |
| M6-09 | Payment idempotency | Enforce idempotency keys across create/verify/webhook paths | Prevent duplicate payment records or duplicate state transitions under concurrent requests. | M6-05..M6-08 | P0 | `NOT_STARTED` | Concurrent duplicate calls produce single side effect. | Concurrency & idempotency tests. | None | — |
| M6-10 | Refunds | Implement/verify full and partial refund initiation and tracking | Integrate Razorpay refund API, state machine transitions, and outbox/audit records. | M6-03, M6-06 | P0 | `NOT_STARTED` | Refunds transition state safely and handle gateway failures gracefully. | Gateway mock & DB tests. | None | — |
| M6-11 | Reconciliation | Implement/verify reconciliation of stuck/pending payments with Razorpay | Query gateway status for stale pending payments and reconcile local state. | M6-06, M6-10 | P0 | `NOT_STARTED` | Divergent states reconciled cleanly without double transitions. | `pg18_capture_webhook_reconciliation` tests. | None | — |
| M6-12 | Payment audit | Ensure full immutable audit trail for payment & refund mutations | Verify audit rows for create, verify, webhook, refund, and reconciliation events. | M6-06..M6-11 | P1 | `NOT_STARTED` | Every payment state change produces structured audit entry. | DB audit verification. | None | — |
| M6-13 | Failure recovery | Handle failed webhooks, gateway timeouts, and partial failures | Verify `failed_webhook.rs`, dead-lettering/retries, and manual/worker recovery. | M6-07, M6-11 | P0 | `NOT_STARTED` | Transient failures retry cleanly; unrecoverable webhooks logged for replay. | Failure-injection tests. | None | — |
| M6-14 | Duplicate and replay protection | Protect against duplicate webhook delivery and replay attacks | Deduplicate by Razorpay event ID / payment ID and validate terminal state guards. | M6-07, M6-09 | P0 | `NOT_STARTED` | Replayed webhooks are idempotent no-ops with 200 OK. | Replay & concurrency tests. | None | — |

### M7 — Worker consolidation
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M7-01 | Event sequencing | Verify/complete `sequencer.rs` parity with `EventSequencerWorker.kt` | Assign monotonic per-aggregate/global sequences and publish outbox events reliably. | M2-12, M5-07 | P0 | `NOT_STARTED` | Event sequencing preserves strict causal order under concurrency. | Isolated DB worker tests. | None | — |
| M7-02 | Outbox dispatch | Verify/complete `dispatcher.rs` parity with `OutboxDispatcherWorker.kt` | Poll leased outbox rows, dispatch targets, update attempt/backoff/DLQ state. | M7-01 | P0 | `NOT_STARTED` | Outbox dispatch processes batches reliably with lease & retry limits. | Worker integration tests. | None | — |
| M7-03 | Email dispatch | Verify/complete `email_dispatch.rs` with encrypted outbox payloads | Decrypt outbox email payloads (`outbox_crypto`) and deliver via SMTP provider. | M7-02 | P0 | `NOT_STARTED` | Emails decrypted and dispatched cleanly; key rotation supported. | Unit + Mailpit/mock SMTP tests. | None | — |
| M7-04 | Payment dispatch | Verify/complete async payment outbox tasks | Handle outbox-driven payment follow-up actions if present in Ktor/Rust. | M6-06, M7-02 | P0 | `NOT_STARTED` | Payment outbox tasks execute idempotently. | Worker integration tests. | None | — |
| M7-05 | Refund dispatch | Verify/complete async refund execution & status sync | Process queued refund requests with retry and failure tracking. | M6-10, M7-02 | P0 | `NOT_STARTED` | Refund dispatch executes once and updates payment/order states. | Worker integration tests. | None | — |
| M7-06 | Notification delivery | Verify/complete in-app and push/email notification dispatch | Persist user notifications and emit realtime notifications per user preferences. | M7-02 | P1 | `NOT_STARTED` | Notifications created and delivered respecting user preferences. | Worker integration tests. | None | — |
| M7-07 | Expiry and cleanup sweeps | Verify/complete `expiry_sweep.rs` parity with `ExpirySweepWorker.kt` | Expire stale unpaid orders, release inventory/slots, purge expired WS tickets/outbox. | M5-07, M7-02 | P0 | `NOT_STARTED` | Expiry sweep cleans stale rows and restores holds safely. | Worker integration tests. | None | — |
| M7-08 | Razorpay reconciliation | Verify/complete `reconciler.rs` parity with `RazorpayReconciliationWorker.kt` | Run periodic reconciliation loop against Razorpay API. | M6-11, M7-02 | P0 | `NOT_STARTED` | Periodic reconciliation recovers missed webhooks/captures. | Worker integration tests. | None | — |
| M7-09 | Redis event broadcasting | Verify/complete `broadcast.rs` Redis pub/sub & stream publishing | Publish sequenced realtime events to Redis channels consumed by `pizzora-api`. | M7-01 | P0 | `NOT_STARTED` | Events broadcast to Redis and received by API WebSocket hub. | Isolated PG + Redis tests. | None | — |
| M7-10 | Supervision and restarts | Ensure worker tasks recover from panics/errors with backoff | Verify `runtime.rs` task supervision, health reporting, and restart policies. | M7-01..M7-09 | P0 | `NOT_STARTED` | Transient task errors do not crash worker process permanently. | Supervision & fault tests. | None | — |
| M7-11 | Graceful shutdown | Ensure in-flight leases complete or release cleanly on SIGTERM | Verify cancellation tokens, drain timeouts, and lease release on shutdown. | M7-10 | P0 | `NOT_STARTED` | SIGTERM drains active batch within `SHUTDOWN_TIMEOUT_SECS`. | Signal/shutdown test. | None | — |
| M7-12 | Duplicate execution protection | Guarantee multi-replica worker safety via DB leases / `SKIP LOCKED` | Verify concurrent worker instances never double-process outbox/expiry rows. | M7-02, M7-07 | P0 | `NOT_STARTED` | Two concurrent worker instances process disjoint sets with zero duplicates. | Concurrent worker integration test. | None | — |

### M8 — Remaining API responsibilities
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M8-01 | Customer profiles | Implement/verify customer profile GET/PATCH endpoints | Match Ktor `UsersRoutes` profile contract and validation. | M4-05 | P0 | `NOT_STARTED` | Profile read/update matches Ktor behavior and DTOs. | Contract & integration tests. | None | — |
| M8-02 | Customer addresses | Implement/verify saved delivery address CRUD and default selection | Enforce ownership, max addresses/validation, and zone linkage. | M4-05, M5-06 | P0 | `NOT_STARTED` | Address CRUD and default toggling match Ktor. | Integration tests. | None | — |
| M8-03 | Owner operations | Implement/verify owner dashboard, restaurant config, and store toggle APIs | Cover `OwnerRoutes` and `RestaurantConfigRoutes` parity. | M4-08 | P0 | `NOT_STARTED` | Owner console APIs match Ktor DTOs and permissions. | Integration tests. | None | — |
| M8-04 | Staff operations | Implement/verify staff management and operational order actions | Cover user role management (owner) and staff order handling. | M4-06, M4-08 | P0 | `NOT_STARTED` | Staff operations enforce RBAC and audit logging. | RBAC & integration tests. | None | — |
| M8-05 | Kitchen Display System APIs | Implement/verify KDS queue, prep status transitions, and bump APIs | Match `KitchenRoutes.kt` and `OrderStateMachine` KDS transitions. | M3-12, M4-07 | P0 | `NOT_STARTED` | KDS tickets and state bumps match Ktor and emit realtime events. | KDS integration tests. | None | — |
| M8-06 | Notifications and preferences | Implement/verify notification inbox, mark-read, and preference APIs | Match `NotificationsRoutes.kt` contracts. | M4-05, M7-06 | P1 | `NOT_STARTED` | Inbox, mark-read, and preferences match Ktor. | Integration tests. | None | — |
| M8-07 | WebSocket integration | Implement/verify WS ticket exchange, auth, channels, and ping/pong | Match `RealtimeRoutes.kt` and Android `WebSocketEventClient.kt`. | M4-04, M7-09 | P0 | `NOT_STARTED` | Authenticated WS clients receive live order/KDS events. | `pg18_realtime_ws` tests. | None | — |
| M8-08 | Event replay | Implement/verify missed-event replay on reconnect via sequence cursor | Support `lastSequence` / cursor replay from DB event log without duplicates. | M7-01, M8-07 | P0 | `NOT_STARTED` | Reconnecting clients receive exact missed events in sequence order. | WS replay tests. | None | — |
| M8-09 | Audit APIs | Implement/verify owner audit log query and filtering APIs | Match `AuditRoutes.kt` pagination, filters, and RBAC. | M4-08 | P1 | `NOT_STARTED` | Audit APIs return accurate records restricted to owner. | Integration tests. | None | — |
| M8-10 | Reporting APIs | Implement/verify sales, order metrics, and operational reporting APIs | Match `ReportingRoutes.kt` aggregations, timezones, and filters. | M4-08 | P1 | `NOT_STARTED` | Reporting metrics match Ktor SQL aggregations. | Reporting integration tests. | None | — |
| M8-11 | Inventory and recipe responsibility mapping | Implement/verify inventory, stock adjustments, and recipe APIs | Match `InventoryRoutes.kt` and `RecipeRoutes.kt` and checkout stock deduction. | M4-08, M5-07 | P0 | `NOT_STARTED` | Inventory & recipe APIs and stock mutations match Ktor. | Integration tests. | None | — |
| M8-12 | Close remaining route ownership gaps | Verify 100% of M1-01 route matrix is implemented and tested | Audit entire Axum router against M1-01 matrix and verify zero unowned/missing routes. | M8-01..M8-11 | P0 | `NOT_STARTED` | Every route in M1-01 verified implemented and tested. | Full route parity audit. | None | — |

### M9 — Android integration
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M9-01 | Integrate Android with Rust API contracts | Point/align Android client with finalized Rust API endpoints and headers | Update `PizzoraApiClient.kt` and network config where needed without breaking contract. | M8-12 | P0 | `NOT_STARTED` | Android API client communicates cleanly with Rust backend. | Client-backend integration verification. | None | — |
| M9-02 | Update DTOs | Reconcile any Android/shared contract DTO changes | Align `shared/contracts` and Android models with Rust contracts. | M1-03, M9-01 | P0 | `NOT_STARTED` | Zero DTO deserialization mismatches. | Serialization & contract tests. | None | — |
| M9-03 | Update serialization | Verify `kotlinx.serialization` JSON compatibility across all payloads | Check enum serial names, nulls, defaults, and `ignoreUnknownKeys`. | M9-02 | P0 | `NOT_STARTED` | All golden JSON payloads round-trip cleanly. | Unit serialization tests. | None | — |
| M9-04 | Repair UniFFI bindings | Ensure `pizzora-uniffi` builds and matches `DomainBridge.kt` & fallback | Verify UniFFI UDL/proc-macros, Gradle task generation, and Kotlin parity. | M3-13 | P0 | `NOT_STARTED` | `UniffiRustDomainBridge` compiles and passes parity with `KotlinContractsDomainBridge`. | UniFFI build + Robolectric bridge tests. | None | — |
| M9-05 | Verify authentication | Test Android login, registration, Better Auth session/token refresh, and logout | Verify `AuthRepository.kt`, `TokenManager.kt`, `SessionTransitionCoordinator.kt`. | M4-14, M9-01 | P0 | `NOT_STARTED` | Auth flows and session isolation work end-to-end on Android. | Android tests + staging smoke. | None | — |
| M9-06 | Verify Room persistence | Verify local Room DB entities, DAOs, and session/cart isolation | Ensure no regressions in `PizzoraDatabase.kt` schemas and caching. | M9-02 | P0 | `NOT_STARTED` | Room schema and isolation tests pass. | Robolectric Room tests. | None | — |
| M9-07 | Verify cart | Verify Android cart sync, re-edit, and unavailable item handling | Test `CartRepository.kt` and `CartViewModel.kt` with Rust API. | M5-03, M9-01 | P0 | `NOT_STARTED` | Cart sync and re-edit flows pass cleanly. | Cart Robolectric & integration tests. | None | — |
| M9-08 | Verify pizza builder | Verify custom pizza builder + UniFFI pricing/config parity | Test `PizzaBuilderScreen.kt` and `PizzaCustomizerSheet.kt` with Rust backend & core. | M3-13, M9-04, M9-07 | P0 | `NOT_STARTED` | Builder UI pricing matches server quote exactly. | Builder tests. | None | — |
| M9-09 | Verify checkout | Verify quote integrity, coupons, zones, slots, and checkout submission | Test `CheckoutViewModel.kt` and `CheckoutQuoteViewModel.kt`. | M5-07, M9-07 | P0 | `NOT_STARTED` | Checkout flow and quote integrity pass. | Checkout tests. | None | — |
| M9-10 | Verify Razorpay | Verify Android Razorpay sheet, order creation, and verification callback | Test `RazorpayCheckoutLauncher.kt` and `RazorpayPaymentSheet.kt` with Rust backend. | M6-06, M9-09 | P0 | `NOT_STARTED` | Payment sheet and backend verification succeed. | Payment sheet & sandbox tests. | None | — |
| M9-11 | Verify order history | Verify orders list, live WS tracking, and order detail rendering | Test `OrdersViewModel.kt` and `WebSocketEventClient.kt`. | M6-02, M8-07, M9-01 | P0 | `NOT_STARTED` | Orders list, detail, and realtime updates work cleanly. | Order tracking tests. | None | — |
| M9-12 | Verify reorder | Verify historical reorder cart population and reconciliation UI | Test `OrdersRepository` reorder flow against Rust API. | M6-04, M9-07 | P0 | `NOT_STARTED` | Reorder populates cart and surfaces unavailable modifiers. | Reorder tests. | None | — |
| M9-13 | Verify notifications | Verify notifications inbox, deep links, and `OrderSyncWorker` | Test `NotificationsViewModel.kt` and background sync. | M8-06, M9-01 | P1 | `NOT_STARTED` | Notification fetch, read state, and deep links pass. | Notification tests. | None | — |
| M9-14 | Run unit tests | Execute Android JVM unit test suite | Run Gradle unit tests for `app` and `shared:contracts`. | M9-01..M9-13 | P0 | `NOT_STARTED` | All unit tests pass. | `./gradlew :shared:contracts:test :app:testDebugUnitTest` | Android/Gradle toolchain | — |
| M9-15 | Run Robolectric tests | Execute Robolectric UI/DB/network test suite | Run all Phase 1–20 Robolectric tests with Rust UniFFI enabled if available. | M9-14 | P0 | `NOT_STARTED` | All Robolectric tests pass. | Gradle Robolectric test run. | Android/Gradle toolchain | — |
| M9-16 | Run instrumentation tests | Execute Android instrumentation tests | Run `app/src/androidTest` on emulator/device. | M9-15 | P1 | `NOT_STARTED` | Instrumentation tests pass or blocker documented. | `connectedDebugAndroidTest` | Android emulator/device | — |
| M9-17 | Run staging Android verification | Verify Android debug/staging build against live Rust staging server | Execute end-to-end flows against staging URL. | M9-15, M11-03 | P0 | `NOT_STARTED` | Customer, KDS, and Owner flows verified end-to-end on staging. | Staging QA checklist. | Staging environment | — |

### M10 — Railway and CI/CD
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M10-01 | Audit Docker configuration | Review `infra/Dockerfile.rust` for security, size, and reproducibility | Audit multi-stage build, cargo-chef/lockfile usage, non-root user, CA certs. | M8-12 | P0 | `NOT_STARTED` | Dockerfile hardened and deterministic (`--locked`). | Docker build & lint inspection. | None | — |
| M10-02 | Build reproducible Rust images | Verify pinned toolchains and reproducible release binary builds | Confirm `rust-toolchain.toml`, `Cargo.lock`, and build args produce consistent artifacts. | M10-01 | P0 | `NOT_STARTED` | API and worker images build cleanly from locked deps. | CI/local image build. | Docker/CI environment | — |
| M10-03 | Configure API service | Finalize Railway config for `pizzora-api` | Review `.railway/railway.ts` / `railway.template.ts` for ports, start command, scaling. | M10-01 | P0 | `NOT_STARTED` | Railway API service config verified complete. | Config review & schema check. | None | — |
| M10-04 | Configure worker service | Finalize Railway config for `pizzora-workers` | Configure dedicated worker service start command and resources. | M10-01 | P0 | `NOT_STARTED` | Railway worker service config verified complete. | Config review. | None | — |
| M10-05 | Separate migration execution from API and worker startup | Prevent race conditions by running migrations as an isolated release/pre-deploy job | Ensure `RUN_MIGRATIONS_ON_STARTUP` is false in multi-replica runtime and dedicated job runs migrations. | M2-11, M10-03, M10-04 | P0 | `NOT_STARTED` | Migrations run once prior to app/worker rollout, never concurrently in replicas. | Startup config & job audit. | None | — |
| M10-06 | Configure health checks | Configure `/health` / readiness probes for API and worker | Verify DB/Redis/shutting-down checks in `health.rs` and Railway probe paths. | M10-03, M10-04 | P0 | `NOT_STARTED` | Health probes accurately reflect readiness and shutdown drain. | Probe endpoint tests. | None | — |
| M10-07 | Configure environment variables | Reconcile `.env.example`, Railway vars, and `pizzora-config` | Ensure every required env var is documented with safe defaults and secret separation. | M10-03, M10-04 | P0 | `NOT_STARTED` | Zero undocumented or mismatched env vars across code, Railway, and `.env.example`. | Config parity check. | None | — |
| M10-08 | Configure private networking | Ensure DB and Redis traffic stays on Railway private network | Verify internal hostnames, TLS/private-link settings, and no public DB exposure. | M10-03, M10-04 | P0 | `NOT_STARTED` | Internal services communicate over private networking. | Railway template/network review. | None | — |
| M10-09 | Configure structured logging | Standardize JSON structured logging and correlation IDs | Verify `RUST_LOG`, request IDs, and log redaction. | M4-17, M10-03 | P1 | `NOT_STARTED` | Logs emit structured JSON with request/trace IDs and no PII/secrets. | Log output verification. | None | — |
| M10-10 | Configure observability | Verify Prometheus metrics, alerts, and Grafana dashboards | Align `metrics.rs`, `infra/monitoring/*`, and worker metrics. | M10-03, M10-04 | P1 | `NOT_STARTED` | Metrics endpoints and alert rules match actual emitted metric names. | Metrics scrape test & config audit. | None | — |
| M10-11 | Verify image digests | Enforce immutable image digest pinning in deploy pipelines | Verify `publish-rust-backend.yml` outputs and consumes immutable SHA256 digests. | M10-02 | P0 | `NOT_STARTED` | Deploy workflows pin and verify image digests. | CI workflow audit. | None | — |
| M10-12 | Verify rollback configuration | Verify Ktor rollback config and Railway rollback procedures | Audit `.railway/railway.ktor-rollback.ts` and `infra/docker-compose.ktor-rollback.yml`. | M10-03 | P0 | `NOT_STARTED` | Rollback path is tested, fast, and non-destructive. | Rollback rehearsal/audit. | None | — |
| M10-13 | Validate CI workflows | Audit `.github/workflows/security-and-ci.yml` and `publish-rust-backend.yml` | Verify fmt, clippy, tests, security audit, and release metadata gates. | M10-01..M10-12 | P0 | `NOT_STARTED` | CI enforces all quality and security gates. | Workflow inspection. | None | — |
| M10-14 | Validate deployment gates | Document end-to-end release gates in `docs/RUST_PORT_DEPLOYMENT.md` | Require green CI, staging sign-off, backup check, and owner approval before prod. | M10-13 | P0 | `NOT_STARTED` | Deployment doc and checklist finalized. | Documentation review. | None | — |

### M11 — Staging verification
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M11-01 | Provision or verify isolated staging infrastructure | Ensure isolated staging Postgres, Redis, SMTP/Mailpit, and Railway env | Verify zero shared credentials or data with production. | M2-05, M10-14 | P0 | `NOT_STARTED` | Isolated staging environment operational and verified. | Infra connectivity & isolation check. | Staging access | — |
| M11-02 | Verify database migration handoff | Execute migration pipeline against staging DB | Run dedicated migration job on staging DB and verify schema & migration table. | M11-01 | P0 | `NOT_STARTED` | Staging DB migrated cleanly with zero warnings. | Migration logs & schema check. | Staging access | — |
| M11-03 | Deploy Rust to staging | Deploy `pizzora-api` and `pizzora-workers` images to staging | Verify image digest deployment and healthy service startup. | M11-02 | P0 | `NOT_STARTED` | Both services healthy and passing `/health` checks. | Staging health & logs check. | Staging access | — |
| M11-04 | Verify APIs | Exercise full API surface on staging | Run smoke and contract checks against staging endpoints. | M11-03 | P0 | `NOT_STARTED` | All critical API endpoints respond per contract. | Staging API test run. | Staging access | — |
| M11-05 | Verify authentication | Verify Better Auth + Rust auth lifecycle on staging | Test signup, email verification, login, refresh, logout, recovery. | M11-03 | P0 | `NOT_STARTED` | Full auth lifecycle passes on staging. | Auth staging suite. | Staging access | — |
| M11-06 | Verify permissions | Verify RBAC boundaries across Customer, Staff, Kitchen, Owner on staging | Attempt authorized and unauthorized actions across roles. | M11-05 | P0 | `NOT_STARTED` | Zero RBAC bypasses; expected 401/403 responses. | RBAC staging test matrix. | Staging access | — |
| M11-07 | Verify Razorpay sandbox lifecycle | Test Razorpay sandbox create, checkout, webhook, capture, refund, reconciliation | Exercise full sandbox payment flow with real webhook signatures. | M11-03 | P0 | `NOT_STARTED` | Capture, duplicate webhook, refund, and reconciliation verified in sandbox. | Sandbox transaction logs. | Razorpay sandbox creds | — |
| M11-08 | Verify worker processing | Confirm sequencer, outbox, email, expiry, and reconciler workers on staging | Trigger real events and observe worker completion & DB states. | M11-03 | P0 | `NOT_STARTED` | Workers process jobs cleanly with zero stuck/duplicate rows. | Worker logs & DB verification. | Staging access | — |
| M11-09 | Verify event processing | Confirm Redis broadcast, WebSocket push, and replay on reconnect | Observe live KDS and customer order status updates. | M11-08 | P0 | `NOT_STARTED` | Realtime WS updates and replay verified end-to-end. | WS staging test. | Staging access | — |
| M11-10 | Verify Android integration | Verify Android client against Rust staging | Run M9-17 QA scenarios using staging build. | M9-17, M11-04..M11-09 | P0 | `NOT_STARTED` | Android end-to-end user journeys pass against staging. | Android staging QA report. | Staging + Android build | — |
| M11-11 | Run regression tests | Run full automated regression suite against staging/CI | Execute full workspace + backend + contract regression suites. | M11-04..M11-10 | P0 | `NOT_STARTED` | Zero regressions observed. | Full test logs. | Staging access | — |
| M11-12 | Run security tests | Run rate-limit, auth bypass, webhook tamper, injection, and header checks | Verify security hardening on staging. | M11-03 | P0 | `NOT_STARTED` | Security checks pass; `infra/security-check.sh` clean. | Security audit report. | Staging access | — |
| M11-13 | Run performance tests | Benchmark checkout, catalog, and WebSocket latency under load | Verify latency, pool utilization, and memory usage under staging load. | M11-03 | P1 | `NOT_STARTED` | Performance meets or exceeds Ktor baseline. | Load test metrics. | Staging access | — |
| M11-14 | Run failure-recovery tests | Test DB/Redis hiccups, worker restart, and Razorpay timeout recovery | Inject controlled faults in staging and verify recovery. | M11-08 | P0 | `NOT_STARTED` | System recovers without data loss or stuck states. | Fault-injection report. | Staging access | — |
| M11-15 | Complete independent technical reviews | Conduct independent code, security, and DB review before cutover | Review all staging evidence and open findings. | M11-11..M11-14 | P0 | `NOT_STARTED` | Independent review sign-off recorded with zero P0/P1 findings. | Review checklist & notes. | None | — |
| M11-16 | Publish staging acceptance evidence | Compile final staging sign-off package for owner cutover decision | Publish consolidated evidence bundle referencing staging test outputs. | M11-15 | P0 | `NOT_STARTED` | Owner has complete evidence to evaluate M12 cutover. | Evidence bundle verified. | None | — |

### M12 — Production cutover and Ktor retirement
**Milestone Status:** `NOT_STARTED`

| Task ID | Title | Objective | Description | Dependencies | Priority | Status | Acceptance Criteria | Verification Requirements | Blockers | Evidence References |
|---|---|---|---|---|---|---|---|---|---|---|
| M12-01 | Obtain explicit production cutover approval | Secure formal owner approval before any production action | Present M11 acceptance package and obtain explicit authorization. | M11-16 | P0 | `NOT_STARTED` | Explicit written owner approval recorded. | Owner sign-off record. | Owner approval | — |
| M12-02 | Verify production backup and restore readiness | Confirm recent backup and verified restore drill prior to cutover | Verify backup scripts and restore verification without modifying prod data. | M12-01 | P0 | `NOT_STARTED` | Fresh verified backup confirmed before cutover. | Backup & restore check logs. | Prod ops access | — |
| M12-03 | Approve deployment plan | Finalize timed cutover runbook and maintenance/traffic steps | Review exact sequence, owners, and go/no-go criteria. | M12-01 | P0 | `NOT_STARTED` | Deployment plan approved. | Runbook review. | Owner approval | — |
| M12-04 | Approve rollback plan | Finalize instant Ktor rollback triggers and execution steps | Confirm `railway.ktor-rollback` readiness and DB backward compatibility. | M12-01 | P0 | `NOT_STARTED` | Rollback plan approved and triggers defined. | Rollback review. | Owner approval | — |
| M12-05 | Perform authorized Rust production cutover | Execute approved cutover runbook | Run authorized migrations (if any) and switch production traffic to Rust API & workers. | M12-02..M12-04 | P0 | `NOT_STARTED` | Traffic served by Rust with zero unplanned downtime. | Cutover execution logs. | Owner approval & prod access | — |
| M12-06 | Verify API | Run immediate post-cutover API smoke checks | Verify health, auth, catalog, cart, and order read/write in production. | M12-05 | P0 | `NOT_STARTED` | Production API error rate and latency nominal. | Post-cutover telemetry. | Prod access | — |
| M12-07 | Verify payments | Verify live Razorpay order/verify/webhook processing post-cutover | Monitor live payment capture and webhook processing. | M12-05 | P0 | `NOT_STARTED` | Payments and webhooks succeed cleanly. | Payment telemetry. | Prod access | — |
| M12-08 | Verify workers | Verify production workers processing outbox, emails, and sweeps | Confirm worker queues draining normally with zero dead-letter spikes. | M12-05 | P0 | `NOT_STARTED` | Outbox lag and worker health nominal. | Worker telemetry. | Prod access | — |
| M12-09 | Verify data integrity | Audit post-cutover DB invariants and reconciliation | Verify zero orphan orders, payment mismatches, or constraint violations. | M12-06..M12-08 | P0 | `NOT_STARTED` | Data integrity queries clean. | Integrity query checks. | Prod access | — |
| M12-10 | Complete stability window | Observe Rust production operation through agreed soak period | Monitor error rates, latency, workers, and payments across stability window. | M12-09 | P0 | `NOT_STARTED` | Stability window passes without rollback triggers. | Stability metrics summary. | Prod access | — |
| M12-11 | Obtain separate Ktor retirement approval | Secure explicit separate approval to decommission Ktor | Present stability window evidence and request Ktor retirement authorization. | M12-10 | P0 | `NOT_STARTED` | Separate written owner approval for Ktor retirement recorded. | Owner sign-off record. | Owner approval | — |
| M12-12 | Retire Ktor | Decommission Ktor services and update deployment/CI artifacts per approval | Safely scale down/remove Ktor runtime while preserving immutable history. | M12-11 | P0 | `NOT_STARTED` | Ktor runtime retired without impacting Rust production. | Decommission logs. | Owner approval | — |
| M12-13 | Archive required evidence | Archive all cutover, verification, and retirement records | Finalize `PROGRESS.md` and migration archive documentation. | M12-12 | P0 | `NOT_STARTED` | All required evidence archived; migration marked complete. | Final documentation audit. | None | — |

---

## D. Completed Work

- **M0-01 .. M0-14 (`COMPLETED`, 2026-12-08):** Completed comprehensive repository inspection and technical baseline audit without modifying any backend, Rust, Android, or SQL code (`docs/RUST_PORT_BASELINE.md`):
  - Verified all 8 Rust crates (`rust/crates/*`), 106 test markers (84 active + 22 ignored), and pinned toolchain `1.88.0`.
  - Inventoried all 104 Ktor HTTP/WS endpoints (`Application.kt` + 22 `*Routes.kt`) and mapped 1:1 against `pizzora-api/src/router.rs` (82 `.route(...)` registrations), flagging confirmed contract mismatches.
  - Mapped all 4 Ktor workers (`WorkerMain.kt`) against `pizzora-workers` and identified supervision/outbox coexistence hazards.
  - Verified SHA-256 byte-identity between Flyway `V1`–`V3` and SQLx `0001`–`0003`, documented `0004`–`0011` and absence of `0020`–`0027`/`V12`–`V19`, and identified `EXPECTED_PHASE8_CONSTRAINTS` absence in `migrator.rs`.
  - Audited Android `PizzoraApiClient.kt` (77 endpoints), Room `v3`, `shared/contracts`, `pizzora-uniffi` (21 `#[uniffi::export]` fns), Razorpay webhooks/capture, Railway IaC, Docker/Compose, and CI workflows.
- *(Note on existing pre-session repository artifacts: `docs/RUST_PORT_ARCHITECTURE.md` and `docs/RUST_PORT_M3_REPORT.md` exist in the workspace and cite prior M1/M2/M3 executions; those test/DB claims remain classified `PRIOR_EVIDENCE` until re-executed in an authorized environment with Rust/PG, and missing referenced files `RUST_PORT_M1_REPORT.md`, `RUST_PORT_M2_REPORT.md`, `qa-artifacts/` are recorded as absent.)*

---

## E. Current Progress

- **Current Milestone:** `M0` — `COMPLETED` (`M1` is next and `READY`)
- **Current Task:** `M0-01` through `M0-14` completed; next task `M1-01` (`READY`)
- **Implementation Status:** `COMPLETED` (M0 documentation & reconnaissance phase only; zero source code edits performed)
- **Completed Checklist Items:**
  - [x] `M0-01`: Existing architecture & module boundaries inspected (`VERIFIED`)
  - [x] `M0-02`: All 8 Rust crates inventoried (`VERIFIED`)
  - [x] `M0-03` & `M0-04`: All 104 Ktor HTTP/WS routes inventoried & mapped to `pizzora-api` (`VERIFIED`)
  - [x] `M0-05` & `M0-06`: Ktor workers mapped to `pizzora-workers` (`VERIFIED`)
  - [x] `M0-07`: Flyway `V1`–`V3` SHA-256 parity and SQLx `0001`–`0011` + `migrator.rs` audited (`VERIFIED`)
  - [x] `M0-08` & `M0-09`: Android network/Room/contracts and UniFFI integration audited (`VERIFIED`)
  - [x] `M0-10`: Better Auth absence vs custom HS256/Argon2id auth audited (`VERIFIED`)
  - [x] `M0-11`: Razorpay webhooks, receipts, capture audit divergence audited (`VERIFIED`)
  - [x] `M0-12`: Railway, Dockerfiles, Compose, Runbook, cutover smoke script, and CI audited (`VERIFIED`)
  - [x] `M0-13`: Test suites, golden vectors, and historical docs classified (`VERIFIED` inventory / `PRIOR_EVIDENCE` prior runs)
  - [x] `M0-14`: `docs/RUST_PORT_BASELINE.md` created and `PROGRESS.md` updated (`VERIFIED`)
- **Remaining Checklist Items (Next Session — `M1`):**
  - [ ] Start `M1-01` (Complete route responsibility matrix) and `M1-02`..`M1-09`
  - [ ] Escalate and close `OWNER_DECISION_REQUIRED` items (`UD-09` Better Auth, `OD-ARCH-01` API/worker topology, `OD-15` sync vs queued email, `UD-05`/`UD-06` DB lineage & shared history) before M2/M4 implementation
- **Test Results:**
  - Safe local CLI checks executed (`sha256sum` on `V1`–`V3`/`0001`–`0003`, `grep`/`find` counts, toolchain availability checks).
  - **Rust compilation & test suites (`cargo test`, `cargo clippy`):** **NOT EXECUTED** (`cargo: not found` and `rustc: not found` in current environment).
  - **PostgreSQL / Redis integration tests & Gradle/Android suites:** **NOT EXECUTED** (no PostgreSQL 18.6, Redis, Docker, or Android SDK runtime executed in M0).
- **Files Changed:** `PROGRESS.md` (created & updated), `docs/RUST_PORT_BASELINE.md` (created). Zero source/SQL/infra files modified.
- **Outstanding Problems:** See Section F below (`BL-01`..`BL-13` and owner decisions).

---

## F. Blockers and Owner Decisions

### Technical Blockers (`BLOCKED` / `VERIFIED` Defects)
- **BL-01 (High — Environment):** `cargo` and `rustc` (`1.88.0`) are not installed in this container; Rust builds/tests cannot execute locally here (`UNVERIFIED` runtime).
- **BL-02 (Medium — Missing Prior Artifacts):** `docs/RUST_PORT_M1_REPORT.md`, `docs/RUST_PORT_M2_REPORT.md`, `docs/M2_OWNER_PREREQUISITES_GUIDE.md`, and `qa-artifacts/` referenced in `RUST_PORT_ARCHITECTURE.md`/`RUST_PORT_M3_REPORT.md` are absent from the workspace.
- **BL-03 (Critical — `migrator.rs`):** `EXPECTED_PHASE8_CONSTRAINTS` claimed by `RUST_PORT_ARCHITECTURE.md` §6.2 is absent from `rust/crates/pizzora-db/src/migrator.rs`.
- **BL-04 (Critical — `UD-06`/`B-04`):** Applied migration history on shared staging/production DBs is uncollected; isolated Docker PG 18.6 required for M2 live testing.
- **BL-05 (High — `B-16` / Reorder Contract):** `ReorderItemDto` and `ReorderUnavailableDto` (`orders.rs:1409-1448`) serialize `snake_case` instead of `camelCase` (`shared/contracts/OrderDto.kt:193-220`), and `orders.rs:316-318` maps malformed UUIDs to nil UUID without full Kotlin name-matching fallback.
- **BL-06 (Medium — `B-06`):** `AdjustInventoryRequest.reason` (`inventory.rs:135`) lacks `#[serde(default)]` defaulting to `MANUAL_ADJUST` (`InventoryDto.kt:42`).
- **BL-07 (High — `B-06`):** `pizzora-payments/src/capture.rs:113-128` omits writing `PAYMENT_AMOUNT_MISMATCH` audit log row before rejection.
- **BL-08 (Medium — `B-20`):** Rust `pizzora-api` enforces `ensure_half_and_half_config_matches` and `is_active = TRUE` lookup filter differing from Kotlin `CartService`.
- **BL-09 (Critical — `B-05`):** Ktor `WorkerMain` ignores `EMAIL_DELIVERY_REQUESTED`; mixed Ktor/Rust worker execution on one DB silently loses encrypted Rust emails.
- **BL-10 (High — `B-08`):** `pizzora-workers/src/runtime.rs` lacks per-loop panic-restart supervision and hardcodes dispatcher concurrency `4`.
- **BL-11 (High — API Hardening):** `pizzora-api` uses `CorsLayer::allow_origin(Any)` (`router.rs:36`), exposes unauthenticated `/metrics` (`router.rs:58`), and auto-bootstraps owner from `BOOTSTRAP_OWNER_*` on regular server start (`main.rs:122-146`).
- **BL-12 (Critical — `B-14`/`B-15`/Runbook):** `.railway/railway.ktor-rollback.ts` omits Ktor worker; `infra/scripts/verify-production-cutover.sh` checks `accessToken` (camelCase) & top-level error JSON; `infra/RUNBOOK.md` §12.2 expects V1–V3 `[1,2,3]` instead of `0001`–`0011`.
- **BL-13 (High — `B-07`/`B-11`):** Android `UniffiRustDomainBridge.kt` does not consume the 6 Phase 8 FFI functions and native `.so` runtime activation is unverified (`kotlinFallback` active).

### Owner Decisions Required (`OWNER_DECISION_REQUIRED`)
1. **`UD-09` (`B-01`) — Better Auth vs Custom JWT (`M1-05`):** Choose Path A (integrate Better Auth before M4) vs Path B (amend charter to adopt custom HS256 JWT + Argon2id `pizzora-auth` authority).
2. **`OD-ARCH-01` — API/Worker Topology (`M1`):** Confirm two separate binaries/services (`pizzora-api` + `pizzora-workers`) vs Phase 9 `D9-05`/`D9-07` single-service consolidation.
3. **`OD-15` (`B-06`) — Auth Email Transport (`M1`):** Synchronous inline SMTP (Ktor parity) vs AES-GCM encrypted outbox + async worker SMTP with DLQ policy.
4. **`UD-05` & `UD-06` — Migration Lineage & Shared DB History (`M1`/`M2`):** Confirm `0001`–`0011` permanence vs any amendment, and supply DBA attestation for non-local DBs.
5. **`UD-01`..`UD-04` & `UD-07` & `B-09`/`UD-10`/`UD-11` — Product/Client Policies (`M1`/`M6`/`M9`):** Freeze Phase 8 rules vs nightly builder, Room `v3` policy, payment gateway crash orphan policy, and durable Android intent keys.
6. **`B-17` & `UD-13` — Staging, Cutover & Ktor Retirement Approvals (`M11`/`M12`):** Explicit separate written approvals required before any staging/production change or Ktor retirement.

---

## G. Verification History

| Date | Task ID | Command / Procedure | Result | Pass/Fail | Relevant Evidence | Independently Rerun |
|---|---|---|---|---|---|---|
| 2026-12-08 | M0-01 | Initial `PROGRESS.md` creation | Created baseline tracking file prior to inspections | PASS | `/PROGRESS.md` | Yes |
| 2026-12-08 | M0-02, M0-13 | Toolchain availability check (`command -v cargo rustc java javac node`) | `cargo: not found`, `rustc: not found`; Java 21 + Node present | NOT_AVAILABLE (Rust) | Local shell output (Cargo tests NOT EXECUTED) | Yes |
| 2026-12-08 | M0-07 | `sha256sum` comparison of `V1`–`V3` vs `0001`–`0003` SQL files | Exact SHA-256 byte-identity verified (`V1`/`0001`: `2e0390...`, `V2`/`0002`: `a2f365...`, `V3`/`0003`: `673409...`) | PASS | `docs/RUST_PORT_BASELINE.md` §7.1 | Yes |
| 2026-12-08 | M0-02..M0-13 | Static test/route/file inventory (`grep`/`find`) & line-by-line file audit | Verified 104 Ktor endpoints == `router.rs`, 106 Rust tests (84 active / 22 ignored), 31 backend / 8 shared / 42 Android unit / 2 instr test files | PASS (inspection) | `docs/RUST_PORT_BASELINE.md` §4–§12 | Yes |
| 2026-12-08 | M0-14 | Synthesized `docs/RUST_PORT_BASELINE.md` & updated `PROGRESS.md` | Baseline complete with evidence tags (`VERIFIED`/`PRIOR_EVIDENCE`/`UNVERIFIED`/`BLOCKED`/`OWNER_DECISION_REQUIRED`) | PASS | `docs/RUST_PORT_BASELINE.md`, `PROGRESS.md` | Yes |

---

## H. Session Handoff

- **Completed:** Full M0 repository and baseline verification (`M0-01`..`M0-14`), creating `PROGRESS.md` and `docs/RUST_PORT_BASELINE.md` without altering any code, SQL, Android, or infra files.
- **Remaining:** All milestones `M1` through `M12`.
- **Must Not Be Repeated:** Do not re-run initial M0 creation or overwrite historical entries in `PROGRESS.md` Sections G/I.
- **Current Blockers:** `cargo`/`rustc` absent in container (`BL-01`), live PostgreSQL 18.6/Redis unavailable (`BL-04`), missing historical M1/M2 reports & `EXPECTED_PHASE8_CONSTRAINTS` (`BL-02`/`BL-03`), plus `OWNER_DECISION_REQUIRED` items (`UD-09` Better Auth, `OD-ARCH-01`, `OD-15`, `UD-05`/`UD-06`).
- **Exact Next Task:** **`M1-01` — Complete route responsibility matrix** (followed by `M1-02`..`M1-09` contract closure and escalating `M1-05`/`UD-09` & `OD-ARCH-01` owner decisions).
- **Instructions for Next Fresh-Session Agent:**
  1. Read `PROGRESS.md` and `docs/RUST_PORT_BASELINE.md` first — do not re-audit from scratch unless spot-checking a specific change.
  2. Begin **`M1-01`**: produce the authoritative route responsibility matrix covering all 104 endpoints (`docs/RUST_PORT_API_CONTRACTS.md` / M1 deliverables), explicitly reconciling Ktor, `pizzora-api`, and `shared/contracts` (including `ReorderItemDto`/`ReorderUnavailableDto` camelCase mismatch, `AdjustInventoryRequest.reason`, `PAYMENT_AMOUNT_MISMATCH` audit, `B-20`, and email transport).
  3. Surface all `OWNER_DECISION_REQUIRED` items in Section F (especially `UD-09` Better Auth Path A vs B and `OD-ARCH-01` service topology) clearly rather than guessing.
  4. Do **NOT** modify production code, database schemas, auth architecture, or Railway infra until M1 contracts and owner decisions are locked.
  5. Record all work in `PROGRESS.md` without removing prior entries, and never execute `git` commands unless explicitly instructed.

---

## I. Progress History

- **2026-12-08T01:58:13-08:00:** Initialized `PROGRESS.md` with complete M0–M12 roadmap, status vocabulary, and M0 task breakdown prior to inspecting or modifying implementation files.
- **2026-12-08T02:06:00-08:00:** Completed `M0-01`..`M0-14` technical baseline audit; created `docs/RUST_PORT_BASELINE.md` with strict evidence classification (`VERIFIED`, `PRIOR_EVIDENCE`, `INFERRED`, `UNVERIFIED`, `BLOCKED`, `OWNER_DECISION_REQUIRED`) and updated `PROGRESS.md` with verified findings, blockers (`BL-01`..`BL-13`), owner decisions (`UD-09`, `OD-ARCH-01`, `OD-15`, etc.), and `M1-01` handoff. No code, SQL, Android, or infra files were modified; no `git` commands or live DB operations were executed.
