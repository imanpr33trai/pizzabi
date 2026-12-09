# M5-T07 — CHK-02/CHK-05 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch / successful live and final-gate HEAD | `rust-m4-auth` / `55a92c6582762ec7c6cdda62b78c7a83ed74c355` |
| Assigned scope | **M5-CHK-02 and M5-CHK-05 only** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed only within the explicit Session 4 slot on disposable PostgreSQL 18.7; exact-name cleanup verified and slot ready for release** |
| Production/shared changes | **None by this session** |
| Q-3 / B-20 / UD-10 / UD-11 | **Unchanged; no parity fix, identity, stale-quote, versioning, or lifecycle claim** |
| Payment | **Existing in-memory Razorpay test infrastructure only; no real money or external gateway call** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs`
- `docs/reviews/M5_CHK_02_05_IMPLEMENTATION_REPORT.md`

Session 1 owns CHK-01/04. Its files, shared helpers, production code, migrations, other suites/reports, and roadmap documents were not edited by this session. CHK-03/06 and T08 are not started.

The owner intentionally selected the repository stable toolchain in `rust/rust-toolchain.toml`. This session did not modify that file and used the repository toolchain without `RUSTUP_TOOLCHAIN` override for all final commands.

## 2. Authored coverage and live results

| Scenario | Test | Proof | Live result |
|---|---|---|---|
| CHK-02 empty/payment/schedule/store/zero | `pg18_m5_chk02_empty_invalid_payment_schedule_store_and_zero_total` | Empty cart `EMPTY_CART`; malformed payment method `MALFORMED_REQUEST`; ASAP-with-slot and scheduled-without-slot; `STORE_CLOSED` after controlled settings pause and restore; pickup with subtotal-capped 100% coupon reaches `ZERO_ORDER_TOTAL`; no checkout residue after each failure | **PASS** |
| CHK-02 address/zone/unavailable/coupon | `pg18_m5_chk02_address_zone_unavailable_and_coupon_errors` | `ADDRESS_REQUIRED`, `ADDRESS_NOT_FOUND`, foreign-address `FORBIDDEN`, `ZONE_UNSERVICEABLE` with pincode detail, delivery minimum with `min_order_paise=20000`, inactive-topping `CART_ITEM_UNAVAILABLE` as current Q-3 divergence only, `COUPON_NOT_FOUND`, `COUPON_INACTIVE`, `COUPON_EXPIRED`, `COUPON_MIN_ORDER_NOT_MET`; no order/payment/inventory/coupon/slot residue | **PASS** |
| CHK-02 schedule/slot state | `pg18_m5_chk02_schedule_and_slot_errors_leave_no_residue` | Scheduled-without-slot, missing slot, inactive slot; inactive slot `reserved_count` remains `0`; no checkout residue | **PASS** |
| CHK-05 placement/snapshots/clear-cart | `pg18_m5_chk05_cod_razorpay_snapshots_and_clear_cart` | COD `PLACED` + `COD_PENDING`; Razorpay `PENDING_PAYMENT` + `UNPAID`; gateway order id remains unset before outbox dispatch; direct `orders`, `order_items`, `payments`, and `payment_attempts` rows; address, coupon, GST, total, modifier, toppings, standard-topping removal, and half-and-half snapshots; `clear_cart=false` retains one cart item and `clear_cart=true` clears it while cart row/order snapshots remain | **PASS** |

## 3. CHK-02 validation/status matrix

Canonical codes are asserted as implemented, not as proposed behavior:

| Case | Status | Code | Extra assertion |
|---|---:|---|---|
| Empty cart | `400` | `EMPTY_CART` | no residue |
| Unknown payment method | `400` | `MALFORMED_REQUEST` | no residue |
| ASAP plus scheduled slot | `400` | `UNEXPECTED_SCHEDULED_SLOT` | no residue |
| Scheduled without slot | `400` | `SCHEDULED_SLOT_REQUIRED` | no residue |
| Store paused | `409` | `STORE_CLOSED` | settings restored; no residue |
| Zero total via pickup + full coupon | `422` | `ZERO_ORDER_TOTAL` | no residue |
| Delivery without address | `400` | `ADDRESS_REQUIRED` | no residue |
| Missing address | `404` | `ADDRESS_NOT_FOUND` | no residue |
| Foreign address | `403` | `FORBIDDEN` | no residue |
| Unserviceable pincode | `422` | `ZONE_UNSERVICEABLE` | `details.pincode=560099`; no residue |
| Below delivery minimum | `422` | `DELIVERY_MIN_ORDER_NOT_MET` | `details.min_order_paise=20000`; no residue |
| Inactive topping | `422` | `CART_ITEM_UNAVAILABLE` | current singular/generic Q-3 divergence only; no details; no residue |
| Missing coupon | `422` | `COUPON_NOT_FOUND` | no residue |
| Inactive coupon | `422` | `COUPON_INACTIVE` | no residue |
| Expired coupon | `422` | `COUPON_EXPIRED` | no residue |
| Coupon minimum unmet | `422` | `COUPON_MIN_ORDER_NOT_MET` | no residue |
| Missing scheduled slot | `404` | `SLOT_NOT_FOUND` | no residue |
| Inactive scheduled slot | `422` | `SLOT_UNAVAILABLE` | slot reserved count remains `0`; no residue |

## 4. CHK-05 placement, snapshot, and clear-cart evidence

- COD: HTTP `201`, order `PLACED`, payment `COD_PENDING`, attempt `AWAITING_CUSTOMER_PAYMENT`.
- Razorpay: HTTP `201`, order `PENDING_PAYMENT`, payment `UNPAID`, attempt `INITIATING`.
- Neither placement dispatches the outbox or performs a real/external gateway call; both persisted attempts have `gateway_order_id = NULL`.
- COD full-modifier totals: subtotal `94800`; coupon `10000`; taxable amount `84800`; fee `4000`; tax `4240`; total `93040`; GST `500`.
- Razorpay full-modifier totals without coupon: subtotal `94800`; discount `0`; fee `4000`; tax `4740`; total `103540`; GST `500`.
- Direct DB rows were asserted for `orders`, `order_items`, `payments`, and `payment_attempts`.
- Order snapshots asserted: delivery address ID/label/line/city/pincode; coupon snapshot; subtotal/discount/fee/tax/total; GST BPS; product/variant/crust; cheese/sauce IDs; extra topping IDs and names; selected and removed standard toppings; half-and-half config and left/right IDs; resolved modifier snapshot map; unit price, quantity, and line total.
- `clear_cart=false` retained one `cart_items` row. `clear_cart=true` cleared `cart_items` while the owned `carts` row remained. The earlier COD order and order-item snapshots were read again after clearing and compared equal, proving clearing did not mutate persisted snapshots.

## 5. Hermetic verification

Commands run from `rust/` using the repository stable toolchain (1.100.1), with no `RUSTUP_TOOLCHAIN` override. No ignored live test was executed during the hermetic checks.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS — stable exit 0** |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **PASS — 17 passed / 0 failed / 0 ignored** |
| `cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked --no-run` | **PASS — compile-only exit 0; no test executed** |
| Earlier targeted Clippy run | Initially blocked by pre-existing production diagnostics, later resolved by Session 1's authorized stable-Clippy compatibility correction |
| Final `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0**; two non-fatal Cargo manifest diagnostics were emitted outside assigned files (`metrics-exporter-prometheus` in `pizzora-api/Cargo.toml`, `pizzora-core` in `pizzora-config/Cargo.toml`) |

## 6. Live execution and cleanup record

### 6.1 Environment and HEAD

| Item | Value |
|---|---|
| HEAD before and after successful live run | `55a92c6582762ec7c6cdda62b78c7a83ed74c355` |
| Branch | `rust-m4-auth` |
| Toolchain | Repository stable, Rust 1.100.1, no `RUSTUP_TOOLCHAIN` override |
| Database | PostgreSQL `18.7` (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; admin database `pizzora_admin`; role `pizzora_it_admin` (`SUPERUSER`, login); fresh disposable `pizzora_it_%` databases only |
| Test URL | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Pre-flight before each live command | Zero active non-idle sessions; no other session was active on the DB |

### 6.2 Exact commands and results

All live commands ran from `/workspace/pizzabi/rust`.

First assigned attempt at the same authorized slot:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1
```

Result: **0 passed / 4 failed**. Failures were confined to the assigned test:
- the residue helper counted storefront inventory-ledger seed rows;
- the full-modifier CHK-05 fixture expected subtotal `80000` instead of `94800`;
- the zero-total case still had a nonzero total because delivery fee was included with a subtotal-capped discount;
- CHK-05 had no pre-populated cart, so `clear_cart` behavior could not be observed.

Assigned-file-only corrections:
- inventory residue now counts only `inventory_ledger` rows where `order_id IS NOT NULL`;
- full-modifier totals corrected to COD `94800 / 10000 / 4000 / 4240 / 93040` and Razorpay `94800 / 0 / 4000 / 4740 / 103540`;
- zero total changed to pickup with no address, where the subtotal-capped coupon leaves total `0`;
- CHK-05 now pre-populates the cart through `PUT /api/v1/cart` so `clear_cart` behavior is observable.

No production, shared-helper, Session 1, migration, or roadmap file was changed.

Successful live run at same HEAD:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1
```

Result: **PASS — 4 passed / 0 failed / 0 ignored**, 2.05 s. All four tests individually passed:

- `pg18_m5_chk02_address_zone_unavailable_and_coupon_errors`
- `pg18_m5_chk02_empty_invalid_payment_schedule_store_and_zero_total`
- `pg18_m5_chk02_schedule_and_slot_errors_leave_no_residue`
- `pg18_m5_chk05_cod_razorpay_snapshots_and_clear_cart`

Related regression:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1
```

Result: **PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 0.72 s.

### 6.3 Final gates after Session 1 stable-Clippy correction

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS — exit 0** |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0**; two non-fatal manifest diagnostics outside assigned files were emitted |
| `cargo test --workspace --all-features --locked` | **PASS — 155 passed / 0 failed / 85 ignored across 47 test-result groups**; no ignored live test executed |
| `git diff --check` | **PASS — exit 0** |

### 6.4 Cleanup and slot release

| Step | Evidence |
|---|---|
| First failed run leftover | `pizzora_it_66d4eb4bfd55` dropped by exact name |
| Successful assigned suite leftover | `pizzora_it_a3fdff2c4e26` was superseded by the isolated harness during the regression run |
| Regression leftover | `pizzora_it_c6a0b9fc5c05` dropped by exact name; command returned `DROP DATABASE` |
| Final inventory | **Zero** `pizzora_it_%` databases and **zero** active non-idle sessions excluding the inspection backend |
| Shared objects | Cluster `18/main` remains online; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work, final gates, and cleanup are complete; Session 4 releases the live slot with the completion notice to `w1:p3` |

## 7. Current-behavior boundaries and limitations

- The unavailable-item case records only current singular/generic `CART_ITEM_UNAVAILABLE` behavior. Q-3 parity remains separately reviewed and is not claimed or fixed.
- No B-20 behavior is changed or asserted as parity.
- No quote identity, TTL, binding, stale rejection, quote verification, cart version, or mutation response is asserted.
- Razorpay placement stops at authorized in-memory test infrastructure and does not dispatch the outbox, call a real gateway, verify capture, retry, fail, cancel, or expire. Those lifecycle paths remain CHK-06.
- Inventory reservation/decrement/races and coupon/slot commit/release restoration remain CHK-03/04/06 work.
- CHK-01 idempotency is not duplicated; CHK-03 inventory races are not attempted.
- No schema, migration, production, client, roadmap, or shared-harness change was made by this session.
- The full T07 task is not complete and is not self-accepted; independent review remains pending.
