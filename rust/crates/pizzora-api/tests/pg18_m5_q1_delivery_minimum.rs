//! Q-1 (owner decision D-05, approved M5 plan) focused live verification:
//! delivery-minimum quote parity.
//!
//! The pricing quote now enforces the zone delivery minimum exactly as
//! checkout does: the pre-discount `evaluated.subtotal_paise` is compared
//! against the resolved zone's `min_order_paise` for delivery only, and a
//! below-minimum delivery quote returns the checkout envelope — 422
//! `DELIVERY_MIN_ORDER_NOT_MET` with the checkout message form and the
//! `min_order_paise` detail — so quote and checkout agree for identical
//! inputs. These tests prove the below/exact/above boundaries, the
//! pre-discount basis (a coupon may pull the payable below the minimum),
//! unchanged pickup behavior, unchanged unserviceable-zone behavior, and
//! quote/checkout agreement for identical below-minimum inputs.
//!
//! Runs against a fresh isolated `pizzora_it_%` PostgreSQL database created
//! by `setup_pool()`; serial execution; no external services.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CreateVariantRequest, PricingQuoteRequest,
    PricingQuoteResponse,
};
use pizzora_core::{DiscountType, FulfillmentType, PaymentMethod, ScheduleType, SizeCode};
use pizzora_db::{new_uuid_v4, AddressDto, CouponDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;

const PINCODE: &str = "560001";
const ZONE_MIN_ORDER_PAISE: i64 = 20_000;
const ZONE_DELIVERY_FEE_PAISE: i64 = 4_000;

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    address_id: String,
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, PINCODE).await;
    let address: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&customer.access_token)
        .json(&UpsertAddressRequest {
            label: "Office".to_owned(),
            line1: "MG Road".to_owned(),
            line2: None,
            landmark: None,
            pincode: PINCODE.to_owned(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .expect("create address")
        .json()
        .await
        .expect("AddressDto");
    Seed {
        storefront,
        owner_token: owner.access_token,
        customer_token: customer.access_token,
        address_id: address.id,
    }
}

/// Creates one active product variant with an exact price through the owner
/// API and returns its id. The seeded storefront variant is Medium; Regular
/// and Large stay free for boundary construction.
async fn add_variant(
    srv: &TestServer,
    owner_token: &str,
    product_id: &str,
    size_code: SizeCode,
    price_paise: i64,
) -> String {
    let response = srv
        .client
        .post(srv.url(&format!("/api/v1/owner/products/{product_id}/variants")))
        .bearer_auth(owner_token)
        .json(&CreateVariantRequest {
            size_code,
            price_paise,
            is_active: true,
        })
        .send()
        .await
        .expect("create variant");
    let status = response.status();
    let body = response.text().await.expect("variant body");
    assert_eq!(status, StatusCode::CREATED, "variant body: {body}");
    let variant: serde_json::Value = serde_json::from_str(&body).expect("ProductVariantDto");
    variant["id"].as_str().expect("variant id").to_owned()
}

fn item_with_variant(seed: &Seed, variant_id: &str, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: variant_id.to_owned(),
        crust_id: seed.storefront.crust.id.clone(),
        topping_ids: Vec::new(),
        quantity,
        client_unit_price_paise: None,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    }
}

fn quote_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    coupon_code: Option<String>,
    pincode: Option<String>,
) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items,
        fulfillment_type,
        address_id: (fulfillment_type == FulfillmentType::Delivery)
            .then(|| seed.address_id.clone()),
        pincode,
        coupon_code,
    }
}

fn checkout_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    coupon_code: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items,
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code,
        clear_cart: false,
    }
}

async fn quote(srv: &TestServer, seed: &Seed, request: &PricingQuoteRequest) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(request)
        .send()
        .await
        .expect("pricing quote")
}

async fn quote_ok(
    srv: &TestServer,
    seed: &Seed,
    request: &PricingQuoteRequest,
) -> PricingQuoteResponse {
    let response = quote(srv, seed, request).await;
    let status = response.status();
    let body = response.text().await.expect("quote body");
    assert_eq!(status, StatusCode::OK, "quote body: {body}");
    serde_json::from_str(&body).expect("PricingQuoteResponse")
}

async fn expect_error_envelope(
    response: reqwest::Response,
    status: StatusCode,
    code: &str,
) -> pizzora_api::error::ApiErrorEnvelope {
    let actual = response.status();
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|error| {
            panic!(
                "expected {status} {code} envelope, got {actual} with body {} ({error})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope:?}");
    assert_eq!(envelope.error.code, code, "unexpected error code");
    envelope
}

async fn create_coupon(srv: &TestServer, token: &str, request: &CreateCouponRequest) -> CouponDto {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create coupon");
    let status = response.status();
    let body = response.text().await.expect("coupon body");
    assert_eq!(status, StatusCode::CREATED, "coupon body: {body}");
    serde_json::from_str(&body).expect("CouponDto")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q1_below_minimum_delivery_quote_and_checkout_agree() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // Regular variant at 14_999 + 5_000 crust = 19_999, one paise below the
    // zone minimum of 20_000.
    let below_variant = add_variant(
        &srv,
        &seed.owner_token,
        &seed.storefront.product.id,
        SizeCode::Regular,
        14_999,
    )
    .await;
    let below_item = item_with_variant(&seed, &below_variant, 1);

    let quote_response = quote(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![below_item.clone()],
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    let quote_envelope = expect_error_envelope(
        quote_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_eq!(
        quote_envelope.error.message, "Minimum order amount for delivery to 560001 is Rs 200.",
        "quote mirrors the checkout message form"
    );
    assert_eq!(
        quote_envelope
            .error
            .details
            .get("min_order_paise")
            .map(String::as_str),
        Some("20000"),
        "the zone minimum is carried in the details"
    );

    // Identical inputs through checkout must produce the identical envelope:
    // same status, same code, same message, same details.
    let checkout_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("q1-below-min-{tag}"))
        .json(&checkout_request(&seed, vec![below_item], None))
        .send()
        .await
        .expect("below-min checkout");
    let checkout_envelope = expect_error_envelope(
        checkout_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_eq!(quote_envelope.error.code, checkout_envelope.error.code);
    assert_eq!(
        quote_envelope.error.message,
        checkout_envelope.error.message
    );
    assert_eq!(
        quote_envelope.error.details,
        checkout_envelope.error.details
    );

    // Failed below-minimum requests must not create orders.
    let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&srv.pool)
        .await
        .expect("order count");
    assert_eq!(
        order_count, 0,
        "below-minimum quote/checkout created orders"
    );
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q1_exact_and_above_minimum_boundaries_quote_succeeds() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // ---- Exact boundary: 15_000 + 5_000 crust = 20_000, exactly the zone
    // minimum. The quote succeeds and attaches the zone and the fee.
    let exact_variant = add_variant(
        &srv,
        &seed.owner_token,
        &seed.storefront.product.id,
        SizeCode::Regular,
        15_000,
    )
    .await;
    let exact_quote = quote_ok(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![item_with_variant(&seed, &exact_variant, 1)],
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    let exact_zone = exact_quote
        .delivery_zone
        .as_ref()
        .expect("exact-minimum quote resolves the zone");
    assert_eq!(exact_zone.min_order_paise, ZONE_MIN_ORDER_PAISE);
    assert_eq!(exact_quote.breakdown.subtotal_paise, 20_000);
    assert_eq!(
        exact_quote.breakdown.delivery_fee_paise,
        ZONE_DELIVERY_FEE_PAISE
    );
    // 20_000 * 500 bps = 1_000 tax exactly.
    assert_eq!(exact_quote.breakdown.tax_paise, 1_000);
    assert_eq!(exact_quote.breakdown.total_paise, 25_000);

    // ---- Above boundary: 15_001 + 5_000 crust = 20_001, one paise above the
    // zone minimum. The quote succeeds; 20_001 * 500 bps = 1_000.05 rounds to
    // 1_000.
    let above_variant = add_variant(
        &srv,
        &seed.owner_token,
        &seed.storefront.product.id,
        SizeCode::Large,
        15_001,
    )
    .await;
    let above_quote = quote_ok(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![item_with_variant(&seed, &above_variant, 1)],
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    assert!(above_quote.delivery_zone.is_some());
    assert_eq!(above_quote.breakdown.subtotal_paise, 20_001);
    assert_eq!(
        above_quote.breakdown.delivery_fee_paise,
        ZONE_DELIVERY_FEE_PAISE
    );
    assert_eq!(above_quote.breakdown.tax_paise, 1_000);
    assert_eq!(above_quote.breakdown.total_paise, 25_001);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q1_pre_discount_basis_pickup_and_unserviceable_unchanged() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // ---- Pre-discount basis: the seeded Medium variant totals 35_000
    // (30_000 + 5_000 crust), above the 20_000 minimum. A flat 20_000 coupon
    // pulls the payable to 15_000 — below the minimum — yet the quote must
    // still succeed because the delivery minimum compares the pre-discount
    // subtotal (the same basis checkout uses).
    let coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &CreateCouponRequest {
            code: format!("Q1-PREDIS-{tag}"),
            discount_type: DiscountType::FlatPaise,
            discount_value: 20_000,
            max_discount_paise: None,
            min_order_paise: 0,
            max_uses: Some(5),
            max_uses_per_user: 5,
            starts_at: "2020-01-01T00:00:00.000Z".to_owned(),
            ends_at: "2099-01-01T00:00:00.000Z".to_owned(),
            is_active: true,
        },
    )
    .await;
    let medium_item = item_with_variant(&seed, &seed.storefront.variant_id, 1);
    let predis_quote = quote_ok(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![medium_item],
            FulfillmentType::Delivery,
            Some(coupon.code.clone()),
            None,
        ),
    )
    .await;
    assert_eq!(predis_quote.breakdown.subtotal_paise, 35_000);
    assert_eq!(predis_quote.breakdown.discount_paise, 20_000);
    assert_eq!(
        predis_quote.breakdown.delivery_fee_paise,
        ZONE_DELIVERY_FEE_PAISE
    );
    // Taxable amount after discount is 15_000; 15_000 * 500 bps = 750.
    assert_eq!(predis_quote.breakdown.tax_paise, 750);
    assert_eq!(predis_quote.breakdown.total_paise, 19_750);

    // ---- Pickup unchanged: the same below-minimum subtotal (19_999) quotes
    // successfully for pickup with no zone and no fee.
    let below_variant = add_variant(
        &srv,
        &seed.owner_token,
        &seed.storefront.product.id,
        SizeCode::Regular,
        14_999,
    )
    .await;
    let below_item = item_with_variant(&seed, &below_variant, 1);
    let pickup_quote = quote_ok(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![below_item.clone()],
            FulfillmentType::Pickup,
            None,
            None,
        ),
    )
    .await;
    assert!(pickup_quote.delivery_zone.is_none());
    assert_eq!(pickup_quote.breakdown.subtotal_paise, 19_999);
    assert_eq!(pickup_quote.breakdown.delivery_fee_paise, 0);
    // 19_999 * 500 bps = 999.95, rounded half-up to 1_000.
    assert_eq!(pickup_quote.breakdown.tax_paise, 1_000);
    assert_eq!(pickup_quote.breakdown.total_paise, 20_999);

    // ---- Unserviceable-zone unchanged: a delivery quote for a pincode with
    // no active zone returns 422 ZONE_UNSERVICEABLE with the pincode detail
    // (the zone error precedes any minimum evaluation).
    let unserviceable = quote(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![item_with_variant(&seed, &seed.storefront.variant_id, 1)],
            FulfillmentType::Delivery,
            None,
            Some("560009".to_owned()),
        ),
    )
    .await;
    let unserviceable_envelope = expect_error_envelope(
        unserviceable,
        StatusCode::UNPROCESSABLE_ENTITY,
        "ZONE_UNSERVICEABLE",
    )
    .await;
    assert_eq!(
        unserviceable_envelope
            .error
            .details
            .get("pincode")
            .map(String::as_str),
        Some("560009")
    );

    // The below-minimum item itself stays rejected for delivery (the rule
    // under test), proving the pickup success above is fulfillment-specific
    // and not an accident of the fixture.
    let below_delivery = quote(
        &srv,
        &seed,
        &quote_request(
            &seed,
            vec![below_item],
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    expect_error_envelope(
        below_delivery,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
}
