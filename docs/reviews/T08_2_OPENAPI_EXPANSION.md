# T08.2 — Documentation-Only OpenAPI Expansion Evidence

- **Task:** T08.2 documentation-only OpenAPI expansion, Implementor B
- **Branch / base:** `m5-openapi-impl` at `8e017252f451ec3e37446ff523bb634b57caa7af`
- **Owner approval:** `docs/reviews/M5_T08_2_EXACT_SHA_PLAN.md` §§6 and 10, approved 2026-12-13
- **Status:** **IMPLEMENTED AND VERIFIED; independent review pending**

## 1. Scope and historical baseline

The hand-written OpenAPI document previously covered only a primary subset of the 48-route commerce inventory. Twenty owner item/CRUD entries were absent, and hermetic assertions in commerce, catalog, delivery, and coupon tests deliberately pinned that absence as the then-current baseline.

The owner approved a documentation-only expansion. The old subset is historical evidence, not a continuing contract assertion. No router, service, DTO, migration, core, Android, or shared-roadmap behavior changed.

## 2. Exact 20 additions

1. `PATCH /api/v1/owner/categories/{id}`
2. `DELETE /api/v1/owner/categories/{id}`
3. `PATCH /api/v1/owner/products/{id}`
4. `DELETE /api/v1/owner/products/{id}`
5. `POST /api/v1/owner/products/{id}/variants`
6. `PATCH /api/v1/owner/variants/{id}`
7. `DELETE /api/v1/owner/products/{id}/images/{imgId}`
8. `GET /api/v1/owner/crusts`
9. `POST /api/v1/owner/crusts`
10. `PATCH /api/v1/owner/crusts/{id}`
11. `GET /api/v1/owner/toppings`
12. `POST /api/v1/owner/toppings`
13. `PATCH /api/v1/owner/toppings/{id}`
14. `PATCH /api/v1/owner/coupons/{id}`
15. `DELETE /api/v1/owner/coupons/{id}`
16. `PATCH /api/v1/owner/delivery-zones/{id}`
17. `DELETE /api/v1/owner/delivery-zones/{id}`
18. `PATCH /api/v1/owner/slots/{id}`
19. `DELETE /api/v1/owner/slots/{id}`
20. `PATCH /api/v1/owner/inventory/{id}`

Summaries and tags follow the existing Owner/Images/Inventory style. No route or method outside this list was added.

## 3. Files changed

- `rust/crates/pizzora-api/src/openapi.rs` — exact 20 entries. They are inserted after the base `json!` value is built, avoiding its recursion limit without changing document content.
- `rust/crates/pizzora-api/tests/m5_commerce_contracts.rs` — `openapi_baseline_covers_every_commerce_route` now checks every one of the 48 paths and methods, normalizing inventory method names to OpenAPI's lowercase method keys.
- `rust/crates/pizzora-api/tests/m5_catalog_contracts.rs` — only the authorized stale item-route absence block/comments changed to presence/method checks; existing positive checks remain.
- `rust/crates/pizzora-api/tests/m5_delivery_contracts.rs` — only the authorized stale zone/slot absence block/comments changed to presence/method checks; existing positive checks remain.
- `rust/crates/pizzora-api/tests/m5_coupons_contracts.rs` — only the authorized stale coupon-item absence block/comments changed to require PATCH and DELETE; existing positive checks remain.
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — only the OpenAPI gap note changed, preserving the historical subset in a comment and recording resolution.
- `docs/reviews/T08_2_OPENAPI_EXPANSION.md` — this report.

The catalog/delivery/coupon assertion blocks required narrow orchestrator ownership expansion because they explicitly asserted the old absence baseline. Those approvals were obtained before those blocks were edited.

## 4. Programmatic route-inventory proof

A Python script parsed all 48 `route(...)` rows in `tests/common/m5/contract.rs` and checked each exact path and lowercase method in `src/openapi.rs`.

Before the change it reported **48 routes, 20 missing**, exactly matching the assignment. After the change it reported:

```text
COMMERCE_ROUTES=48; documented_path_method_pairs=48/48
previously_missing_entries_present=20/20
```

A separate scan found no remaining `!paths.contains_key`, `intentionally absent`, or `appeared in OpenAPI` absence assertions in the API tests.

## 5. Commands and results

Commands ran from `/workspace/worktree/pizzabi-m5-openapi/rust` unless noted. Cargo operations were serialized to avoid build-directory contention.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** — no diff after formatting, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** — exit 0 after post-construction path insertion avoided the initial `json!` recursion-limit error |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed** — final run; initial method-case assertion corrected before this pass |
| `cargo test -p pizzora-api --test m5_catalog_contracts --all-features --locked` | **6 passed / 0 failed** |
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | **4 passed / 0 failed** |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 114 ignored across 56 groups**, matching the required baseline |
| `git diff --check` (worktree root) | **PASS** — exit 0 |

### Failure history preserved

- The first Clippy attempt failed with `recursion limit reached while expanding json_internal!`. The exact 20 entries were moved to post-construction insertion; final Clippy passes.
- The first focused commerce run was **16 passed / 1 failed** because the new assertion compared uppercase `GET` to lowercase `get`. The assertion now normalizes `route.method` with `to_ascii_lowercase()`; the rerun is **17/0**.
- No failure was hidden or omitted, and no production behavior was changed to resolve either issue.

## 6. Boundary

This is implementation and hermetic verification evidence, not independent review or owner acceptance. Shared roadmap consolidation and final T08.2 execution remain orchestrator-owned. The change is committed separately on `m5-openapi-impl`; its exact commit hash is included in the orchestrator report. No push is performed.
