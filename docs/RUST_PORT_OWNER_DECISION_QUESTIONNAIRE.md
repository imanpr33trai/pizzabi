# PIZZORA — Project Owner Decision Questionnaire (`M1-09`)

> **Document Status:** `POLICY_RECORDED` *(All `Q1`–`Q14` owner policy responses recorded `2026-12-08` from Project Owner written confirmation: `"all recommendations"` + explicit sub-decisions; external DBA/API/5xx evidence remains `OWNER_EVIDENCE_REQUIRED`; production DB access, `M12-01` cutover, and `M12-11` Ktor retirement remain **NOT AUTHORIZED**.)*  
> **Already Decided (No Action Needed):** Rust-only 8-crate backend (`AD-01`), Custom Rust Auth `pizzora-auth` with Better Auth **Rejected** (`AD-02` / `UD-09`), zero TypeScript backend (`AD-03`), Android Kotlin/Compose preserved (`AD-04`), Ktor retained until cutover + separate retirement approval (`AD-05`), immutable `V1`–`V3` / `0001`–`0003` SQL (`AD-06`), existing behavior preserved (`AD-07`), and Phase 8 `camelCase` reorder DTO contract (`UD-12`).

---

## Quick Decision Priority Map

| Priority | Decision IDs | Owner Policy Status | Remaining Evidence / Implementation Gate |
|---|---|---|---|
| **Closed Policy (`M1-07` / `M1-09` -> `M2`)** | `UD-05`, `UD-06` (`Q1`–`Q2`) | `UD-05`: `APPROVED`; `UD-06` Opt B: `APPROVED` | `M2` disposable empty PG 18.6 unblocked (`BL-01`); `UD-06` DBA history **`OWNER_EVIDENCE_REQUIRED`** before `M11`/`M12` |
| **Pre-`M3`/`M4`/`M5` Domain & Auth** | `UD-01`..`UD-04`, `OD-15`, `UD-10` (`Q4`–`Q8`, `Q11`) | `APPROVED` (with `ERR-07` `400`, `DEAD_LETTER` export-and-retain) | `M4`–`M8` fixes not yet `IMPLEMENTED`/`VERIFIED` |
| **Pre-`M6`/`M7`/`M9`/`M10` Arch & Client** | `OD-ARCH-01`, `UD-07`, `B-09`, `UD-11` (`Q3`, `Q9`–`Q10`, `Q12`) | `OD-ARCH-01`/`UD-07`/`UD-11`: `APPROVED`; `B-09`: `CONDITIONALLY_APPROVED` | `B-09` Razorpay API capability verification required (`fail closed` if unverified); `M6`–`M10` `NOT_STARTED` |
| **Pre-`M11` / Pre-`M12` Cutover & Retirement** | `B-17`, `UD-13` (`Q13`–`Q14`) | `B-17`: `APPROVED`; `UD-13` C-1 & 14d: `CONDITIONALLY_APPROVED` | Numerical 5xx threshold + `UD-06` DBA attestation **`OWNER_EVIDENCE_REQUIRED`**; `M12-01` & `M12-11` **NOT AUTHORIZED** |

---

## Section 1 — Database & Backend Architecture (`UD-05`, `UD-06`, `OD-ARCH-01`, `OD-15`)

### Q1 (`UD-05`): Permanent SQLx Migration Lineage (`0001`–`0011`)
- **Plain-Language Question:** Can we permanently lock the 11 SQLx migration files currently in the repo (`0001`–`0011`, defining `51` tables and `25` indexes) as the official database schema baseline for the Rust port, keep the unmerged proposals (`0020`–`0027`, `V12`–`V19`, nightly `0004_custom_pizza_builder.sql`) permanently rejected, and fix `migrator.rs` (`BL-03`) + `infra/RUNBOOK.md` (`BL-12`) to match `0001`–`0011`?
- **Documented Choices & Consequences:**
  - `[x] Option A (Recommended):` **Ratify SQLx `0001`–`0011` permanently** and update `migrator.rs` + `RUNBOOK.md` to match. *Consequence:* Zero schema rewrite; preserves Ktor `V1`–`V3` rollback compatibility (`RUN_MIGRATIONS_ON_STARTUP=false`); immediately unblocks `M1-07` (with `UD-06`) and `M2`. Any future schema changes must append as `0012+`.
  - `[ ] Option B:` **Reject `0001`–`0011` and supply a written schema amendment** selecting a different post-`V3` migration structure. *Consequence:* Blocks `M2`–`M12`; requires rewriting SQLx migrations, `pizzora-db`, `pizzora-api`, `pizzora-core`, and Android contracts.
- **Blocks Milestone(s):** **`M1` (`M1-07`, `M1-09`)**, **`M2` (`M2-04`..`M2-14`)**, and all downstream schema work (`M5`–`M11`).
- **Owner Selection & Conditions:** `Selected Option: [Option A — APPROVED] | Conditions: Preserve Flyway V1–V3 & SQLx 0001–0003 immutability; reject 0020–0027, V12–V19, and nightly custom pizza builder; future changes append as 0012+; update migrator.rs (BL-03) and RUNBOOK.md (BL-12); preserve Ktor rollback compatibility.`

---

### Q2 (`UD-06` / `B-04`): Shared Staging & Production Database Migration History
- **Plain-Language Question:** Because no live or shared database has been inspected, will your DBA provide read-only `flyway_schema_history` and `_sqlx_migrations` query outputs for every shared staging/production PostgreSQL instance now—or confirm that no shared staging DB exists and restrict `M2` strictly to empty local/CI test containers while requiring DBA history checks before `M11`/`M12`?
- **Documented Choices & Consequences:**
  - `[ ] Option A:` **Supply read-only shared/prod DBA history now** (attach sanitized output from `flyway_schema_history`, `_sqlx_migrations`, and active-session check). *Consequence:* Proves exact live DB state immediately and unlocks `M1-07` & `M2` shared-env planning cleanly.
  - `[x] Option B:` **Restrict `M2` strictly to disposable empty PostgreSQL 18.6 test containers** (confirm no shared staging DB will be touched in `M2`) and **mandate read-only DBA history attestation before `M11`/`M12`**. *Consequence:* Unblocks `M1-07` and local/CI `M2` migration verification safely while keeping shared staging & `bubbly-peace` production untouched until `M11`/`M12`.
  - `[ ] Option C:` **Hold both `M1-07` and all `M2` DB verification** until production DBA history is supplied. *Consequence:* Stops all `M2` work even on disposable local databases.
- **Blocks Milestone(s):** **`M1` (`M1-07`)**, **`M2` (`M2-04`, `M2-05`)**, **`M11` (`M11-02`)**, **`M12` (`M12-05`)**.
- **Owner Selection & Notes / Attached Output Ref:** `Selected Option: [Option B — APPROVED] | Evidence Gate: Zero shared staging/prod DB access or mutations in M2; M1-07 policy requirement closes, while actual DBA read-only history (flyway_schema_history, _sqlx_migrations, active sessions) remains OWNER_EVIDENCE_REQUIRED prior to M11/M12 shared/prod work.`

---

### Q3 (`OD-ARCH-01`): Two Separate Services vs One Consolidated Service
- **Plain-Language Question:** Should the Rust backend deploy as **two separate services** (`pizzora-api` on port `8080` + `pizzora-workers` on port `8081`, matching existing `.railway/railway.ts`, Compose, and `Dockerfile.rust`) or **merge background workers inside `pizzora-api`** as a single service (per historical Phase 9 `D9-05`/`D9-07`)?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Keep Two Separate Services (`pizzora-api` + `pizzora-workers`).** *Consequence:* Preserves existing Railway/Compose/Dockerfile topology; requires implementing per-loop panic-restart supervision & configurable concurrency in `pizzora-workers` (`BL-10`), setting `PORT=8081` & `WORKER_HEALTH_PORT=8081` on Railway, securing `/metrics` on both (`BL-11`), and formally waiving `D9-05`/`D9-07` (`P9-B-09`).
  - `[ ] Option B:` **Consolidate Into One Unified `pizzora-api` Process (`D9-05` / `D9-07`).** *Consequence:* Eliminates the separate `pizzabi-worker` Railway service, **but** requires building `WorkerSupervisor`, separate `api_pool` + `worker_pool`, additive SQLx `0012_worker_lease_fencing.sql`, internal health/metrics port, and updating `.railway/*.ts`, Compose, Prometheus, and `RUNBOOK.md` (`26` files per `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §15.4).
- **Blocks Milestone(s):** **`M7` (`M7-10`, `M7-11`)**, **`M10` (`M10-03`, `M10-04`, `M10-06`, `M10-10`)**, **`M11` (`M11-03`)**.
- **Owner Selection & Conditions:** `Selected Option: [Option A — APPROVED] | Conditions: Keep pizzora-api (:8080) + pizzora-workers (:8081) and Railway/Compose/Dockerfile topology; implement panic-restart supervision & configurable concurrency (BL-10); configure worker health/ports; secure /metrics on both (BL-11); reconcile historical D9-05/D9-07 with this decision.`

---

### Q4 (`OD-15` / `B-06`): Auth Email Delivery Mode & Dead-Letter Retention
- **Plain-Language Question:** Should auth verification/reset emails (`register`, `resend-verification`, `forgot-password`) use Rust's **encrypted async outbox + background worker SMTP** (returning `201`/`202` immediately, retrying asynchronously, with defined `DEAD_LETTER` retention), or match Ktor's **synchronous inline SMTP** inside HTTP handlers?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Ratify Encrypted Async Outbox (`EMAIL_DELIVERY_REQUESTED`) + Worker SMTP.** *Consequence:* Matches existing Rust `pizzora-auth` & `pizzora-workers` code; keeps auth API fast/resilient to SMTP glitches and allows key rotation (`OUTBOX_EMAIL_KEYS`); requires fail-fast SMTP config (`P9-B-12`), zero Ktor/Rust worker coexistence (`BL-09`), and an explicit rule below for `DEAD_LETTER` rows (which `expiry_sweep.rs` currently purges alongside `DISPATCHED`!).
  - `[ ] Option B:` **Restore Synchronous Inline SMTP Parity with Ktor.** *Consequence:* Matches Ktor HTTP latency/error behavior (`5xx` on immediate SMTP failure) and eliminates `EMAIL_DELIVERY_REQUESTED` outbox quarantine risk during Ktor rollback (`BL-09`), **but** requires rewriting auth email handling in `pizzora-auth`/`pizzora-api` and blocks auth HTTP responses on SMTP availability.
- *(If Option A, specify `DEAD_LETTER` policy:)* `[x] Export & retain DEAD_LETTER outbox rows (never auto-purge without export)` OR `[ ] Auto-purge after _____ days (currently WORKER_OUTBOX_RETENTION_DAYS=7)`.
- **Blocks Milestone(s):** **`M4` (`M4-10`, `M4-11`, `M4-14`)**, **`M7` (`M7-03`, `M7-07`)**, **`M10` (`M10-12` rollback policy)**.
- **Owner Selection & Conditions:** `Selected Option: [Option A — APPROVED] | DLQ Retention Policy: [Export and retain — APPROVED]: Never auto-purge DEAD_LETTER rows without checksum-verified export; preserve outbox crypto & key rotation; enforce fail-fast SMTP config; prevent Ktor/Rust worker coexistence (BL-09); fix expiry_sweep.rs DLQ deletion.`

---

## Section 2 — Product, Pizza Builder, Inventory & Android Room (`UD-01`..`UD-04`, `UD-07`)

### Q5 (`UD-01`): Pizza Builder Lineage Freeze
- **Plain-Language Question:** Should we permanently freeze the implemented `ui-ux-changes` Phase 8 pizza builder & modifier design (`cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`, `U8-01`..`U8-06`, optional-only cheese/sauce) and keep the unmerged nightly builder (`0004_custom_pizza_builder.sql` / `pizza_builder.rs`) out of scope?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Freeze `ui-ux-changes` Phase 8 Builder Permanently.** *Consequence:* Preserves current Kotlin, Rust, UniFFI, golden vectors, and Android `PizzaBuilderScreen` with zero rework.
  - `[ ] Option B:` **Replace with Written Amendment / Nightly Builder Spec.** *Consequence:* Invalidates `0004`–`0011`, `pizzora-core` M3 parity, UniFFI, and Android builder UI; nightly source is not in this workspace.
- **Blocks Milestone(s):** **`M3` (contract lock)**, **`M5` (`M5-01`, `M5-04`)**, **`M9-08`**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | Conditions: Preserve cheeses, sauces, standard toppings, half-and-half configs, optional-only cheese/sauce, nightly builder out of scope, and Rust core/Kotlin/UniFFI/golden parity.`

---

### Q6 (`UD-02`): Half-and-Half Rules & Rust Exact-Config Strictness (`BL-08`)
- **Plain-Language Question:** Confirm keeping Phase 8 half-and-half arithmetic (`ROUND_HALF_UP` averaged halves + fixed `half_and_half_surcharge_paise`, `10/half`, `15` distinct, no overlap) — **and** when writing a cart item (`PUT /api/v1/cart`), should Rust **match Ktor** (allowing user-chosen allowed toppings under a valid `half_and_half_config_id` and using `*_UNAVAILABLE` for inactive rows) or **keep Rust's stricter rejection (`HALF_AND_HALF_TOPPING_MISMATCH`)**?
- **Documented Choices & Consequences:**
  - `[x] Option A (Full Ktor Parity):` **Match Ktor `CartService`:** remove Rust's extra `ensure_half_and_half_config_matches` check and report `*_UNAVAILABLE` for inactive modifiers (`BL-08` resolved in `M5`). *Consequence:* Identical behavior across Ktor, Rust, and Android UI.
  - `[ ] Option B:` **Enforce Rust Strict Exact-Config Check (`HALF_AND_HALF_TOPPING_MISMATCH`).** *Consequence:* Requires `left`/`right` arrays in `PUT /cart` to exactly match the `half_and_half_configs` preset row; diverges from Ktor `CartService`.
- **Blocks Milestone(s):** **`M3` (lock)**, **`M5` (`M5-02`, `M5-03`)**, **`M9-07`**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | Conditions: Remove Rust-only exact half-and-half config restriction (BL-08), preserve Ktor unavailable-modifier error behavior, and do not add stricter Rust-only rules.`

---

### Q7 (`UD-03`): Inventory & Recipe Depletion Scope (`computeRequiredIngredientsForItems`)
- **Plain-Language Question:** For the Rust cutover, should ingredient stock depletion (`variant_recipes`, `crust_recipes`, `topping_recipes`) remain **parity-only** (plus fixing Rust `MANUAL_ADJUST` default `DTO-01`, `CreateIngredientRequest` defaults `DTO-03`, `INSUFFICIENT_INVENTORY` details `ERR-05`, duplicate-recipe rejection vs merge `ERR-07`, and porting concurrency tests), or must inventory recipes be **expanded pre-cutover** to deplete Phase 8 cheeses, sauces, standard toppings, and half-and-half halves (`B9-E`)?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Cutover Parity Only (No New Modifier-Recipe Feature Scope Pre-Cutover, `D9-13`).** *Consequence:* Zero new DB tables (`0012+`); keeps `51`-table contract intact; fixes wire mismatches (`DTO-01`/`ERR-05`/`ERR-07`) and adds Rust oversell/deadlock tests in `M8-11`; modifier stock depletion waits for a post-cutover release. *(Note: On `ERR-07`, confirm sub-choice: `[x] Match Ktor 400 DUPLICATE_RECIPE_INGREDIENT` OR `[ ] Keep Rust merge-duplicates`.)*
  - `[ ] Option B:` **Expand Pre-Cutover to Full Phase 8 Modifier Depletion (`B9-E`).** *Consequence:* Requires designing & adding new `0012+` recipe tables, checkout demand changes, Ktor/Android updates, and extra QA before `M11`/`M12`.
- **Blocks Milestone(s):** **`M2-04`**, **`M5-07`**, **`M8-11` (`P9-B-29`)**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | ERR-07 Sub-Choice: [Ktor-compatible 400 DUPLICATE_RECIPE_INGREDIENT rejection — APPROVED]; no new recipe tables, preserve 51-table contract, fix DTO/error mismatches, add Rust oversell/deadlock verification.`

---

### Q8 (`UD-04`): Standard Topping Entitlements & Zero-Credit Removal (`U8-01` / `U8-06`)
- **Plain-Language Question:** Confirm permanently retaining the implemented standard-topping rules: default toppings are included in the base variant price (`+0` to keep, **`+0` credit/refund when removed**), non-default standard toppings add `extra_price_paise`, and `product_toppings` governs allowed toppings.
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Confirm Implemented `U8-01` / `U8-02` / `U8-06` Rules.** *Consequence:* Preserves existing Ktor, Rust `pizzora-core`, Android UI, and all golden vectors (`U-08`..`U-11`).
  - `[ ] Option B:` **Supply Alternative Credit / Swap Pricing Spec.** *Consequence:* Breaks `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`, golden parity corpora, and requires full `M3`–`M9` rework.
- **Blocks Milestone(s):** **`M3` (lock)**, **`M5` (`M5-04`)**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | Conditions: Preserve standard-topping pricing & zero-credit removal behavior; no alternative credit/swap pricing without separate written amendment; preserve Ktor/Rust/Android/golden parity.`

---

### Q9 (`UD-07` / `B-12`): Android Room `v3` Baseline vs Room `v4` Migration
- **Plain-Language Question:** Should the Android app keep its current committed **Room `v3`** local database schema (where Phase 8 custom pizza cart additions/edits require internet connectivity, while standard items & menu snapshots work offline), or should we implement a **Room `v4` migration (`MIGRATION_3_4` + exported `4.json`)** before `M9`? *(Note: Only `2.json` and `3.json` exist on disk today.)*
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Retain Room `v3` (Online-First Phase 8 Cart).** *Consequence:* Zero local SQLite schema migration risk for installed customer APKs; focuses `M9-06` strictly on verifying `v3` & session isolation.
  - `[ ] Option B:` **Upgrade to Room `v4` (`MIGRATION_3_4` + `4.json`).** *Consequence:* Adds offline Room storage for Phase 8 modifier lines (and optionally `UD-11` durable payment keys), requiring new migration code & instrumentation tests in `M9-06`/`M9-16`.
- **Blocks Milestone(s):** **`M9` (`M9-06`, `M9-07`, `M9-16`)**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | Conditions: No Room v4 migration in this scope; M9-06 verifies Room v3 & session isolation; no offline modifier-line persistence under this decision.`

---

## Section 3 — Payments, Quote Lifecycle & Idempotency (`B-09`, `UD-10`, `UD-11`)

### Q10 (`B-09`): Razorpay Gateway Order Crash-Window & Orphan Recovery Policy
- **Plain-Language Question:** When creating a Razorpay gateway order (`POST /checkout` or `POST /orders/{id}/payments/retry`), an external HTTPS call to Razorpay happens asynchronously outside the database transaction. If a crash or timeout occurs between Razorpay creating the order and our DB saving `gateway_order_id`, what recovery rule must `pizzora-payments` + `pizzora-workers` enforce?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Outbox Async Creation + Deterministic Receipt Reconciliation (`RazorpayReconciliationWorker` + `ExpirySweepWorker`).** *Consequence:* Keep `INITIATING` + `PAYMENT_GATEWAY_ORDER_REQUESTED` transactional outbox, query Razorpay by deterministic receipt/idempotency to attach/reuse an already-created gateway order, and automatically expire/fail stuck `INITIATING` attempts after a bounded grace window so customers can safely retry (`M6-08`/`M6-11`/`M6-13`).
  - `[ ] Option B:` **Fail-Closed Freeze Until Manual/Worker Resolution.** *Consequence:* Disallow subsequent customer retry attempts on that order until background reconciliation or manual ops resolves the ambiguous `INITIATING` attempt. *(Lower duplicate-order risk; higher customer retry friction during gateway blips.)*
- **Blocks Milestone(s):** **`M6` (`M6-08`, `M6-09`, `M6-11`, `M6-13`)**, **`M7` (`M7-04`, `M7-08`)**, **`M11-07`**.
- **Owner Selection & Orphan Timeout / Notes:** `Selected Option: [Option A — CONDITIONALLY_APPROVED (Gateway Capability Verification Required)] | Conditions: Use RazorpayReconciliationWorker & ExpirySweepWorker; reconcile existing gateway orders before creating another; expire/fail stuck INITIATING after bounded grace period; MUST verify actual Razorpay API capabilities for deterministic receipt lookup & idempotent creation before relying on them — if unverified, fail closed & document limitation.`

---

### Q11 (`UD-10`): Pricing Quote Identity & Checkout Price-Change Lifecycle
- **Plain-Language Question:** Should `POST /api/v1/pricing/quote` stay a **stateless live preview** while `POST /api/v1/checkout` recalculates authoritative prices from the database (`Option A`), or should quotes emit a persisted/signed **`quote_id` + `expires_at`** that rejects checkout if prices or coupons change before payment (`Option B`)?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Stateless Preview + Live Authoritative Checkout Re-Pricing (Fixing `ERR-02` Parity).** *Consequence:* 100% compatible with current `PricingDto.kt`, Ktor, and Android `CheckoutQuoteViewModel` (`AD-04`); requires only fixing Rust `/pricing/quote` to enforce `EMPTY_CART` & `DELIVERY_MIN_ORDER_NOT_MET` (`ERR-02`). If an owner changes menu pricing mid-checkout, `/checkout` charges the live authoritative price without a separate `QUOTE_EXPIRED` error.
  - `[ ] Option B:` **Stateful Expiring `quote_id` / Stale-Quote Rejection.** *Consequence:* Guarantees checkout fails cleanly (`409`) if catalog/coupon state changes after quote preview, **but** requires new DB/contract fields, Ktor/Rust updates, and Android `CheckoutViewModel` changes (`M5` + `M9`).
- **Blocks Milestone(s):** **`M5` (`M5-04`, `M5-07`)**, **`M9-09`**.
- **Owner Selection & Notes:** `Selected Option: [Option A — APPROVED] | Conditions: Preserve PricingDto.kt & Android contract; recalculate authoritative prices from DB at checkout; fix ERR-02 EMPTY_CART & DELIVERY_MIN_ORDER_NOT_MET; no quote_id/expiry/stale rejection without separate amendment.`

---

### Q12 (`UD-11`): Durable Client Payment/Refund Idempotency Keys & Cart Versioning
- **Plain-Language Question:**
  1. **Payment/Refund Retries:** Currently Android generates a fresh random UUID every time a user taps Retry Payment (`OrdersViewModel.kt:339`) or Refund (`OwnerViewModel.kt:655`), losing idempotency protection if the app restarts or a request times out and the user taps again. Should Android persist durable per-action `Idempotency-Key`s across process death?
  2. **Cart Updates (`PUT /api/v1/cart`):** Should cart replacement keep current Ktor last-write-wins semantics or add optimistic cart versioning?
- **Documented Choices & Consequences:**
  - `[x] Option A:` **Persist Durable Retry/Refund/Checkout `Idempotency-Key`s Locally (Encrypted `DataStore` or `Room`) + Keep Ktor Whole-Cart Replace (`PUT /cart`).** *Consequence:* Closes client timeout/process-death idempotency risk on money mutations without breaking Ktor/Rust/Android cart wire contracts (`AD-04`).
  - `[ ] Option B:` **Persist Durable Intent Keys + Add Optimistic Cart Versioning (`If-Match`/version).** *Consequence:* Also guards concurrent multi-device cart edits, **but** requires designing a net-new cart-versioning API/DB/Android contract (`no spec currently exists in repo`).
  - `[ ] Option C:` **Keep Existing Ephemeral ViewModel / Per-Tap UUIDs + Keep Whole-Cart Replace.** *Consequence:* Zero Android changes, **but** leaves timeout/process-death `Idempotency-Key` regeneration risk open (`B-09`), relying strictly on server `409` state locks.
- **Blocks Milestone(s):** **`M5-02`**, **`M6-08`/`M6-09`/`M6-10`**, **`M9` (`M9-07`, `M9-10`)**.
- **Owner Selection & Storage Choice (`DataStore` vs `Room v4`):** `Selected Option: [Option A — APPROVED] | Storage Preference: Prefer encrypted DataStore (use existing Room only if DataStore cannot satisfy security/persistence/recovery; do NOT upgrade Room solely for this); preserve PUT /cart whole-cart replacement without If-Match/versioning; preserve idempotency across process death & retries.`

---

## Section 4 — Production Cutover, Data Disposition & Ktor Retirement (`B-17`, `UD-13`)

> **Important:** Completing Section 4 sets the **policy framework** for `M10`–`M12`. It does **not** trigger or authorize executing production cutover (`M12-01`) or retiring Ktor (`M12-11`), both of which still require separate future written approvals after `M11` staging sign-off and `M12-10` soak telemetry.

### Q13 (`B-17`): Mandatory Pre-Cutover Gates & Remediation Policy
- **Plain-Language Question:** Do you confirm that no `M12-01` production cutover request may be submitted unless all `G-01`..`G-12` / `RUNBOOK.md` §12.1 gates pass—specifically including fixing `BL-11` (`/metrics` edge block, CORS allowlist, CLI-only bootstrap), `BL-12` (adding Ktor worker to `.railway/railway.ktor-rollback.ts`, fixing `verify-production-cutover.sh`, updating `RUNBOOK.md`), `@sha256:` pinned Rust & Ktor digests, off-host V4+-verified backup/restore drill, worker drain predicates, and clean `M11` staging sign-off?
- **Documented Choices & Consequences:**
  - `[x] Option A (Mandatory Governance Baseline):` **Enforce all `B-17` / `G-01`..`G-12` gates prior to `M12-01`.** *Consequence:* Ensures deterministic pinned rollback, zero mixed-worker corruption, blocked public `/metrics`, verified backup restoreability, and staging-proven parity before live cutover.
  - *(Any individual operational exception—e.g. specific CORS origin pattern—must be recorded explicitly as a signed residual-risk condition below.)*
- **Blocks Milestone(s):** **`M10` (`M10-12`, `M10-14`)**, **`M11-16`**, **`M12` (`M12-01`..`M12-05`)**.
- **Owner Selection & Conditions:** `Selected Option: [Option A — APPROVED] | Conditions: Enforce every G-01..G-12 & RUNBOOK.md §12.1 gate (resolve BL-11/BL-12, pin Rust/Ktor digests, off-host backup/restore proof, drain predicates, M11 staging sign-off, rollback safety/zero mixed-worker corruption); any exception requires separate explicit residual-risk approval.`

---

### Q14 (`UD-13`): Staging Rules, Protected Data Disposition, `R1`/`R2` Rollback Policy & Ktor Retirement Terms
- **Plain-Language Questions (4 Sub-Decisions):**
  1. **Staging Data Policy (`M11-01`):** Confirm isolated staging will always start **empty** (`no production DB dumps, secrets, user PII, or live Razorpay keys`), provisioned only after `M2`–`M10` complete.
  2. **Production DB Transition & Rollback Data Policy (`R1` vs `R2`):** When `M12` cuts over on Railway, which DB continuity model governs?
     - `[x] Sub-Option C-1 (In-Place AdoptExistingFlyway + Additive Expand-and-Contract):` Rust adopts `bubbly-peace`'s live `V1`–`V3` PostgreSQL schema in place and appends `0004`–`0011`; existing accounts/orders/payments remain live; Ktor rollback uses the same DB safely once `BL-09` email-row quarantine is in place (`requires UD-06 DBA history verification`).
     - `[ ] Sub-Option C-2 (Fresh Rust DB + R1 Irreversible Cutover):` Provision a clean Rust DB (`0001`–`0011`); freeze legacy Ktor DB. **Consequence:** Under **`R1`**, orders/payments/users created on Rust after cutover are **not** synced back to legacy DB if rolled back to Ktor (stop-loss rollback only; requires manual reconciliation + explicit protected data export/migration plan for customer accounts, active orders, settings `Q-11`, and `DEAD_LETTER`/`sealed_envelope` rows `P9-AR-12`).
     - `[ ] Sub-Option C-3 (Fresh DB + Funded R2 Bidirectional/CDC Sync):` Keep legacy & fresh DBs synchronized so rollback loses zero post-cutover writes. **Consequence:** Requires funding and building a new sync/CDC workstream prior to `M11`/`M12` (not currently built).
  3. **Protected Data Export Before Purge/Scrub (`P9-AR-12` / `P9-B-20`):** Confirm that existing identity/session, payment/refund, signing key, `audit_logs`, and `DEAD_LETTER`/`sealed_envelope` outbox rows are **never deleted** without an explicit checksum-verified off-host export first (`YES / NO`).
  4. **Post-Cutover Stability Window & SLO Criteria (`M12-10` -> `M12-11`):** Specify the minimum soak duration and SLO acceptance criteria required after cutover before a **separate written Ktor retirement approval (`M12-11`)** may be requested (e.g., `7 days` / `14 days`, zero P0/P1 incidents, max 5xx rate, zero unresolved dead-letter/payment mismatches).
- **Blocks Milestone(s):** **`M10-12`**, **`M11` (`M11-01`, `M11-02`)**, **`M12` (`M12-01`..`M12-13`)**.
- **Owner Selection & Policy Values:**
  - `1. Staging empty-DB rule approved? [YES — APPROVED: empty start, no prod dumps/secrets/PII/live Razorpay keys; provision only after M2–M10]`
  - `2. Production DB / Rollback model [C-1 / C-2 (R1) / C-3 (R2)]: [C-1 — CONDITIONALLY_APPROVED (requires verified M2–M11, UD-06 DBA attestation, & BL-09 quarantine/rollback safety; NOT cutover authorization)]`
  - `3. Protected data export-before-purge/scrub rule approved? [YES — APPROVED: checksum-verified off-host export required before any purge/scrub of identity/session, payment/refund, signing keys, audit_logs, DEAD_LETTER, & sealed_envelope]`
  - `4. Stability soak duration & SLO thresholds for M12-10 -> M12-11: [14 DAYS MINIMUM — CONDITIONALLY_APPROVED (0 unresolved P0/P1 incidents, 0 unresolved payment mismatches, 0 unresolved DLQ issues; numerical 5xx threshold remains OWNER_EVIDENCE_REQUIRED prior to M12-10 acceptance; M12-01 & M12-11 remain separate withheld approvals)]`

---

## Owner Sign-Off Block

> Completion of this questionnaire resolves **policy/product direction only (`M1-09`)**. Runtime verification (`BL-01`), isolated PostgreSQL `M2`–`M11` testing, staging acceptance (`M11-16`), **production cutover (`M12-01`)**, and **Ktor retirement (`M12-11`)** still require their respective separate gate sign-offs.

- **Owner / Decision Authority Name:** `Project owner`
- **Signature / Written Reference:** `Explicit confirmation in conversation: "all recommendations" (PIZZORA — M1-09 Owner Decision Responses)`
- **Date (ISO-8601 + Timezone):** `2026-12-08` *(Session recorded `2026-12-08T03:54:32-08:00`)*
- **Scope Excluded (Strictly NOT Authorized by This Response):**
  1. Production database access or mutation.
  2. Production cutover (`M12-01`).
  3. Ktor retirement (`M12-11`).
  4. Bypassing `UD-06` DBA history attestation.
  5. Skipping `M11` staging acceptance.
  6. Treating unexecuted runtime tests as passing.
  7. Treating conditional selections as verified implementation.
