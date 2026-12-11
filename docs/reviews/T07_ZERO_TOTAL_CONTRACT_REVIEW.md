# Independent Review — Agent B's T07-ZERO-TOTAL Contract Decision Investigation

- **Reviewer:** Session 2 (w1:p2), independent reviewer (not the author; not self-approved)
- **Review date:** 2026-12-10 (source/documentation verification only; no live DB, no implementation or report modification)
- **Investigation under review:** `docs/reviews/T07_ZERO_TOTAL_CONTRACT_DECISION.md` (Agent B, HEAD `2b98443403f747a6a2e69cbb0a60e99efdb41c5b` — the current HEAD)
- **Verdict scope:** accuracy of the investigation's source evidence, behavior matrix, contract-fact/unknown separation, Option descriptions, and the framing as an owner decision. This review **does not decide the contract** and does not approve any option.

## Verdict

**ACCEPT.** Every substantive claim in Agent B's brief was independently verified against the current checkout/pricing implementation, the payment/outbox/capture paths, the migrations, the existing documentation, and the Kotlin checkout (read-only, for the cross-runtime parity claim). The behavior matrix is arithmetically correct, the fact/unknown separation is accurate, **no accepted pre-/post-fee contract rule exists anywhere in the repository or the Kotlin stack** (exhaustively searched), Option A is accurately described as the current cross-runtime behavior requiring explicit owner confirmation (not framed as already accepted), and the recommendation is correctly withheld from self-approval. No corrections to the proposal are required.

## Verified evidence (each claim checked against source)

### 1. Rust checkout behavior — verified

| Agent B claim | Verification |
|---|---|
| Delivery fee starts at zero (`checkout.rs:139`) | Verified: `let mut delivery_fee_paise: i64 = 0;` |
| Serviceable zone assigns `delivery_fee_paise` (`:181-208`) | Verified: active-only zone lookup selecting `min_order_paise, delivery_fee_paise`, `ZONE_UNSERVICEABLE` otherwise |
| Coupon validated against the **item subtotal**, not the final total (`:313-329`) | Verified: `validate_coupon_for_quote(&mut tx, code, customer_id, evaluated.subtotal_paise)` |
| Pricing engine called with priced lines + fee (`:340-345`) | Verified |
| **Only** zero-total guard: `breakdown.total_paise <= 0` → 422 `ZERO_ORDER_TOTAL` (`:346-350`) | Verified at `checkout.rs:346-351` — and confirmed it is the only such guard |
| Discount capped to item subtotal (`pricing.rs:160-165`) | Verified: `after_max_cap.min(subtotal_paise).max(0)` |
| Tax computed from taxable net **item** amount before fee (`pricing.rs:202-221`) | Verified: `tax_paise = Money::bps_of(taxable_amount_paise, gst_bps)` where `taxable_amount_paise` is derived from item subtotals minus discount, before fee |
| `net_items_total` + fee + tax = final total (`pricing.rs:223-227`) | Verified: `net_items_total = (subtotal - discount).max(0)`; `total = net_items_total + delivery_fee + tax` |
| Fee-only delivery arithmetic (80,000 − 80,000 + 4,000, tax 0 → total 4,000 accepted; pickup total 0 → guard fires) | Verified by the engine arithmetic plus the independently reproduced live observation recorded in `M5_CHK_02_05_IMPLEMENTATION_REPORT.md` §3.3 and my prior CHK-02/05 review |

### 2. Cross-runtime parity (Kotlin, read-only verification) — verified

- `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt` (~:213-220): `PricingEngine.calculateQuote(..., deliveryFeePaise, ...)` followed by `if (breakdown.totalPaise <= 0L) throw UnprocessableEntityException("ZERO_ORDER_TOTAL", "Payable order total must be greater than zero.")` — the identical post-fee final-total guard, exactly as cited.
- `shared/contracts/src/main/kotlin/com/pizzora/contracts/PricingEngine.kt:75-97`: `netItemsTotal` then `totalPaise = netItemsTotal + deliveryFeePaise + taxPaise` — identical arithmetic (HALF_UP proportional taxable allocation; the Rust engine's proportional branch matches).

Agent B's parity claim ("current cross-runtime behavior, not an accepted policy decision") is accurate.

### 3. Quote path — verified

`services/pricing.rs` quote response returns `breakdown.total_paise` with **no zero-total guard** (grep confirms none exists), so a fee-only delivery quote shows total 4,000 and checkout accepts the same total — quote and checkout are aligned for this case, exactly as §1.3 states.

### 4. Test-coverage-gap claim — verified

The live CHK-02 zero-total case (`pg18_m5_checkout_validation_snapshots.rs:830-861`, reviewed by me previously) exercises zero-total **only through pickup** plus a subtotal-capped full coupon; no test asserts full-discount delivery with a positive fee. The gap statement is accurate.

### 5. Payment/persistence constraints — verified

- `orders.total_paise >= 0` (non-negative; zero representable at the schema level): `0001_core_schema.sql` orders block.
- `payments.amount_paise > 0` and `payment_attempts.amount_paise > 0`: `0001_core_schema.sql` payments/attempts blocks — a zero final total could not be written as a payable attempt.
- Checkout writes `breakdown.total_paise` into payments, attempts, and the `PAYMENT_GATEWAY_ORDER_REQUESTED` outbox payload (`checkout.rs:645,660,682`).
- Outbox dispatch dead-letters non-positive amounts before any gateway call and calls `create_order(amount_paise, ...)` only for positive amounts (`outbox_dispatch.rs:57-105`).
- Capture defaults to the stored attempt amount and rejects a supplied mismatch (`capture.rs:110-128`).
- Delivery fee is validated non-negative by the engine (`pricing.rs:180-182`), confirming the matrix row that a negative fee is unreachable.

Agent B's conclusion — "a zero final total would violate the payment amount constraints and cannot be represented as a payable attempt" — is correct.

### 6. Documentation facts vs unknowns — verified

- `tasks/M5-T07.md:23,28`: "zero total" is named as a validation case with **no pre-/post-fee basis** — verified verbatim.
- `RUST_PORT_M5_COMMERCE_PLAN.md:454,734`: "zero total" listed without the rule — verified.
- `RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md:141`: `ZERO_ORDER_TOTAL` listed as an error code without arithmetic basis — verified.
- `roadmap/BLOCKED.md:17`: `T07-ZERO-TOTAL` registered with "The reviewed evidence does not identify an accepted-contract rule stating whether the…" — verified.
- **Exhaustive search:** no document in `docs/` (including `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`) and no Kotlin source states a pre-/post-fee basis for `ZERO_ORDER_TOTAL`. The only occurrences are the baseline error-code list, the plan scenario lists, and the Kotlin implementation itself. Agent B's central "no accepted rule found" claim is fully verified.

### 7. Option descriptions — verified as accurate

- **Option A** is accurately described: require `final_payable_total > 0` (the current cross-runtime behavior), with fee-only delivery explicitly documented as valid. It is presented as a **recommendation requiring owner confirmation**, not as an already-accepted rule.
- **Option B** (net item amount `> 0`) correctly identifies the cross-runtime break (Kotlin would need the same change or the stacks diverge) and the quote-behavior question.
- **Option C** (A plus first-class fee-only semantics) is correctly distinguished from A by the explicit documentation/classification surface.
- The proposed guard formula in §5 matches the engine's actual assembly order (net items + fee + tax, guard after assembly).

### 8. Additional corroborating evidence found by this review (beyond the brief)

- The min-order check uses the **pre-discount item subtotal**: `if evaluated.subtotal_paise < min_order_paise` (`checkout.rs:198`), confirming matrix row ZT-A-12 — a full-discount cart below the zone minimum fails `DELIVERY_MIN_ORDER_NOT_MET` on the pre-discount basis, distinct from the zero-total question.
- The COD fee-only row of the behavior matrix ("inventory is committed and cancellation restoration applies as for other COD orders") is consistent with the verified CHK-06 COD restoration path (`COMMITTED` → `RESTORED`, `CANCEL_RESTORE` ledger rows) reviewed in `M5_T07_CHK03_06_INDEPENDENT_REVIEW.md`.

## Findings

| ID | Severity | Finding | Owner / action |
|---|---|---|---|
| ZT-R-F01 | info | Citation precision: a few line references are off by a few lines (e.g., `PAYMENT_WINDOW`-adjacent drift is not in this brief; the zero-total guard spans `checkout.rs:346-351` vs cited `:346-350`; `runtime.rs`/`main.rs` citations in the companion expiry brief drift similarly). All substantive references resolve correctly. | None required. |
| ZT-R-F02 | info | The brief's §1.4 could also cite that the accepted fee-only delivery behavior was live-reproduced in the CHK-02/05 package's initial run (recorded in `M5_CHK_02_05_IMPLEMENTATION_REPORT.md` §3.3) — Agent B references the reproduction indirectly ("independently reproduced observation"); the citation is implicit but the evidence exists. | None required. |
| ZT-R-F03 | info | The proposed test matrix ZT-A-01..12 is feasible with existing in-memory gateway/worker seams and the verified CHK-03/CHK-06 lifecycle machinery (inventory commit/restore, slot release, capture mismatch) — no new harness requirement was identified. | None required. |

No P0/P1/P2 findings; **no corrections to the proposal are required**. The brief does not modify behavior, does not self-approve, and correctly routes the decision to the owner.

## Owner decisions required (unchanged from the brief; restated for the orchestrator)

1. **Option A:** confirm final payable total `> 0`; fee-only delivery is valid (current cross-runtime behavior; minimal blast radius).
2. **Option B:** require net item amount `> 0`; fee-only delivery invalid (breaking cross-runtime change; requires the error contract and quote-behavior definition).
3. **Option C:** Option A plus explicit first-class fee-only semantics (documentation/reporting visibility decision).

Any choice must pass the M5 plan review and, per the brief's own boundary, be accompanied by the corresponding focused tests before implementation. Until decided, `T07-ZERO-TOTAL` remains the correct open registration in `BLOCKED.md`.

## Boundary statement

This review verified the investigation only. It made no live-DB access, no implementation/report modification, and renders no contract decision.
