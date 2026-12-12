# T07-ZERO-TOTAL Option A — Implementation and Test Evidence

- **Task:** D-01 / `T07-ZERO-TOTAL`, Implementor B
- **Branch / base:** `m5-d01-impl` at `47b6968932bc58754538401cb16cffc787bdc4d9`
- **Worktree:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-d01`
- **Contract:** owner-approved Option A, documented in `T07_ZERO_TOTAL_OPTION_A_CONTRACT.md`
- **Status:** **LIVE VERIFIED — 6 passed / 0 failed; cleanup complete; independent review pending.**

## 1. Scope and files

Only new focused test/documentation files were created:

- `rust/crates/pizzora-api/tests/pg18_m5_zero_total.rs` — six ignored live tests covering ZT-A-01 through ZT-A-12.
- `docs/reviews/T07_ZERO_TOTAL_OPTION_A_CONTRACT.md` — accepted Option A rule and matrix-to-test map.
- `docs/reviews/T07_ZERO_TOTAL_OPTION_A_TEST_EVIDENCE.md` — this evidence record.

No production source, existing test, migration, Android, shared roadmap status/task, owner-register, B-20.1, Q-1/Q-2, UD-10/UD-11, or worker file was modified. No separate payments test binary was needed: ZT-A-09 uses the API harness's in-memory Razorpay gateway and the existing payment-service capture seam.

## 2. Coverage summary

| Test | Matrix coverage |
|---|---|
| `pg18_m5_zt_a01_a07_a10_fee_only_cod_lifecycle_and_replay` | ZT-A-01, ZT-A-07, ZT-A-10: 201 fee-only COD order, exact 4000 amounts, committed inventory, accepted and cancelled same-key replay, cancellation restoration, changed-payload conflict |
| `pg18_m5_zt_a02_a08_a10_fee_only_razorpay_cancel_and_replay` | ZT-A-02, ZT-A-08, ZT-A-10: pending 4000 order/payment/attempt/outbox, no synchronous gateway call, active-state release, accepted and cancelled replay |
| `pg18_m5_zt_a09_fee_only_in_memory_capture_and_mismatch` | ZT-A-09: in-memory gateway order exactly 4000, supplied 3999 mismatch rejected, supplied 4000 captured exactly with committed lifecycle state |
| `pg18_m5_zt_a03_a04_zero_total_rejections_leave_no_residue` | ZT-A-03 and ZT-A-04 for both payment methods: 422 `ZERO_ORDER_TOTAL` and complete no-residue assertions |
| `pg18_m5_zt_a05_a06_partial_discount_delivery_and_pickup` | ZT-A-05 total/payment 35500; ZT-A-06 total/payment 31500 with exact subtotal/discount/fee/tax arithmetic |
| `pg18_m5_zt_a11_a12_quote_and_pre_discount_delivery_minimum` | ZT-A-11 stateless 200 fee-only quote total 4000; ZT-A-12 `DELIVERY_MIN_ORDER_NOT_MET` on pre-discount subtotal with no residue |

There are **no blocked matrix elements**. Every case is implementable with current production behavior and in-memory payment infrastructure.

## 3. Offline verification

Commands ran from `/home/remote/.local/share/opencode/worktree/ea3529/m5-d01/rust` unless noted.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_zero_total --all-features --locked --no-run` | **PASS** — focused live suite compiles; not live execution |
| `cargo fmt --all -- --check` | **PASS** — no diff, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** — exit 0 |
| `cargo test --workspace --all-features --locked` | **PASS** — **155 passed / 0 failed / 101 ignored across 52 groups**; merged baseline 155/0/95 across 51 changed only by the six new ignored tests and their binary |
| `git diff --check` (worktree root) | **PASS** — exit 0 |

The hermetic output explicitly lists all six new tests as ignored. No hermetic test was added or removed.

## 4. Authorized live execution and final results

Preflight succeeded with `psql`: the endpoint reported **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** and the `pizzora_it_%` inventory was empty. Only the six authorized tests ran, serially, with in-memory payment gateways:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' \
  cargo test -p pizzora-api --test pg18_m5_zero_total \
  --all-features --locked -- --ignored --test-threads=1
```

Final result: **6 passed / 0 failed / 0 ignored** in 2.90 seconds.

| Focused test | Final result |
|---|---|
| `pg18_m5_zt_a01_a07_a10_fee_only_cod_lifecycle_and_replay` | **PASS** — ZT-A-01, ZT-A-07, ZT-A-10 |
| `pg18_m5_zt_a02_a08_a10_fee_only_razorpay_cancel_and_replay` | **PASS** — ZT-A-02, ZT-A-08, ZT-A-10 |
| `pg18_m5_zt_a03_a04_zero_total_rejections_leave_no_residue` | **PASS** — ZT-A-03, ZT-A-04 |
| `pg18_m5_zt_a05_a06_partial_discount_delivery_and_pickup` | **PASS** — ZT-A-05, ZT-A-06 |
| `pg18_m5_zt_a09_fee_only_in_memory_capture_and_mismatch` | **PASS** — ZT-A-09 |
| `pg18_m5_zt_a11_a12_quote_and_pre_discount_delivery_minimum` | **PASS** — ZT-A-11, ZT-A-12 |

No other live suite ran and no external provider was called.

## 5. Current branch/commit boundary

The branch has exactly the three owned uncommitted files listed above. The live and offline gates are green; the correction commit is created separately on `m5-d01-impl` and its exact hash is included in the orchestrator report. No push occurs and independent acceptance is not claimed.

## 6. Earlier environment interruptions, resolved

Two earlier live-slot attempts could not start because the sandbox had removed the PostgreSQL client/listener: `psql` returned exit 127 and a direct TCP check returned `Connection refused`. Following `NEXT_TASK.md`, no self-provisioning was attempted and the blocker was reported to orchestrator `w1:p3`. The orchestrator subsequently restored the authorized loopback-only PostgreSQL 18.7 environment. The successful preflight and final run are recorded above.

## 7. Test-fixture failure history and cleanup evidence

No production behavior failure was found. Three intermediate runs exposed only new-test fixture mistakes, which were corrected before the final green run:

1. **4 passed / 2 failed:** the outbox query used nonexistent column `payload`; the actual schema column is `payload_json`. Leftover `pizzora_it_05a317ed88fd` was dropped by exact name.
2. **5 passed / 1 failed:** the mismatch assertion did not display the actual error. Leftover `pizzora_it_8132e7c92c26` was dropped by exact name.
3. **5 passed / 1 failed with actual error:** the fixture's custom `ZT_A09_TEST` source violated `payment_events_source_check` before amount validation. Both calls were changed to production source `CLIENT_VERIFY`. Leftover `pizzora_it_162a8e8209b6` was dropped by exact name.
4. **Final 6 / 0:** leftover `pizzora_it_a62196182a7a` was dropped by exact name after zero backends required termination.

A final `SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname` returned zero rows. `pizzora_admin` and `pizzora_it_admin` were not altered or dropped. All intermediate failure evidence is preserved here; only the final 6/0 result is claimed as verification.
