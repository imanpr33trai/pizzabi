# M5 Owner Decision Register — Outstanding M5 Decisions

| Field | Value |
|---|---|
| Date | 2026-12-11 |
| Branch / HEAD | `rust-m4-auth` at `c277f88e40d7c133e70ef0e82b183de91798a1ff` (synchronized with `origin/rust-m4-auth`) |
| Scope | **Read-only decision preparation.** No application source, API behavior, migration, Android schema, or roadmap status was changed by this register. |
| Purpose | Consolidate the five outstanding M5 owner decisions (D-01 … D-05) with verified evidence and explicit alternatives so the owner can approve, reject, modify, or defer each one incrementally. |
| Status | **OWNER DISPOSITIONS RECORDED 2026-12-11 (all six decisions approved — see §11); bounded CPN-05/SLOT-04 follow-up authorized and completed 2026-12-15 (see §14); final M5-T08 parent consolidation authorized and completed 2026-12-16 (see §15).** The original 2026-12-11 approvals authorized separate implementation tasks only; M5-T07 later completed under its accepted evidence. Broader M5 owner acceptance remains separate. |
| Test baseline | Stable workspace **155 passed / 0 failed / 90 ignored across 49 groups**; selected live matrix **72 passed / 0 failed** (2026-12-10, M5-T07 final combined verification). Bounded follow-up baseline: hermetic workspace **160/0/135** and selected live regressions **21/0** at `57431b4` (2026-12-15). Final parent baseline: hermetic workspace **160/0/135** and final serial live matrix **118/0** at `891748b` (2026-12-16). |

---

## 1. Purpose, authority, and non-approval statement

This register prepared the owner decisions and now records them. The owner supplied explicit dispositions on 2026-12-11 (§11); the register itself never self-approves.

- It does **not** mark M5-T07 completed. [M5-T07](tasks/M5-T07.md) remains `IN_PROGRESS` until the approved decisions are implemented and verified with evidence.
- **Recommendations became decisions only through the owner's explicit 2026-12-11 dispositions** — not through this register or the investigation briefs.
- It does **not** implement anything. Each approval activates a separately authorized implementation task following the established lifecycle (implementation → tests → independent review → final verification → roadmap update → commit → push). No behavior has changed.
- Implementation sessions (`w1:p1`, `w1:p5`), independent review (`w1:p2`), and orchestration (`w1:p3`) remain idle during decision preparation.
- Already-accepted evidence is preserved unchanged: M5-T07 CHK-01..06 independently ACCEPT at current-contract scope; stable toolchain on 1.100.1 owner-authorized and verified; worker-expiry Phase 1 accepted; all committed through `c277f88e40d7c133e70ef0e82b183de91798a1ff`.

ID hygiene: the zero-total issue is **`T07-ZERO-TOTAL`** ([BLOCKED.md](BLOCKED.md):17). `T07-R-F01` is the independent reviewer's P3 harness observation and must not be reused for zero-total; the earlier ID collision was reconciled on 2026-12-10.

## 2. Verified baseline

| Item | Value | Source |
|---|---|---|
| Branch / HEAD | `rust-m4-auth` @ `c277f88e40d7c133e70ef0e82b183de91798a1ff` | git status, 2026-12-11 |
| Working tree | Clean except intentionally untracked `app/schemas/com.example.core.database.PizzoraDatabase/4.json` (must remain untouched) | git status |
| Hermetic suite | `cargo test --workspace --all-features --locked` → **155/0/90 across 49 groups**, exit 0 | [PROJECT_STATUS.md](PROJECT_STATUS.md), [M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md) |
| Selected live matrix | **72 passed / 0 failed**, serial, disposable loopback PostgreSQL 18.7 | [M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md) |
| Live-PG authorization | Granted by owner 2026-12-07 ("proceed to next task"); loopback-only disposable cluster provisioned | [BLOCKED.md](BLOCKED.md) `M5-LIVE-PG` (PARTIALLY RESOLVED) |
| T07 task status | `IN_PROGRESS` — CHK-01..06 independently ACCEPT; gates open | [TASK_INDEX.md](TASK_INDEX.md):120, [M5.md](milestones/M5.md):43 |

## 3. How to respond — decision semantics

For each decision the owner picks exactly one disposition:

| Disposition | Meaning |
|---|---|
| **Approve** | The chosen option becomes the accepted contract/scope. A separately authorized implementation session may then implement it with tests, independent review, and evidence. |
| **Modify** | Approve with stated changes (e.g., a different option, added constraints, different error details). The register is updated and re-presented before implementation. |
| **Reject** | The proposal is declined. The divergence stays open or is reclassified as an accepted divergence with an explicit record. |
| **Defer** | No disposition now. The gate stays open; M5-T07 stays `IN_PROGRESS`; no implementation occurs. |

Decisions are independent unless §10 states a dependency. Approving D-05 does not by itself approve D-01 or D-02; the §10 table shows what each approval activates.

---

## 4. D-01 — `T07-ZERO-TOTAL`: final payable total contract

| Field | Value |
|---|---|
| Blocker ID | `T07-ZERO-TOTAL` ([BLOCKED.md](BLOCKED.md):17) |
| Status | **OPEN — OWNER DISPOSITION REQUIRED** |
| Related task | M5-T07 (CHK-02 zero-total case) |
| Evidence basis | [T07_ZERO_TOTAL_CONTRACT_DECISION.md](../reviews/T07_ZERO_TOTAL_CONTRACT_DECISION.md), independently reviewed **ACCEPT** in [T07_ZERO_TOTAL_CONTRACT_REVIEW.md](../reviews/T07_ZERO_TOTAL_CONTRACT_REVIEW.md) |

### 4.1 Question for the owner

What does `ZERO_ORDER_TOTAL` mean: must the **final payable total** be positive (current cross-runtime behavior), or must the **net item amount** (`subtotal − discount`) be positive (fee-only delivery rejected)?

### 4.2 Current verified behavior

- Checkout's only zero-total guard runs after fee/tax assembly: `if breakdown.total_paise <= 0` → `422 ZERO_ORDER_TOTAL` — `rust/crates/pizzora-api/src/services/checkout.rs:346-350`.
- Delivery fee starts at zero and is set from the active serviceable zone: `checkout.rs:139`, `checkout.rs:181-208`.
- Coupon discount is capped to item subtotal (`rust/crates/pizzora-core/src/pricing.rs:160-165`); tax is computed on the taxable net items before the fee (`pricing.rs:202-221`); the engine builds the final total as `net_items_total + delivery_fee + tax` (`pricing.rs:223-227`).
- Kotlin checkout implements the same guard on the same breakdown: `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt:213-220`; same engine arithmetic: `shared/contracts/src/main/kotlin/com/pizzora/contracts/PricingEngine.kt:75-97`.
- Pricing quote returns the same breakdown with **no** zero-total guard: `rust/crates/pizzora-api/src/services/pricing.rs:230-258`.

**Observed outcome** (independently reproduced): full-discount delivery (subtotal 80,000 − discount 80,000 + fee 4,000 + tax 0) → **accepted, total 4,000** ("fee-only delivery"). Full-discount pickup (fee 0) → total 0 → **rejected `422 ZERO_ORDER_TOTAL`**.

### 4.3 Why the guard placement is load-bearing

- `orders.total_paise` may be zero or positive, but `payments.amount_paise` and `payment_attempts.amount_paise` must be strictly positive: `rust/crates/pizzora-db/migrations/0001_core_schema.sql:317-321`, `428-455`.
- Outbox dispatch rejects non-positive amounts before any gateway call: `rust/crates/pizzora-payments/src/outbox_dispatch.rs:57-105`; capture uses the stored amount and rejects a supplied mismatch: `rust/crates/pizzora-payments/src/capture.rs:110-128`.
- Therefore a zero final total can never become a payable attempt; a positive fee-only total can, coherently.

### 4.4 Alternatives

| Option | Contract | Consequences |
|---|---|---|
| **A (recommended)** | Reject iff `subtotal − discount + delivery_fee + tax <= 0`; fee-only delivery explicitly documented as valid | No cross-runtime break; no schema/DTO/client change; zero-charge impossible; minimal blast radius. Work is documentation + focused tests only. |
| **B** | Reject iff `subtotal − discount <= 0` (net item revenue must be positive) | Rejects fee-only delivery; breaks current Rust **and** Kotlin behavior; needs a cross-runtime migration plan, new code/message/details, and quote-behavior decisions; clients relying on current behavior see new rejections. |
| **C** | Option A plus first-class fee-only semantics (classification, reporting/provider handling, optional client-visible marker) | Preserves behavior while formalizing operations; larger documentation/API surface; any additive field is itself a compatibility decision. |

### 4.5 Compatibility, tests, risks

- **Compatibility:** A and C are backward-compatible; B is a breaking cross-runtime change.
- **Tests under A** (proposed matrix ZT-A-01…12 in the brief): full-discount delivery COD → `201`, total 4000, payment/attempt 4000, inventory committed; Razorpay → `PENDING_PAYMENT`, outbox 4000; fee-0 delivery and pickup → `422 ZERO_ORDER_TOTAL` with no residue; cancellation/restoration; same-key replay; in-memory capture of exactly 4000 with mismatch rejection; quote/checkout consistency (ZT-A-11); `DELIVERY_MIN_ORDER_NOT_MET` distinctness (ZT-A-12).
- **Risks:** A permits zero-item-revenue orders if the business does not want them; fee-only orders may surprise reporting/operations unless documented (that is the A-vs-C choice). Current tests cover only the pickup case (`rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs:830-861`); no test asserts full-discount delivery today.

### 4.6 Owner decision record — D-01

**Disposition: APPROVED — Option A (owner, 2026-12-11).**

| Sub-question | Owner response |
|---|---|
| Contract basis: Option A / B / C | **Option A** — reject iff `subtotal − discount + delivery_fee + tax <= 0` |
| Is fee-only delivery (net 0, fee > 0) a valid order? | **Yes — valid**, explicitly documented per Option A |
| Should the pricing quote enforce the same guard? | **No guard** — quote remains stateless and returns the breakdown (ZT-A-11 documents quote/checkout consistency for the fee-only case) |
| If B: exact status/code/message/details and cross-runtime rollout | N/A — Option B rejected |

Activated work **completed 2026-12-12**: implementation `b4a6a1a` added the accepted-contract record and six focused live tests covering ZT-A-01…12 with no production behavior change; independent review **ACCEPT** `6cae44d`; integration merge `7e1d06e`. Final hermetic **155/0/105 across 53 groups**, selected live **43/0**, fmt/Clippy exit 0. Evidence: [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md).

## 5. D-02 — `T07-EXPIRY-WORKER` Phase 2: assertion-depth evidence scope

| Field | Value |
|---|---|
| Blocker ID | `T07-EXPIRY-WORKER` ([BLOCKED.md](BLOCKED.md) — RESOLVED AT CURRENT-CONTRACT SCOPE) |
| Status | **Phase 1 ACCEPTED. Phase 2 scope open — optional, unapproved** |
| Related task | M5-T07 CHK-06 |
| Evidence basis | [T07_EXPIRY_WORKER_PHASE1_EXECUTION.md](../reviews/T07_EXPIRY_WORKER_PHASE1_EXECUTION.md), [T07_EXPIRY_WORKER_PHASE1_REVIEW.md](../reviews/T07_EXPIRY_WORKER_PHASE1_REVIEW.md) (independent reproduction **ACCEPT**), [T07_EXPIRY_WORKER_EVIDENCE_PATH.md](../reviews/T07_EXPIRY_WORKER_EVIDENCE_PATH.md) |

### 5.1 Question for the owner

Is the accepted Phase 1 evidence sufficient to close the worker-expiry gate for M5-T07, or should a bounded, assertions-only Phase 2 be authorized — and if so, should optional contention/paging coverage be included?

### 5.2 What is already accepted (do not redo)

- Production seam exercised end-to-end: `WorkerRuntime::run_all_once` → `ExpirySweepWorker::run_once` → `expire_single_order` (with `FOR UPDATE SKIP LOCKED` re-check). No worker binary, harness, or manifest change was needed.
- Executed twice by the implementation session and independently reproduced by the reviewer: full workers suite **4/0**, isolated expiry lifecycle **1/0**.
- Assertions already executed: order `EXPIRED`; `reserved_qty=0`; slot decrement; gateway outbox `DISPATCHED`; notification `SENT_WS`; Redis fallback; reconciler capture; health/metrics; graceful shutdown.

### 5.3 What Phase 2 would add (assertion-depth only)

The production code already performs these effects; the existing tests do not yet assert them:

| # | Missing assertion | Production anchor |
|---|---|---|
| 1 | Coupon reservation status `ACTIVE → EXPIRED` | `rust/crates/pizzora-workers/src/expiry_sweep.rs` (reservation update path) |
| 2 | `EXPIRE_RELEASE` ledger rows written | same release path |
| 3 | Order version bump persisted | `expiry_sweep.rs:106-116` (`old_version+1`, `UPDATE orders SET status='EXPIRED', version=$1`) |
| 4 | `order_status_history` row inserted | `expiry_sweep.rs:123` |
| 5 | `audit_log` `ORDER_EXPIRED` row | `expiry_sweep.rs:224` (`record_audit_log`) |
| 6 | Coupon `usage_count` unchanged by expiry | reservation release path |

**Optional new scope (not part of Phase 1):** deterministic multi-worker `SKIP LOCKED` contention and `batch_size` paging coverage. This is genuinely new test scope, not assertion deepening.

### 5.4 Alternatives

| Option | Meaning | Consequences |
|---|---|---|
| **A (recommended)** | Accept Phase 1 as sufficient; close the gate at current-contract scope; record the six items as known open assertion-depth gaps | No new work; T07's expiry gate is closed exactly as BLOCKED.md already records it; gaps stay visible |
| **B** | Authorize bounded assertions-only Phase 2 (items 1–6) | Small, serial, live-slot work; strengthens lifecycle evidence; no behavior change |
| **C** | B plus optional contention/paging coverage | Highest evidence depth; new test scope; more live-slot time |

### 5.5 Risks

- Deferring (A) leaves lifecycle bookkeeping (ledger/audit/version) unasserted forever unless later scheduled — a documentation-visible gap, not a defect.
- B/C consume authorized live-slot time and require a fresh bounded scope, review, and evidence cycle before M5-T07 could cite them.

### 5.6 Owner decision record — D-02

**Disposition: APPROVED — Option A (owner, 2026-12-11): Phase 1 is sufficient; the gate closes at current-contract scope.**

| Sub-question | Owner response |
|---|---|
| Phase 2 assertions-only work: authorize / defer | **Not authorized** — Phase 1 evidence accepted |
| Include optional multi-worker contention / `batch_size` paging? | **No** — remains out of scope |

The six assertion-depth items (§5.3) are recorded as known open assertion-depth gaps, not defects. No Phase 2 scope, no new live-slot work.

## 6. D-03 — Q-3: unavailable-items error contract

| Field | Value |
|---|---|
| Blocker ID | `Q-3` ([BLOCKED.md](BLOCKED.md) — OPEN — PROPOSED FIX NOT APPLIED) |
| Status | **OPEN — PLAN-REVIEW + OWNER DISPOSITION REQUIRED** |
| Related tasks | [Q-3](tasks/Q-3.md), M5-T04, M5-T07, M5-T08.1 |
| Evidence basis | [Q3_B20_GAP_ANALYSIS.md](../reviews/Q3_B20_GAP_ANALYSIS.md) (reviewed **ACCEPT** in [Q3_B20_GAP_REVIEW.md](../reviews/Q3_B20_GAP_REVIEW.md)), [Q-3.md](tasks/Q-3.md) |

### 6.1 Question for the owner

Adopt the accepted plural contract (`422 CART_ITEMS_UNAVAILABLE` with operation-specific details), or accept the current singular behavior as a recorded divergence?

### 6.2 Current verified behavior

- Quote returns `422 CART_ITEM_UNAVAILABLE` (singular) with a generic message when `evaluated.all_available` is false: `rust/crates/pizzora-api/src/services/pricing.rs:70-76`.
- Checkout returns the same singular code: `rust/crates/pizzora-api/src/services/checkout.rs:134`.
- Both use `ApiError::unprocessable`, which produces an **empty details map**: `rust/crates/pizzora-api/src/error.rs:46`, `92-94`. No `issue_code`/`product_id` details exist on these paths.
- The T08.1 contract baseline records the divergence explicitly: `rust/crates/pizzora-api/tests/common/m5/contract.rs:916` — "Quote and checkout emit 422 CART_ITEM_UNAVAILABLE; recorded canonical code is CART_ITEMS_UNAVAILABLE (plural)."
- Canonical issue codes for the details already exist as wire names on `CartValidationIssueCode` (`rust/crates/pizzora-core/src/cart_validation.rs:26-46`, e.g. `PRODUCT_UNAVAILABLE`).

### 6.3 Accepted contract (target, per Q-3.md:13-21)

- Both operations return **plural** `422 CART_ITEMS_UNAVAILABLE`.
- **Quote:** first-issue message **plus** `issue_code` and `product_id` details.
- **Checkout:** plural code with the issue message **only** — no invented fields.
- The nested error envelope and all other unavailable/validation errors remain unchanged; T08.1 fixtures must distinguish current from canonical so the baseline does not entrench the singular defect.

### 6.4 Alternatives

| Option | Meaning | Consequences |
|---|---|---|
| **A (recommended)** | Reconcile both paths to the accepted contract as specified in Q-3.md | Restores cross-stack parity with Kotlin; Android error mapping works as recorded; small API-layer change, no schema/migration |
| **B** | Keep singular `CART_ITEM_UNAVAILABLE` as an explicitly accepted divergence | Requires amending the accepted contract and Kotlin behavior-of-record; exact-SHA fixtures would encode the divergent code; Android `DELIVERY_MIN_ORDER`-style handling for unavailable items stays mismatched |
| **C** | Fix quote only | Explicitly disallowed by Q-3.md acceptance criteria (§9, §12): partial reconciliation leaves checkout divergent |

### 6.5 Compatibility, tests, risks

- **Compatibility:** API-layer only; no DTO-schema change beyond the existing `details` map; clients matching the singular string would be affected — the Android contract of record expects plural.
- **Tests:** quote/checkout error matrix asserting status, `error.code`, message, and details; multi-issue case to establish first-issue selection; regression that other validation errors are unchanged; hermetic + authorized live evidence at exact HEAD.
- **Risks:** plural code without details (incomplete fix); leaking internals via details; inventing checkout fields; fixture asserting the current singular code as accepted.

### 6.6 Owner decision record — D-03

**Disposition: APPROVED — Option A (owner, 2026-12-11): adopt the plural contract.**

| Sub-question | Owner response |
|---|---|
| Adopt plural contract (A) / accept divergence (B) | **A — reconcile both paths** |
| Approve exact detail set: quote = first-issue message + `issue_code` + `product_id`; checkout = issue message only | **Approved as stated** (per [Q-3.md](tasks/Q-3.md)) |

Activated work **completed 2026-12-11**: implementation `4eadf47`; independent review **ACCEPT** `03865ff`; orchestrator final hermetic **155/0/93 across 50 groups**, focused live **12/0**, fmt/Clippy exit 0. Evidence: [implementation](../reviews/M5_Q3_IMPLEMENTATION_REPORT.md), [independent review](../reviews/M5_Q3_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).

## 7. D-04A — B-20.1: exact-config half-and-half validation reconciliation

| Field | Value |
|---|---|
| Blocker ID | `B-20.1` ([BLOCKED.md](BLOCKED.md) — OPEN — RECONCILE IN M5) |
| Status | **OPEN — PLAN-REVIEW GATE; behavior change requires explicit approval** |
| Related tasks | [B-20.1](tasks/B-20.1.md), M5-T02/T03/T04/T07 |
| Evidence basis | [RUST_PORT_M5_COMMERCE_PLAN.md](../RUST_PORT_M5_COMMERCE_PLAN.md) §6.1 (line 217), §6.3 (line 288); [Q3_B20_GAP_ANALYSIS.md](../reviews/Q3_B20_GAP_ANALYSIS.md) |

### 7.1 Question for the owner

Remove the Rust-only exact-array-equality rule so config-owned custom half selections are accepted, while keeping all canonical checks — or keep the exact rule as an accepted divergence?

### 7.2 Current verified behavior

- `ensure_half_and_half_config_matches` (`rust/crates/pizzora-api/src/services/cart.rs:517`) rejects any submitted left/right topping arrays that differ from the selected configuration's arrays with `400 HALF_AND_HALF_TOPPING_MISMATCH`.
- Called from all four entry points: cart replace (`cart.rs:410`), cart validate (`cart.rs:497`), pricing quote (`pricing.rs:67`), checkout (`checkout.rs:130`).
- M3 normalization makes the comparison order-insensitive (dedupe/sort), but set-level strictness remains.
- Canonical Kotlin (`CartService.validateModifierRefs`) requires a config when half toppings are present, checks config ownership and activity, and validates per-half toppings against product limits — but does **not** compare submitted arrays to config arrays.

**Impact:** valid Kotlin/UI half-and-half selections can fail on Rust at every entry point.

### 7.3 Proposed reconciliation (not applied)

1. Retain canonical checks: wrong-product config → `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`; inactive config → `HALF_AND_HALF_UNAVAILABLE`; per-half limits, overlap, distinct-count, topping membership.
2. Remove the exact array-equality rejection entirely. A compatibility flag is **not recommended** and not approved by default (B-20.1.md §7).
3. No migration or data transformation; rollback is a plain source revert (carts store submitted arrays, not a config-equality flag).

### 7.4 Alternatives

| Option | Meaning | Consequences |
|---|---|---|
| **A (recommended)** | Remove the API-only exact-array rule; preserve canonical checks | Restores parity with accepted behavior across all four entry points; no schema/data change |
| **B** | Keep the exact rule as an explicitly accepted divergence | Requires amending the accepted contract; Kotlin-parity claim for half-and-half remains false; UI configurations that Kotlin accepts keep failing on Rust |
| **C** | Retain rule behind a compatibility flag | Explicitly not recommended: no contract requires it, adds permanent surface |

### 7.5 Compatibility, tests, risks

- **Tests:** four-entry-point matrix (cart replace, validate, quote, checkout) proving custom config-owned subsets accepted; wrong-product/inactive codes unchanged; limit/overlap/distinct-count/membership unchanged; hermetic core vectors + authorized live matrix.
- **Risks:** fixing only one path; accidentally removing ownership/activity checks; order-sensitivity regressions; B-20.2's loader change masking expected codes (keep the two changes independent).

### 7.6 Owner decision record — D-04A

**Disposition: APPROVED — Option A (owner, 2026-12-11): remove the exact-array rule; retain all canonical checks.**

| Sub-question | Owner response |
|---|---|
| Remove exact-array rule (A) / accept divergence (B) / compatibility flag (C) | **A — remove** (no compatibility flag) |

Activated work **completed 2026-12-12**: implementation `f14f97b`; independent review **ACCEPT WITH LIMITATIONS** `4595c1a` with three retained P3 records; integration merge `750f061`. Final hermetic **155/0/99 across 52 groups**, selected live **37/0**, fmt/Clippy exit 0. Evidence: [M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).

## 8. D-04B — B-20.2: inactive-row validation lookup reconciliation

| Field | Value |
|---|---|
| Blocker ID | `B-20.2` ([BLOCKED.md](BLOCKED.md) — OPEN — RECONCILE IN M5) |
| Status | **OPEN — PLAN-REVIEW GATE; behavior change requires explicit approval** |
| Related tasks | [B-20.2](tasks/B-20.2.md), M5-T01/T02/T03/T04/T07 |
| Evidence basis | [RUST_PORT_M5_COMMERCE_PLAN.md](../RUST_PORT_M5_COMMERCE_PLAN.md) §6.2 (line 254), §6.3 (line 289); [Q3_B20_GAP_ANALYSIS.md](../reviews/Q3_B20_GAP_ANALYSIS.md) |

### 8.1 Question for the owner

Let the validation lookup see inactive-but-existing modifier rows so core can classify them as `*_UNAVAILABLE` — while public display stays active-only — or keep the active-only validation lookup as an accepted divergence?

### 8.2 Current verified behavior

- `load_extended_catalog_ref_lookup` (`rust/crates/pizzora-api/src/services/cart.rs:204+`) loads cheeses, sauces, standard toppings, and half-and-half configs each with `WHERE is_active = TRUE`.
- Inactive-but-existing rows are therefore absent during hard validation, so core reports `CHEESE_NOT_IN_PRODUCT` / `SAUCE_NOT_IN_PRODUCT` / `STANDARD_TOPPING_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` instead of the canonical `*_UNAVAILABLE`.
- Core already contains the correct inactive semantics when rows are present; the M3 core test `validation_rejects_inactive_and_foreign_modifiers` pins them. The API loader prevents those branches from being reached.
- Public catalog display uses separate queries with their own active-only filtering (e.g. `rust/crates/pizzora-api/src/services/catalog.rs:161-216`, `985`, `1010-1151`) and is unaffected by the validation loader.

### 8.3 Proposed reconciliation (not applied)

1. Remove the four active-only filters in the **validation lookup** so core can distinguish inactive-existing from foreign references.
2. Keep public menu/modifier display strictly active-only.
3. Confirm `standard_topping_order` still includes inactive rows in canonical order so soft views show unavailable defaults consistently with Kotlin.
4. No migration; rollback is a loader-query revert.

### 8.4 Alternatives

| Option | Meaning | Consequences |
|---|---|---|
| **A (recommended)** | Validation lookup sees inactive rows; public display unchanged | Restores canonical `*_UNAVAILABLE` codes across cart write, validate, quote, checkout; no schema change |
| **B** | Keep active-only validation lookup as accepted divergence | Error codes for inactive modifiers stay divergent from Kotlin; soft views may omit inactive rows |

### 8.5 Compatibility, tests, risks

- **Tests:** all four modifier kinds × four entry points, inactive-existing vs foreign rows, public-menu exclusion proof, soft-view ordering, hermetic core vectors + authorized live matrix.
- **Risks:** public menu accidentally exposing inactive data (separate queries must stay untouched); wrong code for a foreign row; one modifier kind or entry point missed; B-20.1 interactions (keep independent).

### 8.6 Owner decision record — D-04B

**Disposition: APPROVED — Option A (owner, 2026-12-11): reconcile the validation lookup; public display stays active-only.**

| Sub-question | Owner response |
|---|---|
| Reconcile validation lookup (A) / accept divergence (B) | **A — reconcile** |

Activated work **completed 2026-12-11**: implementation `fc4c85d`; initial review **REQUEST CHANGES** `d7cefec`; correction `91d11a`; independent re-review **ACCEPT** `a119fcdc`; integration merge `fe8ac50`. Final hermetic **155/0/95 across 51 groups**, selected live **33/0**, fmt/Clippy exit 0. Evidence: [M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).

## 9. D-05 — M5 plan review disposition

| Field | Value |
|---|---|
| Blocker ID | `M5-PLAN-REVIEW` ([BLOCKED.md](BLOCKED.md) — OPEN) |
| Status | **OPEN — plan awaits owner review** ([RUST_PORT_M5_COMMERCE_PLAN.md](../RUST_PORT_M5_COMMERCE_PLAN.md):9 — "PLANNING COMPLETE — AWAITING OWNER REVIEW") |
| Evidence basis | Plan §1 (lines 17-31), §5 divergence table (lines 171-199), §6 (213-291), §7 UD-10 brief (295+), §8 UD-11 brief (349+), [M5.md](milestones/M5.md):11 |

### 9.1 Question for the owner

Accept the M5 plan (including its proposed Q-1/Q-2/Q-3 and B-20.1/B-20.2 reconciliations) as the working M5 contract, accept it with modifications, or reject/amend it?

### 9.2 Plan divergence table (classification only — the plan is not rewritten here)

| Divergence | Plan reference | Rust today | Kotlin behavior of record | Classification | Where decided |
|---|---|---|---|---|---|
| **Q-1** — quote delivery minimum | plan:185; [BLOCKED.md](BLOCKED.md) Q-1 | `quote_price` resolves the zone but does not reject below `min_order_paise`; only checkout rejects `DELIVERY_MIN_ORDER_NOT_MET` | Quote itself rejects below-minimum delivery with `422 DELIVERY_MIN_ORDER_NOT_MET` | **Behavior gap, proposed fix not applied** — Android UI handles the error from quote paths; a submittable total can be displayed and then rejected at checkout | Owner disposition under this D-05; implementation via Q-1 task after approval |
| **Q-2** — empty quote input | plan:186; [BLOCKED.md](BLOCKED.md) Q-2 | Quote accepts empty `items` and returns a zero-value quote | `400 EMPTY_CART` | **Behavior gap, proposed fix not applied** — contract/status mismatch; an empty quote is not a valid checkout precondition | Owner disposition under D-05; Q-2 task after approval |
| **Q-3** — unavailable-items code | plan:187; §6.2 of this register | Singular `CART_ITEM_UNAVAILABLE`, generic message, empty details | Plural `CART_ITEMS_UNAVAILABLE` with first-issue message + `issue_code`/`product_id` (quote); issue message (checkout) | **Behavior gap — decision prepared as D-03** | D-03 |
| **B-20.1** — exact-config rule | plan:171, §6.1; §7 of this register | Exact array equality enforced at all four entry points (`400 HALF_AND_HALF_TOPPING_MISMATCH`) | No exact-array comparison; ownership/activity/per-half rules only | **Behavior gap — decision prepared as D-04A** | D-04A |
| **B-20.2** — active-only lookup | plan:175, §6.2; §8 of this register | Validation lookup hides inactive rows → `*_NOT_IN_PRODUCT` | Resolve row, then check `isActive` → `*_UNAVAILABLE` | **Behavior gap — decision prepared as D-04B** | D-04B |
| **UD-10** — quote identity/staleness | plan:191, §7; [BLOCKED.md](BLOCKED.md) UD-10 | No quote ID/hash/TTL/binding; checkout re-prices independently | N/A — owner policy, not a parity bug | **Owner decision, separately gated — Option D is a proposal, not approval**; blocks M5 exit | Separate UD-10 decision (out of scope here) |
| **UD-11** — cart versioning/mutation | plan:195, §8; [BLOCKED.md](BLOCKED.md) UD-11 | No version/`If-Match`; last writer wins; item IDs regenerate | N/A — owner policy, not a parity bug | **Owner decision, separately gated — Option B is a proposal, not approval**; blocks M5 exit | Separate UD-11 decision (out of scope here) |

### 9.3 What plan review activates vs does not

- Plan review is the recorded gate for the **Q-1/Q-2/Q-3 and B-20.1/B-20.2 behavior changes** (plan §6.3 line 291: "B-20 does not require an owner policy decision per the roadmap, but the behavior change must be reviewed with this plan before implementation"). Approving the plan authorizes those reconciliations as scoped tasks; it does **not** authorize UD-10/UD-11 implementation, does **not** decide D-01, and does **not** authorize worker Phase 2.
- The plan's other contents (verification matrices, T08.1 baseline approach, exact-SHA evidence requirements, scope exclusions) are informational and already partially executed: T08.1 and T01 are completed; T02 completed at current contract; T03/T04/T05/T06/T07 have accepted reviewed scopes.
- M5 exit additionally requires UD-10/UD-11 decisions and the exact-SHA live matrix (plan §1 exit gate; [M5.md](milestones/M5.md):11). Live-PG authorization is already granted ([BLOCKED.md](BLOCKED.md) `M5-LIVE-PG`).

### 9.4 Alternatives

| Option | Meaning | Consequences |
|---|---|---|
| **A (recommended)** | Approve the plan as written; D-03/D-04A/D-04B reconciliations become authorized for implementation in their separately reviewed tasks | Unblocks T03 VAL-05, T04 Q-fixes, T07 Q-3 parity; no migration for any of them |
| **B** | Approve with modifications (owner lists changes) | Register and plan disposition records updated; tasks re-scoped before implementation |
| **C** | Reject/amend: keep Q/B-20 behaviors as accepted divergences | Contract of record must be amended explicitly; cross-stack parity claims withdrawn; T03/T04/T07 parity criteria cannot close |

### 9.5 Risks

- Approving the plan without deciding D-01/D-02 leaves those gates open — expected; they are independent.
- Rejecting the plan without recording accepted divergences leaves Q/B-20 blockers open indefinitely with no authorized path.

### 9.6 Owner decision record — D-05

**Disposition: APPROVED — Option A (owner, 2026-12-11): the M5 plan is accepted as written.**

| Sub-question | Owner response |
|---|---|
| Approve plan as written / approve with modifications / reject | **Approve as written** |
| If modifications: list them | None |

Effect: the `M5-PLAN-REVIEW` gate's review condition is satisfied by this disposition. The Q-1/Q-2 fixes and the D-03/D-04A/D-04B reconciliations are authorized to proceed as their separately reviewed implementation tasks ([Q-1](tasks/Q-1.md), [Q-2](tasks/Q-2.md), [Q-3](tasks/Q-3.md), [B-20.1](tasks/B-20.1.md), [B-20.2](tasks/B-20.2.md)). This disposition does **not** decide D-01 or D-02 (decided separately above), does **not** authorize UD-10/UD-11 implementation (still separately gated), and does not by itself close any blocker — blockers close only with evidence per [BLOCKED.md](BLOCKED.md)'s resolution procedure.

## 10. Cross-decision dependencies and sequencing

All dispositions below are now recorded (§11, 2026-12-11). The dependency structure remains the authoritative ordering for the activated implementation tasks.

```text
D-05 (M5 plan review)  ──activates──>  D-03 (Q-3) implementation
                       ──activates──>  D-04A (B-20.1) implementation
                       ──activates──>  D-04B (B-20.2) implementation
                       ──activates──>  Q-1 / Q-2 fixes (plan tasks, not separate register decisions)

D-01 (zero-total)      ──independent──>  D-02 (worker Phase 2)
   Option A/C: docs + focused tests, no behavior change
   Option B: behavior change → also route through plan review

D-02 (worker Phase 2)  ──independent──>  everything else (optional scope)

UD-10 / UD-11          ──separate owner decisions, NOT decided in this register──> block M5 exit
```

| Decision | Depends on | Unblocks when approved |
|---|---|---|
| D-01 | Nothing (Option B additionally needs plan review) | T07-ZERO-TOTAL disposition; zero-total focused tests |
| D-02 | Nothing | Optional Phase 2 scope (or formal gap acceptance) |
| D-03 | D-05 approval | Q-3 implementation task |
| D-04A | D-05 approval | B-20.1 implementation task |
| D-04B | D-05 approval | B-20.2 implementation task |
| D-05 | Nothing | Q-1/Q-2/Q-3/B-20 task authorization |

## 11. Consolidated owner decision worksheet

**All six dispositions were supplied by the owner on 2026-12-11.**

| Decision | Question (short) | Recommended | Owner disposition | Notes |
|---|---|---|---|---|
| **D-01** `T07-ZERO-TOTAL` | Final payable total > 0 (A) vs net item amount > 0 (B) vs A + fee-only semantics (C) | A — fee-only delivery valid, document it | **APPROVED — Option A** | Non-breaking; docs + focused tests ZT-A-01…12 only |
| **D-02** Worker expiry Phase 2 | Close at Phase 1 scope vs authorize assertions-only Phase 2 vs + contention/paging | A — accept Phase 1; record six gaps | **APPROVED — Option A** (close at Phase 1) | Six assertion-depth gaps recorded as known open items; no Phase 2 work |
| **D-03** Q-3 | Adopt plural `CART_ITEMS_UNAVAILABLE` contract | A — reconcile both paths | **APPROVED — reconcile** | Detail set approved exactly as specified in [Q-3.md](tasks/Q-3.md) |
| **D-04A** B-20.1 | Remove Rust-only exact-array half-and-half rule | A — remove; keep canonical checks | **APPROVED — remove** | No compatibility flag; no migration |
| **D-04B** B-20.2 | Validation lookup sees inactive rows; public display stays active-only | A — reconcile lookup | **APPROVED — reconcile** | Public menu unchanged; no migration |
| **D-05** M5 plan review | Approve the M5 plan (incl. proposed Q/B-20 reconciliations) | A — approve as written | **APPROVED — as written** | Activates Q-1/Q-2/Q-3/B-20.1/B-20.2 tasks; does not decide UD-10/UD-11 |

## 12. Explicitly unchanged items and preserved constraints

- **M5-T07 stays `IN_PROGRESS`** until its open gates close; nothing here marks it complete.
- **Preserved evidence:** CHK-01..06 independent ACCEPT records; stable workspace 155/0/90 across 49 groups; selected live 72/0; worker Phase 1 execution and reproduction reviews; all committed through `c277f88e40d7c133e70ef0e82b183de91798a1ff`.
- **ID discipline:** `T07-R-F01` = reviewer's P3 harness observation; `T07-ZERO-TOTAL` = the zero-total contract question.
- **Untouched paths:** application source, API behavior, migrations, and the untracked Android schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json`.
- **No commits/pushes** were made for this register; it is an untracked documentation addition until the owner directs otherwise.
- **Session discipline:** implementation sessions `w1:p1`/`w1:p5`, reviewer `w1:p2`, orchestrator `w1:p3` remain idle.
- **Stable toolchain:** migration to stable 1.100.1 is already owner-authorized and verified; not a decision here.
- **Still separately gated:** UD-10 (Option D is a proposal, not approval), UD-11 (Option B is a proposal, not approval), UD-06 (shared environments off limits), and any live execution beyond the already-authorized disposable environment.

## 13. Evidence index and status history

### Evidence index

| Decision | Primary evidence | Independent review |
|---|---|---|
| D-01 | [T07_ZERO_TOTAL_CONTRACT_DECISION.md](../reviews/T07_ZERO_TOTAL_CONTRACT_DECISION.md); checkout.rs:346-350; pricing.rs (core):160-165,202-221,223-227; CheckoutService.kt:213-220; PricingEngine.kt:75-97; 0001_core_schema.sql:317-321,428-455; outbox_dispatch.rs:57-105; capture.rs:110-128 | [T07_ZERO_TOTAL_CONTRACT_REVIEW.md](../reviews/T07_ZERO_TOTAL_CONTRACT_REVIEW.md) — ACCEPT |
| D-02 | [T07_EXPIRY_WORKER_EVIDENCE_PATH.md](../reviews/T07_EXPIRY_WORKER_EVIDENCE_PATH.md); [T07_EXPIRY_WORKER_PHASE1_EXECUTION.md](../reviews/T07_EXPIRY_WORKER_PHASE1_EXECUTION.md); expiry_sweep.rs:86,106-116,123,204-224 | [T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md](../reviews/T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md) — ACCEPT; [T07_EXPIRY_WORKER_PHASE1_REVIEW.md](../reviews/T07_EXPIRY_WORKER_PHASE1_REVIEW.md) — ACCEPT |
| D-03 | [Q3_B20_GAP_ANALYSIS.md](../reviews/Q3_B20_GAP_ANALYSIS.md); pricing.rs:70-76; checkout.rs:134; error.rs:46,92-94; contract.rs:916; [Q-3.md](tasks/Q-3.md) | [Q3_B20_GAP_REVIEW.md](../reviews/Q3_B20_GAP_REVIEW.md) — ACCEPT |
| D-04A | Plan §6.1 (line 217); cart.rs:517,410,497; pricing.rs:67; checkout.rs:130; [B-20.1.md](tasks/B-20.1.md) | [Q3_B20_GAP_REVIEW.md](../reviews/Q3_B20_GAP_REVIEW.md) — ACCEPT |
| D-04B | Plan §6.2 (line 254); cart.rs:204+; catalog.rs separate active-only queries; [B-20.2.md](tasks/B-20.2.md) | [Q3_B20_GAP_REVIEW.md](../reviews/Q3_B20_GAP_REVIEW.md) — ACCEPT |
| D-05 | [RUST_PORT_M5_COMMERCE_PLAN.md](../RUST_PORT_M5_COMMERCE_PLAN.md) lines 9, 171-199, 213-291, 295+, 349+; [BLOCKED.md](BLOCKED.md) M5-PLAN-REVIEW; [M5.md](milestones/M5.md):11,86-94 | Plan-level gate; no separate review required |

### Status history

| Date | Event |
|---|---|
| 2026-12-10 | Gate investigations completed and independently reviewed (zero-total, worker expiry Phase 1, Q-3/B-20 gap analysis); `T07-ZERO-TOTAL` ID collision reconciled; M5-T07 final combined verification passed (155/0/90 hermetic, 72/0 live). |
| 2026-12-11 | This owner decision register created (read-only; decisions D-01…D-05 presented for incremental owner disposition). |
| 2026-12-11 | **Owner recorded all six dispositions (§11): D-01 Option A, D-02 close at Phase 1, D-03 reconcile, D-04A remove, D-04B reconcile, D-05 plan approved as written.** No implementation started; M5-T07 remains `IN_PROGRESS`; roadmap status files (BLOCKED.md, TASK_INDEX.md, NEXT_TASK.md, PROJECT_STATUS.md, M5.md) are to be updated only with evidence as each activated task completes. Register remains uncommitted. |
| 2026-12-11 | **D-03/Q-3 accepted.** Implementation `4eadf47`, independent **ACCEPT** `03865ff`, final hermetic **155/0/93 across 50 groups**, focused live **12/0**. B-20.2 implementation is under independent review; B-20.1/Q-1/Q-2 are ready; D-01 documentation/tests remain pending. M5-T07 remains `IN_PROGRESS`; UD-10/UD-11 and worker Phase 2 remain untouched. |
| 2026-12-11 | **D-04B/B-20.2 accepted.** Correction `91d11a` resolved all initial-review findings; independent re-review **ACCEPT** `a119fcdc`; merge `fe8ac50`; final hermetic **155/0/95 across 51 groups**, selected live **33/0**. B-20.1 is next; D-01 documentation/tests remain pending. M5-T07 remains `IN_PROGRESS`. |
| 2026-12-12 | **D-04A/B-20.1 accepted.** Implementation `f14f97b`; independent review **ACCEPT WITH LIMITATIONS** `4595c1a` with three retained P3 records; merge `750f061`; final hermetic **155/0/99 across 52 groups**, selected live **37/0**. VAL-05 and M5-T03 are complete. D-01 is committed on `m5-d01-impl` pending independent review. M5-T07 remains `IN_PROGRESS`; UD-10/UD-11 and worker Phase 2 remain untouched. |
| 2026-12-12 | **D-01/T07-ZERO-TOTAL accepted.** Implementation `b4a6a1a`; independent review **ACCEPT** `6cae44d`; merge `7e1d06e`; final hermetic **155/0/105 across 53 groups**, selected live **43/0**. No production behavior changed. M5-T07 remains `IN_PROGRESS` only for UD-10; Q-1/Q-2 are ready and require an owner scheduling decision; UD-11 and worker Phase 2 remain untouched. |
| 2026-12-13 | **Q-1 accepted under D-05.** Implementation `d83f2e6`; independent review **ACCEPT** `3d2dcaa`; integration merge `14e79f0`; final hermetic **155/0/108 across 54 groups**, selected live **46/0**. Q-2 is next; UD-10/UD-11 and worker Phase 2 remain untouched. |
| 2026-12-13 | **Q-2 accepted under D-05.** Implementation `fb8e6b2`; independent review **ACCEPT** `d1d1917`; integration merge `9be12ad`; final hermetic **155/0/109 across 55 groups**, selected live **47/0**. All Q/B-20 parity reconciliations are complete; documentation/lifecycle reconciliation and T08.2 planning are next. UD-10/UD-11 and worker Phase 2 remain untouched. |
| 2026-12-14 | **T08.2 accepted.** Exact-SHA matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` passed static/hermetic **155 passed / 0 failed / 114 ignored across 56 groups** and live **97 passed / 0 failed**. Independent review **ACCEPT** reproduced the matrix with no P0/P1/P2 findings and four P3 records. All 48 routes have evidence or explicit blocked limitations. UD-10/UD-11 and worker Phase 2 remain untouched. |
| 2026-12-14 | **Owner accepted M5 for exit at current scope** in [M5_OWNER_ACCEPTANCE.md](../reviews/M5_OWNER_ACCEPTANCE.md). Acceptance records implementation and verification evidence at this scope; UD-10/UD-11, CPN-05/SLOT-04, and committed-COD cancellation treatment remain open limitations, not completed criteria. Next follow-up decisions: UD-10/UD-11, optional expiry-release assertions, and committed-COD coupon treatment. |
| 2026-12-14 | **UD-10 Option D accepted** with the proposed defaults (single authoritative route, opaque ID + canonical hash/generation, fixed TTL, user/cart/item-set binding, stale `409` with fresh quote, optional checkout verification, stateless/no table). **UD-11 Option B accepted** with proposed defaults (server IDs canonical, modifier-inclusive signature, cart version/`If-Match`, stale `409` with fresh cart, mutation response, local-only undo, PUT-only route, optional precondition during adoption). UD-11's additive version column requires separate migration approval. |
| 2026-12-14 | **Additive cart-version column migration authorized** for UD-11 Option B. The authorization permits exactly one new additive migration that only adds a cart version column; existing migrations remain immutable; execution is forward-only with rollback evidence. Durable server undo, new mutation routes, and mandatory preconditions before rollout approval remain unauthorized. UD-11 is `READY` for scoped implementation planning; no implementation has started. |
| 2026-12-14 | **UD-10 scoped implementation plan approved as written** ([UD10_IMPLEMENTATION_PLAN.md](../reviews/UD10_IMPLEMENTATION_PLAN.md)), including all six confirm-or-amend parameters: 900 s fixed TTL, `X-Quote-Token` checkout header, `400 QUOTE_INVALID` on malformed/foreign tokens, strict cart-binding invalidation, `jwt_secret` reuse, and a `409 QUOTE_STALE` body embedding a fresh quote. Implementation, independent review, and integration are authorized under the established protocol. |
| 2026-12-14 | **UD-10 Option D implemented, independently reviewed, and integrated.** Implementation `1c0266fd96ef7b3a098d75fe9b630c11bf33ba9e`; independent review **ACCEPT** with no P0/P1 findings and two retained P3 records; integration merge `127ca1b56c0935eb61a0be323e2ca9cdc50caacb`; merged verification: fmt/Clippy clean, hermetic **158/0/124**, live UD-10 suite **10/0** plus green regressions. QUOTE-04 is resolved; **M5-T04 and M5-T07 are `COMPLETED`**. Evidence: [M5_UD10_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_UD10_ACCEPTANCE_AND_VERIFICATION.md) and [M5_UD10_INDEPENDENT_REVIEW.md](../reviews/M5_UD10_INDEPENDENT_REVIEW.md). Remaining M5 owner-decision work: UD-11 scoped implementation planning. |
| 2026-12-15 | **UD-11 scoped implementation plan approved as written** ([UD11_IMPLEMENTATION_PLAN.md](../reviews/UD11_IMPLEMENTATION_PLAN.md)), including all six confirm-or-amend parameters: cart version starts at 1 (0 = no persisted cart), strong quoted `"<version>"` ETag, `409 CART_VERSION_CONFLICT` embedding the fresh cart, per-line signatures exposed on GET items and the mutation mapping, first-occurrence client-correlation semantics after merge, and additive `version`/`signature` fields on the validate response. The authorized additive `0012_cart_version_column.sql` migration, forward-only with documented rollback evidence, is part of the approved scope. Durable undo, new routes, mandatory preconditions, and per-line versions remain unauthorized. |
| 2026-12-15 | **UD-11 Option B implemented, independently reviewed, and integrated.** Implementation `dcdcba2d5fd4be62d617703563b4a9c735f2dfed` with review correction `4d092de6e3a92949d7299a25aad27e59e2cd7a07`; independent review **ACCEPT** with no P0/P1 findings (single P2 and one P3 resolved pre-integration; two P3 records retained); integration merge `47633642d54109593a387767bda192d8f0529f5e`; merged verification: fmt/Clippy clean, hermetic **160/0/135**, live UD-11 suite **11/0** plus green regressions, zero leftover test DBs. The recorded plan deviation (PUT keeps the accepted 200 status instead of the plan-text 201) is documented. With UD-10, all UD owner-decision implementations in M5 are complete. Evidence: [M5_UD11_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_UD11_ACCEPTANCE_AND_VERIFICATION.md) and [M5_UD11_INDEPENDENT_REVIEW.md](../reviews/M5_UD11_INDEPENDENT_REVIEW.md). |
| 2026-12-15 | **Bounded CPN-05/SLOT-04 expiry-release scope authorized, implemented, independently reviewed, and integrated.** Owner authorization was bounded and test-only. Implementor A changed only `rust/crates/pizzora-workers/tests/pg18_workers.rs` (**48 added / 0 deleted**); assertions cover coupon reservation `EXPIRED`/`expires_at NULL`, unchanged `usage_count=0`, scheduled-slot reservation `EXPIRED`/`expires_at NULL`, and the scoped `EXPIRE_RELEASE` ledger row `0`/`-200`, with the existing slot decrement assertion unchanged. Independent review first **REJECT**ed persisted disposable DB URI/password and test JWT in the implementation report; the report was redacted without changing the patch, and independent re-review was **ACCEPT**. Review evidence: focused expiry live **1/0** (3 filtered), full workers live **4/0**, hermetic workers **4/0 with 4 ignored**, targeted Clippy PASS, local stable 1.100.1. Orchestrator verification at `57431b4`: fmt PASS, workspace Clippy PASS, hermetic workspace **160/0/135**, selected serial live regressions workers 4/0, coupons 4/0, delivery 5/0, checkout lifecycle 2/0, zero-total 6/0 (**21/0**); current-run leftover `pizzora_it_8c2a2a89ab0c` dropped by exact name with final zero. Worker Phase 2, order version/status-history/audit, contention/paging, and committed-COD behavior remain not covered/not authorized. Evidence: [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md), [M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md](../reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md), and [M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md](../reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md). |
| 2026-12-16 | **M5-T08 final parent consolidation authorized, executed, and completed at `891748b`.** Owner authorization was parent-level consolidation and exact-HEAD verification, not feature work or broader owner acceptance. Commit `891748b3025d051cb154b2da64c67c4885cc099c` contains only the reviewed VAL-03 correction `rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs` (**21/2**) and its ACCEPT review. The helper pins UD-11's PUT-only additive `mutation` object, its absence on GET, removal of only that key, and exact remaining-body equality. Exact-HEAD gates: fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **160/0/135**. Final serial live matrix at the same HEAD passed **118/0**, including catalog 5, cart core 2, cart persistence/concurrency 2, cart validation 3, coupons 4, delivery 5, quote core 2, quote/checkout consistency 3, checkout idempotency residue 3, checkout inventory race 3, checkout lifecycle 2, checkout snapshots 4, Phase 8 6, Q-1 3, Q-2 1, Q-3 3, B-20.1 4, B-20.2 2, zero-total 6, inventory/recipe 5, HTTP contracts 17, VAL-03 legacy 1, VAL-03 Phase 8 1, VAL-04 4, UD-10 10, UD-11 11, workers 4, capture/webhook 1, and retry 1. The 135 hermetic ignored tests were not passing. Environment: loopback disposable PG 18.7 at `127.0.0.1:5432`, admin DB `pizzora_admin`, zero preflight test DBs/non-idle sessions; final current-run leftover `pizzora_it_c81d91030dc2` dropped exact-name with final zero. Operational failures were preserved: rustfmt/clippy component installation was environment-only; first live attempt failed before DB creation from empty `DATABASE_URL`; second live attempt reached UD-10 L05 and failed `400 QUOTE_INVALID` versus `409 QUOTE_STALE` because `JWT_SECRET` was set when UD-10 requires no/default secret, with DB `pizzora_it_2b0570f36b13` verified/dropped; stale unrelated `pizzora_it_a819ad720744` was verified and dropped. CI-pinned 1.88.0 was NOT EXECUTED. Live HTTPS remote matched `891748b`. Broader M5 owner acceptance remains separate. Evidence: [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md). |

## 14. 2026-12-15 bounded CPN-05/SLOT-04 follow-up addendum

This addendum does not amend D-01 through D-05 or retroactively widen their approvals.

- **Authorization:** the owner separately authorized a bounded, test-only CPN-05/SLOT-04 expiry-release scope on 2026-12-15. It was not Worker Expiry Phase 2 under D-02 and did not reopen that decision.
- **Completed:** the scoped workers-test assertions, redaction correction, independent re-review **ACCEPT**, and integration at `57431b4d52c1596430992a7b7372a993a641490e`.
- **Effect:** CPN-05 and SLOT-04 are completed for the newly authorized expiry-release assertions plus already-accepted prior lifecycle evidence; [M5-T05](tasks/M5-T05.md) and [M5-T06](tasks/M5-T06.md) are `COMPLETED` on that combined basis.
- **Still open:** committed-COD cancellation coupon treatment; broader M5 exit/owner acceptance; Worker Phase 2; order version/status-history/audit assertions; multi-worker contention; and paging. None becomes authorized by this addendum.
- **Broader owner acceptance:** separate from this bounded completion and from the 2026-12-14 current-scope acceptance.
- **Primary evidence:** [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md).

## 15. 2026-12-16 M5-T08 final parent consolidation record

This section records the owner's 2026-12-16 authorization for parent-level consolidation and exact-HEAD verification. It does not amend D-01 through D-05, authorize feature work, authorize Worker Phase 2, or broaden the 2026-12-14 current-scope owner acceptance.

- **Authorization:** execute final M5-T08 parent-level consolidation at the latest verified HEAD, reconcile T01–T07 and T08.1/T08.2, verify UD-10/UD-11 integration/acceptance and authorized CPN-05/SLOT-04 completion, perform exact-HEAD final verification, obtain independent review of the VAL-03 correction, produce a consolidated parent report, and mark M5-T08 complete only if criteria passed.
- **Correction:** commit `891748b3025d051cb154b2da64c67c4885cc099c` contains only the test-only VAL-03 correction (**21/2**) and its ACCEPT review. The helper pins UD-11's PUT-only additive `mutation` object and exact remaining-body equality.
- **Final verification:** at `891748b`, fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **160/0/135**, and final serial live matrix **118/0** under loopback disposable PostgreSQL 18.7 with verified current-run cleanup.
- **Effect:** [M5-T08](tasks/M5-T08.md) is `COMPLETED`; all 17 current M5 tasks are completed at the roadmap-evidence level. Broader M5 exit/owner acceptance remains separate.
- **Still open:** broader M5 owner acceptance; committed-COD cancellation coupon treatment; Worker Phase 2; order version/status-history/audit assertions; multi-worker contention; and paging. No task becomes `READY`.
- **Primary evidence:** [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md).
