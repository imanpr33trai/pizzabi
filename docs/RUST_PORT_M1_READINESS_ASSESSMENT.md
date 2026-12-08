# PIZZORA — M1 Migration Readiness Assessment (`M1-09`)

> **Document ID:** `RUST_PORT_M1_READINESS_ASSESSMENT`  
> **Milestone / Task:** `M1` — Architecture & Contract Closure (`M1-09` Deliverable 3 of 3)  
> **Generated:** `2026-12-08` | **Policy Synchronized:** `2026-12-08`  
> **Companion Governance Documents:**  
> - [`docs/RUST_PORT_OWNER_DECISION_REGISTER.md`](RUST_PORT_OWNER_DECISION_REGISTER.md) *(Complete 14-item decision register with owner policy dispositions & conditions)*  
> - [`docs/RUST_PORT_OWNER_DECISION_QUESTIONNAIRE.md`](RUST_PORT_OWNER_DECISION_QUESTIONNAIRE.md) *(Signed Project Owner responses `Q1`–`Q14`)*  
> **Authoritative ADR & Progress Tracker:** [`docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) | [`PROGRESS.md`](../PROGRESS.md)

---

## 1. Executive Summary

Milestone **M1 (Architecture & Contract Closure)** has now **closed all 9 policy and specification tasks (`M1-01`..`M1-09` `COMPLETED`)** following receipt of the Project Owner's **2026-12-08 M1-09 Owner Decision Responses** (`Q1`–`Q14`), delivering verified static inventories across **103 normalized HTTP/WebSocket endpoints**, **154 Kotlin `@Serializable` DTOs**, **204 error codes**, **22 seeded RBAC permissions**, and **23+1 UniFFI exports**, plus explicit policy direction on every open M1 question (`UD-05`, `UD-06`, `OD-ARCH-01`, `OD-15`, `UD-01`..`UD-04`, `UD-07`, `B-09`, `UD-10`, `UD-11`, `B-17`, `UD-13`).

**Strict Governance & Execution Boundaries Still Binding:**
1. **Policy ≠ Implementation ≠ Verification:** Owner approval sets **policy direction only** (`APPROVED` / `CONDITIONALLY_APPROVED`). It does **not** implement code fixes (`BL-03`..`BL-14`, `DTO-01`..`15`, `ERR-01`..`14`) or verify runtime execution.
2. **External Evidence Still Outstanding (`OWNER_EVIDENCE_REQUIRED`):** Actual read-only DBA migration history (`UD-06` before `M11`/`M12`), actual Razorpay API verification of deterministic receipt lookup / idempotent order creation (`B-09` — fail closed if unverified), and an approved numerical 5xx stability threshold (`UD-13` before `M12-10` acceptance) remain uncollected.
3. **Explicitly NOT Authorized:** Production database access/mutations, production cutover (`M12-01`), Ktor retirement (`M12-11`), bypassing `UD-06` DBA attestation, or skipping `M11` staging acceptance remain strictly prohibited.
4. **Runtime Checks `NOT_EXECUTED` (`BL-01`):** Zero Cargo, Gradle, PostgreSQL 18.6, Redis 7, Android device/emulator, staging, or production tests have executed in this container (`cargo`/`rustc` absent). All implementation/verification milestones **`M2`–`M12` remain `NOT_STARTED`** (`M2` policy-unblocked for disposable empty PG 18.6 containers only).

---

## 2. M1 Completion Status: Completed vs. Remaining Tasks

### 2.1 M0 Foundation & M1 Completed Tasks (`7 / 9` M1 Tasks `COMPLETED`)

| Scope | Task ID | Title | Primary Authoritative Artifact | Static Coverage Verified | Status |
|---|---|---|---|---|---|
| **M0** | `M0-01`..`M0-14` | Repository & Baseline Verification | [`docs/RUST_PORT_BASELINE.md`](RUST_PORT_BASELINE.md) | 8 Rust crates, 104 Ktor route blocks, 4 workers, Flyway/SQLx, Android/UniFFI, Razorpay, Railway/CI (`BL-01`–`BL-13`) | `COMPLETED` *(inspection only; runtime `NOT_EXECUTED`)* |
| **M1** | `M1-01` | Route Responsibility Matrix | [`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`](RUST_PORT_RESPONSIBILITY_MATRIX.md) | `103 / 103` normalized endpoints (`R-001`..`R-103`), `82` Axum `.route(...)`, `98 / 103` Android callers | `COMPLETED` |
| **M1** | `M1-02` | Rust Axum API Contracts | [`docs/RUST_PORT_API_CONTRACTS.md`](RUST_PORT_API_CONTRACTS.md) | `103 / 103` HTTP/WS specs, `:8081` worker probes, middleware/rate limits/replay, `openapi.rs` `66/82` drift | `COMPLETED` |
| **M1** | `M1-03` | Request & Response DTO Contracts | [`docs/RUST_PORT_DTO_CONTRACTS.md`](RUST_PORT_DTO_CONTRACTS.md) | `154 / 154` Kotlin `@Serializable` types (`21` enums + `133` data classes), `12` Query structs, `DTO-01`..`DTO-15` | `COMPLETED` |
| **M1** | `M1-04` | HTTP Status & Error Contracts | [`docs/RUST_PORT_ERROR_CONTRACTS.md`](RUST_PORT_ERROR_CONTRACTS.md) | `204 / 204` concrete error codes reconciled, envelope/headers/pipeline, `ERR-01`..`ERR-14`, `BL-15` verified | `COMPLETED` |
| **M1** | `M1-05` | Resolve Identity Architecture | [`docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md), [`docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md`](RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md) | `AD-02` / `UD-09 RESOLVED` (Custom `pizzora-auth`; Better Auth `REJECTED`); `18` lifecycle + `14` security checks audited (`BL-14`) | `COMPLETED` |
| **M1** | `M1-06` | Auth & Authorization Boundaries | [`docs/RUST_PORT_AUTHORIZATION_BOUNDARIES.md`](RUST_PORT_AUTHORIZATION_BOUNDARIES.md) | `22` seeded perms, `103 / 103` routes (`R-001`..`R-103`), WS tickets, IDOR/ownership rules, `BL-11`/`BL-14` boundaries | `COMPLETED` |
| **M1** | `M1-08` | Android Integration Requirements | [`docs/RUST_PORT_ANDROID_INTEGRATION.md`](RUST_PORT_ANDROID_INTEGRATION.md) | `97` HTTP + `1` WS + S3, `23+1` UniFFI (`BL-13`), Room `v3` (`UD-07`), Keystore, `SlotsQuery ?type=` mismatch | `COMPLETED` |

### 2.2 Newly Closed M1 Policy Tasks (`M1-07` & `M1-09` -> `COMPLETED` at Policy Level; Evidence Gates Tracked)

| Task ID | Closure Basis (`2026-12-08`) | Policy Status | Remaining External Evidence / Downstream Gate |
|---|---|---|---|
| **`M1-07`** | `UD-05` Option A (`APPROVED`) + `UD-06` Option B (`APPROVED` — M2 restricted strictly to disposable empty PG 18.6 containers) | **`COMPLETED`** *(policy closed)* | Actual DBA read-only history (`flyway_schema_history`, `_sqlx_migrations`, active sessions) remains **`OWNER_EVIDENCE_REQUIRED`** prior to `M11`/`M12` shared/prod work; live `M2` tests remain `NOT_EXECUTED`. |
| **`M1-09`** | Signed owner decisions `Q1`–`Q14` recorded in Register & Questionnaire (`"all recommendations"` + explicit conditions) | **`COMPLETED`** *(policy recorded)* | External evidence gates (`UD-06` DBA output, `B-09` Razorpay API verification, `UD-13` numerical 5xx threshold) + `M12-01` / `M12-11` approvals remain withheld (`OWNER_EVIDENCE_REQUIRED` / `NOT AUTHORIZED`). |

---

## 3. `M1-09` Dependency & Evidence Status Map

| Dependency Category | Specific Items | Current Status | Notes |
|---|---|---|---|
| **Upstream Docs & Baseline (`AD-01`..`07`, `M1-01`..`08`)** | `M0-01`..`M0-14`, `ADR-0001` (`UD-09 RESOLVED`), `M1-01`..`M1-08`, `BL-15` | **`SATISFIED`** | Complete and cross-checked on disk. |
| **Owner Policy Selections (`Q1`–`Q14`)** | `UD-05`, `UD-06` (Opt B), `OD-ARCH-01`, `OD-15` (DLQ Export+Retain), `UD-01`..`04` (`ERR-07` `400`), `UD-07`, `B-09` (cond.), `UD-10`, `UD-11`, `B-17`, `UD-13` (cond.) | **`APPROVED` / `CONDITIONALLY_APPROVED`** | Recorded `2026-12-08` (`RUST_PORT_OWNER_DECISION_QUESTIONNAIRE.md`). |
| **External Evidence Still Outstanding** | (1) `UD-06` DBA read-only shared/prod DB history (`M11`/`M12`); (2) `B-09` Razorpay API receipt-lookup/idempotency capability verification (`M6`/`M11`); (3) `UD-13` approved numerical 5xx threshold (`M12-10`) | **`OWNER_EVIDENCE_REQUIRED`** | Policy approvals do **not** bypass these evidence gates. |
| **Missing Prior Reports (`BL-02`)** | `docs/RUST_PORT_M1_REPORT.md`, `docs/RUST_PORT_M2_REPORT.md`, `docs/M2_OWNER_PREREQUISITES_GUIDE.md`, `qa-artifacts/` | **`ABSENT ON DISK`** | Tracked transparently; replaced by verified M1 deliverables. |

---

## 4. M2 Readiness Breakdown (`M2-01`..`M2-14`): Preparable vs. Strictly Blocked

### 4.1 M2 Tasks Preparable Without Owner Decisions (Static Audits & Local Preparation Only)

Once implementation work begins (outside this docs-only session), the following `M2` tasks examine or guard the **immutable** `AD-06` baseline (`V1`–`V3` == `0001`–`0003` and on-disk `0004`–`0011`) and **do not require touching any shared/staging/production database** or awaiting owner policy changes to start static analysis:

| Task ID | Title | Why Preparable Now / Without Owner Decisions | Boundary / Caveat |
|---|---|---|---|
| **`M2-01`** | Verify immutable Flyway `V1`–`V3` | Static `sha256sum` comparison against `0001`–`0003` and `flyway_11_3_4_checksums.json` is deterministic on disk (`AD-06` immutable). *(Static SHA-256 check already passed in `M0-07`.)* | Live PostgreSQL Flyway adoption runtime test stays blocked until isolated PG + `cargo` are available. |
| **`M2-02`** | Verify canonical nightly SQLx `0004`–`0011` | Pure static SQL diff and inspection across `rust/crates/pizzora-db/migrations/0004`..`0011` (`51+2` tables). | Read-only inspection; cannot finalize whether `0012+` is needed until `UD-05`/`UD-02`..`UD-04` close. |
| **`M2-03`** | Reconcile proposed `0020`–`0027` migrations with actual schema | Pure repository comparison confirming zero `0020`–`0027` / `V12`–`V19` files exist on disk (`rust/crates/pizzora-db/migrations/` stops at `0011`). | Static reconciliation complete; **owner decision `UD-05`** is still required to freeze permanent lineage rules. |
| **`M2-06`** | Verify table invariants | Static column/type/nullability audit comparing `0001`–`0011` DDL against `pizzora-db` SQLx queries. | `sqlx` compile-time verification (`BL-01`) and any post-`UD-02`..`UD-05` schema adjustments depend on `M2-04` + toolchain. |
| **`M2-07`** | Verify foreign keys | Static audit of FK definitions and `ON DELETE`/`ON UPDATE` rules across `0001`–`0011`. | Live FK constraint tests depend on isolated PG 18.6 (`M2-12`). |
| **`M2-08`** | Verify indexes | Static audit of `V3`/`0003` + `0011_modifier_indexes.sql` against hot queries. | Runtime `EXPLAIN` / index presence verification depends on isolated PG 18.6. |
| **`M2-09`** | Verify constraints (`BL-03`) | Static audit of `CHECK`/`UNIQUE`/`NOT NULL` constraints and drafting `EXPECTED_PHASE8_CONSTRAINTS` restoration for `migrator.rs` (`BL-03`). | Any constraint additions affecting modifier/recipe tables (`UD-02`..`UD-04`) must wait for `M2-04`; running checks needs `cargo` + isolated PG. |

### 4.2 M2 Tasks Policy-Unblocked for Disposable Local/CI PG 18.6 (`Still NOT_STARTED / Blocked on BL-01 Toolchain`)

| Task ID | Title | Prior Blocker Now Cleared at Policy Level | Remaining Technical / Environment Gate |
|---|---|---|---|
| **`M2-04`** | Resolve `UD-02` through `UD-06` dependencies | `UD-02`..`UD-06` policies `APPROVED` (`M1-09`) | Verify schema/code alignment & `BL-03`/`BL-08` reconciliation in `M2` (`cargo`/PG needed for `M2-12`). |
| **`M2-05`** | Define a fresh Rust-owned staging database | `UD-05` & `UD-06` Option B & `OD-ARCH-01` `APPROVED` for **disposable empty local/CI PG 18.6** | Shared/cloud staging provisioning remains blocked until `M2`–`M10` complete & `UD-13` (`Sub-decision 1`) gates pass; local/CI tests use `infra/docker-compose.rust-staging.yml` (`postgres:18-alpine`). |
| **`M2-10`..`M2-13`** | Advisory locking, concurrent guard, fresh migration, recovery | Owner policy gate cleared for **disposable empty PG 18.6 only** | Blocked strictly on **`BL-01`** (provision Rust `1.88.0` + Docker/PG `18.6` runtime). **Shared/production DB execution strictly prohibited (`UD-06`).** |
| **`M2-14`** | Document database ownership & migration handoff | `M1-07` policy closed (`UD-05`/`UD-06` Opt B) | Blocked on real `M2-01`..`M2-13` execution evidence (`NOT_EXECUTED`). |

> **Hard Safety Boundary (`AD-06` / `UD-06` Option B):** `M2` is explicitly restricted to **disposable, empty PostgreSQL 18.6 local/CI test containers**. No shared staging or production database access or mutation may occur until `M11`/`M12` after **`UD-06` read-only DBA history attestation (`OWNER_EVIDENCE_REQUIRED`)** is supplied.

---

## 5. M3 Core Preservation Boundaries (`M3-01`..`M3-13`): Untouched / Parity-Locked Scope

Per **`AD-07`**, [`docs/RUST_PORT_M3_REPORT.md`](RUST_PORT_M3_REPORT.md) §2–§3, and [`docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`](PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md), the canonical `ui-ux-changes` domain implementation inside **`pizzora-core`** must remain protected from unauthorized behavioral rewrites during M2–M12:

| M3 Task Scope | Disposition | Must Remain Untouched / Parity-Locked Rules | Permitted Actions Only |
|---|---|---|---|
| **`M3-01`..`M3-08` & `M3-12`** *(Pizza Builder, pricing, cart validation/sync, config identity, cheese/sauce/topping/half-and-half rules, `order_state.rs`, `causal_tracker.rs`)* | **PARITY-LOCKED (`DO NOT MODIFY` semantics)** | Lock canonical `ui-ux-changes` rules (`U8-01`..`U8-06`): zero-credit default removal (`UD-04`), `ROUND_HALF_UP` half-and-half (`ceil((L+R)/2)`-equivalent `(L+R+1)/2`) + fixed surcharge (`UD-02`), parse-normalized configuration identity, availability-gated extra toppings, and `OrderStateMachine`/`OrderCausalTracker` parity. **Never** import nightly `pizza_builder.rs` rules or fold ingredient recipe scaling (`computeRequiredIngredientsForItems`, `UD-03`) into `pizzora-core` M3 without explicit owner approval overriding `UD-01`–`UD-04`. | Read-only code inspection; non-semantic lint/refactor only if strictly preserving bit-exact output across all golden vectors; update only if owner explicitly selects a non-freeze option on `UD-01`–`UD-04`. |
| **`M3-09`, `M3-10`, `M3-11`** *(Coupon, delivery zone, and integer-paise checkout totals in `pizzora-core`)* | **CORE MATH PARITY-LOCKED** | Integer-paise coupon percentage/cap, delivery threshold/fee, GST/tax, and subtotal/grand-total math in `pizzora-core` must match `PricingEngine.kt` / `PricingService.kt` to exact integer paise. *(Note: DB/HTTP wrapper bugs such as `UD-10` quote identity and `ERR-02` `/pricing/quote` empty-cart/min-order checks belong in **`M5` `pizzora-api`**, not `pizzora-core` math.)* | Fix HTTP/DB wrapper wiring in **`M5`** without altering verified `pizzora-core` arithmetic. |
| **`M3-13`** *(Run Kotlin/Rust golden parity tests)* | **READ-ONLY VERIFICATION (`NOT_EXECUTED`)** | Test execution across `pizzora_core_parity.json`, `pizzora_m3_core_parity.json`, `pizzora_phase8_modifier_vectors.json`, `storage_key_parity.json`, and `razorpay_receipts.json` must run `--locked` without weakening assertions. Historical counts in `RUST_PORT_M3_REPORT.md` (`84/0/22` and `22/0` `pizzora-core`) are **`PRIOR_EVIDENCE`** only (`BL-01`). | Execute `cargo test -p pizzora-core --locked` + Kotlin parity tests once Rust 1.88.0 & Gradle toolchains exist. |

---

## 6. Cross-Cutting Readiness Gaps Identified Across M1

### 6.1 Security & Authorization Gaps (Blocking `M4` / `M11` Production Readiness)

| Gap ID | Source Evidence | Summary of Gap | Target Remediation Milestone |
|---|---|---|---|
| **`BL-11`** | `router.rs:36,58`; `main.rs:122-146` | (1) Permissive `CorsLayer::allow_origin(Any)`; (2) Unauthenticated public `GET /metrics`; (3) Auto-bootstrap owner creation from `BOOTSTRAP_OWNER_*` env vars on normal server startup (must be CLI/explicit one-shot only). | `M4` (`M4-08`) / `M11` |
| **`BL-14`** | `jwt.rs:97-101`, `service.rs:420-429`, `middleware.rs:258-286`, `routes/auth.rs`, `routes/users.rs:532-542`, `extractors.rs:95` | 7 custom Rust auth hardening gaps: (1) missing `aud` validation; (2) no per-account failed-login lockout/cooldown; (3) untrusted `X-Forwarded-For`/`X-Real-Ip` spoofable rate-limit key; (4) no `logout-all-devices` / active-sessions endpoint; (5) missing auth event `audit_logs` writes; (6) stale JWT role persists across `PATCH /owner/staff/{userId}` role downgrade when `is_active=true`; (7) unknown-email login early-return timing delta before Argon2id work. | `M4` (`M4-01`..`M4-08`) |
| **`BL-07` / `ERR-14`** | `pizzora-payments/src/capture.rs:113-128` | Omits inserting `PAYMENT_AMOUNT_MISMATCH` row into `audit_logs` prior to rejecting mismatched capture amount. | `M6` (`M6-06`, `M6-12`) |
| **Unguarded Seeded Perms** | `V2`, `rbac.rs`, `RUST_PORT_AUTHORIZATION_BOUNDARIES.md` | Seeded DB permissions `profile:manage` and `notifications:read_own` have no enforced middleware/handler check (`notification` routes rely solely on `AuthenticatedUser` + `user_id` ownership check). | `M4` (`M4-05`) |
| **`ERR-13`** | `RUST_PORT_ERROR_CONTRACTS.md` | KDS transition/ownership and auth error code parity divergences against Ktor `KitchenRoutes`/`AuthorizationService`. | `M4` / `M8` |

### 6.2 Database Migration Integrity Requirements (Blocking `M2` / `M11`)

- **`AD-06` Immutability:** Flyway `V1`–`V3` and SQLx `0001`–`0003` are verified byte-identical via SHA-256 (`V1`/`0001`, `V2`/`0002`, `V3`/`0003`) and must never be edited.
- **`BL-03` (`migrator.rs`):** `EXPECTED_PHASE8_CONSTRAINTS` verification guard claimed by `RUST_PORT_ARCHITECTURE.md` §6.2 is absent from `rust/crates/pizzora-db/src/migrator.rs` and must be restored/verified in `M2-09`.
- **`BL-04` (`UD-06`):** Applied migration state on shared staging and production databases is unattested. Live `M2` testing must strictly target disposable isolated Docker PG 18.6.
- **Advisory Lock Isolation:** `migrator.rs` uses lock key `884_210_001` while `sequencer.rs` uses `748_291_041`. Startup concurrency between API, worker, and migrator must be cleanly serialized (`M2-10`, `M2-11`).
- **`BL-09` (`B-05`):** Ktor `WorkerMain` ignores `EMAIL_DELIVERY_REQUESTED`; mixed Ktor + Rust execution against one DB silently strands encrypted emails.
- **`BL-12` Runbook Drift:** `infra/RUNBOOK.md` §12.2 validates Flyway versions `[1, 2, 3]` instead of SQLx `0001`–`0011`.

### 6.3 Android Integration Dependencies (Blocking `M9` / `M10`)

- **UniFFI Coverage (`BL-13`):** `pizzora-uniffi/src/lib.rs` exports **23 top-level functions** + **`1` `#[uniffi::Object]` (`FfiOrderCausalTracker`)**; `UniffiRustDomainBridge.kt` wraps **17** and omits **6** Phase 8 modifier/cart exports. Native `.so` loading in Android builds is unverified at runtime (`kotlinFallback` currently protects runtime execution).
- **Wire & Query Bugs:** `PizzoraApiClient.kt:585, 892` sends `SlotsQuery ?type=` while `routes/owner_ops.rs` expects `?slot_type=`; `openapi.rs` covers `66 / 82` Axum `.route(...)` paths (`16` missing).
- **DTO & Error Parity Registers:** `DTO-01`..`DTO-15` (including `BL-06` `#[serde(default)]` omissions on `AdjustInventoryRequest.reason`, `CreateCouponRequest.min_order_paise`, `CreateIngredientRequest.{low_stock_threshold, initial_stock_qty}`; `Notification*` `i64`/`Int` widths; `CouponRoiDto` 3 extra Rust fields; `BL-05` reorder `.any()` / `"Unknown"` modifier / missing `PIZZORA_FEATURE_REORDER`) and `ERR-01`..`ERR-14` (notably `ERR-01` `From<DomainError>` catch-all and `ERR-02` `/pricing/quote` missing `DELIVERY_MIN_ORDER_NOT_MET` `details.min_order_paise` / `EMPTY_CART`).
- **Local Persistence & Client Idempotency (`UD-07`, `UD-11`):** Room schema is at `v3` (`2.json`, `3.json` on disk; `4.json` does not exist on disk despite historical doc claims); client payment/refund idempotency keys are currently ephemeral per request (`UD-11`); Keystore AES-256-GCM token storage, Razorpay checkout signature loop, and GitHub Releases OTA `update.json` certificate continuity must stay intact across `M9`.

### 6.4 Payment & Production Cutover Blockers (Blocking `M6`, `M7`, `M10`, `M11`, `M12`)

- **Payment Safety (`B-09`, `UD-10`, `UD-11`, `BL-07`):** Orphan Razorpay gateway order recovery (`B-09`), server quote binding & expiry (`UD-10`), durable client idempotency across crashes (`UD-11`), and `PAYMENT_AMOUNT_MISMATCH` audit persistence (`BL-07`) must be decided and verified in `M5`/`M6`/`M9`.
- **Topology & Email (`OD-ARCH-01`, `OD-15`, `BL-10`):** Production service split (2 Railway services vs 1), email transport (inline SMTP vs AES-GCM encrypted outbox + async worker + DLQ), and worker panic-restart supervision + dispatcher concurrency `4` (`BL-10`) remain open.
- **Cutover & Rollback Readiness (`B-17`, `UD-13`, `BL-09`, `BL-12`, `AD-05`):**
  - `.railway/railway.ktor-rollback.ts` omits the Ktor worker service (violating single-writer/outbox completeness on rollback, `BL-12` + `BL-09`).
  - `infra/scripts/verify-production-cutover.sh:83,120` probes `accessToken` (`camelCase`) and top-level `code` instead of canonical `access_token` and `error.code` (`BL-12`).
  - `G-01`..`G-12` cutover prerequisites (V4+ backup/restore rehearsal, `@sha256:` pinned image digests, §20.3 drain predicates, `R1`/`R2` window policy, protected auth/payment data export-before-purge/scrub `P9-B-20`, production SLO soak window, and separate owner approvals for `M12-01` cutover and `M12-11` Ktor retirement) are all unresolved (`OWNER_DECISION_REQUIRED`).

---

## 7. Multi-Dimension Readiness Matrix (Documentation vs. Decision vs. Implementation vs. Runtime Verification)

> **Strict Separation Rule (`PROGRESS.md`):** **Documentation Complete** ≠ **Decision Approved** ≠ **Implementation Complete** ≠ **Runtime Verified**. Prior historical reports (`RUST_PORT_M3_REPORT.md` `84/0/22` and `22/0` `pizzora-core`) are classified strictly as `PRIOR_EVIDENCE` and **not** `Runtime Verified` in this environment (`BL-01`).

| Area / Milestone | 1. Documentation Complete | 2. Decision Approved | 3. Implementation Complete | 4. Runtime Verified |
|---|---|---|---|---|
| **M0 — Baseline Verification** | **`YES`** (`RUST_PORT_BASELINE.md`) | **`N/A`** *(Audit baseline)* | **`N/A`** *(Audit milestone)* | **`NOT_EXECUTED`** (`cargo`/PG/Android SDK absent; static checks `PASS`) |
| **M1 — Architecture & Contracts (`M1-01`..`06`, `08`)** | **`YES`** (`7` specs delivered) | **`APPROVED`** (`AD-01`..`07`, `UD-09`, `UD-07`, `UD-10`..`11`) | **`NOT_STARTED`** *(Contracts authored; code fixes queued for `M2`–`M10`)* | **`NOT_EXECUTED`** |
| **M1-07 — Database Ownership** | **`YES`** (`RUST_PORT_DATABASE_MIGRATION.md`) | **`APPROVED`** (`UD-05` Opt A + `UD-06` Opt B; DBA attestation `OWNER_EVIDENCE_REQUIRED` pre-`M11`/`M12`) | **`PARTIAL`** (`0001`–`0011` present; `BL-03` missing in `migrator.rs`) | **`NOT_EXECUTED`** (live PG 18.6 untested) |
| **M1-09 — Owner Decision Closure & Readiness** | **`YES`** *(Register, Questionnaire, Readiness Assessment updated)* | **`APPROVED` / `CONDITIONALLY_APPROVED`** (`Q1`–`Q14` recorded; external DBA/API/5xx `OWNER_EVIDENCE_REQUIRED`) | **`N/A`** *(Governance gate)* | **`N/A`** *(Static doc checks only)* |
| **M2 — DB & Migration Foundation** | **`YES`** *(Target rules in `M1-07`; M2-14 closes M2)* | **`APPROVED`** *(Disposable empty PG 18.6 only; shared/prod prohibited)* | **`PARTIAL`** (`V1`–`V3` == `0001`–`0003`, `0004`–`0011`; `BL-03` open) | **`NOT_EXECUTED`** (`BL-01`, no PG 18.6) |
| **M3 — Rust Core & Business Rules** | **`PARTIAL`** *(Baseline + `M3_REPORT` `PRIOR_EVIDENCE`)* | **`APPROVED`** (`UD-01`..`UD-04` Phase 8 freeze) | **`PARTIAL`** *(Canonical `pizzora-core` baseline present; parity-locked)* | **`NOT_EXECUTED`** (`cargo` absent; prior `84/0/22` unrerun) |
| **M4 — Custom Rust Auth & RBAC** | **`YES`** (`M1-05`, `M1-06`) | **`APPROVED`** (`AD-02` + `OD-15` async outbox & DLQ export+retain) | **`PARTIAL`** (`pizzora-auth` baseline exists; `BL-11`/`BL-14` open) | **`NOT_EXECUTED`** |
| **M5 — Catalog, Cart & Commerce APIs** | **`YES`** (`M1-01`..`M1-04`) | **`APPROVED`** (`UD-01`..`04`, `UD-10` Opt A) | **`PARTIAL`** (`BL-08`, `DTO-01`..`15`, `ERR-01`..`14`, `SlotsQuery ?type=` open) | **`NOT_EXECUTED`** |
| **M6 — Orders & Razorpay Payments** | **`YES`** (`M1-01`..`M1-04`) | **`CONDITIONALLY_APPROVED`** (`B-09` requires Razorpay API check; `UD-11` Opt A `APPROVED`) | **`PARTIAL`** (`BL-05`, `BL-07` open) | **`NOT_EXECUTED`** |
| **M7 — Worker Consolidation** | **`YES`** (`M0-06`, `M1-02`) | **`APPROVED`** (`OD-ARCH-01` Opt A 2-svc, `OD-15` export+retain DLQ) | **`PARTIAL`** (`BL-09`, `BL-10`, `expiry_sweep` DLQ fix open) | **`NOT_EXECUTED`** |
| **M8 — Realtime, Kitchen, Inventory & Reporting** | **`YES`** (`M1-01`..`M1-06`) | **`APPROVED`** (`UD-03` parity + `ERR-07` `400 DUPLICATE_RECIPE_INGREDIENT`) | **`PARTIAL`** (`DTO-01`/`03`/`04`, `CouponRoiDto`, `ERR-05`/`07`/`13` open) | **`NOT_EXECUTED`** |
| **M9 — Android + UniFFI Integration** | **`YES`** (`M1-08`) | **`APPROVED`** (`UD-07` Room `v3`; `UD-11` encrypted `DataStore` preferred) | **`PARTIAL`** (`BL-13` 6 Phase 8 FFI unwrapped, `SlotsQuery ?type=`) | **`NOT_EXECUTED`** (Gradle/Android untested) |
| **M10 — Railway, Docker, CI/CD & Cutover Prep** | **`PARTIAL`** (`M0-12`, `M1-07`) | **`APPROVED`** (`OD-ARCH-01`, `B-17` Opt A) | **`PARTIAL`** (`BL-12` rollback & smoke script defects open) | **`NOT_EXECUTED`** |
| **M11 — Staging, Soak, Security & Rollback Drills** | **`PARTIAL`** (`M1-07`, `RUNBOOK.md` drift `BL-12`) | **`CONDITIONALLY_APPROVED`** *(Empty staging `APPROVED`; gated on `M2`–`M10` & `UD-06` `OWNER_EVIDENCE_REQUIRED`)* | **`NOT_STARTED`** | **`NOT_EXECUTED`** |
| **M12 — Production Cutover & Ktor Retirement** | **`PARTIAL`** (`AD-05` gates) | **`CONDITIONALLY_APPROVED` / `NOT_AUTHORIZED`** (`C-1`/`14d` conditional; 5xx threshold `OWNER_EVIDENCE_REQUIRED`; `M12-01` & `M12-11` **NOT AUTHORIZED**) | **`NOT_STARTED`** (`backend/` Ktor retained intact) | **`NOT_EXECUTED`** |

---

## 8. Recommended Immediate Next Sequence

1. **Provision Rust `1.88.0`, PostgreSQL `18.6`, Redis `7` & Android/Gradle Toolchains (`BL-01`):** Move execution into a toolchain-equipped environment so runtime checks can leave `NOT_EXECUTED`.
2. **Execute `M2` Database & Migration Foundation on Disposable Empty PG `18.6` Only:** Perform `M2-01`..`M2-14` strictly against isolated local/CI empty PostgreSQL 18.6 containers (restoring `BL-03` `EXPECTED_PHASE8_CONSTRAINTS` in `migrator.rs` and updating `infra/RUNBOOK.md` `BL-12`). Zero shared or production DB contact is authorized.
3. **Execute `M3`–`M9` With Bound Policy Conditions:** Keep `M3` canonical `ui-ux-changes` rules untouched/parity-locked; close `BL-08`, `BL-11`, `BL-14`, `BL-07`, `BL-09`, `BL-10`, `ERR-02`/`ERR-07` (`400 DUPLICATE_RECIPE_INGREDIENT`), `expiry_sweep.rs` DLQ preservation, encrypted `DataStore` durable keys (`UD-11`), and explicitly verify Razorpay's API capabilities for `B-09` (failing closed if unverified).
4. **Collect Outstanding External Evidence Before `M11`/`M12`:** Obtain DBA read-only `flyway_schema_history` / `_sqlx_migrations` / active-session output (`UD-06`) and owner approval of the numerical 5xx stability threshold (`UD-13`), plus separate written approvals for `M12-01` cutover and `M12-11` Ktor retirement.
