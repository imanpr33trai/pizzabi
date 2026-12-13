# Independent Review — T08.2 Prerequisite Inventory/Recipe Routes

- **Review date:** 2026-12-13
- **Worktree / branch:** `/workspace/worktree/pizzabi-m5-t082-pre`, `m5-t082-pre-impl`
- **Reviewed implementation:** `412be162eae91b7e79350896158cb5c4e2f34d80`
- **Diff range:** `45bc822..412be162eae91b7e79350896158cb5c4e2f34d80`
- **Approved scope:** owner-approved T08.2 prerequisite in `docs/reviews/M5_T08_2_EXACT_SHA_PLAN.md` §§5, 6, and 10; implementor evidence `docs/reviews/M5_T08_2_INVENTORY_RECIPE_ROUTES_REPORT.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for this prerequisite.

## Verdict

**ACCEPT**

The implementation is exactly the authorized verification-only scope: one new focused live test file plus its report. The five tests explicitly map M5-CHK-S01 through M5-CHK-S07 to real HTTP assertions and database invariants against the existing owner inventory and recipe contracts. Owner/RBAC behavior, persistence, operation-id idempotency/conflict handling, immutable ledger ordering, recipe replacement, negative paths, and zero cart/order residue are all verified. Offline gates and the authorized focused live suite pass independently. No implementation corrections are required for this prerequisite.

## Scope and behavior-of-record verification

The complete diff contains exactly two new files:

- `rust/crates/pizzora-api/tests/pg18_m5_inventory_recipe_routes.rs`
- `docs/reviews/M5_T08_2_INVENTORY_RECIPE_ROUTES_REPORT.md`

There are no production, service, route, DTO, OpenAPI, migration, core, Android, or shared-roadmap changes. `tests/common/mod.rs` is untouched; existing role fixtures and `seed_full_storefront_via_owner_api` are sufficient. `git diff --check` is clean for the worktree and full range.

Assertions mirror the existing contracts in `routes/owner_ops.rs`, `services/recipes.rs`, and `pizzora-db/src/inventory.rs`:

- owner inventory routes require `owner:inventory_manage`; owner recipe routes require `owner:recipes_manage`;
- inventory listing is ordered by ingredient name and returns on-hand, reserved, available, and low-stock fields;
- initial stock writes one deterministic initial RESTOCK ledger entry only when stock is positive;
- adjustment is transactional, operation-id idempotent, payload-conflict aware, and stock-floor protected;
- ledger listing is newest-first with an unfiltered option;
- recipe PUT validates target/ingredients and replaces existing target lines inside a transaction.

No behavior is changed or invented to make the tests pass.

## Route coverage evidence

### M5-CHK-S01 — GET `/api/v1/owner/inventory`

The RBAC matrix proves owner 200 and both customer and kitchen staff 403 `MISSING_PERMISSION`. The list/create test proves name-ascending order and exact `on_hand_qty`, `reserved_qty`, `available_qty`, and low-stock behavior, including available = on-hand − reserved.

### M5-CHK-S02 — POST `/api/v1/owner/inventory`

Owner creation returns 201 and persists initial stock and DTO fields. A positive initial quantity creates exactly one `RESTOCK` entry with `operation_id = initial:{ingredient_id}`, exact delta, zero reserved delta, and no order. Zero initial stock creates no ledger rows. The RBAC matrix uses valid payloads for rejected attempts and verifies that customer/kitchen creates do not persist ingredients.

### M5-CHK-S03 — PATCH `/api/v1/owner/inventory/{id}`

Owner 200 updates name, threshold, active state, and unit through separate requests while stock remains untouched. Exact errors are asserted for malformed UUID (400 `INVALID_UUID`), unknown ingredient (404 `INGREDIENT_NOT_FOUND`), blank name (400 `INVALID_INGREDIENT_NAME`), and negative threshold (400 `INVALID_THRESHOLD`).

### M5-CHK-S04 — POST `/api/v1/owner/inventory/adjust`

The suite proves:

- `RESTOCK +500` applies once and produces exact stock;
- identical operation-id replay returns current stock without double-applying, with database ledger count exactly one for that operation;
- reused operation id with a changed delta returns 409 `OPERATION_ID_CONFLICT` without changing stock;
- `MANUAL_ADJUST −300` records the negative movement and exact resulting stock;
- all listed negatives return their exact errors: nonpositive RESTOCK and zero delta (400 `INVALID_DELTA_QTY`), disallowed reason (400 `INVALID_ADJUST_REASON`), malformed ingredient UUID (400 `INVALID_UUID`), blank operation id (400 `INVALID_OPERATION_ID`), unknown ingredient (404 `INGREDIENT_NOT_FOUND`), and stock-floor violation (422 `INSUFFICIENT_AVAILABLE_STOCK`);
- after all rejected operations, stock remains 1200 and ledger length remains three, proving no stock/history mutation.

### M5-CHK-S05 — GET `/api/v1/owner/inventory/ledger`

Filtered history contains initial, restock, and manual-adjust entries in newest-first order (`created_at DESC, id DESC` in source), with exact operation ids, reasons, and signed deltas. The original initial entry is preserved, demonstrating append-only history. The unfiltered route returns the same history when only one ingredient exists.

### M5-CHK-S06 — GET `/api/v1/owner/recipes`

The response deserializes as `RecipesOverviewResponse` and proves the seeded variant binding (dough 250 with ingredient identity/name), empty crust binding, and topping binding (cheese 50). Subsequent GETs reflect every crust, variant, and topping replacement.

### M5-CHK-S07 — PUT `/api/v1/owner/recipes`

Crust PUT creates dough 100, then replaces it with dough 50 plus cheese 20 rather than appending; the old line is gone. Variant replacement changes dough 250 to 300 and topping replacement changes cheese 50 to 75, with subsequent GET assertions for all three target types and preservation of the crust replacement. Exact negatives are asserted: quantity zero (400 `INVALID_RECIPE_QUANTITY`), unknown ingredient (400 `INGREDIENT_NOT_FOUND`), unknown variant (404 `VARIANT_NOT_FOUND`), and malformed target UUID (400 `INVALID_UUID`).

### Residue

Each of the five tests ends with `cart_items = 0` and `orders = 0` assertions, not merely successful route responses.

## Findings

| ID | Severity | Finding | Required for acceptance |
|---|---|---|---|
| T082-R-F01 | P3 | S07's negative cases assert exact error envelopes but do not re-read recipe bindings after rejection. Source inspection shows quantity/UUID/target/ingredient validation occurs before recipe deletion/insertion, so no mutation is expected; this is an optional extra assertion, not missing required evidence. | No |
| T082-R-F02 | P3 | Unfiltered ledger behavior is asserted in a single-ingredient database, adequate for proving the unfiltered route works but not a multi-ingredient pagination/filtering matrix. The prerequisite does not request pagination or multi-ingredient ordering coverage. | No |
| T082-R-F03 | P3 | This is the prerequisite only. It does not execute the full 48-route T08.2 matrix, map other route IDs, or resolve OpenAPI/DTO, CPN-05/SLOT-04, or UD-10/UD-11 decisions. Those remain with the orchestrator/owner per the approved plan. | No |

No P0, P1, or P2 findings were found. No corrections are required for this prerequisite.

## Independently executed commands and results

Cargo commands ran from `/workspace/worktree/pizzabi-m5-t082-pre/rust`; Git commands from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 114 ignored across 56 groups**, independently tallied |
| `cargo test -p pizzora-api --test pg18_m5_inventory_recipe_routes --all-features --locked --no-run` | exit 0; focused suite compiled successfully |
| `git diff --check` | exit 0 |
| `git diff --check 45bc822..412be162eae91b7e79350896158cb5c4e2f34d80` | exit 0 |

### Authorized live suite

Run separately and serially from `/workspace/worktree/pizzabi-m5-t082-pre/rust`:

```bash
DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_inventory_recipe_routes --all-features --locked -- --ignored --test-threads=1
```

Result: exit 0; **5 passed / 0 failed**, 2.04s. All five tests passed individually. No other live suite was run.

## Live environment and cleanup evidence

- Environment identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`, `rolcanlogin=t`.
- Initial and immediate pre-live checks found zero `pizzora_it_%` databases and no other active session on `pizzora_admin` or `pizzora_it_%`.
- After the focused run, the sole leftover was **`pizzora_it_7a8a1d5388a9`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_7a8a1d5388a9";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Remaining limitations and acceptance boundary

This acceptance covers only the owner inventory/recipe prerequisite M5-CHK-S01 through S07. It does not constitute final T08.2 or M5 acceptance and does not resolve the broader plan's OpenAPI/DTO, lifecycle, UD-10, or UD-11 decisions. The three P3 observations above remain documented and non-blocking. No branch was pushed and no production/test code was modified by the reviewer.
