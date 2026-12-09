# PIZZORA — Phase 1 UI Integration Feature Matrix

Status: **FEATURE INVENTORY COMPLETE — OWNER REVIEW REQUIRED**
Phase: **Phase 1 inspection, analysis, classification and documentation only.** No port, implementation, migration, deployment, database access, branch operation, commit, push, PR or owner approval occurred.
Date: 2026-11-30

## 1. Verified basis and verdict

| Item | Verified value |
|---|---|
| Repository root | `/workspace/pizzabi` |
| Working branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Authoritative nightly target | `origin/nightly` / `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Local nightly representation | `integration/nightly-ui-ux-phased` / `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| `origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| `origin/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` |
| Merge base | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |
| Divergence (`nightly...ui-ux-changes`) | `19 43` |
| Changed files from base to UI / nightly | 915 / 64 |
| Direct tree difference / overlap | 949 / 30 |

**Verdict: INVENTORY COMPLETE — NOT READY FOR INTEGRATION.** The UI branch contains portable design-system work and many adaptable screens, but the builder authority, pricing precedence, global-versus-product modifier identity, cart edit/undo contract, quote identity, reorder DTO contract, UniFFI surface, Room/SQLx lineage and nightly governance controls are unresolved or unapproved. The nightly custom pizza builder remains authoritative. No replacement builder is selected. Phase 1 stops at owner review.

Companion file inventory: `docs/UI_INTEGRATION_FILE_OWNERSHIP.md`. All 915 UI-side changed files are classified there with `PORT`, `ADAPT`, `DEFER`, `EXCLUDE` or `INVESTIGATE`, and the exact eight-class vocabulary.

## 2. Feature inventory

Status values are limited to `NEW`, `EXISTING`, `MODIFIED`, `REPLACED`, `PARTIALLY_IMPLEMENTED`, `UNVERIFIED`. Readiness values are limited to `READY`, `READY_WITH_ADAPTATION`, `BLOCKED`, `DEFERRED`, `NEEDS_OWNER_DECISION`. Priority values are `P0`–`P3`. “Wave” is a proposed integration ordering, not an approved implementation schedule.

### Application structure / navigation

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-001 | **Nightly baseline and governance preservation** — Keep `origin/nightly` as the integration base and retain all nightly gates. | `EXISTING` | `NEEDS_OWNER_DECISION` | `P0` | `W0-OWNER` | `.github/workflows/security-and-ci.yml`, `promote-nightly-to-main.yml`, `.github/rulesets/release-tag-protection.json` at `origin/nightly` | UI tree leaves authoritative fast-path CI and lacks terminal gates, promotion workflow, tag ruleset and production environment bindings. | No source port before baseline decision; owner strategy already selected but no branch operation is authorized. Exact base SHA recorded; full nightly tier and terminal gates remain green at the integrated SHA. |
| UI-002 | **Compose design-system foundation** — Provide shared theme, tokens and reusable state components. | `NEW` | `READY_WITH_ADAPTATION` | `P1` | `W1-FOUNDATION` | `ui/theme/{Color,Theme,Type}.kt`, `ui/components/{PizzoraConfirmationDialog,PizzoraDietaryIndicator,PizzoraEmptyStateCard,PizzoraSkeletonShimmer,PizzoraStatusBanner,PizzoraStickyActionDock,LocalReducedMotion}.kt` | Nightly has no equivalent component set; several consuming screens are modified on both sides. | Resource collisions and 2.0× text regression on menu price. Design-system tests pass and consuming screens preserve nightly behavior. |
| UI-003 | **Role shell, navigation host and back stack** — Route customer, owner and KDS flows and preserve back behavior. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W2-UI-DOMAIN` | `navigation/PizzoraNavHost.kt`, `Phase8BuilderNavWiringRobolectricTest.kt`, `Phase2AuthShellMenuUiTest.kt` | Same path modified on nightly for custom-builder flows. | Builder route authority and focus restoration; no owner decision has selected a replacement. All role routes compile; nightly builder route is not silently removed. |
| UI-004 | **Deep links and result/focus restoration** — Open notification/order destinations and restore focus after cart mutations. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W2-UI-DOMAIN` | `PizzoraNavHost.kt`, `Phase7NotificationDeepLinkRobolectricTest.kt`, `NotificationsScreen.kt` | Nightly `PizzoraNavHost.kt` and notification API are present but differently wired. | Notification payload and cart edit result contracts. Deep-link and back-stack tests pass at integrated SHA. |

### Home / product discovery

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-005 | **Public categories and menu loading** — Fetch and display categories and the public menu. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W2-UI-DOMAIN` | `catalog/CustomerCatalogViewModel.kt`, `catalog/CustomerMenuScreen.kt`, `PizzoraApiClient.getPublicCategories/getPublicMenu` | Both files are in the 30-file overlap set. | Menu DTO compatibility and 2.0× font clipping in price text. Menu renders all active categories/products; 2.0× capture shows no clipping. |
| UI-006 | **Product cards, images and dietary indicators** — Display product imagery, veg marks, pricing and status. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W2-UI-DOMAIN` | `CustomerMenuScreen.kt`, `PizzoraDietaryIndicator.kt`, product image DTO usage | Nightly catalog service and DTO files are modified; image model must be reconciled. | `CatalogDto.kt` field identity and image availability state. Visual and semantic tests cover success, unavailable and missing-image states. |
| UI-007 | **Loading, empty and error presentation** — Provide reusable skeleton, empty-card and status-banner states. | `NEW` | `READY` | `P2` | `W2-UI-DOMAIN` | `PizzoraSkeletonShimmer.kt`, `PizzoraEmptyStateCard.kt`, `PizzoraStatusBanner.kt` | No direct nightly equivalent in the modified UI component set. | No external contract dependency. State components pass accessibility and 320dp/1.5x checks. |

### Pizza customization

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-008 | **Standalone pizza builder** — Let customers compose a pizza through a dedicated screen and sheet. | `REPLACED` | `NEEDS_OWNER_DECISION` | `P0` | `W0-OWNER` | `catalog/PizzaBuilderScreen.kt`, `catalog/PizzaCustomizerSheet.kt`, `Phase3PizzaBuilderRobolectricTest.kt`, `Phase8PizzaBuilderRobolectricTest.kt` | Nightly owns `pizzora-core/src/pizza_builder.rs`, `PizzaBuilderEngine.kt`, `0004_custom_pizza_builder.sql`, quote route and consumed FFI exports. | UD-01, UD-02, UD-03 details, UD-04 and UD-10 are unresolved; nightly builder remains authoritative. Owner approves one canonical builder contract and a combined parity corpus before any layer is ported. |
| UI-009 | **Builder quote preview and stale-quote guard** — Display only a server quote whose key matches current selections. | `MODIFIED` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | `PizzaBuilderScreen.kt` (`quoteKey`, `quotedKey`, `effectiveQuote`), `CheckoutQuoteViewModel.kt`, `PizzoraApiClient.quotePricing` | Nightly has `POST /api/v1/pizza-builder/quote`; UI deletes that client method and route. | UD-10 quote identity, TTL and stale response contract unresolved. One authoritative quote route, server-owned identity and fresh quote after stale rejection. |
| UI-010 | **Global cheese and sauce builder options** — Expose cheese/sauce choices with canonical identity. | `EXISTING` | `NEEDS_OWNER_DECISION` | `P0` | `W0-OWNER` | Nightly `cheese_options`, `sauce_options`, `cheese_recipes`, `sauce_recipes`; UI `0005_cheeses.sql`, `0006_sauces.sql`, `CheeseOptionDto` | Same `cheese_id`/`sauce_id` names have incompatible FK targets. | UD-03 scope direction recorded but mapping/overlay details missing. Global IDs preserved; product-specific price/availability represented only as approved non-identity overlays. |
| UI-011 | **Included, standard, removed and extra topping precedence** — Price base inclusions, defaults, removals and extras without double count. | `MODIFIED` | `NEEDS_OWNER_DECISION` | `P0` | `W0-OWNER` | `pizzora-core/src/{pricing,cart_validation}.rs`, `backend/modifiers/Phase8Modifiers.kt`, `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` | Nightly uses included free units, WHOLE/LEFT/RIGHT placement and quantity; UI uses default/zero-credit standard toppings. | UD-04 unresolved; no combined corpus or product/finance approval. Approved precedence, zero-credit behavior and no duplicate entitlement across models. |
| UI-012 | **Half-and-half configuration** — Configure left/right toppings, surcharge and separate halves. | `NEW` | `BLOCKED` | `P1` | `W5-DB-PERSISTENCE` | `0008_half_and_half.sql`, `pricing_validate_half_and_half`, `CartHalfAndHalfViewDto`, `Phase8Modifiers.kt` | Nightly stores half state on cart items and builder snapshots; UI uses config rows and JSONB arrays. | UD-02 pricing precedence, V4–V11 lineage, 10-per-half/15-distinct limits. Owner-approved arithmetic and schema path with migrated cart/order snapshots. |
| UI-013 | **Variant, crust, size, quantity and price breakdown** — Select active options and show a checked line total. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `PizzaBuilderScreen.kt`, `PizzaBuilderPricingTest.kt`, `PricingEngine` extended inputs | Nightly core supports `EXTRA_LARGE`; UI core/FFI reject it. | Size-code authority and exact-HEAD pricing parity. Active/inactive handling and totals match the approved evaluator for both legacy and UI payloads. |

### Cart

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-014 | **Cart presentation and modifier summaries** — Show cart lines, prices, availability and resolved modifiers. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W3-UI-DOMAIN` | `cart/CartScreen.kt`, `ui/components/OrderDisplayFormatters.kt`, `CartResponseDto` | `CartScreen.kt` is in the overlap set; nightly adds configuration signature/customization summary. | Nightly and UI modifier view DTOs differ. Cart renders both nightly and approved UI modifier state without stale prices. |
| UI-015 | **Add configured pizza to cart** — Insert a configured item with canonical signature and identity. | `EXISTING` | `READY_WITH_ADAPTATION` | `P1` | `W3-UI-DOMAIN` | Nightly `CartRepository.addConfiguredPizza`, `merge_duplicate_configurations_with_lookup`, `pizza_builder_compute_signature` | UI repository modifies the same path and removes bridge calls. | UD-01 signature authority and UD-11 identity policy. Create path preserves nightly signature and server-generated IDs. |
| UI-016 | **Cart item re-edit** — Edit an existing customized cart line atomically. | `NEW` | `NEEDS_OWNER_DECISION` | `P1` | `W3-UI-DOMAIN` | `CartRepository.updateCustomizedItem`, `CartViewModel`, `CartEditResult`, `resultingItemId` | No equivalent in nightly; nightly creates/merges by configuration signature. | UD-11 version/concurrency policy and builder authority. Edit returns canonical ID/version/price and preserves multi-device consistency. |
| UI-017 | **Remove with undo snapshot** — Remove an item and restore it from a captured snapshot. | `NEW` | `NEEDS_OWNER_DECISION` | `P1` | `W3-UI-DOMAIN` | `removeItemWithSnapshot`, `restoreRemovedItem`, `RemovedCartItemSnapshot`, `Phase4CartAndReEditRobolectricTest.kt` | Nightly has no durable undo contract. | UD-11 owner must choose local-only undo or durable server undo and accept process-death behavior. Undo semantics, expiry and snapshot fields match the owner decision. |
| UI-018 | **Cart merge, duplicate handling and local persistence** — Merge cart lines by approved identity in Room and server state. | `MODIFIED` | `BLOCKED` | `P1` | `W5-DB-PERSISTENCE` | `core/database/Daos.kt` (`replaceOrMergeItemWithToppings`, `CartEditMergeAction`), `Phase4CartDaoAndRepositoryTest.kt` | Nightly Room v4 uses `(cart_item_id, topping_id, placement)` and customization columns; UI remains Room v3. | UD-07 unified schema and UD-11 merge identity. Room v2/v3→v4 migration and merge tests pass with no data-loss surprise. |
| UI-019 | **Server cart validation and replacement sync** — Validate and replace cart through the API with deterministic reconciliation. | `MODIFIED` | `BLOCKED` | `P1` | `W4-API-UNIFFI` | `PizzoraApiClient.getCart/replaceCart/validateCart`, `rust/.../services/cart.rs`, `shared/.../CartDto.kt` | Both service and DTO files are overlap paths with incompatible modifier fields. | DTO identity, stale-write handling and quote/cart signature authority. Fresh full API suite passes with approved status codes and no silent price drift. |
| UI-020 | **Coupon picker and quote refresh** — Select coupons and refresh totals after cart changes. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `checkout/CouponPickerSheet.kt`, `CheckoutQuoteViewModel.kt`, `getAvailableCoupons` | Both files/paths overlap nightly changes. | UD-10 quote identity and freshness generation. Stale quote is never displayed after coupon or cart mutation. |

### Reordering

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-021 | **Reorder entry from order history** — Offer a reorder action on an existing order. | `NEW` | `NEEDS_OWNER_DECISION` | `P2` | `W4-API-UNIFFI` | `orders/OrdersScreen.kt`, `orders/OrdersViewModel.kt`, `Phase8OrdersReorderRobolectricTest.kt` | Nightly has no reorder route, DTO, service or export. | UD-12 wire naming and D9-10 breaking-change policy. Reorder action appears only where `orders:read_own` and approved feature flag permit it. |
| UI-022 | **Reorder reconstruction and unavailable reconciliation** — Return current availability and reasons without substituting items. | `NEW` | `BLOCKED` | `P1` | `W4-API-UNIFFI` | `POST /api/v1/orders/{id}/reorder`, `ReorderResponseDto`, `rust/.../db/orders.rs`, `Phase8UnavailableReconciliationTest.kt` | Nightly Rust API has no route; Ktor UI path duplicates authority. | UD-12, UD-05/UD-06 schema lineage and no-substitution rule. All unavailable reasons are surfaced and the server never mutates the cart. |
| UI-023 | **Reorder to cart population** — Insert available reconstructed items into the cart. | `NEW` | `BLOCKED` | `P2` | `W3-UI-DOMAIN` | `CartViewModel`, `Phase8ReorderCartPopulationRobolectricTest.kt`, `ReorderItemDto` | Nightly has no equivalent; UI logic depends on cart edit/reorder contracts. | UD-11 cart identity and UD-12 DTO names. Only available items are added; unavailable items remain explanatory only. |

### Checkout / orders

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-024 | **Checkout address, delivery zone and slot selection** — Collect and validate fulfillment details. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W3-UI-DOMAIN` | `checkout/CheckoutScreen.kt`, `CheckoutViewModel.kt`, `Phase15ZonesAddressesSlotsRobolectricTest.kt` | Both files overlap nightly changes; API routes exist on both sides. | Address/zone DTO compatibility and quote freshness. Fresh quote and valid address/slot required before submission. |
| UI-025 | **Checkout quote integrity and idempotency** — Bind quote to current cart and prevent stale submission. | `MODIFIED` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | `CheckoutQuoteViewModel.kt`, `Phase5CheckoutQuoteIntegrityRobolectricTest.kt`, `quoteKey/quotedKey/generation` | Nightly exposes builder quote identity; UI has no server-owned quote ID. | UD-10 unresolved; checkout idempotency hash is not a quote identity. Server-owned quote ID/generation, TTL and stale rejection approved and tested. |
| UI-026 | **Checkout submission** — Submit the order with an idempotency key. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W3-UI-DOMAIN` | `CheckoutViewModel.kt`, `PizzoraApiClient.checkout`, `Phase10CheckoutAndOrdersRobolectricTest.kt` | Nightly checkout service and DTO files are overlap paths. | DTO/cart contract parity; Razorpay behavior must not change. Exactly one order per idempotency key and no silent total change. |
| UI-027 | **Order history and detail** — List and display past and active orders. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `orders/OrdersScreen.kt`, `OrdersViewModel.kt`, `Phase6OrdersHistoryRobolectricTest.kt` | `OrdersScreen.kt` overlaps nightly changes; order DTO is overlap path. | Historical snapshot compatibility. Nightly and UI snapshots render without loss of modifier context. |
| UI-028 | **Order tracking and status timeline** — Show status steps and responsive timing text. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `OrdersScreen.kt`, `OrderDisplayFormatters.kt`, `Phase12OrderTrackingRobolectricTest.kt` | Nightly order state API is present; UI changes timeline presentation. | Status contract and 320dp/1.5x behavior. Tracking tests pass at small-screen and large-font settings. |
| UI-029 | **Razorpay payment sheet, status and retry UI** — Display payment status and retry affordance without changing gateway behavior. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W3-UI-DOMAIN` | `RazorpayPaymentSheet.kt`, `Phase11PaymentsRobolectricTest.kt`, `Phase6PaymentSheetRobolectricTest.kt` | Nightly payment routes and status API are present; no release/production proof exists. | No real capture/refund; preserve `latestAttempt?.amountPaise ?: order.totalPaise` and `retry.enabled=false` semantics. Payment tests green with no live gateway mutation and no behavior change. |
| UI-030 | **Notifications inbox and deep links** — Show notifications, mark read and navigate to related orders. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `NotificationsScreen.kt`, `Phase7NotificationDeepLinkRobolectricTest.kt`, notification API client methods | Nightly notification routes exist; UI navigation path overlaps. | Notification payload identity and read-state API. Read/all-read/deep-link tests pass at integrated SHA. |

### Authentication / account

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-031 | **Authentication screens and session flow** — Register, verify, login, refresh, logout and reset password. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W2-UI-DOMAIN` | `auth/AuthScreens.kt`, `Phase2AuthShellMenuUiTest.kt`, `PizzoraApiClient` auth methods | Nightly auth API unchanged from base; UI changes navigation/resource wiring. | UD-09 Better Auth path is unresolved; no claim of preserved external identity. Session flow unchanged and no Better Auth claim is made without owner evidence. |
| UI-032 | **Customer profile and account UI** — View and edit profile and account state. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P2` | `W3-UI-DOMAIN` | `profile/CustomerProfileScreen.kt`, `Phase7ProfileNotificationsUpdatesRobolectricTest.kt` | Nightly profile API exists; UI screen is a changed UI file. | User profile DTO parity. Profile update and role display tests pass. |
| UI-033 | **Update checker and version metadata display** — Check for updates and present version information. | `MODIFIED` | `DEFERRED` | `P2` | `DEFERRED` | `update/UpdateScreens.kt`, `Phase7ProfileNotificationsUpdatesRobolectricTest.kt` | Nightly has no equivalent UI change; known defect displays local default `1.0` as older than release `v0.6.1`. | Version metadata source and exact code/tag alignment missing. Do not port until version metadata is aligned and verified on-device. |

### Android persistence

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-034 | **Nightly Room v4 builder schema preservation** — Retain nightly local customization columns and placement primary key. | `EXISTING` | `NEEDS_OWNER_DECISION` | `P0` | `W5-DB-PERSISTENCE` | Nightly `PizzoraDatabase.kt` v4, `MIGRATION_3_4`, `Entities.kt` placement/quantity | UI rolls `PizzoraDatabase.kt` back to v3 and removes those fields/columns. | UD-07 unresolved; documented `4.json` is absent at both refs. Nightly v4 schema is not removed and an exported `4.json` exists before migration work. |
| UI-035 | **Unified Room schema and migration path** — Define one forward path with tested local-data behavior. | `NEW` | `BLOCKED` | `P0` | `W5-DB-PERSISTENCE` | No unified schema exists; UI `Daos.kt` adds edit/restore methods without a version increase. | Nightly v4 vs UI v3 is a critical schema inversion. | UD-07 and UD-11 owner data-loss policy; no exact-SHA migration proof. Room v2/v3→v4 tests pass and owner accepts any destructive fallback. |

### Shared Rust / UniFFI

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-036 | **Rust core modifier pricing and validation** — Evaluate product-scoped modifiers in Rust core. | `NEW` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | `pizzora-core/src/{pricing,cart_validation,error,lib}.rs`, `phase8_golden_parity_tests.rs`, golden vectors | UI removes nightly `pizza_builder.rs` and its reexports; size set loses `EXTRA_LARGE`. | UD-01–UD-04, UD-10 and combined corpus unresolved. One evaluator passes nightly and UI vectors with approved precedence. |
| UI-037 | **Rust API route and DTO convergence** — Reconcile router, services, DTOs and API tests. | `MODIFIED` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | `rust/.../router.rs`, `dto.rs`, `services/{cart,catalog,checkout,owner,pricing,reporting}.rs`, `pg18_*` tests | Nightly builder/owner global routes versus UI reorder/product-scoped routes. | UD-10, UD-12 and D9-10 breaking-change policy. Signed route/DTO matrix and full API suite green at the integrated SHA. |
| UI-038 | **UniFFI Phase 8 exports** — Expose modifier pricing, validation, availability and reorder helpers. | `NEW` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | Six exports at `pizzora-uniffi/src/lib.rs:818,837,850,927,1346,1467` | No Android source references any of the six exports in snake_case or Kotlin form. | Single regeneration point, error-detail flattening and UD-01 symbol set unresolved. Exports are regenerated once and either consumed or explicitly recorded as unused under owner approval. |
| UI-039 | **Nightly UniFFI builder exports and bridge preservation** — Keep consumed builder signature/evaluation symbols. | `REPLACED` | `BLOCKED` | `P0` | `W4-API-UNIFFI` | Nightly `pizza_builder_compute_signature`, `pizza_builder_evaluate`; `UniffiRustDomainBridge.kt` overrides | UI removes both exports and bridge overrides. | UD-01; no owner approval to replace nightly builder. No consumed symbol is removed without an explicit owner decision and regenerated binding proof. |
| UI-040 | **Kotlin backend Phase 8 parity** — Maintain temporary Ktor parity for modifiers and reorder. | `NEW` | `DEFERRED` | `P2` | `DEFERRED` | 17 backend source/test files; `Phase8FeatureFlags.kt`, `Phase8Modifiers.kt`, `OrdersRoutes.kt` | Nightly backend is Rust-authoritative; Ktor is unchanged from base on nightly. | UD-08 unresolved; Ktor retirement is not authorized. Frozen parity only; no new Ktor authority and no retirement before staging evidence. |
| UI-041 | **SQLx V4–V11 reissue** — Reissue UI schema changes without breaking nightly V4. | `NEW` | `BLOCKED` | `P0` | `W5-DB-PERSISTENCE` | UI `0004_product_toppings.sql` through `0011_modifier_indexes.sql`; nightly `0004_custom_pizza_builder.sql` | Two V4 files with different bytes; UI V9 duplicates `cart_items.cheese_id`/`sauce_id` with different FK targets. | UD-05 unapproved, UD-06 unresolved, UD-03 mapping/overlay details missing, V17 not ready. Only an owner-approved `0012`–`0019` sequence with corrected V17 may be created in a later phase; renumbering never repairs applied UI V4–V11. |
| UI-042 | **Applied migration-history evidence gate** — Prove which lineage each real environment applied. | `UNVERIFIED` | `BLOCKED` | `P0` | `W0-OWNER` | `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, `qa-artifacts/phase8/migrations/**` | Railway/production records do not prove config applied, pre-deploy success, history rows or schema state. | Owner/DBA evidence for Railway staging, `bubbly-peace` production, fresh DB, backups/restores and manual changes. Read-only history report exists for every non-local environment before UD-05 implementation. |

### Quality / accessibility

| ID | Feature / user purpose | Status | Readiness | Priority | Proposed wave | Source evidence | Nightly counterpart / conflict | Dependencies, gaps and acceptance criteria |
|---|---|---|---|---|---|---|---|---|
| UI-043 | **Accessibility, responsive layout and reduced motion** — Preserve semantics, focus, keyboard and large-text behavior. | `NEW` | `READY` | `P1` | `W2-UI-DOMAIN` | `LocalReducedMotion.kt`, `PizzoraDesignSystemTest.kt`, `Phase6PaymentSheetRobolectricTest.kt`, 320dp/1.5x and 2.0× evidence | Nightly behavior is not fully validated for these UI changes. | No new owner decision; 2.0× menu defect must be fixed. Semantics, focus and responsive tests pass at integrated SHA. |
| UI-044 | **Automated regression suites** — Run Android, Kotlin, Rust and cross-backend checks on the integrated tree. | `MODIFIED` | `READY_WITH_ADAPTATION` | `P1` | `W6-VALIDATION` | 27 changed Android test files, 7 changed backend test files, Rust unit/contract/golden suites | Nightly full tier passed at `29c7916`; UI fast tier skipped Android, DB, parity, Docker and release stages. | Full nightly gates restored; exact-SHA evidence required. Fresh full tier green at the integration SHA; no cached-only success claimed. |
| UI-045 | **CI/release governance preservation** — Protect validation, promotion, tagging and publication controls. | `EXISTING` | `NEEDS_OWNER_DECISION` | `P0` | `W0-OWNER` | Nightly terminal gates, promotion workflow, tag ruleset, `environment: production` bindings | UI lacks these controls and contains only a supplementary emulator workflow/env templates. | Owner must not accept CI weakening; templates are not proof of applied config. All nightly gates and protections remain active; no release or deployment action in Phase 1. |
| UI-046 | **QA evidence and phase documentation** — Retain historical captures/reports with explicit provenance. | `PARTIALLY_IMPLEMENTED` | `DEFERRED` | `P3` | `DEFERRED` | 756 `qa-artifacts/**` files and 17 UI-phase docs | Nightly lacks this evidence set; some reports contain stale SHAs and conflicting gate statements. | Supersession labels and evidence-provenance cleanup. No artifact silently rewrites a gate; superseded material remains clearly marked. |

## 3. Inventory totals

### Status

| Status | Count |
|---|---:|
| `EXISTING` | 5 |
| `MODIFIED` | 23 |
| `NEW` | 14 |
| `PARTIALLY_IMPLEMENTED` | 1 |
| `REPLACED` | 2 |
| `UNVERIFIED` | 1 |
| **Total** | **46** |

### Readiness

| Readiness | Count |
|---|---:|
| `BLOCKED` | 14 |
| `DEFERRED` | 3 |
| `NEEDS_OWNER_DECISION` | 9 |
| `READY` | 2 |
| `READY_WITH_ADAPTATION` | 18 |
| **Total** | **46** |

### Priority

| Priority | Count |
|---|---:|
| `P0` | 15 |
| `P1` | 17 |
| `P2` | 13 |
| `P3` | 1 |
| **Total** | **46** |

### Proposed wave

| Proposed wave | Count |
|---|---:|
| `DEFERRED` | 3 |
| `W0-OWNER` | 6 |
| `W1-FOUNDATION` | 1 |
| `W2-UI-DOMAIN` | 7 |
| `W3-UI-DOMAIN` | 14 |
| `W4-API-UNIFFI` | 9 |
| `W5-DB-PERSISTENCE` | 5 |
| `W6-VALIDATION` | 1 |
| **Total** | **46** |

## 4. API and wire-contract dependency surface

Direct router inspection, not documentation inference, produced the following material deltas.

| Surface | UI ref | Nightly ref | Compatibility result |
|---|---|---|---|
| Reorder endpoint | `POST /api/v1/orders/{id}/reorder` added in `rust/.../router.rs`; Ktor `post("/{id}/reorder")` added; `PizzoraApiClient.reorderOrder` added | absent | UI-only capability; read-only reconstruction, requires `orders:read_own`, gated by `PIZZORA_FEATURE_REORDER` in Rust |
| Custom-builder quote | client `previewCustomPizza` and route `POST /api/v1/pizza-builder/quote` removed | route and `PizzaBuilderQuoteRequest/Response` present and consumed | direct replacement of nightly capability; conflicts with UD-01 and UD-10 |
| Owner modifier administration | no owner size-rule/cheese/sauce routes | `GET/PATCH /api/v1/owner/size-rules`, `GET/POST/PATCH /api/v1/owner/cheeses`, `GET/POST/PATCH /api/v1/owner/sauces` | nightly global catalog routes would be lost; UD-03 scope says global identity remains canonical |
| `CartItemInputDto` | `cheese_id`, `sauce_id`, `standard_topping_ids`, `half_and_half_config_id`, left/right topping arrays | `extra_cheese`, `extra_sauce`, `is_half_and_half`, right product/variant/sauce, `removed_included_topping_ids`, `topping_selections` with placement/quantity | same name, incompatible semantics; no compatibility layer approved |
| `CheeseOptionDto` / `SauceOptionDto` | `product_id`, `extra_price_paise`, `sort_order`, `is_active` | global `extra_price_paise`, `extra_cheese_price_paise`/`extra_sauce_price_paise`, `supports_extra`, `is_vegan`, `is_active` | same names with different identity and pricing fields |
| Reorder DTO wire names | camelCase `orderItemId`, `productId`, `halfAndHalfConfigId`, `canReorder`; serialization test asserts them | absent | inconsistent with snake_case DTOs; UD-12 and `D9-10` unresolved |
| UniFFI error shape | core errors flattened into `UniffiDomainError::Domain.detail` | same flattening for shared errors | structured error codes are not preserved across FFI; acceptance must test detail strings |

## 5. Required conflict analysis

| Conflict | Evidence | Phase 1 disposition |
|---|---|---|
| Pizza-builder authority | Nightly owns `pizzora-core/src/pizza_builder.rs`, `PizzaBuilderEngine.kt`, V4 builder schema, quote route and consumed FFI exports; UI owns a different Compose builder and removes the nightly engine/exports. | Nightly remains authoritative. `UI-008` is `NEEDS_OWNER_DECISION`; `UI-039` is `BLOCKED`. Do not select or implement a replacement builder in Phase 1. |
| Global vs product-specific modifiers | Nightly global `cheese_options`/`sauce_options`, recipes and `cart_items` FKs; UI per-product `cheeses`/`sauces` and `0009` FKs to those tables. | Preserve global identity. Product-specific price/availability must be a non-identity overlay only after UD-03 mapping evidence and approval. |
| Pricing authority | Nightly builder uses max-delta half surcharge, split sauces, half-price placement and recipe scaling; UI uses averaged halves with fixed surcharge and zero-credit standard toppings. | `UI-011`, `UI-012`, `UI-036` are blocked pending UD-02/UD-04 and a combined vector corpus. |
| Cart edit/undo | UI adds `updateCustomizedItem`, `removeItemWithSnapshot`, `restoreRemovedItem`, DAO merge/cap logic and `resultingItemId`; nightly adds configured-pizza add and signature merge. | `UI-016`–`UI-019` require UD-11 version/identity policy and UD-07 schema decision. Local-only versus durable undo is an owner choice. |
| Reorder | UI adds Rust and Ktor routes, DTOs, DB reconstruction, Android client and no-substitution reconciliation; nightly has none. | Do not port as new Ktor authority. Rust route/DTO shape requires UD-12 and route-matrix approval. |
| API contracts | 18 Rust/shared overlap files; same-named DTOs with incompatible fields; nightly-only builder/owner routes; UI-only reorder route. | No silent replacement. Signed route/DTO matrix, serialization tests and full API suite required. |
| UniFFI | Nightly: 19 free exports including two consumed builder functions. UI: 23 free exports, removes the two builder exports and adds six modifier/reorder exports with no Android consumer. | One regeneration point only. Preserve consumed symbols unless owner approves replacement; wire or explicitly defer new exports. |
| Room / SQLx / Flyway | Nightly Room v4 versus UI v3; two SQLx V4 files; UI V9 duplicates cheese/sauce columns with different FKs; Flyway V1–V3 identical and immutable. | Blocked by UD-05/UD-06/UD-07. Renumbering is not a repair for applied, mixed, failed, unknown or manually modified history. Corrected V17 must not add or retarget `cart_items.cheese_id`/`sauce_id`. |
| Governance / CI | Nightly has terminal gates, exact-SHA checks, promotion workflow, tag ruleset and production environments; UI fast CI skips Android, DB, parity, Docker and release stages. | All weakening is `GOVERNANCE_SENSITIVE`. Preserve nightly controls; no CI/release/deployment change in Phase 1. |
| Dual backend ownership | UI Phase 8 adds 17 Ktor source/test files; nightly keeps Ktor unchanged and Rust is the selected authority. | Ktor files are `BACKEND_CONFLICT`/`DEFER`; frozen parity only, no retirement and no new authority. |

## 6. Owner decisions, gates and deferred work

| Decision | Current status from `docs/OWNER_ARCHITECTURE_DECISIONS.md` | Phase 1 effect |
|---|---|---|
| UD-01 | RECOMMENDED — OWNER APPROVAL REQUIRED | Layered unified builder is only a recommendation; builder UI/FFI/core port is blocked. |
| UD-02 | UNRESOLVED — MORE EVIDENCE REQUIRED | Half-and-half pricing blocked; no surcharge policy selected. |
| UD-03 | Scope direction DECIDED — EVIDENCE SUPPORTED; overall UNRESOLVED — MORE EVIDENCE REQUIRED | Global cheese/sauce identity preserved; mapping/overlay evidence still required. |
| UD-04 | UNRESOLVED — MORE EVIDENCE REQUIRED | Topping precedence and zero-credit behavior blocked. |
| UD-05 | RECOMMENDED — OWNER APPROVAL REQUIRED | V12–V19 design is review-ready but unapproved; no migration file created. |
| UD-06 | UNRESOLVED — MORE EVIDENCE REQUIRED | Owner/DBA evidence blocks UD-05 and any applied-history claim. |
| UD-07 | UNRESOLVED — MORE EVIDENCE REQUIRED | Unified Room schema, v4 export and data-loss policy blocked. |
| UD-08 | BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED | Ktor remains frozen parity; no new authority or retirement. |
| UD-09 | BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED | No Better Auth preservation claim; production cutover remains blocked. |
| UD-10 | UNRESOLVED — MORE EVIDENCE REQUIRED | Quote identity, TTL and stale response blocked. |
| UD-11 | RECOMMENDED — OWNER APPROVAL REQUIRED | Cart identity/versioning foundation recommended; undo durability choice still owner-held. |
| UD-12 | UNRESOLVED — MORE EVIDENCE REQUIRED | Reorder camelCase exception and breaking-change policy blocked. |
| UD-13 | BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED | No production cutover, Ktor retirement or protected-data disposition. |

Explicitly deferred in Phase 1: `UI-008` builder authority implementation, `UI-012` half-and-half schema/pricing, `UI-016`–`UI-019` final cart semantics, `UI-022`–`UI-023` reorder port, `UI-025` quote identity, `UI-033` update-version defect, `UI-035` unified Room migration, `UI-036`–`UI-041` Rust/API/UniFFI/SQLx implementation, `UI-040` Ktor parity expansion, and `UI-046` evidence rewrites. Full inventory/recipe redesign, Ktor retirement, staging cutover and production release remain outside Phase 1.

## 7. Phase 1 acceptance boundary

- This matrix and `docs/UI_INTEGRATION_FILE_OWNERSHIP.md` are the only new repository files from Phase 1.
- The optional `docs/UI_INTEGRATION_API_DEPENDENCIES.md` was not needed; API dependencies are recorded in Section 4.
- No source file, migration, generated binding, DTO, workflow, deployment config, database or production system was changed, migrated, generated, executed against a database, or deployed; source was read only for inspection.
- No branch was created or switched; no merge, cherry-pick, rebase, stage, commit, push, PR, deployment or approval occurred.
- Phase 2 remains blocked pending owner review of this inventory and closure of the P0 gates.
