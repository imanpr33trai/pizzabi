# PIZZORA M3-01: Canonical Nightly Pizza-Builder Rules & Parity Audit

> **Task:** `M3-01` — *Audit canonical nightly pizza-builder behavior*  
> **Date:** `2026-12-08`  
> **Status:** `COMPLETED` *(Cross-file static audit & independent Python golden-vector verification; Rust `cargo` and Gradle runtime execution **`NOT_EXECUTED`** due to `BL-01` missing toolchain)*  
> **Authoritative Policy References:** [`docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`](PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md) (`U8-01`..`U8-06`, `ui-ux-changes`), [`docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) (`AD-01`..`AD-07`), [`docs/RUST_PORT_OWNER_DECISION_REGISTER.md`](RUST_PORT_OWNER_DECISION_REGISTER.md) (`UD-01` Option A, `UD-02` Option A, `UD-04` Option A, `UD-05` Option A)

---

## Evidence Classification Notice

- **`VERIFIED`:** Observed directly on disk in current source, SQL, contract, or golden-vector files, or confirmed by read-only deterministic Python / shell verification scripts executed during this audit.
- **`PRIOR_EVIDENCE`:** Historical milestone documentation already present in the repository (specifically [`docs/RUST_PORT_M3_REPORT.md`](RUST_PORT_M3_REPORT.md)); retained untouched as historical input, never treated as current runtime proof.
- **`NOT_EXECUTED` / `UNVERIFIED`:** Rust Cargo (`cargo test -p pizzora-core --locked`, `cargo clippy`), Gradle (`:shared:contracts:test`, `:backend:test`, `:app:testDebugUnitTest`), and live PostgreSQL `18.6` test runs (`cargo`, `rustc`, `psql`, `docker`, and Android SDK are absent in this environment — **`BL-01`**).

---

## 1. Governance & Lineage Determination

1. **Zero Nightly Builder Artifacts Exist (`VERIFIED`):**  
   Filesystem inspection across `rust/`, `backend/`, `app/`, `shared/`, and `tools/` confirms zero occurrences of the superseded nightly branch artifacts (`pizza_builder.rs`, `0004_custom_pizza_builder.sql`, `cart_item_standard_toppings`, or `cart_item_toppings.is_standard`).
2. **Binding Canonical Lineage (`UD-01` Option A & `UD-04` Option A `APPROVED`):**  
   Owner decisions `UD-01` (`Q5`) and `UD-04` (`Q8`) permanently lock the `ui-ux-changes` Phase 8 implementation as canonical ground truth:
   - Binding addendum: `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` (`U8-01`..`U8-06`, 7/7 resolved backend blockers, 51-table inventory, 33 golden vectors). *(Pre-review `docs/PHASE8_BACKEND_CONTRACT.md` is superseded history.)*
   - Shared Kotlin core & Ktor backend: `shared/contracts/src/main/kotlin/com/pizzora/contracts/PricingEngine.kt`, `backend/src/main/kotlin/com/pizzora/backend/modifiers/Phase8Modifiers.kt`, `backend/src/main/kotlin/com/pizzora/backend/cart/CartService.kt`, `backend/src/main/kotlin/com/pizzora/backend/pricing/PricingService.kt`, `backend/src/main/kotlin/com/pizzora/backend/core/config/Phase8FeatureFlags.kt`.
   - Android builder & bridge: `app/src/main/java/com/example/catalog/PizzaBuilderScreen.kt`, `app/src/main/java/com/example/catalog/PizzaCustomizerSheet.kt`, `app/src/main/java/com/example/core/domain/DomainBridge.kt`, `app/src/uniffiBridge/kotlin/com/example/core/domain/UniffiRustDomainBridge.kt`.
   - Rust core & UniFFI: `rust/crates/pizzora-core/src/{pricing,cart_validation,cart_sync,money,error}.rs`, `rust/crates/pizzora-uniffi/src/lib.rs`.
   - Golden vectors: `tools/golden-vectors/{pizzora_phase8_modifier_vectors.json,pizzora_m3_core_parity.json,pizzora_core_parity.json}`.
3. **Prior M3 Document Status (`PRIOR_EVIDENCE`):**  
   `docs/RUST_PORT_M3_REPORT.md` (188 lines) remains unmodified in the repository as `PRIOR_EVIDENCE` (it reports prior `pizzora-core` / `pizzora-uniffi` passes that cannot be re-run without Rust `1.88.0`, and does not capture API-layer divergences detailed in §6 below).

---

## 2. Android Pizza Builder UI, Client/Server Boundary & Edit-Mode Rules

| Surface | Canonical Behavior (`VERIFIED` in `PizzaBuilderScreen.kt` / `PizzaCustomizerSheet.kt`) | Source Reference |
|---|---|---|
| Entry wrapper | `PizzaCustomizerSheet` delegates directly to `PizzaBuilderScreen`, preserving legacy `onConfirmAdd` while forwarding `onConfirmAddWithModifiers(CartItemInputDto)` for Phase 8 modifier IDs. | `PizzaCustomizerSheet.kt:16-42` |
| Modes & edit guards | Supports `PizzaBuilderMode.Add` and `PizzaBuilderMode.Edit(cartItem, resolvedItem)`. Edit mode guards catalog loading (`BuilderCatalogLoadingGuard`) and discontinued product/variant/crust (`BuilderDiscontinuedEditGuard`). | `PizzaBuilderScreen.kt:142-153, 534-559` |
| Required Size & Crust | Default Add-mode variant = `firstActiveVariantId` (sorted by `SizeCode.ordinal`, skipping inactive); default crust = `firstActiveCrustId`. Size & crust required (`hasRequiredSelections = variant != null && crust != null`). | `PizzaBuilderScreen.kt:280-284, 446, 1621-1699` |
| Optional Cheese & Sauce (`U8-03`) | Active options sorted by `sortOrder`. Rendered via `BuilderOptionalChipGroup` with an explicit `"None"` choice (`selectedId == null`). Sections hidden cleanly when array is empty (flag disabled or unconfigured). | `PizzaBuilderScreen.kt:286-290, 1705-1731, 1920-1996` |
| Standard toppings (`U8-01`, `U8-06`) | Active options sorted by `sortOrder`; default selection in Add mode = `defaultSelectedStandardToppingIds` (`isDefault == true`, distinct, sorted). Renders `"Keep defaults"` and `"Clear"` actions. UI copy explicitly labels kept defaults `"Included"`, removed defaults `"No charge"`, free extras `"Included"`, and non-default extras `+ ₹...`. | `PizzaBuilderScreen.kt:292-300, 1733-1743, 2000-2098, 3120-3143` |
| Half-and-half UI limits | Uses `BuilderOptionalChipGroup` (`"None"` clears half config); picking a config seeds left/right halves strictly from `chosen.leftToppingIds` / `chosen.rightToppingIds` filtered to `availableToppings` (no unavailable substitution). Enforces `<= 10` per half, `<= 15` distinct total, and zero left/right overlap via `validateHalfAndHalfSelection` + `builder_half_and_half_validation` error banner and disables Submit. | `PizzaBuilderScreen.kt:347-361, 2102-2270` |
| Extra toppings & veg filter | Optional multi-select from global active toppings with All / Veg Only filter (`vegToppingsOnly`), `"Clear"` action, and inactive-topping sanitization. | `PizzaBuilderScreen.kt:1769-1909` |
| Edit-mode recovery (`U8-05`) | `initialPizzaBuilderModifierState`: when `resolvedItem == null` (legacy pre-Phase-8 / empty fallback), initializes standard toppings to active defaults; when `resolvedItem != null`, restores `cheeseId`, `sauceId`, `!isRemoved && isAvailable` standard toppings, and `halfAndHalfConfigId` (dropping inactive options on catalog updates via `LaunchedEffect` without substituting alternatives). | `PizzaBuilderScreen.kt:302-345, 647-669` |
| Quantity bounds | Clamped strictly to `MIN_PIZZA_QTY = 1` .. `MAX_PIZZA_QTY = 25`. | `PizzaBuilderScreen.kt:155-156, 440, 855, 976` |
| Client vs server quote boundary | Compose performs **zero** Phase 8 modifier math. `requiresServerQuote` triggers `ServerPizzaBuilderQuoteSource` (`POST /api/v1/pricing/quote` with `FulfillmentType.PICKUP`, `id = null`, `clientUnitPricePaise = null`) whenever `cheeseId != null \|\| sauceId != null \|\| halfAndHalfConfigId != null \|\| standardToppingIds.any { !it.isDefault }`. Note: removing only a default standard topping keeps `requiresServerQuote == false` and uses base `CATALOG` sum (`unit_price` unchanged per `U8-01`/`U8-06`). Fallback in Edit mode when offline uses `SAVED_CART_ITEM` (`savedUnitPricePaise`); `canSubmit` blocks while awaiting required server quote (`priceReady`). | `PizzaBuilderScreen.kt:198-203, 227-240, 459-473, 672-761, 892-900` |
| Cart payload builder | `buildPizzaBuilderCartItemInput` always emits all Phase 8 fields (`toppingIds` sorted distinct, `standardToppingIds` sorted distinct, `halfAndHalfLeftToppingIds.distinct()`, `halfAndHalfRightToppingIds.distinct()`). | `PizzaBuilderScreen.kt:375-398` |

---

## 3. Exact Arithmetic, Modifier & Rounding Contract

### 3.1 Linear vs Half-and-Half Unit Price

- **Base / Linear Unit Price (`half_and_half == None` or `!half_and_half.is_available`):**
  ```text
  unit_price_paise =
      variant_price_paise
    + crust_extra_paise
    + cheese_extra_paise              (0 if None or unavailable on soft eval)
    + sauce_extra_paise               (0 if None or unavailable on soft eval)
    + standard_toppings_extra_paise   (sum of selected where !is_default && !is_removed)
    + sum(extra_topping.extra_price_paise)
  ```
- **Half-and-Half Unit Price (`half_and_half == Some(h)` and `h.is_available`):**
  ```text
  left_half_base_paise  = variant_price_paise + crust_extra_paise + sum(left_topping_extras)
  right_half_base_paise = variant_price_paise + crust_extra_paise + sum(right_topping_extras)
  average_paise         = (left_half_base_paise + right_half_base_paise + 1) / 2   // BigInteger / i128 ROUND_HALF_UP
  unit_price_paise      = average_paise + surcharge_paise + cheese_extra_paise + sauce_extra_paise + standard_toppings_extra_paise
  ```
- **Standard Toppings Zero-Credit Rule (`U8-01`, `U8-06`):**  
  - Selection with `is_default == false && is_removed == false` -> adds `extra_price_paise` (must be `>= 0`).  
  - Default kept (`is_default == true && is_removed == false`) -> adds `0` (even if catalog `extra_price_paise > 0`).  
  - Default removed (`is_removed == true`) -> adds `0` (never subtracts, never negative).
- **Unavailable Half-and-Half Fallback (`Phase8Modifiers.kt:593-613`, `cart_validation.rs:915-1088`):**  
  If a line specifies `half_and_half_config_id` whose config is missing/inactive/foreign or violates half limits/overlap/topping availability, evaluation records the relevant `CartValidationIssue`s and sets `half_and_half_view.is_available = false`, falling back to linear pricing (`unit_price = variant + crust + Σ(extra_toppings) + cheese + sauce + standard_toppings_extra`) rather than throwing an exception on soft evaluation.

### 3.2 Coupons, Tax/GST, Delivery & Rounding

- **Bps rounding (`Money::bps_of` / `PricingEngine.roundHalfUpBps`):** `(amount_paise * bps + 5_000) / 10_000` using checked `i128` (`BigInteger` in Kotlin). Negative inputs -> `NegativeAmount`; `i64` overflow -> `ArithmeticOverflow`.
- **Line total:** `unit_price_paise * quantity` (`Math.multiplyExact` / `checked_mul`). Quantity `0` rejected (`<= 0`).
- **Discounts:**
  - `PERCENT`: `bps_of(subtotal, discount_bps)` capped to `min(discount, max_discount_paise)` (if set), capped to `subtotal`.
  - `FLAT`: `min(flat_paise, subtotal)` capped to `min(..., max_discount_paise)` (if set), floored at `0`.
  - Below `min_order_paise`: `0`.
- **Proportional taxable discount & GST split (`PricingEngine.calculateQuote` (`PricingEngine.kt:55-111`) / `PricingEngine::calculate_quote` (`pricing.rs:168-241`)):**
  - `gst_bps` valid range `0..=2800`.
  - `taxable_discount = (discount * taxable_subtotal + subtotal / 2) / subtotal` (`0` if `subtotal == 0` or `taxable_subtotal == 0` or `discount == 0`).
  - `taxable_base = taxable_subtotal - taxable_discount`.
  - `total_tax = bps_of(taxable_base, gst_bps)`.
  - `cgst = total_tax / 2`, `sgst = total_tax - cgst` (exact invariant `cgst + sgst == total_tax`).
- **Delivery fee:** `0` for `PICKUP` or when `subtotal >= free_delivery_threshold_paise` (if set); otherwise zone `delivery_fee_paise`.
- **Grand total:** `subtotal - discount + total_tax + delivery_fee` (checked `i64`).

### 3.3 Cross-Language Core Symbol Alignment (`VERIFIED`)

| Rule / Calculation | Kotlin Canonical | Rust `pizzora-core` | Status |
|---|---|---|---|
| Base linear unit price | `ModifierEvaluation.unitPricePaise` (`Phase8Modifiers.kt:127-173`) | `PricingEngine::calculate_unit_price_paise` (`pricing.rs:271-402`) & `calculate_unit_price_with_breakdown` (`pricing.rs:405-470`) | `ALIGNED` |
| Standard toppings extra | `Phase8Modifiers.kt:136-141` (`!isDefault && !isRemoved`) | `PricingEngine::calculate_standard_toppings_extra_paise` (`pricing.rs:246-265`) | `ALIGNED` |
| Half-and-half unit price (`HALF_UP`) | `Phase8Modifiers.kt:593-613` (`(left + right + 1) / 2`) | `PricingEngine::calculate_unit_price_paise` (`pricing.rs:330-400`) & `calculate_unit_price_with_breakdown` (`pricing.rs:424-464`) | `ALIGNED` |
| Line total | `PricingEngine.calculateLineTotalPaise` (`PricingEngine.kt:24-28`) | `PricingEngine::calculate_line_total_paise` (`pricing.rs:93-108`) | `ALIGNED` |
| Bps & currency formatting | `Money.bpsOf` & `Money.formatInr` (`Money.kt:10-26`) | `Money::bps_of` & `Money::format_inr` (`money.rs:11-38`) | `ALIGNED` |
| Coupon discount & quote totals | `PricingEngine.calculateDiscountPaise` (`PricingEngine.kt:30-53`), `calculateQuote` (`PricingEngine.kt:55-111`), `CouponService.kt:372-404, 578-718` | `PricingEngine::calculate_discount_paise` (`pricing.rs:110-166`), `calculate_quote` (`pricing.rs:168-241`), `CouponEvaluator` (`pricing.rs:499-726`) | `ALIGNED` |
| Soft cart & modifier evaluation | `CartService.kt:452-645` + `Phase8Modifiers.kt:405-637` | `CartValidation::evaluate_cart` (`cart_validation.rs:475-1143`) | `ALIGNED` |
| Cart config identity & merge | `CartService.kt:190-226, 679-685` | `CartValidation::prepare_inputs` + `merge_duplicate_inputs` (`cart_validation.rs:357-466`) | `ALIGNED` |
| Cart sync state machine | Android `CartSyncPlanner` / `OrderSyncWorker` invariants | `CartSyncPlanner` (`cart_sync.rs:47-97`) | `ALIGNED` |

---

## 4. Cart Validation, Configuration Identity & Feature Flags

### 4.1 Hard Bounds & Limits (`VERIFIED` across `CartService.kt`, `Phase8Modifiers.kt`, `cart_validation.rs`)

| Constraint | Canonical Limit / Rule | Error / Issue Code |
|---|---|---|
| Max cart line items (after duplicate merge) | `50` (`MAX_CART_LINE_ITEMS`) | `CART_LIMIT_EXCEEDED` |
| Max quantity per line (including merged quantity) | `1..=25` (`MAX_ITEM_QUANTITY`; `<= 0` -> `INVALID_QUANTITY`, `> 25` -> `MAX_QUANTITY_EXCEEDED`) | `INVALID_QUANTITY` / `MAX_QUANTITY_EXCEEDED` |
| Max toppings per half | `<= 10` (`MAX_HALF_TOPPINGS = 10`) | `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED` (`HalfAndHalfToppingLimitExceeded`) |
| Max distinct toppings across left + right | `<= 15` (`MAX_DISTINCT_HALF_TOPPINGS = 15`) | `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED` |
| Left/right topping overlap | Disjoint sets required | `HALF_AND_HALF_LEFT_RIGHT_OVERLAP` (`HalfAndHalfLeftRightOverlap`) |
| Half toppings without config ID | Rejected whenever `(left.nonEmpty \|\| right.nonEmpty) && halfAndHalfConfigId == null` | `HALF_AND_HALF_UNAVAILABLE` (`HalfAndHalfUnavailable`) |
| Half topping product membership (`U8-02`) | Every half topping must exist active in `toppings` AND belong to `product_toppings` for `product_id` | Hard write: `TOPPING_UNAVAILABLE`; Soft eval: `TOPPING_UNAVAILABLE` |
| Modifier FK ownership on hard write (`PUT /cart`) | Must belong to `product_id` and be active | `*_NOT_IN_PRODUCT` / `*_UNAVAILABLE` (`Phase8Modifiers.kt:341-382`) |
| Duplicate configuration identity key | `(productId, variantId, crustId, toppingIds.distinct().sortedByUuidStr(), cheeseId, sauceId, standardToppingIds.distinct().sortedByUuidStr(), halfAndHalfConfigId, left.distinct().sortedByUuidStr(), right.distinct().sortedByUuidStr())`. Rust `BTreeSet<Uuid>` `Ord` matches Kotlin `UUID.compareTo()` / canonical string `sortedBy { it.toString() }` (`cart_validation.rs:1153-1161`). | Merges quantities via `checked_add`; `> 25` -> `MAX_QUANTITY_EXCEEDED` |

### 4.2 `CartValidationIssueCode` Wire Parity (16/16 Exact Match `VERIFIED`)

Direct regex extraction across `shared/contracts/.../CartDto.kt` (`@SerialName`), `rust/crates/pizzora-core/src/cart_validation.rs` (`as_str()`), and `tools/golden-vectors/pizzora_m3_core_parity.json` confirms exact 1:1 parity across all 16 wire codes:
`PRODUCT_UNAVAILABLE`, `VARIANT_UNAVAILABLE`, `VARIANT_PRODUCT_MISMATCH`, `CRUST_UNAVAILABLE`, `TOPPING_UNAVAILABLE`, `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `STANDARD_TOPPING_NOT_IN_PRODUCT`, `CHEESE_NOT_IN_PRODUCT`, `SAUCE_NOT_IN_PRODUCT`, `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`, `HALF_AND_HALF_TOPPING_MISMATCH`.

### 4.3 `Phase8FeatureFlags`

Both Kotlin (`Phase8FeatureFlags.kt:8-27`) and Rust (`services/catalog.rs:51-80`) control `PIZZORA_FEATURE_CHEESE`, `PIZZORA_FEATURE_SAUCE`, `PIZZORA_FEATURE_STANDARD_TOPPINGS`, `PIZZORA_FEATURE_HALF_AND_HALF`, and `PIZZORA_FEATURE_REORDER`, defaulting to enabled (`true`) when unset.  
- Minor env parsing variance (`catalog.rs:63-78`): Rust treats `"false"` and `"0"` as `false` without trimming; Kotlin uses `trim().toBooleanStrictOrNull() ?: true` (strict `"false"` / `"true"`).  
- Behavioral parity defect tracked under **`ERR-06`** (`routes/orders_payments.rs:257-263`): Rust reorder route returns `404` when `!reorder` instead of Ktor's `400 FEATURE_DISABLED`.

---

## 5. Golden Vector Corpus & Dual-Stack Test Inventory

### 5.1 Golden Vectors on Disk (`VERIFIED` Hashes & Independent Python Check)

| Fixture File | SHA-256 Digest | Size / Lines | Scope & Independent Verification Result |
|---|---|---|---|
| `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` | `a1e6596d14c9a74ea820d20fbe7a349bbbcfab29bb02cf7464598ea9fc61623` | `21,041` B / `791` lines | **33 vectors** (`28` unit `U-01`..`U-28` + `5` quote `Q-01`..`Q-05`). Python independent arithmetic oracle: **`U=28/28 PASS, Q=5/5 PASS`** (`33/33`). |
| `tools/golden-vectors/pizzora_m3_core_parity.json` | `6f8b3e6ab8125e4a355ed6d421074ea77013c8424636281fd2b55f5a505cd1be` | `19,401` B / `730` lines | **`16`** issue code serial names (**`16/16` Kotlin/Rust/JSON PASS**), **`6`** half-and-half `ROUND_HALF_UP` vectors `HH-R-01`..`06` (**`6/6 PASS`**), and **`11`** cart evaluation vectors `CE-01`..`CE-11` (all `11` valid catalog/evaluation scenarios documented). |
| `tools/golden-vectors/pizzora_core_parity.json` | `52a8c83f29d2ba5ddf12d97752667945af1579ecd165721c69b4682133e9eb98` | `179,279` B / `6,424` lines | Baseline M1/M3 core parity corpus (pricing, rounding, cart validation, order state machine, causal tracker, cart sync, receipt formatting). |

### 5.2 Multi-Stack Parity Test Files (All Runtime Suites **`NOT_EXECUTED`** — `BL-01`)

| Layer | Test File | Test Cases | Coverage Scope | Execution Status |
|---|---|---|---|---|
| Rust `pizzora-core` | `rust/crates/pizzora-core/tests/phase8_golden_parity_tests.rs` | `11` (`#[test]`) | `U-01`..`U-28`, `Q-01`..`Q-05`, standard toppings, overflow, negative validation | `NOT_EXECUTED` (`BL-01`) |
| Rust `pizzora-core` | `rust/crates/pizzora-core/tests/m3_core_parity_tests.rs` | `3` (`#[test]`) | Loads `pizzora_m3_core_parity.json`: 16 issue codes, 6 rounding, 11 `CE-01`..`CE-11` eval vectors | `NOT_EXECUTED` (`BL-01`) |
| Rust `pizzora-core` | `rust/crates/pizzora-core/tests/m3_business_rule_tests.rs` | `12` (`#[test]`) | Duplicate merge & 25-cap, 50-line cap, config identity UUID sorting, half-and-half rules, GST/discount | `NOT_EXECUTED` (`BL-01`) |
| Rust `pizzora-core` | `rust/crates/pizzora-core/tests/golden_parity_tests.rs` | `2` (`#[test]`) | Baseline `pizzora_core_parity.json` suite | `NOT_EXECUTED` (`BL-01`) |
| Rust `pizzora-core` | `rust/crates/pizzora-core/tests/unit_and_edge_tests.rs` | `8` (`#[test]`) | Arithmetic/domain edge cases | `NOT_EXECUTED` (`BL-01`) |
| Rust `pizzora-uniffi` | `rust/crates/pizzora-uniffi/src/lib.rs` (inline tests) | `12` (`#[test]`) | All 33 modifier vectors via FFI (`lib.rs:2224`) + FFI error/availability parity | `NOT_EXECUTED` (`BL-01`) |
| Shared Kotlin | `shared/contracts/.../M3IssueCodeSerialNameParityTest.kt` | `1` (`@Test`) | All 16 `@SerialName` codes vs `pizzora_m3_core_parity.json` | `NOT_EXECUTED` |
| Shared Kotlin | `shared/contracts/.../PricingEngineTest.kt` & `GoldenVectorParityExportTest.kt` | `4` + `1` (`@Test`) | Kotlin `PricingEngine` & golden export parity | `NOT_EXECUTED` |
| Ktor Backend | `backend/.../M3CartParityVectorTest.kt` | `2` (`@Test`) | `roundHalfUp` (`HH-R-01`..`06`) & `CE-01`..`CE-11` against `Phase8ModifierPricing` | `NOT_EXECUTED` |
| Ktor Backend | `backend/.../{Phase8GoldenVectorFullParityTest,Phase8PricingParityTest}.kt` | `2` + `4` (`@Test`) | Full 33-vector + DB pricing/quote parity | `NOT_EXECUTED` |
| Android UI / Bridge | `app/.../{PizzaBuilderPricingTest,Phase8PizzaBuilderRobolectricTest,Phase8BuilderCartViewModelRobolectricTest}.kt` | `5` + `9` + `6` (`@Test`) | Builder UI state, quotes, limits, edit mode, cart submission, pricing helpers | `NOT_EXECUTED` |

---

## 6. Verified Code Divergences & Downstream Action Register

While **`pizzora-core`** numeric/validation core logic aligns tightly with canonical Phase 8 rules, direct cross-file inspection verified the following concrete gaps across **`pizzora-api`**, **`pizzora-uniffi`**, and **`app/`** that must be remediated in downstream tasks (`M3`/`M5`/`M9`):

| Audit ID | Blocker / Contract Ref | Affected Files & Lines | Verified Divergence vs Canonical Kotlin / Contract Behavior | Target Milestone |
|---|---|---|---|---|
| **M3-DIV-01** | `BL-08`, `UD-02` (`Q6` Opt A) | `rust/crates/pizzora-api/src/services/cart.rs:215, 241, 267, 304, 410, 497, 517-552`; `pricing.rs:67`; `checkout.rs:130` | **(1)** `ensure_half_and_half_config_matches` rejects custom half selections differing from preset template arrays (`HALF_AND_HALF_TOPPING_MISMATCH`), which Kotlin `CartService` never enforces (`UD-02` Opt A requires removal). **(2)** `load_extended_catalog_ref_lookup` filters `WHERE is_active = TRUE` on `cheeses`, `sauces`, `standard_toppings`, and `half_and_half_configs`, hiding inactive rows instead of surfacing `*_UNAVAILABLE` as `Phase8Modifiers.kt:248-323` and `pizzora-core::CartValidation::evaluate_cart` expect. | `M5-02`, `M5-03`, `M5-04`, `M5-07` |
| **M3-DIV-02** | **NEW (`M3-01` Finding)** | `rust/crates/pizzora-api/src/services/pricing.rs:204-212` vs `backend/.../PricingService.kt:188-194` | `pizzora-api` `calculate_modifier_breakdown` sums `standard_toppings_extra_paise` over `!view.is_removed` **without filtering `!view.is_default`**, whereas Ktor `PricingService.kt:191` filters `!view.isRemoved && !view.isDefault`. If a default standard topping carries catalog `extra_price_paise > 0`, `PriceBreakdownDto.standard_toppings_extra_paise` and `modifier_extra_paise` over-report the included default's price even though `pizzora-core` `unit_price_paise` correctly charges `0`. | `M5-04` |
| **M3-DIV-03** | `ERR-01` (`M1-04`) | `rust/crates/pizzora-api/src/error.rs:153-165`; `pizzora-core/src/error.rs:41-69` | `impl From<DomainError> for ApiError` only matches `Validation`, `Unprocessable`, `Conflict`, and `InvalidObjectKey`; the catch-all flattens all 10 named Phase-8 `DomainError` variants (`CheeseUnavailable`, `CheeseNotInProduct`, etc.), `CartLimitExceeded`, `MaxQuantityExceeded`, and `ArithmeticOverflow` to HTTP `400 VALIDATION_ERROR` instead of their named codes / `422`. | `M3-02`/`M3-03`, `M5-02`..`M5-07` |
| **M3-DIV-04** | `ERR-02`, `ERR-03` (`M1-04`) | `rust/crates/pizzora-api/src/services/pricing.rs` vs `PricingService.kt:67-103` | `/v1/pricing/quote` in Rust omits `EMPTY_CART` guard, omits `DELIVERY_MIN_ORDER_NOT_MET` (with `details.min_order_paise`, present in `checkout.rs:198-207`), and emits `CART_ITEM_UNAVAILABLE` without `details` (Ktor emits `CART_ITEMS_UNAVAILABLE` with structured `issue_code`/`product_id` details). | `M5-04` |
| **M3-DIV-05** | `BL-13` (`M1-08`) | `pizzora-uniffi/src/lib.rs` (23 top-level exports) vs `DomainBridge.kt` & `UniffiRustDomainBridge.kt` (`17` methods) | `DomainBridge` & `UniffiRustDomainBridge` do not yet wrap the 6 Phase-8 exports (`pricing_calculate_standard_toppings_extra_paise`, `pricing_calculate_unit_price_paise`, `pricing_validate_half_and_half`, `cart_validate_with_modifiers`, `catalog_check_modifier_availability`, `reorder_validate_items`), and native `.so` runtime activation remains unverified (`kotlinFallback` active). | `M9-04`, `M9-08` |
| **M3-DIV-06** | `ERR-06` (`M1-04`) | `pizzora-api/src/services/catalog.rs:63-78`; `routes/orders_payments.rs:257-263` | `Phase8FeatureFlags::from_env` treats `"0"` as `false` without trimming (Kotlin uses strict `trim().toBooleanStrictOrNull()`), and disabled `reorder` returns `404` instead of Ktor `400 FEATURE_DISABLED`. | `M6-04` |
| **M3-DIV-07** | Client quote-key hygiene | `app/.../PizzaBuilderScreen.kt:396-397` vs `CartService.kt:201-202` & `cart_validation.rs:1155` | `buildPizzaBuilderCartItemInput` emits `halfAndHalfLeftToppingIds.distinct()` / `halfAndHalfRightToppingIds.distinct()` unsorted while backend & `pizzora-core` sort by UUID string (`BTreeSet`) for config identity and dedup. Harmless server-side, but sorting on Android aligns quote cache keys cleanly. | `M9-08` |

---

## 7. M3-01 Readiness & Downstream Conclusion

- **`M3-01` Acceptance Criteria Satisfied:** Canonical Phase 8 pizza-builder rules, arithmetic formulas (`U8-01`..`U8-06`, `ROUND_HALF_UP`), client/server quote boundaries, validation limits (`50`/`25`/`10`/`15`), deterministic config identity (`BTreeSet` == Kotlin UUID string sort), all `16` `CartValidationIssueCode` wire names, golden corpus integrity (`33/33` Phase 8 + `6/6` half-and-half rounding independently Python-verified), and downstream API/UniFFI divergences (`M3-DIV-01`..`M3-DIV-07`) are established and persisted.
- **Unblocked Static Follow-Ups (`BL-01` Caveat):** With `M3-01` completed, static cross-file verification tasks **`M3-02`**, **`M3-03`**, **`M3-04`**, and **`M3-12`** are **`READY`** (code-level audit & alignment checks can proceed without changing parity-locked semantics, while live `cargo test -p pizzora-core --locked` execution in **`M3-13`** remains gated on Rust `1.88.0` availability per `BL-01`).
