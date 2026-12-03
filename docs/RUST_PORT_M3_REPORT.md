# PIZZORA — M3 Report: Rust Core and Business Rules (Implementation and Parity Verification)

| Field | Value |
|---|---|
| Phase | **M3 — Rust core (`pizzora-core`) and business rules implementation + Kotlin/Rust golden parity** |
| Post-acceptance fix | `fix(cart): restore loaded half-and-half configurations` — see §11 (half-and-half cart-write regression found by CI run 46909303105, fixed, regression-tested, verified) |
| Date | 2026-12-02 |
| Initial state | Branch `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a`; M3 executed on branch `rust-m3-core` created from that exact commit |
| Source-of-truth inputs | `RUST_PORT_BASELINE.md` (M0), `RUST_PORT_M1_REPORT.md`, `RUST_PORT_ARCHITECTURE.md` (§1 precedence, §4 crate map, §10 UniFFI), `RUST_PORT_M2_REPORT.md` (M2 COMPLETE), `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` (U8-01…U8-06, §7 UniFFI contract, §8 33-vector fixture), `PHASE8_BACKEND_CONTRACT.md` |
| Canonical rule authority | Per architecture §1: existing implemented behavior of the accepted lineage — Kotlin backend (`Phase8Modifiers.kt`, `CartService.kt`, `CheckoutService.kt`, shared contracts) — with the tracked Phase 8 record as the binding contract |
| **M3 verdict** | **COMPLETE — READY FOR OWNER REVIEW.** All nine M3 roadmap tasks executed; hermetic suite 84/0/21; combined Kotlin/Rust parity corpus green on both stacks. Owner-gated decisions untouched. |
| Owner-gated decisions | UD-01/UD-02/UD-04 remain **unresolved and untouched** — no competing lineage was imported, no pricing policy was re-decided; the accepted UI-lineage behavior was preserved and pinned by tests |
| Production authorization | None granted; none exercised. No database, staging, production, or Railway operation was performed. No live PostgreSQL was required (all M3 evidence is hermetic on both stacks). |

---

## 1. Scope audit (what M3 did and did not touch)

**Touched (M3 scope — Rust core + UniFFI + parity corpus + docs):**

| Crate/file | Change class |
|---|---|
| `rust/crates/pizzora-core/src/cart_validation.rs` | Canonical-rule fixes (§4): parse normalization, half-and-half validation order/codes, availability-gated soft evaluation, standard-topping views, `CartValidationIssueCode::as_str`, `CatalogRefLookup.standard_topping_order` |
| `rust/crates/pizzora-uniffi/src/lib.rs` | Accepted-contract §7 fixes (§5): wire-name issue codes, contract size codes, ID-keyed half-and-half validation (new FFI fields), catalog order threading |
| `rust/crates/pizzora-api/src/services/cart.rs` | Minimal loader adjustments REQUIRED by the core changes: thread `standard_topping_order` (DB `ORDER BY sort_order, name`) and normalize config arrays so the Rust-only exact-config check stays order-insensitive against parse-normalized selections (§7-D) |
| `rust/crates/pizzora-core/tests/*` | 3 new/updated test files (§6) |
| `rust/crates/pizzora-uniffi/src/lib.rs` (tests) | 2 new wire-name tests + rewritten ID-keyed half-and-half limit tests |
| `tools/golden-vectors/pizzora_m3_core_parity.json` | **New** combined parity corpus (§6) |
| `backend/src/test/kotlin/.../M3CartParityVectorTest.kt` | **New** Kotlin executor of the same corpus through the production engine (embedded PostgreSQL) |
| `shared/contracts/src/test/kotlin/.../M3IssueCodeSerialNameParityTest.kt` | **New** Kotlin executor of the wire-name section (hermetic JVM) |
| `qa-artifacts/phase8/parity/m3_kotlin_rust_parity_evidence.txt` | **New** raw parity evidence record |
| `docs/RUST_PORT_M3_REPORT.md` (this file), `docs/RUST_PORT_ARCHITECTURE.md` (§15 addendum), `docs/RUST_BACKEND_PORT_ROADMAP.html` (M3 statuses, B-20, version/hero chip) | Documentation |

**Not touched (deliberately):**

- Accepted migration lineage `0001`–`0011`, `migrator.rs` (the pre-existing uncommitted M2 working-tree modification was preserved exactly as found — never staged or committed by M3).
- Any Ktor/Kotlin production source (the Kotlin side is the behavior of record; only test files were added).
- `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-db` source.
- Android app source, Room schema, generated bindings (bindings are generated at build time; regeneration was *proven* in §5, none committed).
- Any roadmap milestone other than M3; no M1/M2 report text was altered.

---

## 2. Canonical behavior audit (M3-T01)

The nightly builder engine (`pizza_builder.rs`, max-delta half pricing, placement/quantity, 13-field signatures) is **not present on the accepted `ui-ux-changes` lineage** and was **not imported**. The canonical rules of record pinned by this audit:

| Rule | Canonical behavior (evidence) | Rust status before M3 |
|---|---|---|
| U8-01 default standard toppings | `price_paise` includes defaults; kept default = +0; removed default = +0 (no credit) | Pricing engine correct; **view shape diverged** (selected-only views, `is_removed` always false) — fixed §4-4 |
| U8-02 half topping source | Global `toppings` via `product_toppings` join; the join is the subset authority | Correct, but hard-path code was wrong (§4-3) |
| U8-03 cheese/sauce optional | "None" choice; no `is_required` | Correct |
| U8-04 half-and-half surcharge | Fixed per-config `half_and_half_surcharge_paise`; averaged halves with `ROUND_HALF_UP` (`Phase8ModifierPricing.roundHalfUp`) | Correct arithmetic; **availability gating diverged** (§4-2) |
| U8-06 removal pricing | Zero credit / zero charge, never negative | Correct in engine; views now pin it |
| Half limits | 10 per half, 15 distinct, overlap forbidden (`Phase8ModifierPricing` + `CartService.validateModifierRefs`) | Enforced, but **config-requirement and check order diverged** (§4-3) |
| Configuration identity | Kotlin parse: every modifier ID array `distinct().sortedBy { it.toString() }`; merge key includes modifiers; merged quantity capped at 25 | **Diverged** (Rust did not normalize standard/half arrays) — fixed §4-1 |
| Feature flags | `PIZZORA_FEATURE_*` default-enabled; disabled flags reject referencing writes (`rejectDisabledWrites`) | Correctly layered at the API service; unchanged |

Owner-gated UD-01 (unified builder), UD-02 (half-and-half precedence), UD-04 (topping entitlements) were **not resolved**; the accepted implemented behavior stands and is now test-pinned.

## 3. Discrepancies found by the audit and fixed in M3

| # | Discrepancy (Kotlin = accepted, Rust = port) | Fix |
|---|---|---|
| D-1 | Kotlin soft evaluation prices **only available** modifiers; unavailable cheese/sauce contribute 0. Rust counted the stored price even when unavailable. | `evaluate_cart` gates every modifier extra on availability (`Phase8ModifierPricing.evaluate` / `ModifierEvaluation.unitPricePaise` parity) |
| D-2 | When the half-and-half config is missing/inactive/foreign, Kotlin prices the line **linearly** (averaged-halves branch requires `isAvailable`); Rust averaged the halves with surcharge 0. | `evaluate_cart` applies the half branch **only when fully available**; otherwise linear pricing; half view reports 0 surcharge/bases/average |
| D-3 | Kotlin hard validation requires `half_and_half_config_id` whenever half toppings are referenced (`HALF_AND_HALF_UNAVAILABLE`), and reports unavailable half toppings as `TOPPING_UNAVAILABLE`. Rust accepted a missing config (limits-only) and used `STANDARD_TOPPING_NOT_IN_PRODUCT`. | `ensure_catalog_fk_references` restored to the canonical Kotlin order: config-required → config ownership → per-half limits → overlap → distinct → existence/membership with `TOPPING_UNAVAILABLE` |
| D-4 | Kotlin standard-topping views cover **all** product standard toppings in catalog order with `is_removed = is_default && !selected`; Rust produced selected-only views. | `evaluate_cart` iterates `standard_topping_order` (DB `ORDER BY sort_order, name`, threaded by the API loader and the FFI builder); deterministic `(name, id)` fallback when a product has no order entry |
| D-5 | Kotlin parses every modifier ID array deduplicated + sorted; Rust normalized only `topping_ids`, so configuration identity (merge) was order-sensitive. | `validate_and_parse_inputs` normalizes all four arrays (`parse_uuid_set`); `Uuid` byte order ≡ Kotlin `toString()` order |
| D-6 | Soft-path issue codes for cheese/sauce/half that are not resolvable on the product: the production engine's product-scoped catalog yields `*_UNAVAILABLE` (its `wrongProduct` branch is unreachable); Rust soft path emitted `*_NOT_IN_PRODUCT`. | Soft path now always reports `*_UNAVAILABLE` for missing/foreign/inactive; `*_NOT_IN_PRODUCT` remain the **hard-write** FK codes (`ensure_catalog_fk_references`), matching `CartService.validateModifierRefs` |
| D-7 | FFI `cart_validate_with_modifiers` emitted `format!("{:?}")` issue codes (`ProductUnavailable`) — violates the accepted UniFFI contract §7. | `CartValidationIssueCode::as_str()` canonical SCREAMING_SNAKE_CASE map (byte-identical to Kotlin `@SerialName`); FFI conversion uses it |
| D-8 | FFI `size_code` used Debug text (`Regular`); contract serial names are `REGULAR|MEDIUM|LARGE`. | Explicit match in the FFI conversion |
| D-9 | FFI `pricing_validate_half_and_half` validated distinct-count and overlap **price-keyed** (equal prices ⇒ false overlap/duplicate rejections; different prices ⇒ false pass) — violates accepted contract §7. | New optional `half_and_half_left/right_topping_ids` on `FfiPricedLineInputExtended`; validation is identity-keyed when IDs are supplied; without IDs only per-half length limits run (never a price-keyed approximation) — documented in the export doc-comment |

## 4. Implementation detail per roadmap task

- **M3-T01** — §2 audit; recorded in this report; no behavior invented.
- **M3-T02 (pricing)** — engine already checked-integer throughout; new tests pin overflow, HALF_UP bps, proportional taxable-discount allocation, CGST floor split, gst 0..2800 boundaries, negative-fee rejection.
- **M3-T03 (cart validation + identity)** — D-5 parse normalization; merge cap parity (25) re-pinned; order-insensitive merge test; cart-sync planner rules re-pinned; D-3 config requirement.
- **M3-T04 (cheese/sauce/toppings)** — D-1/D-4/D-6 fixes + vectors CE-01…CE-04, CE-10, CE-11.
- **M3-T05 (half-and-half)** — D-2/D-3 fixes + rounding vectors HH-R-01…06 and cart vectors CE-05…CE-09. Nightly-only concepts (sauce split, placement, recipe scaling) remain out of lineage, exactly as the accepted contract dictates.
- **M3-T06 (coupons)** — eligibility code matrix (inactive/not-started/expired/min-order/global+user limits with conflict variant), listing counters + reasons + estimated discount with cap, HALF_UP percent math.
- **M3-T07 (delivery/checkout)** — pure core arithmetic verified (quote + delivery fee + tax interplay; the DB-coupled zone/slot/idempotency sequence is API-surface, verified previously by the M2 live integration suites and re-verified in M5).
- **M3-T08 (order state)** — exhaustive terminal/self-transition properties (existing), new KDS next-status forbidden paths, payment-status forbidden paths (COD/captured/refund chains).
- **M3-T09 (golden parity)** — new combined corpus executed on BOTH stacks (§6).

## 5. UniFFI fixes (accepted contract §7; architecture §4/§10 preconditions)

1. `FfiCartValidationIssue.code` — canonical wire names (D-7).
2. `FfiEvaluatedCartItem.size_code` — contract serial names (D-8).
3. `pricing_validate_half_and_half` — ID-keyed validation (D-9); malformed IDs error, never coerce.
4. `build_catalog_lookup` threads the platform's standard-topping order into `standard_topping_order`.
5. **Binding regeneration proven:** `cargo run -p pizzora-uniffi --bin uniffi-bindgen -- generate --library … --language kotlin` completes and the generated records carry `half_and_half_left_topping_ids` / `half_and_half_right_topping_ids`. No binding files were committed (the Gradle build generates them; Android consumption remains gated by architecture §10 — the Kotlin fallback stays the active path until provenance-gated activation, which is M9 scope).

## 6. Golden parity corpus and execution (M3-T09)

**Corpus:** `tools/golden-vectors/pizzora_m3_core_parity.json`
SHA-256 `6f8b3e6ab8125e4a355ed6d421074ea77013c8424636281fd2b55f5a505cd1be` — sections:

- `issue_code_serial_names` — the 16 canonical wire codes, order-pinned.
- `half_and_half_rounding_vectors` — 6 ROUND_HALF_UP vectors (odd/even sums, low paise, i64-max-scale bases).
- `cart_modifier_evaluation_vectors` — 11 vectors: linear pricing with modifiers, removed-default zero credit (U8-01/U8-06), availability-gated cheese/sauce, foreign references, unavailable/active half-and-half (linear fallback vs averaged halves + surcharge), odd-paise half average, overlap and per-half limits, unknown selected standard topping.
- `cart_modifier_catalog_fixture` — symbolic catalog (products, toppings, `product_toppings`, cheeses, sauces, standard toppings, half configs) mapped to deterministic UUIDs by the same cycle-pad rule on both stacks.

**Executors (both stacks, production engines — no duplicated formulas):**

| Stack | File | Command | Result |
|---|---|---|---|
| Rust core | `rust/crates/pizzora-core/tests/m3_core_parity_tests.rs` | `cargo test -p pizzora-core --test m3_core_parity_tests` | **3 passed / 0 failed** |
| Kotlin backend (embedded PostgreSQL, `Phase8ModifierPricing` + `ModifierCatalog.load`) | `backend/src/test/kotlin/com/pizzora/backend/M3CartParityVectorTest.kt` | `./gradlew :backend:test --tests '…M3CartParityVectorTest'` | **2 passed / 0 failed** |
| Kotlin shared contracts (hermetic JVM) | `shared/contracts/src/test/kotlin/com/pizzora/contracts/M3IssueCodeSerialNameParityTest.kt` | `./gradlew :shared:contracts:test` | suite **41 passed / 0 failed** |

The **canonical 33-vector Phase 8 fixture** (`pizzora_phase8_modifier_vectors.json`, digest-pinned SHA-256 `a1e6f59…`) is unchanged and was re-verified: Rust `phase8_golden_parity_tests` green (11 passed), Kotlin `Phase8GoldenVectorFullParityTest` green (2 passed).

Raw evidence: `qa-artifacts/phase8/parity/m3_kotlin_rust_parity_evidence.txt` (corpora SHA-256, exact commands, results).

**A parity-driven corpus correction worth recording:** the corpus initially expected `CHEESE_NOT_IN_PRODUCT`/`SAUCE_NOT_IN_PRODUCT` in the soft path; the **production Kotlin engine disproved this** (product-scoped catalog ⇒ `*_UNAVAILABLE`), and the corpus + Rust soft path were corrected to the production behavior (D-6). This is exactly the failure mode the dual-stack corpus is designed to catch.

## 7. Recorded divergences NOT changed in M3 (Rust API surface — M5 work, B-20)

1. **Exact-config half rule (Rust-only):** `pizzora-api::cart::ensure_half_and_half_config_matches` rejects submitted half arrays that differ from the config arrays (`HALF_AND_HALF_TOPPING_MISMATCH`). Kotlin `CartService` has no such rule. M3 normalized config arrays at the loader so this Rust-only check stays order-insensitive against parse-normalized selections (no new rejections introduced), but the set-level strictness itself is **preserved untouched** and deferred to M5 reconciliation.
2. **Inactive-row filtering (Rust-only):** `load_extended_catalog_ref_lookup` loads `is_active = TRUE` rows only, so an inactive-but-existing cheese surfaces as `CHEESE_NOT_IN_PRODUCT` on the Rust hard path where Kotlin `CartService.validateModifierRefs` reports `CHEESE_UNAVAILABLE` (row found, inactive). Core semantics are correct for both loader shapes; the loader behavior is an M5 API decision.
3. **Checkout service sequence** (zone min on pre-discount subtotal, slot locks, idempotency hashing): DB-coupled API behavior, unchanged; live-parity evidence belongs to M5/M2-style integration runs.

## 8. Verification results (exact commands, pinned environment)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets` | **0 warnings, 0 errors** |
| `cargo test --workspace` (hermetic) | **84 passed / 0 failed / 22 ignored** (M2 baseline 67/0/21; +17 M3 tests, +1 post-acceptance regression test, none weakened) |
| `cargo test -p pizzora-core --test m3_core_parity_tests` | **3 / 0** |
| `cargo test -p pizzora-core --test m3_business_rule_tests` | **12 / 0** |
| `cargo test -p pizzora-core --test phase8_golden_parity_tests` | **11 / 0** (canonical fixture) |
| `cargo test -p pizzora-uniffi --lib` | **13 / 0** |
| `./gradlew :shared:contracts:test` | **41 / 0** |
| `./gradlew :backend:test --tests '…M3CartParityVectorTest' --tests '…Phase8GoldenVectorFullParityTest'` | **4 / 0** (embedded PostgreSQL) |
| `uniffi-bindgen generate … --language kotlin` | code generation complete; ID-keyed fields present in generated records |

The 22 ignored Rust tests are the live-PostgreSQL suites (`#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]`). **Post-acceptance round (owner-authorized disposable Docker PostgreSQL 18.6, container `pizzabi-m3-pg`, database `pizzabi_m2_verify`): all 22 executed and passed / 0 failed** — including the originally failing `pg18_checkout_accepts_and_persists_phase8_modifiers` and the new §11 regression test.

## 9. Limitations, honest boundaries

- Kotlin-side parity evidence covers shared contracts + the modifier/pricing engine through the production evaluator with an embedded database. The Ktor **HTTP layer** (serialization of responses, routing) was not exercised in M3 — that is the M5 contract evidence.
- Recipe/inventory demand (`computeRequiredIngredientsForItems`) is Ktor-service DB logic on the deferred UD-03 inventory workstream — audited as out of M3 scope, not modified.
- Live PostgreSQL was provisioned only for the post-acceptance regression round (§11) under the owner's disposable-Docker authorization; the original M3 implementation itself needed no database (hermetic + Kotlin embedded-PG harness).
- Browser/runtime QA (B-18) and the roadmap HTML's interactive checks remain environment-limited; the updated roadmap passed structural QA (tag balance, unique IDs, M3 status assertions) as recorded above.
- The pre-existing uncommitted `rust/crates/pizzora-db/src/migrator.rs` modification and all pre-existing untracked documents remain exactly as found (preserved, not committed by M3).

## 10. Owner review checklist

1. Accept the M3 report + B-20 disposition (Rust API divergences deferred to M5).
2. Confirm the canonical-rule pins in §2/§3 (they preserve implemented behavior; they do not decide UD-01/02/04).
3. Confirm the M3 corpus as an additional canonical fixture (the Phase 8 33-vector fixture is unchanged).
4. On acceptance, M5 may consume the verified core contracts; the two B-20 items enter the M5 task list.


---

## 11. Post-acceptance regression — half-and-half cart writes (found, fixed, verified)

**Symptom (CI run [46909303105](https://github.com/imanpr33trai/pizzabi/actions/runs/46909303105), Stage 4):** `pg18_checkout_accepts_and_persists_phase8_modifiers` failed — `PUT /api/v1/cart` returned 400 `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` although post-mortem inspection of the test's isolated database proved the configuration existed with exactly the referenced product binding.

**Root cause (traced at `9ccfa3f`):** `load_extended_catalog_ref_lookup` (`rust/crates/pizzora-api/src/services/cart.rs`) loads half-and-half configurations into a **local** map, but its return block normalized and returned **`base.half_and_half_configs`** — and the base loader (`load_catalog_ref_lookup`) ends with `..Default::default()`, i.e. an **empty** configs map. The freshly loaded configurations were silently dropped, so every half-and-half cart write found no config and failed. Reproduced deterministically on `9ccfa3f` before the fix (identical 400 on a fresh disposable instance).

**Correction (minimal, contract-preserving):** the normalization block now iterates the freshly loaded local `half_and_half_configs` map instead of `base.half_and_half_configs`. No signature, pricing, availability-filtering, validation-behavior, UniFFI, or migration changes; a comment documents why the local map is required.

**Regression coverage added:** `pg18_load_extended_lookup_returns_seeded_half_and_half_configs_and_cart_write_succeeds` (`pg18_phase8_reorder.rs`) — seeds a real product/toppings/config through the existing API-driven fixtures, calls `load_extended_catalog_ref_lookup` directly with `UnavailableObjectStorageClient` and asserts the seeded config (identity, product binding, normalized arrays) is present in the returned map, then exercises the cart-write path (valid half-and-half write succeeds; an unknown config is rejected with `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`). It fails on the broken implementation (empty map → expect panics) and passes on the fixed one.

**Verification (this round, exact counts):**

| Command | Result |
|---|---|
| Reproduction on broken `9ccfa3f` (fresh disposable DB) | **FAILED as expected** — 400 `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` |
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets` | **0 warnings, 0 errors** |
| `cargo test --workspace` (hermetic) | **84 passed / 0 failed / 22 ignored** — all golden-parity suites green (no parity regression) |
| `cargo test --workspace -- --ignored --test-threads=1` (disposable PG 18.6) | **22 passed / 0 failed** — original Stage 4 failure resolved; new regression test green |

**Resolution:** verified fixed. The one-line correction restores the intended data flow without touching any accepted M3 business rule, UniFFI contract, or migration.

**GitHub Actions verification on PR #43 (commit `8091017`):**

| Run | Event | Result |
|---|---|---|
| [47039569531](https://github.com/imanpr33trai/pizzabi/actions/runs/47039569531) | pull_request (full tier) | Stage 4 — PostgreSQL 18.6 & Redis Integration: **SUCCESS (resolved)**. Stages 0–3, 2 parity gate, 6 Docker: success. Stage 5 — Android unit: **failure (1 of 230)**: `Phase16NotificationsRobolectricTest.notificationsViewModel_markAllAsRead_andClearSessionState_wipesRoomInbox` (`kotlinx.coroutines.test.UncaughtExceptionsBeforeTest`) — an unrelated application-level Robolectric failure (the previously-failing nav-wiring test passed this run); reported separately, not addressed here |
| [47039563664](https://github.com/imanpr33trai/pizzabi/actions/runs/47039563664) | push (fast tier) | **SUCCESS** |
| [47039569559](https://github.com/imanpr33trai/pizzabi/actions/runs/47039569559) | pull_request (Phase 4 Emulator QA) | Failure at **Stage E — Install & Launch App** (Stages A–D success): the pre-existing broken emulator pipeline that PR #44 removes; unrelated to this fix |