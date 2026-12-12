//! M5-T04 live quote/checkout consistency verification for QUOTE-03.
//!
//! Every ignored test uses a fresh isolated `pizzora_it_%` PostgreSQL database
//! and the real HTTP router serially. Identical live quote and checkout inputs
//! must share the core-pricing subtotal, discount, fee, tax, and total. The
//! below-minimum test proves Q-1 parity (D-05 approved plan): quote and
//! checkout agree for identical below-minimum inputs, both returning the
//! canonical 422 DELIVERY_MIN_ORDER_NOT_MET envelope. The unavailable test
//! asserts the Q-3 canonical contract (D-03).

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CheckoutResponse, CreateVariantRequest, PricingQuoteRequest,
    PricingQuoteResponse,
};
use pizzora_core::{DiscountType, FulfillmentType, PaymentMethod, ScheduleType, SizeCode};
use pizzora_db::{new_uuid_v4, AddressDto, CouponDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::Value;
use sqlx::Row as _;

const PINCODE: &str = "560001";

#[derive(Debug, PartialEq, Eq)]
struct PersistedOrder {
    subtotal_paise: i64,
    discount_paise: i64,
    delivery_fee_paise: i64,
    tax_paise: i64,
    total_paise: i64,
    gst_bps: i32,
    coupon_code: Option<String>,
    item_count: i64,
    first_unit_price_paise: i64,
    first_line_total_paise: i64,
}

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

fn cart_item(seed: &Seed, quantity: i32, topping: bool) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: seed.storefront.variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        topping_ids: if topping {
            vec![seed.storefront.topping.id.clone()]
        } else {
            Vec::new()
        },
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
    coupon_code: Option<&str>,
) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items,
        fulfillment_type,
        address_id: (fulfillment_type == FulfillmentType::Delivery)
            .then(|| seed.address_id.clone()),
        pincode: None,
        coupon_code: coupon_code.map(str::to_owned),
    }
}

fn checkout_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    coupon_code: Option<&str>,
) -> CheckoutRequest {
    CheckoutRequest {
        items,
        fulfillment_type,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: (fulfillment_type == FulfillmentType::Delivery)
            .then(|| seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code: coupon_code.map(str::to_owned),
        clear_cart: false,
    }
}

async fn quote_ok(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    coupon_code: Option<&str>,
) -> PricingQuoteResponse {
    let response = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(seed, items, fulfillment_type, coupon_code))
        .send()
        .await
        .expect("pricing quote request");
    let status = response.status();
    let body = response.text().await.expect("pricing quote body");
    assert_eq!(status, StatusCode::OK, "pricing quote body: {body}");
    serde_json::from_str(&body).expect("PricingQuoteResponse")
}

async fn checkout_ok(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    coupon_code: Option<&str>,
    idempotency_key: &str,
) -> CheckoutResponse {
    let response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", idempotency_key)
        .json(&checkout_request(
            seed,
            items,
            fulfillment_type,
            coupon_code,
        ))
        .send()
        .await
        .expect("checkout request");
    let status = response.status();
    let body = response.text().await.expect("checkout body");
    assert_eq!(status, StatusCode::CREATED, "checkout body: {body}");
    let checkout: CheckoutResponse = serde_json::from_str(&body).expect("CheckoutResponse");
    assert!(!checkout.idempotent_replay);
    checkout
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

async fn coupon_request(
    code: &str,
    discount_value: i64,
    min_order_paise: i64,
) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type: DiscountType::FlatPaise,
        discount_value,
        max_discount_paise: None,
        min_order_paise,
        max_uses: Some(100),
        max_uses_per_user: 1,
        starts_at: "2020-01-01T00:00:00.000Z".to_owned(),
        ends_at: "2099-01-01T00:00:00.000Z".to_owned(),
        is_active: true,
    }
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

async fn add_regular_variant(srv: &TestServer, owner_token: &str, product_id: &str) -> String {
    let response = srv
        .client
        .post(srv.url(&format!("/api/v1/owner/products/{product_id}/variants")))
        .bearer_auth(owner_token)
        .json(&CreateVariantRequest {
            size_code: SizeCode::Regular,
            price_paise: 5_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create regular variant");
    let status = response.status();
    let body = response.text().await.expect("variant body");
    assert_eq!(status, StatusCode::CREATED, "variant body: {body}");
    let variant: Value = serde_json::from_str(&body).expect("ProductVariantDto");
    variant["id"].as_str().expect("variant id").to_owned()
}

async fn persisted_order(pool: &sqlx::PgPool, idempotency_key: &str) -> PersistedOrder {
    let row = sqlx::query(
        r#"
        SELECT o.subtotal_paise, o.discount_paise, o.delivery_fee_paise,
               o.tax_paise, o.total_paise, o.gst_bps_snapshot,
               o.coupon_code_snapshot,
               (SELECT count(*) FROM order_items oi WHERE oi.order_id = o.id) AS item_count,
               (SELECT oi.unit_price_paise FROM order_items oi WHERE oi.order_id = o.id
                ORDER BY oi.id ASC LIMIT 1) AS first_unit_price_paise,
               (SELECT oi.line_total_paise FROM order_items oi WHERE oi.order_id = o.id
                ORDER BY oi.id ASC LIMIT 1) AS first_line_total_paise
        FROM orders o
        WHERE o.idempotency_key = $1
        "#,
    )
    .bind(idempotency_key)
    .fetch_one(pool)
    .await
    .expect("persisted order");
    PersistedOrder {
        subtotal_paise: row.try_get("subtotal_paise").expect("subtotal"),
        discount_paise: row.try_get("discount_paise").expect("discount"),
        delivery_fee_paise: row.try_get("delivery_fee_paise").expect("delivery fee"),
        tax_paise: row.try_get("tax_paise").expect("tax"),
        total_paise: row.try_get("total_paise").expect("total"),
        gst_bps: row.try_get("gst_bps_snapshot").expect("gst bps"),
        coupon_code: row
            .try_get("coupon_code_snapshot")
            .expect("coupon snapshot"),
        item_count: row.try_get("item_count").expect("item count"),
        first_unit_price_paise: row.try_get("first_unit_price_paise").expect("unit price"),
        first_line_total_paise: row.try_get("first_line_total_paise").expect("line total"),
    }
}

fn assert_matching_totals(quote: &PricingQuoteResponse, checkout: &CheckoutResponse) {
    let breakdown = &quote.breakdown;
    let order = &checkout.order;
    assert_eq!(breakdown.subtotal_paise, order.subtotal_paise);
    assert_eq!(breakdown.discount_paise, order.discount_paise);
    assert_eq!(breakdown.delivery_fee_paise, order.delivery_fee_paise);
    assert_eq!(breakdown.tax_paise, order.tax_paise);
    assert_eq!(breakdown.total_paise, order.total_paise);
    assert_eq!(breakdown.gst_bps, order.gst_bps_snapshot);
    assert_eq!(breakdown.cgst_paise + breakdown.sgst_paise, order.tax_paise);

    assert_eq!(quote.items.len(), order.items.len());
    let quote_item = &quote.items[0];
    let order_item = &order.items[0];
    assert_eq!(quote_item.product_id, order_item.product_id);
    assert_eq!(
        Some(quote_item.variant_id.as_str()),
        order_item.variant_id.as_deref()
    );
    assert_eq!(
        Some(quote_item.crust_id.as_str()),
        order_item.crust_id.as_deref()
    );
    assert_eq!(quote_item.quantity, order_item.quantity);
    assert_eq!(quote_item.unit_price_paise, order_item.unit_price_paise);
    assert_eq!(quote_item.line_total_paise, order_item.line_total_paise);
}

fn assert_persisted_order(
    persisted: &PersistedOrder,
    quote: &PricingQuoteResponse,
    expected_coupon_code: Option<&str>,
) {
    let breakdown = &quote.breakdown;
    assert_eq!(persisted.subtotal_paise, breakdown.subtotal_paise);
    assert_eq!(persisted.discount_paise, breakdown.discount_paise);
    assert_eq!(persisted.delivery_fee_paise, breakdown.delivery_fee_paise);
    assert_eq!(persisted.tax_paise, breakdown.tax_paise);
    assert_eq!(persisted.total_paise, breakdown.total_paise);
    assert_eq!(persisted.gst_bps, breakdown.gst_bps);
    assert_eq!(
        persisted.coupon_code,
        expected_coupon_code.map(str::to_owned)
    );
    assert_eq!(persisted.item_count, 1);
    assert_eq!(
        persisted.first_unit_price_paise,
        quote.items[0].unit_price_paise
    );
    assert_eq!(
        persisted.first_line_total_paise,
        quote.items[0].line_total_paise
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_quote03_delivery_and_pickup_without_coupon_match_checkout() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // Delivery: 2 * (30000 variant + 5000 crust + 5000 topping) = 80000;
    // 5% tax is 4000; fee is 4000; total is 88000.
    let delivery_items = vec![cart_item(&seed, 2, true)];
    let delivery_quote = quote_ok(
        &srv,
        &seed,
        delivery_items.clone(),
        FulfillmentType::Delivery,
        None,
    )
    .await;
    assert_eq!(delivery_quote.fulfillment_type, FulfillmentType::Delivery);
    let delivery_zone = delivery_quote
        .delivery_zone
        .as_ref()
        .expect("delivery quote resolves the address zone");
    assert_eq!(delivery_zone.pincode, PINCODE);
    assert_eq!(delivery_zone.min_order_paise, 20_000);
    assert_eq!(delivery_zone.delivery_fee_paise, 4_000);
    assert_eq!(delivery_quote.breakdown.subtotal_paise, 80_000);
    assert_eq!(delivery_quote.breakdown.discount_paise, 0);
    assert_eq!(delivery_quote.breakdown.delivery_fee_paise, 4_000);
    assert_eq!(delivery_quote.breakdown.tax_paise, 4_000);
    assert_eq!(delivery_quote.breakdown.total_paise, 88_000);
    assert!(delivery_quote.applied_coupon.is_none());

    let delivery_checkout = checkout_ok(
        &srv,
        &seed,
        delivery_items.clone(),
        FulfillmentType::Delivery,
        None,
        &format!("q03-delivery-{tag}"),
    )
    .await;
    assert_eq!(
        delivery_checkout.order.fulfillment_type,
        FulfillmentType::Delivery
    );
    assert_matching_totals(&delivery_quote, &delivery_checkout);
    let persisted = persisted_order(&srv.pool, &format!("q03-delivery-{tag}")).await;
    assert_persisted_order(&persisted, &delivery_quote, None);

    // Pickup uses the same product/configuration family but quantity 1:
    // subtotal 40000, no delivery fee, 5% tax 2000, total 42000.
    let pickup_items = vec![cart_item(&seed, 1, true)];
    let pickup_quote = quote_ok(
        &srv,
        &seed,
        pickup_items.clone(),
        FulfillmentType::Pickup,
        None,
    )
    .await;
    assert_eq!(pickup_quote.fulfillment_type, FulfillmentType::Pickup);
    assert!(pickup_quote.delivery_zone.is_none());
    assert_eq!(pickup_quote.breakdown.subtotal_paise, 40_000);
    assert_eq!(pickup_quote.breakdown.discount_paise, 0);
    assert_eq!(pickup_quote.breakdown.delivery_fee_paise, 0);
    assert_eq!(pickup_quote.breakdown.tax_paise, 2_000);
    assert_eq!(pickup_quote.breakdown.total_paise, 42_000);

    let pickup_checkout = checkout_ok(
        &srv,
        &seed,
        pickup_items.clone(),
        FulfillmentType::Pickup,
        None,
        &format!("q03-pickup-{tag}"),
    )
    .await;
    assert_eq!(
        pickup_checkout.order.fulfillment_type,
        FulfillmentType::Pickup
    );
    assert!(pickup_checkout.order.delivery_address.is_none());
    assert_matching_totals(&pickup_quote, &pickup_checkout);
    let persisted = persisted_order(&srv.pool, &format!("q03-pickup-{tag}")).await;
    assert_persisted_order(&persisted, &pickup_quote, None);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_quote03_flat_coupon_delivery_matches_checkout_and_db() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(&format!("Q03-FLAT-{tag}"), 10_000, 20_000).await,
    )
    .await;

    // 80000 subtotal - 10000 coupon = 70000 taxable; 5% tax is 3500;
    // fee 4000; total is 77500.
    let items = vec![cart_item(&seed, 2, true)];
    let quote = quote_ok(
        &srv,
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        Some(&coupon.code),
    )
    .await;
    let applied = quote
        .applied_coupon
        .as_ref()
        .expect("coupon is applied to quote");
    assert_eq!(applied.code, coupon.code);
    assert_eq!(applied.discount_paise, 10_000);
    assert_eq!(quote.breakdown.subtotal_paise, 80_000);
    assert_eq!(quote.breakdown.discount_paise, 10_000);
    assert_eq!(quote.breakdown.taxable_amount_paise, 70_000);
    assert_eq!(quote.breakdown.delivery_fee_paise, 4_000);
    assert_eq!(quote.breakdown.tax_paise, 3_500);
    assert_eq!(quote.breakdown.cgst_paise, 1_750);
    assert_eq!(quote.breakdown.sgst_paise, 1_750);
    assert_eq!(quote.breakdown.total_paise, 77_500);

    let checkout = checkout_ok(
        &srv,
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        Some(&coupon.code),
        &format!("q03-coupon-{tag}"),
    )
    .await;
    assert_eq!(
        checkout.order.coupon_code_snapshot.as_deref(),
        Some(coupon.code.as_str())
    );
    assert_matching_totals(&quote, &checkout);
    let persisted = persisted_order(&srv.pool, &format!("q03-coupon-{tag}")).await;
    assert_persisted_order(&persisted, &quote, Some(&coupon.code));

    let usage_count: i32 = sqlx::query_scalar("SELECT usage_count FROM coupons WHERE code = $1")
        .bind(&coupon.code)
        .fetch_one(&srv.pool)
        .await
        .expect("coupon usage_count");
    assert_eq!(usage_count, 1);
    let redemption_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM coupon_redemptions \
         WHERE coupon_id = (SELECT id FROM coupons WHERE code = $1)",
    )
    .bind(&coupon.code)
    .fetch_one(&srv.pool)
    .await
    .expect("coupon redemption rows");
    assert_eq!(redemption_count, 1);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_quote03_below_min_parity_and_unavailable_contract() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let regular_variant_id =
        add_regular_variant(&srv, &seed.owner_token, &seed.storefront.product.id).await;

    let mut below_min_item = cart_item(&seed, 1, false);
    below_min_item.variant_id = regular_variant_id.clone();
    // 5000 variant + 5000 crust = 10000, below the zone minimum of 20000.
    // Q-1 (D-05 approved plan): quote and checkout agree for identical
    // below-minimum inputs — both return 422 DELIVERY_MIN_ORDER_NOT_MET with
    // the same message form and the same `min_order_paise` detail.
    let below_min_quote = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(
            &seed,
            vec![below_min_item.clone()],
            FulfillmentType::Delivery,
            None,
        ))
        .send()
        .await
        .expect("below-min quote");
    let quote_envelope = expect_error_envelope(
        below_min_quote,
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
        Some("20000")
    );

    let below_min_checkout = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("q03-below-min-{tag}"))
        .json(&checkout_request(
            &seed,
            vec![below_min_item.clone()],
            FulfillmentType::Delivery,
            None,
        ))
        .send()
        .await
        .expect("below-min checkout");
    let envelope = expect_error_envelope(
        below_min_checkout,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_eq!(
        envelope
            .error
            .details
            .get("min_order_paise")
            .map(String::as_str),
        Some("20000")
    );
    // Quote/checkout agreement for identical below-minimum inputs: same code,
    // same message, same details.
    assert_eq!(quote_envelope.error.code, envelope.error.code);
    assert_eq!(quote_envelope.error.message, envelope.error.message);
    assert_eq!(quote_envelope.error.details, envelope.error.details);

    // Deactivating the base topping makes the otherwise valid low-value item
    // unavailable. Both stateless quote and checkout return the canonical
    // plural code (Q-3, D-03): the quote with first-issue message and
    // issue_code/product_id details, checkout with the message only.
    let deactivate = srv
        .client
        .patch(srv.url(&format!(
            "/api/v1/owner/toppings/{}",
            seed.storefront.topping.id
        )))
        .bearer_auth(&seed.owner_token)
        .json(&pizzora_api::dto::UpdateToppingRequest {
            is_active: Some(false),
            ..Default::default()
        })
        .send()
        .await
        .expect("deactivate topping");
    assert_eq!(deactivate.status(), StatusCode::OK);

    let mut unavailable_item = below_min_item.clone();
    unavailable_item.topping_ids = vec![seed.storefront.topping.id.clone()];
    let unavailable_quote = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(
            &seed,
            vec![unavailable_item.clone()],
            FulfillmentType::Delivery,
            None,
        ))
        .send()
        .await
        .expect("unavailable quote");
    // Q-3 (D-03): plural canonical code; the quote carries the first
    // unavailable item's first issue message plus issue_code/product_id
    // details.
    let quote_envelope = expect_error_envelope(
        unavailable_quote,
        StatusCode::UNPROCESSABLE_ENTITY,
        "CART_ITEMS_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        quote_envelope.error.message,
        format!("{} is no longer available.", seed.storefront.topping.name),
        "first issue message names the unavailable topping"
    );
    assert_eq!(
        quote_envelope
            .error
            .details
            .get("issue_code")
            .map(String::as_str),
        Some("TOPPING_UNAVAILABLE"),
        "issue_code detail carries the canonical issue wire name"
    );
    assert_eq!(
        quote_envelope
            .error
            .details
            .get("product_id")
            .map(String::as_str),
        Some(seed.storefront.product.id.as_str()),
        "product_id detail carries the unavailable item's product"
    );

    let unavailable_checkout = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("q03-unavailable-{tag}"))
        .json(&checkout_request(
            &seed,
            vec![unavailable_item.clone()],
            FulfillmentType::Delivery,
            None,
        ))
        .send()
        .await
        .expect("unavailable checkout");
    // Q-3 (D-03): checkout carries the first issue message only — the details
    // map stays empty (no invented fields).
    let checkout_envelope = expect_error_envelope(
        unavailable_checkout,
        StatusCode::UNPROCESSABLE_ENTITY,
        "CART_ITEMS_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        checkout_envelope.error.message,
        format!("{} is no longer available.", seed.storefront.topping.name)
    );
    assert!(checkout_envelope.error.details.is_empty());

    let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&srv.pool)
        .await
        .expect("order count");
    assert_eq!(
        order_count, 0,
        "Q-1 and Q-3 failed requests must not create orders"
    );
}
