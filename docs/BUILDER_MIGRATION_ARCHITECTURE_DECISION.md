# PIZZORA — Unified Custom Builder & SQLx Migration Architecture Decision

| Field | Value |
|---|---|
| Document type | Authoritative read-only architecture decision document |
| Purpose | Decide how to integrate UI-branch extended pizza modifiers, cart editing/re-editing, API contracts, Rust core, Kotlin shared contracts, and UniFFI with nightly's custom-pizza-builder implementation |
| Integration baseline | `integration/nightly-ui-ux-phased` at `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Feature source | `origin/ui-ux-changes` at `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Working branch during review | `ui-ux-changes` (not switched) |
| Authority | This document is authoritative for the analysis and recommendations presented here. It records items requiring owner approval and does not itself authorize implementation, deployment, migration, commits, pushes, or PRs. |
| Revision | 2026-11-28 — Owner scope update: nightly global cheese/sauce catalog remains canonical for current integration; full ingredient inventory and recipe redesign is deferred to the Ktor-to-Rust migration. UD-06 audit cross-reference added; the migration recommendation is unchanged. Original analysis and historical branch comparisons are preserved. |
| Classification tags | `DECIDED — EVIDENCE SUPPORTED`; `RECOMMENDED — OWNER APPROVAL REQUIRED`; `UNRESOLVED — MORE EVIDENCE REQUIRED`; `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |

---

## 1. Executive summary

- `DECIDED — EVIDENCE SUPPORTED`: The verified integration baseline is exact: `integration/nightly-ui-ux-phased` equals `origin/nightly` at `29c79167b571959180b0a3becc9ba99c0aea55f0`; tree equality and ancestry checks both returned exit `0`.
- `DECIDED — EVIDENCE SUPPORTED`: The branches are not complementary additions. They replace the builder domain, SQLx V4 lineage, Room schema version, DTO contract, UniFFI surface, Android builder flow, backend behavior, and CI governance. The direct tree delta is `949` files (`64639` insertions, `19317` deletions).
- `DECIDED — EVIDENCE SUPPORTED`: Nightly owns a complete, bridge-consumed custom builder with a 13-field canonical configuration signature, placement-level toppings, `EXTRA_LARGE` size rules, included-topping removal, anti-arbitrage half-and-half pricing, recipe ingredient scaling, and immutable order snapshots.
- `DECIDED — EVIDENCE SUPPORTED`: The UI branch owns product-scoped modifiers, eight additive SQLx migrations, 33 golden pricing vectors, reorder reconstruction, server-quote flow, cart edit/undo flows, and a broader but Android-unconsumed UniFFI Phase 8 surface.
- `DECIDED — EVIDENCE SUPPORTED`: The two `0004_*` SQLx migrations are irreconcilable as-is. Nightly V4 SHA-256 is `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1`; UI V4 SHA-256 is `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263`.
- `DECIDED — EVIDENCE SUPPORTED`: Beyond the version collision, UI V9 (`0009_cart_modifier_columns.sql`) uses bare `ADD COLUMN cheese_id` and `ADD COLUMN sauce_id`, while nightly V4 already creates those columns with different FK targets. Therefore renumbering alone is not sufficient.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Adopt **Option C — Layered unified builder**: retain nightly's builder engine as the foundational evaluation, signature, placement and half-and-half arithmetic layer, and add an explicit modifier/configuration layer that resolves UI product-specific selections to existing nightly global `cheese_options`/`sauce_options` IDs wherever safely supported. UI product-scoped `cheeses` and `sauces` are not imported as competing canonical catalogs.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Adopt migration **Option A with mandatory corrections**: preserve nightly V4 immutably, reissue UI V4–V11 as V12–V19 only after applied-history verification, reject UI V9's duplicate `cart_items.cheese_id` and `cart_items.sauce_id` columns, and preserve the nightly global FK model before any implementation.
- `DECIDED — EVIDENCE SUPPORTED`: Current owner scope direction, recorded 2026-11-28: preserve nightly global cheese/sauce identity, existing `cheese_recipes`/`sauce_recipes` relationships, and `cart_items` FK targets for current integration; defer the full ingredient inventory and recipe redesign to the Ktor-to-Rust migration. This is a scope decision, not evidence that inventory capabilities are implemented.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: Repository evidence does not establish whether nightly V4, UI V4–V11, or both lineages have ever been applied to a real database. No database or production state was inspected or modified.
- `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`: Production cutover, Ktor retirement timing, Better Auth integration disposition, and protected identity/payment/secrets data handling require separate explicit owner approval.
- `DECIDED — EVIDENCE SUPPORTED`: No tests, builds, migrations, generated bindings, database operations, branch switches, commits, pushes, PRs, or implementation changes were performed for this review.

The final verdict is stated once at the end of this document.

---

## 2. Exact branch and commit baseline

| Check | Result | Classification |
|---|---|---|
| Git root / working directory | `/workspace/pizzabi` | `DECIDED — EVIDENCE SUPPORTED` |
| Working-tree status before review | `## ui-ux-changes...origin/ui-ux-changes` plus `?? docs/BRANCH_INTEGRATION_AUDIT.md` | `DECIDED — EVIDENCE SUPPORTED` |
| `origin/nightly` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | `DECIDED — EVIDENCE SUPPORTED` |
| `origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | `DECIDED — EVIDENCE SUPPORTED` |
| `integration/nightly-ui-ux-phased` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | `DECIDED — EVIDENCE SUPPORTED` |
| `git diff --exit-code origin/nightly integration/nightly-ui-ux-phased` | Exit `0`; tree equality confirmed | `DECIDED — EVIDENCE SUPPORTED` |
| `git merge-base --is-ancestor origin/nightly integration/nightly-ui-ux-phased` | Exit `0`; no extra commits on integration branch | `DECIDED — EVIDENCE SUPPORTED` |
| Merge base of nightly and UI | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` | `DECIDED — EVIDENCE SUPPORTED` |
| Divergence | Nightly `19` commits ahead, UI `43` commits ahead; neither fast-forwards to the other | `DECIDED — EVIDENCE SUPPORTED` |
| Audit report | `docs/BRANCH_INTEGRATION_AUDIT.md` present; SHA-256 `b546a246166893b14066b849f8f7566fb7b3188d19276d36657fad35c652e715` | `DECIDED — EVIDENCE SUPPORTED` |
| Remote freshness | `git ls-remote` matched local tracking refs; no fetch was necessary or performed | `DECIDED — EVIDENCE SUPPORTED` |
| Repository inspection method | Ref-qualified `git show`, `git grep`, `git ls-tree`, `git diff`; current working tree was never treated as nightly | `DECIDED — EVIDENCE SUPPORTED` |

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The audit's reported successful GitHub Actions run at UI SHA `9e440ec` is historical evidence from the audit, not a test re-executed in this review.

---

## 3. Existing nightly architecture

### 3.1 Domain model and builder engine

`DECIDED — EVIDENCE SUPPORTED`: Nightly's canonical builder is implemented in `rust/crates/pizzora-core/src/pizza_builder.rs` (last change `58c313bac7b739d5f1b8a032cec929b25100b6d3`) and mirrored in `shared/contracts/src/main/kotlin/com/pizzora/contracts/PizzaBuilderEngine.kt` (last change `c67ac8cfac61b26652860e2a1647fb8e14f59483`).

`DECIDED — EVIDENCE SUPPORTED`: Its configuration model includes product, primary variant, crust, effective cheese and sauce, extra cheese/sauce flags, half-and-half target product/variant/sauce, removed included topping IDs, and topping selections with `WHOLE`, `LEFT`, or `RIGHT` placement and per-selection quantity.

`DECIDED — EVIDENCE SUPPORTED`: `compute_configuration_signature` produces a 13-field pipe-delimited canonical signature. This signature is used for duplicate cart-line detection in both the Android local repository and Rust `CartService::replace_cart`.

### 3.2 Validation rules

`DECIDED — EVIDENCE SUPPORTED`: Nightly validation is shared by Rust and Kotlin and uses `CartValidationIssueCode` values including `INVALID_QUANTITY`, `PRODUCT_UNAVAILABLE`, `VARIANT_UNAVAILABLE`, `VARIANT_PRODUCT_MISMATCH`, `SIZE_UNAVAILABLE`, `CRUST_UNAVAILABLE`, `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `TOPPING_UNAVAILABLE`, `EXTRA_CHEESE_UNAVAILABLE`, `EXTRA_SAUCE_UNAVAILABLE`, `HALF_AND_HALF_UNSUPPORTED`, `RIGHT_HALF_INVALID`, `INCLUDED_TOPPING_INVALID`, `TOPPING_PLACEMENT_INVALID`, `DUPLICATE_SELECTION`, `TOPPING_LIMIT_EXCEEDED`, and `EXTRA_TOPPING_LIMIT_EXCEEDED`.

`DECIDED — EVIDENCE SUPPORTED`: Quantity limits are `1..=25` for items and `1..=topping.max_quantity` for toppings; half-and-half requires matching size codes and active, compatible left/right products, size rules, and crust.

### 3.3 Pricing ownership

`DECIDED — EVIDENCE SUPPORTED`: Nightly pricing is integer-paise, deterministic, and owned by Rust core with Kotlin parity. Cart and checkout services recompute prices server-side and ignore `client_unit_price_paise`.

`DECIDED — EVIDENCE SUPPORTED`: Half-and-half uses `base_price_paise = left_variant.price_paise` plus `max(0, right_variant.price_paise - left_variant.price_paise)`, preventing cheaper-first/premium-second arbitrage. Distinct sauces are priced at 50% of each sauce via exact `HALF_UP` basis-point math.

`DECIDED — EVIDENCE SUPPORTED`: Included toppings first unit is free when selected on an eligible side; `LEFT`/`RIGHT` toppings charge half price; recipe demand is scaled conservatively with `scale_ceil(per_unit, qty, bps)` using size-rule multipliers.

### 3.4 Database schema and constraints

`DECIDED — EVIDENCE SUPPORTED`: `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql` (commit `c67ac8c`) adds `pizza_size_rules`, `cheese_options`, `cheese_recipes`, `sauce_options`, `sauce_recipes`, `product_included_toppings`, builder columns on `products`, `crust_options`, `toppings`, `cart_items`, `cart_item_toppings`, and JSONB snapshots on `order_items`.

`DECIDED — EVIDENCE SUPPORTED`: Nightly V4 uses `CREATE TABLE IF NOT EXISTS`, `ADD COLUMN IF NOT EXISTS`, `ON CONFLICT DO NOTHING`, and conditional PL/pgSQL blocks, making it more re-run tolerant than UI V4–V11.

`DECIDED — EVIDENCE SUPPORTED`: Nightly `migrator.rs` pins Flyway V1–V3 CRC-32 checksums in `CANONICAL_V1_BYTES`–`CANONICAL_V3_BYTES`, embeds SQLx migrations via `sqlx::migrate!("./migrations")`, and rejects unknown `_sqlx_migrations` versions. `EXPECTED_TABLES` still lists only the 46 baseline tables and does not enumerate V4's six new tables.

### 3.5 API contracts

`DECIDED — EVIDENCE SUPPORTED`: Nightly adds `POST /api/v1/pizza-builder/quote` in `rust/crates/pizzora-api/src/router.rs:106` (commit `c67ac8c`), with `PizzaBuilderQuoteRequest`/`PizzaBuilderQuoteResponse` in `rust/crates/pizzora-api/src/dto.rs` and Kotlin shared contracts.

`DECIDED — EVIDENCE SUPPORTED`: `GET /api/v1/catalog/menu` exposes `size_rules`, global `cheeses`, global `sauces`, and product builder fields. Owner routes manage size rules, cheeses, and sauces.

`DECIDED — EVIDENCE SUPPORTED`: There is no `addConfiguredPizza` HTTP route. Android `addConfiguredPizza` locally evaluates via UniFFI and persists through the whole-cart `PUT /api/v1/cart` path.

### 3.6 Android, Kotlin, and UniFFI

`DECIDED — EVIDENCE SUPPORTED`: Nightly Android uses Room v4 (`PizzoraDatabase.kt:18`) with `MIGRATION_3_4`; the documented exported schema `4.json` is claimed in `docs/CUSTOM_PIZZA_BUILDER.md` but was reported absent by the QA evidence review.

`DECIDED — EVIDENCE SUPPORTED`: `UniffiRustDomainBridge.kt` imports and calls `pizzaBuilderComputeSignature` and `pizzaBuilderEvaluate`; the Kotlin `PizzaBuilderEngine` fallback provides shared-contract parity.

`DECIDED — EVIDENCE SUPPORTED`: Nightly UniFFI exports `FfiCartItemInput`, `FfiCartToppingInput`, `FfiCatalogLookupInput`, `FfiPizzaBuilderEvaluation`, `pizza_builder_compute_signature`, and `pizza_builder_evaluate` (commit `58c313b`).

### 3.7 Tests and known limitations

`DECIDED — EVIDENCE SUPPORTED`: Static tests exist in `rust/crates/pizzora-core/tests/unit_and_edge_tests.rs`, `rust/crates/pizzora-core/tests/golden_parity_tests.rs`, `shared/contracts/src/test/kotlin/com/pizzora/contracts/PizzaBuilderEngineTest.kt`, and `app/src/test/java/com/example/CustomPizzaBuilderRobolectricTest.kt`.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: `docs/CUSTOM_PIZZA_BUILDER.md` claims Gradle verification passed with 27 shared and 71 app tests, but no raw XML/log was found on nightly for the exact baseline SHA, and the same document states Rust/PostgreSQL changes were only statically verified.

`DECIDED — EVIDENCE SUPPORTED`: Nightly's Ktor backend Flyway migrations stop at V3; SQLx V4 is not applied there. Nightly `CartService.evaluateCartItems` validates only product, variant, crust, and simple toppings, omitting cheese, sauce, half-and-half, included toppings, placement, and quantity greater than one.

`DECIDED — EVIDENCE SUPPORTED`: Nightly's Rust PostgreSQL builder integration test is ignored and requires a live PG18 database; recipe scaling and order-snapshot persistence are therefore statically evidenced but not proven by an exact-SHA live run.

`DECIDED — EVIDENCE SUPPORTED`: Nightly lacks product-scoped modifier tables, reorder, cart re-edit/undo, quote freshness state, and the UI branch's four-section builder UX.

---

## 4. UI-branch architecture

### 4.1 Extended modifier capabilities

`DECIDED — EVIDENCE SUPPORTED`: UI removes `pizza_builder.rs`, `PizzaBuilderEngine.kt`, nightly V4, and `docs/CUSTOM_PIZZA_BUILDER.md`, replacing them with product-scoped modifiers across Rust core, Rust API, Kotlin backend, shared DTOs, Android, and UniFFI.

`DECIDED — EVIDENCE SUPPORTED`: UI adds `PizzaBuilderScreen.kt` and extends `PizzaCustomizerSheet.kt` (last change `5c21fa414db0e2cd40778fa93dd9be17b6cc1c77`) with cheese selection, sauce selection, standard toppings, half-and-half configs, server-backed quoting, edit hydration, reorder reconciliation, sticky dock, and accessibility/density work.

`DECIDED — EVIDENCE SUPPORTED`: The binding addendum `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` (commit `897b8f918cb84d15bfbc7d6bfbcd615accb28376`) resolves U8-01 to U8-06: default standard toppings add zero and removal gives zero credit; half-and-half toppings come from global `toppings` constrained by `product_toppings`; cheese/sauce are optional; half-and-half uses a fixed surcharge; reorder reports unavailable items without substitution; standard removal never credits.

### 4.2 Pricing, validation, and parity

`DECIDED — EVIDENCE SUPPORTED`: UI pricing lives in `rust/crates/pizzora-core/src/pricing.rs` and `cart_validation.rs` (last changes `5c21fa4` and `9a9cf38`) and is checked for overflow. It uses product-scoped modifier IDs and `ROUND_HALF_UP` for half-and-half averages.

`DECIDED — EVIDENCE SUPPORTED`: Constants include `MAX_CART_LINE_ITEMS = 50`, `MAX_ITEM_QUANTITY = 25`, `MAX_HALF_AND_HALF_TOPPINGS_PER_HALF = 10`, and `MAX_HALF_AND_HALF_DISTINCT_TOPPINGS = 15`.

`DECIDED — EVIDENCE SUPPORTED`: The canonical fixture `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` contains 33 vectors and asserted SHA-256 `a1e6f596d14c9a74ea820d20fbe7a349bbbcfab29bb02cf7464598ea9fc61623`.

`DECIDED — EVIDENCE SUPPORTED`: UI has both Rust core Phase 8 logic and Kotlin backend Phase 8 logic (`Phase8Modifiers.kt`, `PricingService.kt`, `CartService.kt`, `CatalogService.kt`, `OrderService.kt`), with golden vectors aligning them historically.

### 4.3 Database, API, and DTOs

`DECIDED — EVIDENCE SUPPORTED`: UI SQLx V4–V11 add five tables (`product_toppings`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`), two cart/order modifier column migrations, and one index migration containing 12 indexes. `migrator.rs` expects 51 tables and two invariant profiles.

`DECIDED — EVIDENCE SUPPORTED`: UI adds `POST /api/v1/orders/{id}/reorder` (read-only reconstruction), feature flags, expanded `GET /api/v1/catalog/menu`, modifier-aware `POST /api/v1/pricing/quote`, and modifier persistence through `GET/PUT /api/v1/cart` and checkout.

`DECIDED — EVIDENCE SUPPORTED`: UI `SizeCode` supports only `REGULAR`, `MEDIUM`, and `LARGE`, while nightly supports `EXTRA_LARGE`.

`DECIDED — EVIDENCE SUPPORTED`: Reorder DTOs intentionally use camelCase `@SerialName` values while most DTOs use snake_case, asserted by `Phase8SerializationTest.kt`.

### 4.4 UniFFI and Android

`DECIDED — EVIDENCE SUPPORTED`: UI exports six Phase 8 functions (`pricing_calculate_unit_price_paise`, `pricing_calculate_standard_toppings_extra_paise`, `pricing_validate_half_and_half`, `cart_validate_with_modifiers`, `catalog_check_modifier_availability`, `reorder_validate_items`) and associated records, but `UniffiRustDomainBridge.kt` does not consume them; Android behavior is server/Kotlin-backed.

`DECIDED — EVIDENCE SUPPORTED`: UI Room remains version 3 with only `MIGRATION_2_3`, while nightly Room is version 4.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: Committed UI logs show 230 app tests, 86 backend tests, 40 shared-contract tests, 11 UniFFI tests, and runtime QA PASS historically, but these were not re-executed at `9e440ec` during this review.

### 4.5 Observed UI gaps and inconsistencies

| ID | Observed gap | Evidence | Classification |
|---|---|---|---|
| G1 | Reviewed addendum binds zero-credit default removal, but no independent product-team approval is in evidence; the pre-review contract marked U8-01 open | `docs/PHASE8_BACKEND_CONTRACT.md` versus `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G2 | Half-and-half toppings come from global `toppings` via `product_toppings`, not `standard_toppings` | `0008_half_and_half.sql`; contract U8-02 | `DECIDED — EVIDENCE SUPPORTED` |
| G3 | UI has `isRequired` section metadata but server validation does not enforce cheese/sauce presence | `PizzaBuilderScreen.kt:165-171`; `cart_validation.rs` | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G4 | Legacy `updateCustomizedItem` drops Phase 8 modifier IDs; only `updateCartItemWithModifiers` preserves them | `CartRepository.kt:217-293`; `CartViewModel.kt:267-330` | `DECIDED — EVIDENCE SUPPORTED` |
| G5 | `cartItemViewToInput` loses the explicit removed-default signal because removal is represented by absence in the input DTO | `CartViewModel.kt:98` | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G6 | Half-and-half configs require exact left/right ID equality; arbitrary custom halves are rejected | `pizzora-api/src/services/cart.rs:517-523` | `DECIDED — EVIDENCE SUPPORTED` |
| G7 | UniFFI modifier records hardcode `sort_order = 0` because core refs lack that field | `pizzora-uniffi/src/lib.rs:294,317,344` | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G8 | Rust feature flags are enforced on the Rust path but Kotlin backend enforcement was not uniformly shown | `Phase8FeatureFlags`; Kotlin `CartService` | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G9 | Backend reorder reconciliation contract exists, but a dedicated Android dialog was not found in the UI source search | `docs/PHASE8_BACKEND_CONTRACT.md:774-787`; Android source search | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| G10 | `OrderItemDto.modifiers_snapshot` is a free-form map with no schema enforcement | `OrderDto.kt`; contract §9.1 | `UNRESOLVED — MORE EVIDENCE REQUIRED` |

---

## 5. Feature and domain comparison

| Component | Nightly implementation | UI implementation | Conflict | Classification |
|---|---|---|---|---|
| Builder ownership | Rust `pizza_builder.rs` plus Kotlin `PizzaBuilderEngine.kt` | Files deleted; logic in `pricing.rs` and `cart_validation.rs` plus Kotlin backend | Direct replacement of canonical engine | `DECIDED — EVIDENCE SUPPORTED` |
| Size model | `EXTRA_LARGE`, `pizza_size_rules`, ingredient multipliers | Three sizes only | Feature regression if UI model replaces nightly | `DECIDED — EVIDENCE SUPPORTED` |
| Cheese/sauce catalog | Global `cheese_options`/`sauce_options`, recipes, `supports_extra`, vegan flags | Product-scoped `cheeses`/`sauces`, no recipe linkage | Two catalog authorities and two `cart_items` FK targets | `DECIDED — EVIDENCE SUPPORTED` |
| Standard/included toppings | Included global toppings with free first unit and removable IDs | Product-scoped `standard_toppings` with `is_default`, zero-credit removal | Different economics and persistence | `DECIDED — EVIDENCE SUPPORTED` |
| Half-and-half | Right product/variant/sauce, max-half pricing, 50/50 sauce split, placement-level toppings | Fixed config ID, left/right topping ID arrays, fixed surcharge, averaged halves | Different pricing formulas and data shape | `DECIDED — EVIDENCE SUPPORTED` |
| Item signature | 13-field canonical signature used across Android/Rust | No signature; structural key plus modifier IDs | Duplicate detection diverges | `DECIDED — EVIDENCE SUPPORTED` |
| Cart mutations | `addConfiguredPizza`, signature merge, whole-cart replace | `updateCustomizedItem`, `removeItemWithSnapshot`, `restoreRemovedItem`, `resultingItemId` | Identity, undo durability, and lost-update semantics diverge | `DECIDED — EVIDENCE SUPPORTED` |
| Reorder | No reorder route | Read-only reconstruction and reconciliation response | Missing nightly capability | `DECIDED — EVIDENCE SUPPORTED` |
| Server authority | Nightly quote endpoint plus recomputation | Server quote via pricing endpoint plus recomputation | Two quote entry points | `DECIDED — EVIDENCE SUPPORTED` |
| UniFFI | Builder exports consumed by Android bridge | Modifier/reorder exports generated but unconsumed by Android bridge | Contract and consumer split | `DECIDED — EVIDENCE SUPPORTED` |
| SQLx lineage | V4 builder schema | V4–V11 modifier schema | Version and column collision | `DECIDED — EVIDENCE SUPPORTED` |
| Room schema | v4 with builder columns; `4.json` claimed but not found | v3 | Need one unified migration path | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| CI governance | Terminal nightly/main gates and exact-SHA promotion rules | Workflow modified; gates skipped on ordinary pushes | Governance regression risk | `DECIDED — EVIDENCE SUPPORTED` |

`DECIDED — EVIDENCE SUPPORTED`: Current owner scope direction, recorded 2026-11-28, preserves nightly's global `cheese_options`/`sauce_options` and recipe relationships as canonical for current integration. The historical comparison above remains valid evidence of the branch conflict, but UI product-scoped `cheeses` and `sauces` are not imported as competing authorities. Full inventory and recipe redesign is deferred to the Ktor-to-Rust migration.

---

## 6. Canonical builder decision

### 6.1 Option assessment

| Criterion | A — Nightly canonical, extend with UI modifiers | B — UI model canonical, replace nightly | C — Layered unified builder (recommended) | D — Other architecture |
|---|---|---|---|---|
| Data-model compatibility | Keeps signatures and placement; must add product-specific modifier resolution | Loses signatures, placement, right-half fields | Maps supported UI selections to existing global IDs behind one layer | No separate dual-builder runtime is supported by evidence |
| Pricing correctness | Preserves anti-arbitrage math; needs explicit precedence for fixed surcharge and zero-credit defaults | Regresses EXTRA_LARGE, split sauce, included topping, and recipe-scaling rules | Requires owner-approved policy discriminator for half mode; preserves checked integer math | Parallel engines risk divergent totals |
| Database compatibility | Can coexist if duplicate `cheese_id`/`sauce_id` FK is resolved | Requires replacing nightly V4 checksum | Same as A; layer keeps schema ownership clear | Dual schema unsupported |
| API compatibility | Keeps `/pizza-builder/quote`; extend response | Removes nightly quote route | One quote contract with explicit modifier fields | No independent route authority recommended |
| Kotlin/Rust consistency | Strong nightly parity baseline | UI parity exists but Android bridge does not consume Rust | Single Rust owner with Kotlin shared contracts and compatibility mapping | Dual ownership rejected |
| Cart and reorder behavior | Must import UI edit/undo/reorder | Retains UI semantics but loses signature dedup | Superset signature plus server-owned identity and reorder | Client-only merge rejected |
| UniFFI complexity | Add UI exports to existing builder surface | Removes consumed builder exports | One regeneration point after approval | No hand-edited bindings |
| Migration complexity | Moderate; renumber plus DDL reconciliation | High; breaks applied checksums | Same as A with explicit layer tables/views | High and unproven |
| Testability | Can reuse nightly and UI vectors | Must recreate nightly regressions | Requires one combined parity corpus | Harder to gate |
| Backward compatibility | Best for nightly clients | Poor | Explicit legacy payload support required | No evidence |
| Long-term maintainability | Good if layer boundary is enforced | Loses stronger domain invariants | Best if owner approves precedence rules | Not recommended |

### 6.2 Recommendation

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Choose **Option C — Layered unified builder**.

The recommended layering is:

1. `DECIDED — EVIDENCE SUPPORTED`: Keep nightly's `pizzora-core::pizza_builder` as the canonical evaluator for configuration signature, placement-level topping arithmetic, included-topping entitlement, anti-arbitrage half pricing, and validation issue codes.
2. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Add an explicit modifier/configuration resolution layer that reads only the UI modifier selections needed to resolve product-specific choices, maps supported selections to existing global `cheese_options`/`sauce_options` IDs, and emits canonical builder inputs. UI product-scoped `cheeses` and `sauces` are not imported as competing identity tables; unsupported mappings are documented as deferred capabilities. This layer is a proposed architecture boundary; it does not exist on either branch.
3. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Make Rust core and Rust API the sole owners of price, availability, canonical signature, and line identity. Kotlin shared contracts remain wire contracts and fallback parity; Ktor retains parity only until approved cutover.
4. `UNRESOLVED — MORE EVIDENCE REQUIRED`: Half-and-half pricing precedence and included-versus-standard topping precedence remain unresolved. Cheese/sauce catalog ownership is fixed for current integration by the owner scope direction; global-ID mapping completeness and the non-identity product-specific overlay schema remain technical evidence.

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Option A is inferior because it risks folding product-scoped modifiers directly into the builder engine without an explicit boundary. Option B is inferior because it deletes stronger nightly invariants and consumed UniFFI functions. Option D is inferior because no evidence supports a second parallel builder or dual authoritative backend.

### 6.3 Current UD-03 scope and deferred inventory redesign

`DECIDED — EVIDENCE SUPPORTED`: For current integration, preserve nightly's global `cheese_options` and `sauce_options` tables, existing `cheese_recipes` and `sauce_recipes` relationships, and the nightly `cart_items.cheese_id`/`sauce_id` foreign-key targets. Do not introduce UI's product-scoped `cheeses` and `sauces` as competing canonical catalogs.

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Port supported UI product-specific modifier behavior through an explicit resolver that maps selections to existing global option IDs. Product-specific availability and pricing may be represented only where they can be added safely without duplicate ingredient identities or breaking existing recipe relationships. If a UI modifier cannot be represented safely, document it as a deferred capability rather than inventing a second catalog or silently changing its behavior.

`DECIDED — EVIDENCE SUPPORTED`: Full ingredient inventory and recipe redesign is deferred to the Ktor-to-Rust migration. The deferral is not cancellation. The future workstream covers ingredient identity and catalog administration, product-specific availability and pricing, recipe ownership and versioning, stock and purchasing, consumption and deductions, extra cheese/sauce consumption, topping and half-and-half recipe calculations, transactional deductions, duplicate order-processing protection, and inventory reconciliation and rollback. None of those capabilities is assumed to be fully implemented today.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The current scope direction does not prove that every required UI product-specific option maps safely to the global catalog, nor does it settle the product-specific price/availability representation, recipe-preservation requirements, current inventory-consumption behavior, or data/API compatibility. V17 and the V12–V19 sequence remain unready until those questions and UD-06 applied-history evidence are resolved.

---

## 7. Unified domain model

### 7.1 Required domain coverage

1. **Product and pizza configuration** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: one canonical configuration object that accepts existing nightly fields and existing UI modifier fields, with old-client defaults preserving current payloads.
2. **Base pizza and builder configuration** — `DECIDED — EVIDENCE SUPPORTED`: base variant price remains the starting point; builder configuration is additive only through validated modifiers.
3. **Size and crust** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: retain nightly `EXTRA_LARGE` and size rules; extend UI `SizeCode` rather than deleting a nightly capability.
4. **Cheese and sauce selections** — `DECIDED — EVIDENCE SUPPORTED`: for current integration, global `cheese_options`/`sauce_options` are canonical and existing recipe/FK relationships are preserved. UI product-specific selections must resolve to those global IDs where safely supported; product-scoped tables are not imported as competing authorities. Mapping completeness, product-specific price/availability representation, and unsupported-capability disposition remain `UNRESOLVED — MORE EVIDENCE REQUIRED`.
5. **Standard and extended toppings** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: treat `is_default = true` standard toppings as base-price inclusions with zero charge/credit; keep nightly included-topping free-first-unit and placement quantities as a separate entitlement.
6. **Half-and-half configuration** — `UNRESOLVED — MORE EVIDENCE REQUIRED`: choose either nightly max-half/split-sauce arithmetic or UI fixed-surcharge/averaged-halves arithmetic as canonical, or approve an explicit policy discriminator.
7. **Modifier quantities and pricing** — `DECIDED — EVIDENCE SUPPORTED`: all arithmetic stays integer paise with checked overflow and exact `HALF_UP`; client-supplied prices are never trusted.
8. **Validation and invalid combinations** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: one issue-code vocabulary that includes both nightly and UI codes and rejects inactive, foreign, duplicate, over-limit, and unsupported combinations.
9. **Cart item identity** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: server-generated UUID is canonical; client supplies a temporary correlation key, not an authoritative ID.
10. **Re-edit and undo semantics** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: preserve UI's snapshot UX but add server-owned durable undo tokens or explicitly accept process-death loss as a known limitation.
11. **Reorder behavior** — `DECIDED — EVIDENCE SUPPORTED`: retain read-only reconstruction without substitution; any server-side apply endpoint is a future proposal, not an existing contract.
12. **Server-authoritative pricing and quote integrity** — `RECOMMENDED — OWNER APPROVAL REQUIRED`: one quote contract with server recomputation, explicit stale-quote rejection, and an identity/hash mechanism whose exact field names remain unapproved.
13. **Inventory and recipe redesign** — `DECIDED — EVIDENCE SUPPORTED`: defer full ingredient identity, inventory, stock, consumption, and recipe versioning to the Ktor-to-Rust migration. Current integration preserves existing recipe relationships and does not claim inventory parity.

### 7.2 Layer ownership

| Layer | Owns | Classification |
|---|---|---|
| Rust domain/core | Canonical signature, validation, paise arithmetic, half-and-half policy, reorder validation | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Rust API | Request parsing, catalog lookup, cart/checkout orchestration, server-side recomputation, RBAC, idempotency | `DECIDED — EVIDENCE SUPPORTED` |
| PostgreSQL | Immutable migration history, uniqueness, FK/check constraints, JSONB snapshots, row locking | `DECIDED — EVIDENCE SUPPORTED` |
| Kotlin shared contracts | Wire DTOs, serialization defaults, contract tests, non-authoritative fallback parity | `DECIDED — EVIDENCE SUPPORTED` |
| Android app | UX, local optimistic state, session guards, quote display, focus restoration using server IDs | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UniFFI bridge | Thin delegation to Rust core; no business rules; generated bindings only | `DECIDED — EVIDENCE SUPPORTED` |
| Ktor backend during migration | Temporary parity for existing production routes; no new authority after Rust staging is proven | `RECOMMENDED — OWNER APPROVAL REQUIRED` |

---

## 8. Unified API and DTO design

### 8.1 Existing, proposed, and unresolved contracts

| Area | Existing implementation | Proposed unified design | Status |
|---|---|---|---|
| Builder quote | Nightly `POST /api/v1/pizza-builder/quote`; UI `POST /api/v1/pricing/quote` with modifiers | One authoritative quote contract; preserve both route names only as explicitly approved compatibility aliases | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Cart input | Nightly has `toppingSelections`, placement, right-half fields, `removedIncludedToppingIds`; UI has `cheeseId`, `sauceId`, `standardToppingIds`, `halfAndHalfConfigId` | One request model containing approved fields with defaults; exact discriminator name is not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Cart view | Nightly has customization summary and price breakdown; UI has resolved modifier views | One view model with both resolved names and canonical signature | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Order snapshot | Nightly `customization_snapshot`/`price_breakdown_snapshot`; UI modifier ID arrays and `modifiers_snapshot` | Immutable snapshot that records resolved values, not only IDs | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Reorder | UI camelCase wire shape asserted by tests | Keep existing wire shape unless owner approves a breaking normalization | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Quoting freshness | UI ViewModel signature/generation; no quote ID/hash on either branch | Add quote identity and stale rejection after contract approval | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Error codes | Nightly enum plus UI string-coded Phase 8 codes in FFI | Single stable code vocabulary with explicit legacy mapping | `RECOMMENDED — OWNER APPROVAL REQUIRED` |

`DECIDED — EVIDENCE SUPPORTED`: No invented field names are treated as implemented. Any field that does not already exist on one of the two branches is described here only as proposed.

### 8.2 API contract rules

- `DECIDED — EVIDENCE SUPPORTED`: All prices, discounts, availability, and signatures are recomputed server-side; `clientUnitPricePaise` remains advisory and untrusted.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Cart and checkout mutation responses return the canonical resulting item ID, action, version, and recomputed unit price; this is a proposed extension of the current whole-cart response contract.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Reorder stays read-only until an atomic server apply endpoint is approved and implemented.
- `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`: No breaking API contract is authorized during this review; Phase 9 owner decisions `D9-09` and `D9-10` apply only after separate approval.

---

## 9. Cart identity and mutation design

### 9.1 Exact existing operations

| Operation | Existing implementation | Identity behavior | Classification |
|---|---|---|---|
| `addConfiguredPizza` | Android `CartViewModel`/`NetworkCartRepository`; evaluates via `domainBridge`, then whole-cart `PUT /api/v1/cart` | Local signature match reuses local ID; server `replace_cart` assigns fresh UUIDs and Room refreshes from server | `DECIDED — EVIDENCE SUPPORTED` |
| `updateCustomizedItem` | `CartRepository.kt:217` plus DAO `replaceOrMergeItemWithToppings` | Targets local Room PK; merges on product/variant/crust/sorted topping IDs; `resultingItemId` can be stale after server replace | `DECIDED — EVIDENCE SUPPORTED` |
| `removeItemWithSnapshot` | `CartRepository.kt:321`; in-memory `RemovedCartItemSnapshot`, one-shot `CartUndoPrompt` | Hard local delete; empty cart still syncs via `PUT /cart`; process death loses undo | `DECIDED — EVIDENCE SUPPORTED` |
| `restoreRemovedItem` | `CartRepository.kt:346`; DAO `restoreItemWithToppings` | Reuses old local ID if no match; merges into surviving row if one exists | `DECIDED — EVIDENCE SUPPORTED` |
| Reorder population | UI `reorderItemToCartInput` then `addAvailableReorderItems`; server reorder is read-only | No client `id`; server assigns fresh IDs on insert | `DECIDED — EVIDENCE SUPPORTED` |

### 9.2 Recommended unified behavior

- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Use one superset configuration signature covering product, variant, crust, effective cheese/sauce, extra flags, half-and-half policy and right fields, removed included toppings, and sorted topping selections with placement and quantity.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Treat server IDs as canonical and use a client correlation key for optimistic/offline operations; focus restoration uses the ID returned by the mutation response.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Merge duplicates server-side inside the cart row transaction with a single quantity cap; add a database uniqueness constraint only after owner approval and data cleanup analysis.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Add line version or `If-Match` handling for edit/restore; stale writes return `409` with a fresh cart rather than silently overwriting another device.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Make undo durable through server soft-delete and one-shot tokens, or explicitly document process-death loss as accepted.
- `DECIDED — EVIDENCE SUPPORTED`: Current guarantees include Room transactions, session guards, one-shot undo tokens, cart row `FOR UPDATE` in Rust `replace_cart`, checkout idempotency, and server recalculation.

---

## 10. SQLx migration lineage decision

### 10.1 Verified migration hashes

| Version | Path | Branch | SHA-256 | Classification |
|---|---|---|---|---|
| V1 / 0001 | `backend/src/main/resources/db/migration/V1__core_schema.sql` and `rust/crates/pizzora-db/migrations/0001_core_schema.sql` | Both | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | `DECIDED — EVIDENCE SUPPORTED` |
| V2 / 0002 | `backend/src/main/resources/db/migration/V2__seed_rbac_and_settings.sql` and `rust/crates/pizzora-db/migrations/0002_seed_rbac_and_settings.sql` | Both | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | `DECIDED — EVIDENCE SUPPORTED` |
| V3 / 0003 | `backend/src/main/resources/db/migration/V3__hot_path_indexes.sql` and `rust/crates/pizzora-db/migrations/0003_hot_path_indexes.sql` | Both | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | `DECIDED — EVIDENCE SUPPORTED` |
| V4 | `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql` | Nightly | `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | `DECIDED — EVIDENCE SUPPORTED` |
| V4 | `rust/crates/pizzora-db/migrations/0004_product_toppings.sql` | UI | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | `DECIDED — EVIDENCE SUPPORTED` |
| V5 | `rust/crates/pizzora-db/migrations/0005_cheeses.sql` | UI | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | `DECIDED — EVIDENCE SUPPORTED` |
| V6 | `rust/crates/pizzora-db/migrations/0006_sauces.sql` | UI | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | `DECIDED — EVIDENCE SUPPORTED` |
| V7 | `rust/crates/pizzora-db/migrations/0007_standard_toppings.sql` | UI | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | `DECIDED — EVIDENCE SUPPORTED` |
| V8 | `rust/crates/pizzora-db/migrations/0008_half_and_half.sql` | UI | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | `DECIDED — EVIDENCE SUPPORTED` |
| V9 | `rust/crates/pizzora-db/migrations/0009_cart_modifier_columns.sql` | UI | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | `DECIDED — EVIDENCE SUPPORTED` |
| V10 | `rust/crates/pizzora-db/migrations/0010_order_modifier_columns.sql` | UI | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | `DECIDED — EVIDENCE SUPPORTED` |
| V11 | `rust/crates/pizzora-db/migrations/0011_modifier_indexes.sql` | UI | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | `DECIDED — EVIDENCE SUPPORTED` |

`DECIDED — EVIDENCE SUPPORTED`: Flyway V1–V3 and SQLx 0001–0003 are byte-identical across both branches; Flyway checksums are pinned as `-1549990012`, `-1701246598`, and `-1177665950`.

### 10.2 Collision analysis

- `DECIDED — EVIDENCE SUPPORTED`: Both branches define SQLx version `4` with different content and checksums.
- `DECIDED — EVIDENCE SUPPORTED`: `verify_existing_sqlx_migrations()` rejects checksum mismatch and rejects versions absent from the embedded `MIGRATOR`, so an applied V4 from one lineage cannot be silently replaced by the other.
- `DECIDED — EVIDENCE SUPPORTED`: UI renumbered V9 introduces bare `ADD COLUMN cheese_id UUID ... REFERENCES cheeses(id)` and `ADD COLUMN sauce_id UUID ... REFERENCES sauces(id)`, while nightly V4 already defines those columns referencing `cheese_options(id)` and `sauce_options(id)`.
- `DECIDED — EVIDENCE SUPPORTED`: UI migrations mostly use bare `CREATE TABLE` and `ALTER TABLE`, so they are not idempotent when re-run manually, though SQLx normally prevents re-run.

### 10.3 Strategy assessment

| Criterion | A — Preserve nightly V4, renumber UI V4–V11 | B — Consolidate into redesigned sequence | C — Branching history strategy |
|---|---|---|---|
| SQLx version uniqueness | Resolved if UI becomes V12–V19 | Resolved by design | Requires runtime branching; no evidence of support |
| Existing checksums | Preserved for nightly V4 only if file remains byte-identical; renumbered UI checksums change on version change | Breaks any applied lineage | Preserves whichever lineage exists but cannot safely combine |
| `_sqlx_migrations` history | Safe for fresh and nightly-upgrade databases if UI V12–V19 never applied | Unsafe without manual DBA intervention | Safe for single-lineage DBs; unsafe for mixed DBs |
| Flyway V1–V3 adoption | Unchanged | Unchanged | Unchanged |
| Fresh database | Clean with all 19 versions | Clean if redesign is complete | Needs deterministic lineage choice |
| Existing nightly database upgrade | Viable after duplicate-column DDL correction | Blocked | Native but incomplete |
| Staging initialization | Clean separate fresh DB required | Clean if redesign is complete | Needs deterministic lineage choice |
| Foreign keys and indexes | Preserve nightly global `cart_items` cheese/sauce FK target; reject UI V9 duplicate columns | Requires redesign and data migration | Two semantic schemas remain |
| Idempotency | Mixed; conditional DDL required for V16 | Must be rebuilt | Mixed |
| Rollback | Additive only; redeploy/restore, not down-migrations | Complex | Additive only |
| Data integrity | Global catalog identity is fixed; resolver mapping and non-identity product overlay remain unresolved | No migration scripts exist | Divergent application expectations |
| Operational safety | Highest if corrections and history checks are applied | Low | Low |

### 10.4 Recommendation

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Choose **Option A with mandatory corrections**.

Exact intended sequence:

1. `DECIDED — EVIDENCE SUPPORTED`: Keep `0001`–`0003` and Flyway V1–V3 byte-identical and immutable.
2. `DECIDED — EVIDENCE SUPPORTED`: Keep `0004_custom_pizza_builder.sql` unchanged at SHA-256 `cf787c...9ec1`.
3. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Reissue the additive UI migrations as `0012`–`0019` only after redesigning or omitting `0013_cheeses.sql` and `0014_sauces.sql` so they do not create a competing catalog identity; the other UI migration responsibilities remain subject to the mapping review.
4. `UNRESOLVED — MORE EVIDENCE REQUIRED`: Before reissue, complete the read-only evidence collection in `docs/UD06_MIGRATION_HISTORY_AUDIT.md`. That audit confirms the only known UI V4–V11 applications are local disposable Phase 8 QA databases; no shared environment is attested. If any non-disposable database has UI V4–V11 applied, stop and obtain a database-specific DBA plan.
5. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Correct renumbered V17 so it does not duplicate `cart_items.cheese_id` or `cart_items.sauce_id`; it must follow the nightly global `cheese_options`/`sauce_options` FK model. Any product-specific availability or pricing schema must be designed as non-identity metadata without creating a competing ingredient identity.
6. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Update `migrator.rs` only after the schema review, for versions `1..=19`, a revised table inventory, `25` indexes (`13` V3 + `12` UI), nightly V4 constraints, and an applied-version test of `[1..=19]`. The prior `57`-table estimate is provisional because UI product-scoped catalog tables cannot be imported as competing authorities.
7. `RECOMMENDED — OWNER APPROVAL REQUIRED`: Validate three profiles separately: fresh database, Flyway V1–V3 adoption then all V4–V19, and existing nightly V4 database upgrading to V12–V19.
8. `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`: Do not touch production databases. Staging must use a separate fresh PostgreSQL database per Phase 9 decision `D9-04`.
9. `UNRESOLVED — MORE EVIDENCE REQUIRED`: V17 is not ready. Renumbering remains conditional on UD-06 applied-history evidence and the UD-03 mapping/overlay review; no SQL migration may be created or edited by this document.

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Rollback is additive-only: redeploy the prior binary and restore a verified snapshot; no down-migrations are proposed.

### 10.5 Current catalog scope effect on V12–V19

- `DECIDED — EVIDENCE SUPPORTED`: Nightly V4 remains unchanged and its global cheese/sauce foreign-key model remains the current target.
- `DECIDED — EVIDENCE SUPPORTED`: UI V9 must not add duplicate `cheese_id` or `sauce_id` columns.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Any required product-specific availability or pricing schema must be designed without creating a competing ingredient identity.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: The corrected V17 must follow the approved global catalog model.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: Migration renumbering remains conditional on UD-06 applied-history evidence. `docs/UD06_MIGRATION_HISTORY_AUDIT.md` records UI V4–V11 applications in local disposable QA databases and finds no shared-environment history; V17 is not ready until the relevant schema decisions and owner-attested migration history are verified.

---

## 11. UniFFI and Kotlin/Rust parity design

### 11.1 Current surface

| Surface | Nightly | UI | Classification |
|---|---|---|---|
| Consumed by Android bridge | `pizzaBuilderComputeSignature`, `pizzaBuilderEvaluate` | None of the six Phase 8 exports are consumed | `DECIDED — EVIDENCE SUPPORTED` |
| Exported builder functions | 2 | 0 | `DECIDED — EVIDENCE SUPPORTED` |
| Exported modifier/reorder functions | 0 | 6 | `DECIDED — EVIDENCE SUPPORTED` |
| Error boundary | `UniffiDomainError { detail: String }`, mapped in Kotlin to `IllegalArgumentException` | Same | `DECIDED — EVIDENCE SUPPORTED` |
| Generated bindings | Inferred from proc macros; no committed Kotlin file | QA log shows 23 top-level functions and generated Kotlin path | `DECIDED — EVIDENCE SUPPORTED` |
| Build wiring | Proc-macro UniFFI, `uniffi = "=0.29.3"`, Gradle generation task | Same plus desugaring/lint config | `DECIDED — EVIDENCE SUPPORTED` |

`DECIDED — EVIDENCE SUPPORTED`: UI's committed bindgen log shows Gradle failed because `org.gradle.toolchains.foojay-resolver-convention:1.0.0` could not be resolved; direct `cargo run ... uniffi-bindgen` succeeded.

### 11.2 Recommended regeneration point

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Regenerate Kotlin exactly once after the unified Rust domain and API contract are approved, using:

```bash
./gradlew :app:generateUniFfiKotlinBindings -PpizzoraRequireRust=true --no-daemon
```

`DECIDED — EVIDENCE SUPPORTED`: Do not hand-edit generated Kotlin and do not treat the temp-path direct bindgen output as the committed contract.

### 11.3 Required future validation

`RECOMMENDED — OWNER APPROVAL REQUIRED`: After future implementation, run Rust workspace tests and clippy, shared-contract tests, Kotlin backend tests, 33-vector golden parity, serialization tests, UniFFI bindgen and compilation, Android compile/lint, Robolectric tests, and instrumentation/runtime QA with a live backend.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The exact final symbol set depends on the owner's canonical builder decision; neither the nightly nor UI symbol set should be assumed complete.

---

## 12. CI and test strategy

| Component | Nightly implementation | UI implementation | Conflict | Existing tests | Required future tests | Classification |
|---|---|---|---|---|---|---|
| Builder core | `pizza_builder.rs`, golden parity corpus | `pricing.rs`/`cart_validation.rs`, 33 vectors | Engine replaced | Nightly static tests; UI historical 33-vector logs | Combined parity, overflow, legacy payload, half-mode tests | `DECIDED — EVIDENCE SUPPORTED` |
| Rust API | `/pizza-builder/quote`, PG18 builder integration | Modifier API and reorder route | Route/payload split | Static ignored PG test; UI historical live tests | Integrated live-PG quote, cart, checkout, reorder, RBAC, spoofed-price tests | `DECIDED — EVIDENCE SUPPORTED` |
| DB migrations | V4 builder schema | V4–V11 modifiers | Version and column collision | Static/historical migration evidence only | Fresh, Flyway adoption, nightly upgrade, checksum-tamper, index/table invariant tests | `DECIDED — EVIDENCE SUPPORTED` |
| Shared contracts | `PizzaBuilderEngine`; 27-test doc claim | Additive modifier DTOs; 40-test historical claim | Engine removed, DTOs diverge | Static tests plus historical XML | Unified serialization/golden matrix at integrated SHA | `DECIDED — EVIDENCE SUPPORTED` |
| UniFFI | Builder exports consumed by bridge | Modifier/reorder exports unconsumed | Symbol replacement | Static nightly test; UI 11-test and bindgen logs | Regeneration, symbol inventory, Android compile/lint, FFI parity | `DECIDED — EVIDENCE SUPPORTED` |
| Android UI | Customizer sheet, Room v4, builder tests | Builder screen, server quote, reorder, Room v3 | Flow and schema conflict | Nightly static; UI historical 230 tests | Integrated Robolectric plus manual emulator/device QA | `DECIDED — EVIDENCE SUPPORTED` |
| Ktor backend | Generic flows; legacy Flyway V3 cart validation subset | Phase 8 backend parity and reorder | Authority divergence | Nightly static; UI historical 86 backend tests | Decide parity/retirement, then integrated backend suite | `DECIDED — EVIDENCE SUPPORTED` |
| CI governance | Full workflow with terminal gates and promotion rules | Gates absent/skipped on ordinary pushes | Governance regression | Static inspection only | Restore nightly gates; require exact-SHA `push` run on `refs/heads/nightly` | `DECIDED — EVIDENCE SUPPORTED` |

`DECIDED — EVIDENCE SUPPORTED`: No test was executed in this review. A test file's existence, a document's claim, and a historical log are not proof for the integrated SHA.

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Preserve `.github/workflows/security-and-ci.yml` from nightly, including Stage 0–7 jobs, `Nightly Validation — Complete`, `Main PR Validation — Complete`, and exact-SHA promotion evidence. Do not replace it with the UI workflow.

---

## 13. Security and operational constraints

| Constraint | Evidence / source | Classification |
|---|---|---|
| Rust is intended to become sole authoritative backend | UI `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`, owner decision `D9-01` | `DECIDED — EVIDENCE SUPPORTED` |
| Ktor remains in production until Rust staging is proven | Owner decision `D9-02`; Phase 9 plan No-Go findings | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Better Auth must be preserved; custom Rust auth is not equivalent | Owner decision `D9-11` | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| Do not delete Better Auth identity/session/provider data without explicit approval | Owner decision `D9-12` | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| Razorpay behavior unchanged unless separately approved | Task constraint; no payment changes proposed | `DECIDED — EVIDENCE SUPPORTED` |
| Rust staging uses a separate fresh PostgreSQL database | Owner decision `D9-04` | `DECIDED — EVIDENCE SUPPORTED` |
| SQLx owns new Rust migrations; Flyway V1–V3 immutable | `public/implementation_plan.md`, `infra/RUNBOOK.md`, both migrators | `DECIDED — EVIDENCE SUPPORTED` |
| Nightly Ktor backend is a legacy Flyway V3 validation subset while Rust SQLx is at V4 | Nightly `backend/src/main/resources/db/migration/` and `CartService.kt` | `DECIDED — EVIDENCE SUPPORTED` |
| Production cutover requires separate explicit approval | Owner decision `D9-02`; task constraint | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| Android remains Kotlin/Jetpack Compose; shared native functionality uses Rust/UniFFI | Task constraint; both branches | `DECIDED — EVIDENCE SUPPORTED` |
| Authoritative nightly CI workflow must be preserved | Nightly workflow terminal gates; UI workflow regression | `DECIDED — EVIDENCE SUPPORTED` |
| Railway observability incomplete and `/metrics` may be public | UI Phase 9 scope findings | `UNRESOLVED — MORE EVIDENCE REQUIRED` |

---

## 14. Alternatives considered and rejected

- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Layered unified builder is the only option that preserves nightly invariants while accommodating UI modifiers, but it requires owner-approved precedence rules.
- `RECOMMENDED — OWNER APPROVAL REQUIRED`: Migration Option A with corrections is the only evidence-supported lineage that preserves nightly V4 and gives a clean upgrade path, but it is not authorized by this document.
- `DECIDED — EVIDENCE SUPPORTED`: UI-model replacement is rejected because it deletes consumed builder FFI, `EXTRA_LARGE`, placement-level toppings, canonical signatures, anti-arbitrage half pricing, and recipe scaling.
- `DECIDED — EVIDENCE SUPPORTED`: Schema consolidation is rejected because no data migration scripts exist and any applied V4 checksum would become invalid.
- `DECIDED — EVIDENCE SUPPORTED`: Dual-lineage branching is rejected because application code expects one schema and two cheese/sauce catalogs cannot safely share `cart_items.cheese_id`/`sauce_id`.
- `DECIDED — EVIDENCE SUPPORTED`: Client-side merge/reorder mutation is rejected as authoritative because whole-cart replace remains last-writer-wins without version checks.

---

## 15. Unresolved owner decisions

| ID | Decision required | Classification | Blocks phase |
|---|---|---|---|
| UD-01 | Approve layered unified builder as canonical | `RECOMMENDED — OWNER APPROVAL REQUIRED` | A |
| UD-02 | Choose half-and-half pricing precedence or approve policy discriminator | `UNRESOLVED — MORE EVIDENCE REQUIRED` | A, C |
| UD-03 | Current scope direction: preserve global cheese/sauce catalog; resolve mapping, product-specific overlay, recipe preservation, and current inventory evidence | `UNRESOLVED — MORE EVIDENCE REQUIRED` overall; scope direction `DECIDED — EVIDENCE SUPPORTED` | A, B, D |
| UD-04 | Choose included-topping versus standard-topping precedence | `UNRESOLVED — MORE EVIDENCE REQUIRED` | A, C |
| UD-05 | Approve migration renumbering V12–V19 and V17 DDL correction after UD-03 mapping and UD-06 history evidence | `RECOMMENDED — OWNER APPROVAL REQUIRED` | B |
| UD-06 | Establish whether UI V4–V11 were applied to any real database | `UNRESOLVED — MORE EVIDENCE REQUIRED` | B, H |
| UD-07 | Approve Room unified version and migration path | `UNRESOLVED — MORE EVIDENCE REQUIRED` | D, G |
| UD-08 | Decide Ktor parity retention versus retirement timing | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` | E, H |
| UD-09 | Resolve Better Auth integration in Rust before production cutover | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` | E, H |
| UD-10 | Approve quote identity/stale-quote contract | `UNRESOLVED — MORE EVIDENCE REQUIRED` | C, D |
| UD-11 | Approve cart versioning, durable undo, and server mutation responses | `RECOMMENDED — OWNER APPROVAL REQUIRED` | C, D, G |
| UD-12 | Decide whether to normalize camelCase reorder DTO wire names | `UNRESOLVED — MORE EVIDENCE REQUIRED` | D, E |
| UD-13 | Approve production cutover and protected-data disposition | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` | H |

---

## 16. Risks and mitigations

| Risk | Impact | Mitigation | Classification |
|---|---|---|---|
| UI replaces stronger nightly builder invariants | Pricing regressions, lost `EXTRA_LARGE`/placement/signature support | Layered unified builder; combined golden corpus | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Half-and-half formulas differ | Wrong totals and customer-visible price drift | Explicit owner-approved policy before implementation | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Duplicate `cart_items.cheese_id`/`sauce_id` FK targets | Migration failure or wrong catalog authority | Preserve nightly global catalog/FKs; reject UI V9 duplicates; defer full redesign; conditional corrected V17 | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UI V4–V11 already applied somewhere | Renumbering/checksum failure | Database-specific history audit and DBA plan before B | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Applied nightly V4 replaced | Handoff aborts with checksum mismatch | Preserve V4 bytes and version | `DECIDED — EVIDENCE SUPPORTED` |
| Generated UniFFI drift | Android compile/runtime mismatch; unconsumed exports | Single regeneration point and symbol inventory | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Room v3/v4 conflict | Local cart data loss | Unified Room version with tested migrations and schema export | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Whole-cart replace last-writer-wins | Lost updates across devices | Version/If-Match proposal and server-owned IDs | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| In-memory undo | Process death loses removals | Durable server undo or accepted limitation | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Ktor/Rust authority split | Divergent production behavior | Ktor parity until separately approved cutover | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| CI governance regression | Full nightly validation no longer enforced | Preserve nightly workflow and terminal gates | `DECIDED — EVIDENCE SUPPORTED` |
| Historical QA mistaken for current proof | False release confidence | Re-run full gates at integrated SHA and capture evidence | `DECIDED — EVIDENCE SUPPORTED` |

---

## 17. Ordered implementation phases

| Phase | Scope | Dependencies | Expected files/modules | Risks | Tests | Explicitly excluded |
|---|---|---|---|---|---|---|
| A | Approve canonical builder, global-catalog resolver, and domain contract | UD-01–UD-04, UD-10 | This decision document only | Wrong precedence or mapping rules | Contract review, no code | All implementation, DTO edits, DB changes |
| B | Approve migration lineage, global FK correction, and compatibility strategy | UD-05, UD-06; A; UD-03 mapping evidence | `rust/crates/pizzora-db/migrations/`, `migrator.rs`, runbook docs | Applied-history uncertainty; duplicate columns; competing catalog identity | Read-only DB history audit; planned fresh/upgrade cases | Real DB changes, production access, renumbering before approval |
| C | Implement unified Rust domain and pricing | A, B | `pizzora-core/src/pizza_builder.rs`, `pricing.rs`, `cart_validation.rs`, golden fixtures | Divergent half/cheese/standard semantics | Rust unit, 33-vector plus nightly corpus, overflow and legacy payload tests | Ktor, Android, DTO generation |
| D | Implement database and API integration | B, C; UD-07, UD-10–UD-12 | `pizzora-db`, `pizzora-api` DTO/routes/services, SQLx migrations | Checksum, FK, route compatibility | Live PG fresh/adoption/upgrade, quote, cart, checkout, reorder, RBAC tests | Deployment, production DB |
| E | Reconcile Kotlin shared contracts and Ktor parity | C, D; UD-08, UD-09, UD-12 | `shared/contracts`, `backend/src/main/kotlin`, `backend/src/test` | Authority split, casing, Better Auth gap | Shared-contract serialization, Kotlin/Rust parity, Ktor parity suite | Ktor retirement, auth redesign, Razorpay changes |
| F | Regenerate and validate UniFFI | C, D, E | `pizzora-uniffi/src/lib.rs`, Gradle generation task, generated build output | Stale symbols, unconsumed exports | Bindgen, generated Kotlin compile, FFI tests | Hand-edited generated bindings |
| G | Integrate Android builder and cart workflows | F; UD-07, UD-11 | `PizzaBuilderScreen.kt`, `PizzaCustomizerSheet.kt`, cart repository/viewmodels, Room, navigation, bridge | Room migration, focus ID, offline undo | Robolectric, Room migration, navigation, cart add/edit/remove/restore/reorder tests | New product features, UI redesign |
| H | Complete fresh/upgrade database and full CI validation | B–G; UD-08, UD-09, UD-13 | Nightly CI workflow, staging runbooks, QA artifacts | Production cutover, observability, exact-SHA evidence | Fresh DB, Flyway adoption, nightly upgrade, full nightly CI gates, emulator/device QA | Production deployment, promotion, release tagging |

### 17.1 Deferred inventory and recipe redesign workstream (Ktor-to-Rust migration)

`DECIDED — EVIDENCE SUPPORTED`: The full inventory and recipe redesign is deferred to the Ktor-to-Rust migration, not cancelled. The future workstream must preserve existing production behavior until Rust has passed the relevant parity and staging gates.

1. Ingredient catalog and identity.
2. Product-specific ingredient configuration.
3. Recipe representation.
4. Inventory and stock ownership.
5. Consumption calculations.
6. Transactional deductions.
7. Order idempotency.
8. Inventory reconciliation.
9. Ktor/Rust parity.
10. Staging validation.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: No inventory-consumption, stock, purchasing, deduction, reconciliation, or recipe-versioning implementation is proven by the reviewed evidence. This workstream does not authorize implementation and does not assume current parity.

---

## 18. Acceptance criteria for every phase

| Phase | Acceptance criteria | Classification |
|---|---|---|
| A | Owner signs off on layered unified builder, half-mode policy, global-catalog resolver mapping approach, and topping precedence; no files changed by this phase | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| B | No database has conflicting UI V4–V11 history; V12–V19 sequence and corrected duplicate-column handling approved; V17 follows the global catalog model; migrator target inventory reviewed; V17 explicitly not ready until evidence closes | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| C | One Rust evaluator produces signature, price, issues, and breakdown for both legacy and UI inputs; all existing golden vectors pass; no client price authority remains | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| D | SQLx versions `1..=19` unique; Flyway V1–V3 checksums unchanged; fresh, Flyway-adoption, and nightly-upgrade profiles pass; API parity tests pass | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| E | Kotlin shared DTOs serialize existing payloads; Ktor and Rust produce identical prices and validation at parity SHA; camelCase decision recorded | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| F | Generated Kotlin contains only approved symbols, compiles, and all FFI parity tests pass; no generated file is hand-edited or committed as a source contract | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| G | Android builds, Room migration passes, all cart mutations return canonical IDs, and builder/reorder/undo flows pass Robolectric plus manual emulator QA | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| H | Full nightly workflow passes at the exact integrated SHA, staging fresh DB validated, terminal gates green, and production cutover remains separately blocked | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |

---

## 19. Evidence references with exact file paths, commit SHAs, and migration hashes

### 19.1 Baseline and history

| Evidence | Exact reference |
|---|---|
| Nightly / integration baseline | `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| UI feature source | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Merge base | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |
| Direct tree delta | `949` files; `64639` insertions; `19317` deletions |
| Pre-existing audit | `docs/BRANCH_INTEGRATION_AUDIT.md`; SHA-256 `b546a246166893b14066b849f8f7566fb7b3188d19276d36657fad35c652e715` |

### 19.2 Key implementation commits

| Path / subject | SHA | Branch |
|---|---|---|
| Nightly builder feature commit `feat: add pizza customization and display support` | `c67ac8cfac61b26652860e2a1647fb8e14f59483` | Nightly |
| Nightly Rust formatting/UniFFI final change | `58c313bac7b739d5f1b8a032cec929b25100b6d3` | Nightly |
| Nightly builder test alignment | `74b681463f0be5c25b35b9f23be78005b969d984` | Nightly |
| Nightly CI workflow | `cb0d95f46967989fc32d020c285b1c8a54afe3d1` | Nightly |
| UI SQLx V4–V11 and binding contract addendum | `897b8f918cb84d15bfbc7d6bfbcd615accb28376` | UI |
| UI Rust pricing/golden parity | `2d4a6829078dbbcafad9c02a016de1680ef5dd2c` | UI |
| UI shared DTOs/API/reorder | `a332540b5c3e25abc7cf8bc2258ccdd7ecfd9b49` | UI |
| UI Kotlin backend parity | `bb637467462ef89929220eae254f257315539b2b` | UI |
| UI checkout/reorder persistence | `ea9bfd16b12b6dec893a040be38c198394986738` | UI |
| UI Android builder/runtime QA | `5c21fa414db0e2cd40778fa93dd9be17b6cc1c77` | UI |
| UI Phase 8 clippy cleanup / UniFFI final change | `9a9cf3810d212c44977ed7d39cb5feb0b19862f1` | UI |
| UI Phase 9 docs | `2c0f0c6ed433df1843f6ac10b537acbe3eb99341` | UI |
| UI CI workflow last change | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` | UI |

### 19.3 Critical paths

| Area | Exact paths |
|---|---|
| Nightly builder | `rust/crates/pizzora-core/src/pizza_builder.rs`; `shared/contracts/src/main/kotlin/com/pizzora/contracts/PizzaBuilderEngine.kt`; `docs/CUSTOM_PIZZA_BUILDER.md` |
| UI modifiers | `rust/crates/pizzora-core/src/pricing.rs`; `rust/crates/pizzora-core/src/cart_validation.rs`; `app/src/main/java/com/example/catalog/PizzaBuilderScreen.kt`; `app/src/main/java/com/example/catalog/PizzaCustomizerSheet.kt` |
| API | `rust/crates/pizzora-api/src/router.rs`; `rust/crates/pizzora-api/src/dto.rs`; `rust/crates/pizzora-api/src/services/cart.rs`; `rust/crates/pizzora-api/src/services/checkout.rs` |
| Cart | `app/src/main/java/com/example/cart/CartRepository.kt`; `app/src/main/java/com/example/cart/CartViewModel.kt`; `app/src/main/java/com/example/core/database/Daos.kt`; `app/src/main/java/com/example/core/database/PizzoraDatabase.kt` |
| DB | `rust/crates/pizzora-db/src/migrator.rs`; `rust/crates/pizzora-db/src/lib.rs`; `rust/crates/pizzora-db/migrations/`; `backend/src/main/resources/db/migration/` |
| UniFFI | `rust/crates/pizzora-uniffi/src/lib.rs`; `rust/crates/pizzora-uniffi/src/bin/uniffi_bindgen.rs`; `appbuild.gradle.kts` generation tasks |
| Contracts/docs | `shared/contracts/src/main/kotlin/com/pizzora/contracts/`; `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`; `docs/PHASE8_IMPLEMENTATION_PROGRESS_REPORT.md`; `docs/PHASE9_SCOPE_DECISION.md`; `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` |
| CI | `.github/workflows/security-and-ci.yml`; `.github/workflows/promote-nightly-to-main.yml`; `docs/ci/nightly-promotion.md`; `docs/ci/main-promotion.md` |

### 19.4 Migration hashes

The complete SHA-256 table is in Section 10.1. The decisive hashes are nightly V4 `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` and UI V4 `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263`.

### 19.5 Historical evidence limitations

- `DECIDED — EVIDENCE SUPPORTED`: UI historical artifacts include `qa-artifacts/phase8/uniffi/w4_bindgen.log`, `qa-artifacts/phase8/uniffi/w4_uniffi.log`, `qa-artifacts/phase8/unit-test-xml/README.md`, `qa-artifacts/phase8/migrations/PHASE8_MIGRATION_CLI_EVIDENCE.md`, and `qa-artifacts/phase8/visual/runtime/ANDROID_RUNTIME_QA.md`.
- `DECIDED — EVIDENCE SUPPORTED`: Nightly has static tests and `docs/CUSTOM_PIZZA_BUILDER.md` claims, but no equivalent raw committed execution artifacts were found for the exact baseline SHA; its PG18 builder integration test is ignored and requires a live database.
- `DECIDED — EVIDENCE SUPPORTED`: No artifact in this review constitutes exact-SHA integration proof.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: No reviewed artifact proves complete inventory-consumption, stock, purchasing, deduction, reconciliation, or recipe-versioning behavior. The full inventory and recipe redesign is deferred to the Ktor-to-Rust migration and is not assumed implemented.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: `docs/UD06_MIGRATION_HISTORY_AUDIT.md` records UI V4–V11 applied history for local disposable Phase 8 QA databases (`pizzora_p8_check`, `pizzora_p8cli_fresh`, `pizzora_p8cli_adopt`). It records no applied-history rows for Railway staging, the legacy Ktor production database, or any owner-operated database. `.railway/railway.ts` pre-deploy behavior and `infra/RUNBOOK.md` V1–V3 parity remain unreconciled, and no artifact proves whether that configuration was applied.

---

## 20. Explicit implementation authorization boundary

`DECIDED — EVIDENCE SUPPORTED`: This document and `docs/OWNER_ARCHITECTURE_DECISIONS.md` are documentation artifacts for owner review. This update records the UD-03 scope direction, preserves the original analysis and historical comparisons, and does not authorize implementation.

`DECIDED — EVIDENCE SUPPORTED`: The following remain forbidden until a separate owner authorization: application implementation; SQL migration edits or renumbering; API/DTO changes; generated UniFFI binding changes; Gradle/Cargo/dependency/lockfile changes; workflow changes; cherry-picks, merges, rebases, resets, cleans, branch switches, commits, pushes, or PRs; database creation/migration/modification; Railway deployment or production operation; secret access; and changes to the verified integration baseline.

`RECOMMENDED — OWNER APPROVAL REQUIRED`: The next authorized action is owner review of the UD-03 resolver mapping and deferred-capability evidence and the remaining UD-01–UD-13 decisions, followed by a separately scoped implementation plan for Phases A–H and the deferred Ktor-to-Rust inventory workstream.

`BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`: No production cutover, Ktor retirement, Better Auth redesign, Razorpay change, or protected-data deletion is authorized by this document.

FINAL VERDICT: ARCHITECTURE DECISIONS READY FOR OWNER APPROVAL
