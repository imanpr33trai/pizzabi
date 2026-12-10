# T07-ZERO-TOTAL Contract Decision Brief

| Field | Value |
|---|---|
| Investigation HEAD | `2b98443403f747a6a2e69cbb0a60e99efdb41c5b` |
| Scope | **Read-only contract investigation; no production/test/roadmap change and no database access** |
| Status | **OPEN — OWNER DECISION REQUIRED** |
| Recommendation | **Option A: require the final payable total (`subtotal - discount + delivery fee + tax`) to be `> 0`, while explicitly documenting positive fee-only delivery as valid** |
| Not claimed | No accepted pre-/post-fee contract rule was found; this recommendation is not self-approved |

## 1. Observed source evidence

### 1.1 Rust checkout behavior at HEAD

1. Checkout starts delivery fee at zero: `rust/crates/pizzora-api/src/services/checkout.rs:139`.
2. For a serviceable delivery address, checkout loads the active zone and assigns `delivery_fee_paise` from that zone: `rust/crates/pizzora-api/src/services/checkout.rs:181-208`.
3. The coupon is validated against the item subtotal, not the final total: `rust/crates/pizzora-api/src/services/checkout.rs:313-329`.
4. The pricing engine is called with those priced lines and the delivery fee: `rust/crates/pizzora-api/src/services/checkout.rs:340-345`.
5. The only zero-total guard is after that call: `if breakdown.total_paise <= 0` → `422 ZERO_ORDER_TOTAL`; `rust/crates/pizzora-api/src/services/checkout.rs:346-350`.

The shared pricing calculation explains the observed arithmetic:

- Coupon discount is capped to the item subtotal: `rust/crates/pizzora-core/src/pricing.rs:160-165`.
- Tax is computed from the taxable net item amount, before delivery fee: `rust/crates/pizzora-core/src/pricing.rs:202-221`.
- The engine computes `net_items_total = subtotal - discount`, then adds delivery fee and tax to make the final total: `rust/crates/pizzora-core/src/pricing.rs:223-227`.

Therefore, with subtotal `80000`, discount `80000`, delivery fee `4000`, and taxable net amount `0`, tax is `0` and final total is `4000`. The checkout guard sees `4000 > 0`, so the order is accepted. With pickup, delivery fee is zero, final total is zero, and `ZERO_ORDER_TOTAL` is returned. This matches the independently reproduced observation.

### 1.2 Current checkout source parity

The Kotlin checkout has the same ordering:

- It calculates the quote with the delivery fee: `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt:213-218`.
- It then rejects only `breakdown.totalPaise <= 0` with `ZERO_ORDER_TOTAL` and message “Payable order total must be greater than zero”: `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt:219-220`.
- The shared Kotlin pricing engine computes the same final total after `netItemsTotal`, delivery fee, and tax: `shared/contracts/src/main/kotlin/com/pizzora/contracts/PricingEngine.kt:75-97`.

This establishes current cross-runtime behavior, not an accepted policy decision.

### 1.3 Pricing quote behavior

The pricing quote returns the same final-total arithmetic and has no zero-total guard. It returns the breakdown, including fee-only positive totals: `rust/crates/pizzora-api/src/services/pricing.rs:230-258`. Thus a full-discount delivery quote with fee `4000` shows total `4000`; checkout accepts the same total. The separately tracked Q-1 quote-minimum gap is unrelated to this zero-total decision.

### 1.4 Current tests

The Rust live CHK-02 test exercises zero-total only through pickup plus a subtotal-capped full coupon: `rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs:830-861`. No discovered test asserts full-discount delivery with a positive delivery fee. Therefore the fee-only delivery behavior is source-proven and independently reproduced, but not covered by a positive contract test.

### 1.5 Payment/persistence constraints and provider paths

- `orders.total_paise` may be zero or positive (`>= 0`): `rust/crates/pizzora-db/migrations/0001_core_schema.sql:317-321`.
- `payments.amount_paise` and `payment_attempts.amount_paise` must be strictly positive (`> 0`): `rust/crates/pizzora-db/migrations/0001_core_schema.sql:428-455`.
- Checkout writes the final total into payments and attempts: `rust/crates/pizzora-api/src/services/checkout.rs:640-675`.
- Razorpay checkout does not synchronously call the external gateway; it writes a `PAYMENT_GATEWAY_ORDER_REQUESTED` outbox event containing the final total: `rust/crates/pizzora-api/src/services/checkout.rs:676-694`.
- Outbox dispatch rejects non-positive amounts before calling the gateway and calls `create_order(amount_paise, ...)` only for `amount_paise > 0`: `rust/crates/pizzora-payments/src/outbox_dispatch.rs:57-105`.
- Razorpay capture defaults to the stored attempt amount and rejects a supplied amount that differs from `payment.amount_paise`: `rust/crates/pizzora-payments/src/capture.rs:110-128`.

Under the current final-total guard, a fee-only delivery has positive payment/attempt/outbox amounts (`4000`), so these paths remain coherent. A zero final total would violate the payment amount constraints and cannot be represented as a payable attempt.

## 2. Behavior matrix

All rows assume an otherwise valid cart, catalog, address/zone state, and coupon eligibility. “Net item amount” means `subtotal - discount`.

| Fulfillment | Net item amount | Delivery fee | Final total | Current result | COD implication | Razorpay implication |
|---|---:|---:|---:|---|---|---|
| Pickup | `> 0` | `0` | `> 0` | Accepted | `PLACED`; positive COD attempt | `PENDING_PAYMENT`; positive gateway request/capture amount |
| Pickup | `0` | `0` | `0` | `422 ZERO_ORDER_TOTAL`; no order/residue | Rejected before order/payment | Rejected before order/payment |
| Delivery | `> 0` | `> 0` | `> 0` | Accepted | Normal positive-total COD order | Normal positive-total Razorpay order |
| Delivery | `0` | `> 0` | `> 0` | **Accepted fee-only order** | `PLACED`; payment/attempt amount equals delivery fee; inventory is committed and cancellation restoration applies as for other COD orders | `PENDING_PAYMENT`; outbox amount equals delivery fee; later gateway order/capture can be for the fee |
| Delivery | `0` | `0` | `0` | `422 ZERO_ORDER_TOTAL`; no order/residue | Rejected before order/payment | Rejected before order/payment |
| Either | `0` | `< 0` | Not representable | Not reachable | Delivery fee is validated non-negative | Same |

The current code does not distinguish delivery fee-only orders by method. COD and Razorpay branch only after the same pricing and zero-total guard.

## 3. Explicit contract facts versus unknowns

### 3.1 Confirmed facts

- The accepted task language names `ZERO_ORDER_TOTAL` as a checkout validation case, but does not define its basis: `docs/roadmap/tasks/M5-T07.md:23` and `docs/roadmap/tasks/M5-T07.md:28`.
- The M5 plan similarly lists “zero total” without a pre-/post-fee rule: `docs/RUST_PORT_M5_COMMERCE_PLAN.md:454` and `docs/RUST_PORT_M5_COMMERCE_PLAN.md:734`.
- The T08.1 baseline records `ZERO_ORDER_TOTAL` as a checkout error code, but not the arithmetic basis: `docs/RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md:141`.
- The open roadmap record `T07-ZERO-TOTAL` correctly states that no accepted-contract rule identifying pre-/post-fee application was found: `docs/roadmap/BLOCKED.md:17`.
- Current Rust and Kotlin checkout both apply the guard to `breakdown.total_paise` after delivery fee is included.
- Current Rust and Kotlin pricing both cap item discount to subtotal and add delivery fee after the discounted item amount.
- Current payment persistence requires strictly positive payable attempt amounts.
- Current capture logic uses the stored amount unless an explicit capture amount is supplied, and rejects a supplied mismatch.

### 3.2 Unknown / owner decisions required

- Whether `ZERO_ORDER_TOTAL` means “payable final amount must be positive” or “there must be positive net item revenue.”
- Whether a fully discounted item basket with a payable delivery fee is a valid order.
- Whether the owner intends delivery fees to be discountable in any future contract; current code does not discount them.
- Whether pricing quotes must enforce the same zero-total rule as checkout; current quote has no zero-total guard.
- If Option B is chosen, the exact error code/message/details and whether the fee should be refunded/ignored are undefined.
- If Option C is chosen, whether fee-only orders need an explicit marker, reporting distinction, or client-visible label.

No discovered document resolves these questions as an accepted contract.

## 4. Alternatives and consequences

### Option A — Require final payable total `> 0` (current cross-runtime behavior)

**Contract:** reject only when `subtotal - discount + delivery_fee + tax <= 0`. A delivery order with zero net item amount but positive delivery fee is valid and payable.

**Consequences**

- Preserves current Rust and Kotlin behavior; no immediate compatibility break.
- Preserves normal delivery economics when items are fully discounted but delivery still costs money.
- Avoids accidental zero-charge because the only valid fee-only case has a positive final amount.
- Avoids creating a payment attempt with amount zero, which the database and outbox dispatch already reject.
- Keeps quote and checkout aligned for the observed case.
- Minimal migration/schema/client impact.

**Risks**

- If the business intends to prohibit zero-item-revenue orders, A permits them.
- “Fee-only” may be surprising in reports or operations unless explicitly documented.
- If delivery fee is zero, A still rejects the zero-total order, as desired.

**Tests required**

1. Live/hermetic: full-discount delivery, fee `4000`, COD → `201`, order total `4000`, status `PLACED`, payment/attempt amount `4000`, inventory committed.
2. Same delivery case with Razorpay → `201`, `PENDING_PAYMENT`, payment/attempt amount `4000`, outbox amount `4000`; optionally use the in-memory gateway to prove gateway order amount `4000` without any external call.
3. Same delivery case with fee `0` → `422 ZERO_ORDER_TOTAL`, no order/payment/inventory/coupon/slot residue.
4. Pickup full discount, fee `0` → `422 ZERO_ORDER_TOTAL` for COD and Razorpay.
5. Stable same-key replay after accepted fee-only COD and after its cancellation; conflicting payload must still conflict.
6. Cancellation/restoration for accepted fee-only COD and Razorpay: inventory/coupon/slot release or restore and payment state as in normal lifecycle.
7. Capture test using in-memory Razorpay: fee-only attempt amount `4000`; capture with amount `4000` succeeds; supplied amount other than `4000` fails with amount mismatch; no zero-amount capture.
8. Pricing quote for the same delivery inputs returns total `4000`, so quote and checkout agree.

### Option B — Require net item amount `> 0`

**Contract:** reject checkout when `subtotal - discount <= 0`, regardless of delivery fee. Fee-only delivery would return `ZERO_ORDER_TOTAL` (or another owner-approved code).

**Consequences**

- Enforces a policy that every order must have positive item revenue.
- Makes full-discount delivery and pickup behave the same.
- Removes any possibility of fee-only delivery if the owner considers that undesirable.
- Breaks current cross-runtime behavior and compatibility with the existing Kotlin checkout guard.
- Introduces a cross-runtime migration/contract decision: Kotlin would need the same change or the stacks would diverge.
- Clients that relied on current behavior could see newly rejected checkouts.
- Does not improve zero-charge safety over A, because A already prevents zero/negative final amounts.
- Requires a decision about quote behavior; otherwise a client could be shown a fee-only quote and then receive a checkout error.

**Tests required**

1. Full-discount delivery, fee `4000`, COD and Razorpay → `422` with owner-approved code; no order/payment/attempt/inventory/coupon/slot residue.
2. Full-discount delivery, fee `0` → same rejection.
3. Pickup full discount → same rejection.
4. Partial-discount delivery and pickup with positive net item amount → accepted.
5. Pricing quote behavior for full-discount delivery: either also rejects or explicitly remains stateless and returns the quote while checkout rejects; document the intentional difference.
6. Cross-runtime parity test or documented divergence if Kotlin is not changed.
7. Error-envelope test for status, code, message, and details.
8. Idempotency test proving repeated rejected request creates no order and does not consume a key.
9. Regression proving ordinary positive-total delivery and pickup are unchanged.

### Option C — Explicit fee-only order semantics

**Contract:** retain final payable total `> 0`, but explicitly classify and support orders where `net_items_total == 0 && delivery_fee > 0` as fee-only orders. This is A plus a documented operational/client/provider contract rather than relying on implicit arithmetic.

**Consequences**

- Preserves current behavior while making intent explicit.
- Provides clear treatment for COD collection, Razorpay capture, cancellation, reporting, and support.
- Avoids accidental interpretation as a zero-charge order.
- Larger documentation/API surface than A; may require an additive response/reporting field only if the owner wants fee-only visibility.
- Still requires owner approval because it formalizes a previously undocumented case.
- No schema change is necessarily required, but any additive field is a compatibility decision.

**Tests required**

1. All Option A tests.
2. Explicit fee-only classification test if a response/report field is added; otherwise source/test annotations only.
3. COD fee-only order lifecycle: placed, cancellation, inventory restoration, payment cancellation.
4. Razorpay fee-only lifecycle: pending, in-memory gateway order amount, cancellation/expiry release, and no real external call.
5. Capture of the exact fee amount and mismatch rejection.
6. Refund behavior only if the fee was captured, without claiming refund for uncaptured fees.
7. Reporting/reconciliation expectations for fee-only revenue.
8. Idempotent replay after terminal states.
9. Quote/checkout consistency for the fee-only case.

## 5. Recommended contract

**Recommendation: Option A, with the fee-only delivery case explicitly documented as valid.**

Reject checkout if and only if:

```text
final_payable_total =
  (subtotal_paise - discount_paise)
  + delivery_fee_paise
  + tax_paise
final_payable_total <= 0
```

A fully discounted delivery basket with a positive serviceable delivery fee is therefore a valid, positive-payable order. A fully discounted pickup, or any basket whose final total is zero, is rejected with `422 ZERO_ORDER_TOTAL`. The guard must remain after fee/tax assembly so a positive final amount is chargeable and a zero final amount can never become a payment attempt.

### Rationale

1. **Money correctness:** The guard prevents any zero or negative payable order. A positive delivery fee is real money due, not an accidental charge.
2. **Provider safety:** Current payment and attempt rows require positive amounts; the final-total guard guarantees that before they are written. Outbox dispatch also rejects non-positive gateway amounts.
3. **Capture safety:** Fee-only orders have a positive stored amount. Existing capture logic captures exactly that amount and rejects a supplied mismatch.
4. **Cross-runtime compatibility:** Rust and Kotlin currently implement the same final-total guard and pricing arithmetic. Option A avoids a breaking divergence.
5. **Minimal blast radius:** No schema, DTO, client, or provider change is required. The needed work is contract documentation and focused tests.
6. **Clear policy boundary:** If the business wants to prohibit zero-item-revenue orders, that is a separate policy choice (Option B), not a money-correctness requirement. It should be approved explicitly rather than introduced through an ambiguous reading of `ZERO_ORDER_TOTAL`.

### Proposed test matrix after owner approval

| ID | Inputs | Expected |
|---|---|---|
| ZT-A-01 | Delivery, net item `0`, fee `4000`, COD | `201`; total `4000`; `PLACED`; payment/attempt amount `4000`; inventory committed |
| ZT-A-02 | Delivery, net item `0`, fee `4000`, Razorpay | `201`; total `4000`; `PENDING_PAYMENT`; payment/attempt amount `4000`; outbox amount `4000` |
| ZT-A-03 | Delivery, net item `0`, fee `0`, either method | `422 ZERO_ORDER_TOTAL`; no residue |
| ZT-A-04 | Pickup, net item `0`, fee `0`, either method | `422 ZERO_ORDER_TOTAL`; no residue |
| ZT-A-05 | Delivery, partial discount, fee `4000` | Accepted; total includes discounted items, fee, and tax |
| ZT-A-06 | Pickup, partial discount, fee `0` | Accepted when net item total `> 0` |
| ZT-A-07 | Accepted fee-only COD cancellation | Order/payment cancelled; inventory/slot/coupon state restored or released per current lifecycle |
| ZT-A-08 | Accepted fee-only Razorpay cancellation | Order/payment cancelled; active inventory/coupon/slot released; slot count decremented |
| ZT-A-09 | Fee-only Razorpay capture via in-memory gateway | Capture amount exactly `4000`; supplied mismatch rejected |
| ZT-A-10 | Same-key replay after accepted fee-only order and after cancellation | `200`, same order, no duplicate create |
| ZT-A-11 | Pricing quote for fee-only delivery | Breakdown total `4000`; no zero-total guard or documented intentional difference |
| ZT-A-12 | Below delivery minimum with full discount | `DELIVERY_MIN_ORDER_NOT_MET` because minimum uses pre-discount subtotal; distinct from zero-total |

## 6. Owner decision required

The owner must choose one of the following:

1. **Option A:** Confirm final payable total `> 0`; fee-only delivery is valid.
2. **Option B:** Require net item amount `> 0`; fee-only delivery is invalid. If chosen, define status/code/message/details and quote behavior.
3. **Option C:** Confirm final payable total `> 0` and explicitly document/support fee-only orders as a first-class case. If chosen, define any client/reporting visibility.

No behavior should change without plan review and focused cross-runtime tests. This brief does not self-approve any contract.
