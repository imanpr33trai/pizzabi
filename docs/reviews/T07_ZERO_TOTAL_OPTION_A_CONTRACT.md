# T07-ZERO-TOTAL — Accepted Option A Contract Record

- **Decision:** D-01 / `T07-ZERO-TOTAL`, **Option A approved by the owner on 2026-12-11**.
- **Authority:** `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§4.6 and 11.
- **Implementation base:** `47b6968932bc58754538401cb16cffc787bdc4d9`.
- **Scope:** accepted-contract documentation and focused tests only. **No production behavior change is authorized or needed.**
- **Verification status:** focused implementation evidence is recorded separately in `T07_ZERO_TOTAL_OPTION_A_TEST_EVIDENCE.md`; independent acceptance is not claimed here.

## 1. Final payable-total rule

Checkout rejects **if and only if**:

```text
final_payable_total =
  (subtotal_paise - discount_paise)
  + delivery_fee_paise
  + tax_paise

final_payable_total <= 0
```

The guard remains after delivery-fee and tax assembly. A fully discounted delivery basket with a positive serviceable delivery fee is a valid fee-only, positive-payable order. A fully discounted pickup or any final total of zero returns `422 ZERO_ORDER_TOTAL`. Payment and attempt rows therefore always have a strictly positive amount.

The pricing quote remains stateless and has **no zero-total guard**. For the same full-discount delivery inputs, it returns the fee-only breakdown consistently with checkout.

Delivery-minimum enforcement is a distinct rule: it uses the **pre-discount item subtotal**. A cart below that minimum returns `DELIVERY_MIN_ORDER_NOT_MET` even when a coupon would otherwise reduce the basket to zero net item amount.

## 2. Approved behavior and focused coverage map

All focused cases are in `rust/crates/pizzora-api/tests/pg18_m5_zero_total.rs`, use fresh disposable databases, and restrict Razorpay activity to the in-memory gateway.

| ID | Approved expectation | Focused test / assertion |
|---|---|---|
| ZT-A-01 | Full-discount delivery, fee 4000, COD: 201, total/payment/attempt 4000, `PLACED`, inventory committed | `pg18_m5_zt_a01_a07_a10_fee_only_cod_lifecycle_and_replay` — exact order arithmetic, status, payment/attempt rows, and two committed recipe reservations |
| ZT-A-02 | Same with Razorpay: 201, `PENDING_PAYMENT`, payment/attempt/outbox 4000, no synchronous gateway call | `pg18_m5_zt_a02_a08_a10_fee_only_razorpay_cancel_and_replay` — exact rows and outbox amount; `created_orders()` remains empty |
| ZT-A-03 | Full-discount delivery with fee 0: `422 ZERO_ORDER_TOTAL`, no residue | `pg18_m5_zt_a03_a04_zero_total_rejections_leave_no_residue` — COD and Razorpay, exact error and zero order/payment/attempt/inventory/coupon/slot/outbox residue |
| ZT-A-04 | Full-discount pickup: rejected for either method with no residue | Same test — COD and Razorpay with the same complete residue checks |
| ZT-A-05 | Partial-discount delivery accepted with correct totals | `pg18_m5_zt_a05_a06_partial_discount_delivery_and_pickup` — subtotal 40000, discount 10000, fee 4000, tax 1500, total/payment 35500 |
| ZT-A-06 | Partial-discount pickup accepted with correct totals | Same test — subtotal 40000, discount 10000, fee 0, tax 1500, total/payment 31500 |
| ZT-A-07 | Fee-only COD cancellation follows committed lifecycle restoration | `pg18_m5_zt_a01_a07_a10_fee_only_cod_lifecycle_and_replay` — order/payment/attempt cancelled, inventory `RESTORED`, on-hand quantities restored, `CANCEL_RESTORE` ledger, slot `RELEASED`; current COD lifecycle keeps the committed coupon redeemed |
| ZT-A-08 | Fee-only Razorpay cancellation releases active lifecycle state | `pg18_m5_zt_a02_a08_a10_fee_only_razorpay_cancel_and_replay` — order/payment/attempt cancelled, inventory/coupon/slot `RELEASED`, reserved counts and coupon usage return to zero |
| ZT-A-09 | In-memory capture of exactly 4000; supplied mismatch rejected | `pg18_m5_zt_a09_fee_only_in_memory_capture_and_mismatch` — outbox and gateway order 4000, supplied 3999 returns `PAYMENT_AMOUNT_MISMATCH`, supplied 4000 captures exactly 4000 and commits lifecycle state |
| ZT-A-10 | Same-key replay after acceptance and after cancellation: 200, same order, no duplicate | Both lifecycle tests assert accepted and terminal replays; COD also asserts changed-payload `IDEMPOTENCY_CONFLICT` and one order/payment/attempt |
| ZT-A-11 | Fee-only quote total 4000; no quote zero-total guard | `pg18_m5_zt_a11_a12_quote_and_pre_discount_delivery_minimum` — 200 quote with exact 4000 total and no persisted checkout/coupon residue |
| ZT-A-12 | Below-minimum full-discount delivery returns `DELIVERY_MIN_ORDER_NOT_MET` on pre-discount subtotal | Same test — zone minimum raised to 50000 above the 40000 pre-discount subtotal; exact error/detail and no residue |

## 3. Lifecycle notes

- COD checkout commits inventory immediately; cancellation restores committed quantities and records `CANCEL_RESTORE`. The existing COD lifecycle leaves the already-committed coupon redemption committed; the focused test records that behavior rather than inventing a coupon-release rule.
- Pending Razorpay checkout reserves inventory/coupon/slot without committing them. Cancellation releases all three and leaves the order/payment/attempt cancelled.
- Capturing a fee-only Razorpay order transitions it to `PLACED`, captures exactly 4000, and commits inventory/coupon/slot through the existing payment lifecycle.
- No real-money or external provider call is used in any case.

## 4. Boundary

This record does not authorize changes to production code, B-20.1, Q-1/Q-2, UD-10/UD-11, worker Phase 2, migrations, Android, or shared roadmap status files. Shared roadmap consolidation remains orchestrator-owned.
