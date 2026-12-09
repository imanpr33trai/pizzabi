# M5-T02 — Current-Contract Acceptance and Combined Verification

**Date:** 2026-12-08
**Branch / HEAD:** `rust-m4-auth` at `920f9418af5453ace2178dab0d1dd2b742071b71`
**Status:** **COMPLETED for the current cart contract only**. UD-11 remains an open owner decision; no versioning, `If-Match`, mutation-response, or accepted stale-write policy is claimed. Owner acceptance is not separately recorded.

## Implementation ownership

- **Session 1:** CART-01/02 in `tests/pg18_m5_cart_core.rs` and `M5_CART_01_02_IMPLEMENTATION_REPORT.md`.
- **Session 4:** CART-03/04 in `tests/pg18_m5_cart_persistence_concurrency.rs` and `M5_CART_03_04_IMPLEMENTATION_REPORT.md`.
- No production, shared-helper, migration, or roadmap changes were made by either implementor.

## Independent review

Session 2 returned **ACCEPT** for the current-contract evidence in [M5_T02_INDEPENDENT_REVIEW.md](M5_T02_INDEPENDENT_REVIEW.md):

- Both suites reproduced twice: **2/0 each per run**; related cart regression **1/0**.
- `m5_commerce_contracts`: **17/0**.
- fmt, full locked Clippy, and `git diff --check`: exit 0.
- Workspace: **155 passed / 0 failed / 67 ignored across 41 groups**.
- Whole-cart atomicity verified against real cart-row `FOR UPDATE` locking and single-transaction delete/reinsert, not timing or a predetermined winner.
- No P0/P1/P2 finding and no required correction.
- Findings retained: inherited harness P3 observations; informational notes on non-deterministic winners and orchestrator roadmap consolidation.

## Final combined-tree verification by the orchestrator

The sandbox reset removed PostgreSQL again before the final live run. The documented recovery recipe restored disposable PG 18.7, cluster `18/main`, loopback-only, role `pizzora_it_admin`, and admin DB `pizzora_admin`. Completed hermetic gates were not repeated after the restart.

| Check | Result |
|---|---|
| `git diff --check` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `m5_commerce_contracts` | **17 passed** |
| `m5_coupons_contracts` + `m5_delivery_contracts` | **3 + 4 passed** |
| RT-01 policy | **4 passed** |
| API-02 client-IP | **5 passed** |
| API-01 metric regression | **1 passed** |
| Config trusted-proxy | **4 passed** |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 67 ignored across 41 groups** |
| Live `pg18_m5_cart_core` | **2 passed / 0 failed**, 1.03s |
| Live `pg18_m5_cart_persistence_concurrency` | **2 passed / 0 failed**, 2.75s |
| Live `pg18_m5_coupons` | **4 passed / 0 failed**, 1.99s |
| Live `pg18_m5_delivery` | **5 passed / 0 failed**, 2.32s |
| Live `pg18_m5_catalog` | **5 passed / 0 failed**, 2.21s |
| Live image/catalog regression | **1 passed / 0 failed**, 0.52s |
| Live `pg18_realtime_ws` | **10 passed / 0 failed**, 7.19s |
| Live `pg18_http_contracts` | **17 passed / 0 failed**, 36.93s |

**Selected live matrix: 46 passed / 0 failed.** This does not claim execution of every ignored workspace test.

## Live isolation and cleanup

- Pre-flight: no relevant active DB session and zero `pizzora_it_%` databases; remaining rustc entries were defunct zombies.
- Serial `--test-threads=1` for every live suite on disposable loopback PostgreSQL 18.7.
- Final-run leftover `pizzora_it_32d543601f57` dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## Current-contract coverage

- **CART-01:** principal ownership/isolation with per-user DB rows.
- **CART-02:** empty-PUT clear, modifier-inclusive merge, limits, canonical response shape, rejected-write preservation, and no-version baseline.
- **CART-03:** modifier round-trips, merge identity, independent totals, DB item/topping rows, and regenerated IDs as observation only.
- **CART-04:** concurrent whole-cart replacement produces exactly one complete payload with matching IDs and no interleaving; last-writer-wins observed only.

T03 may proceed because T02's current-contract evidence and independent review are recorded. T03's B-20 parity criterion and UD-11 remain separately gated.
