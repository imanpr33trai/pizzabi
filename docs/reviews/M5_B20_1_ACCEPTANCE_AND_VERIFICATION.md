# M5 B-20.1 — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | B-20.1 — exact-config half-and-half validation reconciliation |
| Approved decisions | D-04A Option A and D-05 ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§7, 9, 11) |
| Implementor | Implementor A (`w1:p1`) |
| Independent reviewer | `w1:p2` |
| Orchestrator | `w1:p3` |
| Implementation | `f14f97b1342be2fcd7595a22bfdd64d136c20136` |
| Independent review | `4595c1a7bb87533256e344b45fb1104fc7a7e15a` — **ACCEPT WITH LIMITATIONS** |
| Integration merge | `750f0610a307af5705925ed0b53bafdbabd55915` — non-FF merge preserving implementation/review history |
| Date | 2026-12-12 |

## 1. Accepted behavior and scope

The Rust-only exact left/right array-equality rejection (`HALF_AND_HALF_TOPPING_MISMATCH`) is removed for active half-and-half configs. Config-owned custom selections that differ from the preset arrays — including reordered/subset selections and product-allowed toppings outside the preset — are now accepted on cart replace, direct validate, pricing quote, and checkout whenever the canonical core rules allow them.

All canonical checks remain: config requirement, wrong-product ownership (`400 HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`), activity, per-half limits, left/right overlap, distinct-count limit, and topping membership. B-20.2 behavior is preserved: present-inactive configs continue to core, direct validate returns a soft 200 `HALF_AND_HALF_UNAVAILABLE` issue, and hard replace/quote/checkout return direct 400 `HALF_AND_HALF_UNAVAILABLE`. Public display, foreign-reference behavior, order-insensitive M3 normalization, and `error.rs` are unchanged. No compatibility flag, migration, or schema/data change.

The complete diff is limited to the six owned files: `services/cart.rs`, the B-20.1 contract-register note, the reconciled existing cart-validation suite, the new focused four-entry-point suite, the B-20.1 task record, and the implementation report.

## 2. Independent review

Verdict: **ACCEPT WITH LIMITATIONS** — [M5_B201_INDEPENDENT_REVIEW.md](M5_B201_INDEPENDENT_REVIEW.md). No P0/P1/P2 findings and no implementor correction required. Three P3 records remain:

| ID | Severity | Disposition |
|---|---|---|
| B201-OFF-R-01 | P3 | Test-comment/report wording accuracy for the custom-selection fixture; canonical behavior is still proven, including side-swapped/reordered acceptance in the existing matrix. No production/test correction required for acceptance; the wording should be corrected in future documentation-only work. |
| B201-OFF-R-02 | P3 | Pre-existing, out-of-D-04A scope: hard-path `HalfAndHalfToppingLimitExceeded`/`HalfAndHalfLeftRightOverlap` variants surface as 400 `VALIDATION_ERROR` through the unchanged catch-all while validate returns specific soft codes. Verified present at base `47b6968`; retained as a separate future error-mapping item, not a B-20.1 regression. |
| B201-OFF-R-03 | P3 | Coverage observation: canonical limit/overlap/distinct/membership cases directly cover validate and hard replace but not also quote/checkout; custom/wrong-product/inactive cases cover all four paths, and source inspection confirms unchanged canonical call paths. |

## 3. Independent live verification

| Suite | Result |
|---|---|
| `pg18_m5_b201_half_and_half` | **4 passed / 0 failed** |
| `pg18_m5_cart_validation` | **3 passed / 0 failed** |
| `pg18_m5_b202_inactive_modifiers` | **2 passed / 0 failed** |
| **Independent live total** | **9 passed / 0 failed** |

All live invocations were separate and serial (`--ignored --test-threads=1`) on the authorized loopback disposable PostgreSQL 18.7 environment. The reviewer's sole run leftover, `pizzora_it_2457572d51e2`, was dropped by exact name with zero `pizzora_it_%` databases remaining.

## 4. Orchestrator merged-state verification

Commands ran from `rust/` after integrating Q-3, B-20.2, and B-20.1 on stable 1.100.1.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 99 ignored across 52 groups**, exit 0 |
| `pg18_m5_b201_half_and_half` | **4/0** |
| `pg18_m5_b202_inactive_modifiers` | **2/0** |
| `pg18_m5_cart_validation` | **3/0** |
| `pg18_m5_q3_unavailable_contract` | **3/0** |
| `pg18_m5_quote_core` | **2/0** |
| `pg18_m5_quote_checkout_consistency` | **3/0** |
| `pg18_m5_checkout_validation_snapshots` | **4/0** |
| `pg18_m5_cart_core` | **2/0** |
| `pg18_m5_cart_persistence_concurrency` | **2/0** |
| VAL-03 | **2/0** |
| VAL-04, four dedicated processes with exactly one disabled feature per process | **4/0** |
| `pg18_phase8_reorder` | **6/0** |
| **Selected live total** | **37 passed / 0 failed** |

The hermetic delta from the B-20.2 merged baseline (155/0/95 across 51 groups) is exactly B-20.1's four new ignored live tests and binary. The first VAL-04 invocation in a combined loop failed at its mandatory explicit-feature precondition before assertions; all four processes passed after being run with the required environment. This was an invocation correction, not a regression.

The orchestrator run's sole leftover, `pizzora_it_34adbcf5e29d`, was dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` intact.

## 5. Acceptance and limitations

B-20.1 is accepted as `COMPLETED` under the approved D-04A scope. The three P3 records remain documented and do not block acceptance. The selected live matrix is not the final T08.2 exact-SHA matrix. Q-1/Q-2, UD-10, and UD-11 remain separate; M5-T07 remains `IN_PROGRESS`; worker Phase 2 was not started.
