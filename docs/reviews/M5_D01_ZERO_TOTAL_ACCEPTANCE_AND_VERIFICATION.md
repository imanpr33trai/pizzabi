# M5 D-01 / T07-ZERO-TOTAL — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | D-01 / `T07-ZERO-TOTAL` Option A — contract documentation and focused ZT-A tests |
| Approved decisions | D-01 Option A and D-05 ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§4, 9, 11) |
| Implementor | Implementor B (`w1:p5`) |
| Independent reviewer | `w1:p2` |
| Orchestrator | `w1:p3` |
| Implementation | `b4a6a1a8c022ec305edf174086cc336b25032e2f` |
| Independent review | `6cae44df08b588580faa339295e62b07f4341895` — **ACCEPT** |
| Integration merge | `7e1d06e455aaf20b903a042ec1848793413d43dd` — non-FF merge preserving implementation/review history |
| Date | 2026-12-12 |

## 1. Accepted contract and scope

The accepted Option A contract is now documented and proven by focused tests:

- Checkout rejects **if and only if** `(subtotal_paise - discount_paise) + delivery_fee_paise + tax_paise <= 0`.
- A fully discounted delivery basket with a positive serviceable fee is a valid fee-only, positive-payable order.
- A fully discounted pickup, or any final total of zero, returns `422 ZERO_ORDER_TOTAL`.
- The pricing quote remains stateless with no zero-total guard and returns the fee-only breakdown consistently.
- Delivery-minimum enforcement remains distinct and uses the pre-discount item subtotal.

The complete diff contains exactly three new files: the focused `pg18_m5_zero_total.rs` suite, the accepted-contract record, and the implementation/test evidence. **No production source, existing test, migration, Android, core, or shared-roadmap file changed.** Only in-memory payment gateways were used.

## 2. Independent review

Verdict: **ACCEPT** — [M5_D01_ZERO_TOTAL_INDEPENDENT_REVIEW.md](M5_D01_ZERO_TOTAL_INDEPENDENT_REVIEW.md). No P0/P1/P2 findings and no implementor correction required. Three P3 records are retained:

| ID | Severity | Disposition |
|---|---|---|
| D01-R-F01 | P3 | Changed-payload idempotency conflict is asserted on the COD lifecycle; Razorpay asserts accepted and terminal replay. Matches the approved matrix wording. |
| D01-R-F02 | P3 | No-residue assertions use global table counts, which are safe in the fresh per-test disposable-DB model and consistent with inherited M5 patterns. |
| D01-R-F03 | P3 | Evidence-record branch-status wording predates the implementation commit; the committed range itself is correct. |

## 3. ZT-A coverage proven

The six tests cover all approved matrix elements ZT-A-01…12:

- **ZT-A-01/07/10:** fee-only COD `201`/`PLACED` with exact order money `40000/40000/4000/0/4000`, payment/attempt `4000`, committed inventory; cancellation restores inventory with `CANCEL_RESTORE` and releases the slot; accepted and terminal same-key replays plus changed-payload conflict.
- **ZT-A-02/08/10:** fee-only Razorpay `PENDING_PAYMENT` with payment/attempt/outbox `4000`, no synchronous gateway call; cancellation releases active inventory/coupon/slot; accepted/terminal replays.
- **ZT-A-09:** in-memory gateway order exactly `4000`; supplied `3999` returns `PAYMENT_AMOUNT_MISMATCH` without state change; exact `4000` capture transitions to `PLACED` and commits lifecycle state.
- **ZT-A-03/04:** zero-fee delivery and full-discount pickup rejected `422 ZERO_ORDER_TOTAL` for both methods with complete no-residue evidence.
- **ZT-A-05/06:** partial totals exactly `35500` delivery and `31500` pickup.
- **ZT-A-11/12:** stateless fee-only quote `4000` with no checkout/coupon residue; pre-discount subtotal `40000` below the raised `50000` minimum returns `422 DELIVERY_MIN_ORDER_NOT_MET` with `min_order_paise=50000` before coupon/zero-total evaluation.

## 4. Final merged-state verification

Commands ran from `rust/` after integrating Q-3, B-20.2, B-20.1, and D-01 on stable 1.100.1.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 105 ignored across 53 groups**, exit 0 |
| `pg18_m5_zero_total` | **6/0** |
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
| **Selected live total** | **43 passed / 0 failed** |

The hermetic delta from the B-20.1 merged baseline (155/0/99 across 52 groups) is exactly D-01's six new ignored live tests and binary. All live invocations used the authorized loopback disposable PostgreSQL 18.7 environment and `--ignored --test-threads=1`.

## 5. Database hygiene

The orchestrator run's sole leftover, `pizzora_it_59b085b2c726`, was dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` remain intact. No production/shared database was accessed.

## 6. Acceptance and limitations

D-01 / `T07-ZERO-TOTAL` is accepted as resolved under the approved Option A contract. M5-T07 remains `IN_PROGRESS` solely for its remaining recorded gates (UD-10 quote verification); B-20 and Q-3 are resolved, worker Phase 2 is not authorized, and Q-1/Q-2 remain separate. The selected live matrix is not the final T08.2 exact-SHA full matrix.
