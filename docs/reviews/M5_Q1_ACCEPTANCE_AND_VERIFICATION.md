# M5 Q-1 — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | Q-1 — delivery-minimum quote parity |
| Approved decision | D-05 ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§9, 11) |
| Implementor | Implementor A (`w1:p1`) |
| Independent reviewer | `w1:p2` |
| Implementation | `d83f2e6c1e09f2a8272eaeb5ab5d1a54c3670713` |
| Independent review | `3d2dcaa33a8a75df91677d886c01c23a9f7136e9` — **ACCEPT** |
| Integration merge | `14e79f0bba3344e99a833669367c7894adea778a` |
| Date | 2026-12-12 |

## 1. Accepted behavior and scope

The pricing quote now enforces the delivery minimum at the established zone-resolution boundary. For delivery only, the service compares pre-discount `evaluated.subtotal_paise` with the zone's `min_order_paise` and returns `422 DELIVERY_MIN_ORDER_NOT_MET` with the checkout's existing message form and the decimal-string `min_order_paise` detail. The check is after zone fetch and before fee assignment/coupon validation, matching checkout's ordering.

Pickup, unserviceable-zone behavior, fee/zone semantics, integer arithmetic, checkout, and the error envelope are unchanged. Production scope is one block in `services/pricing.rs`; other changes are the Q-1 contract-register note, reconciled quote suites, new focused suite, task record, and evidence. No migration, helper refactor, Q-2 change, Q-3 change, D-01 change, or Android change.

## 2. Independent review

Verdict: **ACCEPT** — [M5_Q1_INDEPENDENT_REVIEW.md](M5_Q1_INDEPENDENT_REVIEW.md). No P0/P1/P2 findings; no corrections required.

Three P3 observations remain:

| ID | Finding | Disposition |
|---|---|---|
| Q1-R-F01 | The pre-discount coupon case proves quote behavior; checkout's unchanged basis is confirmed by source inspection rather than a second live coupon-parity assertion. | Non-blocking. Required below-minimum parity is asserted live. |
| Q1-R-F02 | Q-2 zone-free empty-items behavior remains open/preserved. | Explicitly outside Q-1. |
| Q1-R-F03 | D-01 zero-total live suite was not rerun in the review assignment; its fixtures are unaffected. | Non-blocking; orchestrator final matrix reran it at 6/0. |

## 3. Independent live verification

| Suite | Result |
|---|---|
| `pg18_m5_q1_delivery_minimum` | **3 passed / 0 failed** |
| `pg18_m5_quote_core` | **2 passed / 0 failed** |
| `pg18_m5_quote_checkout_consistency` | **3 passed / 0 failed** |
| `pg18_m5_b202_inactive_modifiers` | **2 passed / 0 failed** |
| **Independent live total** | **10 passed / 0 failed** |

Evidence includes below/exact/above boundaries, pre-discount basis, pickup and unserviceable-zone preservation, identical quote/checkout envelopes, and no orders on rejection. The reviewer's leftover `pizzora_it_8dc6d48dacdb` was dropped by exact name.

## 4. Orchestrator final merged-state verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 108 ignored across 54 groups**, exit 0 |
| Q-1 focused suite | **3/0** |
| Quote core | **2/0** |
| Quote/checkout consistency | **3/0** |
| B-20.2 inactive modifiers | **2/0** |
| D-01 zero-total | **6/0** |
| B-20.1 half-and-half | **4/0** |
| Cart validation | **3/0** |
| Q-3 unavailable contract | **3/0** |
| Checkout validation snapshots | **4/0** |
| Cart core | **2/0** |
| Cart persistence/concurrency | **2/0** |
| VAL-03 | **2/0** |
| VAL-04, four dedicated processes with exactly one disabled feature per process | **4/0** |
| Phase 8 reorder | **6/0** |
| **Selected live total** | **46 passed / 0 failed** |

All live invocations were separate and serial (`--ignored --test-threads=1`) on the authorized loopback disposable PostgreSQL 18.7 environment. The hermetic delta from the D-01 baseline (155/0/105 across 53 groups) is exactly Q-1's three new ignored live tests and one binary.

The orchestrator run's sole leftover, `pizzora_it_43240a624e5c`, was dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` remain intact.

## 5. Acceptance and limitations

Q-1 is accepted as `COMPLETED`. Q-2 remains separate and queued. M5-T07 remains `IN_PROGRESS` only for UD-10; UD-10/UD-11 remain blocked. Worker-expiry Phase 2 is not authorized.
