# M5-T07 — Cycle 1 Scoped Acceptance and Combined Verification

**Implementation/review date:** 2026-12-09
**Final combined verification:** 2026-12-09
**Branch:** `rust-m4-auth`
**Base integration commit:** `55a92c6582762ec7c6cdda62b78c7a83ed74c355`
**Cycle integration commit:** `b9f92f7c70efefd97326bc5deb8a62dfe6267193`
**Task status:** **IN_PROGRESS** — CHK-01..06 current-contract evidence independently ACCEPT; worker-driven expiry, Q-3/B-20 parity, UD-10, and T07-ZERO-TOTAL remain open. Owner acceptance is not separately recorded.

## Implementation ownership

- **Session 1:** CHK-01/04 in `tests/pg18_m5_checkout_idempotency_residue.rs`, plus the bounded stable-toolchain compatibility correction.
- **Session 4:** CHK-02/05 in `tests/pg18_m5_checkout_validation_snapshots.rs`, plus the bounded CPN-04 race-hardening correction.
- Session 4's CPN-04 correction accepted the two valid race-loser outcomes (`422` at the validate stage or `409` at the reserve stage) while preserving exactly one successful redemption and all DB invariants.
- No production behavior change was made for Q-3/B-20/UD-10/UD-11.

## Parallel-history reconciliation addendum (2026-12-10)

A parallel integration push recorded cycle-1 work as `b9f92f7c70efefd97326bc5deb8a62dfe6267193` and its evidence update as `b63dd0b38115a96a7f4259fbf58fdcb9d3b77d88`. The orchestrator merged that history rather than overwriting it. The reconciliation preserved:

- the remote CPN-04 race-loser hardening and order-count assertion;
- the remote independent-review evidence and cycle-1 verification record;
- the local stable-toolchain migration, stable-Clippy compatibility fixes, and confirmed-unused dependency cleanup (`metrics`, `metrics-exporter-prometheus`, and `pizzora-config → pizzora-core`);
- the full-discount delivery zero-total contract question, registered as **T07-ZERO-TOTAL** to avoid colliding with the remote reviewer's P3 harness finding `T07-R-F01`.

The post-merge verification rerun must prove both the remote CPN-04 hardening and the local dependency cleanup before the merge commit is pushed.

**Reconciliation merge commit:** `e85be0163208632994dd9dfc7c75ffd6ea3bac04` (`merge: reconcile M5-T07 cycle and stable-toolchain cleanup`), pushed to `origin/rust-m4-auth`.

### Post-merge reconciliation verification (2026-12-10)

- `cargo fmt --all -- --check`: PASS.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: PASS.
- `pg18_m5_coupons` with remote CPN-04 hardening: **4 passed / 0 failed**.
- `pg18_m5_checkout_validation_snapshots`: **4 passed / 0 failed**.
- `phase8_golden_parity_tests`: **11 passed / 0 failed**.
- `pizzora-uniffi`: **13 passed / 0 failed**.
- Workspace: **155 passed / 0 failed / 85 ignored across 47 groups**.
- Post-merge leftover `pizzora_it_3c7a2f627fad` dropped by exact name; zero test DBs; shared role/admin DB intact.

## Independent review

Session 2 returned **ACCEPT** for the reviewed scope in [M5_T07_INDEPENDENT_REVIEW.md](M5_T07_INDEPENDENT_REVIEW.md):

- CHK-01/04 live suite: **3 passed / 0 failed**.
- CHK-02/05 live suite: **4 passed / 0 failed**.
- Commerce HTTP regression: **1 passed / 0 failed**.
- Mechanically modified `pg18_workers` live suite: **4 passed / 0 failed**.
- Golden-parity suite: **11 passed / 0 failed**.
- Payments unit tests: **6 passed / 0 failed**.
- Workspace Clippy under stable 1.100.1: **PASS**.
- Workspace hermetic suite: **155 passed / 0 failed / 83 ignored across 47 groups** at review time.
- No P0/P1/P2 finding and no required correction.
- Retained findings: inherited harness P3 observations and two non-blocking Cargo manifest diagnostics.

The reviewer also reproduced the CHK-01 identical-key race separately, for four green executions in its review. The orchestrator's later full matrix observed the already-recorded CPN-04 race-stage flake; Session 4 corrected the test to accept either canonical loser status, and two focused runs plus the full coupon suite passed.

## Orchestrator final combined verification

All commands used the repository stable toolchain (Rust 1.100.1) and serial live execution.

### Hermetic checks

| Check | Result |
|---|---|
| `git diff --check` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `m5_commerce_contracts` | **17 passed / 0 failed** |
| `phase8_golden_parity_tests` | **11 passed / 0 failed** |
| `pizzora-payments` unit tests | **6 passed / 0 failed** |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 85 ignored across 47 groups** |

The ignored count reflects the final tree after the T07 suites and CPN-04 hardening; earlier review counts were accurate for their pre-correction trees.

### Selected live matrix: 71 passed / 0 failed

| Suite | Result |
|---|---|
| `pg18_m5_quote_core` | **2 / 0** |
| `pg18_m5_quote_checkout_consistency` | **3 / 0** |
| `pg18_m5_cart_core` | **2 / 0** |
| `pg18_m5_cart_persistence_concurrency` | **2 / 0** |
| `pg18_m5_cart_validation` | **3 / 0** |
| `pg18_m5_validation_persistence_flags` VAL-03 | **2 / 0** |
| VAL-04 cheese-disabled process | **1 / 0** |
| VAL-04 sauce-disabled process | **1 / 0** |
| VAL-04 standard-toppings-disabled process | **1 / 0** |
| VAL-04 half-and-half-disabled process | **1 / 0** |
| `pg18_m5_coupons` with hardened CPN-04 | **4 / 0** |
| `pg18_m5_delivery` | **5 / 0** |
| `pg18_m5_catalog` | **5 / 0** |
| Image/catalog regression | **1 / 0** |
| `pg18_realtime_ws` | **10 / 0** |
| `pg18_http_contracts` | **17 / 0** |
| `pg18_m5_checkout_idempotency_residue` | **3 / 0** |
| `pg18_m5_checkout_validation_snapshots` | **4 / 0** |
| `pg18_workers` after mechanical lint correction | **4 / 0** |

The coupon CPN-04 result includes the hardened loser assertion. The earlier matrix failure (`422` instead of `409`) was the documented validate-stage timing vector, not a production regression.

## Live isolation and cleanup

- Pre-flight: no active relevant DB session and zero `pizzora_it_%` databases.
- Disposable loopback PostgreSQL 18.7, cluster `18/main`, role `pizzora_it_admin`, admin DB `pizzora_admin`.
- All live suites ran serially with `--test-threads=1`.
- Final-run leftover `pizzora_it_ec9169b886e7` dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.
- No real money, external payment gateway, production database, or shared environment was used.

## Current T07 disposition

- Accepted in cycle 1: **CHK-01, CHK-02, CHK-04, CHK-05**.
- Accepted in cycle 2: **CHK-03 and CHK-06 current-contract cancellation/payment-failure release paths**.
- Still open: worker-driven expiry lifecycle, Q-3/B-20 parity, UD-10, and the T07-ZERO-TOTAL contract/owner disposition.
- M5-T07 remains **IN_PROGRESS** and must not be represented as completed.

## Cycle 2 — CHK-03/06 acceptance and final combined verification

**Independent review:** Session 2 returned **ACCEPT** for combined current-contract evidence across CHK-01..06 in [M5_T07_CHK03_06_INDEPENDENT_REVIEW.md](M5_T07_CHK03_06_INDEPENDENT_REVIEW.md).

- CHK-03 inventory race suite: **3 passed / 0 failed** twice.
- CHK-06 lifecycle suite: **2 passed / 0 failed**.
- Combined reruns: checkout idempotency **3/0** and validation/snapshots **4/0**.
- Commerce regression: **1 passed / 0 failed**.
- Hermetic baseline: **17 passed / 0 failed**.
- Stable fmt and full workspace Clippy with warnings denied: PASS.
- Workspace: **155 passed / 0 failed / 90 ignored across 49 groups**.
- Evidence-count correction: Session 4's report claimed **92 ignored / 50 groups**, but the reproduced authoritative count is **155/0/90 across 49 groups**, matching Session 1 and the `#[ignore]` census (review finding T07B-R-F01).

### CHK-03/06 review findings

| ID | Severity | Disposition |
|---|---|---|
| T07B-R-F01 | P3 | Session 4's hermetic count did not reproduce; roadmap and final verification use **155/0/90 across 49 groups**. No assertion or verdict was affected. |
| T07B-R-F02 | Info | The integration landing commit adopted the CPN-04 race-loser hardening and orders-per-coupon invariant; independently verified as strengthening. |
| T07B-R-F03 | Info | Stable toolchain component repair and unrelated non-Pizzora Cargo process were environment observations only. |
| T07B-R-F04 | Info | Session 4's initial response-decoding failure was confined to its assigned test file; failed-run DB was dropped by exact name. |
| T07-R-F01 (carried) | P2 | The `ZERO_ORDER_TOTAL` contract question remains open and is now registered as **T07-ZERO-TOTAL** in `BLOCKED.md`. |

### Orchestrator cycle-2 final combined verification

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
| Live `pg18_m5_coupons` with hardened CPN-04 | **4 passed / 0 failed** |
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

### Cycle-2 live isolation and cleanup

- Pre-flight: no active relevant DB session and zero `pizzora_it_%` databases.
- All live suites ran serially with `--test-threads=1` on disposable loopback PostgreSQL 18.7.
- VAL-04 again used four dedicated processes with exactly one disabled feature per process.
- Final-run leftover `pizzora_it_bb79d5582a91` was dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

### Cycle-2 disposition

- **Accepted:** CHK-01..06 current-contract evidence, including inventory concurrency/rollback and payment-failure/cancellation release-restoration.
- **Still open:** worker-driven expiry lifecycle, Q-3/B-20 parity, UD-10, and T07-ZERO-TOTAL.
- M5-T07 remains **IN_PROGRESS**; no full-task or owner acceptance is claimed.
