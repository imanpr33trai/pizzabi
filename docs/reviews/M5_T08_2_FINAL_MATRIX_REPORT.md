# M5-T08.2 — Exact-SHA Final Commerce Matrix Report

| Field | Value |
|---|---|
| Date | 2026-12-14 |
| Exact execution SHA | `4e29d7f2c332a0c49e9e04a9dc911859c7563424` |
| SHA before and after execution | Identical: `4e29d7f2c332a0c49e9e04a9dc911859c7563424` |
| Execution grant | Owner authorized on 2026-12-14 |
| Environment | Loopback-only disposable PostgreSQL **18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, `127.0.0.1:5432`, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin` |
| Status | **EXECUTION COMPLETE — INDEPENDENT REVIEW AND OWNER ACCEPTANCE PENDING** |
| Scope boundary | Verification/evidence only; no production source, route, service, DTO, migration, core, Android, or behavior change. |

## 1. Execution summary

- Static gates: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` both passed.
- Hermetic workspace: **155 passed / 0 failed / 114 ignored across 56 groups**, exit 0.
- Focused hermetic contracts: catalog **6/0**, coupons **3/0**, delivery **4/0**, commerce **17/0**.
- Live commerce matrix: **97 passed / 0 failed** across the serial suites and dedicated VAL-04 processes below.
- No failure was hidden and no selective subset was used as the full matrix.
- Exact-SHA start and end matched. No code/test changes were made during execution.

All live suites used `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'` and `--ignored --test-threads=1`, each run separately and serially.

## 2. Live suite results

| Suite | Passed |
|---|---:|
| `pg18_m5_catalog` | 5 |
| `pg18_m5_cart_core` | 2 |
| `pg18_m5_cart_persistence_concurrency` | 2 |
| `pg18_m5_cart_validation` | 3 |
| `pg18_m5_coupons` | 4 |
| `pg18_m5_delivery` | 5 |
| `pg18_m5_quote_core` | 2 |
| `pg18_m5_quote_checkout_consistency` | 3 |
| `pg18_m5_checkout_idempotency_residue` | 3 |
| `pg18_m5_checkout_inventory_race` | 3 |
| `pg18_m5_checkout_lifecycle` | 2 |
| `pg18_m5_checkout_validation_snapshots` | 4 |
| `pg18_phase8_reorder` | 6 |
| `pg18_m5_q1_delivery_minimum` | 3 |
| `pg18_m5_q2_empty_cart` | 1 |
| `pg18_m5_q3_unavailable_contract` | 3 |
| `pg18_m5_b201_half_and_half` | 4 |
| `pg18_m5_b202_inactive_modifiers` | 2 |
| `pg18_m5_zero_total` | 6 |
| `pg18_m5_inventory_recipe_routes` | 5 |
| `pg18_http_contracts` | 17 |
| `pg18_m5_validation_persistence_flags` — VAL-03 | 2 |
| `pg18_m5_validation_persistence_flags` — VAL-04, exactly one disabled feature per dedicated process | 4 |
| `pg18_workers` | 4 |
| `pg18_capture_webhook_reconciliation` | 1 |
| `pg18_retry_idempotency` | 1 |
| **Total live** | **97 / 0** |

## 3. Complete 48-route acceptance matrix

All route IDs come from `rust/crates/pizzora-api/tests/common/m5/contract.rs::COMMERCE_ROUTES`. Each route now has either executed evidence or an explicit blocked limitation.

| Route ID(s) | Executed evidence |
|---|---|
| M5-CAT-001/002 | `pg18_m5_catalog`: public active catalog/menu, DTO and modifier wire checks |
| M5-CAT-003–006 | `pg18_m5_catalog`: owner category CRUD/conflicts/RBAC/cache |
| M5-CAT-007–010 | `pg18_m5_catalog`: owner product CRUD/conflicts/RBAC/cache |
| M5-CAT-011–012 | Catalog/fixtures plus quote/cart/modifier suites: variant create/update |
| M5-CAT-013–015 | `pg18_http_contracts`: image presign/confirm/delete and disabled-storage handling |
| M5-CAT-016–018 | Catalog/fixtures and owner CRUD coverage |
| M5-CAT-019–021 | Catalog/fixtures and owner CRUD coverage; B-20 suites also exercise topping references |
| M5-CART-001/002 | `pg18_m5_cart_core`, `pg18_m5_cart_persistence_concurrency` |
| M5-VAL-001 | `pg18_m5_cart_validation` plus Q-2's separate empty-validation regression |
| M5-CPN-001–004 | `pg18_m5_coupons` CPN-01–04 |
| M5-CPN-005 | `pg18_m5_coupons` CPN-03 delete-unused/soft-deactivate |
| M5-QUOTE-001 | `pg18_m5_quote_core`, consistency, Q-1, Q-2, Q-3 |
| M5-CHK-001 | `pg18_m5_checkout_idempotency_residue`, inventory race, lifecycle, snapshots, D-01 |
| M5-ZONE-001–005 | `pg18_m5_delivery` and Q-1 minimum-enforcement suites |
| M5-SLOT-001–005 | `pg18_m5_delivery` SLOT-01–04 and in-use delete guard |
| M5-CHK-S01–S07 | `pg18_m5_inventory_recipe_routes` (all five tests): owner-only RBAC, inventory list/create/update, idempotent adjust, immutable ledger, recipe overview/replace, residue assertions |
| UD-10-dependent quote identity | **BLOCKED — OWNER DECISION REQUIRED.** Option D is only a proposal; no implementation performed. |
| UD-11-dependent cart version/mutation/undo | **BLOCKED — OWNER DECISION REQUIRED.** Option B is only a proposal; no implementation performed. |

## 4. CPN-05 and SLOT-04 lifecycle disposition

Both remain **PARTIALLY SATISFIED**, per `docs/reviews/M5_T05_T06_LIFECYCLE_ACCEPTANCE_RECONCILIATION.md`:

- Accepted: pending reservation, commit-on-success, failure-then-cancel release, usage-on-commit evidence for coupons and slots.
- Missing: expiry-release assertions for coupon and slot reservations.
- Business-contract question: committed-COD cancellation keeps the already-committed coupon redeemed; current behavior is recorded and was not altered.
- Worker Expiry Phase 2 remains unauthorized under D-02.

No expiry-release evidence is claimed by this report.

## 5. Database isolation and cleanup

- Pre-flight: cluster online, PostgreSQL 18.7, zero `pizzora_it_%` databases, zero active non-idle sessions.
- Each test used the established fresh migrated `pizzora_it_<12hex>` database.
- Every live suite ran separately and serially; no concurrent DB test process was used.
- The sole final leftover, `pizzora_it_619d09071304`, was dropped by exact name after the matrix.
- Final inventory: **zero `pizzora_it_%` databases and zero active non-idle sessions**. `pizzora_admin` and `pizzora_it_admin` remain intact.

## 6. Exact-SHA and modified-file evidence

Execution start and end both reported:

```text
4e29d7f2c332a0c49e9e04a9dc911859c7563424
```

The working tree had no tracked changes during the run. The intentionally untracked Android Room schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remained untouched and excluded.

## 7. Boundary and owner acceptance

This report establishes completed exact-SHA execution of the final matrix. It does **not** mark M5 complete and does not constitute owner acceptance. Independent review and owner acceptance remain required separately.
