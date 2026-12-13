# T08.2 Prerequisite Implementation Report — Owner Inventory/Recipe Route Verification (M5-CHK-S01…S07)

| Field | Value |
|---|---|
| Task | **T08.2 prerequisite — owner inventory/recipe route verification tests** (owner-approved 2026-12-13, [M5_T08_2_EXACT_SHA_PLAN.md](M5_T08_2_EXACT_SHA_PLAN.md) §5 route matrix, §6.1 newly required verification work, §10.4 owner authorization) |
| Session | Session 1 / implementation agent (w1:p1) — owner of the prerequisite in the designated worktree |
| Date | 2026-12-13 |
| Worktree / branch | `/workspace/worktree/pizzabi-m5-t082-pre`, branch `m5-t082-pre-impl` |
| Base | `45bc822` (T08.2 exact-SHA verification plan submission) |
| Status | Implementation and live verification complete for all seven routes. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. |
| Scope discipline | Exactly ONE new test file plus this report. No production source, route, service, DTO, OpenAPI, migration, core, Android, or shared-roadmap change; no `tests/common/mod.rs` fixture additions were required (existing role fixtures and `seed_full_storefront_via_owner_api` sufficed). |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- **Two live attempts.** The first granted slot failed pre-flight: a sandbox reset had wiped PostgreSQL entirely (no `psql`, missing `/usr/lib/postgresql`, `/var/lib/postgresql`, `/etc/postgresql`, zero dpkg postgres packages, `127.0.0.1:5432` connection refused). Per `docs/roadmap/NEXT_TASK.md` line 40 protocol the blocker was reported to the orchestrator instead of reprovisioning; the orchestrator restored the environment using the documented NEXT_TASK.md recipe and regranted the slot.
- Pre-flight before the successful live run: `psql` present, `SELECT version()` = PostgreSQL 18.7, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as granted by the orchestrator.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test (migrations 0001–0011); serial `--test-threads=1`; deterministic fixtures (owner/customer/kitchen-staff role fixtures, `seed_full_storefront_via_owner_api` for recipe targets and seeded bindings).

## 2. What the suite proves

New focused live suite `rust/crates/pizzora-api/tests/pg18_m5_inventory_recipe_routes.rs` — **5 ignored tests**, one fresh isolated database each. Every assertion mirrors the accepted source contract in `rust/crates/pizzora-api/src/routes/owner_ops.rs`, `rust/crates/pizzora-api/src/services/recipes.rs`, and `rust/crates/pizzora-db/src/inventory.rs`; no behavior was invented and no production change was needed to make any test pass.

### Route-to-test mapping

| Route ID | Route | Test(s) | Key evidence |
|---|---|---|---|
| M5-CHK-S01 | GET `/api/v1/owner/inventory` | RBAC matrix; list/create | Owner 200; customer/kitchen 403 `MISSING_PERMISSION`; list returns created ingredients in `name ASC` order with `on_hand_qty`/`reserved_qty`/`available_qty` (`available = on_hand − reserved`, generated column) and `is_low_stock = available <= low_stock_threshold` |
| M5-CHK-S02 | POST `/api/v1/owner/inventory` | RBAC matrix; list/create | Owner 201; initial stock persisted; exactly one initial `RESTOCK` ledger entry with deterministic `operation_id = initial:{ingredient_id}`, `delta_on_hand = initial_stock`, `order_id = null`; zero initial stock creates no ledger rows; rejected customer/kitchen creates persist nothing |
| M5-CHK-S03 | PATCH `/api/v1/owner/inventory/{id}` | RBAC matrix; update/errors | Owner 200 returns the updated DTO (name/threshold/is_active/unit) with stock untouched; 400 `INVALID_UUID` for a malformed id; 404 `INGREDIENT_NOT_FOUND` for an unknown id; 400 `INVALID_INGREDIENT_NAME` (blank name); 400 `INVALID_THRESHOLD` (negative threshold) |
| M5-CHK-S04 | POST `/api/v1/owner/inventory/adjust` | RBAC matrix; adjust/ledger | Owner 200; `RESTOCK +500` applies once; identical `operation_id` replay returns the current item with **no double-apply and no new ledger row** (DB `count(*) = 1` for the operation id); same id with a different payload → 409 `OPERATION_ID_CONFLICT` with stock unchanged; `MANUAL_ADJUST −300` records a negative movement; negatives: 400 `INVALID_DELTA_QTY` (RESTOCK ≤ 0 and zero delta), 400 `INVALID_ADJUST_REASON` (`RESERVE`), 400 `INVALID_UUID`, 400 `INVALID_OPERATION_ID` (blank), 404 `INGREDIENT_NOT_FOUND`, 422 `INSUFFICIENT_AVAILABLE_STOCK` — none mutate stock or history |
| M5-CHK-S05 | GET `/api/v1/owner/inventory/ledger` | RBAC matrix; list/create; adjust/ledger | Owner 200; filtered ledger returns the ingredient's immutable history **newest-first** (`created_at DESC, id DESC`) with original entries preserved (append-only); unfiltered ledger returns the same history when only one ingredient exists |
| M5-CHK-S06 | GET `/api/v1/owner/recipes` | RBAC matrix; recipes | Owner 200 returns `RecipesOverviewResponse` with `variants`/`crusts`/`toppings` bindings: seeded variant (dough 250 with ingredient name/unit), crust (empty lines), topping (cheese 50); subsequent GETs reflect every replacement |
| M5-CHK-S07 | PUT `/api/v1/owner/recipes` | RBAC matrix; recipes | Owner 200 returns `RecipeBindingDto` (target type/id/label + lines); PUT **replaces, not appends**: crust dough 100 → dough 50 + cheese 20 (old line gone), variant 250 → 300, topping 50 → 75; negatives: 400 `INVALID_RECIPE_QUANTITY` (qty 0), 400 `INGREDIENT_NOT_FOUND` (unknown ingredient), 404 `VARIANT_NOT_FOUND` (unknown target), 400 `INVALID_UUID` (malformed target id) |

**RBAC (all seven routes):** each route is exercised with the established role fixtures — customer and kitchen staff are both rejected with 403 `MISSING_PERMISSION`, and the owner succeeds with the contract status (S01 200, S02 201, S03 200, S04 200, S05 200, S06 200, S07 200). Valid request bodies are used for every attempt so the 403 is attributable to permissions, not validation.

**Residue:** every test asserts `SELECT count(*) FROM cart_items = 0` and `SELECT count(*) FROM orders = 0` at the end — no unintended cart/order residue from any inventory/recipe route.

## 3. Exact commands and results

Run from `rust/` in the worktree with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override); Cargo operations were serialized per the execution policy. The live run additionally used `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the session, and serial `--test-threads=1`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_inventory_recipe_routes --all-features --locked -- --ignored --test-threads=1` (focused live suite) | **5 passed / 0 failed**, exit 0 (required 5/0) — all five tests green on the first live run after environment restoration; no other live suites run |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0 — the gate passes** |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 114 ignored across 56 groups**, exit 0 — baseline was 155 passed / 0 failed / 109 ignored across 55 groups; the delta is exactly the 5 new ignored live tests and one new binary (permitted counts) |
| `cargo test -p pizzora-api --test pg18_m5_inventory_recipe_routes --no-run` | Compiles clean |
| `git diff --check` | exit 0 |

## 4. Limitations

- Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending; this report is implementation evidence, not acceptance.
- This is the T08.2 **prerequisite** only: it does not execute the 48-route final matrix, does not map other route IDs, and does not address the OpenAPI/DTO completeness decision, CPN-05/SLOT-04 lifecycle classifications, or UD-10/UD-11 dispositions (all remain with the orchestrator/owner per the T08.2 plan).
- Reservation/commit/release ledger reasons (order-driven movements) are exercised by the accepted checkout suites; this suite verifies the owner-route surface (initial/restock/manual-adjust) and does not duplicate order-flow inventory assertions.

## 5. Cleanup evidence

- After the live run, the only leftover `pizzora_it_%` database was `pizzora_it_15adfd6b4640` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases, **zero** active non-idle sessions. `pizzora_admin` (connectivity re-verified) and `pizzora_it_admin` remain intact; no broad cleanup was performed.
