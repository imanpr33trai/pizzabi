# PIZZORA — M5-T08.1 Commerce Contract Baseline and Deterministic Fixture/Harness Layer

| Field | Value |
|---|---|
| Task | **M5-T08.1 — Commerce Contract Baseline and Deterministic Fixture/Harness Layer** |
| Date | 2026-12-06 |
| Branch | `rust-m4-auth` |
| Starting HEAD | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Status | **COMPLETE — hermetic contract/fixture foundation only. No live integration verification claimed. M5-T08.2 and M5-T01…T07 remain unimplemented.** |
| Scope | Rust test fixtures, test harness, DTO/route/error-contract inventory, hermetic tests, documentation |
| Database / external services | **None used. No PostgreSQL, Redis, Razorpay, object storage, migration, or deployment.** |
| Open decisions | **UD-10 and UD-11 remain unresolved. B-20.1/B-20.2 and Q-1/Q-2/Q-3 remain recorded and unfixed.** |

---

## 1. Scope and objective

This task establishes the reusable contract-testing foundation requested by `docs/RUST_PORT_M5_COMMERCE_PLAN.md` §18 and M5-T08.1:

- a machine-readable inventory of the existing Rust commerce route contracts;
- deterministic DTO fixtures for catalog, cart, quote, coupon, delivery, and checkout payloads;
- an offline HTTP harness that exercises the real Axum router/middleware/auth/error boundaries without opening a database connection;
- hermetic service-validation tests for validations that execute before the first database query;
- a known-gap register that preserves UD-10, UD-11, B-20, and the three additional quote discrepancies.

This task does **not** implement M5-T01 through M5-T08 production verification, does not change production behavior, and does not resolve any owner decision.

## 2. Exact starting branch and HEAD

| Item | Starting state |
|---|---|
| Branch | `rust-m4-auth` |
| HEAD | `920f9418af5453ace2178dab0d1dd2b742071b71` (`docs(m4.9): add final security report and update master plan`) |
| Tracked working tree | Clean |
| Untracked paths | 20: the 19 pre-existing paths plus `docs/RUST_PORT_M5_COMMERCE_PLAN.md` |
| Toolchain | Rust `1.88.0` via `rust/rust-toolchain.toml` |

No tracked modification existed at task start. The accepted plan was read in full. The pre-existing untracked paths and the M5 plan were preserved.

## 3. Commerce API contract inventory

The canonical machine-readable inventory is `rust/crates/pizzora-api/tests/common/m5/contract.rs` (`COMMERCE_ROUTES`). It contains **48 route+method rows** across eight surfaces. Every row records ID, method, path, auth, request DTO, response DTO, success status, stable route-specific error codes, ownership/validation notes, and existing coverage.

| Surface | Routes and methods represented | Request / response contracts | Success statuses | Coverage classification |
|---|---|---|---|---|
| Public catalog | `GET /api/v1/catalog/categories`, `GET /api/v1/catalog/menu` | none → `Vec<CategoryDto>`, `PublicMenuResponse` | 200 | DTO fixture + OpenAPI subset; live reads pending |
| Customer cart | `GET/PUT /api/v1/cart` | none / `ReplaceCartRequest` → `CartResponseDto` | 200 | Missing-auth route proof + DTO + pre-DB validation + existing live smoke |
| Cart validation | `POST /api/v1/cart/validate` | `ValidateCartRequest` → `CartResponseDto` | 200 | Missing-auth route proof + DTO/core validation; live read-only proof pending |
| Pricing quote | `POST /api/v1/pricing/quote` | `PricingQuoteRequest` → `PricingQuoteResponse` | 200 | Missing-auth route proof + DTO + existing live quote smoke; Q gaps open |
| Customer coupons | `GET /api/v1/coupons/available` | optional `subtotal_paise` → `AvailableCouponsResponse` | 200 | Missing-auth route proof + DTO + existing live smoke |
| Checkout | `POST /api/v1/checkout` | `CheckoutRequest` + `Idempotency-Key` header → `CheckoutResponse` | 201 new, 200 replay | Missing-auth + pre-DB key validation + existing live replay/conflict smoke |
| Owner catalog | categories GET/POST/PATCH/DELETE; products GET/POST/PATCH/DELETE; variant create/update; crusts GET/POST/PATCH; toppings GET/POST/PATCH; image presign/confirm/delete | Category/product/variant/crust/topping/image DTOs | 200/201/204 | Missing-auth proof for every route+method; product pre-DB validation; existing image smoke |
| Owner coupons | `GET/POST /api/v1/owner/coupons`, `PATCH/DELETE /api/v1/owner/coupons/{id}` | `CreateCouponRequest`, `UpdateCouponRequest`, `CouponDto` | 200/201/204 | Missing-auth proof + pre-DB coupon validation + existing create smoke |
| Delivery zones | public check plus owner GET/POST/PATCH/DELETE | zone check/create/update/DTOs | 200/201/204 | Public invalid-pincode route test + missing-auth + pre-DB zone validation |
| Scheduled slots | public list plus owner GET/POST/PATCH/DELETE | slot list/create/update/DTOs | 200/201/204 | Public invalid type/date tests + missing-auth + pre-DB slot validation |
| Checkout support | owner inventory GET/POST/PATCH/adjust/ledger and recipes GET/PUT | inventory/ledger/recipe DTOs | 200/201 | Missing-auth proof only; all DB behavior `UNVERIFIED` here |

There is no `DELETE /api/v1/cart` route. `PUT /api/v1/cart` with `items=[]` is the existing replace/clear contract. No new route was added.

## 4. Request/response DTO inventory

Deterministic builders live in `tests/common/m5/fixtures.rs`.

| Family | Request fixtures | Response fixtures |
|---|---|---|
| Catalog | `create_category_request`, `create_product_request`, `create_variant_request`, `create_crust_request`, `create_topping_request` | `category_dto`, `product_dto`, `product_variant_dto`, `public_menu_response`, crust/topping/modifier/image DTOs |
| Cart | `cart_item_input`, `legacy_cart_item_input`, `replace_cart_request`, `validate_cart_request` | `cart_item_view`, `cart_response`, resolved cheese/sauce/standard/half views |
| Pricing | `pricing_quote_request`, `empty_pricing_quote_request` (Q-2 fixture only) | `pricing_quote_response`, `price_breakdown`, `delivery_zone_quote_dto`, `applied_coupon_summary` |
| Coupons | `create_coupon_request` | `available_coupons_response`, customer eligibility/remaining-use fields |
| Delivery | `create_delivery_zone_request`, `create_scheduled_slot_request` | `delivery_zone_check_response`, `available_slots_response`, zone/slot DTOs |
| Checkout | `checkout_request`, fixed `IDEMPOTENCY_KEY` | `checkout_response`, `order_detail_dto`, `order_item_dto`, payment/address snapshots |
| Shared errors | direct `ApiError` construction | `ApiErrorEnvelope` round trips, validation details, generic internal error |

The fixtures pin existing wire names such as `product_id`, `variant_id`, `crust_id`, `topping_ids`, `standard_topping_ids`, `half_and_half_config_id`, `half_and_half_left_topping_ids`, `half_and_half_right_topping_ids`, `subtotal_paise`, `discount_paise`, `delivery_fee_paise`, `idempotent_replay`, and `clear_cart`. They also pin enum wire values (`MEDIUM`, `DELIVERY`, `ASAP`, `COD`, `PLACED`, `COD_PENDING`, `FLAT_PAISE`).

Response fixtures are **serialization fixtures**, not independently calculated price evidence. Live price correctness remains M5-T04/T07 work.

## 5. Route and authorization inventory

| Authorization class | Permission | Routes |
|---|---|---|
| Public | none | `GET /catalog/categories`, `GET /catalog/menu`, `GET /delivery-zones/check`, `GET /slots` |
| Customer cart | `cart:manage` | `GET/PUT /cart`, `POST /cart/validate`, `GET /coupons/available`, `POST /pricing/quote` |
| Customer checkout | `checkout:create` | `POST /checkout` |
| Owner catalog | `owner:catalog_manage` | All owner category/product/variant/crust/topping/image routes in `COMMERCE_ROUTES` |
| Owner coupons | `owner:coupons_manage` | Owner coupon collection and item routes |
| Owner delivery | `owner:zones_slots_manage` | Owner delivery-zone and scheduled-slot routes |
| Owner inventory | `owner:inventory_manage` | Inventory collection/item/adjust/ledger routes |
| Owner recipes | `owner:recipes_manage` | `GET/PUT /api/v1/owner/recipes` |

Ownership rules recorded in the baseline:

- Cart is selected by the authenticated principal's `user_id`; there is one cart per user.
- Quote/checkout `address_id` must belong to the authenticated customer.
- Checkout idempotency is scoped to `(customer_id, Idempotency-Key)`; the key is a header, not a request-body field.
- Owner catalog product/image/variant paths must resolve the referenced product/image/variant; full ownership/existence behavior is live-only.
- Coupon, zone, slot, inventory, and recipe owner mutations require their owner permissions.

The offline route test probes all **44 protected route+method rows** with no `Authorization` header and proves `401 UNAUTHORIZED` through the real router. It does not claim valid-token RBAC verification because session lookup requires PostgreSQL.

## 6. Error envelope and stable error-code inventory

The existing envelope is:

```json
{
  "error": {
    "code": "INVALID_PINCODE",
    "message": "Pincode must be a 6-digit Indian postal code.",
    "details": { "pincode": "12A" }
  },
  "correlation_id": "...",
  "timestamp": "..."
}
```

Tests assert stable code, status, envelope deserialization, non-empty correlation ID, RFC3339 timestamp, and `x-request-id`/correlation consistency when the header is present. `INTERNAL_ERROR` uses the generic message `An unexpected server error occurred.` and empty details; the test checks that the error object does not disclose SQL/PostgreSQL internals.

### 6.1 Shared codes

| Class | Codes |
|---|---|
| Protected auth/RBAC | `UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`, `MISSING_PERMISSION` |
| JSON extractor | `MALFORMED_REQUEST`, `UNSUPPORTED_MEDIA_TYPE` |
| Generic internal | `INTERNAL_ERROR` |

### 6.2 Route-specific codes represented in `COMMERCE_ROUTES`

| Surface | Stable codes recorded from Rust source |
|---|---|
| Catalog/category | `INVALID_CATEGORY_NAME`, `INVALID_SORT_ORDER`, `CATEGORY_EXISTS`, `CATEGORY_NOT_FOUND`, `INVALID_UUID` |
| Catalog/product/variant | `INVALID_PRODUCT_NAME`, `MISSING_VARIANTS`, `INVALID_PRICE`, `DUPLICATE_VARIANT_SIZE`, `CATEGORY_NOT_FOUND`, `PRODUCT_NOT_FOUND`, `VARIANT_NOT_FOUND`, `VARIANT_EXISTS`, `INVALID_UUID` |
| Crust/topping | `INVALID_CRUST_NAME`, `INVALID_TOPPING_NAME`, `INVALID_PRICE`, `CRUST_EXISTS`, `TOPPING_EXISTS`, `CRUST_NOT_FOUND`, `TOPPING_NOT_FOUND` |
| Images | `OBJECT_STORAGE_UNAVAILABLE`, `INVALID_IMAGE_SIGNATURE`, `IMAGE_NOT_UPLOADED`, `IMAGE_NOT_FOUND`, `PRODUCT_NOT_FOUND` |
| Cart/validate | `CART_LIMIT_EXCEEDED`, `INVALID_QUANTITY`, `INVALID_UUID`, `FEATURE_DISABLED`, `HALF_AND_HALF_TOPPING_MISMATCH` (B-20.1 remains open) |
| Quote | `CART_ITEM_UNAVAILABLE` (Q-3 remains open), `ZONE_UNSERVICEABLE`, `ADDRESS_NOT_FOUND`, `FORBIDDEN`, plus shared cart-parse codes |
| Customer coupons | `INVALID_SUBTOTAL` |
| Owner coupons | `INVALID_COUPON_CODE`, `INVALID_DISCOUNT_VALUE`, `INVALID_PERCENT_BPS`, `INVALID_MAX_DISCOUNT`, `INVALID_MIN_ORDER`, `INVALID_MAX_USES`, `INVALID_MAX_USES_PER_USER`, `INVALID_COUPON_WINDOW`, `COUPON_CODE_EXISTS`, `COUPON_NOT_FOUND` |
| Zones | `INVALID_PINCODE`, `INVALID_AREA_NAME`, `INVALID_MIN_ORDER`, `INVALID_DELIVERY_FEE`, `INVALID_ETA`, `DELIVERY_ZONE_EXISTS`, `ZONE_NOT_FOUND` |
| Slots | `INVALID_FULFILLMENT_TYPE`, `INVALID_DATE`, `INVALID_TIME`, `INVALID_SLOT_WINDOW`, `INVALID_SLOT_CAPACITY`, `INVALID_CUTOFF_AT`, `INVALID_CUTOFF_MINUTES`, `SLOT_ALREADY_EXISTS`, `SLOT_NOT_FOUND`, `SLOT_CAPACITY_BELOW_RESERVED`, `SLOT_IN_USE` |
| Checkout | `MISSING_IDEMPOTENCY_KEY`, `INVALID_IDEMPOTENCY_KEY`, `EMPTY_CART`, `STORE_CLOSED`, `CART_ITEM_UNAVAILABLE`, `ZONE_UNSERVICEABLE`, `DELIVERY_MIN_ORDER_NOT_MET`, `ADDRESS_NOT_FOUND`, `FORBIDDEN`, `SCHEDULED_SLOT_REQUIRED`, `UNEXPECTED_SCHEDULED_SLOT`, `SLOT_NOT_FOUND`, `SLOT_UNAVAILABLE`, `SLOT_CUTOFF_PASSED`, `SLOT_FULL`, `ZERO_ORDER_TOTAL`, `IDEMPOTENCY_CONFLICT` |

The inventory is a baseline, not a claim that every listed error has been executed. Codes requiring a database or a successful authenticated request remain `UNVERIFIED` at the HTTP layer until the live M5 suites.

## 7. Deterministic fixture architecture

`tests/common/m5/fixtures.rs` uses explicit constants:

- fixed UUIDs for category, product, variant, crust, toppings, modifiers, cart, customer, address, zone, slot, coupon, order, payment, and image;
- fixed timestamps (`2026-01-02T03:04:05.000Z`), slot date (`2099-01-01`), and cutoff;
- fixed pincode `560001`, coupon code `M5-FLAT-100`, and idempotency key `m5-t08-1-checkout-0001`;
- explicit paise values and quantities;
- a separate `legacy_cart_item_input` for pre-Phase-8/default deserialization;
- left/right half-and-half fixtures use distinct topping IDs, avoiding an invalid overlap in the reusable input fixture.

Properties:

- no production data or credentials;
- no network calls or gateway calls;
- no random values or wall-clock-dependent expected values;
- no shared mutable fixture state;
- each builder returns a fresh owned DTO;
- request and response fixtures can be reused independently by later live tests.

`tests/common/m5/contract.rs` also contains `KNOWN_CONTRACT_GAPS`, so later tests cannot silently lose the unresolved decisions or recorded divergences.

## 8. Test harness architecture

`tests/common/m5/harness.rs` provides:

- `OfflineContractServer`: builds the real `AppState`, `build_router`, `HttpValidationListener`, and Axum server on an ephemeral loopback port;
- a lazy PostgreSQL pool (no connection is opened) and existing `InMemoryCacheStore` instead of Redis;
- request construction by method/path, including deterministic replacement of `{id}` and `{imgId}`;
- `send_empty` for auth-boundary probes;
- `assert_error_response` for status, stable error code, envelope shape, correlation ID, and RFC3339 timestamp;
- `lazy_pool()` and `audit_context()` for service validations that return before their first query;
- server task ownership via `Drop`, which aborts the spawned server.

The harness does not bypass route/middleware/validation behavior. HTTP assertions stop at auth or public-query validation because those are the boundaries reachable without a database. Service-level tests call the same production services and only assert pre-query validation errors; they are not presented as HTTP or integration evidence.

`tests/common/mod.rs` was modified only to export `pub mod m5;`.

## 9. Hermetic scenarios implemented

`rust/crates/pizzora-api/tests/m5_commerce_contracts.rs` adds **17 tests**:

| Test | Evidence |
|---|---|
| `route_inventory_is_unique_and_covers_every_commerce_surface` | 48 unique route+method rows, eight surfaces, required core routes, shared code inventories |
| `known_gap_register_preserves_owner_decisions_and_recorded_divergences` | UD-10, UD-11, B-20.1/.2, Q-1/Q-2/Q-3, OpenAPI gap remain registered |
| `every_protected_commerce_route_rejects_a_missing_bearer_token` | Real router: all 44 protected route+method rows return `401 UNAUTHORIZED` with envelope |
| `public_zone_and_slot_validation_uses_the_real_router_and_error_envelope` | `INVALID_PINCODE`, `INVALID_FULFILLMENT_TYPE`, `INVALID_DATE` through public routes |
| `catalog_dto_fixtures_round_trip_and_keep_modifier_wire_names` | Catalog request/menu/product/modifier JSON and legacy modifier defaults |
| `cart_dto_fixtures_round_trip_and_preserve_the_ud11_baseline` | Cart request/response JSON, legacy cart item, no UD-11 fields added |
| `pricing_dto_fixtures_round_trip_and_preserve_ud10_and_quote_gaps` | Quote request/response/breakdown/coupon/zone, no UD-10 fields, empty-items Q-2 fixture |
| `coupon_dto_fixtures_round_trip_and_keep_eligibility_fields` | Coupon create and available-list eligibility/remaining-use wire fields |
| `delivery_zone_and_slot_dto_fixtures_round_trip` | Zone/slot request and response shapes with fixed time fields |
| `checkout_dto_fixtures_round_trip_and_keep_idempotency_out_of_the_body` | Checkout request/response, order/payment snapshots, header-only idempotency representation |
| `shared_error_envelope_is_stable_and_internal_errors_do_not_disclose_internals` | Envelope round trip, details, correlation, generic internal error |
| `catalog_service_validation_is_hermetic` | `INVALID_PRODUCT_NAME`, `MISSING_VARIANTS`, `INVALID_PRICE`, `DUPLICATE_VARIANT_SIZE` before DB |
| `cart_service_validation_is_hermetic` | `INVALID_QUANTITY` (0 and 26), `INVALID_UUID`, `CART_LIMIT_EXCEEDED` before DB |
| `checkout_service_idempotency_key_validation_is_hermetic` | Missing/blank key and 129-byte key errors before DB |
| `coupon_service_validation_is_hermetic` | `INVALID_COUPON_CODE`, `INVALID_COUPON_WINDOW`, `INVALID_MAX_USES` before DB |
| `zone_and_slot_service_validation_is_hermetic` | Zone pincode/fee/ETA and slot date/window/capacity/cutoff errors before DB |
| `openapi_baseline_covers_only_the_paths_actually_documented_by_rust` | Current documented commerce OpenAPI subset and cart/checkout methods; omissions remain a recorded gap |

No test sleeps, depends on execution order, uses a random fixture, shares mutable state, or requires an external service.

## 10. Known contract gaps

| Gap | Current recorded state | Required follow-up |
|---|---|---|
| Live success/error behavior | Most authenticated success responses and DB errors are source-verified only | Live PostgreSQL M5 suites at exact HEAD |
| OpenAPI completeness | Hand-written OpenAPI omits several owner item routes, CRUD methods, and crust/topping administration | M5-T08.2 documentation contract review; no production OpenAPI change in this task |
| Authenticated RBAC | Missing-token 401 is proven; valid-token role/permission/session behavior is not | Live M5 RBAC matrix |
| Malformed JSON on protected commerce routes | Extractor codes are inventoried; full protected-route malformed-body behavior needs auth/session | Live contract tests |
| Checkout support behavior | Inventory/recipe DTO and permission inventory only; no stock, recipe, reservation, or idempotent adjustment behavior executed | M5-T07 live tests |
| Price calculation correctness | DTO fixtures are not independent pricing evidence | M5-T04/T07 canonical vectors and live totals |
| Concurrent behavior | No cart/coupon/slot/inventory/idempotency race tests were added | Later authorized live tasks |

## 11. UD-10 and UD-11 exclusions

### UD-10 — quote identity

Unchanged and unresolved. No quote ID, quote hash, TTL, generation, session/cart binding, stale rejection, new route, or new status code was implemented. The quote fixture explicitly asserts that fields such as `quote_id`, `quote_hash`, `generation`, `issued_at`, `expires_at`, and `cart_version` are absent from the current response fixture.

### UD-11 — cart versioning

Unchanged and unresolved. No cart version, ETag, `If-Match`, optimistic concurrency, mutation-action response, undo/history, or migration was implemented. The cart fixture explicitly records the current response shape and the absence of `version`, `etag`, `if_match`, `mutation`, and `resulting_item_id`.

## 12. B-20 exclusions

- **B-20.1:** `HALF_AND_HALF_TOPPING_MISMATCH` remains in the current cart/validate error inventory. The exact-config rule was not changed or hidden.
- **B-20.2:** the active-only modifier lookup remains unchanged. The known-gap register records the resulting `*_NOT_IN_PRODUCT` versus `*_UNAVAILABLE` discrepancy.

No B-20 production source was edited.

## 13. Additional quote discrepancy inventory

| ID | Recorded discrepancy | T08.1 handling |
|---|---|---|
| Q-1 | Rust quote resolves the zone but does not reject subtotal below `min_order_paise`; checkout does enforce `DELIVERY_MIN_ORDER_NOT_MET` | Recorded in `KNOWN_CONTRACT_GAPS`; no enforcement added |
| Q-2 | Quote request supports `items=[]` and service has no empty-cart guard; recorded expected behavior is `400 EMPTY_CART` | Empty request is only a serialization fixture; no live outcome claimed |
| Q-3 | Quote/checkout use `CART_ITEM_UNAVAILABLE`; recorded canonical code is `CART_ITEMS_UNAVAILABLE` | Current Rust code recorded; no error semantics changed |

## 14. Exact test commands and results

All commands were run from `rust/` with `RUSTUP_TOOLCHAIN=1.88.0`.

| Command | Actual result |
|---|---|
| `cargo test -p pizzora-api --test m5_commerce_contracts -- --test-threads=1` | **17 passed / 0 failed / 0 ignored** |
| `cargo fmt --all -- --check` | **exit 0** |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**, no warnings/errors |
| `cargo test --workspace` | **128 passed / 0 failed / 47 ignored** across 33 test-result groups |

The workspace count is the historical 111 hermetic passes plus the 17 new M5 tests. The 47 ignored live-PostgreSQL tests remain ignored and were not executed. No live database, Redis instance, Razorpay call, migration, or external service was used.

## 15. Limitations and unverified contracts

- **No live integration verification is claimed.** The 47 ignored live tests were not run.
- Public catalog success responses, authenticated DTO responses, ownership checks, RBAC role checks, coupon eligibility at the database, slot listing, checkout execution, order creation, reservations, and transaction behavior remain `UNVERIFIED` at the HTTP/DB boundary.
- Service-validation tests prove only errors returned before the first database query. They do not prove route success, SQL behavior, or transaction behavior.
- Valid-token authentication cannot be hermetic with the current session-authoritative design; session lookup requires PostgreSQL.
- OpenAPI completeness is not asserted for routes currently absent from the hand-written document; that omission is recorded rather than fixed.
- Fixture response values verify serialization and field names, not price arithmetic or database-derived values.
- No new live ignored test was added, so the ignored-test baseline remains 47.

## 16. Follow-up tasks enabled by this foundation

| Follow-up | What is now reusable | Remaining gate |
|---|---|---|
| M5-T01 catalog/product | Route IDs, DTO builders, auth probes, modifier fixtures, error inventory | Live PostgreSQL authorization; CRUD/visibility/cache/RBAC execution |
| M5-T02 cart operations | Cart request/response builders, validation harness, UD-11 baseline | Live PostgreSQL; UD-11 for version/mutation policy |
| M5-T03 validation/persistence | Legacy/modifier inputs, core validation cases, B-20 register | Live PostgreSQL; separate B-20 reconciliation |
| M5-T04 pricing quote | Quote/breakdown/zone/coupon fixtures, Q-1/Q-2/Q-3 register, UD-10 baseline | Live PostgreSQL; UD-10 for identity/stale policy; separate parity fixes |
| M5-T05 coupons | Coupon create/list fixtures and pre-DB validation cases | Live PostgreSQL for eligibility/limits/reservations/concurrency |
| M5-T06 zones/slots | Zone/slot fixtures and public/pre-DB validation coverage | Live PostgreSQL for serviceability/cutoff/capacity/reservations |
| M5-T07 checkout | Checkout/order/payment/address fixtures and key-validation harness | Live PostgreSQL; no checkout transaction behavior changed here |
| M5-T08.2 exact-SHA matrix | `COMMERCE_ROUTES`, `KNOWN_CONTRACT_GAPS`, offline route proof, test evidence pattern | Live PostgreSQL and completion of T01–T07 |

The next authorized implementation candidates are therefore **M5-T01 and M5-T06 test authoring**, but their live execution still requires the owner's disposable PostgreSQL 18.6 environment. UD-10 and UD-11 remain owner-decision blockers.
