# B-20.2 — Inactive Modifier Lookup Reconciliation Evidence

- **Date:** 2026-12-11
- **Task:** B-20.2 (Implementor B)
- **Branch / base HEAD:** `m5-b202-impl` at `7e538f1da79d28262f0350fafe864b7ee1fd3f43`
- **Worktree:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202`
- **Status:** **IMPLEMENTED; AUTHORIZED FOCUSED LIVE VERIFICATION 2/0; INDEPENDENT REVIEW PENDING.**

## 1. Approved decision and scope

Owner decision D-04B approved Option A: the validation lookup retains inactive-but-existing rows so core can distinguish them from foreign references, while public catalog/menu display remains active-only. D-05 approved the containing M5 plan.

The implementation is limited to the assigned loader, its divergence note, a focused live test, this task record, and this evidence report. No core behavior, migration/schema, public display query, pricing/checkout/catalog production file, B-20.1 check, shared roadmap summary, milestone, blocker register, or Android file was changed.

## 2. Implementation

`load_extended_catalog_ref_lookup` no longer applies `WHERE is_active = TRUE` to:

- cheeses;
- sauces;
- standard toppings;
- half-and-half configs.

Each query retains `ORDER BY sort_order ASC, name ASC`. `standard_topping_order` is built from the standard-topping rows in that same order, so inactive rows now remain available to core soft views in canonical order without a separate ordering change.

Public menu/modifier display continues to use the separate active-only queries in `services/catalog.rs`; those queries were not edited.

## 3. Files changed

- `rust/crates/pizzora-api/src/services/cart.rs` — removed the four active-only validation-loader filters and documented validation/display separation.
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — updated only the B-20.2 divergence entry; live verification is explicitly pending.
- `rust/crates/pizzora-api/tests/pg18_m5_b202_inactive_modifiers.rs` — new two-test live matrix (both ignored by default).
- `docs/roadmap/tasks/B-20.2.md` — status, checklist, and status history.
- `docs/reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md` — this report.

## 4. Added live coverage

### Four entry points × four modifier kinds × inactive/foreign

The first test covers cheese, sauce, standard topping, and half-and-half config through cart replace, validate, quote, and checkout. It also asserts rejected writes/checkouts leave zero cart items and zero orders.

Expected behavior captured by the test at this HEAD:

| Path | Inactive-but-existing row | Foreign row |
|---|---|---|
| Cart replace | Core canonical `*_UNAVAILABLE` classification and resolved row name in the error message; existing API conversion emits `400 VALIDATION_ERROR` | `400` with canonical `*_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` |
| Quote | Same core classification and existing `400 VALIDATION_ERROR` envelope | Same canonical foreign 400 code |
| Checkout | Same core classification and existing `400 VALIDATION_ERROR` envelope | Same canonical foreign 400 code |
| Validate — cheese/sauce/standard topping | `200` soft `*_UNAVAILABLE` issue naming the resolved inactive row | `200` soft `*_UNAVAILABLE` issue with the canonical placeholder |
| Validate — half config | Existing API config pre-check returns `400 HALF_AND_HALF_UNAVAILABLE` before soft evaluation | `200` soft `HALF_AND_HALF_UNAVAILABLE` issue with placeholder |

The half-config fixtures use the exact configured left/right arrays, so B-20.1's exact-array rule does not mask the inactive/foreign result.

### Public display and soft views

The second test:

1. Proves all four public product-modifier collections include active rows and exclude inactive rows.
2. Temporarily activates selected rows, persists a cart containing every modifier kind and two standard toppings, then deactivates exactly those persisted rows.
3. Proves public menu queries still exclude the deactivated rows while retaining active rows.
4. Proves persisted soft views resolve the deactivated cheese, sauce, standard topping, and half config by their real names with `is_available=false`.
5. Proves the standard-topping view order is catalog `sort_order ASC, name ASC`: the deactivated row at `sort_order=0` remains before the active row at `sort_order=2`.

## 5. Commands and results

All commands ran from `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202/rust` unless noted.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked --no-run` | **PASS** — focused test compiles; this is not live execution |
| `cargo fmt --all -- --check` | **PASS** — no diff, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** — exit 0 |
| `cargo test --workspace` | **PASS** — **155 passed / 0 failed / 92 ignored across 50 groups**; baseline 155/0/90 across 49 changed only by the two new ignored live tests and their new test binary |

The hermetic run includes `validation_rejects_inactive_and_foreign_modifiers` and the other existing core vectors; all passed.

## 6. Authorized live execution and cleanup

Orchestrator `w1:p3` granted a serial live slot for only the new focused suite. The environment was PostgreSQL 18.7 at `127.0.0.1:5432`, using the authorized disposable admin role/database. No other live suite was run.

Command from `rust/`:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' \
  cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers \
  --all-features --locked -- --ignored --test-threads=1 --nocapture
```

Result: **2 passed / 0 failed / 0 ignored** in 1.50 seconds:

- `pg18_m5_b202_inactive_modifiers_reach_core_classification_across_entry_points` — **PASS**;
- `pg18_m5_b202_public_menu_stays_active_only_and_soft_views_show_inactive_rows` — **PASS**.

Disposable-database evidence:

1. Pre-run `SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname` returned no rows.
2. Post-run the same query returned only `pizzora_it_5932da584f1a`.
3. Exact-name cleanup terminated zero remaining backends and executed `DROP DATABASE "pizzora_it_5932da584f1a"` successfully.
4. Final identical query returned no rows; zero `pizzora_it_%` databases remain.

## 7. Limitations requiring coordination

1. **Only the authorized focused live suite was run.** Its two tests and all offline gates pass. No claim is made for any other live suite.
2. **Pre-existing hard-path envelope mapping is not canonical-code parity.** Core now receives inactive rows and returns its canonical `CheeseUnavailable`/`SauceUnavailable`/`StandardToppingUnavailable`/`HalfAndHalfUnavailable` variants. `From<DomainError> for ApiError` currently funnels those variants into `400 VALIDATION_ERROR`, with the canonical code and resolved row name in the message. Surfacing the canonical code directly as `error.code` would require a global `error.rs` mapping change outside the assigned file scope; no such change is claimed here.
3. **Existing inactive half-config validate pre-check remains unchanged.** Once the loader retains an inactive config, the existing API-level `ensure_half_and_half_config_matches` returns `400 HALF_AND_HALF_UNAVAILABLE` on validate before soft evaluation. B-20.1 was not edited.
4. **Older T03 live pins require orchestrator-managed reconciliation.** `pg18_m5_cart_validation.rs` deliberately records pre-B-20.2 behavior (`*_NOT_IN_PRODUCT` for inactive hard writes and placeholder soft messages). It was not edited or run under this task's file scope/live grant. A broader live run must coordinate updating those stale divergence pins rather than treating them as proof that D-04B failed.
5. These limitations are presented for independent review, not waived by the green focused result.

## 8. Finalization

Final offline gates are rerun after recording the live evidence. With those gates and the focused live suite green, the five owned files are committed on `m5-b202-impl`; the exact commit hash is included in the orchestrator completion report. No push is performed.
