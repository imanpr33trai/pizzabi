# PIZZORA — Phase 1 UI Integration File Ownership

Status: **INVENTORY CLASSIFIED — OWNER REVIEW REQUIRED**
Phase: **Phase 1 documentation only.** No file from the source tree was ported, edited, migrated, generated, tested against a database, or deployed.
Date: 2026-11-30

## 1. Scope and evidence basis

| Item | Verified value |
|---|---|
| Repository root | `/workspace/pizzabi` |
| Working branch | `ui-ux-changes` |
| UI source HEAD | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Nightly integration baseline | `origin/nightly` = `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Local nightly representation | `integration/nightly-ui-ux-phased` = `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Merge base | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |
| Divergence (`nightly...ui-ux-changes`) | `19 43` |
| Merge-base-to-UI changed files | 915 |
| Merge-base-to-nightly changed files | 64 |
| Direct tree difference | 949 files |
| Paths changed on both sides | 30 |
| UI-side change types | 841 added, 73 modified, 1 deleted |

Source inventory was produced with `git diff --name-status f0da67a8f3d986b96867e789afbe5f9b8117c70b..ui-ux-changes`. Target-path state was determined with ref-qualified `git rev-parse <ref>:<path>` / `git cat-file -e`, without switching branches. `overlap = yes` means the path is also changed from the merge base to `origin/nightly`.

## 2. Exact classification and treatment vocabulary

Every one of the 915 changed UI-side files receives exactly one primary class and one treatment. Class is the integration authority/dependency; treatment is the proposed Phase 1 disposition. A grouped exclusion is still an exact assignment to every path in that group.

| Class | Meaning used in this inventory |
|---|---|
| `UI_ONLY` | Pure Compose/UI resource, test, artifact, or documentation with no executable API, Room, Rust/UniFFI, or backend authority. |
| `UI_ANDROID_DOMAIN` | Android screen, ViewModel, navigation, or app-state code that owns UI behavior; contract dependencies may be adapted but are not defined here. |
| `API_DEPENDENT` | Code that defines or directly calls HTTP routes, wire DTOs, or API service behavior. |
| `RUST_UNIFFI_DEPENDENT` | Rust core/UniFFI surface, generated-binding build support, goldens, or domain-bridge wiring. |
| `DATABASE_DEPENDENT` | Room/SQLx/Flyway schema, DAO, migration, migrator, or persistence behavior. |
| `BACKEND_CONFLICT` | Ktor backend implementation or test that duplicates nightly Rust authority. |
| `GOVERNANCE_SENSITIVE` | CI, release, publishing, dependency-verification, or deployment-control material. |
| `UNCLEAR` | Reserved for paths where source evidence is insufficient; count is zero here. |

| Treatment | Meaning used in this inventory |
|---|---|
| `PORT` | No known blocker; may be carried forward as UI-only behavior after ordinary review. |
| `ADAPT` | Carry forward only after reconciling with nightly behavior or overlapping source. |
| `DEFER` | Do not port until the named owner decision, evidence gate, or architecture work closes. |
| `EXCLUDE` | Evidence, tooling, documentation, or obsolete artifact that is not integration source; do not port its deletion or content as a feature. |
| `INVESTIGATE` | Reserved for a file requiring separate investigation before treatment; count is zero here. |

## 3. Totals

### 3.1 Individually classified integration files (129)

| Class | Count | Treatment | Count |
|---|---:|---|---:|
| `UI_ONLY` | 15 | | |
| `UI_ANDROID_DOMAIN` | 21 | | |
| `API_DEPENDENT` | 39 | | |
| `RUST_UNIFFI_DEPENDENT` | 16 | | |
| `DATABASE_DEPENDENT` | 15 | | |
| `BACKEND_CONFLICT` | 17 | | |
| `GOVERNANCE_SENSITIVE` | 6 | | |
| `UNCLEAR` | 0 | | |

| | | `PORT` | 15 |
| | | `ADAPT` | 41 |
| | | `DEFER` | 71 |
| | | `EXCLUDE` | 2 |
| | | `INVESTIGATE` | 0 |

### 3.2 All 915 changed UI-side files, including grouped exclusions

| Group | Files | Class applied to every file | Treatment applied to every file |
|---|---:|---|---|
| Individually classified integration files | 129 | varies per Section 4 | varies per Section 4 |
| `qa-artifacts/**` | 756 | `UI_ONLY` | `EXCLUDE` |
| `docs/**` UI-phase reports/plans | 17 | `UI_ONLY` | `EXCLUDE` |
| `.opencode/agents/*.md` | 12 | `UI_ONLY` | `EXCLUDE` |
| `.opencode/opencode.jsonc` | 1 | `GOVERNANCE_SENSITIVE` | `EXCLUDE` |
| **Total** | **915** | | |

Derived all-file class totals: `UI_ONLY` 800, `UI_ANDROID_DOMAIN` 21, `API_DEPENDENT` 39, `RUST_UNIFFI_DEPENDENT` 16, `DATABASE_DEPENDENT` 15, `BACKEND_CONFLICT` 17, `GOVERNANCE_SENSITIVE` 7, `UNCLEAR` 0. Derived treatment totals: `PORT` 15, `ADAPT` 41, `DEFER` 71, `EXCLUDE` 788, `INVESTIGATE` 0.

## 4. Full per-file classification manifest (915)

This manifest lists every changed UI-side path exactly once with its class and treatment. The first 129 rows are individually assessed integration files; the remaining rows are the grouped exclusions summarized in Section 5.

Target status values are relative to `ui-ux-changes` and `origin/nightly`: `UI-only added` means nightly has no path, `modified` means both trees contain different blobs, and `nightly-only (UI deleted)` means the UI branch deletes a path nightly retains.

| Path | UI change | Target status at nightly | Overlap | Class | Treatment | Feature | Evidence / disposition |
|---|---|---|---|---|---|---|---|
| `.github/workflows/phase4-android-emulator-qa.yml` | A | UI-only added | no | `GOVERNANCE_SENSITIVE` | `DEFER` | QA-SEC | Supplementary emulator workflow; all recorded runs failed; nightly authoritative gates must be preserved. |
| `.opencode/agents/android-qa.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/android-ui.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/backend.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/git-docs.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/phase5-architect.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/phase5-contract.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/phase5-qa.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/phase5-state.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/phase5-ui.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/qa-coordinator.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/reviewer.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/agents/test-engineer.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `.opencode/opencode.jsonc` | A | UI-only added | no | `GOVERNANCE_SENSITIVE` | `EXCLUDE` | GOV | Local tooling config; removed committed literal key in favor of OPENCODE_UNLIMITED_PROXY_API_KEY; not app integration source. |
| `app/build.gradle.kts` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `ADAPT` | BUILD | Desugaring/lint scope for UniFFI and debug API-base override. |
| `app/lint.xml` | A | UI-only added | no | `RUST_UNIFFI_DEPENDENT` | `ADAPT` | BUILD | Generated UniFFI lint exclusion. |
| `app/src/main/java/com/example/auth/AuthScreens.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | AUTH | Auth UI shell; no direct contract marker. |
| `app/src/main/java/com/example/cart/CartRepository.kt` | M | modified | yes | `DATABASE_DEPENDENT` | `ADAPT` | CART | Cart edit/undo/reorder plus Room DAO merge and API replacement. |
| `app/src/main/java/com/example/cart/CartScreen.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | CART | Cart presentation, edit/undo affordances and sticky dock. |
| `app/src/main/java/com/example/cart/CartViewModel.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | CART | Cart mutation state and reconciliation. |
| `app/src/main/java/com/example/catalog/CustomerCatalogViewModel.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | HOME | Catalog loading and UI state. |
| `app/src/main/java/com/example/catalog/CustomerMenuScreen.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | HOME | Menu discovery and price presentation; known 2.0x clipping defect. |
| `app/src/main/java/com/example/catalog/PizzaBuilderScreen.kt` | A | UI-only added | no | `UI_ANDROID_DOMAIN` | `DEFER` | BLD | Standalone builder UI; conflicts with nightly builder authority. |
| `app/src/main/java/com/example/catalog/PizzaCustomizerSheet.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `DEFER` | BLD | Customizer sheet; conflicts with nightly builder authority. |
| `app/src/main/java/com/example/checkout/CheckoutQuoteViewModel.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | CHK | Quote freshness/generation state; UD-10 unresolved. |
| `app/src/main/java/com/example/checkout/CheckoutScreen.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | CHK | Checkout UI; domain bridge quote formatting. |
| `app/src/main/java/com/example/checkout/CheckoutViewModel.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | CHK | Address/zone/slot/checkout orchestration. |
| `app/src/main/java/com/example/checkout/CouponPickerSheet.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | CHK | Coupon selection UI. |
| `app/src/main/java/com/example/core/database/Daos.kt` | M | modified | no | `DATABASE_DEPENDENT` | `ADAPT` | ROOM | Transactional edit/merge/undo DAO changes; Room V3. |
| `app/src/main/java/com/example/core/di/AppContainer.kt` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `ADAPT` | FFI | Wires API, Room and domain bridge; removes nightly builder overrides. |
| `app/src/main/java/com/example/core/network/PizzoraApiClient.kt` | M | modified | yes | `API_DEPENDENT` | `ADAPT` | API | Adds reorder call and removes pizza-builder quote call. |
| `app/src/main/java/com/example/navigation/PizzoraNavHost.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | NAV | Builder/cart/reorder/deep-link wiring; overlap path. |
| `app/src/main/java/com/example/notifications/NotificationsScreen.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | NOTIF | Notification inbox and deep-link UX. |
| `app/src/main/java/com/example/orders/OrdersScreen.kt` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | ORD | Order history/preview/reorder reconciliation UI. |
| `app/src/main/java/com/example/orders/OrdersViewModel.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | ORD | Order previews, payment status and reorder mapping. |
| `app/src/main/java/com/example/orders/RazorpayPaymentSheet.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | PAY | Payment sheet UI; preserve Razorpay behavior. |
| `app/src/main/java/com/example/profile/CustomerProfileScreen.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | ACCT | Profile/account UI. |
| `app/src/main/java/com/example/ui/components/LocalReducedMotion.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/OrderDisplayFormatters.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraConfirmationDialog.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraDietaryIndicator.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraEmptyStateCard.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraSkeletonShimmer.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraStatusBanner.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/components/PizzoraStickyActionDock.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/theme/Color.kt` | M | modified | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/theme/Theme.kt` | M | modified | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/ui/theme/Type.kt` | M | modified | no | `UI_ONLY` | `PORT` | QUAL | Pure Compose/design-system component; no external contract dependency. |
| `app/src/main/java/com/example/update/UpdateScreens.kt` | M | modified | no | `UI_ANDROID_DOMAIN` | `ADAPT` | QUAL | Update UX with known version-metadata display defect. |
| `app/src/main/res/values/phase6_payment_strings.xml` | A | UI-only added | no | `UI_ANDROID_DOMAIN` | `PORT` | PAY | Payment strings; additive resource file. |
| `app/src/main/res/values/strings.xml` | M | modified | yes | `UI_ANDROID_DOMAIN` | `ADAPT` | I18N | Large resource overlap; includes menu price string and builder/cart/reorder copy. |
| `app/src/test/java/com/example/Phase10CheckoutAndOrdersRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase11PaymentsRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase12OrderTrackingRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase15ZonesAddressesSlotsRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase18SecurityRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase19EndToEndRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase5CheckoutQuoteIntegrityRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase5RoomAndUiRobolectricTest.kt` | M | modified | no | `DATABASE_DEPENDENT` | `DEFER` | ROOM | Room-backed test; schema path unresolved by UD-07. |
| `app/src/test/java/com/example/Phase6OrderTrackingRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase6OrdersHistoryRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase6PaymentSheetRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase7CartAndMenuRobolectricTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase7NotificationDeepLinkRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/Phase7ProfileNotificationsUpdatesRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/RazorpayCheckoutIntegrationTest.kt` | M | modified | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/cart/Phase4CartAndReEditRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `ADAPT` | TEST | Robolectric/integration test using mocked HTTP or contract DTOs; re-run required on nightly base. |
| `app/src/test/java/com/example/cart/Phase4CartDaoAndRepositoryTest.kt` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | ROOM | Room-backed test; schema path unresolved by UD-07. |
| `app/src/test/java/com/example/cart/Phase8BuilderCartViewModelRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | BLD | Phase 8 builder/reorder test; blocked by UD-01/UD-05/UD-12. |
| `app/src/test/java/com/example/catalog/Phase3PizzaBuilderRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | BLD | Phase 8 builder/reorder test; blocked by UD-01/UD-05/UD-12. |
| `app/src/test/java/com/example/catalog/Phase8PizzaBuilderRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | BLD | Phase 8 builder/reorder test; blocked by UD-01/UD-05/UD-12. |
| `app/src/test/java/com/example/catalog/PizzaBuilderPricingTest.kt` | A | UI-only added | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | BLD | Domain-bridge pricing parity test; builder authority unresolved. |
| `app/src/test/java/com/example/navigation/Phase8BuilderNavWiringRobolectricTest.kt` | A | UI-only added | no | `UI_ANDROID_DOMAIN` | `DEFER` | NAV | Builder navigation wiring; blocked by builder authority. |
| `app/src/test/java/com/example/orders/Phase8OrdersReorderRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | BLD | Phase 8 builder/reorder test; blocked by UD-01/UD-05/UD-12. |
| `app/src/test/java/com/example/orders/Phase8ReorderCartPopulationRobolectricTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | BLD | Phase 8 builder/reorder test; blocked by UD-01/UD-05/UD-12. |
| `app/src/test/java/com/example/ui/OrderDisplayFormattersTest.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure UI/design-system regression test. |
| `app/src/test/java/com/example/ui/Phase2AuthShellMenuUiTest.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure UI/design-system regression test. |
| `app/src/test/java/com/example/ui/PizzoraDesignSystemTest.kt` | A | UI-only added | no | `UI_ONLY` | `PORT` | QUAL | Pure UI/design-system regression test. |
| `backend/src/main/kotlin/com/pizzora/backend/Application.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/cart/CartService.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/catalog/CatalogService.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/core/config/AppConfig.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/core/config/Phase8FeatureFlags.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/modifiers/Phase8Modifiers.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/orders/OrderService.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/orders/OrdersRoutes.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/main/kotlin/com/pizzora/backend/pricing/PricingService.kt` | M | modified | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8GoldenVectorFullParityTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8HistoricalOrderDisplayTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8ModifierPersistenceTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8PricingParityTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8ReorderApiTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8TestSupport.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `backend/src/test/kotlin/com/pizzora/backend/Phase8UnavailableReconciliationTest.kt` | A | UI-only added | no | `BACKEND_CONFLICT` | `DEFER` | KTOR | Ktor parity implementation/test; nightly Rust backend is authoritative and Ktor retention/retirement is unresolved (UD-08). |
| `docs/PHASE4_CI_EMULATOR_QA.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE4_EMULATOR_QA_HANDOFF.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE4_QA_RECOVERY_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE5_CHANGES_AND_VERIFICATION_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE5_IMPLEMENTATION_PROGRESS_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE6_IMPLEMENTATION_PROGRESS_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE7_IMPLEMENTATION_PROGRESS_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE7_READINESS_ASSESSMENT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE8_BACKEND_CONTRACT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE8_IMPLEMENTATION_PROGRESS_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE8_READINESS_ASSESSMENT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE9_READINESS_ASSESSMENT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/PHASE9_SCOPE_DECISION.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `docs/design/custom-pizza-builder-ui-ux-plan.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `gradle/libs.versions.toml` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `ADAPT` | BUILD | Desugaring dependency for UniFFI/Android API 24. |
| `gradle/verification-metadata.dryrun.xml` | D | nightly-only (UI deleted) | no | `GOVERNANCE_SENSITIVE` | `EXCLUDE` | BUILD | UI deletes this dependency-verification artifact; nightly retains it. Do not port the deletion. |
| `gradle/verification-metadata.xml` | M | modified | no | `GOVERNANCE_SENSITIVE` | `ADAPT` | BUILD | Dependency-verification additions; must be reviewed with nightly governance. |
| `infra/.env.production.example` | A | UI-only added | no | `GOVERNANCE_SENSITIVE` | `DEFER` | GOV | Environment template only; no proof configuration was applied; preserve nightly production protections. |
| `infra/.env.railway.example` | A | UI-only added | no | `GOVERNANCE_SENSITIVE` | `DEFER` | GOV | Environment template only; no proof configuration was applied; preserve nightly production protections. |
| `infra/.env.rust-staging.example` | A | UI-only added | no | `GOVERNANCE_SENSITIVE` | `DEFER` | GOV | Environment template only; no proof configuration was applied; preserve nightly production protections. |
| `public/implementation_plan.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Planning evidence with stale phase/gate provenance; not executable integration source. |
| `qa-artifacts/phase4/investigation/inv_01_current.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_02_coupon_sheet.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_03_coupon_sheet.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_04_menu.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_05_menu.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_06_cart_fresh.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/investigation/inv_07_update_dialog.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/p4_cart_items_coupon_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/p4_cart_items_coupon_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase4/p4_coupons_grouped_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/delayed_quote_proxy_log.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/final_gradle.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/git_diff_check.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/phase5_targeted_rerun.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/stale_quote_resolved_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/stale_quote_updating_total_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/talkback_delivery_traversal.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/evidence/verification_summary.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_add_address_dialog_inline_errors_light_360dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_below_min_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_below_min_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_order_review_fresh_quote_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_order_review_fresh_quote_light_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_stale_quote_resolved_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_stale_quote_updating_total_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/p5_checkout_tablet_split_light_840dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/README.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_add_address_dialog_inline_errors_light_360dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_checkout_below_min_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_checkout_below_min_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_checkout_order_review_fresh_quote_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_checkout_order_review_fresh_quote_light_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase5/superseded/p5_checkout_tablet_split_light_840dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/a11y_focused_test_summary.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_full_suite_forced_after_a11y.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_regression.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_regression_forced.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_regression_rerun.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_regression_verified.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_unit_suite_summary.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_verification_after_a11y.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/final_verification_summary.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/findings.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/git_diff_check.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/git_diff_check_final.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/independent_findings_closure.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/independent_full_regression.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/independent_implementation_review.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_after_dialog_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_cancel_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_dialog_probe2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_dialog_probe3_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_dialog_probe4_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_dialog_probe5_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_dialog_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_a11y_enabled_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_cancel_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_cancel_dialog_refund_disclosure_dark_360dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_cancel_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_cancel_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_cart_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_celebration_probe2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_celebration_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_after_fix2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_after_fix_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_after_retry2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_after_retry_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_checkout_scroll_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_dark_cel_cart_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_dark_cel_checkout0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_dark_cel_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_dark_cel_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_dark_cel_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_detail_before_scroll_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_detail_scroll1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_diag_warn_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_diag_warn_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_diag_warn_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_diag_warn_nav2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_expired_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_expired_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_expired_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_login_filled_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_login_probe2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_login_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_order_detail_stepper_celebration_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_order_detail_stepper_celebration_light_412dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_order_detail_stepper_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_order_detail_stepper_light_412dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_orders_active_past_tabs_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_orders_active_past_tabs_light_320dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_orders_light_320_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_orders_past_tab_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_orders_past_tab_light_320dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_detail2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_detail3_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_detail4_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_detail5_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_expired_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_nav2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_normal_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_warning_light_320dp_1.0x_diagnostic_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_warning_light_320dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_payment_warning_light_320dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_a11y_warn_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_detail0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_detail_1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_detail_2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_detail_3_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_orders_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_diag_setup_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_exp_detail_1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_exp_detail_2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_exp_orders_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_exp_setup_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_launch_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_normal_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_orders_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail3_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail4_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail5_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail6_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail7_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_orders_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_setup_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_rerun_warn_sheet_scroll_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_shell_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_stepper_light_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_stepper_light_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_stepper_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_stepper_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_stepper_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_w_light_detail_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_w_light_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_detail_scroll2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_detail_scroll_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_lightmode_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_nav0_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_nav1_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/p6_warning_scroll_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/screenshot_requirement_mapping.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/talkback_cancel_dialog_traversal.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/talkback_payment_sheet_rerun_traversal.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/talkback_payment_sheet_traversal.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-a11y-focus/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-forced/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-rerun/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final-verified/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml-final/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/unit-test-xml/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/evidence/visual_qa_summary.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_cancel_dialog_refund_disclosure_dark_360dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_order_detail_stepper_celebration_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_order_detail_stepper_celebration_light_412dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_order_detail_stepper_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_order_detail_stepper_light_412dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_orders_active_past_tabs_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_orders_active_past_tabs_light_320dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_orders_past_tab_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_orders_past_tab_light_320dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_payment_expired_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_payment_normal_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.0x_diagnostic.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_expired_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_expired_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_normal_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_normal_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_warning_light_320dp_1.0x_diagnostic.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_warning_light_320dp_1.0x_diagnostic_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_warning_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/p6_payment_warning_light_320dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase6/superseded/visual_qa_summary_pre_rerun.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/_after_clear_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/_after_manual_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/_debug2_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/_debug_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_840_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_accessibility_audit.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_focus_audit.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notification_hue_audit.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_alert_settings_light_840dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_alert_settings_light_840dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_inbox_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_inbox_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_inbox_deep_link_normal_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_inbox_deep_link_normal_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_order_deep_link_fallback_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_order_deep_link_fallback_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_pref_switch_scrollable_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_pref_switch_scrollable_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_settings_jump_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_settings_jump_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_unread_empty_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_notifications_unread_empty_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x_scrolled.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x_scrolled_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x_top.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x_top_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_optional_update_modal_light_320dp_2.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_probe_mandatory.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_probe_mandatory_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_delete_address_confirmation_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_delete_address_confirmation_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_dialog_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_dialog_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_01_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_02_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_03_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_04_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_05_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_06_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_edit_focus_restored_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_monogram_addresses_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_monogram_addresses_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_monogram_addresses_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_monogram_addresses_light_320dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_sign_out_confirmation_dark_412dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_profile_sign_out_confirmation_dark_412dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_shell_probe_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_download_error_retry_light_320dp_1.5x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_download_error_retry_light_320dp_1.5x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_landscape_dark_720x380dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_landscape_dark_720x380dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_up_to_date_dark_360dp_1.0x.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/p7_updates_up_to_date_dark_360dp_1.0x_ui.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/phase7_full_verify_complete.exit` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/phase7_full_verify_complete.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase7NotificationDeepLinkRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase7ProfileNotificationsUpdatesRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase7/evidence/unit-test-xml-final-verified/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/api-contracts/w3_contract_casing.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/api-contracts/w3_dto_api.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/api-contracts/w3_reorder_integration.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/backend/w5_kotlin_backend.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/backend/w8_final_kotlin_backend.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/FRESH_SCHEMA_REPORT.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/PHASE8_MIGRATION_CLI_EVIDENCE.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/db_unit_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_adopt_migrate_only.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_adopt_preflight_only.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_adopt_setup.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_adopt_verify.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_build.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_fresh_migrate_only.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_fresh_preflight_empty.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_fresh_preflight_only.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_fresh_verify.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/p8cli_setup.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/migrations/pg18_integration_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/parity/kotlin_33_vector_parity.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/parity/kotlin_parity_fixture_sha256.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/parity/w2_rust_pricing.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/checked_breakdown_arithmetic.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/checkout_modifier_regression.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/checkout_modifier_regression_final.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/idempotency_hash_unit.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/local_api.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/local_api_smoke.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/local_api_smoke.py` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/local_api_smoke_final.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_live_postgres_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_live_postgres_tests_checkpoint_h.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_live_postgres_tests_final.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_live_postgres_tests_post_fix.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_rust_workspace_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_rust_workspace_tests_checkpoint_h.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_rust_workspace_tests_final.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w8_rust_workspace_tests_post_fix.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w9_clippy_fix_clippy.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/regression/w9_clippy_fix_rust_workspace_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/review/W9_FINAL_INDEPENDENT_REVIEW.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/review/W9_INITIAL_INDEPENDENT_REVIEW.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/uniffi/w4_bindgen.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/uniffi/w4_uniffi.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/README.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.ExampleRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.ExampleUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase10CheckoutAndOrdersRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase11PaymentsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase12OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase13KdsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase14OwnerRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase15ZonesAddressesSlotsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase16NotificationsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase17ReportsAndAuditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase18SecurityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase19EndToEndRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase1RoomMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase1SessionCartIsolationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase4UniFfiDomainBridgeRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase5CheckoutQuoteIntegrityRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase5NetworkAndViewModelTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase5RoomAndUiRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase6MediaAndCatalogTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase6OrderTrackingRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase6OrdersHistoryRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase6PaymentSheetRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase7CartAndMenuRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase7NotificationDeepLinkRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase7ProfileNotificationsUpdatesRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.Phase8PricingAndCouponsRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.RazorpayCheckoutIntegrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.cart.Phase4CartAndReEditRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.cart.Phase4CartDaoAndRepositoryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.cart.Phase8BuilderCartViewModelRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.catalog.Phase3PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.catalog.Phase8PizzaBuilderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.catalog.PizzaBuilderPricingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.navigation.Phase8BuilderNavWiringRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.orders.Phase8OrdersReorderRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.orders.Phase8ReorderCartPopulationRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.ui.OrderDisplayFormattersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.ui.Phase2AuthShellMenuUiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.ui.PizzoraDesignSystemTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.update.Phase20UpdateRobolectricTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/app/TEST-com.example.update.Phase20UpdateUnitTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.OptionalObjectStorageTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase10CheckoutAndOrdersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase11PaymentsAndWorkersTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase12RealtimeAndOrderTrackingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase13KdsOperationsTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase14OwnerConsoleTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase15ZonesAndSlotsTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase16NotificationsTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase17ReportingAndAuditTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase18SecurityHardeningTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase19ConcurrencyOutageAndIndexTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase20ProductionDeploymentAndRecoveryTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase2InfrastructureTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase2PaymentReceiptIdempotencyTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase3SchemaMigrationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase3StorageKeyGoldenExportTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase4AuthRbacTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase5FlywayChecksumOracleTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase6CatalogAndImagesTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase7CartValidationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8GoldenVectorFullParityTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8HistoricalOrderDisplayTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8ModifierPersistenceTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8PricingAndCouponsTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8PricingParityTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8ReorderApiTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase8UnavailableReconciliationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.Phase9InventoryAndRecipesTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/backend/TEST-com.pizzora.backend.SmokeTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.ContractsFoundationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.GoldenVectorParityExportTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.OrderCausalTrackerTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.OrderStateMachineTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.PaymentStateMachineTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.Phase8SerializationTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.PricingEngineParameterizedRoundingTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/unit-test-xml/shared__contracts/TEST-com.pizzora.contracts.PricingEngineTest.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/ANDROID_QA_READINESS.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/builder/w6_builder_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/builder/w6_modifier_wiring.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/local_qa_seed.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/orders/w7_existing_orders_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/orders/w7_orders_tests.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/p8_adb_helper.py` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/01_login.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/01_login.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/02_login.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/03_menu.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/03_menu.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/04_builder.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/04_builder.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/06_builder_all_modifiers_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/06_builder_all_modifiers_probe2.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/07_server_quote_request.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/07_server_quote_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/08_builder_modifiers_server_price.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/08_builder_modifiers_server_price.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/09_after_add_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/09_after_add_probe2.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/100_cart_qty24_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/101_after_pm_clear_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/102_login_after_clear.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/103_after_relogin_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/104_cart_qty24_after_login.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/105_quantity_25.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/105_quantity_25.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/106_quantity_after_extra_tap.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/107_after_remove_undo_snackbar.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/107_after_remove_undo_snackbar.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/108_after_remove_snackbar.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/108_after_remove_snackbar.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/109_after_undo.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/10_cart_after_sync.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/10_cart_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/110_after_duplicate_add_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/111_duplicate_merge.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/111_duplicate_merge.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/112_cart_duplicate_api.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/113_cart_edit_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/114_cart_edit_modified_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/115_after_cart_edit.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/115_after_cart_edit.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/116_cart_after_edit_api.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/117_builder_before_back.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/118_menu_after_back.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/119_owner_relogin.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/11_server_cart.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/120_variant_deactivated.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/121_reorder_variant_unavailable.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/122_variant_restored.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/123_topping_restored_final.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/124_logcat_filtered.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/125_environment_audit.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/126_emulator_process.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/127_emulator_backend_reachability.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/128_final_state_restoration.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/129_merge_same_modifier_config.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/129_merge_same_modifier_config_request.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/12_builder_second_modified.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/12_builder_second_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/12_builder_second_scroll.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/13_server_cart_after_second_add.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/14_cart_after_authenticated_add.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/14_cart_after_authenticated_add.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/15_orders_screen.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/15_orders_screen.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/16_orders_api.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/17_order_detail_bottom.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/17_order_detail_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/17_order_detail_scroll.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/18_cart_pre_reorder_probe.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/19_order_detail_api.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/20_owner_login.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/21_owner_toppings_before.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/22_transition_1_ACCEPTED.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/22_transition_2_PREPARING.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/22_transition_3_READY.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/22_transition_4_COMPLETED.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/23_deactivate_topping_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/24_order_after_status_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/25_order_completed_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/26_order_completed_probe2.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/27_reorder_dialog.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/27_reorder_dialog.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/28_reactivate_topping_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/29_checkout_idempotency_key.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/29_checkout_request.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/30_checkout_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/31_deactivate_topping_response2.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/32_transition_1_ACCEPTED.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/32_transition_2_PREPARING.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/32_transition_3_READY.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/32_transition_4_COMPLETED.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/33_reorder_api_precheck.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/34_orders_after_seed_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/35_orders_after_back_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/36_orders_refreshed_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/37_orders_past_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/38_new_order_detail_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/39_reorder_dialog_available_unavailable.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/39_reorder_dialog_available_unavailable.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/40_after_reorder_confirm.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/40_after_reorder_confirm.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/41_cart_after_reorder.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/42_cart_phase4_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/43_cart_bottom_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/44_available_coupons.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/45_coupon_typed_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/46_coupon_applied.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/46_coupon_applied.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/47_browse_offers_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/48_menu_after_wake_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/49_menu_retry_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/50_app_relaunch_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/51_builder_default_scale.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/51_builder_default_scale.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/52_talkback_services_enabled.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/53_talkback_enabled.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/54_talkback_dumpsys.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/55_talkback_builder.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/55_talkback_builder.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/56_font_1_5_setting.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/57_builder_font_1_5.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/57_builder_font_1_5.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/58_builder_font_1_5_scrolled.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/58_builder_font_1_5_scrolled.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/59_font_2_0_setting.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/60_menu_font_2_0.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/60_menu_font_2_0.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/61_builder_font_2_0.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/61_builder_font_2_0.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/62_font_restored.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/63_density_320.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/64_menu_large_display.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/64_menu_large_display.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/65_builder_large_display.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/65_builder_large_display.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/66_checkout_initial.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/67_add_address_form.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/68_ime_visible_state.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/69_address_ime_visible.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/69_address_ime_visible.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/70_ime_hidden_state.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/71_after_back_ime_hidden.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/72_checkout_bottom_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/73_cart_before_ime.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/74_cart_ime_state.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/75_cart_ime_visible.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/75_cart_ime_visible.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/76_cart_after_ime_hidden.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/77_coupon_picker_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/78_coupon_picker.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/79_coupon_applied.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/79_coupon_applied.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/80_coupon_removed.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/80_coupon_removed.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/81_before_quantity_cap.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/82_quantity_25_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/83_replace_cart_one_item.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/84_replace_cart_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/85_cart_one_item_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/86_customer_relogin.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/87_cart_before_cap_clean.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/88_clear_cart_confirmation.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/88_clear_cart_confirmation.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/89_cart_empty_after_clear.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/90_builder_for_cap_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/91_cart_single_item_probe.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/92_cart_single_item_probe2.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/93_quantity_25_before_cap_check.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/94_quantity_cap_steps.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_0_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_1_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_2_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_3_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_4_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/95_cap_batch_5_state.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/96_quantity_25_final.png` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/96_quantity_25_final.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/97_quantity_after_extra_tap.xml` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/98_replace_cart_qty24.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/99_replace_qty24_response.json` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/ANDROID_RUNTIME_QA.md` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/apk_build.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/apk_install.log` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/command_log.txt` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/runtime/p8_runtime_helper.py` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `qa-artifacts/phase8/visual/seed_local_qa_catalog.sh` | A | UI-only added | no | `UI_ONLY` | `EXCLUDE` | DOC | Grouped evidence/config exclusion. |
| `rust/Cargo.lock` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `ADAPT` | BUILD | Dependency lock change from Phase 8; revalidate on integrated tree. |
| `rust/crates/pizzora-api/src/dto.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/router.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/routes/orders_payments.rs` | M | modified | no | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/cart.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/catalog.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/checkout.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/owner.rs` | M | modified | no | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/pricing.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/services/reporting.rs` | M | modified | no | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/src/unit_tests.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/tests/pg18_http_contracts.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/tests/pg18_phase8_reorder.rs` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-api/tests/pg18_realtime_ws.rs` | M | modified | yes | `API_DEPENDENT` | `DEFER` | API | Rust API contract/service/test; blocked by DTO/route/quote/reorder authority decisions. |
| `rust/crates/pizzora-core/src/cart_validation.rs` | M | modified | yes | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-core/src/error.rs` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-core/src/lib.rs` | M | modified | yes | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-core/src/pricing.rs` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-core/tests/phase8_golden_parity_tests.rs` | A | UI-only added | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-core/tests/unit_and_edge_tests.rs` | M | modified | yes | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-db/migrations/0004_product_toppings.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0005_cheeses.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0006_sauces.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0007_standard_toppings.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0008_half_and_half.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0009_cart_modifier_columns.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0010_order_modifier_columns.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/migrations/0011_modifier_indexes.sql` | A | UI-only added | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | UI V4-V11 identity collision; blocked by UD-05/UD-06 and corrected V17 design. |
| `rust/crates/pizzora-db/src/lib.rs` | M | modified | no | `DATABASE_DEPENDENT` | `DEFER` | SQLX | SQLx migrator/order schema; blocked by migration lineage and applied-history evidence. |
| `rust/crates/pizzora-db/src/migrator.rs` | M | modified | yes | `DATABASE_DEPENDENT` | `DEFER` | SQLX | SQLx migrator/order schema; blocked by migration lineage and applied-history evidence. |
| `rust/crates/pizzora-db/src/orders.rs` | M | modified | yes | `DATABASE_DEPENDENT` | `DEFER` | SQLX | SQLx migrator/order schema; blocked by migration lineage and applied-history evidence. |
| `rust/crates/pizzora-uniffi/Cargo.toml` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `rust/crates/pizzora-uniffi/src/lib.rs` | M | modified | yes | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Rust domain/UniFFI surface; blocked by UD-01-UD-04, UD-07 and single-regeneration decision. |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/CartDto.kt` | M | modified | yes | `API_DEPENDENT` | `DEFER` | DTO | Shared wire contract; blocked by DTO identity, UD-10/UD-12 and builder authority decisions. |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/CatalogDto.kt` | M | modified | yes | `API_DEPENDENT` | `DEFER` | DTO | Shared wire contract; blocked by DTO identity, UD-10/UD-12 and builder authority decisions. |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/OrderDto.kt` | M | modified | yes | `API_DEPENDENT` | `DEFER` | DTO | Shared wire contract; blocked by DTO identity, UD-10/UD-12 and builder authority decisions. |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/PricingDto.kt` | M | modified | no | `API_DEPENDENT` | `DEFER` | DTO | Shared wire contract; blocked by DTO identity, UD-10/UD-12 and builder authority decisions. |
| `shared/contracts/src/test/kotlin/com/pizzora/contracts/Phase8SerializationTest.kt` | A | UI-only added | no | `API_DEPENDENT` | `DEFER` | DTO | Shared wire contract; blocked by DTO identity, UD-10/UD-12 and builder authority decisions. |
| `tools/golden-vectors/pizzora_core_parity.json` | M | modified | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Golden parity vectors for UI modifier model; no combined nightly+UI corpus approved. |
| `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` | A | UI-only added | no | `RUST_UNIFFI_DEPENDENT` | `DEFER` | CORE | Golden parity vectors for UI modifier model; no combined nightly+UI corpus approved. |

## 5. Grouped exclusions

These groups are exact and exhaustive. They are not additional source to port; they are retained as evidence only. A governance-sensitive document or artifact does not become a release control by being present in the UI tree.

### 5.1 `qa-artifacts/**` — 756 files

Class `UI_ONLY`; treatment `EXCLUDE`. These are screenshots, logs, XML reports, migration transcripts, and superseded/investigation evidence. They do not define product behavior. Canonical and superseded captures must keep their existing labels; no artifact may be used to silently rewrite an exit gate.

| subgroup | files |
|---|---:|
| `qa-artifacts/phase6/evidence` | 290 |
| `qa-artifacts/phase8/visual` | 191 |
| `qa-artifacts/phase7/evidence` | 95 |
| `qa-artifacts/phase8/unit-test-xml` | 79 |
| `qa-artifacts/phase8/regression` | 18 |
| `qa-artifacts/phase8/migrations` | 14 |
| `qa-artifacts/phase5/evidence` | 9 |
| `qa-artifacts/phase6/superseded` | 9 |
| `qa-artifacts/phase4/investigation` | 7 |
| `qa-artifacts/phase5/superseded` | 7 |
| `qa-artifacts/phase8/api-contracts` | 3 |
| `qa-artifacts/phase8/parity` | 3 |
| `qa-artifacts/phase8/backend` | 2 |
| `qa-artifacts/phase8/review` | 2 |
| `qa-artifacts/phase8/uniffi` | 2 |
| `qa-artifacts/phase4/p4_cart_items_coupon_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase4/p4_cart_items_coupon_light_320dp_1.5x.png` | 1 |
| `qa-artifacts/phase4/p4_coupons_grouped_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_add_address_dialog_inline_errors_light_360dp_1.5x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_below_min_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_below_min_light_320dp_1.5x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_order_review_fresh_quote_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_order_review_fresh_quote_light_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_stale_quote_resolved_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_stale_quote_updating_total_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase5/p5_checkout_tablet_split_light_840dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_cancel_dialog_refund_disclosure_dark_360dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_order_detail_stepper_celebration_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_order_detail_stepper_celebration_light_412dp_1.5x.png` | 1 |
| `qa-artifacts/phase6/p6_order_detail_stepper_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_order_detail_stepper_light_412dp_1.5x.png` | 1 |
| `qa-artifacts/phase6/p6_orders_active_past_tabs_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_orders_active_past_tabs_light_320dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_orders_past_tab_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_orders_past_tab_light_320dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_payment_expired_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_payment_normal_dark_412dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.0x.png` | 1 |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.0x_diagnostic.png` | 1 |
| `qa-artifacts/phase6/p6_payment_warning_light_320dp_1.5x.png` | 1 |

Representative paths: `qa-artifacts/phase4/p4_cart_items_coupon_dark_412dp_1.0x.png`, `qa-artifacts/phase5/evidence/`, `qa-artifacts/phase6/evidence/`, `qa-artifacts/phase8/migrations/`, `qa-artifacts/phase8/visual/`, `qa-artifacts/phase8/unit-test-xml/`.

### 5.2 `docs/**` — 17 files

Class `UI_ONLY`; treatment `EXCLUDE`. Phase 4–9 reports, readiness assessments, contracts, and the custom-builder UI plan are historical evidence. Several contain stale SHA/provenance claims. They may be cited with supersession notes but are not executable integration material.

- `docs/PHASE4_CI_EMULATOR_QA.md`
- `docs/PHASE4_EMULATOR_QA_HANDOFF.md`
- `docs/PHASE4_QA_RECOVERY_REPORT.md`
- `docs/PHASE5_CHANGES_AND_VERIFICATION_REPORT.md`
- `docs/PHASE5_IMPLEMENTATION_PROGRESS_REPORT.md`
- `docs/PHASE6_IMPLEMENTATION_PROGRESS_REPORT.md`
- `docs/PHASE7_IMPLEMENTATION_PROGRESS_REPORT.md`
- `docs/PHASE7_READINESS_ASSESSMENT.md`
- `docs/PHASE8_BACKEND_CONTRACT.md`
- `docs/PHASE8_IMPLEMENTATION_PROGRESS_REPORT.md`
- `docs/PHASE8_READINESS_ASSESSMENT.md`
- `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`
- `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md`
- `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`
- `docs/PHASE9_READINESS_ASSESSMENT.md`
- `docs/PHASE9_SCOPE_DECISION.md`
- `docs/design/custom-pizza-builder-ui-ux-plan.md`

### 5.3 `.opencode/**` — 13 files

Class `UI_ONLY` / treatment `EXCLUDE` for the 12 agent instruction files; class `GOVERNANCE_SENSITIVE` / treatment `EXCLUDE` for `.opencode/opencode.jsonc`. These are local tooling definitions. The configuration change removed a committed literal key in favor of `OPENCODE_UNLIMITED_PROXY_API_KEY`; historical key material remains a rotation concern and is not part of app integration.

- `.opencode/agents/android-qa.md`
- `.opencode/agents/android-ui.md`
- `.opencode/agents/backend.md`
- `.opencode/agents/git-docs.md`
- `.opencode/agents/phase5-architect.md`
- `.opencode/agents/phase5-contract.md`
- `.opencode/agents/phase5-qa.md`
- `.opencode/agents/phase5-state.md`
- `.opencode/agents/phase5-ui.md`
- `.opencode/agents/qa-coordinator.md`
- `.opencode/agents/reviewer.md`
- `.opencode/agents/test-engineer.md`
- `.opencode/opencode.jsonc`

## 6. Conflict-sensitive ownership notes

| Conflict surface | Ownership conclusion from this inventory |
|---|---|
| Builder authority | UI `PizzaBuilderScreen.kt`/`PizzaCustomizerSheet.kt` are `UI_ANDROID_DOMAIN`/`DEFER`; nightly `pizza_builder.rs` and `PizzaBuilderEngine.kt` are not reclassified as UI. Owner UD-01 must select the layer boundary. |
| Global vs product-scoped modifiers | UI product-scoped catalog, pricing, DTO and migration files are `API_DEPENDENT`/`RUST_UNIFFI_DEPENDENT`/`DATABASE_DEPENDENT` and `DEFER`. Nightly global cheese/sauce identity remains canonical under the recorded UD-03 scope direction. |
| Pricing authority | Rust core, shared contract and golden-vector files are `RUST_UNIFFI_DEPENDENT`/`API_DEPENDENT` and `DEFER`; UD-02 and UD-04 are unresolved. |
| Cart edit/undo | `CartRepository.kt`, `CartViewModel.kt`, `CartScreen.kt`, `Daos.kt` and related tests are `DATABASE_DEPENDENT` or `UI_ANDROID_DOMAIN` and `ADAPT`/`DEFER`; UD-11 and UD-07 block final semantics. |
| Reorder | Rust/Ktor route, service, DTO and Android client files are `API_DEPENDENT`/`BACKEND_CONFLICT` and `DEFER`; UD-12 and the nightly Rust-authority decision block porting. |
| Migrations | All UI V4–V11 SQLx files and Room DAO changes are `DATABASE_DEPENDENT`/`DEFER`; UD-05, UD-06 and UD-07 remain unresolved/unapproved. |
| Governance | The UI emulator workflow, env templates, Gradle verification files and OpenCode config are classified `GOVERNANCE_SENSITIVE`. Nightly gates, promotion workflow, tag ruleset and production environments are preserved; no UI governance weakening is portable. |

## 7. Validation performed

- The 915 paths in Section 1 were compared with the 915-row manifest in Section 4 and the exact exclusion groups in Section 5; no path is unclassified or double-classified.
- The 30 overlap paths are marked `overlap = yes` in Section 4 and match the Phase 0 overlap set.
- No branch, index, application source, workflow, migration, generated binding, database, or deployment was modified during this inventory.
