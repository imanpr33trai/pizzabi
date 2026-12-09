# M5-T05 — Independent Acceptance and Combined Verification

**Date:** 2026-12-08
**Branch / HEAD:** `rust-m4-auth` at `920f9418af5453ace2178dab0d1dd2b742071b71`
**Task status:** **IN_PROGRESS** — reviewed live scope accepted; CPN-05 lifecycle and Q-1 remain open.

## Acceptance layers

- **Implementation:** Session 1 completed `tests/pg18_m5_coupons.rs` (4 live tests, no production change).
- **Independent review:** Session 2 returned **ACCEPT**, scoped to CPN-01–CPN-04. Report: [M5_T05_INDEPENDENT_REVIEW.md](M5_T05_INDEPENDENT_REVIEW.md).
- **Owner acceptance:** not separately recorded.
- **Not completed:** pending reservation, commit-on-success, failure/expiry/cancel release, and usage-increment-only-on-commit require M5-T07. Q-1 is open and untouched.

## Independent review evidence

- Two reviewer runs of `pg18_m5_coupons`: **4/0 each**, providing repeat race evidence.
- Related image/catalog regression: **1/0**.
- `m5_coupons_contracts`: **3/0**.
- fmt, full locked Clippy, and `git diff --check`: exit 0.
- Fresh workspace: **155 passed / 0 failed / 63 ignored across 39 groups**.
- Source verification covered eligibility/listing, code normalization, owner CRUD/delete semantics, and the sequential validate-stage 422 versus concurrent reserve-stage 409 distinction.
- Three final-global-use races verified against real `FOR UPDATE` coupon-row locking and DB invariants, not timing.
- No P0/P1/P2 finding and no required correction.
- Findings retained: T05-LIVE-F01 P3 optional race-test flake hardening; T05-LIVE-F02 P3 inherited harness observations; T05-LIVE-F03 info unrelated non-Pizzora process with no DB session.
- Review-run leftover `pizzora_it_49f7199ac2c4` dropped by exact name; zero leftover test DBs.

## Orchestrator final combined-tree verification

| Check | Result |
|---|---|
| `git diff --check` | PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `m5_coupons_contracts` | **3 passed** |
| `m5_delivery_contracts` | **4 passed** |
| `m5_catalog_contracts` + `m5_commerce_contracts` | **6 + 17 passed** |
| RT-01 policy | **4 passed** |
| API-02 client-IP | **5 passed** |
| API-01 metric regression | **1 passed** |
| Config trusted-proxy | **4 passed** |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 63 ignored across 39 groups** |
| Live `pg18_m5_coupons` | **4 passed / 0 failed**, 2.39s |
| Live `pg18_m5_delivery` | **5 passed / 0 failed**, 3.43s |
| Live `pg18_m5_catalog` | **5 passed / 0 failed**, 3.67s |
| Live image/catalog regression | **1 passed / 0 failed**, 0.60s |
| Live `pg18_realtime_ws` | **10 passed / 0 failed**, 14.00s |
| Live `pg18_http_contracts` | **17 passed / 0 failed**, 51.05s |

**Selected live matrix: 42 passed / 0 failed.** This is not a claim that every ignored workspace test was executed.

## Live isolation and cleanup

- Pre-flight: no active relevant DB session and zero `pizzora_it_%` databases.
- Disposable loopback PostgreSQL 18.7, cluster `18/main`, role `pizzora_it_admin`, admin DB `pizzora_admin`.
- All live suites ran serially with `--test-threads=1` under the pinned Rust 1.88.0 toolchain.
- Final-run leftover `pizzora_it_71109a294fbf` was dropped by exact name only.
- Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## Next implementation split

M5-T05 remains **IN_PROGRESS** for its T07-dependent lifecycle. The next authorized work is **M5-T02**, split into disjoint packages because M5-T03 depends on T02 and cannot start concurrently:

- **Session 1:** M5-CART-01/02 — ownership/IDOR, replace/clear, merge, limits, and response shape.
- **Session 4:** M5-CART-03/04 — persistence/modifier round-trips and concurrent whole-cart replacement with DB invariants.

Separate test files and implementation reports prevent overlapping ownership. Live DB execution is serialized. T03, UD-11 versioning behavior, and B-20 parity remain gated.
