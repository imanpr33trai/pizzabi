# M5 Q-2 — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | Q-2 — empty-quote behavior reconciliation |
| Approved decision | D-05 ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§9, 11) |
| Implementor | Implementor B (`w1:p5`) |
| Independent reviewer | `w1:p2` |
| Implementation | `fb8e6b2184e00e0e930159aa2e9c48b842fd0330` |
| Independent review | `d1d1917dfd362b3195999f0a8721e23d23353fa2` — **ACCEPT** |
| Integration merge | `9be12ad819995e2944eb1bba97ca4105a162d32a` |
| Date | 2026-12-13 |

## 1. Accepted behavior and scope

`PricingService::quote_price` now rejects `items=[]` at the quote entry, before feature checks, parsing, database acquisition, address resolution, or zone resolution. The response is direct HTTP **400** with `error.code = EMPTY_CART`, the accepted message “At least one cart item is required for a pricing quote,” and empty details.

The production scope is one early guard in `services/pricing.rs`. Nonempty quote behavior, Q-1 delivery-minimum enforcement, checkout, the nested error envelope, cart validation's separate canonical empty behavior, core, migrations, and Android files are unchanged.

## 2. Independent review

Verdict: **ACCEPT** — [M5_Q2_INDEPENDENT_REVIEW.md](M5_Q2_INDEPENDENT_REVIEW.md). No P0/P1/P2 findings; no corrections required.

Two P3 observations remain:

| ID | Finding | Disposition |
|---|---|---|
| Q2-R-F01 | Guard ordering is proven behaviorally with a nonexistent address rather than instrumenting DB calls. | Non-blocking; route-outcome proof is sufficient. |
| Q2-R-F02 | Contract-note wording initially recorded implementor results; the independent rerun now reproduces them without claiming independent acceptance. | Non-blocking. |

## 3. Independent live verification

| Suite | Result |
|---|---|
| `pg18_m5_q2_empty_cart` | **1 passed / 0 failed** |
| `pg18_m5_quote_core` | **2 passed / 0 failed** |
| `pg18_m5_cart_validation` | **3 passed / 0 failed** |
| **Independent live total** | **6 passed / 0 failed** |

The focused test proves guard ordering with a nonexistent address, the exact empty-quote envelope, ordinary one-item quote totals, and the separate empty cart-validation response. The reviewer's leftover `pizzora_it_e97fd59dfac9` was dropped by exact name.

## 4. Orchestrator final merged-state verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 109 ignored across 55 groups**, exit 0 |
| Q-2 focused suite | **1/0** |
| Q-1 delivery minimum | **3/0** |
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
| **Selected live total** | **47 passed / 0 failed** |

The hermetic delta from the Q-1 baseline (155/0/108 across 54 groups) is exactly Q-2's one new ignored live test and binary. The first Q-2 live attempt was blocked by a sandbox reset; the environment was restored with the documented recipe before the successful run.

The orchestrator run's sole leftover, `pizzora_it_75fab3135ffe`, was dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` remain intact.

## 5. Acceptance and limitations

Q-2 is accepted as `COMPLETED`. Q-1/Q-2/Q-3 and B-20.1/B-20.2 are now all resolved. M5-T07 remains `IN_PROGRESS` only for UD-10; UD-10/UD-11 remain blocked. Worker-expiry Phase 2 is not authorized. The selected live matrix is not the final T08.2 exact-SHA full matrix.
