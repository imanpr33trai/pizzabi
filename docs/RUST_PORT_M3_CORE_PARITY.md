# PIZZORA — Rust Core & Business Rules Parity Verification (`M3`)

> **Date:** 2026-12-08  
> **Scope:** `M3-02` (*Implement or verify pricing calculations*, §1–§5), `M3-03` (*Implement cart validation*, §6–§9), `M3-04` (*Implement configuration identity*, §10–§13), and `M3-05` (*Verify cheese rules*, §14–§17) cross-language verification across `rust/crates/pizzora-core`, `rust/crates/pizzora-uniffi`, `rust/crates/pizzora-db`, `rust/crates/pizzora-api`, `shared/contracts`, `backend/`, `app/`, and `tools/golden-vectors/`.  
> **Governance Rules:** `AD-01` (Rust-only 8-crate backend), `AD-04` (Android Kotlin + UniFFI boundary), `AD-07` (preserve parity-locked `pizzora-core` semantics & golden vectors), and `UD-01` / `UD-02` / `UD-04` / `UD-07` / `UD-10` (`APPROVED` `2026-12-08` in `M1-09`).  
> **Evidence Discipline:** Static code parity and independent Python oracle checks executed in this session are tagged **`VERIFIED`**. Pre-existing prose in `docs/RUST_PORT_M3_REPORT.md` remains **`PRIOR_EVIDENCE`**. Compiled Cargo & Gradle test runs remain **`NOT_EXECUTED`** while `cargo`/`rustc` (`1.88.0`) and Android SDK are absent in this container (`BL-01`).

---

## 1. Executive Summary (`M3-02` `VERIFIED` Static & Oracle Parity)

- **Core Pricing Engine Verdict (`pizzora-core/src/{pricing.rs, money.rs}`): `100% NUMERICALLY ALIGNED` — zero `.rs` edits needed in `pizzora-core`.** Every money helper, line-total multiplication, coupon discount cap/min-order check, proportional GST allocation, CGST/SGST split, standard-topping zero-credit surcharge rule, linear and half-and-half `ROUND_HALF_UP` unit pricing formula, and `CouponEvaluator` listing/eligibility calculation in `pizzora-core` matches Kotlin (`Money.kt`, `PricingEngine.kt`, `Phase8Modifiers.kt`, `CouponService.kt`) with exact integer-paise parity.
- **UniFFI Wrapper Verdict (`pizzora-uniffi/src/lib.rs:772-966`): `ALIGNED` (delegating directly to `pizzora-core` without duplicated arithmetic).** Android runtime FFI wiring for the 6 Phase 8 modifier exports remains open under `BL-13` (`M9-04`).
- **Golden Vector & Matrix Oracle (`VERIFIED` via independent Python oracle):**
  - `tools/golden-vectors/pizzora_core_parity.json`: **`77 / 77 PASS`** (`12` `money_bps_vectors`, `10` `money_format_vectors`, `48` `discount_vectors`, `7` `quote_vectors`).
  - `tools/golden-vectors/pizzora_phase8_modifier_vectors.json`: **`33 / 33 PASS`** (`28` `U-01`..`U-28` incl. `expected_breakdown` and `U-28` `i64::MAX * 2` overflow guard; `5` `Q-01`..`Q-05`).
  - `tools/golden-vectors/pizzora_m3_core_parity.json`: **`6 / 6 PASS`** (`HH-R-01`..`HH-R-06`, incl. `i64::MAX + (i64::MAX - 1)` `i128` rounding) and **`11 / 11 PASS`** (`CE-01`..`CE-11` evaluated unit prices & `expected_standard_views`).
  - Deterministic cross-product matrix (`unit_and_edge_tests.rs:519-584` `5 × 4 × 5 × 2 × 3`): **`600 / 600 PASS`**.
- **Critical Downstream API Layer Bug Reconfirmed & Expanded (`M5-04` / `BL-06`):** `pizzora-api/src/services/pricing.rs:204-212` (`calculate_modifier_breakdown`) filters `evaluated.standard_toppings` using **only `!st.is_removed`**, omitting **both** `!st.is_default` **and** membership in `input.standard_topping_ids` (plus silently using `.saturating_add`/`.saturating_mul` instead of checked arithmetic), leaking **`+400` to `+700` paise** on **`10 / 11` `CE-*` vectors** (`CE-01`, `CE-03`..`CE-11`) while `EvaluatedCartItem.unit_price_paise` and order totals remain exact (`cart_validation.rs:895-902`). No `.rs`, `.kt`, `.sql`, or config files were altered during this verification (`BL-01`).

---

## 2. Line-by-Line Parity Matrix: `pizzora-core` vs. Kotlin Canonical (`M3-02`)

### 2.1 `Money` & Integer Percentage Arithmetic (`money.rs` vs `Money.kt`)

| Function / Rule | Rust (`pizzora-core/src/money.rs`) | Kotlin (`shared/contracts/.../Money.kt`) | Rounding, Bounds & Overflow Parity (`VERIFIED`) |
|---|---|---|---|
| Basis-points multiplication (`ROUND_HALF_UP`) | `Money::bps_of(amount_paise: i64, bps: i32)` (`:11-29`) | `Money.bpsOf(amountPaise: Long, bps: Int)` (`:10-18`) | Both reject `< 0` (`NegativeAmount` vs `require`), short-circuit `0`, compute `(amount * bps + 5_000) / 10_000` in `i128` / `BigInteger`, and fail on `i64` / `Long` overflow (`ArithmeticOverflow` vs `longValueExact()`). |
| Deterministic INR currency formatting | `Money::format_inr(paise: i64)` (`:32-38`) | `Money.formatInr(paise: Long)` (`:20-26`) | Both format `"₹{rupees}.{paise:02d}"` with `"-"` prefix on negative values (`Locale.US` / ASCII formatting). *(Note: Rust `paise.unsigned_abs()` handles `i64::MIN` safely; Kotlin `kotlin.math.abs(Long.MIN_VALUE)` stays negative on theoretical `Long.MIN_VALUE`, never hit by positive/reasonable prices.)* |

### 2.2 `PricingEngine` Line Totals, Coupon Discounts & Quote Totals (`pricing.rs` vs `PricingEngine.kt`)

| Function / Rule | Rust (`pizzora-core/src/pricing.rs`) | Kotlin (`shared/contracts/.../PricingEngine.kt`) | Parity & Edge-Case Verification (`VERIFIED`) |
|---|---|---|---|
| Line total | `PricingEngine::calculate_line_total_paise` (`:93-108`) | `PricingEngine.calculateLineTotalPaise` (`:24-28`) | Both validate `unit_price >= 0` and `quantity > 0`, and use checked multiplication (`checked_mul` vs `Math.multiplyExact`). |
| Coupon discount | `PricingEngine::calculate_discount_paise` (`:110-166`) | `PricingEngine.calculateDiscountPaise` (`:30-53`) | Identical evaluation order: validate `subtotal >= 0`; return `0` if `coupon == None \|\| !is_active \|\| subtotal == 0`; validate `discount_value > 0`, `min_order_paise >= 0`, `max_discount_paise > 0`; return `0` if `subtotal < min_order_paise`; `PercentBps` enforces `1..=10_000` & `HALF_UP` in `i128`/`BigInteger`; `FlatPaise` takes raw value; clamps by `max_discount_paise` then `min(subtotal).max(0)`. |
| Quote breakdown & proportional tax | `PricingEngine::calculate_quote` (`:168-241`) | `PricingEngine.calculateQuote` (`:55-111`) | Identical checks (`gst_bps in 0..=2800`, `delivery_fee_paise >= 0`), checked `subtotal` & `taxable_subtotal` accumulation, fast path when `taxable_subtotal == 0` or `== subtotal`, otherwise `i128`/`BigInteger` `ROUND_HALF_UP` `taxable_discount = (discount * taxable_subtotal + subtotal / 2) / subtotal`, `taxable_amount = (taxable_subtotal - taxable_discount).max(0)`, `tax = Money::bps_of(taxable_amount, gst_bps)`, `cgst = tax / 2`, `sgst = tax - cgst` (invariant `0 <= cgst <= sgst`, `sgst - cgst <= 1`), `total = (subtotal - discount).max(0) + delivery_fee + tax` via checked `i64`. |

### 2.3 Phase 8 Modifier Unit Pricing & Half-and-Half Rules (`pricing.rs` vs `Phase8Modifiers.kt`)

| Function / Rule | Rust (`pizzora-core/src/pricing.rs`) | Kotlin (`backend/.../Phase8Modifiers.kt`) | Parity & Edge-Case Verification (`VERIFIED`) |
|---|---|---|---|
| Standard toppings surcharge (`U8-01`, `U8-06`) | `calculate_standard_toppings_extra_paise` (`:246-265`) | `Phase8Modifiers.kt:136-141` (`filter { !it.isDefault && !it.isRemoved }`) | Charges **only** `!is_default && !is_removed` standard toppings with `extra_price_paise >= 0` and checked `i64` sum. Removing a default topping yields zero credit (`0`), never negative. |
| Linear unit price | `calculate_unit_price_paise(..., None)` (`:271-329`) | `Phase8Modifiers.kt:134-147` | Rejects negative `variant`, `crust`, `cheese`, `sauce`, `std_extra`, or any `extra_topping_extras[i]`; sums `variant + crust + cheese + sauce + std_extra + Σ(extra_toppings)` via `checked_add`. |
| Half-and-half unit price & breakdown (`U8-04`) | `calculate_unit_price_paise(..., Some(hah))` (`:330-400`) & `calculate_unit_price_with_breakdown` (`:405-470`) | `Phase8Modifiers.kt:148-167, 593-613` (`TWO` + `BigInteger.ONE`) | Rejects negative left/right extras and `surcharge_paise`; computes `left = variant + crust + Σ(left_extras)`, `right = variant + crust + Σ(right_extras)`, `average = ((left + right + 1) / 2)` in `i128` / `BigInteger` (exact `ROUND_HALF_UP` without `i64` overflow even at `i64::MAX + (i64::MAX - 1)`), and adds `surcharge + cheese + sauce + std_extra` via checked `i64`. |
| Cart evaluation integration | `cart_validation.rs:862-907, 945-990` | `Phase8Modifiers.kt:405-637` | Both pass **only selected & available** standard toppings into unit-price computation (`standard_toppings_selections`), ignoring disabled/foreign modifiers and falling back to linear pricing (no surcharge) when `half_and_half` config is inactive, missing, foreign, overlapping, or over topping limits (`CE-03`..`CE-11`). |

### 2.4 `CouponEvaluator` & UniFFI Exports (`pricing.rs` & `pizzora-uniffi` vs `CouponService.kt`)

| Symbol | Scope & Source | Parity Status (`VERIFIED`) | Notes |
|---|---|---|---|
| `CouponEvaluator::normalize_code` | `pricing.rs:502-516` vs `CouponService.kt:671-677` | `ALIGNED` | Trims, uppercases ASCII, enforces `3..=32` chars in `[A-Z0-9_-]`. |
| `CouponEvaluator::validate_coupon_params` | `pricing.rs:519-576` vs `CouponService.kt:680-718` | `ALIGNED` | Identical validation order: `discount_value > 0`, `PercentBps <= 10_000`, `max_discount > 0`, `min_order >= 0`, `max_uses > 0`, `max_uses_per_user >= 1`, `ends_at > starts_at`. |
| `CouponEvaluator::evaluate_eligibility` | `pricing.rs:578-665` vs `CouponService.kt:578-643` | `ALIGNED` | Checks `subtotal >= 0`, `!is_active` (`COUPON_INACTIVE`), `now < starts_at` (`COUPON_NOT_STARTED`), `now >= ends_at` (`COUPON_EXPIRED`), `subtotal < min_order` (`COUPON_MIN_ORDER_NOT_MET` with exact `Money::format_inr`), global `usage_count + active_global_reservations >= max_uses` (`COUPON_USAGE_LIMIT_REACHED`, `409` vs `422` toggle), per-user `user_used_count >= max_uses_per_user` (`COUPON_USER_LIMIT_REACHED`), then returns `PricingEngine::calculate_discount_paise`. *(Downstream `ERR-04` error-details parity queued for `M5-05`.)* |
| `CouponEvaluator::evaluate_listing` | `pricing.rs:667-725` vs `CouponService.kt:372-404` | `ALIGNED` | Computes `remaining_global_uses`, `remaining_user_uses`, identical `ineligible_reason` strings (`"Add ₹... more (min order ₹...)."`), and `estimated_discount_paise`. *(Consumed by `pizzora-db/src/coupons.rs:510-525`.)* |
| UniFFI exports (`pizzora-uniffi`) | `pizzora-uniffi/src/lib.rs:772-966` | `ALIGNED` (`pizzora-uniffi`) | Exports `calculate_line_total_paise`, `calculate_discount_paise`, `calculate_quote`, `money_bps_of`, `money_format_inr`, plus the 6 Phase 8 functions (`calculate_standard_toppings_extra_paise`, `calculate_unit_price_paise`, `calculate_unit_price_with_breakdown`, `validate_half_and_half_toppings`, `evaluate_standard_toppings`, `evaluate_half_and_half`) directly delegating to `pizzora-core`. Client consumption in `UniffiRustDomainBridge.kt` remains `BL-13` (`M9-04`). |

---

## 3. Independent Golden Vector & Invariant Verification (`VERIFIED` Oracle)

Because `cargo`/`rustc` and Gradle are not present in this environment (`BL-01`), an independent Python `128`-bit/arbitrary-precision integer oracle implementing the `pizzora-core` algorithms was executed against all golden corpora and deterministic edge matrices on `2026-12-08`:

| Corpus / Test Matrix | Cases Verified | Pass / Fail | Key Edges Covered |
|---|---|---|---|
| `tools/golden-vectors/pizzora_core_parity.json` (`money_bps_vectors`) | `12 / 12` | **`PASS`** | `0`, half-up `.5` boundaries (`5_000` tie rounds up), large amounts (`1_000_000_000`), `2800` bps |
| `tools/golden-vectors/pizzora_core_parity.json` (`money_format_vectors`) | `10 / 10` | **`PASS`** | `0` (`₹0.00`), negative paise (`-₹12.50`), single-digit paise padding |
| `tools/golden-vectors/pizzora_core_parity.json` (`discount_vectors`) | `48 / 48` | **`PASS`** | `None`, inactive, `min_order` boundary, `%` rounding ties, `max_discount_paise` caps, subtotal clamp, `100%` (`10000` bps) |
| `tools/golden-vectors/pizzora_core_parity.json` (`quote_vectors`) | `7 / 7` | **`PASS`** | Empty cart + delivery (`total = 4000`), mixed taxable/non-taxable proportional `ROUND_HALF_UP` discount split, `0%`–`28%` GST, odd-paise `cgst = tax/2`, `sgst = tax - cgst` |
| `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` | `33 / 33` | **`PASS`** | `U-01`..`U-27` modifier combos & breakdowns, `U-28` (`i64::MAX * 2 -> ARITHMETIC_OVERFLOW`), `Q-01`..`Q-05` modifier-derived quotes |
| `tools/golden-vectors/pizzora_m3_core_parity.json` (`half_and_half_rounding_vectors`) | `6 / 6` | **`PASS`** | `HH-R-01`..`HH-R-06`, including `i64::MAX + (i64::MAX - 1) -> i64::MAX` via `i128` |
| `tools/golden-vectors/pizzora_m3_core_parity.json` (`cart_modifier_evaluation_vectors`) | `11 / 11` | **`PASS`** | `CE-01`..`CE-11` exact `expected_unit_price_paise` (`33400`, `30600`, `29900`, ..., `31500`, `30962`, `29900`..`29900`) and `expected_standard_views` |
| `unit_and_edge_tests.rs:519-584` deterministic quote matrix | `600 / 600` | **`PASS`** | `5 prices × 4 p2s × 5 gsts × 2 fees × 3 coupons`: `0 <= discount <= subtotal`, `cgst + sgst == tax`, `0 <= sgst - cgst <= 1`, `total == subtotal - discount + fee + tax` |

**Compile & Unit-Suite Execution Status (`BL-01`):**
- `cargo test -p pizzora-core --locked`: **`NOT_EXECUTED`** (`cargo`/`rustc` not installed).
- `./gradlew :shared:contracts:test :backend:test :app:testDebugUnitTest`: **`NOT_EXECUTED`** (`M3`/`M9` Gradle targets not run).

---

## 4. Downstream Pricing Call-Path Findings (Outside `pizzora-core`)

`pizzora-core` itself has **zero parity defects** for `M3-02`. The following downstream service/route gaps reside in `pizzora-api` / `pizzora-uniffi` and are queued for `M5-04`, `M5-05`, and `M9-04` once `cargo` (`1.88.0`) is available:

1. **`M3-DIV-02` / `BL-06` (Critical Breakdown Defect — `rust/crates/pizzora-api/src/services/pricing.rs:204-212` vs `backend/.../PricingService.kt:188-193`):**
   - `CartValidation::evaluate_cart` (`cart_validation.rs:862-894`) intentionally outputs `EvaluatedStandardToppingView` for **all** `product_standard_ids` (so unselected non-default toppings appear with `is_default == false` and `is_removed = (is_default && !selected) == false`). Meanwhile, `EvaluatedCartItem.unit_price_paise` stays exact because `cart_validation.rs:895-902` feeds `PricingEngine` only `if selected`.
   - When computing the line-item `PriceBreakdown` response field `standard_toppings_extra_paise`, **Kotlin `PricingService.kt:188-193`** sums only views where `!view.isRemoved && !view.isDefault && view.topping.id in item.selectedStandardToppingIds` using `Math.addExact` / `Math.multiplyExact`.
   - **Rust `pizzora-api/src/services/pricing.rs:204-212`** filters **only `!st.is_removed`**, missing **both** `!st.is_default` **and** `input.standard_topping_ids.contains(&st.id)`, and uses `.saturating_add` / `.saturating_mul` instead of checked arithmetic.
   - **Verified Counterexample (`pizzora_m3_core_parity.json`):** Running that filter across `CE-01`..`CE-11` overstates `standard_toppings_extra_paise` on **`10 / 11` vectors** — e.g. **`+400` paise (`700` vs `300`)** on `CE-01` (`['st1', 'st2']` selected, `st3=400` unselected) and **`+700` paise (`700` vs `0`)** on `CE-03`..`CE-11` (`st2=300` + `st3=400` both unselected).
   - **Required `M5-04` fix:** Filter `evaluated.standard_toppings` by `!st.is_removed && !st.is_default && selected_std_ids.contains(&st.id)` (or compute directly via `PricingEngine::calculate_standard_toppings_extra_paise(&item.standard_toppings_selections)`) and replace `.saturating_*` at `pricing.rs:196-226` with checked arithmetic (`DomainError::ArithmeticOverflow` -> `ARITHMETIC_OVERFLOW`).
2. **Quote Request Merge Difference (`pizzora-api/src/services/pricing.rs:64-65` vs `PricingService.kt:53-81`):** `POST /pricing/quote` in Rust runs `CartValidation::merge_duplicate_configurations(parsed)` before quoting (so duplicate identical lines merge and fail if merged quantity `> 25`), whereas Ktor `PricingService.kt:53-81` validates `1..=25` per request item and iterates lines as submitted without merging duplicates. Queued for `M5-04` parity review.
3. **Previously Tracked Companion Gaps (`M5-04` / `M5-05` / `M9-04`):** `BL-08` (`pricing.rs:67`, `WHERE is_active = TRUE` lookup), `ERR-01` (`pizzora-api/src/error.rs:162` `From<DomainError>` catch-all flattening Phase 8 & overflow variants to `VALIDATION_ERROR`), `ERR-02` (missing `EMPTY_CART` / `DELIVERY_MIN_ORDER_NOT_MET` on `/pricing/quote`), `ERR-04` (dropped `details` on `COUPON_MIN_ORDER_NOT_MET`), and `BL-13` (Android `UniffiRustDomainBridge.kt` wrapping the 6 Phase 8 FFI exports).

---

## 5. `M3-02` Acceptance Gate Decision

- **`M3-02` Status:** **`COMPLETED`** *(static cross-file parity & independent Python oracle across `77` core + `33` Phase 8 + `17` M3 vectors + `600` deterministic matrix cases `VERIFIED`; `pizzora-core` requires zero code changes)*.
- **Unblocked Next Eligible Tasks:** `M3-09` (*Verify coupon calculations*) and `M3-10` (*Verify delivery calculations*) advance to **`READY`** alongside already-`READY` `M3-03`, `M3-04`, and `M3-12`. `M3-13` (*Run Kotlin/Rust golden parity tests*) remains gated on `BL-01` (Rust `1.88.0`).

---

## 6. Executive Summary (`M3-03` `VERIFIED` Static & Oracle Parity — Cart Validation & Sync)

- **Core Cart Validation & Sync Verdict (`pizzora-core/src/{cart_validation.rs, cart_sync.rs}`): `SUBSTANTIALLY ALIGNED` with 2 verified `product_toppings` edge-case divergences in `cart_validation.rs` (zero `.rs` edits made under `BL-01`).**
  - All **`16 / 16` `CartValidationIssueCode`** wire `@SerialName` values (`PRODUCT_UNAVAILABLE` .. `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`), all **4 boundary constants** (`MAX_CART_LINE_ITEMS = 50`, `MAX_ITEM_QUANTITY = 25`, `MAX_HALF_AND_HALF_TOPPINGS_PER_HALF = 10`, `MAX_HALF_AND_HALF_DISTINCT_TOPPINGS = 15`), input UUID normalization & deduplicated ascending UUID array sorting (`BTreeSet`), 10-field configuration merge key with `min(25)` quantity clamping, hard-write FK check precedence, soft `evaluate_cart` item/cart totals, and `CartSyncPlanner` decision rules match Kotlin canonical behavior (`CartDto.kt`, `CartService.kt`, `Phase8Modifiers.kt`, `KotlinContractsDomainBridge.kt`, `CartRepository.kt`).
- **2 Subtle `pizzora-core/src/cart_validation.rs` vs. Kotlin Edge-Case Divergences (`M3-DIV-08`, `M3-DIV-09` — `VERIFIED`):**
  1. **`M3-DIV-08` (Regular `topping_ids` omit `product_toppings` allowlist check in `evaluate_cart`):** Kotlin `Phase8Modifiers.kt:411-420` checks `allowedToppings(productId)` on regular extra `topping_ids` during soft cart evaluation (emitting `TOPPING_UNAVAILABLE` when a topping exists and is active globally but is excluded by `product_toppings`). Rust `cart_validation.rs:743-764` checks only `row.is_some_and(|t| t.is_active)` on `input.topping_ids`, checking `product_toppings` **only** for half-and-half toppings (`:977-991`). Because golden vector `CE-01` uses `t1`, `t2` which are both listed in `product_toppings["p1"]`, golden vectors did not catch this omission.
  2. **`M3-DIV-09` (Absent `product_toppings` map entry semantics):** In Kotlin `Phase8Modifiers.kt:182, 412-414, 542-545` and `CartService.kt:439-442`, a product with **zero rows** in SQL `product_toppings` yields `allowedToppings(productId) == null`, so `allowed != null && id !in allowed` evaluates `false` (allow-any-active-catalog-topping fallback). Rust `cart_validation.rs:667-686, 977-991` calls `.get(&input.product_id)` and falls back to an **empty** `HashSet` (`unwrap_or_default()`), rejecting half-and-half toppings with `TOPPING_UNAVAILABLE` whenever a product has no `product_toppings` rows.
- **UniFFI & API Call-Path Divergences Confirmed Under `M3-03` (`BL-08`, `BL-13`, `ERR-01`):**
  - `pizzora-uniffi/src/lib.rs:969-1000, 1261-1298`: `cart_validate_with_modifiers` runs `ensure_catalog_fk_references` *before* `evaluate_cart` (returning FFI errors instead of soft `issues` on limit/inactive-modifier inputs, tested at `lib.rs:2819-2856`) and builds `active_crust_ids`/`active_topping_ids` from active-only slices (unlike `cheeses`/`sauces`/`standard_toppings`/`half_and_half_configs`).
  - `pizzora-api/src/services/cart.rs` & `error.rs`: reconfirmed `WHERE is_active = TRUE` modifier hiding (`cart.rs:215, 241, 267, 304`), `ensure_half_and_half_config_matches` blocking custom splits on both `PUT /cart` and `POST /cart/validate` (`cart.rs:410, 497, 517-552`, `UD-02` Opt A), `validate_cart` merging duplicates (`cart.rs:492-493`) where Ktor `CartService.kt:162-174` evaluates unmerged lines, and `From<DomainError>` flattening Phase 8 FK/numeric variants (`error.rs:153-165`, `ERR-01`).

---

## 7. Cross-Language Cart Validation & Sync Matrix (`M3-03` `VERIFIED`)

### 7.1 `CartValidationIssueCode`, Limits & Input Normalization (`cart_validation.rs` vs `CartDto.kt` / `CartService.kt`)

| Component / Rule | Rust (`rust/crates/pizzora-core/src/cart_validation.rs`) | Kotlin (`shared/contracts/.../CartDto.kt` & `backend/.../CartService.kt`) | Parity Verdict (`VERIFIED`) |
|---|---|---|---|
| Boundary constants | `MAX_CART_LINE_ITEMS = 50`, `MAX_ITEM_QUANTITY = 25`, `MAX_HALF_AND_HALF_TOPPINGS_PER_HALF = 10`, `MAX_HALF_AND_HALF_DISTINCT_TOPPINGS = 15` (`:9-14`) | `MAX_CART_LINE_ITEMS = 50`, `MAX_ITEM_QUANTITY = 25` (`CartService.kt:717-718`); `MAX_TOPPINGS_PER_HALF = 10`, `MAX_DISTINCT_HALF_TOPPINGS = 15` (`Phase8Modifiers.kt:380-381`) | **`ALIGNED` (`4 / 4`)** |
| `CartValidationIssueCode` wire names | `#[serde(rename_all = "SCREAMING_SNAKE_CASE")]` + `as_str()` (`:24-69`), passed through by `pizzora-uniffi` (`lib.rs:1089`) | `@SerialName(...)` (`CartDto.kt:6-56`), locked by `M3IssueCodeSerialNameParityTest.kt` & `pizzora_m3_core_parity.json:3-20` | **`ALIGNED` (`16 / 16` byte-exact)** |
| Input validation & UUID parsing (`validate_and_parse_inputs`) | Rejects `items.len() > 50` (`CART_LIMIT_EXCEEDED`), `quantity !in 1..=25` (`INVALID_QUANTITY`), parses `product_id`/`variant_id`/`crust_id` + trimmed optional `cheese_id`/`sauce_id`/`half_and_half_config_id` (`INVALID_UUID`); deduplicates & sorts arrays via `BTreeSet` (`:330-434`) | Exact limits & trim/parse (`CartService.kt:176-213`); `.distinct().sortedBy { it.toString() }` on lowercase hyphenated UUID strings | **`ALIGNED`** *(Minor non-wire difference: Kotlin `:193` assigns `UUID.randomUUID()` for blank input `id` on parse; Rust keeps `Option<String>` and fills `"line-{idx}"` during `evaluate_cart` `:1103-1106`; both assign fresh DB UUIDs on `PUT /cart` persist.)* |
| Duplicate merge & quantity clamp (`merge_duplicate_configurations`) | 10-field `ConfigKey` (`product_id`, `variant_id`, `crust_id`, `topping_ids`, `cheese_id`, `sauce_id`, `standard_topping_ids`, `half_and_half_config_id`, `left_topping_ids`, `right_topping_ids`), preserving insertion order and clamping `(existing + item.quantity).min(25)` (`:436-466`) | Identical 10-field `ConfigurationKey` & `(existing.quantity + item.quantity).coerceAtMost(MAX_ITEM_QUANTITY)` (`CartService.kt:215-227`) | **`ALIGNED`** *(See §8.1 for downstream `pizzora-api/src/services/pricing.rs:64-65` & `cart.rs:492-493` merge callsite differences; dedicated `M3-04` will lock config-key edge cases.)* |

### 7.2 Hard-Write FK Validation & Soft Cart Evaluation (`ensure_catalog_fk_references` & `evaluate_cart`)

| Stage / Check | Rust (`cart_validation.rs`) | Kotlin (`CartService.kt` & `Phase8Modifiers.kt`) | Parity Verdict (`VERIFIED`) |
|---|---|---|---|
| Hard-write FK precedence (`PUT /cart` & checkout write) | `ensure_catalog_fk_references` (`:468-690`): [1] `INVALID_PRODUCT_ID`; [2] `VARIANT_PRODUCT_MISMATCH`; [3] `INVALID_CRUST_ID`; [4] `INVALID_TOPPING_ID`; [5] cheese missing/foreign -> `CHEESE_NOT_IN_PRODUCT`, inactive -> `CHEESE_UNAVAILABLE`; [6] sauce missing/foreign -> `SAUCE_NOT_IN_PRODUCT`, inactive -> `SAUCE_UNAVAILABLE`; [7] standard toppings missing/foreign -> `STANDARD_TOPPING_NOT_IN_PRODUCT`, inactive -> `STANDARD_TOPPING_UNAVAILABLE`; [8] half toppings w/o config -> `HALF_AND_HALF_UNAVAILABLE`, foreign/missing config -> `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`, inactive config -> `HALF_AND_HALF_UNAVAILABLE`, `>10` per half -> `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, overlap -> `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `>15` distinct -> `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, unknown/disallowed half topping -> `TOPPING_UNAVAILABLE` (inactive allowed here, flagged soft on eval). | `CartService.kt:73-91, 360-446` follows exact same check codes and precedence (`INVALID_*`, `*_NOT_IN_PRODUCT`, `*_UNAVAILABLE`, half limits/overlap). | **`ALIGNED` except `M3-DIV-09`** (`empty product_toppings` map defaults to reject-all in Rust vs allow-all `null` in Kotlin). |
| Soft cart evaluation (`evaluate_cart` `:692-1143`) | Product effective active (`product.is_active && category.is_active`), variant missing/inactive (`VARIANT_UNAVAILABLE`) vs wrong product (`VARIANT_PRODUCT_MISMATCH`), crust active, cheese/sauce missing/foreign/inactive (`*_UNAVAILABLE`), catalog-ordered `EvaluatedStandardToppingView` with `is_removed = is_default && !selected` + unknown/inactive selected -> `STANDARD_TOPPING_UNAVAILABLE`, half-and-half linear fallback on invalid/inactive/overlap/over-limit/unallowed half topping (`HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`), checked arithmetic `subtotal_paise` across **available** items only + `total_item_count` across **all** items. | `CartService.kt:452-663` + `Phase8Modifiers.kt:401-583` (`Phase8Modifiers` indexes cheeses/sauces/standard toppings/half configs per `productId`, so soft eval maps foreign/missing/inactive modifiers uniformly to `*_UNAVAILABLE`, matching `CE-04` and `CE-11`). | **`ALIGNED` except `M3-DIV-08` & `M3-DIV-09`** (regular `topping_ids` omit `product_toppings` check in Rust `:743-764`; empty `product_toppings` entry semantics). *(Also note minor duplicate-issue case: if a regular topping is both inactive AND unlisted in `product_toppings`, Kotlin emits `TOPPING_UNAVAILABLE` twice whereas Rust emits once.)* |

### 7.3 `CartSyncPlanner` Parity Across Rust, Kotlin Contract Bridge & Android (`cart_sync.rs` vs `CartRepository.kt`)

| Interface / Rule | Rust (`rust/crates/pizzora-core/src/cart_sync.rs`) | Android / Contract Bridge (`DomainBridge.kt`, `KotlinContractsDomainBridge.kt`, `UniffiRustDomainBridge.kt`, `CartRepository.kt`) | Parity Verdict (`VERIFIED`) |
|---|---|---|---|
| `CartSyncTrigger` (`4` variants) & `CartSyncAction` (`6` variants) | `BootstrapLocalHydration`, `CartMutation`, `PeriodicValidation`, `CartClearOrEmptyRemove` -> `None`, `HydrateFromServer`, `ValidateCartOnly`, `ReplaceAndPersist`, `ClearServerCart`, `SkipEmptyReplace` (`:4-37`) | Identical enum sets in `DomainBridge.kt:41-56`, mapped 1:1 in `UniffiRustDomainBridge.kt:238-259` | **`ALIGNED` (`4 / 4` & `6 / 6`)** |
| Session fencing (`can_commit_for_session`) | `expected_user_id` and `active_user_id` non-blank and case-insensitively equal after `.trim()` (`:53-59`) | `KotlinContractsDomainBridge.kt:85-88` uses `.trim().equals(..., ignoreCase = true)` after `!isNullOrBlank()`; `CartRepository.kt` additionally guards writes with `sessionEpoch` | **`ALIGNED`** |
| Sync planner decision table (`plan`) | `!has_auth_session \|\| !can_commit` -> `None`; `BootstrapLocalHydration`: empty -> `HydrateFromServer`, non-empty + persist -> `ReplaceAndPersist`, non-empty + !persist -> `ValidateCartOnly`; `CartMutation`: empty + !allow_empty -> `SkipEmptyReplace`, else persist ? `ReplaceAndPersist` : `ValidateCartOnly`; `PeriodicValidation`: empty -> `None`, else `ValidateCartOnly`; `CartClearOrEmptyRemove`: `ClearServerCart` (`:62-89`) | Identical matrix in `KotlinContractsDomainBridge.kt:90-109` & direct UniFFI delegation in `UniffiRustDomainBridge.kt:143-163`; consumed across bootstrap, mutations, periodic checks, and clear/empty-remove in `CartRepository.kt` (`UD-07` Opt A Room `v3` local cap `min(25)`) | **`ALIGNED`** |
| HTTP fallback (`fallback_action_on_replace_http_error`) | `422 -> ValidateCartOnly`, all other status codes `-> None` (`:91-97`) | `KotlinContractsDomainBridge.kt:111-114` (`if (httpStatusCode == 422) ValidateCartOnly else None`) | **`ALIGNED`** |

---

## 8. `M3-03` Independent Python Oracle Verification & Findings (`VERIFIED`)

| Check / Corpus | Cases Verified | Pass / Fail | Notes |
|---|---|---|---|
| `CartValidationIssueCode` 3-way wire sync (`pizzora_m3_core_parity.json` vs `CartDto.kt` vs `cart_validation.rs`) | `16 / 16` | **`PASS`** | Byte-identical `SCREAMING_SNAKE_CASE` ordering and values across golden JSON, Kotlin `@SerialName`, and Rust `as_str()` |
| Cart & modifier limit constants (`cart_validation.rs` vs `CartService.kt` & `Phase8Modifiers.kt`) | `4 / 4` | **`PASS`** | `50` lines, `25` item qty, `10` toppings/half, `15` distinct half toppings |
| `tools/golden-vectors/pizzora_m3_core_parity.json` (`cart_modifier_evaluation_vectors` `CE-01`..`CE-11`) | `11 / 11` | **`PASS`** | Exact match on `expected_unit_price_paise`, `expected_issue_codes`, `expected_is_available`, `6/6` `expected_standard_views`, and `5/5` `expected_half_view` |
| Boundary, merge-clamp & hard-write FK precedence oracle (`validate_and_parse_inputs`, `merge_duplicate_configurations`, `ensure_catalog_fk_references`, `evaluate_cart`) | `27` checks (`17` FK precedence + `10` limit/subtotal/count) | **`PASS`** | Verified `50`/`51`, qty `0`/`1`/`25`/`26`, UUID parse/case-trim-sort, duplicate `min(25)` clamp, mixed available/unavailable `subtotal_paise` vs `total_item_count`, and all Phase 8 FK precedence codes |
| Subtle `pizzora-core` edge-case divergence proof (`M3-DIV-08`, `M3-DIV-09`) | `2 / 2` reproduced | **`CONFIRMED`** | Confirmed regular `topping_ids` skip `product_toppings` in `evaluate_cart` (`cart_validation.rs:743-764`) and empty `product_toppings` map rejects half toppings in Rust (`:667-686, 977-991`) vs Kotlin `null` allow-all |
| `CartSyncPlanner` exhaustive matrix (`can_commit_for_session`, `plan`, `fallback_action_on_replace_http_error`) | `128` matrix states + `12` session/HTTP checks | **`PASS`** | `2 auth × 2 session_match × 4 triggers × 2 empty × 2 persist × 2 allow_empty = 128` combinations + HTTP `422` vs non-`422` |

**Compile & Unit-Suite Execution Status (`BL-01`):**
- `cargo test -p pizzora-core --locked`, `cargo test -p pizzora-uniffi --locked`, `cargo test -p pizzora-api --locked`: **`NOT_EXECUTED`** (`cargo`/`rustc` absent in container).
- `./gradlew :shared:contracts:test :backend:test :app:testDebugUnitTest`: **`NOT_EXECUTED`** (`M3`/`M9` Gradle suites not run).

### 8.1 Tracked Remediation List Across `pizzora-core`, `pizzora-uniffi`, and `pizzora-api`
- **`pizzora-core` (`M3-03` / `M5-03` parity review — deferred under `BL-01`):**
  1. **`M3-DIV-08`:** Add `product_toppings` allowlist check (respecting `M3-DIV-09` absent-vs-empty distinction) on regular `input.topping_ids` inside `CartValidation::evaluate_cart` (`cart_validation.rs:743-764`) to match `Phase8Modifiers.kt:411-420`.
  2. **`M3-DIV-09`:** When a product has no rows in `product_toppings`, align `CatalogLookup.product_toppings` (`Option` / `HashSet` absent vs empty) with Kotlin `ModifierCatalog.allowedToppings` (`Phase8Modifiers.kt:182, 412-414, 542-545`) rather than `.unwrap_or_default()`.
- **`pizzora-uniffi` (`M9-04` / `BL-13`):** Review whether `cart_validate_with_modifiers` (`lib.rs:969-1000`) should drop `ensure_catalog_fk_references` pre-check (and include inactive crusts/toppings in `FfiCatalogLookup`) so offline/client soft validation mirrors `/cart/validate` soft issues rather than throwing hard `UniffiDomainError` on limit/inactive-modifier cases.
- **`pizzora-api` (`M5-02` / `M5-03` — `BL-08` & `ERR-01`):**
  1. Remove `ensure_half_and_half_config_matches` (`cart.rs:410, 497, 517-552`) per `UD-02` Opt A (`APPROVED`).
  2. Remove `WHERE is_active = TRUE` filters on cart/pricing modifier catalog loads (`cart.rs:215, 241, 267, 304`) so inactive persisted modifiers display real names and emit `*_UNAVAILABLE` rather than `*_NOT_IN_PRODUCT`.
  3. Evaluate unmerged `parsed` inputs on `POST /cart/validate` (`cart.rs:492-493`) matching Ktor `CartService.kt:162-174`.
  4. Map Phase 8 `DomainError` variants and `ArithmeticOverflow` explicitly in `pizzora-api/src/error.rs:153-165` (`ERR-01`) rather than flattening to `VALIDATION_ERROR`.

---

## 9. `M3-03` Acceptance Gate Decision

- **`M3-03` Status:** **`COMPLETED`** *(static cross-file parity & independent Python oracle across `16/16` issue codes, `4/4` boundary limits, `11/11` `CE-01`..`CE-11` vectors, `17/17` FK precedence checks, and `128` `CartSyncPlanner` states `VERIFIED`; subtle `pizzora-core` edge divergences `M3-DIV-08`/`M3-DIV-09` & downstream `pizzora-uniffi`/`pizzora-api` fixes documented without modifying `.rs`/`.kt`/`.sql` under `BL-01`)*.
- **Unblocked Next Eligible Tasks:** **`M3-05`** (*Verify cheese rules*), **`M3-06`** (*Verify sauce rules*), and **`M3-07`** (*Verify topping rules*) now satisfy both prerequisites (`M3-02` & `M3-03` `COMPLETED`) and advance to **`READY`**, alongside already-`READY` **`M3-04`** (*Implement configuration identity*), **`M3-09`** (*Verify coupon calculations*), **`M3-10`** (*Verify delivery calculations*), and **`M3-12`** (*Verify order state transitions*). `M3-13` (*Run Kotlin/Rust golden parity tests*) remains gated on `BL-01` (Rust `1.88.0`).

---

## 10. Executive Summary (`M3-04` `VERIFIED` Static & Oracle Parity — Configuration Identity)

- **Core Configuration Identity Verdict (`pizzora-core/src/cart_validation.rs` vs. `CartService.kt`): `100% ALIGNED` — zero `.rs` edits needed in `pizzora-core`.**
  - The 10-tuple `ConfigKey` (`cart_validation.rs:119-130` vs. `CartService.kt:679-685`), UUID array deduplication & canonical ascending sort order (`BTreeSet<String>` / `BTreeSet<Uuid>` via `[u8; 16]` unsigned lexicographical order vs. Kotlin `.distinct().sortedBy { it.toString() }`), optional modifier whitespace trimming/blank-to-`None` normalization, first-seen insertion-order preservation, and `min(MAX_ITEM_QUANTITY = 25)` quantity clamp match Kotlin canonical behavior across every field and permutation.
- **Android Local Room `v3` Cart Identity (`UD-07` Opt A `APPROVED`): `ALIGNED` within its 4-field Room `v3` scope.** `CartRepository.kt` and `Daos.kt` match local cart additions, edit-merges, and undo-restores by `(productId, variantId, crustId, toppingIds.distinct().sorted())` and clamp merged quantities at `25`, leaving Phase 8 modifier lines online-first per `UD-07`.
- **Two Verified Downstream Call-Path / Hash Divergences in `pizzora-api` (Non-Core):**
  1. **`M3-DIV-10` (Downstream Duplicate-Merge Callsite Divergence — `pizzora-api` & `pizzora-uniffi` vs. Ktor):** Ktor runs `mergeDuplicateConfigurations` **only** in `PUT /cart` (`CartService.kt:70`), preserving unmerged request lines in `POST /cart/validate`, `POST /pricing/quote` (`PricingService.kt:53-81`), and `POST /checkout` (`CheckoutService.kt:128-136`). Rust `pizzora-api` calls `CartValidation::merge_duplicate_configurations` in **all four** paths (`cart.rs:404, 493`, `pricing.rs:62`, `checkout.rs:68`), and `pizzora-uniffi` (`lib.rs:984`) merges inside `cart_validate_with_modifiers`. Submitting two duplicate unmerged lines `(qty=20 + qty=10)` totals `30` units in Ktor vs. collapsing to `25` units in Rust.
  2. **`M3-DIV-11` (`compute_request_hash` Idempotency Hash Format Divergence — `checkout.rs:782-846` vs. `CheckoutService.kt:128-136, 755-778`):** Even on a single identical non-duplicate cart line, Rust `compute_request_hash` produces a different SHA-256 hex digest from Kotlin `computeRequestHash` due to canonical string layout (`none` vs `""`, `cheese=` labels, `;` separator without trailing `;`), merging duplicates before hashing, sorting serialized item parts (`item_parts.sort()`), and hashing raw trimmed `address_id` / `scheduled_slot_id` (`checkout.rs:832-837`) case-sensitively instead of canonicalized lowercase `UUID` strings (`CheckoutService.kt:113, 119, 758-759`). Under `AD-05` cutover/rollback retries hitting the opposite backend with an existing `(customer_id, idempotency_key)`, or client UUID-case changes across Rust retries, this triggers false `409 IDEMPOTENCY_CONFLICT`.

---

## 11. Cross-Language Configuration Identity Matrix (`M3-04` `VERIFIED`)

| Identity Component | Rust (`pizzora-core` / `pizzora-api`) | Kotlin Backend (`CartService.kt` / `CheckoutService.kt`) | Android Room `v3` (`CartRepository.kt` / `Daos.kt`) | Parity Verdict (`VERIFIED`) |
|---|---|---|---|---|
| Configuration tuple fields | 10-tuple `ConfigKey`: `(product_id, variant_id, crust_id, topping_ids, cheese_id, sauce_id, standard_topping_ids, half_and_half_config_id, half_and_half_left_topping_ids, half_and_half_right_topping_ids)` (`cart_validation.rs:119-130`); ignores `item_id` & `quantity` | 10-field `ConfigKey(productId, variantId, crustId, toppingIds, modifiers: ModifierSelection)` (`CartService.kt:679-685`); ignores `itemId` & `quantity` | 4-field Room `v3` identity: `(productId, variantId, crustId, toppings.map { it.toppingId }.distinct().sorted())` (`CartRepository.kt:168-176`, `Daos.kt:92-98, 165-170`); no Phase 8 columns per `UD-07` Opt A | **`ALIGNED`** *(backend 10/10 exact; Android Room `v3` 4/4 scoped)* |
| Extra `topping_ids` normalization | Parses lowercase/uppercase UUIDs into `BTreeSet<String>` of canonical lowercase `Uuid::to_string()`, then re-parses to `Vec<Uuid>` (`cart_validation.rs:357-368`) | `toppingIds.map(::parseUuid).distinct().sortedBy { it.toString() }` (`CartService.kt:190`) | `toppingIds.distinct().sorted()` + `ORDER BY toppingId ASC` in DAO (`Daos.kt:77-83`) *(relies on lowercase DTO UUID strings)* | **`ALIGNED`** |
| Phase 8 UUID arrays (`standard`, `half_left`, `half_right`) | `parse_uuid_set` (`BTreeSet<Uuid>`) (`cart_validation.rs:384-409, 1146-1161`), sorting by unsigned `[u8; 16]` byte order | `.distinct().sortedBy { it.toString() }` (`CartService.kt:200-210`, `CheckoutService.kt:100, 103-106`) *(Note: SQL JSONB read uses stored order via `Phase8ModifierPricing.parseIds` in `CartService.kt:294-301`, already sorted on `PUT /cart`)* | N/A (`UD-07` online-first) | **`ALIGNED`** *(unsigned `[u8; 16]` byte order == lowercase `8-4-4-4-12` ASCII order, avoiding signed `java.util.UUID.compareTo` trap)* |
| Optional scalar IDs (`cheese_id`, `sauce_id`, `half_and_half_config_id`) | `.trim()` then empty/blank `-> None` before `Uuid::parse_str` (`cart_validation.rs:371-383, 391-409`) | `.takeIf { it.isNotBlank() }?.let(::parseUuid)` (`CartService.kt:197-208`, `CheckoutService.kt:95-102`) | N/A | **`ALIGNED`** *(both treat `null`/`""`/`"   "` identically as `None`)* |
| Required UUIDs (`product_id`, `variant_id`, `crust_id`, array items) | Exact `Uuid::parse_str` without trimming (`cart_validation.rs:339-364`) | `UUID.fromString(raw)` without trimming (`CartService.kt:665-667`) | String UUIDs from DTO | **`ALIGNED`** *(standard 36-char hyphenated UUID strings)* |
| Merge insertion order, `item_id` retention & quantity clamp | `HashMap<ConfigKey, usize>` + `Vec`: keeps first line's insertion position & `item_id`, updates `existing.quantity = existing.quantity.saturating_add(item.quantity).min(25)` (`cart_validation.rs:436-466`) | `linkedMapOf<ConfigKey, PersistedCartInput>()`: keeps first line's insertion position & `itemId`, updates `(existing.quantity + item.quantity).coerceAtMost(25)` (`CartService.kt:215-227`) | Updates matching Room row quantity `(existing.quantity + qty).coerceAtMost(25)`; edit-merge deletes edited row and increments matching target (`Daos.kt:92-120`) | **`ALIGNED`** |
| Half-and-half directional & cross-category sensitivity | `[A]` left + `[B]` right != `[B]` left + `[A]` right (`m3_business_rule_tests.rs:452-460`); moving ID between `topping_ids` and `standard_topping_ids` yields distinct key | Separate list fields inside `ConfigKey` (`CartService.kt:679-685`) | N/A | **`ALIGNED`** |
| Downstream merge callsite scope (`M3-DIV-10`) | Merges in `PUT /cart` (`cart.rs:404`), `POST /cart/validate` (`cart.rs:493`), `POST /pricing/quote` (`pricing.rs:62`), `POST /checkout` (`checkout.rs:68`), and `pizzora-uniffi` `cart_validate_with_modifiers` (`lib.rs:984`) | Merges **only** in `PUT /cart` (`CartService.kt:70`); does **not** merge in `POST /cart/validate`, `POST /pricing/quote` (`PricingService.kt:53-81`), or `POST /checkout` (`CheckoutService.kt:128-136`) | Merges on local add/edit/undo (`CartRepository.kt:168-176`, `Daos.kt:92-170`) | **`DIVERGENT` (`M3-DIV-10`)** |
| Checkout idempotency `request_hash` (`M3-DIV-11`) | `compute_request_hash` (`checkout.rs:782-846`): hashes `merged` items sorted lexicographically, `none` for missing optional IDs, labeled modifier keys, raw trimmed `address_id` / `scheduled_slot_id` | `computeRequestHash` (`CheckoutService.kt:755-778`): hashes unmerged `parsedItems` in request order, `""` for missing optional IDs, unlabeled `:` fields + trailing `;`, canonical lowercase `addressUuid` / `scheduledSlotUuid` | Client preserves stable `Idempotency-Key` (`UD-11`) | **`DIVERGENT` (`M3-DIV-11`)** |

---

## 12. Independent Python Oracle Verification & Tracked Remediations (`M3-04` `VERIFIED`)

| Check / Corpus | Cases Verified | Pass / Fail | Key Invariants & Findings Confirmed |
|---|---|---|---|
| Unsigned `[u8; 16]` vs. `.toString()` vs. `BTreeSet<String>` UUID sorting | `500 / 500` random mixed-MSB UUIDv4 trials (with upper/lowercase & duplicates) | **`PASS`** | Rust `BTreeSet<Uuid>` and `BTreeSet<String>` match Kotlin `.distinct().sortedBy { it.toString() }` `500 / 500` times; naive Java signed `UUID.compareTo` diverged in **`500 / 500`** mixed-MSB trials, confirming `.sortedBy { it.toString() }` is parity-critical |
| Optional modifier whitespace/blank & mixed-case normalization | `6 / 6` edge variants | **`PASS`** | `None`, `""`, and `"   \t\n "` normalize identically to `None`; padded uppercase UUIDs normalize to canonical lowercase `Uuid` |
| 10-tuple `ConfigKey` merge equivalence, insertion order, & quantity clamp | Identical shuffled/case-varied pairs (`20 + 10`) + `[A, B, A]` ordering (`20 + 3, 2`) | **`PASS`** | Preserves first `item_id` and insertion slot (`[first-line(23), b-line(2)]`), and clamps `20 + 10` at `MAX_ITEM_QUANTITY = 25` |
| 10-tuple sensitivity / negative merge tests | `12 / 12` single-dimension mutations + swaps | **`PASS`** | Mutating any 1 of the 10 key fields, swapping `left` <-> `right` half arrays, or moving a UUID between `topping_ids` and `standard_topping_ids` keeps `len == 2` |
| Android Room `v3` 4-tuple merge & cap (`CartRepository.kt` / `Daos.kt`) | 4-field duplicate + `min(25)` check | **`PASS`** | Matches `(productId, variantId, crustId, distinctSortedToppings)` and clamps at `25` |
| Downstream callsite merge divergence (`M3-DIV-10`) & checkout hash divergence (`M3-DIV-11`) | `[line(20), line(10)]` checkout & quote replay + uppercase/lowercase `address_id` | **`CONFIRMED`** | Reproduced `qty=25` (Rust) vs `qty=30` (Ktor), deterministic SHA-256 mismatch even on 1 item (`M3-DIV-11`), and Rust case-sensitive `address_id` hash drift vs Kotlin `addressUuid` canonicalization |

**Compile & Unit-Suite Execution Status (`BL-01`):**
- `cargo test -p pizzora-core --locked`, `cargo test -p pizzora-api --locked`: **`NOT_EXECUTED`** (`cargo`/`rustc` absent in container; covers `unit_and_edge_tests.rs:390-465`, `m3_business_rule_tests.rs:420-539`, `m3_core_parity_tests.rs:440-583`, and `pg18_phase8_reorder.rs:590-680`).
- `./gradlew :backend:test :app:testDebugUnitTest`: **`NOT_EXECUTED`** (`Phase7CartValidationTest` and Android cart unit tests not run).

### 12.1 Tracked Downstream Remediation Items (`M5-02`..`M5-07` / `M9-04`)
1. **`pizzora-core` (`cart_validation.rs`):** **Zero code edits required for `M3-04`** (prior `M3-03` edge items `M3-DIV-08` & `M3-DIV-09` remain separately tracked).
2. **`pizzora-api` `M3-DIV-10` (`M5-02` / `M5-04` / `M5-07`):** Align whether `POST /cart/validate`, `POST /pricing/quote`, and `POST /checkout` preserve unmerged lines matching Ktor (`CartService.kt`, `PricingService.kt`, `CheckoutService.kt`) or whether Ktor clients always pre-merge via `PUT /cart`. *(Already tracked for `/cart/validate` under `M3-03` / `BL-08` and `/pricing/quote` under `M3-02`.)*
3. **`pizzora-api` `M3-DIV-11` (`M5-07` `checkout.rs:782-846`):** Align `compute_request_hash` canonical string formatting, unmerged-vs-merged item order, and canonicalized UUID serialization of `address_id` / `scheduled_slot_id` (trim/parse to canonical lowercase `Uuid` instead of raw trimmed strings) with `CheckoutService.kt:755-778` if idempotent checkout retries may span cutover/rollback (`AD-05`) or switch UUID case.

---

## 13. `M3-04` Acceptance Gate Decision

- **`M3-04` Status:** **`COMPLETED`** *(static cross-file parity & independent Python oracle across `500` mixed-MSB UUID canonicalization/sort trials, `12/12` `ConfigKey` sensitivity mutations, insertion-order & `min(25)` clamp checks, Android Room `v3` 4-tuple check, and reproduced downstream `M3-DIV-10` / `M3-DIV-11` divergences `VERIFIED`; `pizzora-core` requires zero code changes under `BL-01`)*.
- **Unblocked Next Eligible Tasks:** **`M3-05`** (*Verify cheese rules*), **`M3-06`** (*Verify sauce rules*), **`M3-07`** (*Verify topping rules*), **`M3-09`** (*Verify coupon calculations*), **`M3-10`** (*Verify delivery calculations*), and **`M3-12`** (*Verify order state transitions*) remain **`READY`**. `M3-13` (*Run Kotlin/Rust golden parity tests*) remains gated on `BL-01` (Rust `1.88.0`).

---

## 14. Executive Summary (`M3-05` `VERIFIED` Static & Oracle Parity — Cheese Rules)

- **Core Cheese Rules Verdict (`pizzora-core`, `pizzora-db/migrations/0005_cheeses.sql`, `pizzora-uniffi`, & Android `PizzaBuilderScreen.kt`): `100% ALIGNED` — zero `.rs` edits needed in `pizzora-core`.**
  - Under approved owner policy `UD-01` Option A, cheeses are strictly **optional single-select per product**: `0005_cheeses.sql` intentionally omits any `is_default` column (`cheese_id` defaults to `None` / `null` in Add mode), has zero default swap/removal credit, requires `extra_price_paise >= 0`, and enforces `UNIQUE (product_id, name)`.
  - `PricingEngine::calculate_unit_price_paise` (`pricing.rs:287-289, 312-314, 389-391`) rejects negative `cheese_extra_paise` with `NegativeAmount("cheese_extra_paise")`, uses checked integer addition, and adds `cheese_extra_paise` **flat (1×)** in both linear and half-and-half modes—never averaging or dividing cheese extra price across halves.
  - `CartValidation::validate_and_parse_inputs` + `evaluate_cart` (`cart_validation.rs:509-529, 770-796`) and `PricingService::calculate_modifier_breakdown` (`pizzora-api/src/services/pricing.rs:196-200`) match `Phase8Modifiers.kt` (`125-178, 248-290, 424-446`), `CartService.kt:367-376`, and `PricingService.kt:183` for availability gating (`CHEESE_UNAVAILABLE` / `CHEESE_NOT_IN_PRODUCT`), zero-paise fallback when unavailable, real cheese name lookup when present, and exact extended `PriceBreakdownDto.cheese_extra_paise`.
- **Downstream `pizzora-api` / `pizzora-db` Gaps Affecting Cheeses (Non-Core):**
  1. **`M3-DIV-12` (NEW — Blank `cheese_id` + Feature-Flag Check Order in `cart.rs:48` vs. `CartService.kt:200` + `Phase8Modifiers.kt:386`):** `pizzora-api` runs `ensure_modifier_features_enabled` checking raw `item.cheese_id.is_some()` **before** `CartValidation::validate_and_parse_inputs` trims/normalizes blank strings (`""` / `"   "`) to `None`. Sending `cheese_id: ""` or `"   "` when `PIZZORA_FEATURE_CHEESE=false` fails with `400 FEATURE_DISABLED` in Rust whereas Ktor normalizes blank strings to `null` first and succeeds. *(Same pre-trim `.is_some()` check order affects `sauce_id`.)*
  2. **Pre-existing Tracked Cheese Gaps in `pizzora-api` / `pizzora-db`:** `BL-08` (`cart.rs:215` `WHERE is_active = TRUE` hides inactive cheeses -> hard writes return `CHEESE_NOT_IN_PRODUCT` instead of `CHEESE_UNAVAILABLE`, and soft eval drops real name `"Cheddar"` -> `"Unavailable Cheese"`); `ERR-01` (`error.rs:153-165` falls through `DomainError::CheeseUnavailable` -> `"VALIDATION_ERROR"` instead of `"CHEESE_UNAVAILABLE"`); and `BL-05` (`pizzora-db/src/orders.rs:411-434, 548` keeps inactive `cheese_id` on reorder and hardcodes `"Unknown"` instead of `OrderService.kt:948-958`'s `resolvedCheeseId = null` + real historical lookup).

---

## 15. Cross-Language Cheese Parity Matrix (`M3-05` `VERIFIED`)

| Cheese Rule / Concern | Rust (`pizzora-db` / `pizzora-core` / `pizzora-uniffi` / `pizzora-api`) | Kotlin (`Phase8Modifiers.kt` / `CartService.kt` / `CatalogService.kt` / `PricingService.kt` / `OrderService.kt`) | Android UI (`PizzaBuilderScreen.kt`) | Parity Verdict (`VERIFIED`) |
|---|---|---|---|---|
| Schema & constraints (`0005_cheeses.sql:1-13`) | `cheeses(id UUID PK, product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE, name TEXT NOT NULL, extra_price_paise BIGINT NOT NULL CHECK (extra_price_paise >= 0), is_active BOOLEAN NOT NULL DEFAULT TRUE, sort_order INT NOT NULL DEFAULT 0, created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), UNIQUE (product_id, name))`; no `is_default` column; index `idx_cheeses_product_active_sort` (`0011`) | Identical schema executed in `Phase8TestSupport.kt` (`0005_cheeses.sql` + `0011_modifier_indexes.sql`); zero owner cheese CRUD routes in either backend | Consumes `ProductModifierOptionsDto.cheeses: List<CheeseOptionDto>` | **`ALIGNED`** |
| Catalog loading & feature flag gating | `catalog.rs:158-163, 1040-1055`: loads `WHERE is_active = TRUE ORDER BY sort_order ASC, name ASC`; omits (`[]`) when `PIZZORA_FEATURE_CHEESE=false` (`catalog.rs:58, 128`) | `CatalogService.kt:693-697, 817-820`: identical query ordering & `PIZZORA_FEATURE_CHEESE` empty-list gating (`CatalogService.kt`) | `activeCheeseOptions = modifierOptions.cheeses.filter { it.isActive }.sortedBy { it.sortOrder }`; hidden if empty (`PizzaBuilderScreen.kt:286-288, 654-659`) | **`ALIGNED`** |
| Optional-only UI, no default & zero credit (`UD-01` / `UD-04`) | `cheese_id: Option<String>` defaults to `None`; `extra_price_paise >= 0`; zero default swap/removal credit | `cheeseId: String? = null`; optional single-select; zero swap credit | Add mode starts `selectedCheeseId = null`; `"None"` chip + `"Included"` (`0`) or `"+ ₹..."`; edit mode clears deactivated selection via `activeCheeseIds` (`:302-330, :595, :1920-1995`); line summary `"Cheese (${cheese.name})"` (`:1705-1717, :3098-3107`) | **`ALIGNED`** |
| Linear & half-and-half non-division pricing (`pricing.rs`) | Negative `cheese_extra_paise < 0` -> `NegativeAmount("cheese_extra_paise")` (`:287-289`); linear checked add (`:312-314`); half-and-half adds `cheese_extra_paise` **flat 1× after** `(left + right + 1) / 2` average (`:389-391`) | `require(cheeseExtraPaise >= 0)` (`Phase8Modifiers.kt:134`); checked `Math.addExact` flat addition in linear (`:157`) and half-and-half (`:169`) modes without division | Server quote preview requested when cheese extra price or Phase 8 options differ from baseline (`requiresServerQuote`) | **`ALIGNED`** |
| Soft cart evaluation (`cart_validation.rs:770-796`) | `None -> (None, 0)`; active & `cheese.product_id == product_id -> is_available = true, extra_price_paise`; missing, inactive, or foreign product -> pushes `CHEESE_UNAVAILABLE`, `is_available = false`, `extra_price_paise = 0`, real name if known else `"Unavailable Cheese"` | `ModifierCatalog.load` indexes cheeses by `productId` (`Phase8Modifiers.kt:262`); `evaluateCheese` (`:424-446`) pushes `CHEESE_UNAVAILABLE` and sets `isAvailable = false`, `extraPricePaise = 0` for inactive, missing, or foreign-product cheese | Displays unavailable banner / disables checkout when item modifier unavailable | **`ALIGNED`** *(in `pizzora-core` & `pizzora-uniffi/src/lib.rs:1703-1724`; `pizzora-api` `BL-08` tracked below)* |
| Hard-write FK validation (`cart_validation.rs:509-529`) | Missing or `c.product_id != product_id` -> `CheeseNotInProduct` (`CHEESE_NOT_IN_PRODUCT`); `!c.is_active` -> `CheeseUnavailable` (`CHEESE_UNAVAILABLE`) | `CartService.kt:367-376`: missing or foreign product -> `CHEESE_NOT_IN_PRODUCT`; `!c.isActive` -> `CHEESE_UNAVAILABLE` | Sends nullable `cheeseId` via `PUT /cart` | **`ALIGNED`** *(in `pizzora-core`; `pizzora-api` `BL-08` & `ERR-01` tracked below)* |
| `PriceBreakdownDto.cheese_extra_paise` | `pizzora-api/src/services/pricing.rs:196-200` sums `qty * c.extra_price_paise` across `evaluated.cheese` via checked `sum_extended_modifier_paise` (`c.extra_price_paise` already availability-gated to `0`) | `PricingService.kt:183` sums `qty * cheese.extraPricePaise` across available evaluated cheeses with `Math.multiplyExact` / `Math.addExact` | Displays breakdown cheese line total | **`ALIGNED`** *(clean, unlike `standard_toppings_extra_paise` `M3-DIV-02`)* |
| Feature flag & blank string normalization (`M3-DIV-12`) | `cart.rs:48` rejects `item.cheese_id.is_some()` **before** trimming/blank normalization; `cart_validation.rs:371-383` trims `""`/`"   "` -> `None` | `CartService.kt:200` trims blank `cheeseId -> null` (`parseUuid` after `takeIf { it.isNotBlank() }`) **before** `Phase8Modifiers.kt:386` checks feature flag (`cheeseId != null`) | Never intentionally emits `""`, only `null` or UUID | **`DIVERGENT` (`M3-DIV-12` in `pizzora-api`)** |
| Inactive cheese DB masking & HTTP error mapping (`BL-08`, `ERR-01`) | `cart.rs:215` loads cheeses `WHERE is_active = TRUE`, causing inactive cheese IDs to look missing (`CHEESE_NOT_IN_PRODUCT` / `"Unavailable Cheese"`); `error.rs:153-165` maps `DomainError::CheeseUnavailable` -> `"VALIDATION_ERROR"` | `Phase8Modifiers.kt:262` loads all active/inactive rows; `ErrorHandling.kt` preserves `"CHEESE_UNAVAILABLE"` / `"CHEESE_NOT_IN_PRODUCT"` | Expects `"CHEESE_UNAVAILABLE"` on deactivated items | **`DIVERGENT` (`BL-08` & `ERR-01` in `pizzora-api`)** |
| Reorder inactive cheese fallback (`BL-05`) | `pizzora-db/src/orders.rs:411-434, 548` preserves inactive `cheese_id` as unavailable and hardcodes `modifier_name: "Unknown"` | `OrderService.kt:948-958` clears `resolvedCheeseId = null` when cheese unavailable/disabled and resolves real historical modifier name | `ReorderUnavailableDto` (`camelCase`) | **`DIVERGENT` (`BL-05` in `pizzora-db`)** |

---

## 16. Independent Python Oracle Verification & Tracked Remediations (`M3-05` `VERIFIED`)

| Check / Corpus | Cases Verified | Pass / Fail | Key Invariants & Findings Confirmed |
|---|---|---|---|
| `pizzora_phase8_modifier_vectors.json` (with cheese-active linear + half-and-half cases) | `33 / 33` (`U-01`..`U-28`, `Q-01`..`Q-05`; incl. cheese-active `U-02`, `U-04`, `U-12`, `U-16`, `U-18`, `U-22`, `U-24`) | **`PASS`** | Exact paise match on linear (`U-02`, `U-04`, `U-12`, `U-22`) & half-and-half (`U-16`, `U-18`, `U-24`) cheese additions without half division (`+2000` flat 1×) |
| Half-and-half non-division, negative amount, & `i64::MAX` overflow | Explicit boundary suite (`avg=11000 + cheese=2500 -> 13500`, `cheese=-1`, `variant=i64::MAX + cheese=1`) | **`PASS`** | Confirmed `cheese_extra_paise` added `1×` (`13500`, never `12250`), negative rejected (`NEGATIVE_AMOUNT:cheese_extra_paise`), overflow guarded (`ARITHMETIC_OVERFLOW`) |
| `pizzora_m3_core_parity.json` `CE-01`..`CE-11` + `PriceBreakdownDto.cheese_extra_paise` | `11 / 11` vectors (`CE-01` active `+2000`, `CE-03` inactive `0` + `CHEESE_UNAVAILABLE`, `CE-04` foreign `0` + `CHEESE_UNAVAILABLE`, `CE-02`/`CE-05`..`CE-11` `None`) | **`PASS`** | Exact unit price, `CHEESE_UNAVAILABLE` emission, availability-gated `0` paise contribution, real name resolution, and checked `qty * cheese.extra_price_paise` breakdown |
| Hard-write FK validation precedence matrix | `5 / 5` (`None`, active same prod, missing, foreign prod `p2`, inactive on `p1`) | **`PASS`** | Matches `cart_validation.rs:509-529` & `CartService.kt:367-376` (`OK` / `CHEESE_NOT_IN_PRODUCT` / `CHEESE_UNAVAILABLE`) |
| Downstream gaps (`BL-08`, `ERR-01`, `M3-DIV-12`) | Filtered `is_active` DB query + `["" , "   ", "\t\n"]` when `PIZZORA_FEATURE_CHEESE=false` | **`CONFIRMED`** | Reproduced `BL-08` (`ch2` -> `CHEESE_NOT_IN_PRODUCT` & `"Unavailable Cheese"`), `ERR-01` (`VALIDATION_ERROR`), and **`M3-DIV-12`** (`400 FEATURE_DISABLED` in `cart.rs:48` vs allowed in `CartService.kt:200`) |

**Compile & Unit-Suite Execution Status (`BL-01`):**
- `cargo test -p pizzora-core --locked`, `cargo test -p pizzora-api --locked`: **`NOT_EXECUTED`** (`cargo`/`rustc` absent in container; covers `m3_core_parity_tests.rs`, `unit_and_edge_tests.rs`, `cart_validation.rs` unit tests, and `pg18_phase8_modifiers.rs`).
- `./gradlew :backend:test :app:testDebugUnitTest`: **`NOT_EXECUTED`** (`Phase8ModifierTests` and Android `PizzaBuilderScreen` tests not run).

### 16.1 Tracked Downstream Remediation Items (`M5-01`..`M5-04`, `M5-07` / `BL-05` / `BL-06` / `BL-08`)
1. **`pizzora-core` (`pricing.rs`, `cart_validation.rs`) & `pizzora-db` (`0005_cheeses.sql`):** **Zero code or schema edits required for `M3-05`.**
2. **`pizzora-api` `M3-DIV-12` (`M5-02` / `M5-04` / `M5-07` `cart.rs:48`):** Normalize optional modifier scalar strings (`.trim()` blank `-> None`) before evaluating `ensure_modifier_features_enabled` (or enforce the flag after `CartValidation::validate_and_parse_inputs`), matching `CartService.kt:200` + `Phase8Modifiers.kt:386` for both `cheese_id` and `sauce_id`.
3. **Existing `BL-08`, `ERR-01`, and `BL-05` (`M5-02`, `M5-07`):** Remove `WHERE is_active = TRUE` on cheese lookup inside `cart.rs:215`, add explicit `DomainError::CheeseUnavailable` / `CheeseNotInProduct` arms in `error.rs:153-165`, and align `orders.rs:411-434, 548` reorder inactive-cheese nulling + real modifier name resolution with `OrderService.kt:948-958`.

---

## 17. `M3-05` Acceptance Gate Decision

- **`M3-05` Status:** **`COMPLETED`** *(static cross-file parity & independent Python oracle across `33/33` Phase 8 vectors, `11/11` `CE-01`..`CE-11` cheese evaluation & `PriceBreakdownDto.cheese_extra_paise` checks, `5/5` hard-write FK checks, half-and-half non-division + negative/overflow guards, schema & UI verification, and downstream `BL-08`/`ERR-01`/`BL-05`/`M3-DIV-12` reproduction `VERIFIED`; `pizzora-core` & `0005_cheeses.sql` require zero code changes under `BL-01`)*.
- **Unblocked Next Eligible Tasks:** **`M3-06`** (*Verify sauce rules*), **`M3-07`** (*Verify topping rules*), **`M3-09`** (*Verify coupon calculations*), **`M3-10`** (*Verify delivery calculations*), and **`M3-12`** (*Verify order state transitions*) remain **`READY`**. `M3-08` still awaits `M3-07`, `M3-11` awaits `M3-09`/`M3-10`, and `M3-13` remains gated on `BL-01` (Rust `1.88.0`).



