# M5-T03 — Scoped Acceptance and Combined Verification

**Implementation/review dates:** 2026-12-08
**Final combined verification:** 2026-12-09
**Branch / HEAD:** `rust-m4-auth` at `920f9418af5453ace2178dab0d1dd2b742071b71`
**Task status:** **IN_PROGRESS** — VAL-01–04 independently ACCEPT; VAL-05 B-20 parity remains gated. Owner acceptance is not separately recorded.

## Implementation ownership

- **Session 1:** VAL-01/02 in `tests/pg18_m5_cart_validation.rs` and `M5_VAL_01_02_IMPLEMENTATION_REPORT.md`.
- **Session 4:** VAL-03/04 in `tests/pg18_m5_validation_persistence_flags.rs` and `M5_VAL_03_04_IMPLEMENTATION_REPORT.md`.
- No production, shared-helper, migration, or roadmap changes were made by either implementor.

## Independent review

Session 2 returned **ACCEPT** for current-contract evidence in [M5_T03_INDEPENDENT_REVIEW.md](M5_T03_INDEPENDENT_REVIEW.md):

- Validation suite: **3/0**.
- VAL-03 full modifiers + legacy defaults: **2/0**.
- Four dedicated VAL-04 processes: **1/0 each**, with exactly one disabled flag per process.
- Related cart regression: **1/0**.
- `m5_commerce_contracts`: **17/0**.
- Workspace with all flags true: **155 passed / 0 failed / 73 ignored across 43 groups**.
- fmt, full locked Clippy, and `git diff --check`: exit 0.
- No P0/P1/P2 finding and no required correction.
- Findings retained: inherited harness P3 observations; informational validation of the dedicated-process convention and pending orchestrator roadmap consolidation.

The review verified read-only validation, the 17-case soft matrix, hard-write behavior, modifier persistence, legacy defaults, and feature-disabled read/rejection behavior. B-20.1/B-20.2 divergences were asserted as current behavior only, never fixed or presented as VAL-05 parity.

## Final combined-tree verification by the orchestrator

A sandbox restart removed PostgreSQL after the hermetic gates. The documented recovery recipe restored disposable PG 18.7, cluster `18/main`, loopback-only, role `pizzora_it_admin`, and admin DB `pizzora_admin`. Completed hermetic work was not repeated after the restart.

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
| Workspace with all four flags true | **155 passed / 0 failed / 73 ignored across 43 groups** |
| Live `pg18_m5_cart_core` | **2 passed / 0 failed** |
| Live `pg18_m5_cart_persistence_concurrency` | **2 passed / 0 failed** |
| Live `pg18_m5_cart_validation` | **3 passed / 0 failed** |
| Live VAL-03 full + legacy | **2 passed / 0 failed** |
| Live VAL-04 cheese-disabled | **1 passed / 0 failed** |
| Live VAL-04 sauce-disabled | **1 passed / 0 failed** |
| Live VAL-04 standard-toppings-disabled | **1 passed / 0 failed** |
| Live VAL-04 half-and-half-disabled | **1 passed / 0 failed** |
| Live `pg18_m5_coupons` | **4 passed / 0 failed** |
| Live `pg18_m5_delivery` | **5 passed / 0 failed** |
| Live `pg18_m5_catalog` | **5 passed / 0 failed** |
| Live image/catalog regression | **1 passed / 0 failed** |
| Live `pg18_realtime_ws` | **10 passed / 0 failed** |
| Live `pg18_http_contracts` | **17 passed / 0 failed** |

**Selected live matrix: 55 passed / 0 failed.** This does not claim execution of every ignored workspace test.

## Live isolation and cleanup

- Pre-flight: no relevant active DB session and zero `pizzora_it_%` databases.
- Serial `--test-threads=1`; VAL-04 used four separate processes with exactly one false flag per process and the other three true.
- Final-run leftover `pizzora_it_5b92eada94ee` dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## Roadmap disposition and next task

M5-T03 remains **IN_PROGRESS** because VAL-05 requires the M5 plan review and four-entry-point B-20 parity. No production divergence was changed. T04 may proceed with Q-1/Q-2/Q-3 dispositions left open and UD-10 identity/stale behavior blocked.
