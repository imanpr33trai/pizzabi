# M5-T07 — CHK-06 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch / HEAD | `rust-m4-auth` / `00eb29171d932f136a9676b8b9b2672edc739a84` |
| Assigned scope | **M5-CHK-06 only: payment failure, cancellation/expiry release/restoration, stable replay after terminal states** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed only within the explicit Session 4 slot on disposable PostgreSQL 18.7; cleanup verified and slot released** |
| Changes by this session | **Only the assigned test and this report** |
| Q-3 / B-20 / UD-10 / UD-11 | **Unchanged; no parity fix, quote verification, versioning, or stale-policy claim** |
| Payment | **Existing in-memory Razorpay test infrastructure only; no real money or external gateway call** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_checkout_lifecycle.rs`
- `docs/reviews/M5_CHK_06_IMPLEMENTATION_REPORT.md`

Session 1 owns CHK-03. Its file, shared helpers, production code, migrations, other suites/reports, and roadmap documents were not edited. T08 and full T07 completion are not started/claimed. The repository stable toolchain was used as selected by `rust/rust-toolchain.toml`.

## 2. Final coverage and live results

| Scenario | Test | Live result |
|---|---|---|
| Payment failure + cancellation + stable replay | `pg18_m5_chk06_payment_failure_cancel_releases_and_replay_is_stable` | **PASS** |
| COD cancellation restoration | `pg18_m5_chk06_cod_cancellation_restores_committed_inventory_and_slot` | **PASS** |

## 3. Initial live finding and assigned-file correction

The first authorized run returned **1 passed / 1 failed**. The cancellation request succeeded, but the assigned test incorrectly decoded the response as `CheckoutResponse`; the cancel endpoint returns a bare `OrderDetailDto`. The correction was confined to the assigned test. The failed-run disposable database `pizzora_it_8fe4e89c95af` was dropped by exact name before rerunning.

## 4. Authorized live execution record

### 4.1 Environment and pre-flight

| Item | Value |
|---|---|
| Branch / HEAD | `rust-m4-auth` / `00eb29171d932f136a9676b8b9b2672edc739a84` |
| Toolchain | Repository stable toolchain |
| Database | PostgreSQL **18.7** (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; admin DB `pizzora_admin`; role `pizzora_it_admin` (`SUPERUSER`, login); only disposable `pizzora_it_%` databases |
| Test URL | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Pre-flight | Zero `pizzora_it_%` databases and zero active non-idle sessions excluding the inspection backend |

All live tests ran from `/workspace/pizzabi/rust` with `--test-threads=1`.

### 4.2 Exact commands and results

| Command | Result |
|---|---|
| Common live prefix + `cargo test -p pizzora-api --test pg18_m5_checkout_lifecycle --all-features --locked -- --ignored --test-threads=1` | First run **1 passed / 1 failed**; after assigned-test decode correction, clean run **2 passed / 0 failed / 0 ignored**, 1.60 s |
| Common live prefix + `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 1.23 s |
| `cargo fmt --all -- --check` | **PASS — exit 0** |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0, no warnings/errors** |
| `cargo test --workspace --all-features --locked` | **PASS — 155 passed / 0 failed / 92 ignored across 50 test-result groups**; no ignored live test executed |
| `git diff --check` | **PASS — exit 0** |

## 5. Payment failure, cancellation, and stable replay evidence

For a Razorpay pending order with a flat coupon, scheduled delivery slot, and active reservations:

1. Initial state was directly verified:
   - order `PENDING_PAYMENT`, payment `UNPAID`;
   - all inventory reservations `ACTIVE`;
   - coupon reservation `ACTIVE`, with zero redemption and zero usage;
   - slot reservation `ACTIVE` and slot `reserved_count=1`.
2. The payment-failure endpoint returned `200 OK` and directly persisted the attempt as `FAILED` with code `CLIENT_CANCELLED`; `gateway_order_id` remained `NULL`. Order status remained `PENDING_PAYMENT`, payment remained `UNPAID`, and every inventory/coupon/slot reservation snapshot remained unchanged.
3. Customer cancellation returned `200 OK` and persisted:
   - order `CANCELLED`;
   - payment `CANCELLED`;
   - inventory reservations `RELEASED`;
   - `RELEASE` inventory-ledger rows;
   - coupon reservation `RELEASED`, still zero redemption/usage;
   - slot reservation `RELEASED` and slot `reserved_count=0`.
4. The same checkout payload and idempotency key replayed with `200 OK`, `idempotent_replay=true`, the same order ID, and `CANCELLED` status. The direct order status remained `CANCELLED`; no duplicate order was created.

The already-`FAILED` payment attempt remained `FAILED` after cancellation rather than becoming `CANCELLED`; this is observed current behavior and not treated as a policy decision.

## 6. COD cancellation restoration evidence

For a COD placed order with committed inventory and a committed delivery-slot reservation:

- Initial order/payment state was directly verified as `PLACED` / `COD_PENDING`.
- All inventory reservations were directly verified as `COMMITTED`; the slot reservation was `COMMITTED` and slot `reserved_count=1`.
- Customer cancellation persisted order and payment as `CANCELLED` and the latest payment attempt as `CANCELLED`.
- Inventory reservations became `RESTORED`; on-hand inventory increased by each reservation quantity while reserved quantity stayed unchanged.
- `CANCEL_RESTORE` inventory-ledger rows were persisted.
- The slot reservation became `RELEASED` and slot `reserved_count` returned to `0`.

## 7. Expiry scope and limitations

- **Expiry-worker execution is not claimed.** `pizzora-workers` is not a dependency of the `pizzora-api` test target, and adding it would exceed the assigned file boundary. No expiry was simulated with direct SQL.
- Cancellation is the executable release/restoration path proven here. If worker-driven expiry must be proven in an API-side suite, the orchestrator should authorize a bounded shared-manifest/test-harness change or a separate workers-side suite.
- No capture, successful payment verification, retry, refund, outbox dispatch, webhook, cancel/expiry of a captured payment, or payment lifecycle beyond the tested failure/cancellation is claimed.
- No quote identity, TTL, binding, stale rejection, quote verification, cart version, mutation response, Q-3 fix, or B-20 parity is asserted.
- CHK-03 inventory concurrency, payment retry lifecycle, and full T07 completion are not claimed.

## 8. Cleanup and slot release

| Step | Evidence |
|---|---|
| Initial failed run | `pizzora_it_8fe4e89c95af` dropped by exact name |
| Final clean runs | `pizzora_it_71a3aa7a496c` dropped by exact name |
| Final disposable inventory | **Zero** `pizzora_it_%` databases |
| Final active inventory | **Zero** active non-idle sessions excluding the inspection backend |
| Shared objects | Cluster `18/main` online; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work and cleanup are complete; Session 4 releases the live-DB slot |

## 9. Limitations

- Results cover only CHK-06 as implemented at the recorded HEAD.
- Full stable workspace Clippy passed in this run, but acceptance is reserved for independent review.
- CHK-01–05 evidence remains in their separate suites and reports.
- Independent review is required before any acceptance decision.
