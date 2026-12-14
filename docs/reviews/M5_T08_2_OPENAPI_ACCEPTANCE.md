# T08.2 Prerequisite — OpenAPI Expansion Acceptance and Verification

| Field | Value |
|---|---|
| Scope | T08.2 documentation-only OpenAPI expansion for 20 missing commerce route entries |
| Approved by owner | 2026-12-13, T08.2 plan §§6 and 10 |
| Implementor | Implementor B (`w1:p5`) |
| Independent reviewer | `w1:p2` |
| Implementation | `a924c8cd74744f320c2e0267577ea99367bb3c6a` |
| Independent review | `9ed6fdd57675b90978359f019e0fe93db3cf19fc` — **ACCEPT** |
| Integration merge | `a94a29505c7da52325884b420449576abba07386` |
| Date | 2026-12-14 |

## 1. Accepted documentation scope

`src/openapi.rs` now documents all 48 commerce routes. The exact 20 additions are:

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

The entries are inserted post-construction to avoid the base `json!` recursion limit while preserving existing document content. Only the three authorized stale absence blocks in catalog, delivery, and coupon tests were converted to presence/method checks; positive checks remain. The OpenAPI gap note preserves the historical subset and records owner-approved resolution. No router, service, DTO, migration, core, Android, or shared-roadmap behavior changed.

## 2. Independent review

Verdict: **ACCEPT** — [M5_T08_2_OPENAPI_REVIEW.md](M5_T08_2_OPENAPI_REVIEW.md). No P0/P1/P2 findings and no corrections required.

Three P3 records remain:

| ID | Finding | Disposition |
|---|---|---|
| T082-OA-R-F01 | New entries intentionally follow the existing concise documentation style without adding schema references beyond current style. | Non-blocking and consistent with scope. |
| T082-OA-R-F02 | The independent route-pair proof parses builder source and compares base/current documents; the hermetic test executes the builder separately. | Non-blocking. |
| T082-OA-R-F03 | This closes only the OpenAPI prerequisite, not final T08.2 or M5 acceptance. | Non-blocking. |

## 3. Independent route-pair proof

An independent script parsed all 48 `COMMERCE_ROUTES` entries and reported:

```text
COMMERCE_ROUTES=48; documented_path_method_pairs=48/48
previously_missing_entries_present=20/20
openapi_additions_only=true; added_pairs=20
```

It also proved no inserted path overwrote a base path, no extra route/method pair was added, and base document values outside the inserted pairs were unchanged.

## 4. Final merged-state verification

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 114 ignored across 56 groups**, exit 0 |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed** |
| `cargo test -p pizzora-api --test m5_catalog_contracts --all-features --locked` | **6 passed / 0 failed** |
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | **4 passed / 0 failed** |
| `git diff --check` | exit 0 |
| Independent 48-route script | **48/48 exact path/method pairs; 20/20 previously missing entries present** |

The focused test failure history is preserved: an initial focused 16/1 method-case assertion was corrected with `to_ascii_lowercase()`, then passed 17/0. The initial `json!` recursion-limit failure was resolved by post-construction insertion; final Clippy passes. No failure was hidden and no production behavior was changed to resolve either issue.

## 5. Acceptance boundary

The OpenAPI prerequisite is accepted. Next is the final exact-SHA T08.2 commerce matrix after owner execution grant. UD-10/UD-11 remain blocked rows for final-matrix reporting; worker Phase 2 remains unauthorized; CPN-05/SLOT-04 remain `PARTIALLY SATISFIED`.
