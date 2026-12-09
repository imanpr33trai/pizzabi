# Independent Review — M5-T01 Live Continuation (Session 1 deliverable)

- **Reviewer:** Agent B / Session 2 (w1:pT), sole independent reviewer for this deliverable
- **Review date:** 2026-12-07 (Phase 1: source/diff review + hermetic reproduction; Phase 2: live verification on the orchestrator-granted DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; reviewer made no commits)
- **Subject under review:** `rust/crates/pizzora-api/tests/pg18_m5_catalog.rs` (5 live `#[ignore]`d tests, untracked), the roadmap updates (`docs/roadmap/tasks/M5-T01.md` now `COMPLETED`, plus `NEXT_TASK.md`, `PROJECT_STATUS.md`, `TASK_INDEX.md`, `milestones/M5.md`, `BLOCKED.md`), and the actual catalog router/handlers/services/DB behavior they assert against.
- **Combined tree inspected:** includes Session 3's RT-01/API-01/API-02 uncommitted changes (`src/router.rs`, `src/middleware.rs`, `src/routes/realtime.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`, `pizzora-config/src/lib.rs`). All preserved; nothing modified by this review.
- **Prior verdict preserved:** M5-T05 review verdict `ACCEPT WITH LIMITATIONS` stands; this assignment does not reopen T05.

## Verdict

**ACCEPT (final, after live verification on the orchestrator-granted DB slot).** All Phase-1 hermetic/source-level checks passed, and in Phase 2 this reviewer independently executed all five live tests plus the image-regression test on the authorized loopback disposable PostgreSQL 18.7 cluster: **5 passed / 0 failed** (`pg18_m5_catalog`) and **1 passed / 0 failed** (image regression), exit 0 both, serial `--test-threads=1`, reproducing Session 1's claims. Cleanup verified: 0 leftover `pizzora_it_%` databases (the single new leftover from this run was dropped by exact name); `pizzora_admin` and SUPERUSER role `pizzora_it_admin` intact. The P2/P3 findings below are retained as non-blocking observations (not waived): they concern harness operational safeguards, not test correctness, and no defect in the tests, harness usage, isolation, or roadmap records was found. Independent review acceptance ≠ owner acceptance of task content (not separately recorded).

**Phase 1 verdict at the time (superseded):** ACCEPT WITH LIMITATIONS — live tests not yet executed.

## Phase 2 — live verification evidence (executed by this reviewer on the granted slot)

Pre-flight checks confirmed the granted baseline: no active cargo/rustc processes (only PID-1 defunct entries excluded), `pg_stat_activity` showed no other session on `pizzora_admin`/`pizzora_it_%`, zero `pizzora_it_%` databases, `pizzora_admin` present, `pizzora_it_admin` SUPERUSER. Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin`, admin DB `pizzora_admin`; branch `rust-m4-auth`, HEAD `920f9418` unchanged.

| # | Exact command (run from `/workspace/pizzabi/rust`) | Result |
|---|---|---|
| 1 | `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_catalog --all-features --locked -- --ignored --test-threads=1` | **5 passed / 0 failed / 0 ignored**, exit 0, 3.40s — each of the five tests individually listed `ok`: `pg18_m5_catalog_inactive_row_exclusion_and_owner_lists`, `pg18_m5_catalog_owner_crud_update_delete_and_conflicts`, `pg18_m5_catalog_owner_rbac_matrix`, `pg18_m5_catalog_public_menu_active_only_and_modifier_wire_fields`, `pg18_m5_catalog_public_menu_cache_invalidation_after_owner_writes` |
| 2 | `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out), exit 0, 0.91s — `pg18_catalog_zones_slots_images_and_disabled_storage ... ok` |

Cleanup evidence (exact database names, no broad cleanup, no role changes):
- After run 1: leftover `pizzora_it_8569d478a118` (consistent with finding T01-R-F02's lazy teardown).
- Run 2's `setup_pool()` dropped that leftover itself; after run 2 the only leftover was `pizzora_it_87a7f7ad0539`.
- This reviewer dropped exactly that one identified new leftover: `DROP DATABASE "pizzora_it_87a7f7ad0539"` (after terminating 0 backends). No other database was touched.
- Final inventory: zero `pizzora_it_%` databases; `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; `pg_roles`: `pizzora_it_admin` present, `rolsuper=t`.

Resolution of the Phase-1 not-verified list: **NV-01 VERIFIED** (5/0 reproduced), **NV-02 VERIFIED** (0 leftover after exact-name cleanup), **NV-03 VERIFIED** (image regression 1/0 reproduced). **NV-04 remains documentary** (owner authorization instruction recorded consistently in the roadmap, not independently verifiable by this reviewer).

## Phase-1 evidence (all executed by this reviewer, hermetic only — no PostgreSQL/Redis/Razorpay touched)

| Command | Result |
|---|---|
| `git status -uall` / `git diff` | HEAD `920f9418`, branch `rust-m4-auth`; tracked modifications only from Sessions 1/3; `pg18_m5_catalog.rs` untracked |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test -p pizzora-api --test m5_catalog_contracts --test m5_commerce_contracts` | 6/0/0 and 17/0/0, exit 0 |
| `cargo test --workspace` | **155 passed / 0 failed / 54 ignored across 37 groups**, exit 0 |

Reconciliation of the workspace count: Session 1 reported **141/0/52 across 37 groups**. This reviewer's run shows 155/0/54. The deltas are fully explained by Session 3's combined-tree changes, not by T01: `pizzora-api` lib unit tests 7→17 (+10, `unit_tests.rs`), `pizzora-config` lib 6→10 (+4, `trusted_proxy_tests`), `pg18_realtime_ws` ignored 8→10 (+2). 141+14=155; 52+2=54; group count 37 = 36 prior + the new `pg18_m5_catalog` binary (5 ignored). The new live suite is correctly `#[ignore]`d, so hermetic runs never touch a database — verified by the 54-ignored count including the 5 new tests.

## Per-test source-level assessment (all five tests read in full; NOT executed live)

1. **`pg18_m5_catalog_public_menu_active_only_and_modifier_wire_fields`** — Maps to `CatalogService::get_public_menu` / `load_products(true)` (`services/catalog.rs:977`): public products require `p.is_active = TRUE AND c.is_active = TRUE`; variants and per-product modifier maps (cheeses/sauces/standard_toppings/half_and_half_configs) load `WHERE is_active = TRUE` and are grouped by `product_id` (lines 1250-1253) — matching the test's active-only, product-scoped wire-field assertions. Seeded modifier rows (1 active + 1 inactive per kind) produce exactly the asserted counts (1 each). Top-level `crusts`/`toppings` are global active-only lists. **Source-verified and independently executed live (passed) in Phase 2.**
2. **`pg18_m5_catalog_inactive_row_exclusion_and_owner_lists`** — Owner lists use `load_*`/`query_categories` with `active_only=false` (no `is_active` filter: `categories.rs:40`, `catalog.rs:630/786` and the `else` branches), so inactive rows remain owner-visible; public reads filter them out; the products JOIN on `c.is_active` hides products of inactive categories. Matches the test's expectations exactly. **Source-verified and independently executed live (passed) in Phase 2.**
3. **`pg18_m5_catalog_owner_crud_update_delete_and_conflicts`** — All asserted codes exist in production services: `CATEGORY_EXISTS` (`categories.rs:108`), `CATEGORY_NOT_FOUND` (`:150/:240`), `PRODUCT_NOT_FOUND`, `VARIANT_NOT_FOUND`, `CRUST_EXISTS`, `CRUST_NOT_FOUND`, `TOPPING_EXISTS` (`catalog.rs:828/920`), `TOPPING_NOT_FOUND`; `ApiError::conflict` → 409 (`error.rs:88`), `not_found` → 404 (`error.rs:84`). Duplicate names deliberately reuse the seeded storefront names (`Artisan-{tag}`, `Sourdough-{tag}`, `Burrata-{tag}`) — real unique-violation paths. `delete_category` (`categories.rs:226-280`): productless → hard `DELETE` (test expects 204 + absent), with products → `is_active=FALSE` soft-deactivate (test expects 204 + present-but-inactive + menu-hidden). `delete_product` (`catalog.rs:435`): soft-deactivates when cart/order refs exist, else hard `DELETE` — the unreferenced Diavola product is expected absent from owner lists. **Source-verified and independently executed live (passed) in Phase 2.**
4. **`pg18_m5_catalog_owner_rbac_matrix`** — All 18 owner catalog handlers call `require_permission(.., "owner:catalog_manage")` (`routes/catalog.rs`); `AuthorizationService::require_permission` (`pizzora-auth/src/rbac.rs:93`) returns `AuthError::Forbidden { code: "MISSING_PERMISSION" }` → 403; migration `0002` grants OWNER all permissions and CUSTOMER/KITCHEN_STAFF only their non-owner sets, so customer/kitchen → 403 and owner → success is the real seeded behavior. Anonymous → 401 was already proven hermetically by T08.1 for all protected routes; public `/catalog/*` reads accept customer tokens. The matrix covers 10 write classes (POST/PATCH across categories, products, variants, crusts, toppings). **Source-verified and independently executed live (passed) in Phase 2.**
5. **`pg18_m5_catalog_public_menu_cache_invalidation_after_owner_writes`** — `get_public_menu` caches under `MENU_CACHE_KEY` (`catalog:menu:v1`, TTL 30s, `catalog_cache.rs`); every write service calls `invalidate_catalog_cache` which deletes `MENU_CACHE_KEY` and `CATEGORIES_CACHE_KEY` — call sites: `categories.rs:131/222/280` (category create/update/delete) and `catalog.rs:332/431/489/559/626/691/782/851/944` (product/variant/crust/topping writes). The test warms the cache, then asserts each write is visible on the very next public read. The live `TestServer` wires a real `InMemoryCacheStore` as the `EphemeralCacheStore` (`tests/common/mod.rs:263`), so the invalidation logic executed is the production path (in-memory store implementation). **Source-verified and independently executed live (passed) in Phase 2.**

## Test-only SQL seeding — justified

- The router exposes **no** owner routes for cheeses, sauces, standard toppings, half-and-half configs, or `product_toppings` (grep of `router.rs` empty), matching M5-T01 §8 ("direct test-only SQL only where modifier rows have no owner API"). Seeding via owner API is used for everything that has an API (categories/products/variants/crusts/toppings/inventory in `seed_full_storefront_via_owner_api`).
- The seed INSERTs in `seed_product_modifiers` (`pg18_m5_catalog.rs:60-135`) match the migration schemas exactly: `product_toppings` (0004), `cheeses` (0005), `sauces` (0006), `standard_toppings` (0007), `half_and_half_configs` (0008) — column names and `::jsonb` casts verified against the DDL. No service code writes `product_toppings` (only `migrator.rs`), so the seed cannot hit a PK conflict on a fresh migrated DB.
- Assertions exercise real application behavior: every test drives the real Axum router over HTTP against a real migrated PostgreSQL and asserts server-computed state; test-side values are inputs (tagged names/prices), not expected-output duplication.

## Isolation / cleanup safety (answering the explicit question)

`setup_pool()` (`tests/common/mod.rs:153-216`): terminates backends and drops **only** databases with `datname LIKE 'pizzora_it_%' AND datname <> current_database()`, then creates `pizzora_it_<12 hex>` and runs migrations via `run_locked_handoff` (0001–0011). **No `DROP ROLE`/`DROP USER`/`ALTER ROLE` exists anywhere under `tests/`** (grepped). Therefore no unrelated test DB (non-`pizzora_it_` name) and no role can be deleted. Residual risks are coordination/procedural, recorded as findings below.

## Findings

| ID | Severity | Finding | Evidence |
|---|---|---|---|
| T01-R-F01 | P3 | `setup_pool()` has no in-code guard restricting `DATABASE_URL` to loopback/disposable; protection is procedural (owner authorization) plus the `pizzora_it_%` pattern. It would drop `pizzora_it_%` DBs on whatever cluster `DATABASE_URL` targets, including another session's in-flight DB. Mitigated by the orchestrator's serial live-slot granting and the documented loopback-only boundary. | `tests/common/mod.rs:153-185`; `BLOCKED.md` M5-LIVE-PG row |
| T01-R-F02 | P3 | Teardown is lazy: per-test DBs are dropped at the *start* of the next `setup_pool()` call; there is no `Drop` impl removing the DB at test end. After a suite run, one `pizzora_it_%` DB remains until the next run or explicit cleanup, so "0 leftover databases" holds only after a cleanup pass, not inherently at suite end. | grep `impl Drop` in `common/mod.rs` → none |
| T01-R-F03 | P2 | The 5 tests are safe only under serial execution (`--test-threads=1`, documented in `NEXT_TASK.md`); without it, concurrent `setup_pool()` calls in one binary would drop each other's fresh databases. Not enforced in code. | `common/mod.rs:150-152` comment; `NEXT_TASK.md` |
| T01-R-F04 | P3 | Test 1's comment mentions an "inactive topping … stays top-level", but no inactive topping is seeded in that test; no assertion depends on it. Cosmetic only. | `pg18_m5_catalog.rs:285-286` |
| T01-R-F05 | info | Roadmap numbers reconcile exactly: Session 1's 141/0/52/37-groups claim is accurate for the tree it produced; the combined tree with Session 3 yields 155/0/54/37 (deltas itemized above). No inconsistency. | reviewer's `cargo test --workspace` tally |
| T01-R-F06 | info | Session 3's combined-tree changes (router `from_fn_with_state` wiring, API-01 metrics label, API-02 `TRUSTED_PROXY_IPS`, RT-01 realtime) were inspected: no catalog read/write semantics affected; combined tree compiles, fmt/clippy exit 0, all hermetic suites pass. | diffs + runs above |

No P0/P1 findings. No required fixes identified in this phase.

## Relationship with the T08.1 hermetic harness

Clean separation, no conflict: `pg18_m5_catalog.rs` uses the pre-existing live harness (`common::{setup_pool, TestServer, seed_full_storefront_via_owner_api}` in `tests/common/mod.rs`), while the hermetic slices (`m5_commerce_contracts.rs`, `m5_catalog_contracts.rs`, etc.) use `common::m5` (`contract`/`fixtures`/`harness`). Both harnesses compile together (workspace build) and coexist under the single `pub mod m5;` addition in `tests/common/mod.rs`. `m5_catalog_contracts.rs` pins the `M5-CAT-001`–`021` inventory that the live suite exercises; no duplicated or contradictory coverage found.

## Roadmap consistency (docs are untracked working-tree files; read, not modified)

`M5-T01.md` (`COMPLETED`, §15 records the live run), `NEXT_TASK.md` (next task now M5-T06 live, environment recipe documented), `PROJECT_STATUS.md` (fourth-session section), `TASK_INDEX.md` (T01 COMPLETED), `milestones/M5.md`, and `BLOCKED.md` (M5-LIVE-PG now `PARTIALLY RESOLVED` with the 2026-12-07 owner instruction "proceed to next task" recorded, PG 18.7 loopback cluster identity, strict boundary) are mutually consistent. The owner authorization itself is documentary evidence — I verified the record is consistent across all six documents but cannot independently verify the instruction.

## Not verified in this phase (require the live-DB slot)

- NV-01: the 5 live tests passing 5/0 serially (Session 1's claim) — not executed here.
- NV-02: "0 leftover `pizzora_it_%` databases after cleanup" — not executed here.
- NV-03: `pg18_catalog_zones_slots_images_and_disabled_storage` re-run 1/0 at HEAD — not executed here.
- NV-04: owner authorization instruction — documentary only.

## Live suites — completed in Phase 2

Both required live commands were executed under the orchestrator-granted slot (exact commands and results in the Phase 2 table above): `cargo test -p pizzora-api --test pg18_m5_catalog --all-features --locked -- --ignored --test-threads=1` → 5/0, and the image-regression test in `pg18_http_contracts` → 1/0. No live suites remain outstanding for this review.

## Distinction of acceptance layers

Implementation completion (Session 1) ≠ independent review acceptance (this document) ≠ owner acceptance (not separately recorded, per M5-T01.md status line). This review accepts the Phase-1-verifiable work with the live-evidence limitation above.
