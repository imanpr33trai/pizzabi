# M5 B-20.2 — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | B-20.2 — inactive catalog-row filtering reconciliation |
| Approved decisions | D-04B Option A and D-05 ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§8, 9, 11) |
| Implementor | Implementor B (`w1:p5`) |
| Independent reviewer | `w1:p2` |
| Orchestrator | `w1:p3` |
| Initial implementation | `fc4c85dd1799da67ea929852d2433fe4b5ed72b1` |
| Initial review | `d7cefec5ce8a5881bfc07121734ed8345d0921ee` — **REQUEST CHANGES** |
| Correction | `91d11a15e60484811d4ad6dbad8cb26e7b57474b` |
| Independent re-review | `a119fcdc85f67533a34f2c97de84587a1c19182c` — **ACCEPT** |
| Integration merge | `fe8ac50f038ff5256e9c589469fb898ad2b17ab1` — non-FF merge preserving the complete implementation/review history |
| Date | 2026-12-11 |

## 1. Accepted behavior and scope

The validation/view lookup now retains inactive-but-existing cheese, sauce, standard-topping, and half-and-half rows with canonical `sort_order ASC, name ASC` ordering. Public catalog/menu queries remain separately active-only.

For all four modifier kinds:

- cart replace, pricing quote, and checkout return HTTP **400** with direct canonical `*_UNAVAILABLE` codes and resolved-row messages;
- direct cart validation returns HTTP **200** with soft `*_UNAVAILABLE` issues;
- foreign/not-in-product references retain their canonical direct `*_NOT_IN_PRODUCT` behavior;
- persisted soft views resolve inactive rows by name and retain canonical standard-topping order;
- rejected operations leave no cart/order residue.

The production scope is limited to the four loader filters in `services/cart.rs`, the inactive half-config continuation in the same file, and four explicit inactive `DomainError` mappings in `error.rs`. The active-config exact-array rule remains unchanged for B-20.1. No pricing/checkout/catalog production, core, migration/schema, Android, UD-10/UD-11, or worker-expiry change is included.

## 2. Independent findings and resolution

The original independent review returned **REQUEST CHANGES**:

- **B202-R-F01 (P1):** hard paths returned `400 VALIDATION_ERROR` rather than direct canonical inactive codes. Resolved by explicit mappings for only the four inactive variants and exact-envelope assertions.
- **B202-R-F02 (P1):** direct validate rejected inactive half configs before soft evaluation. Resolved by allowing present inactive configs to continue to core while preserving wrong-product ownership and active-config exact-array behavior.
- **B202-R-F03 (P2):** the pre-existing cart-validation matrix was stale and red. Resolved by reconciling all inactive hard/soft expectations and comments without weakening foreign, read-only, active-mismatch, or residue coverage.

The independent re-review returned **ACCEPT**, with no remaining P0/P1/P2/P3 findings. Evidence: [initial review](B20_2_INDEPENDENT_REVIEW.md), [re-review](B20_2_REREVIEW.md), and [corrected implementation evidence](B20_2_INACTIVE_MODIFIER_RECONCILIATION.md).

## 3. Final merged-state verification

Commands ran from `rust/` after merging Q-3 and B-20.2 on stable 1.100.1.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 95 ignored across 51 groups**, exit 0 |
| `pg18_m5_b202_inactive_modifiers` | **2/0** |
| `pg18_m5_cart_validation` | **3/0** |
| `pg18_m5_q3_unavailable_contract` | **3/0** |
| `pg18_m5_quote_core` | **2/0** |
| `pg18_m5_quote_checkout_consistency` | **3/0** |
| `pg18_m5_checkout_validation_snapshots` | **4/0** |
| `pg18_m5_cart_core` | **2/0** |
| `pg18_m5_cart_persistence_concurrency` | **2/0** |
| `pg18_m5_validation_persistence_flags` — two VAL-03 tests | **2/0** |
| VAL-04, four dedicated processes with exactly one disabled feature per process | **4/0** |
| `pg18_phase8_reorder` | **6/0** |
| **Selected live total** | **33 passed / 0 failed** |

All live invocations used the authorized loopback disposable PostgreSQL 18.7 environment and `--ignored --test-threads=1`.

An initial combined invocation of the validation/flags suite ran VAL-04 without its mandatory explicit feature environment and failed at the harness precondition before its assertions. The two VAL-03 tests in that invocation passed. VAL-04 was then rerun correctly in four dedicated processes, all passing; this was a test-invocation correction, not a production regression.

## 4. Database hygiene

Pre-live inventory was zero `pizzora_it_%` databases. Cleanup was limited to exact names created by the verification runs:

- `pizzora_it_d03e66c63cdc`
- `pizzora_it_9db5be67312d`

Both were dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` remain intact. No production/shared database was accessed.

## 5. Acceptance and limitations

B-20.2 is accepted as `COMPLETED`. The selected live matrix is not the final T08.2 exact-SHA full matrix. B-20.1 remains a separate task and must preserve this inactive-row behavior while removing only the active-config exact-array restriction. M5-T07 remains `IN_PROGRESS`; Q-1/Q-2 and UD-10/UD-11 remain separate; worker Phase 2 was not started.
