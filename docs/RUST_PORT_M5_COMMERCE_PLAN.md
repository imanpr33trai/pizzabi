# PIZZORA — M5: Catalog, Cart and Commerce APIs (Implementation Plan)

| Field | Value |
|---|---|
| Phase | **M5 — Catalog, Cart and Commerce APIs** |
| Date | 2026-12-05 |
| Branch | `rust-m4-auth` |
| Base / audit HEAD | `920f9418af5453ace2178dab0d1dd2b742071b71` (`docs(m4.9): add final security report and update master plan`) |
| Status | **PLAN APPROVED BY OWNER 2026-12-11 (D-05). Implementation and evidence are in progress. UD-10 and UD-11 remain OWNER DECISION REQUIRED. Live execution is authorized only on the loopback-only disposable PostgreSQL environment documented in NEXT_TASK.md.** |
| Scope | Rust backend only: `rust/crates/pizzora-*`, Rust tests/fixtures, read-only migrations, documentation |
| Deliverables | This plan; M5 commerce test matrix; B-20 reconciliation record; UD-10/UD-11 owner briefs; exact-SHA evidence requirements |
| Authority | `docs/RUST_BACKEND_PORT_ROADMAP.html` (M5), `docs/RUST_PORT_ARCHITECTURE.md`, accepted M3/M4 records, and the implemented Kotlin behavior of record where the roadmap says parity is required |
| Baseline hygiene | No production source, test, migration, schema, database, commit, or push was changed during this audit. The 19 pre-existing untracked paths remain untouched. |

---

## 1. Executive summary

The M5 commerce surface is **already implemented** in `pizzora-api`. Catalog reads/writes, cart replace/read/validate, coupon listing and owner CRUD, delivery-zone checks, scheduled slots, stateless pricing quotes, checkout, and the inventory/coupon/slot reservation paths all exist and are registered at the audit HEAD. The roadmap status is nevertheless correct: M5-T01 through M5-T08 are `NOT_STARTED` because the surface is **implemented but not verified at the required contract depth**.

This audit found:

1. **M5 is primarily verification and gap closure, not greenfield implementation.** The only clearly missing API authorities are intentionally out of scope (nightly builder quote, owner cheese/sauce/size-rule administration).
2. **The two recorded B-20 divergences still exist** and are unchanged: the Rust-only exact-config half-and-half rule, and the active-only modifier loader that changes hard-write error codes.
3. **Three additional quote/checkout contract divergences were found during this audit** and must be reconciled before M5-T04/T07 can claim parity: the pricing quote does not enforce the delivery minimum order, the quote accepts an empty item list where Kotlin rejects it, and the unavailable-items error code differs (`CART_ITEM_UNAVAILABLE` vs Kotlin `CART_ITEMS_UNAVAILABLE`).
4. **UD-10 remains unresolved**: quotes have no server identity, TTL, generation, or stale-rejection contract. Checkout independently re-prices submitted items. Server recomputation protects against client price spoofing, but not against stale displayed totals.
5. **UD-11 remains unresolved**: carts have no version or `If-Match` contract. `PUT /api/v1/cart` serializes concurrent writers with `FOR UPDATE` but the last writer still wins; item IDs are regenerated on every replace and no mutation-action response exists.
6. **Existing live coverage is a good smoke baseline, not an M5 matrix.** Two broad live tests and two Phase 8 commerce regression tests cover the happy path, Razorpay/COD, idempotency replay/conflict, modifier persistence, and cancellation status. They do not cover ownership/IDOR, concurrency races, coupon eligibility/limits, cutoff/capacity boundaries, inactive catalog references, B-20 codes, quote staleness, or most error/permission contracts.
7. **Hermetic checks pass now:** `cargo fmt --all -- --check` exit 0, `cargo clippy --workspace --all-targets -- -D warnings` exit 0, and `cargo test --workspace` produced **111 passed / 0 failed / 47 ignored** (ignored = live-PostgreSQL suites). No live database was used.

**Exit gate:** M5 cannot be closed until (a) UD-10 and UD-11 are decided, (b) the owner authorizes a disposable PostgreSQL 18.6 test environment, and (c) the exact-SHA live matrix passes. The recommended first implementation task is **M5-T08.1 — commerce contract baseline and deterministic fixture/harness work** (hermetic, no database, no UD dependency), followed by M5-T01.

---

## 2. Scope, authority, and non-goals

### 2.1 In scope

- Verification of the existing M5 HTTP surface and its persistence/transaction behavior in `pizzora-api`, with supporting read-only inspection of `pizzora-db` and `pizzora-core`.
- Rust test additions, test fixtures, test-harness extensions, and exact-SHA evidence.
- Reconciliation of B-20 and the newly found quote/checkout parity gaps in the Rust API surface after this plan is accepted.
- The B-20 source changes and any M5 parity fixes that do not require a migration; live execution only after database authorization.
- Decision briefs for UD-10 and UD-11. These are **briefs only, not decisions**.

### 2.2 Out of scope

- Ktor/Kotlin production-code changes, Android/Room/Gradle/client changes, UniFFI binding work, or cross-runtime feature work.
- Better Auth, RustAuth, SeaORM, or identity-authority changes (M4 decisions remain authoritative).
- New API routes, route re-purposing, or contract amendments without owner approval.
- Editing migrations `0001`–`0011`, changing checksums, adding indexes, or changing schema constraints. Any future UD-11/UD-10 persistence proposal is explicitly decision-gated; this plan does not authorize it.
- Provisioning, migrating, seeding, or modifying any database until the owner authorizes the M5 test environment.
- Copying historical/production data into tests.
- Implementing UD-10 or UD-11 policy, or changing B-20 behavior, during this planning task.
- Resolving UD-01, UD-02, UD-03, UD-04, UD-09, UD-12, or other owner-gated decisions.

### 2.3 Canonical authority

For parity questions, the implemented **Kotlin backend on the accepted lineage is the behavior of record**, as pinned by `docs/RUST_PORT_ARCHITECTURE.md` and the M3 report. The Rust core already encodes most pricing/cart/coupon rules and is covered by hermetic tests. This plan does not invent new business rules; where Kotlin and Rust differ, the difference is recorded and assigned to an M5 reconciliation task.

---

## 3. Starting state and evidence baseline

### 3.1 Repository state

| Item | Verified value |
|---|---|
| Branch | `rust-m4-auth` |
| HEAD | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Tracked working tree | Clean |
| Pre-existing untracked paths | 19 (preserved exactly; see §17.2) |
| Remote divergence at audit start | `0 0` (no ahead/behind) |
| Toolchain | Pinned by `rust/rust-toolchain.toml` to Rust `1.88.0` |
| Database used | **None** |

### 3.2 Hermetic verification executed during this audit

Commands were run from `rust/` with `RUSTUP_TOOLCHAIN=1.88.0`.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**, 0 warnings/errors |
| `cargo test --workspace` | **111 passed / 0 failed / 47 ignored** across 32 test-result groups |

The 47 ignored tests are the live-PostgreSQL suites (`#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]`), including all API commerce integration tests. They were **not executed** and are not claimed as passing. The hermetic count includes the M3/M4 core, auth, payments, workers, API unit/contract, and DTO/OpenAPI tests.

### 3.3 Live-PG state

No `DATABASE_URL` database was created, migrated, seeded, or modified. The existing live harness in `rust/crates/pizzora-api/tests/common/mod.rs` creates disposable `pizzora_it_<12 hex>` databases from configured connection settings, runs the locked migration handoff, and drops leftovers. It must not be used until the owner authorizes the M5 environment (§10).

---

## 4. M5 surface inventory

### 4.1 Routes present at the audit HEAD

| Area | Method and path | Handler / permission | M5 task |
|---|---|---|---|
| Public catalog | `GET /api/v1/catalog/categories` | public | T01 |
| Public catalog | `GET /api/v1/catalog/menu` | public | T01 |
| Delivery | `GET /api/v1/delivery-zones/check?pincode=` | public | T06 |
| Slots | `GET /api/v1/slots?type=&date=` | public | T06 |
| Cart | `GET /api/v1/cart` | `cart:manage` | T02 |
| Cart | `PUT /api/v1/cart` | `cart:manage` | T02 |
| Cart | `POST /api/v1/cart/validate` | `cart:manage` | T03 |
| Coupons | `GET /api/v1/coupons/available?subtotal_paise=` | `cart:manage` | T05 |
| Pricing | `POST /api/v1/pricing/quote` | `cart:manage` | T04 |
| Checkout | `POST /api/v1/checkout` + `Idempotency-Key` | `checkout:create` | T07 |
| Owner catalog | `GET/POST /api/v1/owner/categories`, `PATCH/DELETE /api/v1/owner/categories/{id}` | `owner:catalog_manage` | T01 |
| Owner catalog | `GET/POST /api/v1/owner/products`, `PATCH/DELETE /api/v1/owner/products/{id}` | `owner:catalog_manage` | T01 |
| Owner catalog | `POST /api/v1/owner/products/{id}/variants`, `PATCH /api/v1/owner/variants/{id}` | `owner:catalog_manage` | T01 |
| Owner catalog | `GET/POST /api/v1/owner/crusts`, `PATCH /api/v1/owner/crusts/{id}` | `owner:catalog_manage` | T01 |
| Owner catalog | `GET/POST /api/v1/owner/toppings`, `PATCH /api/v1/owner/toppings/{id}` | `owner:catalog_manage` | T01 |
| Owner images | `POST .../images/presign`, `POST .../images/confirm`, `DELETE .../images/{imgId}` | `owner:catalog_manage` | T01 |
| Owner coupons | `GET/POST /api/v1/owner/coupons`, `PATCH/DELETE /api/v1/owner/coupons/{id}` | `owner:coupons_manage` | T05 |
| Owner zones | `GET/POST /api/v1/owner/delivery-zones`, `PATCH/DELETE /api/v1/owner/delivery-zones/{id}` | `owner:zones_slots_manage` | T06 |
| Owner slots | `GET/POST /api/v1/owner/slots`, `PATCH/DELETE /api/v1/owner/slots/{id}` | `owner:zones_slots_manage` | T06 |
| Checkout dependencies | `GET/POST /api/v1/owner/inventory`, `PATCH /api/v1/owner/inventory/{id}`, `POST /api/v1/owner/inventory/adjust`, `GET /api/v1/owner/inventory/ledger`, `GET/PUT /api/v1/owner/recipes` | `owner:inventory_manage` / `owner:recipes_manage` | T07 support |

Evidence: `rust/crates/pizzora-api/src/router.rs`, `rust/crates/pizzora-api/src/routes/commerce.rs`, `routes/catalog.rs`, `routes/owner_ops.rs`. The baseline route table in `docs/RUST_PORT_BASELINE.md` records these as `IMPLEMENTED_UNVERIFIED`.

**No `DELETE /api/v1/cart` route exists.** Whole-cart `PUT` with an empty item list clears the cart. The accepted baseline lists only GET/PUT/validate. M5-T02's word “delete” must therefore be interpreted as replace/clear semantics; adding a DELETE route would be a contract change, not an M5 gap.

### 4.2 DTO surface

| DTO family | Key shapes / fields | Evidence |
|---|---|---|
| Cart request | `CartItemInputDto` (base IDs, quantity, `topping_ids`, Phase 8 modifier IDs), `ReplaceCartRequest`, `ValidateCartRequest` | `pizzora-api/src/dto.rs` |
| Cart response | `CartResponseDto` (`cart_id`, items, subtotal, counts, `all_available`, `updated_at`), `CartItemViewDto` (resolved names/prices, issues, cheese/sauce/standard/half views) | `dto.rs` |
| Pricing | `PricingQuoteRequest`; `PricingQuoteResponse` (items, breakdown, applied coupon, zone, store flags, GST); `PriceBreakdownDto` incl. modifier extras | `dto.rs` |
| Checkout | `CheckoutRequest` (items, fulfillment, schedule, slot, address, payment, coupon, `clear_cart`), `CheckoutResponse` (order, `idempotent_replay`) | `dto.rs` |
| Catalog | `PublicMenuResponse`, `ProductDto`, category/crust/topping/variant/modifier DTOs | `dto.rs` |
| Coupons | `CouponDto`, `CustomerCouponDto`, `AvailableCouponsResponse`, `AppliedCouponSummaryDto` | `dto.rs`, `pizzora-db/src/coupons.rs` |
| Zones/slots | `DeliveryZoneDto`, `ScheduledSlotDto`, `AvailableSlotsResponse` | `dto.rs` |

The API DTO round-trip test (`dto_round_trips_and_wire_field_names_match_ktor_and_android_contracts`) and OpenAPI path-presence test exist and pass hermetically. They are not a substitute for exact-SHA HTTP contract evidence.

### 4.3 Transaction and concurrency controls already present

| Control | Verified behavior | Evidence |
|---|---|---|
| Cart replace | Transaction; `SELECT id FROM carts WHERE user_id = $1 FOR UPDATE`; delete/reinsert items; fresh item UUIDs; last writer wins after lock release | `services/cart.rs` |
| Checkout idempotency | Required `Idempotency-Key` ≤128 chars; canonical SHA-256 request hash including all modifier IDs; advisory transaction lock on `(customer_id, key)`; `orders(customer_id,idempotency_key)` unique; replay returns existing order, different hash → `409 IDEMPOTENCY_CONFLICT` | `services/checkout.rs` |
| Coupon | Quote validation counts redemptions + active reservations; checkout `FOR UPDATE` on coupon and reservation/usage rules | `pizzora-db/src/coupons.rs` |
| Slot | Checkout `FOR UPDATE` on slot; active/type/cutoff/capacity checks; `reserved_count + 1`; reservation row `ACTIVE`/`COMMITTED`; cancellation restores slot | `services/checkout.rs`, `services/slots.rs`, `pizzora-db/src/orders.rs` |
| Inventory | Ordered row locks; stock/active checks; reservation/ledger inside transaction; order insert precedes reservation writes; failure aborts transaction | `pizzora-db/src/inventory.rs`, `services/checkout.rs` |
| Public menu cache | 30 s TTL; owner catalog writes invalidate | `services/catalog_cache.rs`, catalog/category/image services |

---

## 5. Findings

### M5-F-01 — The M5 surface is implemented; the milestone is verification and reconciliation

All T01–T07 routes and handlers exist at HEAD. The baseline labels them `IMPLEMENTED_UNVERIFIED`; no M5 implementation commit exists. This is the central planning fact: effort should go to contract tests, boundary/negative coverage, and B-20/parity reconciliation, not new endpoints.

### M5-F-02 — Existing live coverage is broad but shallow

The M5-relevant live tests are:

| Test | What it actually covers | What it does not cover |
|---|---|---|
| `pg18_catalog_zones_slots_images_and_disabled_storage` (`tests/pg18_http_contracts.rs`) | Public menu with storage disabled; presign 503; image presign/confirm/delete; menu image; spoofed image rejection + audit; zone check hit/miss; public slot listing; owner slot create with past cutoff; delete unused slot | Category/product/variant/crust/topping CRUD assertions; inactive visibility; owner list behavior; RBAC; canonical modifier fields; cache invalidation after writes |
| `pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports` (`tests/pg18_http_contracts.rs`) | Cart PUT/GET happy path; coupon create/list/quote; delivery quote totals; ASAP-with-slot rejection; Razorpay checkout/replay/conflict; slot-in-use delete; payment fail/retry/verify/refund; webhook duplicate/bad signature; COD checkout; KDS; completion; cancel response/status; notifications/settings/reports | Cart ownership/IDOR; replace/merge/limits; validate endpoint; unavailable/inactive items; B-20; coupon eligibility matrix/expiry/races; zone/slot CRUD negatives; concurrency; missing/invalid idempotency; insufficient inventory; store closed; zero total; address IDOR; quote staleness; **cancel stock/slot restoration is only a source path, not asserted by this test** |
| `pg18_checkout_accepts_and_persists_phase8_modifiers` (`tests/pg18_phase8_reorder.rs`) | Modifier persistence/reprice; modifier-aware idempotency hash conflict | Inactive modifier error parity; B-20 exact-config/codes; quote parity |
| `pg18_load_extended_lookup_returns_seeded_half_and_half_configs_and_cart_write_succeeds` | Regression for half-config loading | General loader/active-row behavior |

All are `#[ignore]` live tests. The 37 ignored API tests include auth/M4 suites; only the four above directly exercise commerce. Hermetic core tests cover pricing/cart/coupon logic well, but not HTTP/DB behavior.

### M5-F-03 — B-20.1: Rust-only exact-config half-and-half rule remains

`ensure_half_and_half_config_matches` (`services/cart.rs`) requires the submitted left/right topping arrays to equal the selected config's arrays exactly; otherwise it returns `400 HALF_AND_HALF_TOPPING_MISMATCH`. It is called by cart replace, cart validate, quote, and checkout. Kotlin `CartService.validateModifierRefs` validates config ownership/activity and each half's toppings, but has **no array-equality rule**. See §6.1.

### M5-F-04 — B-20.2: active-only modifier lookup changes hard-write error codes

`load_extended_catalog_ref_lookup` loads cheeses, sauces, standard toppings, and half-and-half configs with `WHERE is_active = TRUE` (`services/cart.rs`). Core hard validation distinguishes “not in product” (`*_NOT_IN_PRODUCT`) from “exists but inactive” (`*_UNAVAILABLE`), but an inactive row is absent from the lookup and is therefore reported as `*_NOT_IN_PRODUCT`. Kotlin reports `*_UNAVAILABLE` for inactive rows. See §6.2.

### M5-F-05 — Newly found quote/checkout parity gaps

These are separate from B-20 and were not recorded in the M3 report:

| ID | Rust behavior at HEAD | Kotlin behavior of record | Impact |
|---|---|---|---|
| **Q-1** | `PricingService::quote_price` resolves the delivery zone and returns it, but does **not** reject an order below `min_order_paise`. Only checkout rejects with `DELIVERY_MIN_ORDER_NOT_MET`. | `PricingService.kt` rejects below-minimum delivery with `422 DELIVERY_MIN_ORDER_NOT_MET` before returning the quote. | The Android checkout UI explicitly handles `DELIVERY_MIN_ORDER_NOT_MET` from quote paths. A Rust quote can display a submittable total that checkout later rejects. |
| **Q-2** | `quote_price` accepts an empty `items` array and returns a zero-value quote. Cart validate also accepts empty (canonical), but quote does not. | `PricingService.kt` rejects empty quote input with `400 EMPTY_CART`. | Contract/status mismatch; an empty quote is not a valid priced checkout precondition. |
| **Q-3** | Quote and checkout return `422 CART_ITEM_UNAVAILABLE` with a generic message and no `issue_code`/`product_id` details. | Kotlin quote returns `422 CART_ITEMS_UNAVAILABLE` (plural) with the first issue message plus `issue_code`/`product_id` details; Kotlin checkout returns the plural code with the issue message. | Error-code mismatch across stacks; exact-SHA contract fixtures would encode the wrong code. |

Evidence: `rust/crates/pizzora-api/src/services/pricing.rs`, `services/checkout.rs`; `backend/src/main/kotlin/com/pizzora/backend/pricing/PricingService.kt`, `checkout/CheckoutService.kt`. These are **proposed M5 parity fixes**, not changes made by this plan.

### M5-F-06 — UD-10: quote identity and stale protection are absent

`PricingQuoteResponse` has items, breakdown, applied coupon, zone, store flags, and GST only. There is no quote ID, canonical payload hash, generation, TTL, or session/cart binding. `CheckoutService` re-prices submitted items and uses its own idempotency request hash; the quote and checkout are not linked. Server recomputation prevents client price spoofing, but a stale displayed quote cannot be rejected server-side. This blocks the M5 acceptance criterion “No stale quote without approved policy.” See §7.

### M5-F-07 — UD-11: cart versioning, stale-write protection, and mutation responses are absent

`CartResponseDto` exposes no version/revision/ETag; `PUT /api/v1/cart` accepts no `If-Match`/version precondition. The transaction's `FOR UPDATE` serializes writers but does not prevent lost updates: the second whole-cart replace overwrites the first. Item IDs are deleted and regenerated on each replace, so client-held line IDs and `resultingItemId`-style flows cannot be stable. This blocks “Cart contracts agreed.” See §8.

### M5-F-08 — Concurrency controls exist but are not yet proven at the API/DB boundary

The code has the right primitives (advisory checkout lock, coupon `FOR UPDATE`, slot `FOR UPDATE`, ordered inventory locks), but no live test exercises competing requests for the last coupon use, last slot seat, last inventory unit, or concurrent identical/different idempotency keys. M5-T05/T06/T07 must prove these with deterministic barriers, not timing guesses.

### M5-F-09 — Owner modifier administration is absent by design and must stay out of scope

The public menu exposes cheeses, sauces, standard toppings, and half-and-half configs, but the accepted lineage has no owner CRUD routes for those tables. Existing live tests insert modifier rows directly with SQL. This matches the baseline: nightly-only owner cheese/sauce/size-rule routes are not on this branch. M5 fixtures must use direct SQL for modifier setup (as the Phase 8 test does), not add routes. UD-03 remains owner-gated.

### M5-F-10 — Exact-SHA contract evidence is missing

Hermetic DTO round-trip and OpenAPI path-presence tests exist, but M5 requires route-level status/error/permission fixtures at the implementation SHA. The current OpenAPI test checks a sample of paths, not every M5 route, and it does not assert request/response field presence or error codes. M5-T08 must add the commerce contract matrix and attach evidence to the exact HEAD.

---

## 6. B-20 findings and reconciliation plan

B-20 is recorded in the roadmap as `OPEN — RECONCILE IN M5`, `ownerDecisionRequired: false`, severity MEDIUM. This plan preserves both behaviors unchanged; the work below is proposed for M5 implementation after plan acceptance.

### 6.1 B-20.1 — Exact-config half-and-half rejection

**Current Rust behavior**

- `ensure_half_and_half_config_matches` (`pizzora-api/src/services/cart.rs`) loads the selected config and:
  - rejects wrong-product configs with `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`;
  - rejects inactive/unavailable configs with `HALF_AND_HALF_UNAVAILABLE`;
  - rejects any left/right topping arrays that differ from the config arrays with `HALF_AND_HALF_TOPPING_MISMATCH`.
- Call sites: cart replace, cart validate, pricing quote, checkout.
- M3 normalized config arrays and submitted arrays (dedupe/sort) so the check is order-insensitive, but set-level strictness remains.

**Canonical Kotlin behavior**

`CartService.validateModifierRefs` requires a config when half toppings are present, requires the config to belong to the product and be active, and validates half toppings against the product's allowed toppings and limits. It does **not** compare the submitted arrays to the config arrays. A client may therefore submit a custom half selection using the product's allowed toppings, not only the config's preset halves.

**Impact**

- Valid Kotlin/UI half-and-half configurations can receive `400 HALF_AND_HALF_TOPPING_MISMATCH` on Rust.
- The mismatch affects all four entry points, so fixing only cart replace would leave quote/checkout inconsistent.
- The M3 core parity corpus cannot cover this because the rule lives in the API layer.

**Proposed reconciliation (not applied)**

1. Split the function into canonical checks and the Rust-only rule:
   - retain config ownership + activity checks (canonical);
   - remove the exact array-equality rejection entirely (or retain it behind an explicitly approved compatibility flag, which is not recommended because no contract requires it).
2. Keep core's per-half limits, overlap, distinct-count, and topping membership checks.
3. Update tests to prove:
   - config-owned custom left/right subsets are accepted;
   - wrong-product config still returns `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`;
   - inactive config still returns `HALF_AND_HALF_UNAVAILABLE`;
   - half limit/overlap errors are unchanged;
   - cart, validate, quote, and checkout all agree.
4. No migration or schema change.

**Rollback:** revert the API-layer commit; behavior returns to the current exact-config rule. No data is affected because carts store submitted arrays, not a config-equality flag.

### 6.2 B-20.2 — Active-only modifier lookup

**Current Rust behavior**

`load_extended_catalog_ref_lookup` filters all four modifier tables with `WHERE is_active = TRUE`. Core hard validation receives a lookup missing inactive rows and therefore returns:

- `CHEESE_NOT_IN_PRODUCT` / `SAUCE_NOT_IN_PRODUCT` / `STANDARD_TOPPING_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`

where the row exists but is inactive. Core already has the correct branches for `*_UNAVAILABLE` once the row is present with `is_active = false`; the API loader prevents them from being reached.

**Canonical Kotlin behavior**

`CartService.validateModifierRefs` resolves the product-scoped modifier row first, then checks `isActive`; inactive rows produce `*_UNAVAILABLE`. The M3 core test `validation_rejects_inactive_and_foreign_modifiers` already pins the core semantics.

**Impact**

- Rust hard-write, validate, quote, and checkout error codes diverge from Kotlin for inactive-but-existing modifiers.
- Soft cart views may omit inactive modifier rows instead of showing them as unavailable, depending on the path.
- This is the second half of B-20 and is independent of the exact-config rule.

**Proposed reconciliation (not applied)**

1. Change `load_extended_catalog_ref_lookup` to load all rows (remove the four `WHERE is_active = TRUE` filters) so core can distinguish inactive from foreign.
2. Keep public menu/modifier display filtering active-only; the loader is for cart/quote/checkout validation and views.
3. Confirm `standard_topping_order` still includes inactive rows in canonical order so soft views can show unavailable defaults consistently with Kotlin.
4. Add live tests for each of the four modifier kinds, asserting `*_UNAVAILABLE` on cart write, validate, quote, and checkout.
5. No migration or schema change.

**Rollback:** revert the loader query change; public menu behavior is unaffected because it uses separate queries. Cart/order data is unaffected.

### 6.3 B-20 disposition and test evidence

| Item | Disposition after plan acceptance | Tests | Migration |
|---|---|---|---|
| B-20.1 exact-config rule | Remove Rust-only array equality; retain canonical ownership/activity checks | Live cart/validate/quote/checkout matrix + hermetic core vectors | None |
| B-20.2 active-only loader | Load all modifier rows for validation; keep public display active-only | Live inactive-modifier matrix for all four kinds | None |

B-20 does not require an owner policy decision per the roadmap, but the behavior change must be reviewed with this plan before implementation.

---

## 7. UD-10 owner decision brief — Quote identity and stale-quote protection

> **STATUS: `OWNER DECISION REQUIRED`.** The source classification in `docs/OWNER_ARCHITECTURE_DECISIONS.md` is `UNRESOLVED — MORE EVIDENCE REQUIRED`. The roadmap lists UD-10 as an M5 blocker. The recommendation below is a proposal, not an approval.

### 7.1 Current behavior (verified)

- `POST /api/v1/pricing/quote` requires `cart:manage` and is stateless.
- It parses/merges items, hard-validates catalog references, evaluates through the core engine, resolves delivery zone/address ownership, validates coupon, calculates tax/discount/delivery, and returns `PricingQuoteResponse`.
- `PricingQuoteResponse` contains items, `fulfillment_type`, `breakdown`, `applied_coupon`, `delivery_zone`, `is_accepting_orders`, and `gst_bps`. It contains **no** quote identifier, payload hash, generation, issue time, expiry, or session/cart binding.
- `POST /api/v1/checkout` independently parses/re-prices the submitted items, validates coupon/zone/slot/inventory, and uses an `Idempotency-Key` request hash for order replay/conflict. That hash is **not** a quote identity.
- The client uses local `quoteKey`/`quotedKey`/`effectiveQuote` state to avoid displaying a quote that does not match current input. That is client-side freshness only.

### 7.2 Problem

A price/catalog/coupon/zone change between quote display and checkout is not detectable by the server as “stale quote.” Checkout still computes the authoritative total, so client price spoofing is prevented, but the user can be shown one total and charged another. The M5 acceptance criterion “No stale quote without approved policy” cannot be marked passed under current behavior; it can only be recorded as an accepted temporary limitation if the owner chooses Option A.

### 7.3 Options

| Option | Shape | Advantages | Disadvantages |
|---|---|---|---|
| **A** | No server identity; keep server recomputation + client-side key matching | No contract change; no migration; current clients unaffected | Stale displayed totals remain; no server-side proof; acceptance criterion remains unmet |
| **B** | Server-issued quote ID + canonical payload hash + TTL | Traceability; simple expiry; checkout can verify quote presence/age | No cart/session binding unless added; still needs a freshness policy; quote storage/transport decision |
| **C** | Monotonic quote generation bound to session/cart; stale checkout → `409` + fresh quote | Directly rejects stale writes; binds quote to user/cart state | Requires version semantics; client must handle 409/fresh quote; cart mutation events must invalidate generations |
| **D** | Combine B + C behind one authoritative quote route | Strongest identity + freshness + binding; one route | Largest contract surface; must reconcile with Phase 9 `D9-10` (no compatibility layers) and existing `/pricing/quote` clients |

### 7.4 Recommendation (proposal only)

The existing owner-decision record recommends **Option D**: one authoritative quote route, one server-owned identity, a canonical configuration hash or generation, a TTL, session/cart binding, and `409` stale rejection with a fresh quote. This plan adopts that as the **recommended candidate**, not a decision. Exact field names, TTL, status code, error code, route authority, and compatibility aliases remain owner decisions.

### 7.5 Questions the owner must answer

1. Is `/api/v1/pricing/quote` the single authoritative route, or is the nightly `/api/v1/pizza-builder/quote` route also to be adopted? (The accepted lineage currently has no builder route.)
2. What is the quote identity: opaque ID, canonical payload hash, monotonic generation, or a combination?
3. What is the TTL/freshness window, and is expiry sliding or fixed?
4. What is the stale response: `409`, `422`, or another status; what error code and response body shape?
5. Is the quote bound to the user, the persisted cart, the submitted item set, or a hash of all three?
6. Are compatibility aliases/fields permitted given `D9-10`, or must clients migrate atomically?
7. Does checkout require a valid quote identity, or only verify one when supplied? (The former is a breaking change.)
8. Is persistence required (quote table) or can the identity be a signed/stateless token? A table would require a new migration and owner approval.

### 7.6 Impact if approved

- **API/DTO:** additive quote identity/freshness fields; possible conditional checkout behavior; contract fixtures and OpenAPI updates.
- **DB/migration:** only if the owner chooses persisted quotes or server-side generation state. That would be a **new** additive migration; existing migrations `0001`–`0011` must not be edited. No migration is authored by this plan.
- **Client compatibility:** additive response fields are backward-compatible; requiring quote identity at checkout is not. A staged migration needs an owner-approved deprecation window.
- **Tests:** TTL boundary, tampered/mismatched identity, cross-user/cart binding, cart mutation invalidation, price/coupon/zone change between quote and checkout, concurrent quote/checkout, and exact-SHA contract fixtures.
- **Rollback:** if identity is additive and checkout verification is optional, revert/disable verification without data loss. If persisted quotes are introduced, retain the additive table or use a forward fix; do not destructively roll back production data.

### 7.7 Impact if deferred or rejected

M5-T04 can still verify canonical pricing arithmetic, zone/coupon behavior, and current stateless contract. The “no stale quote without approved policy” acceptance criterion remains **open/blocked**, and M5 exit cannot claim it. The plan must record the limitation explicitly rather than inventing a policy.

---

## 8. UD-11 owner decision brief — Cart identity, versioning, undo, and mutation responses

> **STATUS: `OWNER DECISION REQUIRED`.** The source classification in `docs/OWNER_ARCHITECTURE_DECISIONS.md` is `RECOMMENDED — OWNER APPROVAL REQUIRED`. The roadmap lists UD-11 as an M5 blocker. The recommendation below is a proposal, not an approval.

### 8.1 Current behavior (verified)

- The cart is one row per user (`carts.user_id UNIQUE`); `GET /api/v1/cart` loads by principal user ID.
- `PUT /api/v1/cart` performs a whole-cart replace in a transaction:
  - locks the cart row with `SELECT id FROM carts WHERE user_id = $1 FOR UPDATE`;
  - updates `updated_at`;
  - deletes all `cart_items`;
  - inserts fresh item UUIDs for the merged request;
  - returns the full cart.
- There is no version/revision/ETag field and no `If-Match`/version precondition. Concurrent writers serialize on the row lock, but the second writer overwrites the first: last writer wins.
- `CartResponseDto` returns `cart_id`, items, totals, availability, and `updated_at` only. It does not return a mutation action, resulting item ID, or version.
- The database schema has no cart version column; only `carts.updated_at` exists.
- Android currently keeps undo in memory and uses local merge keys; accepted-line IDs can become stale after replace.

### 8.2 Problem

- Multi-device edits can silently lose a whole cart update.
- Clients cannot reliably correlate an optimistic mutation with the server's resulting line because replace regenerates IDs.
- There is no agreed mutation response contract, so “Cart contracts agreed” cannot be marked passed.
- The current `FOR UPDATE` is necessary but not sufficient: it prevents partial writes, not lost updates.

### 8.3 Options

| Option | Shape | Advantages | Disadvantages |
|---|---|---|---|
| **A** | Keep local merge and in-memory undo; document process-death loss | No contract/schema change; current UX preserved | Lost updates, stale IDs, no mutation contract; acceptance criterion unmet |
| **B** | Server-generated IDs canonical; client correlation keys; superset signature including modifiers; cart/line version or `If-Match`; stale write → `409` + fresh cart; mutation response (ID, action, version, recomputed unit price); undo remains local | Fixes identity and lost updates; moderate contract surface; compatible with current cart model | Undo still lost on process death; requires DTO/schema additions and client migration |
| **C** | Option B plus server soft-delete and one-shot durable undo tokens | Durable undo across process death | New server state, token lifecycle, retention rules, more migrations and tests |
| **D** | Defer and block cart integration | Avoids risk | Blocks M5 exit and Android integration; not recommended |

### 8.4 Recommendation (proposal only)

The existing owner-decision record recommends the **Option B foundation**: server-generated IDs canonical, client correlation keys for optimistic operations, a superset signature that includes approved modifier fields, version/`If-Match` handling, stale writes returning `409` with a fresh cart, and mutation responses returning the canonical ID, action, version, and recomputed unit price. The owner must separately choose **B's local-only undo limitation** or **C's durable server undo**.

### 8.5 Questions the owner must answer

1. Are server-generated line IDs canonical, with client IDs treated only as correlation keys?
2. Is the version per cart, per line, or both? Is it monotonic, an ETag/hash, or `updated_at`-based?
3. What is the stale-write status and body: `409` plus fresh cart, `412 Precondition Failed`, or another contract?
4. What exact mutation response fields are required (action, resulting ID, version, unit price, line totals)?
5. Is undo local-only (B) or durable server-side (C)? If C, what are the retention, one-shot, and authorization rules?
6. Must `PUT /api/v1/cart` remain the only mutation route, or is a new mutation route required? (New routes need contract approval.)
7. How do legacy clients that omit version/`If-Match` behave during migration?
8. Does the cart signature include all Phase 8 modifier IDs and normalize arrays identically to the core merge key?

### 8.6 Impact if approved

- **API/DTO:** cart version/ETag fields; conditional request header; `409`/fresh-cart response; mutation response fields. Additive fields can preserve old readers; a required precondition is breaking for old writers.
- **DB/migration:** a cart version column and possibly line versions are **new additive migrations**. Existing migrations and checksums must not be edited. No migration is authored by this plan.
- **Client compatibility:** staged rollout is required if `If-Match` becomes mandatory. Optional version first, then enforcement after client adoption.
- **Tests:** concurrent replaces with same/different versions; stale `409`; missing/invalid version; client correlation key mapping; ID stability across no-op/partial edits; modifier-inclusive signature; multi-device lost-update prevention; durable undo (if C) lifecycle.
- **Rollback:** additive columns/fields can be left in place while disabling enforcement. Avoid destructive down-migrations in production; use a forward fix or feature flag.

### 8.7 Impact if deferred or rejected

M5-T02 can verify today's ownership, replace/clear, merge, limits, and last-writer-wins behavior, but cannot satisfy “Cart contracts agreed” or claim lost-update protection. M5 exit remains blocked. The plan must not silently tighten or loosen the current contract.

---

## 9. Existing coverage and gap matrix

### 9.1 Coverage by roadmap task

| Task | Existing evidence at HEAD | Gap for M5 | Ready now? | Blocker |
|---|---|---|---|---|
| **M5-T01** Catalog/product APIs | Public menu path; owner seed helper; image lifecycle live test; hermetic DTO/OpenAPI tests | Explicit category/product/variant/crust/topping CRUD + visibility + cache invalidation + RBAC + canonical modifier fields | Test authoring yes; execution live-only | Live PG |
| **M5-T02** Cart create/update/read/delete | Cart PUT/GET happy path in giant live test | Ownership/IDOR; replace/clear; merge/limits; concurrent writes; mutation response; version | Authoring yes; version assertions blocked | UD-11 + live PG |
| **M5-T03** Cart validation/persistence | Core validation vectors; Phase 8 modifier persistence live test; half-config regression | Validate endpoint; unavailable/inactive issues; all modifier fields; feature flags; B-20 codes | Authoring yes; B-20 behavior change after plan acceptance | Live PG; B-20 review |
| **M5-T04** Pricing quote | Quote totals with coupon/delivery in giant test; extensive hermetic pricing vectors | Empty/min-order/zone/address/unavailable/error parity; quote vs checkout consistency; quote identity/staleness | Pricing tests yes; identity blocked | UD-10 + live PG |
| **M5-T05** Coupons/discounts | Coupon create/list/quote discount; hermetic evaluator matrix | Eligibility matrix at HTTP/DB; expiry; global/user limits; concurrency; owner update/delete/soft-deactivate; reservation commit/release | Authoring yes | Live PG |
| **M5-T06** Delivery zones/slots | Zone check hit/miss; public slots; owner create/delete; slot-in-use delete; cancel path exists in source but restoration is not asserted | Zone CRUD/update/delete; cutoff/full/type errors; capacity concurrency; reservation release on expiry/cancel; min order at quote/checkout | Authoring yes | Live PG |
| **M5-T07** Checkout/order creation | Razorpay/COD; replay/conflict; cancel response/status (restoration unasserted); modifier persistence | Missing/invalid key; empty cart; store closed; zero total; address IDOR; insufficient inventory; concurrent idempotency/inventory/coupon/slot; clear_cart; snapshots; atomic rollback; cancel restore stock/slot | Authoring yes; execution live-only | Live PG; UD decisions only where version/quote required |
| **M5-T08** Contract/integration tests | DTO round-trip; OpenAPI sample path check; live tests above | Exact-SHA commerce matrix: every route, status, error code, permission, response field; fixtures; evidence doc | **Yes (hermetic)** | None for matrix authoring; live execution needs PG |

### 9.2 Test ID scheme for the M5 matrix

Use stable IDs so evidence can be mapped to the roadmap:

- `M5-CAT-xx` — catalog/product/image.
- `M5-CART-xx` — cart read/replace/ownership/replace semantics.
- `M5-VAL-xx` — validate endpoint, soft issues, persistence.
- `M5-QUOTE-xx` — pricing quote.
- `M5-CPN-xx` — coupons/discounts.
- `M5-ZONE-xx`, `M5-SLOT-xx` — delivery/slots.
- `M5-CHK-xx` — checkout/idempotency/reservations.
- `M5-CON-xx` — cross-cutting DTO/status/permission/OpenAPI contract.

Every matrix row must record: route, method, role/permission, request fixture, expected HTTP status, expected error code (if any), required response fields, live/hermetic classification, and evidence file/test name.

### 9.3 Minimum test scenarios by task

The following are the minimum acceptance scenarios. They are expanded into work items in §13.

| Task | Required scenarios |
|---|---|
| T01 | Public menu active visibility; inactive category/product/crust/topping/modifier exclusion; owner list includes inactive; category/product/variant/crust/topping CRUD; validation failures; owner RBAC 401/403; cache invalidation after write; modifier arrays present with canonical wire fields |
| T02 | User A cannot read/replace user B cart; empty PUT clears; duplicate configurations merge to qty cap; >50 lines/quantity 0/26 rejected; replace response shape; concurrent PUT = one whole payload wins with no partial state; current no-version behavior documented (UD-11 conditional) |
| T03 | Validate does not persist; `cart_id=null`; unavailable product/variant/crust/topping/modifier issues; `all_available`/counts; all modifier fields persist through PUT/GET; legacy payload defaults; feature-disabled writes; B-20 codes after fix |
| T04 | Delivery/pickup totals; GST/discount/delivery fee; modifier extras; empty cart (Q-2); below-min delivery (Q-1); unserviceable zone; address not found/foreign; unavailable item; coupon invalid/expired; quote vs checkout total consistency; UD-10 identity/TTL/stale only after decision |
| T05 | Available list eligibility/reasons/estimated discount; inactive/not-started/expired/min-order; global max; per-user max; duplicate code; invalid params; owner update; delete unused vs soft-deactivate used; concurrent last use; reservation commit on payment success and release on failure/cancel/expiry |
| T06 | Pincode validation/serviceability; zone CRUD/update/delete; min order pre-discount; slot type/date/cutoff/capacity; owner capacity update below reserved; concurrent last seat; slot reservation commit/release; ASAP with slot; scheduled without slot |
| T07 | Missing/invalid idempotency key; replay same hash; conflict different hash; concurrent identical key one order; COD vs Razorpay status; store closed; empty cart; zero total; address IDOR; insufficient inventory rollback; coupon/slot failure rollback; clear_cart true/false; order snapshots; cancel/expiry release |
| T08 | Exact-SHA contract fixtures for all commerce routes; every status/error code; every permission; OpenAPI completeness; DTO field assertions; evidence attached to HEAD |

---

## 10. Test strategy and environment authorization

### 10.1 Two-layer strategy

1. **Hermetic layer (runnable now):** `pizzora-core` pricing/cart/coupon tests, API DTO round-trip tests, OpenAPI generation checks, fixture/serde validation, and compile-only contract tests. No database.
2. **Live layer (blocked):** HTTP tests against a disposable PostgreSQL 18.6 database using the existing isolated-database harness. These are the only tests that can prove transactions, locks, constraints, idempotency, reservations, and exact HTTP behavior.

### 10.2 Live environment preconditions (owner authorization required)

The owner must explicitly authorize the M5 test environment before any of the following:

- PostgreSQL **18.6** reachable via `DATABASE_URL`.
- Disposable database(s), not production and not a production clone.
- Permission to create/drop `pizzora_it_%` databases (the harness does this).
- Confirmation that no historical/production rows will be copied; all fixtures are seeded from migrations + APIs/SQL.
- A recorded environment identity (host/container, PostgreSQL version, database prefix) for evidence.
- Agreement that live tests run serially (`--test-threads=1`) because the harness drops/creates databases and fixed slot times collide under parallelism.

No database was provisioned or modified for this audit. The plan does **not** authorize provisioning; it defines what must be authorized.

### 10.3 Commands for the live phase (after authorization)

From `rust/` with the pinned toolchain:

```bash
# Full commerce-focused live files (examples; exact selection finalized in M5.1)
RUSTUP_TOOLCHAIN=1.88.0 cargo test -p pizzora-api --test pg18_http_contracts -- --ignored --test-threads=1
RUSTUP_TOOLCHAIN=1.88.0 cargo test -p pizzora-api --test pg18_phase8_reorder -- --ignored --test-threads=1
RUSTUP_TOOLCHAIN=1.88.0 cargo test -p pizzora-api --test m5_commerce_contracts -- --test-threads=1
```

The final command set must be recorded exactly, including the selected test names, because ignored suites contain non-M5 tests (auth, WS, workers, payments).

### 10.4 Test data rules

- Seed storefront/catalog through owner APIs where routes exist; insert modifier rows (cheeses/sauces/standard/half configs) via SQL because no owner routes exist.
- Use unique tags/pincodes/coupon codes per test to avoid global unique collisions.
- Use deterministic future IST dates/slots; avoid real-time sleeps where a controllable state transition can be used.
- Use the isolated-database harness for every live test; never share a database across tests.
- Do not copy historical orders/users/carts; create fresh fixtures.
- Clean up only the disposable test database; never touch a configured production database.

---

## 11. Dependency graph and execution order

### 11.1 Graph

```text
Owner review of this plan
   |
   +--> B-20 reconciliation approval (no DB) ----------------------+
   |                                                               |
   +--> UD-10 decision -------------------------------------+      |
   |                                                        |      |
   +--> UD-11 decision -------------------------------------+      |
   |                                                        |      |
   +--> Live PG authorization ------------------------------+      |
   |                                                        |      |
   +--> M5-T08.1 contract matrix + fixtures (hermetic) -----+------+--> M5-T01 catalog
                                                                   |
                                                        M5-T05 coupons
                                                                   |
                                                        M5-T06 zones/slots
                                                                   |
                                             M5-T02 cart <---------+
                                                   |
                                             M5-T03 validation/persistence
                                                   |
                                             M5-T04 quote
                                                   |
                                             M5-T07 checkout
                                                   |
                                             M5-T08.2 exact-SHA live matrix + evidence
                                                   |
                                             M5 exit review
```

### 11.2 Ordering rationale

- **T08.1 first:** it defines the contract matrix and fixtures every other task consumes; it requires no database and no UD decision.
- **T01/T05/T06 next:** they establish reusable catalog/coupon/zone/slot fixtures and independent live suites.
- **T02/T03 next:** cart read/replace/validate must be stable before quote/checkout tests.
- **T04 next:** quote depends on catalog/cart/coupon/zone fixtures.
- **T07 last among feature tasks:** checkout depends on cart parsing, catalog refs, coupons, zones/slots, and inventory.
- **T08.2 final:** consolidate exact-SHA evidence after all fixes.
- B-20 changes should land before T02/T03/T04/T07 parity assertions are finalized.
- UD-10 affects T04/T07 assertions; UD-11 affects T02/T08. Their implementation cannot start before decisions.

### 11.3 Ready vs blocked

| Readiness | Work |
|---|---|
| **Ready after plan acceptance (hermetic, no DB)** | M5-T08.1 contract matrix/fixtures; test-harness extension for modifier fixtures; DTO/OpenAPI assertions; B-20 source reconciliation and hermetic core tests |
| **Blocked on live-PG authorization only** | Execution of T01/T05/T06 live suites; T02/T03 current-behavior tests; T04 canonical pricing; T07 checkout matrix; T08.2 evidence |
| **Blocked on UD-10** | Quote identity/TTL/stale-rejection implementation and tests; any checkout quote-verification contract |
| **Blocked on UD-11** | Cart version/`If-Match`/mutation-response implementation and concurrency acceptance; any durable undo |
| **Blocked on owner review of this plan** | B-20 behavior changes and the newly found quote/checkout parity fixes |

---

## 12. Milestones and deliverables

| Milestone | Content | Deliverable | Gate |
|---|---|---|---|
| **M5.0** | Plan review; UD-10/UD-11 decisions; live-PG authorization | Signed decision record + environment authorization | Owner |
| **M5.1** | T08.1 contract matrix, fixtures, harness extension | `m5_commerce_contracts` test skeleton + fixture files + matrix doc | Hermetic review |
| **M5.2** | T01 catalog + T06 zones/slots | Catalog/zone/slot live suites and evidence | Live PG |
| **M5.3** | T05 coupons + T02/T03 cart | Coupon/cart live suites and B-20 evidence | Live PG; B-20 approved |
| **M5.4** | T04 pricing quote | Canonical quote suite; UD-10 implementation only if approved | Live PG; UD-10 for identity |
| **M5.5** | T07 checkout | Checkout/idempotency/reservation suite | Live PG; dependent fixes merged |
| **M5.6** | T08.2 exact-SHA matrix | Full evidence bundle at final HEAD | All suites green |
| **M5.7** | M5 exit review | Report with exact HEAD/status/commands/results; roadmap status update proposal | Owner |

M5 is a single milestone with eight roadmap tasks; the sub-milestones above are implementation checkpoints, not new roadmap milestones.

---

## 13. Task-by-task implementation plan and acceptance criteria

### M5-T01 — Verify catalog and product APIs

**Objective:** Prove public/owner catalog behavior, visibility, CRUD, RBAC, cache invalidation, and canonical builder fields.

**Dependencies:** M5.1 fixtures/harness; live PG authorization.

**Work items**

1. Extend the test harness to seed cheeses, sauces, standard toppings, and half-and-half configs via SQL, plus active/inactive variants of each.
2. Add `M5-CAT` tests for:
   - public menu includes only active categories/products/crusts/toppings and active modifier rows;
   - inactive category hides its products; inactive product/crust/topping/modifier is excluded or marked unavailable per canonical contract;
   - owner list endpoints include inactive rows;
   - category/product/variant/crust/topping create/update/delete (including soft-deactivate when referenced) and validation failures;
   - owner RBAC: missing token 401, customer/kitchen 403, owner 200/201;
   - public menu cache is invalidated after each owner catalog write;
   - modifier arrays/fields and canonical wire names are present and correctly scoped to products.
3. Keep the existing image lifecycle test as regression; do not duplicate S3 coverage unnecessarily.

**Acceptance criteria**

- Every public/owner catalog route in §4.1 has at least one positive and one negative contract assertion.
- Active/inactive visibility and cache invalidation are proven against live DB.
- Modifier fields from the canonical builder contract are asserted on menu and product responses.
- No owner modifier-admin route is added.
- Evidence includes route, role, status, response fields, and exact HEAD.

**Files likely touched:** `rust/crates/pizzora-api/tests/common/mod.rs`, new `tests/m5_commerce_contracts.rs` (or a catalog-specific test file), fixtures.

### M5-T02 — Verify cart create, update, read, and delete operations

**Objective:** Prove ownership, replace/clear semantics, merge/limits, response shape, and current concurrency behavior; implement UD-11 only if approved.

**Dependencies:** M5.1; T01 fixture; UD-11 for version/mutation-response assertions; live PG.

**Work items**

1. `M5-CART-01` ownership/isolation: user A GET/PUT cannot see or mutate user B's cart; principal-derived user ID is authoritative.
2. `M5-CART-02` replace semantics: empty PUT clears; duplicate configurations merge; quantity cap 25; >50 raw lines rejected; invalid quantity/UUID rejected; response totals/counts/availability consistent.
3. `M5-CART-03` persistence: GET after PUT returns the same merged lines and all modifier fields.
4. `M5-CART-04` concurrency: two simultaneous whole-cart PUTs; assert no partial state and document the observed winner. If UD-11 Option B/C is approved, add version/`If-Match`/409 assertions instead of accepting last-writer-wins.
5. Add a contract test that the current response has no version field and `updated_at` is present; mark it as the UD-11 baseline, not an acceptance of the gap.

**Acceptance criteria**

- Ownership/IDOR is proven.
- Replace/clear/merge/limits match the accepted contract.
- Concurrent writes never produce partial carts.
- If UD-11 is still unresolved, the test records last-writer-wins and the plan/report marks “Cart contracts agreed” blocked.
- If UD-11 is approved, stale writes are rejected with the approved status/body and canonical mutation fields are returned.

**Files likely touched:** tests; `services/cart.rs` for B-20.1; `dto.rs`/`services/cart.rs`/possibly a new migration only if UD-11 is approved.

### M5-T03 — Verify cart validation and persistence

**Objective:** Prove soft validation, unavailable/inactive issue behavior, persistence of approved fields, feature flags, and B-20 code parity.

**Dependencies:** M5-T02; B-20 approval; live PG.

**Work items**

1. `M5-VAL-01` validate is read-only: no cart row is created/updated; `cart_id=null`; response shape matches.
2. `M5-VAL-02` unavailable matrix: inactive product/category/variant/crust/topping/cheese/sauce/standard/half; assert canonical issue codes and messages, `all_available=false`, counts.
3. `M5-VAL-03` persistence matrix: every Phase 8 modifier field survives PUT/GET and appears in the view; legacy payload without modifiers still deserializes.
4. `M5-VAL-04` feature flags: disabled cheese/sauce/standard/half writes return `FEATURE_DISABLED`; read/validation behavior is documented.
5. `M5-VAL-05` B-20.1 custom half arrays and B-20.2 inactive row codes across cart/validate/quote/checkout.

**Acceptance criteria**

- Validate does not mutate storage.
- Soft issue codes are canonical and complete.
- All approved modifier fields persist and round-trip.
- B-20.1/B-20.2 are either fixed and proven, or explicitly recorded as open with the owner-review gate.
- Hermetic core vectors continue to pass.

**Files likely touched:** tests; `services/cart.rs` (loader/check); core tests only if a new vector is needed.

### M5-T04 — Verify pricing quote APIs

**Objective:** Prove canonical pricing arithmetic and quote behavior; close UD-10 only if approved.

**Dependencies:** T01/T02/T03 fixtures; T05 coupon fixture; T06 zone fixture; UD-10 for identity; live PG.

**Work items**

1. `M5-QUOTE-01` canonical totals: delivery and pickup; GST; delivery fee; percent/flat/capped discount; modifier extras; quote item views.
2. `M5-QUOTE-02` error parity: empty cart (Q-2), below-min delivery (Q-1), unserviceable zone, address not found/foreign, unavailable item code/details (Q-3), invalid coupon.
3. `M5-QUOTE-03` quote vs checkout: same items/zone/coupon produce the same subtotal/discount/fee/tax/total, allowing only explicitly documented differences.
4. `M5-QUOTE-04` UD-10 (only if approved): identity/TTL/binding/tamper/stale/409/fresh quote tests; contract fixtures; client-compatibility assertions.
5. If UD-10 remains unresolved, add a test that documents the current stateless shape and mark the stale-policy acceptance criterion blocked.

**Acceptance criteria**

- Canonical pricing is proven live and cross-checked against hermetic vectors.
- Q-1/Q-2/Q-3 are fixed (recommended) or explicitly owner-accepted with recorded divergence.
- Quote and checkout agree on totals for the same inputs.
- UD-10 identity tests pass and the “no stale quote without approved policy” criterion is satisfied; otherwise the criterion remains blocked and is not claimed.

**Files likely touched:** tests; `services/pricing.rs` parity fixes; `dto.rs` only if UD-10 is approved.

### M5-T05 — Verify coupons and discounts

**Objective:** Prove eligibility, usage limits, expiry, owner CRUD, and reservation lifecycle.

**Dependencies:** M5.1; live PG; T06/T07 for redemption/cancel paths.

**Work items**

1. `M5-CPN-01` available list: active/time-valid filter, min-order reason, global remaining, per-user remaining, estimated discount, code normalization.
2. `M5-CPN-02` eligibility negatives: inactive/not-started/expired/min-order/global limit/per-user limit; each expected code/reason.
3. `M5-CPN-03` owner CRUD: create/list/update/delete; duplicate code; invalid discount/date/limits; `max_uses < usage_count`; delete unused vs soft-deactivate referenced.
4. `M5-CPN-04` concurrency: two checkouts race for the last global use; exactly one succeeds, the other gets the canonical limit error; reservation rows consistent.
5. `M5-CPN-05` lifecycle: reservation on Razorpay pending; commit on success; release on payment failure/expiry/cancel; `usage_count` only increments on commit.

**Acceptance criteria**

- Eligibility matrix is proven through HTTP/DB, not only core unit tests.
- Owner CRUD and soft-deactivate behavior are proven.
- No coupon over-redemption under concurrency.
- Reservation commit/release leaves no leaked active reservation.

**Files likely touched:** tests; `pizzora-db/src/coupons.rs` only if a defect is proven.

### M5-T06 — Verify delivery zone and slot APIs

**Objective:** Prove serviceability, min order, cutoff, capacity, and reservation behavior.

**Dependencies:** M5.1; live PG; T05/T07 for coupon/checkout interactions.

**Work items**

1. `M5-ZONE-01` pincode validation/serviceability hit/miss; owner CRUD/update/delete; min order and delivery fee boundaries.
2. `M5-SLOT-01` public listing by type/date; `is_bookable`/reason for inactive, cutoff passed, full; owner create/update/delete; capacity update below reserved rejected.
3. `M5-SLOT-02` checkout scheduled slot: type mismatch, not found, inactive, cutoff passed, full; ASAP with slot rejected; scheduled without slot rejected.
4. `M5-SLOT-03` concurrency: two checkouts race for the last seat; exactly one succeeds; reservation `reserved_count` consistent.
5. `M5-SLOT-04` lifecycle: reservation committed for COD, active for Razorpay pending, released on failure/expiry/cancel; owner cannot delete in-use slot.

**Acceptance criteria**

- Serviceability/min-order/cutoff/capacity rules are proven live.
- No overbooking under concurrency.
- Slot reservations do not leak after terminal order states.
- Error codes/statuses match the approved contract.

**Files likely touched:** tests; `services/slots.rs`/`zones.rs` only if a defect is proven.

### M5-T07 — Verify checkout and order creation

**Objective:** Prove idempotency, store/address/zone/coupon/slot/inventory rules, atomic rollback, order placement, and clear-cart behavior.

**Dependencies:** T01/T02/T03/T05/T06; B-20 and Q-3 fixes for parity; live PG; UD-10 only if checkout quote verification is approved.

**Work items**

1. `M5-CHK-01` idempotency: missing key `MISSING_IDEMPOTENCY_KEY`; >128 chars `INVALID_IDEMPOTENCY_KEY`; same key/same hash replay `200` + `idempotent_replay=true`; same key/different hash `409 IDEMPOTENCY_CONFLICT`; concurrent same key produces exactly one order.
2. `M5-CHK-02` validation/state: empty cart, store closed, zero total, invalid payment/schedule, address IDOR, unserviceable zone, min order, unavailable items, coupon/slot errors.
3. `M5-CHK-03` inventory: sufficient stock decrements/reserves; insufficient stock aborts the whole transaction (no order, no coupon/slot/inventory residue); concurrent last unit exactly one winner.
4. `M5-CHK-04` coupon/slot rollback: failure after coupon validation/slot increment must not leak reservations or reserved counts.
5. `M5-CHK-05` order snapshots and statuses: COD `PLACED`, Razorpay `PENDING_PAYMENT`; delivery address snapshot; totals/GST/coupon snapshot; modifier snapshots; `clear_cart` true/false.
6. `M5-CHK-06` payment/cancel/expiry lifecycle: commit and release reservations; cancellation restores stock/slot; idempotent replay remains stable.

**Acceptance criteria**

- Exactly one order for concurrent identical idempotent requests.
- Every failure path leaves no partial order/reservation.
- Inventory/coupon/slot concurrency is proven, not inferred.
- Order snapshots match the accepted contract.
- Current checkout behavior is recorded if UD-10 quote verification is not approved.

**Files likely touched:** tests; `services/checkout.rs` parity fix for Q-3; `pizzora-db` only if a defect is proven.

### M5-T08 — Add API contract and integration tests

**Objective:** Produce the exact-SHA commerce contract matrix, fixtures, and evidence bundle; complete the verification at the final HEAD.

**Dependencies:** T01–T07; M5.1 skeleton; live PG; all fixes merged.

**Work items**

1. `M5-T08.1` (hermetic, first):
   - create `m5_commerce_contracts` fixtures for every M5 route;
   - assert DTO wire names/required/optional fields against the accepted contracts;
   - assert OpenAPI contains every registered M5 route and method;
   - define the status/error/permission matrix;
   - add compile-only/live-skeleton tests.
2. `M5-T08.2` (live, final):
   - run the matrix at the exact HEAD;
   - attach command, environment, DB version, test names, counts, and failures to the M5 report;
   - reconcile every roadmap task status;
   - attach B-20 and UD-10/UD-11 evidence (or explicit blocked status).

**Acceptance criteria**

- Every M5 route appears in the matrix with at least one positive and one negative assertion.
- Every expected error code and permission is asserted.
- OpenAPI path/method completeness is asserted for M5 routes.
- Evidence names the exact HEAD and environment; no unexecuted test is reported as passed.
- The final report states ready/blocked tasks and does not claim M5 exit while UD-10/UD-11 or live PG remain blocked.

**Files likely touched:** new test file(s), fixtures, possibly `openapi.rs` only for documentation completeness (no route changes).

---

## 14. Contract fixture plan

### 14.1 Fixture shape

Each fixture row should be machine-readable and reviewable, for example:

| Field | Example |
|---|---|
| `id` | `M5-QUOTE-02` |
| `task` | `M5-T04` |
| `method` / `path` | `POST /api/v1/pricing/quote` |
| `role` | `CUSTOMER` |
| `request` | named fixture or inline JSON |
| `expected_status` | `422` |
| `expected_error_code` | `DELIVERY_MIN_ORDER_NOT_MET` |
| `required_response_fields` | `error.code`, `error.message`, `error.details.min_order_paise` |
| `forbidden_response_fields` | secrets/internal SQL |
| `layer` | `live` or `hermetic` |
| `evidence` | test name + artifact path |

### 14.2 What must be pinned

- Exact wire names for cart/quote/checkout/catalog/coupon/zone/slot DTOs (the existing DTO round-trip test is the starting point).
- Optional/default behavior for Phase 8 modifier fields and legacy payloads.
- Status codes: 200/201/204/400/401/403/404/409/422/503 where applicable.
- Error codes and details for every negative scenario in §9.3.
- Permission matrix: public vs customer (`cart:manage`, `checkout:create`) vs owner (`owner:catalog_manage`, `owner:coupons_manage`, `owner:zones_slots_manage`, `owner:inventory_manage`, `owner:recipes_manage`).
- OpenAPI path/method presence for every M5 route.
- The current quote/cart identity shape (and the approved future shape if UD-10/UD-11 are decided).

### 14.3 Fixture sources

Fixtures must be derived from the accepted contracts and Kotlin behavior, not invented from Rust implementation quirks. Where Rust currently diverges (Q-1/Q-2/Q-3/B-20), the fixture records the canonical expected behavior and the implementation task that will make it pass.

---

## 15. Risks and mitigations

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Live PG authorization does not arrive | Medium | M5 cannot exit; no transaction evidence | Keep hermetic work moving; make authorization the explicit M5.0 gate; do not substitute SQLite or a shared DB |
| UD-10/UD-11 decisions slip | High | Quote/cart acceptance criteria remain blocked | Deliver this brief; separate implementation tasks; do not invent policy; mark exit blocked |
| B-20 reconciliation changes behavior unexpectedly | Medium | Cart/quote/checkout regressions | Land B-20 with focused tests; keep changes API-layer only; no migration; rollback is a revert |
| Concurrency tests are flaky | High | False failures or false confidence | Use deterministic barriers/locks and `--test-threads=1`; assert invariants, not timing; run repeated rounds |
| Test DB collisions | Medium | Intermittent failures | Isolated `pizzora_it_%` database per test; unique tags/pincodes/slot times; harness cleanup |
| Coupon/slot/inventory race tests leave residue | Medium | Cross-test contamination | Disposable DB per test; assert reservation/ledger counts; teardown drops DB |
| Clock/IST boundary flakiness | Medium | Cutoff/expiry tests flake | Use explicit future/past timestamps and controllable rows; avoid sleeps; test boundary with DB time |
| Menu cache hides writes | Low/Medium | False catalog test failures | Assert cache invalidation and TTL explicitly; use distinct test data; read after write |
| Modifier fixture drift | Medium | Inactive/B-20 tests target wrong rows | Centralize modifier fixture helpers; assert IDs and active flags; reuse Phase 8 patterns |
| Migrations/checksums diverge | Low | Environment setup fails or lineage is questioned | Read-only migrations; run existing migrator/locked handoff; verify checksums before tests |
| Scope creep into Ktor/Android or new routes | Medium | Violates task boundary | Enforce §2/§17; route additions require contract amendment; no client changes |
| Evidence attached to wrong SHA | Medium | M5 exit invalid | Capture `git rev-parse HEAD` before/after each live run; record environment and command; rerun at final HEAD |

---

## 16. Rollback and abort plan

### 16.1 Planning phase (current)

No source/test/migration/database changes were made. If this plan is rejected, delete/ignore the new plan document; the repository remains at `920f941...` with its 19 pre-existing untracked paths unchanged.

### 16.2 Future implementation phase

- **Source changes:** keep one commit per task or logical fix; rollback is a normal revert of the task commit. B-20 and Q-1/Q-2/Q-3 fixes are API-layer and reversible without data changes.
- **Migrations (only if UD-10/UD-11 approved):** additive only; never edit `0001`–`0011`; provide a forward-fix/rollback design in the approved decision record. Do not run destructive down-migrations on a live database.
- **Test database:** disposable; abort by closing connections and dropping the `pizzora_it_%` database. Never touch a configured production database.
- **Abort conditions:**
  - UD-10/UD-11 remain unresolved when their implementation is required;
  - live PG is not explicitly authorized;
  - migration checksum/lineage mismatch appears;
  - any test would require production/historical data;
  - a proposed fix requires a schema change not covered by an owner decision;
  - evidence cannot be tied to the exact HEAD.

If an abort condition occurs, stop, record the blocking evidence, and continue only with hermetic work that does not cross the boundary.

---

## 17. Out of scope

### 17.1 Explicitly excluded

- Ktor/Kotlin production behavior changes; Android/Room/Gradle/client work; UniFFI/binding changes.
- Better Auth/RustAuth/SeaORM/identity changes.
- New routes, including the nightly builder quote and owner cheese/sauce/size-rule administration.
- `DELETE /api/v1/cart` (not in the accepted contract; PUT empty is the clear operation).
- Migration/schema/index changes, checksum changes, and database provisioning.
- Production deployment, pushing, merging, history rewriting, or data migration.
- Copying historical data.
- Implementing UD-10/UD-11 without owner approval.
- Resolving UD-01/02/03/04/09/12 or other owner-gated decisions.
- Changing B-20 behavior during this planning task.
- KDS/payments/notifications/reports beyond what checkout tests need as lifecycle dependencies.

### 17.2 Pre-existing untracked paths preserved

The 19 untracked paths present at audit start (Android schema JSON, integration/UD/migration docs, interactive docs) remain untouched. They are not part of M5 and must not be staged, edited, or deleted by M5 implementation.

---

## 18. Recommended first implementation task

**Recommended first task: M5-T08.1 — Build the commerce contract baseline and deterministic fixture/harness layer (hermetic; no database; no UD dependency).**

Why this first:

- It unblocks every other task with a shared route/status/error/permission matrix and fixture vocabulary.
- It can be done before the owner authorizes PostgreSQL, so progress does not stall on the environment gate.
- It forces the Q-1/Q-2/Q-3 and B-20 divergences to be expressed as expected contract behavior before implementation starts.
- It produces the exact-SHA evidence skeleton that M5 exit requires.

Concrete first deliverables:

1. A checked-in M5 contract matrix covering every route in §4.1, with test IDs from §9.2.
2. Reusable fixture builders for catalog/products/modifiers/coupons/zones/slots, with active/inactive variants.
3. Hermetic assertions for DTO wire names, OpenAPI path/method completeness, and fixture validity.
4. A live-test skeleton that compiles and is `#[ignore]`-gated on `DATABASE_URL`, so M5.2 can execute immediately after authorization.
5. A short implementation note recording which rows are blocked on UD-10/UD-11 and which are ready.

**After M5-T08.1:** execute **M5-T01** (catalog/product) and **M5-T06** (zones/slots) as the first live suites, then T05, T02/T03, T04, and T07, finishing with T08.2 exact-SHA evidence and the M5 exit review.

---

## Appendix A — Evidence index

| Claim | Evidence |
|---|---|
| M5 routes exist | `rust/crates/pizzora-api/src/router.rs`; `docs/RUST_PORT_BASELINE.md` route table |
| Cart replace semantics | `rust/crates/pizzora-api/src/services/cart.rs` (`replace_cart`, `load_persisted_cart`) |
| B-20.1 exact-config rule | `services/cart.rs` (`ensure_half_and_half_config_matches`), call sites in cart/quote/checkout |
| B-20.2 active-only loader | `services/cart.rs` (`load_extended_catalog_ref_lookup`, four `WHERE is_active = TRUE` filters) |
| Core inactive/foreign semantics | `pizzora-core/src/cart_validation.rs`; `pizzora-core/tests/phase8_golden_parity_tests.rs` |
| Kotlin B-20 behavior | `backend/src/main/kotlin/com/pizzora/backend/cart/CartService.kt` (`validateModifierRefs`) |
| Quote identity shape | `pizzora-api/src/dto.rs` (`PricingQuoteResponse`); `services/pricing.rs` |
| Quote min-order/empty gaps | `services/pricing.rs`; `backend/.../pricing/PricingService.kt` |
| Checkout idempotency/reservations | `services/checkout.rs`; `pizzora-db/src/coupons.rs`, `inventory.rs`, `orders.rs` |
| Existing live coverage | `pizzora-api/tests/pg18_http_contracts.rs`, `pg18_phase8_reorder.rs` |
| Isolated DB harness | `pizzora-api/tests/common/mod.rs` |
| M5 scope/status/blockers | `docs/RUST_BACKEND_PORT_ROADMAP.html` M5 block; B-20 record |
| UD-10/UD-11 proposals | `docs/OWNER_ARCHITECTURE_DECISIONS.md` §§12–13; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` decision tables |
| B-20 recorded deferral | `docs/RUST_PORT_M3_REPORT.md` §7; `docs/RUST_PORT_ARCHITECTURE.md` M3 addendum |

## Appendix B — Audit verification record

- Starting HEAD: `920f9418af5453ace2178dab0d1dd2b742071b71`.
- Branch: `rust-m4-auth`; tracked tree clean; 19 pre-existing untracked paths.
- Hermetic commands: `cargo fmt --all -- --check` (exit 0), `cargo clippy --workspace --all-targets -- -D warnings` (exit 0), `cargo test --workspace` (111 passed / 0 failed / 47 ignored).
- No live database was used; no ignored test result is claimed as passing.
- No source, test, migration, or database change was made by this planning task.
