# Independent Review — T08.2 Documentation-Only OpenAPI Expansion

- **Review date:** 2026-12-14
- **Worktree / branch:** `/workspace/worktree/pizzabi-m5-openapi`, `m5-openapi-impl`
- **Reviewed implementation:** `a924c8cd74744f320c2e0267577ea99367bb3c6a`
- **Diff range:** `8e01725..a924c8cd74744f320c2e0267577ea99367bb3c6a`
- **Approved scope:** owner-approved documentation-only OpenAPI expansion in `docs/reviews/M5_T08_2_EXACT_SHA_PLAN.md` §§6 and 10; implementor evidence `docs/reviews/T08_2_OPENAPI_EXPANSION.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for this task.

## Verdict

**ACCEPT**

The change is documentation-only and exactly scoped. The OpenAPI document now contains all 48 commerce route path/method pairs, including exactly the 20 formerly missing entries. Post-construction insertion preserves all existing document content, avoids the `json!` recursion limit without changing content, and follows the existing summary/tag style. The hermetic commerce assertion checks every exact pair with method-case normalization; only the three authorized stale absence blocks were converted to presence/method checks, and no other absence assertion remains. All required hermetic tests and gates pass. No implementation corrections are required.

## Scope and documentation-only verification

The complete diff contains exactly seven authorized files:

- `rust/crates/pizzora-api/src/openapi.rs`
- `rust/crates/pizzora-api/tests/m5_commerce_contracts.rs`
- `rust/crates/pizzora-api/tests/m5_catalog_contracts.rs`
- `rust/crates/pizzora-api/tests/m5_coupons_contracts.rs`
- `rust/crates/pizzora-api/tests/m5_delivery_contracts.rs`
- `rust/crates/pizzora-api/tests/common/m5/contract.rs`
- `docs/reviews/T08_2_OPENAPI_EXPANSION.md`

There are no router, service, DTO, migration, core, Android, or shared-roadmap changes. `git diff --check` is clean for the worktree and full range.

`src/openapi.rs` builds the original base document, then inserts 13 paths containing 20 methods after construction. This avoids recursive `json!` expansion while preserving the same OpenAPI content. The inserted operations use lowercase OpenAPI method keys and the existing Owner/Images/Inventory summary/tag style.

The three narrow test updates are authorized:

- catalog item/crust/topping/image absence assertions became presence and method checks;
- delivery-zone and slot absence assertions became PATCH/DELETE presence checks;
- coupon item absence became PATCH/DELETE presence checks.

Their existing positive checks remain. `m5_commerce_contracts.rs::openapi_baseline_covers_every_commerce_route` now iterates all `COMMERCE_ROUTES`, requires each exact path, and checks the lowercase method key using `route.method.to_ascii_lowercase()`. A repository-wide scan found no remaining `!paths.contains_key`, `intentionally absent`, or `appeared in OpenAPI` absence assertions. The `OPENAPI-ITEM-ROUTES` gap note preserves the historical subset in its comment and records the owner-approved documentation-only resolution; it does not claim independent review or owner acceptance.

## Exact additions and route-pair proof

An independent Python source parser compared the base and current OpenAPI documents and the 48-row commerce inventory. It verified that:

- `COMMERCE_ROUTES` has 48 unique path/method pairs;
- all 48 pairs are present in the current OpenAPI paths, using method-case normalization;
- the inserted block contains 13 paths and exactly 20 methods;
- the 20 added pairs are exactly the approved additions and no other pair was added;
- every base path and all non-`paths` document content is unchanged.

Output:

```text
COMMERCE_ROUTES=48; documented_path_method_pairs=48/48
previously_missing_entries_present=20/20
openapi_additions_only=true; added_pairs=20
```

The exact 20 additions are:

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

The independent scan also confirmed that each inserted method has a nonempty summary and tag list.

## Findings

| ID | Severity | Finding | Required for acceptance |
|---|---|---|---|
| T082-OA-R-F01 | P3 | The new entries intentionally use the existing concise documentation style and do not add request/response schema references beyond the current OpenAPI style. This is consistent with the documentation-only scope. | No |
| T082-OA-R-F02 | P3 | The independent proof parses the pure OpenAPI builder source and compares base/current documents; the hermetic test separately executes the builder. Together they provide equivalent route-pair proof without requiring a server or database. | No |
| T082-OA-R-F03 | P3 | This closes the owner-approved OpenAPI prerequisite only. Final T08.2 execution, the full 48-route result matrix, shared-roadmap consolidation, and owner acceptance remain separate. | No |

No P0, P1, or P2 findings were found. No corrections are required.

## Independently executed commands and results

Cargo commands ran from `/workspace/worktree/pizzabi-m5-openapi/rust`; Git and script commands from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 114 ignored across 56 groups**, independently tallied |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | exit 0; **17 passed / 0 failed** |
| `cargo test -p pizzora-api --test m5_catalog_contracts --all-features --locked` | exit 0; **6 passed / 0 failed** |
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | exit 0; **4 passed / 0 failed** |
| `git diff --check` | exit 0 |
| `git diff --check 8e01725..a924c8cd74744f320c2e0267577ea99367bb3c6a` | exit 0 |
| `python3 /tmp/opencode/t082_openapi_check.py` | exit 0; `COMMERCE_ROUTES=48; documented_path_method_pairs=48/48`; `previously_missing_entries_present=20/20`; `openapi_additions_only=true; added_pairs=20` |
| Scan for `!paths.contains_key`, `intentionally absent`, and `appeared in OpenAPI` under API tests | no matches |

No live database test was required or run for this documentation-only scope.

## Remaining limitations and acceptance boundary

This acceptance covers only the owner-approved documentation-only OpenAPI expansion. It does not constitute final T08.2 or M5 acceptance and does not execute the final matrix or resolve other plan decisions. The three P3 observations above remain documented and non-blocking. No branch was pushed and no production/test code was modified by the reviewer.
