# PIZZORA — Owner Decision Register (`M1-09`)

> **Document Status:** `POLICY_APPROVED` *(Owner policy decisions `Q1`–`Q14` recorded `2026-12-08` via Project Owner written reference `"all recommendations"` + explicit conditions; external DBA/API/5xx evidence remains **`OWNER_EVIDENCE_REQUIRED`**; production DB access, `M12-01` cutover, and `M12-11` Ktor retirement remain **NOT AUTHORIZED**.)*  
> **Created:** `2026-12-08` | **Policy Updated:** `2026-12-08`  
> **Task Reference:** `M1-09` — Owner Decision Closure & Migration Readiness Assessment  
> **Status Distinction Enforced:** `APPROVED` (policy selected) | `CONDITIONALLY_APPROVED` (policy selected, prerequisite/evidence remains) | `OWNER_EVIDENCE_REQUIRED` (external evidence still outstanding) | `IMPLEMENTED` (code/config work completed) | `VERIFIED` (runtime tests/evidence passed).  
> **Authority Hierarchy:** Explicit Owner Decisions (`AD-01`..`AD-07`, `2026-12-08` M1-09 Owner Decision Responses) > Tracked Accepted Contracts (`docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`) > Existing Implemented Behavior (`backend/`, `app/`, `rust/crates/*`) > Prior Historical/Phase-9 Proposals.  
> **Evidence Discipline:** Only options, facts, file paths, and consequences verified in the repository on disk are included. Absent/unverified source definitions (such as `BL-02` missing `RUST_PORT_M1_REPORT.md` / `RUST_PORT_M2_REPORT.md` / `M2_OWNER_PREREQUISITES_GUIDE.md`) are explicitly marked **`UNAVAILABLE IN REPO`**. No Cargo, Gradle, PostgreSQL, Redis, or Android runtime command was executed.

---

## 1. Decision Governance Summary

### 1.1 Already Resolved / Approved Decisions (Baseline — Do Not Reopen)

These decisions are already closed by explicit owner direction (`PROGRESS.md` Section B, `docs/adr/0001-rust-backend-and-custom-authentication.md`) or prior accepted contract (`docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.3, `docs/RUST_PORT_ARCHITECTURE.md` §5.2 & §14):

| Decision ID | Subject | Status | Binding Scope & Reference |
|---|---|---|---|
| **`AD-01` / `AD-03`** | Rust-only backend across 8 crates; zero TypeScript backend (`BL-15` `RESOLVED`) | **`APPROVED`** | `ADR-0001`, `PROGRESS.md` §B (`/.railway/*.ts` IaC retained; SPA deleted) |
| **`AD-02` / `UD-09` / `B-01`** | Custom Rust authentication (`pizzora-auth`; HS256 JWT, Argon2id, SHA-256 refresh rotation & reuse detection, server RBAC) | **`APPROVED` / `RESOLVED`** | **Better Auth (`D9-11`) is `REJECTED`.** `M4` hardening (`BL-14`) & runtime verification (`BL-01`) tracked separately. |
| **`AD-04`** | Android Kotlin + Jetpack Compose boundary preserved (`app/`, `shared/contracts/`, optional `pizzora-uniffi`) | **`APPROVED`** | `ADR-0001`, `docs/RUST_PORT_ANDROID_INTEGRATION.md` (`BL-13` UniFFI wiring open) |
| **`AD-05`** | Retained Ktor backend transition (`backend/` kept read-only for rollback until verified Rust cutover & separate retirement) | **`APPROVED`** | Separate owner approvals still required under `B-17` / `UD-13` (`M12-01`, `M12-11`) |
| **`AD-06`** | Database migration integrity (`V1`–`V3` == `0001`–`0003` immutable; isolated disposable PG for dev/test) | **`APPROVED`** | Lineage confirmation (`UD-05`) & shared history attestation (`UD-06`) remain open below |
| **`AD-07`** | Preserve existing project architecture, business logic, golden vectors, and incremental parity | **`APPROVED`** | `ADR-0001`, `PROGRESS.md` §B |
| **`UD-12`** | Reorder DTO wire casing (`camelCase` `ReorderResponseDto`/`ReorderItemDto`/`ReorderUnavailableDto`) & name-matching fallback | **`APPROVED`** *(prior accepted contract)* | `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.3 & `RUST_PORT_ARCHITECTURE.md` §5.2, §14 (`orders.rs:1407-1461` emits `camelCase`; semantic fallback & `can_reorder` fixes queued under `BL-05`) |

### 1.2 M1-09 Owner Decision Dispositions Matrix (`14` Decisions — `2026-12-08`)

> **Owner Scope Guardrail:** These selections approve policy/architectural direction only. They do **not** authorize production DB access/mutation, `M12-01` cutover, `M12-11` Ktor retirement, bypassing `UD-06` DBA attestation, skipping `M11` staging acceptance, or treating conditional/unexecuted checks as `IMPLEMENTED`/`VERIFIED`.

| ID | Category | Title / Topic | Selected Policy & Status | Remaining Evidence / Implementation Gate |
|---|---|---|---|---|
| **`UD-05`** | Database & Architecture | SQLx `0001`–`0011` migration lineage permanence vs unadopted proposals | **Option A — `APPROVED`** *(Permanent `0001`–`0011`; `0012+` additive only; `0020`–`0027`/`V12`–`V19`/nightly rejected)* | Fix `migrator.rs` (`BL-03`) & `RUNBOOK.md` (`BL-12`) in `M2`/`M10`; `NOT_IMPLEMENTED` |
| **`UD-06` (`B-04`)** | Database & Architecture | DBA read-only applied-migration-history attestation for shared staging/production DBs | **Option B — `APPROVED`** *(M2 restricted to disposable empty PG 18.6; `M1-07` policy closes)* | Actual DBA `flyway_schema_history` / `_sqlx_migrations` / active-session output **`OWNER_EVIDENCE_REQUIRED`** before `M11`/`M12` |
| **`OD-ARCH-01`** | Database & Architecture | Two services (`pizzora-api` `:8080` + `pizzora-workers` `:8081`) vs consolidated binary | **Option A — `APPROVED`** *(Two separate services; keep Railway/Compose/Dockerfile topology; reconcile `D9-05`/`D9-07`)* | `BL-10` supervision/concurrency & `BL-11` `/metrics` hardening in `M7`/`M10`; `NOT_IMPLEMENTED` |
| **`OD-15` (`B-06`)** | Database & Architecture | Auth email transport: inline sync SMTP vs encrypted async outbox + DLQ/retention policy | **Option A + Export-and-Retain DLQ — `APPROVED`** *(AES-GCM outbox + async worker SMTP; never auto-purge `DEAD_LETTER` without checksum-verified export)* | Fail-fast SMTP, `BL-09` quarantine, & `expiry_sweep.rs` fix in `M4`/`M7`/`M10`; `NOT_IMPLEMENTED` |
| **`UD-01`** | Product & Domain | Pizza builder lineage freeze (`ui-ux-changes` Phase 8 vs nightly `pizza_builder.rs`) | **Option A — `APPROVED`** *(Freeze Phase 8 builder/cheeses/sauces/toppings/half-and-half; nightly out of scope)* | Preserve core/Kotlin/UniFFI/golden parity (`M3` lock; runtime `NOT_EXECUTED`) |
| **`UD-02`** | Product & Domain | Half-and-half pricing/validation precedence & Rust-only exact-config rule (`BL-08`) | **Option A — `APPROVED`** *(Full Ktor `CartService` parity; remove Rust-only strict exact-config check)* | Remediate `BL-08` in `M5-02`/`M5-03`; `NOT_IMPLEMENTED` |
| **`UD-03`** | Product & Domain | Inventory & recipe depletion scope (`D9-13` parity vs `B9-E`) + `ERR-07` | **Option A + `400 DUPLICATE_RECIPE_INGREDIENT` (`ERR-07`) — `APPROVED`** *(51-table cutover parity only; zero pre-cutover modifier recipe tables)* | Fix `DTO-01`/`DTO-03`/`ERR-05`/`ERR-07` & add oversell/deadlock tests in `M8-11`; `NOT_IMPLEMENTED` |
| **`UD-04`** | Product & Domain | Standard topping entitlement & zero-credit removal rules (`U8-01`, `U8-02`, `U8-06`) | **Option A — `APPROVED`** *(Preserve standard pricing & zero-credit removal; no alternative swaps)* | `M3`–`M9` parity preserved (runtime `NOT_EXECUTED`) |
| **`UD-07` (`B-12`)** | Product & Domain | Android Room `v3` freeze vs Room `v4` (`MIGRATION_3_4`) | **Option A — `APPROVED`** *(Retain Room `v3` + online-first Phase 8 cart; no Room `v4` migration)* | Verify `v3` & session isolation in `M9-06`; `NOT_EXECUTED` |
| **`B-09`** | Payment & Idempotency | Razorpay gateway order crash-window & orphan recovery policy | **Option A — `CONDITIONALLY_APPROVED`** *(Async outbox + deterministic receipt reconciliation via `RazorpayReconciliationWorker`/`ExpirySweepWorker`)* | **Razorpay API verification required** before relying on deterministic receipt lookup / idempotent order creation (fail closed if unverified); `M6`/`M7`/`M11` |
| **`UD-10`** | Payment & Idempotency | Pricing quote identity & lifecycle (`POST /pricing/quote` vs `/checkout`) | **Option A — `APPROVED`** *(Stateless quote preview + authoritative live DB checkout repricing; no `quote_id`/expiry)* | Fix `ERR-02` `EMPTY_CART` & `DELIVERY_MIN_ORDER_NOT_MET` in `M5-04`; `NOT_IMPLEMENTED` |
| **`UD-11`** | Payment & Idempotency | Durable Android client retry/refund `Idempotency-Key` storage & cart versioning | **Option A — `APPROVED`** *(Persist durable intent keys across process death preferring encrypted `DataStore`; Room fallback without upgrading Room solely; preserve `PUT /cart` replace)* | Android persistence & key handling in `M9-07`/`M9-10`; `NOT_IMPLEMENTED` |
| **`B-17`** | Cutover & Retirement | Pre-cutover operational gate enforcement (`G-01`..`G-12`, rollback worker, metrics, smoke) | **Option A — `APPROVED`** *(Enforce all `G-01`..`G-12` & `RUNBOOK.md` §12.1 gates; any exception needs separate residual-risk approval)* | Remediate `BL-11`/`BL-12`, pin digests, verify backup/restore & drain predicates in `M10`–`M11`; `NOT_IMPLEMENTED` |
| **`UD-13`** | Cutover & Retirement | Staging data, production DB continuity, protected data export, SLO window & separate Ktor retirement | **Staging empty: `APPROVED`; Prod DB `C-1`: `CONDITIONALLY_APPROVED`; Protected export: `APPROVED`; Soak `14d`: `CONDITIONALLY_APPROVED`** | **`UD-06` DBA history & numerical 5xx threshold `OWNER_EVIDENCE_REQUIRED`**; `BL-09` quarantine; `M12-01` & `M12-11` remain **NOT AUTHORIZED** |

---

## 2. Database and Architecture Decisions

### 2.1 `UD-05` — SQLx `0001`–`0011` Migration Lineage Permanence

1. **Exact Decision ID & Existing Description:** **`UD-05`** — Confirm permanent baseline status of SQLx migrations `0001`–`0011` (`51` domain tables, `25` indexes) on `ui-ux-changes` vs competing unadopted proposals (`0020`–`0027`, `V12`–`V19`, nightly `0004_custom_pizza_builder.sql`) and resolve `infra/RUNBOOK.md` §12.2 drift (`[1, 2, 3]` vs `0001`–`0011`).
2. **Why the Decision Matters:** Migration files cannot be renumbered, renamed, or replaced mid-flight without breaking `_sqlx_migrations` SHA-384 checksums, `flyway_schema_history` adoption invariants (`AD-06`), and Android/Ktor schema expectations. In addition, `docs/RUST_PORT_ARCHITECTURE.md` §6.2 claims `UD-05` was closed in M2 and cites `docs/RUST_PORT_M2_REPORT.md` and `EXPECTED_PHASE8_CONSTRAINTS`, both of which are absent on disk (`BL-02`, `BL-03`).
3. **Current Evidence & Source Documents:**
   - Verified on disk: `backend/src/main/resources/db/migration/V1`–`V3` == `rust/crates/pizzora-db/migrations/0001`–`0003` (identical SHA-256), plus `0004_product_toppings.sql`..`0011_modifier_indexes.sql` (`rust/crates/pizzora-db/migrations/`), `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §4.1–§4.2, `docs/RUST_PORT_DATABASE_MIGRATION.md` §2–§6.
   - Zero `0020`–`0027`, `V12`–`V19`, or nightly `0004_custom_pizza_builder.sql` files exist on disk (`docs/RUST_PORT_BASELINE.md` §7.2).
   - Drift/gaps on disk: `BL-03` (`EXPECTED_PHASE8_CONSTRAINTS` missing in `rust/crates/pizzora-db/src/migrator.rs`); `BL-12` (`infra/RUNBOOK.md` §12.2 expects `[1, 2, 3]`); `BL-02` (`RUST_PORT_M2_REPORT.md` missing).
4. **Available Documented Options:**
   - **Option A (Recommended per `RUST_PORT_ARCHITECTURE.md` §14 & `RUST_PORT_DATABASE_MIGRATION.md` §6):** Formally ratify SQLx `0001`–`0011` as the sole permanent migration baseline, keep `0020`–`0027` / `V12`–`V19` / nightly `0004_custom_pizza_builder.sql` permanently rejected, implement `EXPECTED_PHASE8_CONSTRAINTS` (`BL-03`), and update `infra/RUNBOOK.md` §12.2 (`BL-12`).
   - **Option B:** Issue a formal written owner contract amendment defining a replacement post-`0003` schema lineage (requiring explicit migration redesign and contract re-alignment).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Zero schema rework; preserves `AD-06` and Ktor `V1`–`V3` rollback expand-and-contract compatibility (`DatabaseFactory.kt` + `RUN_MIGRATIONS_ON_STARTUP=false`); immediately unblocks `M1-07` (alongside `UD-06`) and `M2`.
   - *Option A Disadvantages:* Leaves no room for silent schema redesign; any future table additions (e.g., `OD-ARCH-01` `0012`) must strictly append as `0012+`.
   - *Option B Advantages:* Allows adopting alternative schema modeling if the owner rejects Phase 8 `0004`–`0011`.
   - *Option B Disadvantages:* Invalidates `0004`–`0011` (`pizzora-db`, `pizzora-api`, `pizzora-core`, `M3` parity fixtures), delays `M2`–`M12`, and risks Ktor rollback compatibility.
6. **Implications (Technical / Security / Operational / Migration / Compatibility):** Directly governs `migrator.rs` invariant assertions (`51` tables, `25` indexes, constraint list `BL-03`), `RUNBOOK.md` cutover commands, and expand-and-contract rollback safety against legacy Ktor instances.
7. **Dependencies & Prerequisite Decisions:** `AD-06` (`APPROVED`). Related to `UD-01`..`UD-04` (domain tables in `0004`–`0011`) and `OD-ARCH-01` (whether additive `0012_worker_lease_fencing.sql` is added).
8. **What Cannot Proceed Until Decided:** Formal closure of `M1-07` (`OWNER_DECISION_REQUIRED`), `M2-04`, `M2-05`, final `M2-14` sign-off, and any schema changes in `M5`–`M11`.
9. **Exact Question Requiring Owner Approval:** Do you formally ratify SQLx `0001`–`0011` (`51` tables, `25` indexes) as PIZZORA's sole permanent schema baseline (permanently rejecting `0020`–`0027`, `V12`–`V19`, and nightly `0004_custom_pizza_builder.sql`), and authorize fixing `BL-03` (`migrator.rs` constraints) and `BL-12` (`RUNBOOK.md`) against `0001`–`0011`?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: ratify `0001`–`0011` permanently, preserve `V1`–`V3`/`0001`–`0003` immutability, reject `0020`–`0027`/`V12`–`V19`/nightly builder, append future changes as `0012+`, update `migrator.rs` (`BL-03`) & `infra/RUNBOOK.md` (`BL-12`), and preserve Ktor rollback compatibility. Policy direction approved; `BL-03`/`BL-12` implementation & runtime tests remain `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

### 2.2 `UD-06` (`B-04` / `BL-04`) — DBA Read-Only Applied-Migration-History Attestation

1. **Exact Decision ID & Existing Description:** **`UD-06` (`B-04`)** — Supply read-only DBA output from `flyway_schema_history` and `_sqlx_migrations` (plus actual table/row check) for every shared staging and production PostgreSQL environment prior to any shared-database preflight or migration (`AD-06`).
2. **Why the Decision Matters:** Repository files prove what exists in Git (`V1`–`V3` and `0001`–`0011`), **not** what migrations or ad-hoc DDL are applied on live Railway PostgreSQL (`bubbly-peace`) or shared staging DBs. Running `--migrate-only` or choosing between `FreshBootstrap` vs `AdoptedExistingFlyway` (`HandoffMode`) without ground-truth DB history risks `FLYWAY_CHECKSUM_MISMATCH` (`BL-04`) or dual-worker collision (`BL-09`).
3. **Current Evidence & Source Documents:**
   - `docs/RUST_PORT_BASELINE.md` §7.2 (`BL-04`), `docs/RUST_PORT_DATABASE_MIGRATION.md` §6, `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §16.4 (`P9-B-15`, `P9-T-26`), `docs/adr/0001-rust-backend-and-custom-authentication.md` (`AD-06`).
   - `docs/RUST_PORT_ARCHITECTURE.md` §6.2 notes shared history was kept uncollected for local-only M2 tests (`M2-11` / `M2_OWNER_PREREQUISITES_GUIDE.md` cited by `ROADMAP.html`, absent on disk `BL-02`).
4. **Available Documented Options:**
   - **Option A (Attestation Now / Full Shared Inventory):** Owner/DBA executes read-only queries against every shared staging/production DB and attaches exact `flyway_schema_history`, `_sqlx_migrations`, and `pg_stat_activity` outputs now, or issues a signed "no shared staging DB exists; all pre-M11 runs use disposable empty PostgreSQL 18.6 containers and live prod attestation is deferred to pre-`M11`/`M12` gate" directive.
   - **Option B (Strict Block Until Live Prod Attestation):** Block both `M1-07` and `M2` entirely until read-only production DBA dumps are provided (even for isolated disposable tests).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Allows safe local/CI disposable PG 18.6 verification (`M2-10`..`M2-13`) with zero production contact while strictly preserving the shared-DB guardrail for staging (`M11`) and production (`M12`).
   - *Option A Disadvantages:* Requires an explicit second attestation checkpoint right before `M11` / `M12-01` when touching real staging/prod environments.
   - *Option B Advantages:* Enforces production history visibility before any M2 DB test runs.
   - *Option B Disadvantages:* Stalls `M1-07` and isolated M2 local/CI verification even though `AD-06` permits disposable local PG tests.
6. **Implications (Technical / Security / Operational / Migration / Compatibility):** Prevents accidental execution against live `bubbly-peace` PG, avoids leaking credentials/PII into agent logs, and determines whether production transitions via `AdoptExistingFlyway` (`V1`–`V3` -> `0001`–`0011`) or fresh bootstrap (`D9-04`).
7. **Dependencies & Prerequisite Decisions:** `AD-06` (`APPROVED`), `UD-05` (target schema), `UD-13` (fresh DB vs existing legacy DB strategy).
8. **What Cannot Proceed Until Decided:** Closure of `M1-07` (`OWNER_DECISION_REQUIRED`), `M2-04`, any shared-environment preflight, `M11` staging migration handoff (`M11-02`), and `M12` production cutover (`M12-05`).
9. **Exact Question Requiring Owner Approval:** Will you supply read-only DBA applied-migration-history outputs (`flyway_schema_history`, `_sqlx_migrations`, active worker check) for shared staging/production DBs now, or formally restrict `M2` exclusively to empty disposable PostgreSQL 18.6 containers while gating shared/prod DBA attestation prior to `M11`/`M12`?
10. **Decision Status:** **`APPROVED`** *(Option B selected `2026-12-08` by Project Owner: restrict `M2` strictly to disposable empty PostgreSQL 18.6 local/CI containers with zero shared/prod DB access or mutations; `M1-07` policy closes, while read-only DBA history for `flyway_schema_history`, `_sqlx_migrations`, and active sessions remains **`OWNER_EVIDENCE_REQUIRED`** prior to any `M11`/`M12` shared or production DB work.)*

---

### 2.3 `OD-ARCH-01` (`D9-05` / `D9-07`) — API and Worker Topology (Two Services vs Unified Binary)

1. **Exact Decision ID & Existing Description:** **`OD-ARCH-01`** — Confirm whether the target Rust production/staging architecture retains **two separate services** (`pizzora-api` on `:8080` + `pizzora-workers` on `:8081`) or implements Phase 9 (`D9-05` / `D9-07` / `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §15) **single-service consolidation** extending `pizzora-api` with embedded workers (`WorkerSupervisor`).
2. **Why the Decision Matters:** Both topologies are documented in conflicting repository artifacts (`infra/` + `.railway/` use 2 services; Phase 9 plans mandate 1 service and explicitly classify 2 services as an exception requiring `Q-09` owner approval). Code changes, PostgreSQL connection pooling (`api_pool` + `worker_pool`), SQLx `0012_worker_lease_fencing.sql`, `infra/Dockerfile.rust`, `.railway/railway.ts`, Compose files, Prometheus scrape targets, and `RUNBOOK.md` all diverge based on this choice.
3. **Current Evidence & Source Documents:**
   - **Two-service current code/IaC:** `infra/Dockerfile.rust` (builds both binaries), `.railway/railway.ts` & `.railway/railway.template.ts` (`pizzabi` + `pizzabi-worker`), `infra/docker-compose.prod.yml`, `infra/docker-compose.rust-staging.yml`, `infra/RUNBOOK.md` §8–§9, `rust/crates/pizzora-workers/src/{bin/pizzora-workers.rs, runtime.rs, http.rs}`. Known defects: `BL-10` (`runtime.rs:134-180` lacks per-loop panic-restart supervision and hardcodes dispatcher concurrency `4`).
   - **Single-service Phase 9 design:** `docs/PHASE9_SCOPE_DECISION.md` / `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` (`D9-05`, `D9-07`), `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §10, §11.5, §15, §28.1 (`P9-AR-04..08`, `P9-B-09`, `P9-B-16..18`, proposing `WorkerSupervisor`, separate `api_pool` + `worker_pool`, internal health/metrics port, and SQLx `0012_worker_lease_fencing.sql`). None of this consolidation is implemented in `rust/` (`P9-B-16`).
   - Registered open in `/PROGRESS.md` §F, `docs/RUST_PORT_BASELINE.md` §11 & §13.2, `docs/RUST_PORT_DATABASE_MIGRATION.md` §6, `docs/adr/0001-rust-backend-and-custom-authentication.md`.
4. **Available Documented Options:**
   - **Option A — Retain Two Separate Services (`pizzora-api` + `pizzora-workers`):** Keep existing IaC/binary split, fix `BL-10` (add panic-restart supervision, configurable concurrency, graceful join/drain) inside `pizzora-workers`, and protect `/metrics` (`BL-11`).
   - **Option B — Consolidate Into One Unified `pizzora-api` Binary (`D9-05` / `D9-07`):** Implement `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §15.4: embed `WorkerSupervisor` into `pizzora-api`, split `api_pool` + `worker_pool`, add `0012_worker_lease_fencing.sql`, expose internal health/metrics listener, and collapse Railway/Compose to one `pizzabi` service (`P9-B-09` default).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Matches all existing `.railway/*`, `docker-compose.*.yml`, `infra/RUNBOOK.md`, and `rust/crates/*` wiring; avoids invasive `pizzora-api` / `0012` consolidation work and avoids coupling HTTP API traffic scaling directly to singleton-style worker loops.
   - *Option A Disadvantages:* Requires managing two Railway services (`pizzabi` + `pizzabi-worker`), enforcing `PORT=8081` + `WORKER_HEALTH_PORT=8081` (`RUNBOOK.md` §13.2), maintaining two scrape targets, and explicitly documenting why `D9-05`/`D9-07` are superseded (`P9-B-09`).
   - *Option B Advantages:* Single deployable Railway service (`pizzabi`), unified `WorkerSupervisor` + generation lease fencing (`0012`), zero split-worker deploy mismatch risk in `.railway/`, aligns with Phase 9 plan `D9-05`/`D9-07`.
   - *Option B Disadvantages:* Substantial unimplemented work (`26` files listed in `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §15.4 including new `0012` migration), couples API autoscaling with background workers unless lease fencing handles N replicas cleanly, and invalidates multi-service `.railway/` + `RUNBOOK.md` docs until updated.
6. **Implications (Technical / Security / Operational / Migration / Compatibility):** Impacts connection pool budgeting (`15 + 5 + 4 <= max_connections`), `0012_worker_lease_fencing.sql` (if Option B), `.railway/railway.ts` / `.railway/railway.template.ts`, Prometheus targets, `verify-production-cutover.sh`, and Ktor rollback parity (`BL-12`).
7. **Dependencies & Prerequisite Decisions:** `UD-05` (whether `0012` additive SQLx migration is allowed under Option B), `BL-10` remediation design, `P9-B-16`/`P9-B-17`/`P9-B-18`.
8. **What Cannot Proceed Until Decided:** Final `M7` worker supervision/shutdown acceptance (`M7-10`, `M7-11`), `M10-03`/`M10-04`/`M10-06`/`M10-10` Railway & observability configuration, and `M11` staging deployment (`M11-03`).
9. **Exact Question Requiring Owner Approval:** Should PIZZORA deploy and operate **two separate Rust services** (`pizzora-api` + `pizzora-workers`, fixing `BL-10` supervision) or consolidate into **one unified `pizzora-api` binary** with embedded `WorkerSupervisor` and `0012_worker_lease_fencing.sql` per `D9-05`/`D9-07`?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: keep two separate services `pizzora-api` `:8080` and `pizzora-workers` `:8081` preserving Railway/Compose/Dockerfile topology; implement panic-restart supervision & configurable concurrency `BL-10`, configure worker health/ports, secure `/metrics` on both `BL-11`, and reconcile historical `D9-05`/`D9-07`. Remediation remains `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

### 2.4 `OD-15` (`B-06`) — Auth Email Architecture (Inline Sync SMTP vs Encrypted Outbox & DLQ/Retention Policy)

1. **Exact Decision ID & Existing Description:** **`OD-15` (`B-06`)** — Choose between restoring Ktor-compatible synchronous inline SMTP inside HTTP auth handlers (`register`, `resend-verification`, `forgot-password`) vs ratifying Rust's AES-256-GCM encrypted `EMAIL_DELIVERY_REQUESTED` outbox + async at-least-once `pizzora-workers` SMTP dispatch, along with `DEAD_LETTER` / `sealed_envelope` retention and purge rules (`WORKER_OUTBOX_RETENTION_DAYS`).
2. **Why the Decision Matters:**
   - External behavior differs: Ktor blocks the HTTP request on SMTP success/failure (`201`/`200` vs `5xx`), whereas Rust `pizzora-auth` enqueues `EMAIL_DELIVERY_REQUESTED` encrypted with AES-256-GCM (`OutboxEmailCrypto`, `OUTBOX_EMAIL_KEYS`) and returns `201` / `202 Accepted` asynchronously.
   - `BL-09` (`B-05`): Ktor `WorkerMain` ignores `EMAIL_DELIVERY_REQUESTED`, so mixed/rollback worker operation drops or corrupts Rust-authored emails.
   - `P9-B-20`: Current `expiry_sweep.rs:43-46, 258-271` & `outbox.rs:326-345` purge `DEAD_LETTER` rows and scrub `sealed_envelope` on a schedule without an export gate.
3. **Current Evidence & Source Documents:**
   - Ktor: `backend/src/main/kotlin/com/pizzora/backend/auth/AuthService.kt:97, 178, 502`, `EmailDeliveryProvider.kt:15-79`.
   - Rust: `pizzora-auth/src/{service.rs, outbox_crypto.rs}`, `pizzora-workers/src/{email_dispatch.rs, expiry_sweep.rs}`, `pizzora-db/src/outbox.rs:326-345`, `infra/RUNBOOK.md` §8.3, §10.2.
   - Register/architecture docs: `docs/RUST_PORT_BASELINE.md` §6.1 & §9, `docs/RUST_PORT_ARCHITECTURE.md` §5.4 & §7.4, `docs/RUST_PORT_API_CONTRACTS.md` §7.2, `docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md`, `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §11.4 (`P9-B-20`).
4. **Available Documented Options:**
   - **Option A — Ratify Rust Encrypted Async Outbox + Worker SMTP + Explicit DLQ/Retention Policy:** Keep AES-256-GCM `EMAIL_DELIVERY_REQUESTED` (`201`/`202` HTTP semantics), accept at-least-once delivery (`Message-ID: <outbox-{id}@{domain}>`), require `PIZZORA_ENV=production` fail-fast SMTP config validation (`P9-AR-16`), enforce zero Ktor/Rust worker coexistence (`BL-09`), and define whether `DEAD_LETTER` rows are exported/retained indefinitely vs purged after `WORKER_OUTBOX_RETENTION_DAYS`.
   - **Option B — Restore Synchronous Inline SMTP Parity with Ktor:** Remove `EMAIL_DELIVERY_REQUESTED` outbox queuing from auth HTTP routes and perform synchronous SMTP delivery in `pizzora-api` request handlers (matching Ktor timing/failure behavior).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Matches existing Rust `pizzora-auth`/`pizzora-workers` code and `RUNBOOK.md` §8.3; decouples API response latency/uptime from SMTP relay hiccups; supports automatic retries and key-ring rotation (`OUTBOX_EMAIL_KEYS`).
   - *Option A Disadvantages:* Changes HTTP failure semantics (SMTP failures move to worker DLQ rather than synchronous `500`/`502` on register/forgot-password); requires `OUTBOX_EMAIL_KEYS` secret management; creates `BL-09` rollback quarantine obligation (`EMAIL_DELIVERY_REQUESTED` incompatible with Ktor `WorkerMain`); requires owner decision on `DEAD_LETTER` retention/export before `expiry_sweep.rs` runs.
   - *Option B Advantages:* 100% HTTP behavioral parity with Ktor (`RUST_PORT_ARCHITECTURE.md` §5.4 "compatibility mode"); eliminates `EMAIL_DELIVERY_REQUESTED` rollback hazard (`BL-09`) and `OUTBOX_EMAIL_KEYS` management on auth routes.
   - *Option B Disadvantages:* Requires modifying `pizzora-auth`/`pizzora-api` & `pizzora-workers` to drop async email dispatch; couples HTTP thread/request latency to external SMTP timeouts and loses automatic DB-backed retry on transient SMTP outages.
6. **Implications (Technical / Security / Operational / Migration / Compatibility):** Governs `M4` auth verification tests (`M4-10`, `M4-11`, `M4-14`), `M7-03`/`M7-07` worker email & expiry sweep behavior, `BL-09` Ktor rollback outbox handling, `P9-B-12` fail-fast SMTP config, and `P9-B-20` `DEAD_LETTER` / `sealed_envelope` audit preservation.
7. **Dependencies & Prerequisite Decisions:** `AD-02` (`APPROVED`), `OD-ARCH-01` (worker hosting topology if Option A), `UD-13` (rollback & outbox/PII data retention).
8. **What Cannot Proceed Until Decided:** Final auth delivery & response semantics in `M4-10`/`M4-11`/`M4-14`, `M7-03`/`M7-07` email dispatch and purge policy acceptance, and rollback email-row quarantine procedures (`M10-12`).
9. **Exact Question Requiring Owner Approval:** Do you approve ratifying Rust's **AES-GCM encrypted async outbox + `pizzora-workers` SMTP** (with fail-fast SMTP config, zero Ktor-worker coexistence, and explicit `DEAD_LETTER` export/retention threshold), or require restoring **synchronous inline SMTP** matching Ktor `AuthService.kt`?
10. **Decision Status:** **`APPROVED`** *(Option A + **Export-and-Retain DLQ Policy** selected `2026-12-08` by Project Owner: keep AES-GCM encrypted async outbox `EMAIL_DELIVERY_REQUESTED` + worker SMTP with key rotation, fail-fast SMTP config, zero Ktor/Rust worker coexistence `BL-09`, checksum-verified export before any `DEAD_LETTER` purge, and `expiry_sweep.rs` fix so DLQ rows are never silently deleted. Remediation remains `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

## 3. Product and Domain Behavior Decisions

> **Evidence Note (`BL-02` Transparency):** `docs/RUST_PORT_M1_REPORT.md` cited by `RUST_PORT_ARCHITECTURE.md` is **absent from the repository**. Granular definitions for **`UD-01`**, **`UD-02`**, **`UD-03`**, and **`UD-04`** below are reconstructed strictly from verified references in `docs/RUST_PORT_M3_REPORT.md` (§2, §3, §7, §9, §10), `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` (§2, §4–§6), `docs/PHASE9_SCOPE_DECISION.md` (§7.3), `docs/RUST_BACKEND_PORT_ROADMAP.html`, and `PROGRESS.md`. Any unrecorded prior M1 sub-questions not present on disk are **`UNAVAILABLE IN REPO`**.

### 3.1 `UD-01` — Unified Pizza Builder Lineage & Schema Policy

1. **Exact Decision ID & Existing Description:** **`UD-01`** ("unified builder" — `RUST_PORT_M3_REPORT.md:59`, grouped in `/PROGRESS.md` §F under `UD-01..UD-04`) — Permanently confirm freezing the accepted `ui-ux-changes` Phase 8 modifier/builder design (`U8-01`..`U8-06`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`, `PIZZORA_FEATURE_*`, routes on `/catalog/menu`, `/cart`, `/pricing/quote`) rather than importing the unmerged nightly builder lineage (`0004_custom_pizza_builder.sql`, `pizza_builder.rs`, `/api/v1/pizza-builder/quote`).
2. **Why the Decision Matters:** Prevents re-opening already-pinned M3 core parity or importing conflicting nightly builder entities/endpoints (`RUST_PORT_ARCHITECTURE.md` §5.1).
3. **Current Evidence & Source Documents:** `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §2 & §6, `docs/RUST_PORT_M3_REPORT.md` §2 & §9–§10 (pinned by `pizzora_m3_core_parity.json` & `pizzora_phase8_modifier_vectors.json`), `docs/RUST_PORT_ARCHITECTURE.md` §5.1 & §15. Nightly `0004_custom_pizza_builder.sql` and `pizza_builder.rs` do not exist on disk. *(Any finer sub-question text from absent `RUST_PORT_M1_REPORT.md` is **`UNAVAILABLE IN REPO`**.)*
4. **Available Documented Options:**
   - **Option A — Permanently Freeze `ui-ux-changes` Phase 8 Builder (`U8-01`..`U8-06`):** Confirm implemented Kotlin/Rust Phase 8 builder model as final; nightly builder remains permanently excluded.
   - **Option B — Adopt Alternative / Nightly Builder Model:** Supply a written specification/amendment replacing the accepted Phase 8 schema and pricing engine (reopens `M2`, `M3`, `M5`, `M9`, and Android UI).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Zero rework; preserves existing Ktor, Rust (`pizzora-core`/`pizzora-uniffi`/`pizzora-api`), Android `PizzaBuilderScreen`, and golden vectors (`pizzora_phase8_modifier_vectors.json`, `pizzora_m3_core_parity.json`).
   - *Option A Disadvantages:* Leaves `U8-03` optional-only cheese/sauce rules (no `is_required` column in Phase 8) fixed until a future post-migration phase.
   - *Option B Advantages:* Only beneficial if the business rejects the shipping Phase 8 UX/data model.
   - *Option B Disadvantages:* High cost — breaks all current backend, Rust, UniFFI, DB, and Android Phase 8 contracts; nightly source does not even exist in this workspace.
6. **Implications:** Locks `pizzora-core` M3 parity rules (`M3-01`), `PIZZORA_FEATURE_*` catalog behavior (`M5-01`), and Android `PizzaBuilderScreen` (`M9-08`).
7. **Dependencies & Prerequisite Decisions:** Coupled directly with `UD-05` (`0004`–`0011` schema) and `AD-07`.
8. **What Cannot Proceed Until Decided:** Formal closure of M3 review (`M3` lock) and M5 catalog/builder contract freeze (`M5-01`, `M5-04`).
9. **Exact Question Requiring Owner Approval:** Do you permanently ratify the implemented `ui-ux-changes` Phase 8 pizza builder & modifier model (`U8-01`..`U8-06`) as final for the Rust migration and keep the unmerged nightly builder lineage permanently out of scope?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: permanently freeze implemented `ui-ux-changes` Phase 8 pizza builder & modifier rules — cheeses, sauces, standard toppings, half-and-half configs, optional-only cheese/sauce, nightly builder out of scope, and Rust core/Kotlin/UniFFI/golden parity preserved. Runtime `M3` suite remains `NOT_EXECUTED`.)*

---

### 3.2 `UD-02` — Half-and-Half Precedence & Rust Exact-Config Strictness (`BL-08` / `B-20`)

1. **Exact Decision ID & Existing Description:** **`UD-02`** ("half-and-half precedence" — `RUST_PORT_M3_REPORT.md:12, 59`; `RUST_BACKEND_PORT_ROADMAP.html:1024, 1041`) — Confirm the implemented Phase 8 half-and-half pricing/validation precedence (`U8-04`: `ROUND_HALF_UP((left_base + right_base)/2) + half_and_half_surcharge_paise + cheese + sauce + standard_toppings`, `10` per half / `15` distinct / zero overlap, linear fallback if config unavailable) **and** resolve `BL-08` (`B-20`): Rust `pizzora-api/src/services/cart.rs` enforcing `ensure_half_and_half_config_matches` (`HALF_AND_HALF_TOPPING_MISMATCH`) + `is_active = TRUE` lookup filter vs Ktor `CartService` behavior.
2. **Why the Decision Matters:** `pizzora-core` and Ktor `CartService` agree on pricing/limits, **but** Rust `pizzora-api` `PUT /api/v1/cart` (`R-058`) adds two extra hard-write rejections (`BL-08`) not present in Ktor `CartService` (`RUST_PORT_M3_REPORT.md` §7). Left unresolved, Ktor and Rust reject/accept different half-and-half `PUT /cart` requests.
3. **Current Evidence & Source Documents:** `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §5.2–§5.3, `docs/RUST_PORT_M3_REPORT.md` §2, §3 (`D-2`, `D-3`, `D-9`), §7 (`B-20`), `docs/RUST_PORT_API_CONTRACTS.md` (`R-058`), `docs/RUST_PORT_ERROR_CONTRACTS.md` (`ERR-09`, `BL-08`).
4. **Available Documented Options:**
   - **Option A — Full Ktor Parity (Freeze `U8-04` Rules & Remove Rust-Only `BL-08` Extra Rejections):** Keep implemented M3 `pizzora-core` half-and-half math/validation, remove Rust's extra `ensure_half_and_half_config_matches` check, and align `load_extended_catalog_ref_lookup` inactive row error codes (`*_UNAVAILABLE` vs `*_NOT_IN_PRODUCT`) to Ktor `CartService.kt` (`M5-02`/`M5-03`).
   - **Option B — Enforce Rust Strict Exact-Config Check (`ensure_half_and_half_config_matches`):** Preserve half-and-half formula (`U8-04`) **and** promote Rust's exact-config check (`HALF_AND_HALF_TOPPING_MISMATCH`) as binding behavior (requires updating Kotlin parity/golden expectations or documenting intentional behavior change from Ktor).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Satisfies `AD-07` / `RUST_PORT_ARCHITECTURE.md` §1 rule ("existing Ktor behavior wins"); eliminates `BL-08` divergence so Android/Ktor/Rust agree identically on `PUT /cart`.
   - *Option A Disadvantages:* Allows a caller holding a valid `half_and_half_config_id` to customize any subset of allowed product toppings rather than strictly matching config arrays.
   - *Option B Advantages:* Locks `left_topping_ids` / `right_topping_ids` strictly to the owner-configured preset `half_and_half_configs` row.
   - *Option B Disadvantages:* Diverges from existing Ktor `CartService` and rejects valid user customizations if Android lets users pick halves dynamically under a config ID.
6. **Implications:** Directly affects `PUT /api/v1/cart` (`R-058`), `POST /api/v1/cart/validate` (`R-059`), `BL-08` remediation in `M5-02`/`M5-03`, and Android `PizzaBuilderScreen` / `CartViewModel` (`M9-07`/`M9-08`).
7. **Dependencies & Prerequisite Decisions:** `UD-01` (Phase 8 freeze), `AD-07` (preserve Ktor parity baseline).
8. **What Cannot Proceed Until Decided:** Closing `BL-08` (`M5-02`/`M5-03`) and certifying `PUT /api/v1/cart` parity (`M5-08`/`M5-09`).
9. **Exact Question Requiring Owner Approval:** Do you confirm the pinned Phase 8 half-and-half pricing/limit rules (`U8-04`) and should Rust `pizzora-api` match Ktor `CartService` (removing Rust-only `ensure_half_and_half_config_matches` and aligning inactive lookup codes per Option A), or enforce strict exact-config matching (Option B)?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: preserve full Ktor `CartService` parity, remove Rust-only exact half-and-half config restriction `BL-08`, preserve Ktor unavailable-modifier behavior, and do not introduce stricter Rust-only business rules. `BL-08` removal in `pizzora-api` remains `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

### 3.3 `UD-03` — Inventory & Recipe Depletion Policy (Deferred Modifier Demand & Recipe Parity)

1. **Exact Decision ID & Existing Description:** **`UD-03`** (Inventory/recipe workstream — `RUST_PORT_M3_REPORT.md:145`; `RUST_BACKEND_PORT_ROADMAP.html:1024`; `PHASE9_SCOPE_DECISION.md` §7.3 & `P9-B-29`) — Decide the cutover scope for inventory and relational recipes: keep existing **variant + crust + extra-topping** recipe depletion (`computeRequiredIngredientsForItems`) untouched for parity cutover (`D9-13`) vs expanding recipes to cover Phase 8 modifiers (`cheeses`, `sauces`, `standard_toppings`, `half_and_half`, plus duplicate-recipe error vs merge semantics in `ERR-07` and `DTO-01` `MANUAL_ADJUST` default).
2. **Why the Decision Matters:** Both Ktor (`RecipeService.kt`) and Rust (`services/recipes.rs`) currently deplete inventory only for `variant_recipes`, `crust_recipes`, and `topping_recipes`, **excluding** Phase 8 `cheeses`, `sauces`, `standard_toppings`, and `half_and_half` toppings (`B9-E`), and diverge on `DUPLICATE_RECIPE_INGREDIENT` vs quantity merge + error codes (`ERR-07`) and `AdjustInventoryRequest.reason` default (`DTO-01`/`BL-06`).
3. **Current Evidence & Source Documents:**
   - `docs/RUST_PORT_M3_REPORT.md` §9 (`computeRequiredIngredientsForItems` audited out of M3 scope on `UD-03` workstream).
   - `docs/PHASE9_SCOPE_DECISION.md` §7.3 (`B9-C`..`B9-F`, §11.2 `S6`/`S7`), `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §3 (`D9-13`) & §28.1 (`P9-B-29`).
   - `docs/RUST_PORT_DTO_CONTRACTS.md` (`DTO-01`, `DTO-03`), `docs/RUST_PORT_ERROR_CONTRACTS.md` (`ERR-05`, `ERR-07`).
   - *(Note: Exact initial problem text of `UD-03` in missing `RUST_PORT_M1_REPORT.md` is **`UNAVAILABLE IN REPO`** beyond these verified citations.)*
4. **Available Documented Options:**
   - **Option A — Cutover Scope Only (Preserve Core Variant/Crust/Topping Depletion + Fix Rust/Ktor Wire Parity `DTO-01`/`DTO-03`/`ERR-05`/`ERR-07`):** Exclude Phase 8 modifier recipe expansion (`D9-13` / `B9-E`) until after Rust cutover; fix Rust `AdjustInventoryRequest.reason` default (`MANUAL_ADJUST`), `CreateIngredientRequest` defaults, `INSUFFICIENT_INVENTORY` `details`, and duplicate/404 recipe parity with Ktor; add Rust oversell/deadlock concurrency tests (`S7`).
   - **Option B — Expand Scope Pre-Cutover to Full Phase 8 Modifier Recipe Depletion (`S6` / `B9-E`):** Design and add new SQLx `0012+` tables (`cheese_recipes`, `sauce_recipes`, `standard_topping_recipes`), update Kotlin/Rust checkout depletion and Android owner recipe UI before cutover.
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Zero new tables (`51`-table contract intact), aligns with `D9-13` ("no new inventory feature scope"), preserves Ktor rollback compatibility, and isolates cutover risk (`M8-11` closes parity only).
   - *Option A Disadvantages:* Orders using Phase 8 cheeses/sauces/standard toppings/half-and-half modifiers do not auto-deplete ingredients for those modifier components until a post-cutover enhancement.
   - *Option B Advantages:* Accurate stock depletion across all Phase 8 customizable pizza modifiers at cutover.
   - *Option B Disadvantages:* Adds net-new schema (`0012+`), backend feature development, Android Owner UI changes, and additional Ktor/rollback complexity before migration completes.
6. **Implications:** Determines `M2-04` closure, `M5-07` checkout stock-depletion logic, `M8-11` parity target, `DTO-01`/`DTO-03`/`ERR-05`/`ERR-07` fixes, and whether new `0012+` recipe tables are needed before cutover.
7. **Dependencies & Prerequisite Decisions:** `UD-05` (`0001`–`0011` schema baseline), `AD-07` (parity vs new feature scope).
8. **What Cannot Proceed Until Decided:** `M2-04`, `M8-11` (*Inventory and recipe responsibility mapping*) final parity criteria, and closing `P9-B-29` / `ERR-07`.
9. **Exact Question Requiring Owner Approval:** For the Rust migration, should inventory & recipe depletion remain **scoped to existing variant/crust/topping parity** (`Option A`, fixing `DTO-01`/`DTO-03`/`ERR-05`/`ERR-07` and porting concurrency tests), or expand **pre-cutover to cover Phase 8 cheese/sauce/standard-topping/half-and-half recipes** (`Option B`, new SQLx `0012+` feature)?
10. **Decision Status:** **`APPROVED`** *(Option A + **Ktor-compatible `400 DUPLICATE_RECIPE_INGREDIENT` rejection (`ERR-07`)** selected `2026-12-08` by Project Owner: cutover parity only, zero new pre-cutover modifier-recipe depletion tables, preserve `51`-table contract, fix DTO/error mismatches, and add Rust oversell/deadlock verification in `M8-11`. Fixes remain `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

### 3.4 `UD-04` — Standard Topping Entitlements & Zero-Credit Removal Policy

1. **Exact Decision ID & Existing Description:** **`UD-04`** ("topping entitlements" — `RUST_PORT_M3_REPORT.md:12, 59`; `RUST_BACKEND_PORT_ROADMAP.html:1041`) — Confirm permanently freezing `U8-01`, `U8-02`, and `U8-06`: `product_variants.price_paise` includes all `is_default = TRUE` standard toppings; keeping or removing a default topping adds `+0` (zero credit, never negative); selecting a non-default standard topping adds `extra_price_paise`; and `product_toppings` is the sole authority for valid extra/half toppings.
2. **Why the Decision Matters:** Any change to entitlement credits (e.g., discounting removed defaults or 1-for-1 free topping swaps) invalidates `U-08`..`U-11` in `tools/golden-vectors/pizzora_phase8_modifier_vectors.json`, `pizzora_m3_core_parity.json`, `pizzora-core` pricing arithmetic, and Android `PizzaBuilderScreen` UI display.
3. **Current Evidence & Source Documents:** `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §2 (`U8-01`, `U8-02`, `U8-06`), §2.1, §8 (`U-08`..`U-11`); `docs/RUST_PORT_M3_REPORT.md` §2, §3 (`D-4`), §4, §10. *(Any older pre-M3 draft notes in absent `RUST_PORT_M1_REPORT.md` are **`UNAVAILABLE IN REPO`**.)*
4. **Available Documented Options:**
   - **Option A — Freeze Implemented `U8-01` / `U8-02` / `U8-06` Behavior:** Keep zero-credit/zero-charge default removal, paid non-default standard extras, and `product_toppings` join authority exactly as implemented in both Ktor and Rust M3 parity suites.
   - **Option B — Introduce Removal Credits / Topping Swaps:** Supply a new pricing specification overriding `U8-01`/`U8-06` and regenerate both Kotlin and Rust pricing engines + golden vectors.
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* 100% parity already implemented and vector-pinned across Kotlin, Rust `pizzora-core`, and Android.
   - *Option A Disadvantages:* Customers removing default toppings receive no discount or free substitution credit.
   - *Option B Advantages:* Enables promotional "swap a default topping for free" business rules.
   - *Option B Disadvantages:* Breaks `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`, both golden corpora, Ktor/Rust engines, and Android UI.
6. **Implications:** Locks `pizzora-core::pricing` (`M3-02`, `M3-07`) and quote/checkout calculations (`M5-04`, `M5-07`).
7. **Dependencies & Prerequisite Decisions:** `UD-01` (Phase 8 builder model).
8. **What Cannot Proceed Until Decided:** Formal closure of `M3` parity lock (`M3-07`) and final `M5` pricing acceptance.
9. **Exact Question Requiring Owner Approval:** Do you confirm permanently retaining the implemented Phase 8 topping entitlement rules (`U8-01`/`U8-02`/`U8-06` — zero credit/charge for removed defaults, `product_toppings` subset authority) for the Rust migration?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: preserve implemented `U8-01`, `U8-02`, and `U8-06` rules — standard-topping pricing, zero-credit removal behavior, no alternative credit/swap pricing without a separate written amendment, and full Ktor/Rust/Android/golden parity. Runtime `M3` suite remains `NOT_EXECUTED`.)*

---

### 3.5 `UD-07` (`B-12`) — Android Room `v3` Baseline vs Room `v4` Schema Migration

1. **Exact Decision ID & Existing Description:** **`UD-07` (`B-12`)** — Decide whether Android keeps committed Room SQLite `v3` (`PizzoraDatabase.kt`, `app/schemas/.../{2.json, 3.json}`, where Phase 8 modifier builder & reorder cart mutations run online-first) or requires a Room `v4` upgrade (`MIGRATION_3_4` + exported `4.json`) for offline Phase 8 modifier persistence (and/or durable client payment/refund keys if paired with `UD-11`).
2. **Why the Decision Matters:** `PizzoraDatabase` (`v3`) `CartItemEntity` stores core `product_id`, `variant_id`, `crust_id`, `unit_price_paise`, and `cart_item_toppings`, but omits `cheese_id`, `sauce_id`, `standard_topping_ids`, and `half_and_half_*` columns. Note also an evidence discrepancy on disk: `RUST_PORT_ARCHITECTURE.md` §10 and `ROADMAP.html` (`B-12`) mention an untracked `4.json`, whereas direct disk verification (`RUST_PORT_BASELINE.md` §8.1 & `RUST_PORT_ANDROID_INTEGRATION.md` §7.1) confirms **no `4.json` exists in this workspace** — only `2.json` and `3.json` are present.
3. **Current Evidence & Source Documents:** `app/src/main/java/com/example/core/database/{PizzoraDatabase.kt, Entities.kt, Daos.kt}`, `app/schemas/com.example.core.database.PizzoraDatabase/{2.json, 3.json}`, `docs/RUST_PORT_BASELINE.md` §8.1, `docs/RUST_PORT_ANDROID_INTEGRATION.md` §7.1–§7.2, `docs/RUST_PORT_ARCHITECTURE.md` §10.
4. **Available Documented Options:**
   - **Option A — Keep Committed Room `v3` Baseline (Online-First Phase 8 Cart):** Retain `version = 3` and `2.json`/`3.json` unchanged; Phase 8 modifier cart additions/edits/reorders continue executing online via `PUT /api/v1/cart` while standard items & catalog snapshots (`cached_menu_snapshot`, `cached_products`) remain Room-cached.
   - **Option B — Upgrade Android to Room `v4` (`MIGRATION_3_4` + `4.json`):** Author non-destructive `MIGRATION_3_4`, add modifier columns/tables (and durable idempotency table if `UD-11` selects Room storage), commit `4.json`, and prove `v2 -> v3 -> v4` migration instrumentation tests.
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Zero Android DB migration risk for existing installed APKs (`UpdateSystem` compatibility); requires zero Room DDL changes during cutover (`M9-06` focuses strictly on existing `v3` integrity & session isolation).
   - *Option A Disadvantages:* Offline cart editing remains unavailable for Phase 8 customized pizzas (requires connectivity to `PUT /api/v1/cart`); if `UD-11` selects durable retry/refund keys, `DataStore` (or `v4`) must host them.
   - *Option B Advantages:* Full offline persistence parity for Phase 8 customized cart lines (and cohesive home for durable `UD-11` client intent keys).
   - *Option B Disadvantages:* Adds Android schema migration complexity, requires new instrumentation migration tests (`M9-06`/`M9-16`), and delays `M9` APK readiness.
6. **Implications:** Impacts `app/build.gradle.kts` / `PizzoraDatabase.kt` schema exports, `CartRepository.kt` / `CartViewModel.kt`, `M9-06`/`M9-07`/`M9-16`, and OTA APK upgrade safety (`update/*`).
7. **Dependencies & Prerequisite Decisions:** Interacts directly with `UD-11` (where durable Android retry/refund keys live if approved: Room `v4` table vs Jetpack `DataStore`).
8. **What Cannot Proceed Until Decided:** Final `M9-06` Room persistence & `M9-07` offline cart verification acceptance criteria.
9. **Exact Question Requiring Owner Approval:** Should Android retain **committed Room `v3`** (keeping Phase 8 custom pizza cart edits online-first) for the Rust migration, or authorize a **Room `v4` schema upgrade (`MIGRATION_3_4` + `4.json`)** in `M9`?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: retain Room `v3` and online-first Phase 8 cart model, no Room `v4` migration in this scope, no offline modifier-line persistence, and `M9-06` verifies `v3` behavior and session isolation. `M9-06` verification remains `NOT_EXECUTED`.)*

---

## 4. Payment and Idempotency Decisions

### 4.1 `B-09` — Payment Recovery & Gateway Crash-Window Policy

1. **Exact Decision ID & Existing Description:** **`B-09`** (`RUST_PORT_BASELINE.md` §10 & §13.1; `ROADMAP.html:1242`) — Define authoritative recovery policy for the Razorpay external gateway order creation crash/timeout window (creating a gateway order outside a PostgreSQL transaction lock vs persisting `gateway_order_id`, and handling stuck/orphaned `INITIATING` payment attempts).
2. **Why the Decision Matters:** In both backends, external Razorpay HTTPS calls cannot run inside a holding PostgreSQL `TX`; if a process crashes, times out, or restarts between Razorpay returning `order_...` and the DB commit saving `gateway_order_id` on `payment_attempts`, local state stays `INITIATING` while an active Razorpay order exists externally. Without an explicit owner-approved orphan/reconciliation rule, automatic retries or reconciler sweeps could create duplicate Razorpay orders or leave customers stuck unable to pay.
3. **Current Evidence & Source Documents:**
   - `docs/RUST_PORT_BASELINE.md` §10 (`pizzora-payments`), `docs/RUST_PORT_ARCHITECTURE.md` §8, `docs/RUST_PORT_ANDROID_INTEGRATION.md` §7.3 & §8.1 (`RazorpayCheckoutLauncher.kt`), `docs/RUST_PORT_DATABASE_MIGRATION.md` §5 (Domain `10`), `PROGRESS.md` §C (`M6-08`..`M6-13`, `M7-04`, `M7-08`), `rust/crates/pizzora-payments/src/{retry_and_verify.rs, capture.rs, reconcile.rs}`.
   - *(Note: Exact threshold numbers—such as `INITIATING` expiry grace window beyond default payment window—are not defined in a standalone `B-09` policy doc on disk and require explicit confirmation in `M6`.)*
4. **Available Documented Options:**
   - **Option A — Outbox-Driven Async Gateway Creation + Reconciliation/Reuse Policy:** Keep transactional outbox insertion (`INITIATING` + `PAYMENT_GATEWAY_ORDER_REQUESTED`) inside `POST /checkout` & `POST /orders/{id}/payments/retry`, enforce deterministic `receipt` (`receipts.rs` / `razorpay_receipts.json`) so gateway order lookups by receipt/idempotency detect or reuse pre-created Razorpay orders, and configure `RazorpayReconciliationWorker` + `ExpirySweepWorker` to deterministically fail/reconcile stale `INITIATING` attempts after a bounded grace timeout before allowing safe retry (`M6-08`/`M6-11`/`M6-13`).
   - **Option B — Manual / Fail-Closed Freeze on Ambiguous Gateway State:** Refuse automatic retry/creation on any order with an unresolved `INITIATING` gateway attempt beyond timeout until `RazorpayReconciliationWorker` or manual operator reconciliation resolves it against Razorpay API.
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Minimizes orphaned Razorpay orders, prevents customer checkout deadlock on transient worker crash, and fits `pizzora-workers` (`dispatcher.rs`, `reconciler.rs`, `expiry_sweep.rs`) + `pg18_retry_idempotency` / `pg18_capture_webhook_reconciliation` architecture.
   - *Option A Disadvantages:* Requires proving deterministic receipt-lookup/reconcile behavior in `M6` & `M11-07` Razorpay sandbox failure-injection drills.
   - *Option B Advantages:* Maximum conservatism against double-creating Razorpay orders.
   - *Option B Disadvantages:* Degrades customer UX if worker outage leaves an attempt stuck in `INITIATING` until manual/slow background reconciliation runs.
6. **Implications:** Direct dependency for `pizzora-payments` retry/reconcile state guards (`M6-08`, `M6-09`, `M6-11`, `M6-13`), `M7-04`/`M7-08` workers, Android `GET /orders/{id}/payment` polling timeout handling, and `P9-B-31` gateway-duplicate prevention.
7. **Dependencies & Prerequisite Decisions:** Strongly coupled to **`UD-11`** (durable client retry/refund keys) and **`OD-ARCH-01`** / **`M6-06`/`BL-07`** (capture mismatch audit parity).
8. **What Cannot Proceed Until Decided:** Final `M6-08`, `M6-09`, `M6-11`, `M6-13` failure-recovery acceptance and `M11-07` Razorpay sandbox fault-injection sign-off.
9. **Exact Question Requiring Owner Approval:** What orphan/crash-window recovery policy must `pizzora-payments` and `pizzora-workers` enforce when Razorpay order creation succeeds or times out outside a DB transaction (`Option A` deterministic receipt reconciliation + timed auto-fail/reuse vs `Option B` fail-closed freeze until reconciliation completes)?
10. **Decision Status:** **`CONDITIONALLY_APPROVED`** *(Option A selected `2026-12-08` by Project Owner with **Gateway Capability Verification Required**: use async outbox + deterministic receipt reconciliation via `RazorpayReconciliationWorker`/`ExpirySweepWorker`, reconcile existing gateway orders before creating another, and expire/fail stuck `INITIATING` attempts after a bounded grace period — **conditioned on verifying Razorpay's actual API capabilities for deterministic receipt lookup and idempotent order creation before relying on them; fail closed and document limitations if unverified**. Implementation & verification remain `NOT_STARTED`/`NOT_EXECUTED`.)*

---

### 4.2 `UD-10` — Pricing Quote Identity, Snapshot Semantics & Lifecycle

1. **Exact Decision ID & Existing Description:** **`UD-10`** (`RUST_PORT_API_CONTRACTS.md` `R-061`, §9; `RUST_PORT_BASELINE.md` §13.2; `ROADMAP.html:1079`) — Decide whether `POST /api/v1/pricing/quote` remains a **stateless preview** (with `POST /api/v1/checkout` re-pricing authoritatively from live DB state) or introduces a **persisted/versioned quote identity (`quote_id` + `expires_at` / price-lock or stale-quote rejection)** validated at checkout.
2. **Why the Decision Matters:** Currently `PricingQuoteResponse` (`R-061`) returns `PricingBreakdownDto` + `is_available` without a `quote_id` or `expires_at` (`docs/RUST_PORT_DTO_CONTRACTS.md` §3.5), and `POST /api/v1/checkout` (`R-062`) re-evaluates live catalog prices, zones, and coupons. If prices or coupon eligibility change between preview and tap-to-pay, stateless re-pricing charges the updated live price (or rejects via `COUPON_*` / `DELIVERY_MIN_ORDER_NOT_MET`), whereas a stateful quote token would require DTO, DB, and Android changes (`AD-04`).
3. **Current Evidence & Source Documents:**
   - `docs/RUST_PORT_API_CONTRACTS.md` (`R-061`, `R-062`), `docs/RUST_PORT_DTO_CONTRACTS.md` §3.5 (`PricingQuoteRequest`, `PricingQuoteResponse`, `CheckoutRequest`), `docs/RUST_PORT_ERROR_CONTRACTS.md` (`ERR-02`: Rust `/pricing/quote` currently omits `EMPTY_CART` and `DELIVERY_MIN_ORDER_NOT_MET`), `ROADMAP.html:1079` (`M5` blocker: `UD-10 quote identity unresolved`).
4. **Available Documented Options:**
   - **Option A — Stateless Authoritative Live Re-Pricing at Checkout (Preserve Current Ktor/Android Contract):** Keep `POST /pricing/quote` stateless (`no quote_id`), fix `ERR-02` (`EMPTY_CART`, `DELIVERY_MIN_ORDER_NOT_MET` with `details.min_order_paise`) for 100% Ktor parity, and continue authoritative server re-pricing at `POST /checkout`. *(Optionally check client-expected subtotal only if explicitly amended separately.)*
   - **Option B — Stateful Expiring `quote_id` / Stale-Quote Rejection:** Introduce server-persisted or HMAC-signed expiring quotes (`quote_id`, `expires_at`), require/accept `quote_id` in `CheckoutRequest`, and return a conflict error (`QUOTE_EXPIRED` / `PRICE_CHANGED`) if catalog/coupon/zone state drifts before checkout (`requires new SQLx migration/DTO changes + Android CheckoutViewModel updates`).
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* 100% compatible with current `shared/contracts/PricingDto.kt`, Ktor `PricingRoutes.kt`, and Android `CheckoutQuoteViewModel` (`AD-04`, `AD-07`); zero new DB tables or APK updates needed; only `ERR-02` parity fix required.
   - *Option A Disadvantages:* Does not explicitly detect silent catalog price changes between quote preview and checkout if a merchant edits a product price mid-checkout.
   - *Option B Advantages:* Explicit stale-quote guard before payment gateway initiation.
   - *Option B Disadvantages:* Breaking DTO/contract change (`AD-04`), new DB state or signing mechanism, and requires coordinated Android client + Ktor parity changes.
6. **Implications:** Affects `POST /api/v1/pricing/quote` (`R-061`), `POST /api/v1/checkout` (`R-062`), `M5-04`, `M5-07`, `M9-09`, and Ktor rollback wire compatibility (`AD-05`).
7. **Dependencies & Prerequisite Decisions:** `UD-01`..`UD-04` (pricing engine rules), `ERR-02` remediation.
8. **What Cannot Proceed Until Decided:** Final `M5-04` (`/pricing/quote`) and `M5-07` (`/checkout`) contract lock and `M9-09` Android checkout verification.
9. **Exact Question Requiring Owner Approval:** Should `POST /api/v1/pricing/quote` and `POST /api/v1/checkout` preserve **stateless preview + live authoritative server re-pricing** (`Option A`, fixing `ERR-02` parity), or adopt a **stateful/expiring `quote_id` and stale-quote rejection contract** (`Option B`)?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: stateless quote preview + authoritative live DB checkout repricing, preserving `PricingDto.kt`/Android contract, fixing `ERR-02` `EMPTY_CART` & `DELIVERY_MIN_ORDER_NOT_MET`, and prohibiting `quote_id`/expiry/stale rejection without a separate amendment. `ERR-02` fix remains `NOT_IMPLEMENTED`/`NOT_EXECUTED`.)*

---

### 4.3 `UD-11` — Durable Client Idempotency Intent Persistence & Cart Versioning

1. **Exact Decision ID & Existing Description:** **`UD-11`** (`RUST_PORT_ANDROID_INTEGRATION.md` §7.3, `RUST_PORT_API_CONTRACTS.md` `R-074`/`R-078`, `ROADMAP.html:1079`) — Decide:
   - **(Part 1 — Durable Payment/Refund Intent Keys, linked to `B-09`):** Require persisting stable per-mutation `Idempotency-Key` values in Android durable storage (`DataStore` or `Room`) across network timeouts and app process death for `checkout`, `retryOrderPayment` (`OrdersViewModel.kt:339`), and `refundOwnerOrder` (`OwnerViewModel.kt:655`), vs retaining ephemeral ViewModel/per-tap UUIDs.
   - **(Part 2 — Cart Versioning Scope):** Confirm keeping whole-cart `PUT /api/v1/cart` last-write-wins replacement (`ReplaceCartRequest`, matching Ktor) vs introducing optimistic cart versioning/ETags (`ROADMAP.html:1079` mentions `"UD-11 cart versioning unresolved"`, with no dedicated versioning spec on disk).
2. **Why the Decision Matters:** In `OrdersViewModel.kt:339` and `OwnerViewModel.kt:655`, tapping Retry or Refund generates a brand-new `UUID.randomUUID()` on every tap (`"owner-refund-${UUID.randomUUID()}"`). If an HTTP request times out after reaching the server (or app process is killed mid-call), the second tap sends a **different** `Idempotency-Key`—bypassing server idempotency replay and forcing reliance solely on domain state locks (`PAYMENT_ALREADY_SETTLED`, single-open-attempt `409`). Meanwhile, Part 2 cart versioning is referenced only by title in `ROADMAP.html:1079` and has no conflicting Ktor contract.
3. **Current Evidence & Source Documents:**
   - `app/src/main/java/com/example/checkout/CheckoutViewModel.kt:64, 423-428, 443-444` (ViewModel memory key per `currentDraftSignature`).
   - `app/src/main/java/com/example/orders/OrdersViewModel.kt:339` & `app/src/main/java/com/example/owner/OwnerViewModel.kt:655` (fresh `UUID.randomUUID()` per call).
   - `docs/RUST_PORT_ANDROID_INTEGRATION.md` §7.3; `docs/RUST_PORT_API_CONTRACTS.md` (`R-062`, `R-074`, `R-078`); `docs/RUST_PORT_BASELINE.md` §8.1 & §13.2; `docs/RUST_BACKEND_PORT_ROADMAP.html:1079`.
   - *(Note: Detailed specification of "UD-11 cart versioning" beyond that roadmap line is **`UNAVAILABLE IN REPO`**.)*
4. **Available Documented Options:**
   - **Option A — Persist Client Payment/Refund Intent Keys Durably (`DataStore` / `Room`) + Keep Current `PUT /cart` Replace Semantics:** Store deterministic `Idempotency-Key` + draft/action fingerprint per pending checkout/retry/refund locally across process death until terminal confirmation/reset, while preserving Ktor-compatible whole-cart `PUT /api/v1/cart` semantics (`no cart version breaking change`).
   - **Option B — Add Optimistic Cart Versioning Alongside Durable Intent Keys:** Add `cart_version` / `If-Match` precondition on `PUT /api/v1/cart` (requires DB/DTO/Ktor/Android contract changes) in addition to durable intent keys.
   - **Option C — Keep Ephemeral Client Keys (Defer Client-Side Durability):** Retain existing ViewModel/per-tap UUID generation (`no Android persistence changes`), explicitly accepting timeout/process-death key regeneration and relying strictly on server transaction/state-machine `409` guards.
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Eliminates client timeout/process-death `Idempotency-Key` drift on money flows (`checkout`, `retry`, `refund`) without breaking Ktor/Android cart wire parity (`AD-04`, `AD-07`).
   - *Option A Disadvantages:* Does not prevent silent last-write-wins overwrites if one user edits the cart concurrently from two devices.
   - *Option B Advantages:* Protects multi-device concurrent cart edits alongside durable payment keys.
   - *Option B Disadvantages:* Introduces breaking API/DTO/DB/Android changes with no existing specification in the repo.
   - *Option C Advantages:* Zero Android ViewModel/storage changes required in `M9`.
   - *Option C Disadvantages:* Leaves known `B-09 / UD-11` client idempotency gap open across network timeouts and Android process death.
6. **Implications:** Governs Android `CheckoutViewModel`, `OrdersViewModel`, `OwnerViewModel`, `PizzoraDatabase`/`DataStore` (`UD-07` interaction), `M6-08`/`M6-09`/`M6-10`, and `M9-07`/`M9-10`.
7. **Dependencies & Prerequisite Decisions:** `UD-07` (whether Android storage uses Room `v4` vs `DataStore`), `B-09` (payment crash recovery).
8. **What Cannot Proceed Until Decided:** Closing `M5-02` cart parity assumptions, `M6-09` client-server idempotency certification, and `M9-10` Razorpay Android verification.
9. **Exact Question Requiring Owner Approval:** Should Android persist durable checkout/retry/refund `Idempotency-Key` intents across process death (`Option A`/`B`) or leave them ephemeral (`Option C`), and should `PUT /api/v1/cart` preserve Ktor last-write-wins replacement (`Option A`) or add optimistic cart versioning (`Option B`)?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: persist durable checkout/payment/refund idempotency keys across app process death & retries — **preferring encrypted `DataStore` if security/persistence/recovery requirements pass, using existing Room only as fallback without upgrading Room solely for this** — preserve `PUT /cart` whole-cart replacement, and do not add `If-Match`/optimistic cart versioning without a separate API contract decision. Implementation & verification remain `NOT_STARTED`/`NOT_EXECUTED`.)*

---

## 5. Production Migration and Cutover Decisions

> **Hard Gate Note:** Neither **`B-17`** nor **`UD-13`** can authorize staging provisioning, production cutover, or Ktor retirement on `M1` paperwork alone. Production cutover (`M12-01`) and Ktor retirement (`M12-11`) are strictly **blocked behind completed `M2`–`M11` verification gates** (`AD-05`).

### 5.1 `B-17` — Production Migration & Cutover Gate Requirements

1. **Exact Decision ID & Existing Description:** **`B-17`** (`ROADMAP.html:1250`, `/PROGRESS.md` §F, `infra/RUNBOOK.md` §12.1) — Define and enforce mandatory production cutover & rollback readiness gates (`G-01`..`G-12` / Runbook §12.1 six gates) so staging success never auto-promotes to production and Ktor retirement remains separated from cutover.
2. **Why the Decision Matters:** Without formal sign-off binding every pre-cutover requirement, critical gaps (`BL-11` public `/metrics` & `CORS Any` & auto-bootstrap; `BL-12` missing Ktor worker in `.railway/railway.ktor-rollback.ts`, broken `verify-production-cutover.sh`, stale `RUNBOOK.md` §12.2; missing `@sha256:` image pinning & V4+-capable backup/restore drill) could compromise live `bubbly-peace` production traffic or leave rollback non-functional.
3. **Current Evidence & Source Documents:**
   - `infra/RUNBOOK.md` §12 (`L240-319`), `.railway/railway.ts`, `.railway/railway.ktor-rollback.ts`, `infra/scripts/{verify-production-cutover.sh, backup-postgres.sh, restore-postgres.sh, verify-backup-restore.sh}`.
   - `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §20 (`G-01`..`G-12`), §20.3 (drain predicates 1–5), §21, §22, `P9-B-04`/`P9-B-14`/`P9-B-21..25`/`P9-B-35`.
   - `docs/RUST_PORT_BASELINE.md` §11 (`BL-12`), `docs/RUST_PORT_DATABASE_MIGRATION.md` §6 & §8.
4. **Available Documented Options:**
   - **Option A — Enforce Full Non-Waivable Pre-Cutover Gate Checklist (`G-01`..`G-12` + `BL-11`/`BL-12` Remediation Before `M12-01`):** Require resolving `BL-11` (`/metrics` edge block, CORS allowlist, CLI-only owner bootstrap), `BL-12` (add Ktor worker to Railway rollback IaC, fix smoke script `access_token` + nested `error`, fix `RUNBOOK.md` §12.2 to `0001`–`0011`), `@sha256:` pinned Rust & Ktor digests, off-host V4+-verified backup/restore proof, pre-cutover payment/outbox drain predicates (`§20.3`), and isolated staging sign-off (`M11-16`) before requesting separate `M12-01` cutover approval.
   - *(Note: No "bypass pre-cutover gates" option is supported in repository governance documents; individual operational waivers—such as CORS allowlist scope `P9-B-12` or off-host backup tooling—would require explicit owner-signed residual-risk acceptance documented under `P9-AR-16`/`P9-AR-18`.)*
5. **Advantages & Disadvantages:**
   - *Option A Advantages:* Eliminates unpinned rollbacks, mixed-worker queue corruption (`BL-09`), metrics leakage (`BL-11`), false-failing cutover smoke checks (`BL-12`), and unverified backup/restore assumptions before live traffic cutover.
   - *Option A Disadvantages:* Enforces disciplined engineering/ops prerequisites in `M10`–`M11` before `M12-01` can be requested.
6. **Implications:** Directly governs `M10-11`..`M10-14`, `M11-15`..`M11-16`, and `M12-01`..`M12-10` stop conditions.
7. **Dependencies & Prerequisite Decisions:** `UD-05`, `UD-06`, `OD-ARCH-01`, `OD-15`, `B-09`, `UD-13`, and completion of `M2`–`M11`.
8. **What Cannot Proceed Until Decided:** Finalizing `M10-14` release-gate checklist, transitioning out of `M11` staging sign-off (`M11-16`), and requesting `M12-01` written cutover authorization.
9. **Exact Question Requiring Owner Approval:** Do you ratify enforcing the full `B-17` / `G-01`..`G-12` pre-cutover gate policy (requiring `BL-11`/`BL-12` fixes, `@sha256:` pinned digests, V4+-verified backup/restore drill, worker-drain predicates, and clean `M11` staging sign-off before any `M12-01` production cutover request is eligible)?
10. **Decision Status:** **`APPROVED`** *(Option A selected `2026-12-08` by Project Owner: enforce all `G-01`..`G-12` & `RUNBOOK.md` §12.1 gates before any `M12-01` cutover request, including `BL-11`/`BL-12`, digest pinning, off-host backup/restore verification, drain predicates, `M11` staging sign-off, rollback safety & zero mixed-worker corruption; exceptions require separate residual-risk approval. `M10`–`M12` remain `NOT_STARTED`/`NOT_EXECUTED` and cutover remains **NOT AUTHORIZED**.)*

---

### 5.2 `UD-13` — Staging, Cutover Data Disposition, Rollback Data Policy (`R1`/`R2`) & Separate Ktor Retirement Approvals

1. **Exact Decision ID & Existing Description:** **`UD-13`** (`PROGRESS.md` §F; `RUST_PORT_DATABASE_MIGRATION.md` §6–§7; `RUST_PORT_ARCHITECTURE.md` §13; `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §20–§22, `Q-01..Q-11`) — Consolidated owner authorizations and policies for:
   1. **Isolated Staging Provisioning (`M11-01`):** Explicit authorization for isolated staging PG 18.6, Redis 7, Mailpit, Razorpay `rzp_test_*`, and pinned staging template (no prod data/PII/secrets copied).
   2. **Protected Data Disposition (`D9-03`, `P9-AR-12`, `Q-05`, `P9-B-03`):** Explicit policy for existing identity/session, payment/refund, signing key, outbox/`DEAD_LETTER`/`sealed_envelope`, audit, and backup/log data on production transition (never deleted or overwritten silently; export-before-scrub/purge gate `P9-B-20`).
   3. **Rollback Data Policy (`R1` vs `R2` — `Q-03` / `P9-B-02`):** Choice between `R1` (irreversible cutover — fresh/post-cutover Rust DB writes are **not** replayed into frozen legacy DB upon Ktor stop-loss rollback) vs `R2` (reversible cutover requiring funded bidirectional/CDC sync or shared backward-compatible store).
   4. **Fresh-DB Default Settings / Reprovisioning (`Q-11` / `P9-B-11` / `P9-B-32`):** If cutover uses a fresh DB rather than `AdoptExistingFlyway` in-place handoff, confirm whether default `V2` seed settings/catalog are acceptable or owner-confirmed exports must seed it (note: `AdoptExistingFlyway` vs fresh-DB target also ties to `UD-06` live topology check §16.4).
   5. **Stability Window & SLO Thresholds (`Q-06` / `P9-B-06`):** Define exact soak window duration & acceptable error/latency/dead-letter SLOs between cutover (`M12-05`) and Ktor retirement (`M12-11`).
   6. **Separate Production Cutover (`M12-01`) & Ktor Retirement (`M12-11`, `Q-01`, `Q-10`, `AD-05`):** Two distinct future written approvals—neither granted in `M1`.
2. **Why the Decision Matters:** `infra/RUNBOOK.md` assumes an in-place `AdoptExistingFlywayV1ToV3` migration on `bubbly-peace` + Ktor rollback keeping `V1`–`V3` schema compatibility, whereas `PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` (`D9-04`) discussed a fresh Rust-owned DB while also retaining `"rollback warm"` language (`P9-R-04`). Mixing those models without signed `UD-13` policies risks silent loss of post-cutover orders/payments during rollback (`R1` vs `R2`), loss of protected `DEAD_LETTER`/`audit_logs` records, or unauthorized changes to live `bubbly-peace`.
3. **Current Evidence & Source Documents:** `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §16.4, §20–§22, §28.1 (`P9-B-02`..`06`, `P9-B-10`, `P9-B-11`), `infra/RUNBOOK.md` §12–§13, `docs/RUST_PORT_DATABASE_MIGRATION.md` §6–§7, `docs/RUST_PORT_ARCHITECTURE.md` §11 & §13, `docs/adr/0001-rust-backend-and-custom-authentication.md` (`AD-05`, `AD-06`).
4. **Available Documented Options (Across Key Sub-Choices):**
   - **Staging DB Policy (`M11`):** Always empty isolated disposable/staging PostgreSQL 18.6 (`Option S-A` — mandatory per `AD-06`; importing production PII/rows requires separate legal/data approval `P9-AR-12`).
   - **Cutover DB Continuity Model (`M12`):**
     - *Sub-Option C-1 (In-Place `AdoptExistingFlyway` Handoff per `RUNBOOK.md` §12 + Expand-and-Contract `0004`–`0011`):* Preserves live `users`, `sessions`, `orders`, `payments`, `audit_logs` in place on the production DB; Ktor rollback points back to the same DB if strictly additive (`R2`-like shared DB continuity *except* for Rust `EMAIL_DELIVERY_REQUESTED` quarantine `BL-09`).
     - *Sub-Option C-2 (Fresh Rust-Owned DB per `D9-04` + `R1` Stop-Loss Rollback):* Clean SQLx `1..11` DB (historical legacy DB kept frozen as audit/rollback artifact); post-cutover writes are **not** synced back on Ktor rollback (`R1`, manual reconciliation required); requires explicit `Q-05`/`Q-11` protected data & catalog export/seed disposition.
     - *Sub-Option C-3 (Fresh DB + Funded `R2` CDC/Sync Project):* Funded extra milestone/workstream building reverse sync before `M11`/`M12` (not currently built in workspace).
   - **SLO Stability Window (`M12-10`) & Ktor Retirement (`M12-11`):** Must be explicitly specified by owner (currently **`UNAVAILABLE IN REPO`**—zero duration or numeric threshold is pre-approved).
5. **Advantages & Disadvantages:**
   - *Sub-Option C-1 Advantages:* Preserves existing customer accounts, sessions, open orders, payment history, and catalog seamlessly; Ktor rollback shares DB continuity (`AD-05`/`RUNBOOK.md` §12.4) once `BL-09` email-row quarantine is defined.
   - *Sub-Option C-1 Disadvantages:* Demands verified `UD-06` live DB history + `Flyway V1`–`V3` checksum perfection + zero `V4+` schema conflict before `--migrate-only` runs.
   - *Sub-Option C-2 Advantages:* Clean SQLx `_sqlx_migrations` start (`FreshBootstrap`); zero legacy schema drift risk.
   - *Sub-Option C-2 Disadvantages:* Irreversible `R1` rollback split-brain for orders placed after cutover; loses customer sessions/history/catalog unless migrated/exported via `Q-05`/`Q-11`.
   - *Sub-Option C-3 Advantages:* True lossless `R2` rollback between separate DBs.
   - *Sub-Option C-3 Disadvantages:* Unfunded/unbuilt architecture requiring substantial new infrastructure.
6. **Implications:** Shapes `M10-12` rollback drill design, `M11-01`/`M11-02` staging provisioning & handoff test profile (`FreshBootstrap` vs `AdoptExistingFlyway`), `M12-01`..`M12-13` cutover/retirement execution, and Android session continuity (`M1-08` §8.2).
7. **Dependencies & Prerequisite Decisions:** `UD-05`, `UD-06`, `OD-ARCH-01`, `OD-15` (`BL-09`), `B-17`, and clean completion of `M2`–`M10` (for `M11` staging) and `M11` (for `M12`).
8. **What Cannot Proceed Until Decided:** Provisioning `M11` cloud/staging infrastructure (`M11-01`), signing `M12` rollback policy (`M10-12`/`M12-04`), executing `M12-05` cutover (`M12-01` separate approval), and executing `M12-12` Ktor decommissioning (`M12-11` separate approval).
9. **Exact Question Requiring Owner Approval:**
   1. Do you authorize isolated staging provisioning rules (`M11-01`, empty DB, sandbox keys, no prod data) once `M2`–`M10` prerequisites pass?
   2. Which production DB transition & rollback data model applies at `M12`: **In-place `AdoptExistingFlyway` + shared-DB expand-and-contract (`C-1`)**, **Fresh Rust DB + `R1` stop-loss rollback (`C-2`)**, or **Fresh DB + funded `R2` sync project (`C-3`)**, and what is the disposition of protected identity/payment/outbox/audit data (`P9-AR-12`)?
   3. What exact soak window duration & SLO exit criteria (`M12-10`) must pass before a separate written `M12-11` Ktor retirement approval request may be submitted?
   *(Note: Explicit `M12-01` production cutover and `M12-11` Ktor retirement approvals themselves remain **withheld/`BLOCKED`** until `M11` and `M12-10` evidence arrive.)*
10. **Decision Status:** **`CONDITIONALLY_APPROVED` / `OWNER_EVIDENCE_REQUIRED` (Cutover & Retirement NOT AUTHORIZED)** *(Recorded `2026-12-08` from Project Owner `Q14` sub-decisions: [1] **Staging empty-DB rule: `APPROVED`** — isolated staging starts empty with zero prod dumps/secrets/PII/live Razorpay keys after `M2`–`M10`; [2] **Production DB continuity `C-1` (`AdoptExistingFlyway` + additive expand-and-contract): `CONDITIONALLY_APPROVED`** — requires `UD-06` DBA attestation + `BL-09` quarantine/rollback safety and does **not** authorize cutover; [3] **Protected data off-host checksum-verified export before purge/scrub: `APPROVED`** across identity/sessions, payments/refunds, signing keys, `audit_logs`, `DEAD_LETTER`, and `sealed_envelope`; [4] **Stability window `14 DAYS`: `CONDITIONALLY_APPROVED`**, requiring `0` unresolved P0/P1 incidents, `0` payment mismatches, `0` unresolved DLQ issues, and a **numerical 5xx threshold still `OWNER_EVIDENCE_REQUIRED`** prior to `M12-10` acceptance. **`M12-01` production cutover and `M12-11` Ktor retirement remain strictly NOT AUTHORIZED.**)*

---

## 6. Unavailable / Missing Source Evidence Notice (`BL-02`)

Per strict anti-fabrication rules, the following items referenced in historical repository documents are **not present on disk** and could not be inspected in `M1-09`:

- `docs/RUST_PORT_M1_REPORT.md` (`BL-02`) — Original M1 formulation of `UD-01`..`UD-04` and conflict entries `C-01..C-13` (reconstructed conservatively above from `RUST_PORT_M3_REPORT.md`, `RUST_PORT_ARCHITECTURE.md`, and `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`).
- `docs/RUST_PORT_M2_REPORT.md` & `docs/M2_OWNER_PREREQUISITES_GUIDE.md` (`BL-02`) — Cited by `RUST_PORT_ARCHITECTURE.md` §6.2 and `ROADMAP.html` as prior M2 closure/DBA guides; absent on disk, keeping `UD-05`/`UD-06` open.
- `qa-artifacts/` (`BL-02`) — Prior runtime/parity XML/QA captures referenced by `RUST_PORT_M3_REPORT.md` and `PHASE9_*`; absent on disk.
- Untracked Android `app/schemas/.../4.json` (`RUST_PORT_ARCHITECTURE.md` §10 / `ROADMAP.html` `B-12`) — Absent on disk; only `2.json` and `3.json` exist.
- Detailed specification of `"UD-11 cart versioning"` (`ROADMAP.html:1079`) — Only the label appears; no design/contract spec exists in repo docs.
