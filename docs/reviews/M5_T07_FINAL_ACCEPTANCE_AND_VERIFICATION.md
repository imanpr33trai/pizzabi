# M5-T07 — Current-Contract Acceptance and Final Combined Verification

**Final verification date:** 2026-12-10
**Branch:** `rust-m4-auth`
**Base integration HEAD:** `00eb29171d932f136a9676b8b9b2672edc739a84`
**Task status:** **IN_PROGRESS** — all executable current-contract CHK-01..06 evidence is independently ACCEPT; worker-driven expiry lifecycle, `T07-ZERO-TOTAL`, Q-3/B-20 parity, and UD-10 remain open. Owner acceptance is not separately recorded.

## Acceptance coverage

| Package | Owner | Independent review | Result |
|---|---|---|---|
| CHK-01/04 + initial stable-toolchain migration | Session 1 | [M5_T07_INDEPENDENT_REVIEW.md](M5_T07_INDEPENDENT_REVIEW.md) | ACCEPT WITH LIMITATIONS |
| CHK-02/05 + CPN-04 race hardening | Session 4 | Same review | ACCEPT for reviewed scope |
| CHK-03 + CHK-06 cancellation/payment-failure paths + incremental stable-Clippy corrections | Session 1 / Session 4 | [M5_T07_CHK03_06_INDEPENDENT_REVIEW.md](M5_T07_CHK03_06_INDEPENDENT_REVIEW.md) | ACCEPT |

All six executable current-contract checkout scenario groups are now independently accepted. This does **not** complete M5-T07 because worker-driven expiry lifecycle evidence is still outstanding, and `T07-ZERO-TOTAL` remains an open contract/owner question.

## Newly accepted final packages

### CHK-03 — inventory reservation, rollback, and final-unit race

- Successful COD checkout decremented dough `2000 → 1500` and cheese `500 → 400`, with `reserved_qty = 0`.
- Exactly two `COMMITTED` inventory reservations and two `COMMIT` ledger rows were asserted with exact quantities and deltas.
- Insufficient stock produced canonical `INSUFFICIENT_INVENTORY` and rolled back the order, slot reservation, coupon state, and inventory movement with no residue.
- The concurrent final-unit race produced exactly one `201` and one `422 INSUFFICIENT_INVENTORY` per race. Determinism comes from ordered `FOR UPDATE OF inv` locks, not timing.
- Session 1 reported 9/9 races; Session 2 reproduced 6 additional races across two green runs.

### CHK-06 — payment failure, cancellation release/restoration, and stable replay

- Razorpay payment failure marked the attempt `FAILED` without changing order/payment/reservation state.
- Customer cancellation released active inventory/coupon/slot reservations, decremented slot count, and cancelled payment state.
- Stable replay after cancellation returned the same `CANCELLED` order without duplicate creation.
- COD cancellation restored committed inventory with `CANCEL_RESTORE` ledger rows and released the slot reservation.
- Worker-driven expiry was not claimed; the dependency boundary is documented.

## Incremental stable-Clippy corrections

The reviewer verified the committed mechanical corrections were behavior-preserving:

- `AtomicU64::fetch_update` → `try_update` in the in-memory payment gateway.
- Redundant format references removed in tests and `checkout.rs`.
- Unused `pizzora-core` dependency removed from `pizzora-config`.
- No assertion strength or route behavior was lost.

## Final combined verification by the orchestrator

| Check | Result |
|---|---|
| `git diff --check` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| Workspace with all four feature flags true | **155 passed / 0 failed / 90 ignored across 49 groups** |
| Live `pg18_m5_quote_core` | **2 passed / 0 failed** |
| Live `pg18_m5_quote_checkout_consistency` | **3 passed / 0 failed** |
| Live `pg18_m5_cart_core` | **2 passed / 0 failed** |
| Live `pg18_m5_cart_persistence_concurrency` | **2 passed / 0 failed** |
| Live `pg18_m5_cart_validation` | **3 passed / 0 failed** |
| Live VAL-03 full + legacy | **2 passed / 0 failed** |
| Live VAL-04 four dedicated processes | **1/0 each** |
| Live `pg18_m5_coupons` | **4 passed / 0 failed** |
| Live `pg18_m5_delivery` | **5 passed / 0 failed** |
| Live `pg18_m5_catalog` | **5 passed / 0 failed** |
| Live image/catalog regression | **1 passed / 0 failed** |
| Live `pg18_m5_checkout_idempotency_residue` | **3 passed / 0 failed** |
| Live `pg18_m5_checkout_validation_snapshots` | **4 passed / 0 failed** |
| Live `pg18_m5_checkout_inventory_race` | **3 passed / 0 failed** |
| Live `pg18_m5_checkout_lifecycle` | **2 passed / 0 failed** |
| Live `pg18_realtime_ws` | **10 passed / 0 failed** |
| Live `pg18_http_contracts` | **17 passed / 0 failed** |

**Selected live matrix: 72 passed / 0 failed.** This does not claim execution of every ignored workspace test.

## Live isolation and cleanup

- Pre-flight: no active relevant DB session and zero `pizzora_it_%` databases.
- All live suites ran serially with `--test-threads=1` on disposable loopback PostgreSQL 18.7.
- VAL-04 used four dedicated processes with exactly one disabled feature per process.
- Final verification leftover `pizzora_it_f2e6bc9f3570` was dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## Integration commit

The reviewed scoped checkpoint was committed as:

- **Commit:** `ea2dea2dacf37a10a2b5d2feb15dad5d68a8cd76`
- **Message:** `feat(rust): verify checkout inventory and cancellation lifecycle`
- **Branch/remote:** `rust-m4-auth` → `origin/rust-m4-auth`

**Parallel-checkpoint reconciliation:** a locally prepared checkpoint `38820e2c5848127322c3d2359df406a782b24824` contained the same reviewed suites and a documentation-only variant of the same evidence. It was not pushed. The remote reviewed checkpoint `ea2dea2` was adopted as canonical, and the reconciliation merge preserves no duplicate suite or conflicting assertion.

## Parallel-history reconciliation

A locally prepared checkpoint `38820e2c5848127322c3d2359df406a782b24824` contained the same reviewed suites and a documentation-only variant of this evidence; it was not pushed. The remote reviewed checkpoint `ea2dea2` was adopted as canonical, and the reconciliation merge preserves no duplicate suite or conflicting assertion.

### Post-merge reconciliation verification (2026-12-11)

- `cargo fmt --all -- --check`: PASS.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: PASS.
- Workspace: **155 passed / 0 failed / 90 ignored across 49 groups**.
- Focused live verification: checkout idempotency **3/0**, snapshots **4/0**, inventory race **3/0**, lifecycle **2/0**, hardened coupons **4/0**, HTTP contracts **17/0**.
- Post-merge leftover `pizzora_it_934d13b9331b` dropped by exact name; zero test DBs; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## Remaining T07 work

1. **Worker-driven expiry lifecycle evidence.** The API test target cannot reach `pizzora-workers` without an owner-authorized manifest/harness change or a separate workers-side suite.
2. **`T07-ZERO-TOTAL` disposition.** Full-discount delivery is currently accepted when the delivery fee keeps the final total positive; no behavior change is authorized without an accepted-contract/owner decision.
3. **Q-3/B-20 parity and UD-10** remain separate gated work.
4. Owner acceptance remains unrecorded.
