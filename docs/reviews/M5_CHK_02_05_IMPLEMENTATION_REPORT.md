# M5-T07 — CHK-02/CHK-05 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch / HEAD | `rust-m4-auth` / `55a92c6582762ec7c6cdda62b78c7a83ed74c355` |
| Assigned scope | **M5-CHK-02 and M5-CHK-05 only** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed within the explicit Session 4 slot on disposable PostgreSQL 18.7; cleanup verified and slot ready for release** |
| Changes by this session | **Only the assigned test and this report** |
| Q-3 / B-20 / UD-10 / UD-11 | **Unchanged; no parity fix, identity, stale-quote, versioning, or lifecycle claim** |
| Payment | **Existing in-memory Razorpay test infrastructure only; no real money or external gateway call** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs`
- `docs/reviews/M5_CHK_02_05_IMPLEMENTATION_REPORT.md`

Session 1 owns CHK-01/04. CHK-03/06 and T08 were not started. Other working-tree changes, including `rust/rust-toolchain.toml` and the Session-1 compatibility correction in `rust/crates/pizzora-payments/src/in_memory_gateway.rs`, were preserved and not edited by this session.

The owner intentionally selected the repository stable toolchain in `rust/rust-toolchain.toml`; all commands used that stable toolchain without an override.

## 2. Final coverage and live results

| Scenario | Test | Live result |
|---|---|---|
| CHK-02 empty/payment/schedule/store/zero | `pg18_m5_chk02_empty_invalid_payment_schedule_store_and_zero_total` | **PASS** |
| CHK-02 address/zone/unavailable/coupon | `pg18_m5_chk02_address_zone_unavailable_and_coupon_errors` | **PASS** |
| CHK-02 schedule/slot residue | `pg18_m5_chk02_schedule_and_slot_errors_leave_no_residue` | **PASS** |
| CHK-05 placement/snapshots/clear-cart | `pg18_m5_chk05_cod_razorpay_snapshots_and_clear_cart` | **PASS** |

## 3. Authorized live execution record

### 3.1 Environment

| Item | Value |
|---|---|
| Branch / HEAD | `rust-m4-auth` / `55a92c6582762ec7c6cdda62b78c7a83ed74c355` |
| Toolchain | Repository stable, Rust **1.100.1** with rustfmt/clippy installed |
| Database | PostgreSQL **18.7** (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; admin DB `pizzora_admin`; role `pizzora_it_admin` (`SUPERUSER`, login); only disposable `pizzora_it_%` databases |
| Test URL | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Pre-flight | Zero `pizzora_it_%` databases and zero active non-idle sessions excluding the inspection backend |

All live tests ran from `/workspace/pizzabi/rust` with `--test-threads=1`.

### 3.2 Initial authorized run and assigned-file corrections

The first prescribed assigned-suite run failed **0 passed / 4 failed**:

- Three CHK-02 tests failed because the test residue helper counted two storefront/recipe `inventory_ledger` rows that are unrelated to checkout.
- CHK-05 failed because the test expected subtotal `80000` for the full-modifier fixture, while the correct subtotal was `94800`.

The correction was confined to the assigned test: order-linked inventory-ledger residue was isolated with `WHERE order_id IS NOT NULL`, and full-modifier totals were corrected to subtotal `94800`, COD coupon total `93040`, and Razorpay no-coupon total `103540`.

The sandbox then restarted and PostgreSQL tooling/cluster files were temporarily absent. Per the established boundary, this session did not reprovision PostgreSQL and reported BLOCKED. After the orchestrator restored PostgreSQL with the established recipe, the run resumed from the corrected state.

### 3.3 Second run findings and final corrections

The corrected rerun returned **2 passed / 2 failed** and exposed two remaining assigned-test issues:

1. **Observed zero-net delivery behavior:** with subtotal `80000`, flat coupon `80000`, and delivery fee `4000`, checkout returned `201 Created`, subtotal `80000`, discount `80000`, fee `4000`, tax `0`, total `4000`, and status `PLACED`; it did **not** return `ZERO_ORDER_TOTAL`. This is current behavior only and is reported as a defect reproduction below.
2. **Clear-cart precondition:** the CHK-05 test had not persisted a cart before checkout, so `cart_items` was already zero and could not prove `clear_cart=true`.

The assigned test was corrected to exercise a genuine zero total with **pickup** plus a full-value coupon, and to create a persisted cart through `PUT /api/v1/cart` before testing `clear_cart=false` and `clear_cart=true`. No production, shared, migration, roadmap, or other-session file was changed.

### 3.4 Successful clean run

| Command | Result |
|---|---|
| Common live prefix + `cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1` | **PASS — 4 passed / 0 failed / 0 ignored**, 3.27 s |
| Common live prefix + `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 1.19 s |
| `cargo fmt --all -- --check` | **PASS — exit 0** |
| `cargo clippy -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- -D warnings` | **BLOCKED OUTSIDE ASSIGNED FILES — existing production lint at `crates/pizzora-api/src/services/checkout.rs:778` (`useless_borrows_in_formatting`)** |
| `cargo test --workspace --all-features --locked` | **PASS — 155 passed / 0 failed / 78 ignored across 47 result groups** |
| `git diff --check` | **PASS — exit 0** |

The workspace-wide Clippy gate remains deferred because stable exposed separate pre-existing production lints. This session did not edit those files and does not claim that gate as passed.

## 4. CHK-02 live evidence

The validation matrix asserted the implemented status/code behavior:

| Case | Status / code |
|---|---|
| Empty items | `400 EMPTY_CART` |
| Invalid payment method | `400 MALFORMED_REQUEST` |
| ASAP with slot | `400 UNEXPECTED_SCHEDULED_SLOT` |
| Scheduled without slot | `400 SCHEDULED_SLOT_REQUIRED` |
| Store paused/restore | `409 STORE_CLOSED`, then normal behavior restored |
| Pickup with full-value coupon | `422 ZERO_ORDER_TOTAL` |
| Delivery without address | `400 ADDRESS_REQUIRED` |
| Missing address | `404 ADDRESS_NOT_FOUND` |
| Foreign address | `403 FORBIDDEN` |
| Unserviceable zone | `422 ZONE_UNSERVICEABLE`, `details.pincode=560099` |
| Below delivery minimum | `422 DELIVERY_MIN_ORDER_NOT_MET`, `details.min_order_paise=20000` |
| Inactive topping | `422 CART_ITEM_UNAVAILABLE` (current singular/generic Q-3 behavior) |
| Missing/inactive/expired/below-minimum coupon | `422 COUPON_NOT_FOUND`, `COUPON_INACTIVE`, `COUPON_EXPIRED`, `COUPON_MIN_ORDER_NOT_MET` |
| Missing slot / inactive slot | `404 SLOT_NOT_FOUND`, `422 SLOT_UNAVAILABLE`; slot `reserved_count` remained `0` |

After every failed request, direct DB checks found zero rows in `orders`, `payments`, `payment_attempts`, `inventory_reservations`, order-linked `inventory_ledger`, `coupon_reservations`, `coupon_redemptions`, and `scheduled_slot_reservations`.

## 5. CHK-05 live evidence

- COD: HTTP order status `PLACED`; payment status `COD_PENDING`; direct order row `PLACED`, payment row `COD/COD_PENDING`, attempt `COD/AWAITING_CUSTOMER_PAYMENT`.
- Razorpay: HTTP order status `PENDING_PAYMENT`; payment status `UNPAID`; direct order row `PENDING_PAYMENT`, payment row `RAZORPAY/UNPAID`, attempt `RAZORPAY/INITIATING`.
- `gateway_order_id` remained `NULL` for both placements, confirming no real/external gateway call and no outbox dispatch.
- COD order totals: subtotal `94800`, discount `10000`, fee `4000`, tax `4240`, total `93040`; GST `500`; coupon snapshot matched.
- Razorpay order totals: subtotal `94800`, discount `0`, fee `4000`, tax `4740`, total `103540`; GST `500`; no coupon snapshot.
- Direct `order_items` assertions matched product/variant/crust, cheese/sauce IDs, toppings, selected standard topping, removed default standard topping, half-and-half config and left/right arrays, modifiers snapshot, unit price `47400`, quantity `2`, and line total `94800`.
- Direct delivery-address snapshot assertions matched address ID, pincode, label, line, and city for both orders.
- `clear_cart=false` retained one `cart_items` row. `clear_cart=true` removed it while the cart row and both persisted order/item snapshots remained unchanged.

## 6. Reported production defect reproduction

**Current behavior, not fixed by this session:** full-discount delivery can produce a nonzero total and is accepted.

Reproduction observed during the failed live run:

- Delivery to the serviceable `560001` address
- Item subtotal: `80000`
- Flat coupon discount: `80000`
- Result: `201 Created`, discount `80000`, delivery fee `4000`, tax `0`, order total `4000`, status `PLACED`
- Expected current-contract outcome: `422 ZERO_ORDER_TOTAL`

The zero-total guard currently sees a positive total after the delivery fee is added. This is reported for review; no production code was changed.

## 7. Q-3 / B-20 / gate boundaries

- The unavailable-item case returned the current singular/generic `422 CART_ITEM_UNAVAILABLE` with empty details. Q-3 parity is not claimed or fixed.
- No B-20 behavior was changed or asserted as parity.
- No quote identity, TTL, binding, stale rejection, quote verification, cart version, or mutation response was asserted.
- No payment capture, failure, retry, cancel, expiry, reservation commit/release, stock restoration, or CHK-06 lifecycle was claimed.
- Inventory races and final-unit behavior remain CHK-03 work.
- Full T07 completion is not claimed and the package is not self-accepted.

## 8. Cleanup and slot release

| Step | Evidence |
|---|---|
| After the first failed run | `pizzora_it_b2da1f172922` dropped by exact name |
| After successful live/regression runs | `pizzora_it_6d79fa5058a4` dropped by exact name |
| Final disposable inventory | **Zero** `pizzora_it_%` databases |
| Final active inventory | **Zero** active non-idle sessions excluding the inspection backend |
| Shared objects | Cluster `18/main` online; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work and cleanup are complete; Session 4 releases the live-DB slot |

## 9. Limitations

- Results cover only CHK-02 and CHK-05 as implemented at the recorded HEAD.
- Full stable workspace Clippy remains deferred because of pre-existing production lints outside this package.
- CHK-01/03/04/06 and full T07 completion are not claimed.
- No schema, migration, production, client, roadmap, shared-helper, or other-session file was edited by this session.
- Independent review is required before any acceptance decision.
