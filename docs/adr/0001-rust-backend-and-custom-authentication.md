# ADR-0001: Rust-Only Backend Architecture, Custom Rust Authentication & Migration Boundaries

> **Status:** `APPROVED` (Owner Decisions `AD-01` through `AD-07` explicitly approved; `UD-09 / B-01` `RESOLVED`)  
> **Date:** 2026-12-08  
> **Implementation Status:** Partial / In Progress — **Track separately** in [`/PROGRESS.md`](/PROGRESS.md) (`APPROVED` does **not** imply `IMPLEMENTED` or `VERIFIED`)  
> **Verification Status:** Runtime build/DB/Android tests **NOT EXECUTED** (`cargo`/`rustc` absent in container) — **Track separately** in [`/PROGRESS.md`](/PROGRESS.md)  
> **Authoritative Progress & Decision Register:** [`/PROGRESS.md`](/PROGRESS.md)  
> **Supporting Audits:** [`/docs/RUST_PORT_BASELINE.md`](/docs/RUST_PORT_BASELINE.md), [`/docs/RUST_PORT_ARCHITECTURE.md`](/docs/RUST_PORT_ARCHITECTURE.md), [`/docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md`](/docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md)

---

## 1. Title and Decision Status

- **ADR ID:** `ADR-0001`
- **Title:** Rust-Only Backend Architecture, Custom Rust Authentication, and Migration Boundaries for PIZZORA
- **Decision Status:** **`APPROVED`** (`AD-01`..`AD-07` explicitly selected by the project owner; `UD-09 / B-01` **`RESOLVED`**).
- **Status Separation Rule:**
  - `APPROVED` records owner direction.
  - `REJECTED` records explicitly ruled-out alternatives.
  - `RESOLVED` records closed owner clarifications.
  - `OWNER_DECISION_REQUIRED` records unresolved owner questions that must not be assumed away.
  - `IMPLEMENTED` and `VERIFIED` are tracked strictly per milestone and task in [`/PROGRESS.md`](/PROGRESS.md); **no implementation or verification milestone is satisfied solely by ADR approval.**

---

## 2. Context and Background

PIZZORA is a production restaurant ordering, Kitchen Display System (KDS), and owner operations platform originally built around:

1. An authoritative **Kotlin/Ktor backend** (`backend/`) using Exposed, HikariCP, Flyway (`V1`–`V3`), Jedis, and Razorpay.
2. Shared **Kotlin contracts** (`shared/contracts/`) with golden parity vectors (`tools/golden-vectors/`).
3. An **Android Kotlin + Jetpack Compose client** (`app/`, Room `v3`, Android Keystore AES-GCM `TokenManager`, optional `pizzora-uniffi` native bridge).
4. A substantial **eight-crate Rust backend port** (`rust/crates/*`: `pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`).

During prior migration planning and tool sessions, three sources of architectural conflict emerged:

1. **Identity Authority Conflict (`UD-09` / `D9-11`):** Historical Phase 9 planning documents (`docs/PHASE9_SCOPE_DECISION.md`, `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`, `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md`) mandated **Better Auth** as a mandatory target identity provider, whereas direct repository inspection (`docs/RUST_PORT_BASELINE.md` §9) proved zero Better Auth SDKs, tables, endpoints, or Android flows exist, and both Ktor and Rust already share a custom HS256 JWT + Argon2id + opaque refresh rotation identity system.
2. **TypeScript / React Drift:** Earlier AI Studio rewrite/harness sessions generated client-side TypeScript/Vite files (`/src/*`, `/vite.config.ts`, `/tsconfig.json`, `/package.json`, `/index.html`), creating ambiguity around whether a TypeScript backend or rewrite was intended alongside pre-existing Railway IaC TypeScript scripts (`/.railway/*.ts`).
3. **Transition & Database Guardrails:** Without formal registration of Ktor transition boundaries and Flyway-to-SQLx migration invariants, subsequent sessions risked deleting legacy code prematurely, introducing external auth providers, or altering immutable SQL migration history.

To eliminate cross-session drift, the project owner formally locked architectural decisions `AD-01` through `AD-07`, synchronized in [`/PROGRESS.md`](/PROGRESS.md) and codified by this ADR.

---

## 3. Owner-Approved Decisions

| ID | Decision | Status | Owner Approval | Implementation / Verification Tracking |
|---|---|---|---|---|
| **AD-01** | Rust backend architecture (`pizzora-api` Axum, Tokio, SQLx, PostgreSQL, Redis, existing 8 crates) | **`APPROVED`** | Explicit | Tracked per `M1`–`M12` in `/PROGRESS.md` |
| **AD-02** | Custom Rust authentication (`pizzora-auth`; HS256 JWT, Argon2id, SHA-256 refresh rotation w/ reuse detection, server RBAC; Better Auth **REJECTED**) | **`APPROVED`** | Explicit | `UD-09 / B-01` `RESOLVED`; `M4` hardening (`BL-14`) & runtime verification pending |
| **AD-03** | No TypeScript backend (no TS services, API routes, auth, or Node.js backend business ops; pre-existing `.railway/*.ts` IaC preserved; agent TS files audited individually) | **`APPROVED`** | Explicit | Zero TS backend servers; 7 agent-created React/Vite `.ts`/`.tsx` files audited in `BL-15` for cleanup |
| **AD-04** | Android Kotlin boundary (Kotlin + Jetpack Compose preserved; optional `pizzora-uniffi`; existing API/DTO/token/error contracts preserved) | **`APPROVED`** | Explicit | Tracked in `M9` & `BL-13` in `/PROGRESS.md` |
| **AD-05** | Legacy Ktor backend transition (retained until Rust passes verification and receives separate production cutover + Ktor retirement approvals) | **`APPROVED`** | Explicit | Tracked in `M10`–`M12` in `/PROGRESS.md` |
| **AD-06** | Database migration integrity (Flyway `V1`–`V3` immutable; SQLx `0001`–`0003` byte-identical; no historical rewrite/checksum edits; isolated disposable DBs only; shared DB history unresolved) | **`APPROVED`** | Explicit | Tracked in `M2` (`BL-03`, `BL-04`); `UD-05`/`UD-06` remain `OWNER_DECISION_REQUIRED` |
| **AD-07** | Existing project architecture & scope preserved (business behavior, API compatibility, golden vectors, incremental verified migration) | **`APPROVED`** | Explicit | Tracked across `M1`–`M12` in `/PROGRESS.md` |

---

## 4. Selected Architecture

Per **AD-01** and **AD-07**, Rust is the sole target backend implementation authority across the existing eight-crate workspace (`rust/Cargo.toml`):

1. **`pizzora-core`** — Pure deterministic domain logic (integer-paise money, `ROUND_HALF_UP` basis points, Phase 8 modifier pricing & half-and-half rules, cart validation & order-insensitive configuration identity, coupons, order/payment/KDS FSMs, causal tracker, storage keys). Zero I/O, HTTP, DB, or env dependencies.
2. **`pizzora-uniffi`** — FFI bridge (`uniffi 0.29.3`) exposing deterministic `pizzora-core` functions to Android Kotlin.
3. **`pizzora-config`** — Centralized fail-fast environment configuration, secret zeroization (`Zeroizing<String>`), and redacted `Debug` formatting.
4. **`pizzora-db`** — Sole SQLx PostgreSQL access layer and migration engine (`migrator.rs` using advisory lock `884_210_001`, canonical lineage `0001`–`0011`, and Flyway `V1`–`V3` adoption verification).
5. **`pizzora-auth`** — Sole target identity and authorization authority (**AD-02**).
6. **`pizzora-payments`** — Razorpay order creation, raw-body HMAC webhook verification, capture commit, retries, idempotency, refunds, failed webhook recovery, and reconciliation.
7. **`pizzora-workers`** — Background processing loops (`sequencer`, `dispatcher` including AES-GCM sealed email dispatch, `expiry_sweep`, `reconciler`), Redis Pub/Sub broadcast, health/metrics on port `8081`. *(Whether `pizzora-api` and `pizzora-workers` run as 2 services or 1 consolidated service remains `OWNER_DECISION_REQUIRED` under `OD-ARCH-01`.)*
8. **`pizzora-api`** — Axum HTTP + WebSocket server on Tokio/Tower matching the 104-endpoint Ktor surface, OpenAPI, security headers, rate limiting, and S3/R2 object storage signing.

**Technology Stack Locked:** Rust `1.88.0`, Axum `0.8`, Tokio, Tower/tower-http, SQLx `0.8` (PostgreSQL), Redis, Razorpay.

---

## 5. Authentication Design Direction

Per **AD-02** (`UD-09 / B-01` **`RESOLVED`**):

- **Authoritative Crate:** `pizzora-auth` (backed by `pizzora-db`, `pizzora-config`, and Axum extractors/routes in `pizzora-api`).
- **Mechanism:**
  - **Password Hashing:** Argon2id PHC (`$argon2id$v=19$m=65536,t=3,p=1`, 16-byte OS CSPRNG salt, 32-byte key), cross-verified against Ktor `PasswordHasher.kt` fixtures (`tools/golden-vectors/ktor_argon2id_fixtures.json`).
  - **Access Tokens:** Signed HS256 JWTs (`Algorithm::HS256` pinned, `iss = "pizzora-api"`, 900s default TTL, `leeway = 0`, claims `sub`, `sid`, `role`, `jti`, `iat`, `exp`).
  - **Refresh Tokens:** 256-bit cryptographically random base64url tokens persisted solely as 64-char SHA-256 hex digests in `refresh_tokens`, rotated inside `SELECT ... FOR UPDATE OF rt, us` transactions with session-family (`family_id`) reuse detection and revocation.
  - **Session & RBAC Enforcement:** Protected routes validate JWT signature + active `user_sessions.revoked_at IS NULL` + `users.is_active = TRUE` and enforce server-side DB RBAC (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER` via `role_permissions` cached in Redis with PG fallback).
  - **WebSocket Tickets:** 30-second single-use SHA-256-hashed tickets exchanged via `POST /api/v1/auth/ws-ticket` and consumed atomically via Redis `getDel` or PostgreSQL `ws_tickets`.
  - **Email Sealing:** Verification and password-reset outbox payloads are encrypted with AES-256-GCM (`OutboxEmailCrypto`) and scrubbed on dispatch/DLQ/expiry. *(Whether auth email delivery remains async outbox vs synchronous inline SMTP matching Ktor stays `OWNER_DECISION_REQUIRED` under `OD-15`.)*
- **Non-Completion Caveat:** Selecting custom Rust authentication does **not** certify `pizzora-auth` as production-verified. Security hardening items (`BL-14`, `BL-11`) and live integration execution remain tracked in `M4` and `M11`.

---

## 6. Rejected Alternatives

The following alternatives are formally **`REJECTED`** by owner decisions `AD-01` through `AD-07` and must **not** be re-proposed or implemented:

| Alternative | Status | Superseded Scope / Reason |
|---|---|---|
| **Better Auth** (external Node/TS service or sidecar IdP) | **`REJECTED`** | Contradicts Rust-only backend (**AD-03**) and custom Rust auth (**AD-02**); supersedes Phase 9 `D9-11` / `P9-AC-07` / `P9-B-01`. Zero Better Auth code exists in repo. |
| **Clerk / Auth0 / external SaaS identity providers** | **`REJECTED`** | Excluded by **AD-02**; adds external auth boundary not compatible with self-hosted Ktor-parity contracts. |
| **TypeScript / Node.js backend** (Express, Hono, Nest, Next.js API routes, server.ts, TS business logic) | **`REJECTED`** | Prohibited by **AD-03**; creates dual backend authority and runtime divergence. |
| **Rewriting Android app in Rust, TypeScript, or React/Vite** | **`REJECTED`** | Prohibited by **AD-04** and **AD-07**; existing agent-created `/src/*` + `vite.config.ts` artifacts are tracked as `AGENT_CREATED_UNNECESSARY` (`BL-15`) for controlled cleanup. |
| **Compressing/rewriting SQLx `0001`–`0003` or modifying Flyway `V1`–`V3` or adopting unapproved `0020`–`0027` / `V12`–`V19` / nightly schema** | **`REJECTED`** | Prohibited by **AD-06** unless explicitly amended by written owner decision on `UD-05`. |

---

## 7. Consequences and Tradeoffs

- **Positive Consequences:**
  - Single backend language and toolchain (`Rust 1.88.0`) with no Node.js runtime or sidecar Better Auth operational surface.
  - Wire-level continuity with production Android (`PizzoraApiClient.kt`, `TokenManager.kt`, `shared/contracts/AuthDto.kt`) and Ktor (`AuthService.kt`, `JwtTokenProvider.kt`), eliminating breaking mobile auth rewrites (**AD-04**).
  - Clear preservation of immutable `V1`–`V3` / `0001`–`0003` database history and safe legacy Ktor retention during incremental verification (**AD-05**, **AD-06**).
- **Tradeoffs & Engineering Costs:**
  - All authentication hardening (JWT `aud` claim validation, per-account failed-login lockout, user-facing `logout-all`, auth `audit_logs`, immediate role-change session revocation, trusted-proxy IP extraction, constant-time unknown-email login handling — `BL-14`) is owned directly by the PIZZORA team inside `pizzora-auth` / `pizzora-api` rather than delegated to an external IdP.
  - Maintaining Ktor alongside Rust until M12 cutover requires strict enforcement of single-writer / single-worker-family boundaries per DB (`AD-06` in `/PROGRESS.md`, `BL-09` mixed-worker hazard, `BL-12` worker-inclusive rollback).

---

## 8. Security Considerations

Code audit (`docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md`) verified strong baseline controls (`Argon2id v19`, HS256 pinning with `leeway = 0`, SHA-256 refresh rotation with `FOR UPDATE` family revocation, `Zeroizing` secrets, AES-256-GCM outbox encryption, security headers, body limits), while requiring the following fixes prior to M4/M10 sign-off:

1. **`BL-14` (Custom Auth Hardening — M4):**
   - Add and validate JWT `aud` claim (`jwt.rs:97-101`).
   - Implement per-account failed-login lockout/cooldown (`service.rs:420-429`) alongside IP rate limiting.
   - Constrain `extract_client_ip` (`middleware.rs:258-286`) so `X-Forwarded-For` / `X-Real-Ip` are only trusted from configured proxy CIDRs.
   - Expose user-initiated `POST /api/v1/auth/logout-all` and audit auth lifecycle events in `audit_logs`.
   - Revoke active sessions (or reload effective role from DB) when `PATCH /api/v1/owner/staff/{userId}` updates a staff member's `role`.
   - Perform constant-time dummy Argon2id work when login email is not found.
2. **`BL-11` (API Surface Hardening — M4/M8/M10):**
   - Replace `CorsLayer::allow_origin(Any)` (`router.rs:36`) with explicit origin allowlist policy.
   - Protect or edge-block `/metrics` (`router.rs:58`) so telemetry is never publicly exposed.
   - Remove automatic `BootstrapOwner::bootstrap` execution from normal `pizzora-api` server startup (`main.rs:122-146`), keeping `--bootstrap-owner` CLI-only.
3. **Runtime Proof Gap (`BL-01`):** None of the Cargo test suites have been compiled or executed in the current container (`cargo` / `rustc` missing).

---

## 9. Android Compatibility Implications

Per **AD-04**:

- Android (`app/`) remains Kotlin + Jetpack Compose with Room (`v3` committed baseline; `UD-07` governs any `v4` transition) and Keystore AES-GCM `TokenManager`.
- `pizzora-api` and `pizzora-auth` must preserve exact wire contracts expected by `PizzoraApiClient.kt` and `shared/contracts/`:
  - `snake_case` JSON for standard DTOs (`access_token`, `refresh_token`, `expires_in_seconds`), **except** `camelCase` (`#[serde(rename_all = "camelCase")]`) on Phase 8 reorder DTOs (`ReorderResponseDto`, `ReorderItemDto`, `ReorderUnavailableDto`) per `OrderDto.kt`.
  - Nested error envelope `{error:{code,message,details},correlation_id,timestamp}`.
  - Single-flight refresh rotation (`/api/v1/auth/refresh`), WebSocket ticket exchange (`POST /api/v1/auth/ws-ticket`), and replay cursor (`GET /api/v1/events/replay`).
- `pizzora-uniffi` exports shared deterministic domain calculations from `pizzora-core`, while `DomainBridge.kt` / `UniffiRustDomainBridge.kt` wiring for Phase 8 functions (`BL-13`) and native `.so` provenance verification remain `M9` scope.

---

## 10. Ktor Migration Implications

Per **AD-05** and **AD-07**:

- `backend/` (Kotlin/Ktor) remains intact as both the active legacy/reference system and rollback target until **all** `M2`–`M11` verification gates succeed and **separate** owner approvals are recorded for:
  1. Production cutover (`M12-01` / `M12-05`).
  2. Ktor retirement (`M12-11` / `M12-12`).
- **Coexistence Guardrails:**
  - Never run Ktor `WorkerMain` and `pizzora-workers` against the same PostgreSQL outbox concurrently (`BL-09`: Ktor marks Rust `EMAIL_DELIVERY_REQUESTED` rows dispatched without sending SMTP).
  - Railway Ktor rollback IaC (`.railway/railway.ktor-rollback.ts`) must be corrected in `M10` (`BL-12`) to restore both API and Ktor worker alongside outbox quarantine rules.
- Confirmed API behavioral divergences (`BL-05` reorder fallback/feature flag, `BL-06` `MANUAL_ADJUST` default, `BL-07` `PAYMENT_AMOUNT_MISMATCH` audit row, `BL-08` `B-20` cart rules) remain open parity requirements in `M5`/`M6`/`M8`.

---

## 11. Database Integrity Implications

Per **AD-06**:

- Flyway `V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, and `V3__hot_path_indexes.sql` are **immutable**.
- Canonical SQLx `0001_core_schema.sql` through `0003_hot_path_indexes.sql` are byte-for-byte SHA-256 identical to `V1`–`V3` (`VERIFIED`) and must never be edited or re-checksummed.
- Additive SQLx migrations `0004`–`0011` exist in `rust/crates/pizzora-db/migrations/`, and `pizzora-db/src/migrator.rs` (`advisory lock 884_210_001`) is the sole Rust migration mechanism.
- Discrepancy `BL-03` (`EXPECTED_PHASE8_CONSTRAINTS` claimed in `docs/RUST_PORT_ARCHITECTURE.md` §6.2 is absent from `migrator.rs`) must be implemented and verified in `M2`.
- All migration execution and recovery tests (`M2-10`..`M2-13`) must run strictly against **isolated disposable PostgreSQL 18.6 databases** — never against shared staging or production databases without `UD-06` applied-history attestation and explicit authorization.
- Prior architectural proposals (`0020`–`0027`, `V12`–`V19`, nightly `0004_custom_pizza_builder.sql`) remain absent from disk and rejected unless explicitly amended via `UD-05`.

---

## 12. Implementation and Verification Requirements

Approval of this ADR (`APPROVED`) authorizes roadmap alignment only and grants **no** bypass of verification gates:

1. **Documentation & Contract Closure (`M1`):** Complete `M1-01` (`/docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`), `M1-02`..`M1-04`, `M1-06`..`M1-09` before modifying implementation code.
2. **Database Verification (`M2`):** Resolve `UD-05`/`UD-06`, implement `EXPECTED_PHASE8_CONSTRAINTS` (`BL-03`), verify schema invariants and migration locking on an isolated disposable PostgreSQL 18.6 instance.
3. **Rust Compilation & Parity (`M3`–`M8`):** Execute `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`, golden parity suites (`tools/golden-vectors/*`), and all `#[ignore]` PG 18.6 integration suites in an authorized Rust `1.88.0` + PostgreSQL 18.6 + Redis environment (`BL-01`).
4. **Auth Hardening (`M4`):** Implement and security-test all `BL-14` and auth-related `BL-11` fixes.
5. **Android & Staging Validation (`M9`–`M11`):** Build/test Kotlin + Robolectric + `pizzora-uniffi` (`BL-13`), harden Railway/CI/rollback artifacts (`BL-12`), verify full flows against isolated Rust staging (`M11`).
6. **Production Cutover & Ktor Retirement (`M12`):** Gated on separate written owner approvals after staging acceptance and post-cutover soak.

---

## 13. Outstanding Decisions

Approval of `AD-01`..`AD-07` and closure of `UD-09 / B-01` do **not** resolve the following open owner decisions, which remain **`OWNER_DECISION_REQUIRED`** in [`/PROGRESS.md`](/PROGRESS.md):

| ID | Topic | Status | Target Gate |
|---|---|---|---|
| **OD-ARCH-01** | Two-service (`pizzora-api` + `pizzora-workers`) vs Phase 9 `D9-05`/`D9-07` single-service topology | `OWNER_DECISION_REQUIRED` | `M1` / `M7` / `M10` |
| **OD-15 (`B-06`)** | Auth email delivery: synchronous inline SMTP (`AuthService.kt` parity) vs AES-GCM encrypted outbox + async worker SMTP (`pizzora-workers`) & DLQ policy | `OWNER_DECISION_REQUIRED` | `M1` / `M4` / `M7` |
| **UD-05** | Permanent written confirmation of SQLx `0001`–`0011` lineage vs any formal amendment | `OWNER_DECISION_REQUIRED` | `M1` / `M2` |
| **UD-06 (`B-04`)** | Applied migration history attestation for shared staging/production DBs | `OWNER_DECISION_REQUIRED` | `M2` / `M11` |
| **UD-01..UD-04** | Phase 8 modifier rules freeze vs nightly builder / recipe scaling policies | `OWNER_DECISION_REQUIRED` | `M1` / `M3` / `M5` |
| **UD-07 (`B-12`)** | Android Room `v3` baseline permanence vs `v4` migration/schema export policy | `OWNER_DECISION_REQUIRED` | `M1` / `M9` |
| **B-09 / UD-10 / UD-11** | Payment gateway crash orphan recovery, server quote identity/expiry, durable Android client idempotency keys | `OWNER_DECISION_REQUIRED` | `M1` / `M5` / `M6` / `M9` |
| **B-17 / UD-13** | Staging provisioning authorization, separate production cutover approval, protected data disposition, and separate Ktor retirement approval | `OWNER_DECISION_REQUIRED` | `M11` / `M12` |

---

## 14. Revision History

| Date | Version | Summary | Author / Reference |
|---|---|---|---|
| 2026-12-08 | `1.0` | Created canonical ADR-0001 registering owner-approved decisions `AD-01` through `AD-07`, marking `UD-09 / B-01` `RESOLVED` (Custom Rust Auth in `pizzora-auth`; Better Auth `REJECTED`), establishing status separation (`APPROVED` vs `IMPLEMENTED` vs `VERIFIED`), and cross-linking [`/PROGRESS.md`](/PROGRESS.md). | Synchronized with `/PROGRESS.md` |
