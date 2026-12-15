//! M5-T08.1 hermetic commerce contract baseline.
//!
//! No test in this file connects to PostgreSQL, Redis, Razorpay, or object
//! storage. The HTTP tests exercise the real offline router only up to
//! validation/auth boundaries that run before a database query.

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use common::m5::contract::{
    AuthContract, Surface, COMMERCE_ROUTES, COMMON_JSON_ERROR_CODES, COMMON_PROTECTED_ERROR_CODES,
    KNOWN_CONTRACT_GAPS,
};
use common::m5::fixtures::*;
use common::m5::harness::{assert_error_response, audit_context, lazy_pool, OfflineContractServer};
use common::MockObjectStorageClient;
use pizzora_api::dto::{CartItemInputDto, ProductDto};
use pizzora_api::error::ApiError;
use pizzora_api::openapi::build_openapi_document;
use pizzora_api::services::cart::CartService;
use pizzora_api::services::catalog::CatalogService;
use pizzora_api::services::checkout::CheckoutService;
use pizzora_api::services::slots::ScheduledSlotService;
use pizzora_api::services::zones::DeliveryZoneService;
use pizzora_core::DomainError;
use pizzora_db::{CouponService, DbError, InMemoryCacheStore};
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

fn round_trip<T>(value: &T) -> Value
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_value(value).expect("fixture serializes");
    let decoded: T = serde_json::from_value(json.clone()).expect("fixture deserializes");
    assert_eq!(&decoded, value, "JSON round trip must preserve the DTO");
    json
}

fn api_error_code(error: ApiError) -> String {
    error.code
}

fn db_validation_code(error: DbError) -> String {
    match error {
        DbError::Validation { code, .. } => code.to_owned(),
        DbError::Domain(DomainError::Validation { code, .. }) => code.to_owned(),
        other => panic!("expected a domain validation error, got {other:?}"),
    }
}

#[test]
fn route_inventory_is_unique_and_covers_every_commerce_surface() {
    assert_eq!(
        COMMERCE_ROUTES.len(),
        48,
        "the baseline must keep one row per registered M5 route+method"
    );

    let mut seen = BTreeSet::new();
    for route in COMMERCE_ROUTES {
        assert!(route.id.starts_with("M5-"), "{} has a stable ID", route.id);
        assert!(!route.response_dto.is_empty(), "{} response DTO", route.id);
        assert!(
            !route.success_status.is_empty(),
            "{} success status",
            route.id
        );
        assert!(
            seen.insert((route.method, route.path)),
            "duplicate route contract: {} {}",
            route.method,
            route.path
        );
    }

    for surface in [
        Surface::Catalog,
        Surface::Cart,
        Surface::CartValidation,
        Surface::Pricing,
        Surface::Coupons,
        Surface::Delivery,
        Surface::Checkout,
        Surface::CheckoutSupport,
    ] {
        assert!(
            COMMERCE_ROUTES.iter().any(|route| route.surface == surface),
            "missing commerce surface {}",
            surface.as_str()
        );
    }

    for required in [
        ("GET", "/api/v1/catalog/menu"),
        ("PUT", "/api/v1/cart"),
        ("POST", "/api/v1/cart/validate"),
        ("POST", "/api/v1/pricing/quote"),
        ("POST", "/api/v1/checkout"),
        ("PATCH", "/api/v1/owner/products/{id}"),
        ("DELETE", "/api/v1/owner/coupons/{id}"),
        ("POST", "/api/v1/owner/slots"),
    ] {
        assert!(
            COMMERCE_ROUTES
                .iter()
                .any(|route| (route.method, route.path) == required),
            "missing required route {required:?}"
        );
    }

    assert_eq!(COMMON_PROTECTED_ERROR_CODES.len(), 4);
    assert_eq!(COMMON_JSON_ERROR_CODES.len(), 2);
}

#[test]
fn known_gap_register_preserves_owner_decisions_and_recorded_divergences() {
    let ids: BTreeSet<&str> = KNOWN_CONTRACT_GAPS.iter().map(|gap| gap.id).collect();
    for expected in [
        "UD-10",
        "UD-11",
        "B-20.1",
        "B-20.2",
        "Q-1",
        "Q-2",
        "Q-3",
        "OPENAPI-ITEM-ROUTES",
    ] {
        assert!(ids.contains(expected), "missing known gap {expected}");
    }
    for gap in KNOWN_CONTRACT_GAPS {
        assert!(!gap.current_rust.is_empty());
        assert!(!gap.required_resolution.is_empty());
        if gap.id == "UD-10" {
            assert_eq!(
                gap.owner_gate,
                "RESOLVED — UD-10 OPTION D APPROVED AND IMPLEMENTED"
            );
        }
        if gap.id == "UD-11" {
            assert_eq!(
                gap.owner_gate,
                "RESOLVED — UD-11 OPTION B APPROVED AND IMPLEMENTED"
            );
        }
    }
}

#[tokio::test]
async fn every_protected_commerce_route_rejects_a_missing_bearer_token() {
    let server = OfflineContractServer::spawn().await;
    let mut checked = 0_usize;

    for route in COMMERCE_ROUTES {
        if !matches!(route.auth, AuthContract::Permission(_)) {
            continue;
        }
        let response = server.send_empty(route.method, route.path).await;
        assert_eq!(
            response.status(),
            StatusCode::UNAUTHORIZED,
            "{} {} ({}) must require Bearer auth",
            route.method,
            route.path,
            route.id
        );
        assert_error_response(response, StatusCode::UNAUTHORIZED, "UNAUTHORIZED").await;
        checked += 1;
    }

    assert_eq!(checked, 44, "all non-public M5 routes must be checked");
}

#[tokio::test]
async fn public_zone_and_slot_validation_uses_the_real_router_and_error_envelope() {
    let server = OfflineContractServer::spawn().await;

    let pincode = server
        .send_empty("GET", "/api/v1/delivery-zones/check?pincode=12A")
        .await;
    assert_error_response(pincode, StatusCode::BAD_REQUEST, "INVALID_PINCODE").await;

    let slot_type = server.send_empty("GET", "/api/v1/slots?type=WALKIN").await;
    assert_error_response(
        slot_type,
        StatusCode::BAD_REQUEST,
        "INVALID_FULFILLMENT_TYPE",
    )
    .await;

    let slot_date = server
        .send_empty("GET", "/api/v1/slots?date=2026-02-30")
        .await;
    assert_error_response(slot_date, StatusCode::BAD_REQUEST, "INVALID_DATE").await;
}

#[test]
fn catalog_dto_fixtures_round_trip_and_keep_modifier_wire_names() {
    let category = round_trip(&create_category_request());
    assert_eq!(category["name"], "M5 Contract Category");
    assert_eq!(category["sort_order"], 1);
    assert_eq!(category["is_active"], true);

    let create_product = round_trip(&create_product_request());
    assert_eq!(create_product["category_id"], CATEGORY_ID);
    assert_eq!(create_product["variants"][0]["size_code"], "MEDIUM");
    assert_eq!(create_product["variants"][0]["price_paise"], 30_000);

    let menu = round_trip(&public_menu_response());
    assert_eq!(menu["products"][0]["id"], PRODUCT_ID);
    assert_eq!(menu["products"][0]["variants"][0]["size_code"], "MEDIUM");
    assert_eq!(menu["products"][0]["images"][0]["status"], "ACTIVE");
    assert_eq!(menu["cheeses"][0]["extra_price_paise"], 2_000);
    assert_eq!(menu["sauces"][0]["extra_price_paise"], 1_500);
    assert_eq!(menu["standard_toppings"][0]["is_default"], false);
    assert_eq!(
        menu["half_and_half_configs"][0]["half_and_half_surcharge_paise"],
        4_000
    );

    // Legacy product payloads without Phase 8 arrays retain their defaults.
    let mut legacy = serde_json::to_value(product_dto()).expect("product JSON");
    for field in [
        "cheeses",
        "sauces",
        "standard_toppings",
        "half_and_half_configs",
    ] {
        legacy.as_object_mut().unwrap().remove(field);
    }
    let decoded: ProductDto = serde_json::from_value(legacy).expect("legacy product payload");
    assert!(decoded.cheeses.is_empty());
    assert!(decoded.sauces.is_empty());
    assert!(decoded.standard_toppings.is_empty());
    assert!(decoded.half_and_half_configs.is_empty());
}

#[test]
fn cart_dto_fixtures_round_trip_and_carry_ud11_version_and_signature() {
    let replace = round_trip(&replace_cart_request());
    assert_eq!(replace["items"][0]["product_id"], PRODUCT_ID);
    assert_eq!(replace["items"][0]["quantity"], 2);
    assert_eq!(replace["items"][0]["cheese_id"], CHEESE_ID);
    assert_eq!(
        replace["items"][0]["half_and_half_right_topping_ids"][0],
        RIGHT_TOPPING_ID
    );

    let validate = round_trip(&validate_cart_request());
    assert_eq!(validate["items"][0]["variant_id"], VARIANT_ID);

    let response = round_trip(&cart_response());
    assert_eq!(response["cart_id"], CART_ID);
    assert_eq!(response["subtotal_paise"], 80_000);
    assert_eq!(response["items"][0]["size_code"], "MEDIUM");
    assert_eq!(response["items"][0]["line_total_paise"], 80_000);
    assert_eq!(response["items"][0]["cheese"]["cheese_id"], CHEESE_ID);
    assert_eq!(
        response["items"][0]["half_and_half"]["half_and_half_config_id"],
        HALF_CONFIG_ID
    );

    // UD-11 (Option B, approved 2026-12-15): the cart carries the monotonic
    // version (mirrored as a strong quoted ETag on GET/PUT) and every line
    // carries the canonical modifier-inclusive signature. Precondition and
    // mutation fields live on the replace flow/headers, not this GET DTO.
    assert_eq!(response["version"], 1);
    assert_eq!(response["items"][0]["signature"], "fixture-line-signature");
    for absent in ["etag", "if_match", "mutation", "resulting_item_id"] {
        assert!(
            response.get(absent).is_none(),
            "UD-11 field {absent} belongs to headers/ReplaceCartResponse, not CartResponseDto"
        );
    }

    let legacy: CartItemInputDto = serde_json::from_value(json!({
        "product_id": PRODUCT_ID,
        "variant_id": VARIANT_ID,
        "crust_id": CRUST_ID,
        "quantity": 1
    }))
    .expect("legacy cart item defaults");
    assert!(legacy.topping_ids.is_empty());
    assert!(legacy.standard_topping_ids.is_empty());
    assert!(legacy.half_and_half_left_topping_ids.is_empty());
    assert!(legacy.half_and_half_right_topping_ids.is_empty());
    assert!(legacy.cheese_id.is_none());
    assert!(legacy.sauce_id.is_none());
    assert!(legacy.half_and_half_config_id.is_none());
}

#[test]
fn pricing_dto_fixtures_round_trip_and_carry_ud10_quote_identity() {
    let request = round_trip(&pricing_quote_request());
    assert_eq!(request["fulfillment_type"], "DELIVERY");
    assert_eq!(request["address_id"], ADDRESS_ID);
    assert_eq!(request["pincode"], PINCODE);
    assert_eq!(request["coupon_code"], COUPON_CODE);

    let response = round_trip(&pricing_quote_response());
    assert_eq!(response["breakdown"]["subtotal_paise"], 80_000);
    assert_eq!(response["breakdown"]["discount_paise"], 10_000);
    assert_eq!(response["breakdown"]["delivery_fee_paise"], 4_000);
    assert_eq!(response["breakdown"]["tax_paise"], 3_500);
    assert_eq!(response["breakdown"]["total_paise"], 77_500);
    assert_eq!(response["breakdown"]["modifier_extra_paise"], 8_400);
    assert_eq!(response["applied_coupon"]["code"], COUPON_CODE);
    assert_eq!(response["delivery_zone"]["min_order_paise"], 20_000);

    // UD-10 (Option D, approved 2026-12-14): every 200 quote carries the
    // stateless signed identity; idempotency keys remain a separate header.
    let identity = &response["quote_identity"];
    assert!(
        identity["quote_id"]
            .as_str()
            .is_some_and(|v| v.starts_with("qz1.")),
        "quote_id must be the opaque qz1 token"
    );
    assert_eq!(identity["payload_hash"], "deadbeef");
    assert_eq!(identity["issued_at"], "2026-01-01T00:00:00Z");
    assert_eq!(identity["expires_at"], "2026-01-01T00:15:00Z");

    // Q-2 is recorded, not fixed: the empty request fixture is serializable and
    // its live service outcome is intentionally not asserted by this hermetic task.
    let empty = round_trip(&empty_pricing_quote_request());
    assert_eq!(empty["items"], json!([]));
}

#[test]
fn coupon_dto_fixtures_round_trip_and_keep_eligibility_fields() {
    let request = round_trip(&create_coupon_request());
    assert_eq!(request["code"], COUPON_CODE);
    assert_eq!(request["discount_type"], "FLAT_PAISE");
    assert_eq!(request["discount_value"], 10_000);
    assert_eq!(request["min_order_paise"], 20_000);
    assert_eq!(request["max_uses_per_user"], 1);

    let available = round_trip(&available_coupons_response());
    assert_eq!(available["subtotal_paise"], 80_000);
    assert_eq!(available["coupons"][0]["remaining_global_uses"], 100);
    assert_eq!(available["coupons"][0]["remaining_user_uses"], 1);
    assert_eq!(available["coupons"][0]["is_eligible"], true);
    assert_eq!(available["coupons"][0]["estimated_discount_paise"], 10_000);
}

#[test]
fn delivery_zone_and_slot_dto_fixtures_round_trip() {
    let zone_request = round_trip(&create_delivery_zone_request());
    assert_eq!(zone_request["pincode"], PINCODE);
    assert_eq!(zone_request["min_order_paise"], 20_000);
    assert_eq!(zone_request["delivery_fee_paise"], 4_000);

    let zone = round_trip(&delivery_zone_check_response());
    assert_eq!(zone["is_serviceable"], true);
    assert_eq!(zone["zone"]["estimated_mins"], 30);

    let slot_request = round_trip(&create_scheduled_slot_request());
    assert_eq!(slot_request["slot_date"], FIXED_SLOT_DATE);
    assert_eq!(slot_request["fulfillment_type"], "DELIVERY");
    assert_eq!(slot_request["cutoff_at"], FIXED_CUTOFF);
    assert_eq!(slot_request["max_capacity"], 2);

    let slots = round_trip(&available_slots_response());
    assert_eq!(slots["timezone"], "Asia/Kolkata");
    assert_eq!(slots["slots"][0]["remaining_capacity"], 2);
    assert_eq!(slots["slots"][0]["is_bookable"], true);
}

#[test]
fn checkout_dto_fixtures_round_trip_and_keep_idempotency_out_of_the_body() {
    let request = round_trip(&checkout_request());
    assert_eq!(request["fulfillment_type"], "DELIVERY");
    assert_eq!(request["schedule_type"], "ASAP");
    assert_eq!(request["payment_method"], "COD");
    assert_eq!(request["clear_cart"], true);
    assert!(request.get("idempotency_key").is_none());
    assert!(IDEMPOTENCY_KEY.len() <= 128);

    let response = round_trip(&checkout_response());
    assert_eq!(response["idempotent_replay"], false);
    assert_eq!(response["order"]["status"], "PLACED");
    assert_eq!(response["order"]["total_paise"], 77_500);
    assert_eq!(response["order"]["payment"]["status"], "COD_PENDING");
    assert_eq!(response["order"]["items"][0]["variant_id"], VARIANT_ID);
    assert_eq!(response["order"]["delivery_address"]["pincode"], PINCODE);
}

#[test]
fn shared_error_envelope_is_stable_and_internal_errors_do_not_disclose_internals() {
    let validation = ApiError::validation("INVALID_PINCODE", "Pincode must be a 6-digit code.")
        .with_detail("pincode", "12A")
        .to_envelope("m5-validation-correlation");
    let json = round_trip(&validation);
    assert_eq!(json["error"]["code"], "INVALID_PINCODE");
    assert_eq!(json["error"]["details"]["pincode"], "12A");
    assert_eq!(json["correlation_id"], "m5-validation-correlation");

    let internal = ApiError::internal().to_envelope("m5-internal-correlation");
    let json = round_trip(&internal);
    assert_eq!(json["error"]["code"], "INTERNAL_ERROR");
    assert_eq!(
        json["error"]["message"],
        "An unexpected server error occurred."
    );
    assert!(json["error"]["details"].as_object().unwrap().is_empty());
    let rendered = json["error"].to_string().to_ascii_lowercase();
    for forbidden in ["sqlx", "postgres", "relation", "stack trace"] {
        assert!(
            !rendered.contains(forbidden),
            "internal error disclosure must not contain {forbidden}: {rendered}"
        );
    }
}

#[tokio::test]
async fn catalog_service_validation_is_hermetic() {
    let service = CatalogService::new(
        lazy_pool(),
        Arc::new(InMemoryCacheStore::new()),
        Arc::new(MockObjectStorageClient::new()),
    );

    let mut invalid_name = create_product_request();
    invalid_name.name = "   ".to_owned();
    let error = service
        .create_product(&invalid_name, &audit_context())
        .await
        .expect_err("blank product name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PRODUCT_NAME");

    let mut missing_variants = create_product_request();
    missing_variants.variants.clear();
    let error = service
        .create_product(&missing_variants, &audit_context())
        .await
        .expect_err("empty variants must fail before DB");
    assert_eq!(api_error_code(error), "MISSING_VARIANTS");

    let mut negative_price = create_product_request();
    negative_price.variants[0].price_paise = -1;
    let error = service
        .create_product(&negative_price, &audit_context())
        .await
        .expect_err("negative price must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PRICE");

    let mut duplicate_size = create_product_request();
    duplicate_size.variants.push(create_variant_request());
    let error = service
        .create_product(&duplicate_size, &audit_context())
        .await
        .expect_err("duplicate size must fail before DB");
    assert_eq!(api_error_code(error), "DUPLICATE_VARIANT_SIZE");
}

#[tokio::test]
async fn cart_service_validation_is_hermetic() {
    let service = CartService::new(lazy_pool(), Arc::new(MockObjectStorageClient::new()));
    let customer = uuid::Uuid::parse_str(CUSTOMER_ID).expect("customer UUID");

    for quantity in [0, 26] {
        let mut request = replace_cart_request();
        request.items = vec![legacy_cart_item_input()];
        request.items[0].quantity = quantity;
        let error = service
            .replace_cart(customer, &request, None)
            .await
            .expect_err("quantity outside 1..25 must fail before DB");
        assert_eq!(api_error_code(error), "INVALID_QUANTITY");
    }

    let mut malformed = replace_cart_request();
    malformed.items = vec![legacy_cart_item_input()];
    malformed.items[0].product_id = "not-a-uuid".to_owned();
    let error = service
        .replace_cart(customer, &malformed, None)
        .await
        .expect_err("malformed UUID must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_UUID");

    let request = pizzora_api::dto::ReplaceCartRequest {
        items: vec![legacy_cart_item_input(); 51],
    };
    let error = service
        .replace_cart(customer, &request, None)
        .await
        .expect_err("51 raw lines must fail before DB");
    assert_eq!(api_error_code(error), "CART_LIMIT_EXCEEDED");
}

#[tokio::test]
async fn checkout_service_idempotency_key_validation_is_hermetic() {
    let service = CheckoutService::new(
        lazy_pool(),
        Arc::new(MockObjectStorageClient::new()),
        "ud10-hermetic-signing-secret-min-32-bytes!".into(),
    );
    let customer = uuid::Uuid::parse_str(CUSTOMER_ID).expect("customer UUID");

    for missing in [None, Some("   ")] {
        let error = service
            .checkout(
                customer,
                missing,
                None,
                &checkout_request(),
                &audit_context(),
            )
            .await
            .expect_err("missing idempotency key must fail before DB");
        assert_eq!(api_error_code(error), "MISSING_IDEMPOTENCY_KEY");
    }

    let too_long = "k".repeat(129);
    let error = service
        .checkout(
            customer,
            Some(too_long.as_str()),
            None,
            &checkout_request(),
            &audit_context(),
        )
        .await
        .expect_err("129-byte idempotency key must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_IDEMPOTENCY_KEY");
}

#[tokio::test]
async fn coupon_service_validation_is_hermetic() {
    let service = CouponService::new(lazy_pool());

    let mut invalid_code = create_coupon_request();
    invalid_code.code = "x".to_owned();
    let error = service
        .create_coupon(&invalid_code, &audit_context())
        .await
        .expect_err("short coupon code must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_COUPON_CODE");

    let mut invalid_window = create_coupon_request();
    invalid_window.ends_at = invalid_window.starts_at.clone();
    let error = service
        .create_coupon(&invalid_window, &audit_context())
        .await
        .expect_err("empty coupon window must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_COUPON_WINDOW");

    let mut invalid_uses = create_coupon_request();
    invalid_uses.max_uses = Some(0);
    let error = service
        .create_coupon(&invalid_uses, &audit_context())
        .await
        .expect_err("zero max uses must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_MAX_USES");
}

#[tokio::test]
async fn zone_and_slot_service_validation_is_hermetic() {
    let zones = DeliveryZoneService::new(lazy_pool());

    let mut bad_pincode = create_delivery_zone_request();
    bad_pincode.pincode = "12A".to_owned();
    let error = zones
        .create_zone(&bad_pincode, &audit_context())
        .await
        .expect_err("bad pincode must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PINCODE");

    let mut bad_fee = create_delivery_zone_request();
    bad_fee.delivery_fee_paise = -1;
    let error = zones
        .create_zone(&bad_fee, &audit_context())
        .await
        .expect_err("negative delivery fee must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_DELIVERY_FEE");

    let mut bad_eta = create_delivery_zone_request();
    bad_eta.estimated_mins = 0;
    let error = zones
        .create_zone(&bad_eta, &audit_context())
        .await
        .expect_err("zero ETA must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_ETA");

    let slots = ScheduledSlotService::new(lazy_pool());

    let mut bad_date = create_scheduled_slot_request();
    bad_date.slot_date = "2026-02-30".to_owned();
    let error = slots
        .create_slot(&bad_date, &audit_context())
        .await
        .expect_err("invalid slot date must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_DATE");

    let mut bad_window = create_scheduled_slot_request();
    bad_window.end_time_ist = bad_window.start_time_ist.clone();
    let error = slots
        .create_slot(&bad_window, &audit_context())
        .await
        .expect_err("empty slot window must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_SLOT_WINDOW");

    let mut bad_capacity = create_scheduled_slot_request();
    bad_capacity.max_capacity = 0;
    let error = slots
        .create_slot(&bad_capacity, &audit_context())
        .await
        .expect_err("zero capacity must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_SLOT_CAPACITY");

    let mut bad_cutoff = create_scheduled_slot_request();
    bad_cutoff.cutoff_at = Some("not-a-timestamp".to_owned());
    let error = slots
        .create_slot(&bad_cutoff, &audit_context())
        .await
        .expect_err("malformed cutoff must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_CUTOFF_AT");
}

#[test]
fn openapi_baseline_covers_every_commerce_route() {
    let document = build_openapi_document("https://api.example.invalid");
    let paths = document["paths"].as_object().expect("OpenAPI paths");

    // Owner-approved T08.2 documentation expansion: every one of the 48
    // commerce route contracts must have its exact path and method documented.
    // The earlier documented subset is historical, not a current assertion.
    for route in COMMERCE_ROUTES {
        let path = paths
            .get(route.path)
            .unwrap_or_else(|| panic!("missing OpenAPI path {} for {}", route.path, route.id));
        assert!(
            path.as_object()
                .unwrap_or_else(|| panic!("OpenAPI path {} is not an object", route.path))
                .contains_key(route.method.to_ascii_lowercase().as_str()),
            "OpenAPI {} must document {} for {}",
            route.path,
            route.method,
            route.id
        );
    }

    assert!(paths["/api/v1/cart"]
        .as_object()
        .unwrap()
        .contains_key("get"));
    assert!(paths["/api/v1/cart"]
        .as_object()
        .unwrap()
        .contains_key("put"));
    assert!(paths["/api/v1/checkout"]
        .as_object()
        .unwrap()
        .contains_key("post"));
}
