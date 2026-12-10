# M5-T07 — CHK-06 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch / HEAD | `rust-m4-auth` / `00eb29171d932f136a9676b8b9b2672edc739a84` |
| Assigned scope | **M5-CHK-06 only: payment failure, cancellation/expiry release/restoration, stable replay after terminal states** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed only within the explicit Session 4 slot on disposable PostgreSQL 18.7; cleanup verified and slot ready for release** |
| Changes by this session | **Only the assigned test and this report** |
| Q-3 / B-20 / UD-10 / UD-11 | **Unchanged; no parity fix, quote verification, versioning, or stale-policy claim** |
| Payment | **Existing in-memory Razorpay test infrastructure only; no real money, external gateway, or outbox dispatch** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_checkout_lifecycle.rs`
- `docs/reviews/M5_CHK_06_IMPLEMENTATION_REPORT.md`

Session 1 owns CHK-03. Its file, shared helpers, production code, migrations, other suites/reports, and roadmap documents were not edited. T08 and full T07 completion are not started/claimed.

## 2. Final coverage

| Scenario | Test | Live result |
|---|---|---|
| Payment failure + cancellation + stable replay | `pg18_m5_chk06_payment_failure_cancel_releases_and_replay_is_stable` | **PASS** |
| COD cancellation restoration | `pg18_m5_chk06_cod_cancellation_restores_committed_inventory_and_slot` | **PASS** |

## 3. Authorized live execution record

### 3.1 Environment and pre-flight

| Item | Value |
|---|---|
| Branch / HEAD before and after | `rust-m4-auth` / `00eb29171d932f136a9676b8b9b2672edc739a84` |
| Toolchain | Repository stable toolchain, stable **1.100.1** |
| Database | PostgreSQL **18.7** (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; admin DB `pizzora_admin`; role `pizzora_it_admin` (`SUPERUSER`, login); only disposable `pizzora_it_%` databases |
| Test URL | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Pre-flight | Zero `pizzora_it_%` databases and zero active non-idle sessions excluding the inspection backend |

All live tests ran from `/workspace/pizzabi/rust` with `--test-threads=1`.

### 3.2 Initial run and assigned-file correction

The first prescribed assigned-suite run returned **1 passed / 1 failed**. `pg18_m5_chk06_cod_cancellation_restores_committed_inventory_and_slot` passed. `pg18_m5_chk06_payment_failure_cancel_releases_and_replay_is_stable` failed while decoding the cancellation response because the endpoint returns a bare `OrderDetailDto`, not a `CheckoutResponse`.

The correction was confined to the assigned test: decode the cancellation response as `pizzora_db::OrderDetailDto` and assert its `status` directly. No production, shared, migration, or roadmap file was edited. The failed-run disposable database `pizzora_it_8fe4e89c95af` was dropped by exact name before rerunning.

### 3.3 Exact successful commands and gates

All commands ran from `/workspace/pizzabi/rust`. Live commands used the test URL above.

| Command | Result |
|---|---|
| Common live prefix + `cargo test -p pizzora-api --test pg18_m5_checkout_lifecycle --all-features --locked -- --ignored --test-threads=1` | **PASS — 2 passed / 0 failed / 0 ignored**, 1.60 s. Both tests individually green |
| Common live prefix + `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 1.23 s |
| `cargo fmt --all -- --check` | **PASS — exit 0** |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0**, no warnings/errors |
| `cargo test --workspace --all-features --locked` | **PASS — exact observed totals: 155 passed / 0 failed / 90 ignored across 49 test-result groups**. No ignored live test executed |
| `git diff --check` | **PASS — exit 0** |

The workspace suite also included Session 1's `pg18_m5_checkout_inventory_race` CHK-03 suite, which remained ignored in this hermetic run. The observed ignored/group totals differ from the orchestrator's anticipated `92/50`; the report records the exact workspace output rather than adjusting evidence to the estimate.

## 4. CHK-06 observed HTTP and DB evidence

### 4.1 Razorpay payment failure, cancellation, and stable replay

- Razorpay checkout created a `PENDING_PAYMENT` order with an `UNPAID` payment, active inventory reservations, an active coupon reservation, an active slot reservation, and slot `reserved_count=1`.
- `POST /orders/{id}/payments/fail` marked the target attempt `FAILED` with failure code `CLIENT_CANCELLED`, `gateway_order_id=NULL`, and no external gateway call. It did **not** change order status, payment status, inventory reservations, coupon reservation, slot reservation, or slot count.
- Customer cancellation changed the order to `CANCELLED` and payment to `CANCELLED`. The already-failed attempt remained `FAILED`, which is observed current behavior.
- Inventory reservations changed from `ACTIVE` to `RELEASED`; each reserved quantity was removed from `inventory.reserved_qty` while `on_hand_qty` stayed unchanged; a `RELEASE` inventory-ledger row was recorded.
- The coupon reservation changed from `ACTIVE` to `RELEASED`; coupon redemptions and usage count remained zero.
- The slot reservation changed from `ACTIVE` to `RELEASED`; `scheduled_slots.reserved_count` changed from `1` to `0`.
- The same idempotency key and identical request replayed after cancellation with HTTP `200`, `idempotent_replay=true`, the same order ID, and `CANCELLED` order state. It did not create a duplicate order or mutate terminal state.

### 4.2 COD cancellation restoration

- COD checkout created a `PLACED` order with `COD_PENDING` payment, committed inventory reservations, a committed slot reservation, and slot `reserved_count=1`.
- Customer cancellation changed the order to `CANCELLED`, payment to `CANCELLED`, and the payment attempt to `CANCELLED`.
- Inventory reservations changed from `COMMITTED` to `RESTORED`; on-hand quantity increased by each reservation quantity, reserved quantity remained unchanged, and `CANCEL_RESTORE` ledger rows were recorded.
- The slot reservation changed from `COMMITTED` to `RELEASED`; slot `reserved_count` changed from `1` to `0`.

## 5. Expiry scope and limitation

Expiry-worker semantics are **not** claimed in this package. The expiry worker is implemented in `pizzora-workers`, but that crate is not a dependency of the `pizzora-api` test target. Adding it or editing shared/production files was outside the assigned boundary. No expiry order was simulated with direct SQL and no worker-driven expiry evidence is claimed. Cancellation is the executable release/restoration path proven here.

## 6. Gate boundaries

- No capture, successful payment verification, retry, refund, webhook, outbox dispatch, cancel/expiry of a captured payment, or lifecycle beyond tested failure/cancellation is claimed.
- No quote identity, TTL, binding, stale rejection, quote verification, cart version, mutation response, Q-3 fix, or B-20 parity is asserted.
- CHK-03 inventory concurrency, payment retry success/failure cycles, and full T07 completion are not claimed.
- Full T07 and M5 completion require independent review and remaining gated work.

## 7. Cleanup and slot release

| Step | Evidence |
|---|---|
| After the initial failed live run | `pizzora_it_8fe4e89c95af` dropped by exact name |
| After successful live/regression runs | `pizzora_it_71a3aa7a496c` dropped by exact name |
| Final disposable inventory | **Zero** `pizzora_it_%` databases |
| Final active inventory | **Zero** active non-idle sessions excluding the inspection backend |
| Shared objects | Cluster `18/main` online; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work and cleanup are complete; Session 4 releases the live-DB slot |

## 8. Limitations

- Results cover only CHK-06 as implemented at the recorded HEAD; this package is not self-accepted.
- Expiry-worker execution is explicitly not claimed because of the assigned API-target dependency boundary.
- Payment retry success/failure cycles, capture/refund/webhook lifecycle, and inventory concurrency belong to other scoped work.
- No production, shared, migration, client, roadmap, or other-session file was edited by this session.
- Independent review is required before any acceptance decision.
