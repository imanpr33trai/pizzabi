//! M5-T07 live checkout validation and snapshot verification.
//!
//! Each ignored test uses a fresh `pizzora_it_%` PostgreSQL database and the
//! real HTTP router. CHK-02 proves validation/state errors and no order
//! residue; CHK-05 proves COD/Razorpay placement, persisted snapshots, and
//! clear-cart behavior. Payment/cancel/expiry lifecycle remains CHK-06 work.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CheckoutResponse, CreateScheduledSlotRequest,
    CreateToppingRequest, CreateVariantRequest, ReplaceCartRequest, UpdateToppingRequest,
};
use pizzora_core::{DiscountType, FulfillmentType, PaymentMethod, ScheduleType, SizeCode};
use pizzora_db::{new_uuid_v4, AddressDto, CouponDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::{json, Value};
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

const PINCODE: &str = "560001";
const UNSERVICEABLE_PINCODE: &str = "560099";
const CHEESE_ID: &str = "00000000-0000-7000-8500-000000000201";
const SAUCE_ID: &str = "00000000-0000-7000-8500-000000000202";
const STANDARD_ID: &str = "00000000-0000-7000-8500-000000000203";
const REMOVED_STANDARD_ID: &str = "00000000-0000-7000-8500-000000000204";
const HALF_CONFIG_ID: &str = "00000000-0000-7000-8500-000000000205";
const CHEESE_NAME: &str = "CHK05 Cheese";
const SAUCE_NAME: &str = "CHK05 Sauce";
const STANDARD_NAME: &str = "CHK05 Standard";
const REMOVED_STANDARD_NAME: &str = "CHK05 Removed Standard";
const HALF_NAME: &str = "CHK05 Split";

#[derive(Debug, PartialEq, Eq)]
struct PersistedOrder {
    id: Uuid,
    status: String,
    fulfillment_type: String,
    schedule_type: String,
    subtotal_paise: i64,
    discount_paise: i64,
    delivery_fee_paise: i64,
    tax_paise: i64,
    total_paise: i64,
    gst_bps: i32,
    coupon_code: Option<String>,
    address: Option<Value>,
}

#[derive(Debug, PartialEq, Eq)]
struct PersistedOrderItem {
    product_id: Uuid,
    variant_id: Uuid,
    crust_id: Uuid,
    cheese_id: Option<Uuid>,
    sauce_id: Option<Uuid>,
    topping_ids: Value,
    toppings_snapshot: Value,
    standard_topping_ids: Value,
    standard_topping_removed_ids: Value,
    half_and_half_config_id: Option<Uuid>,
    half_and_half_left_topping_ids: Value,
    half_and_half_right_topping_ids: Value,
    modifiers_snapshot: Value,
    unit_price_paise: i64,
    quantity: i32,
    line_total_paise: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct PersistedPayment {
    method: String,
    status: String,
    amount_paise: i64,
    captured_paise: i64,
    refunded_paise: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct PersistedAttempt {
    method: String,
    status: String,
    amount_paise: i64,
    gateway_order_id: Option<String>,
}

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    customer_id: Uuid,
    address_id: String,
}

struct ModifierFixture {
    cheese_id: Uuid,
    sauce_id: Uuid,
    standard_id: Uuid,
    removed_standard_id: Uuid,
    half_config_id: Uuid,
    right_topping_id: Uuid,
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("fixture UUID")
}

async fn create_address(srv: &TestServer, token: &str, pincode: &str) -> AddressDto {
    let response = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(token)
        .json(&UpsertAddressRequest {
            label: "Office".to_owned(),
            line1: "MG Road".to_owned(),
            line2: None,
            landmark: None,
            pincode: pincode.to_owned(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .expect("create address");
    assert_eq!(response.status(), StatusCode::CREATED);
    response.json().await.expect("AddressDto")
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, PINCODE).await;
    let address = create_address(srv, &customer.access_token, PINCODE).await;
    Seed {
        storefront,
        owner_token: owner.access_token,
        customer_token: customer.access_token,
        customer_id,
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

fn checkout_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    payment_method: PaymentMethod,
) -> CheckoutRequest {
    CheckoutRequest {
        items,
        fulfillment_type,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: (fulfillment_type == FulfillmentType::Delivery)
            .then(|| seed.address_id.clone()),
        payment_method,
        coupon_code: None,
        clear_cart: false,
    }
}

async fn put_cart(srv: &TestServer, seed: &Seed, items: &[CartItemInputDto]) {
    let response = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .json(&ReplaceCartRequest {
            items: items.to_vec(),
        })
        .send()
        .await
        .expect("PUT /api/v1/cart");
    let status = response.status();
    let body = response.text().await.expect("cart body");
    assert_eq!(status, StatusCode::OK, "cart body: {body}");
}

async fn checkout_ok(
    srv: &TestServer,
    seed: &Seed,
    request: &CheckoutRequest,
    idempotency_key: &str,
) -> CheckoutResponse {
    let response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", idempotency_key)
        .json(request)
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

async fn expect_error(
    response: reqwest::Response,
    status: StatusCode,
    code: &str,
) -> pizzora_api::error::ApiErrorEnvelope {
    let actual = response.status();
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|error| {
            panic!(
                "expected {status} {code}, got {actual} with body {} ({error})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope:?}");
    assert_eq!(envelope.error.code, code, "unexpected error code");
    envelope
}

fn coupon_request(
    code: &str,
    discount_value: i64,
    min_order_paise: i64,
    starts_at: &str,
    ends_at: &str,
    is_active: bool,
) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type: DiscountType::FlatPaise,
        discount_value,
        max_discount_paise: None,
        min_order_paise,
        max_uses: Some(100),
        max_uses_per_user: 2,
        starts_at: starts_at.to_owned(),
        ends_at: ends_at.to_owned(),
        is_active,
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

async fn add_regular_variant(srv: &TestServer, seed: &Seed) -> String {
    let response = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/variants",
            seed.storefront.product.id
        )))
        .bearer_auth(&seed.owner_token)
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

async fn create_right_topping(srv: &TestServer, seed: &Seed, tag: &str) -> String {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(&seed.owner_token)
        .json(&CreateToppingRequest {
            name: format!("CHK05 Right-{tag}"),
            is_veg: true,
            extra_price_paise: 3_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create right topping");
    let status = response.status();
    let body = response.text().await.expect("topping body");
    assert_eq!(status, StatusCode::CREATED, "topping body: {body}");
    let topping: Value = serde_json::from_str(&body).expect("ToppingDto");
    topping["id"].as_str().expect("topping id").to_owned()
}

async fn deactivate_topping(srv: &TestServer, seed: &Seed) {
    let response = srv
        .client
        .patch(srv.url(&format!(
            "/api/v1/owner/toppings/{}",
            seed.storefront.topping.id
        )))
        .bearer_auth(&seed.owner_token)
        .json(&UpdateToppingRequest {
            is_active: Some(false),
            ..Default::default()
        })
        .send()
        .await
        .expect("deactivate topping");
    assert_eq!(response.status(), StatusCode::OK);
}

async fn create_inactive_slot(srv: &TestServer, seed: &Seed) -> String {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(&seed.owner_token)
        .json(&CreateScheduledSlotRequest {
            slot_date: "2099-01-01".to_owned(),
            fulfillment_type: FulfillmentType::Delivery,
            start_time_ist: "18:00".to_owned(),
            end_time_ist: "18:30".to_owned(),
            cutoff_at: None,
            cutoff_minutes_before_start: Some(30),
            max_capacity: 2,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive slot");
    let status = response.status();
    let body = response.text().await.expect("slot body");
    assert_eq!(status, StatusCode::CREATED, "slot body: {body}");
    let slot: Value = serde_json::from_str(&body).expect("ScheduledSlotDto");
    slot["id"].as_str().expect("slot id").to_owned()
}

async fn seed_modifier_fixture(srv: &TestServer, seed: &Seed, tag: &str) -> ModifierFixture {
    let right_topping_id = uuid(&create_right_topping(srv, seed, tag).await);
    let product_id = uuid(&seed.storefront.product.id);
    let left_topping_id = uuid(&seed.storefront.topping.id);
    sqlx::query(
        "INSERT INTO product_toppings (product_id, topping_id, sort_order) \
         VALUES ($1, $2, 0), ($1, $3, 1)",
    )
    .bind(product_id)
    .bind(left_topping_id)
    .bind(right_topping_id)
    .execute(&srv.pool)
    .await
    .expect("attach modifier toppings");

    let cheese_id = uuid(CHEESE_ID);
    let sauce_id = uuid(SAUCE_ID);
    let standard_id = uuid(STANDARD_ID);
    let removed_standard_id = uuid(REMOVED_STANDARD_ID);
    let half_config_id = uuid(HALF_CONFIG_ID);
    sqlx::query(
        "INSERT INTO cheeses (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, $3, 2000, TRUE, 0)",
    )
    .bind(cheese_id)
    .bind(product_id)
    .bind(CHEESE_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed cheese");
    sqlx::query(
        "INSERT INTO sauces (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, $3, 1500, TRUE, 0)",
    )
    .bind(sauce_id)
    .bind(product_id)
    .bind(SAUCE_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed sauce");
    sqlx::query(
        r#"
        INSERT INTO standard_toppings (
            id, product_id, name, is_veg, extra_price_paise, is_default, is_active, sort_order
        ) VALUES
            ($1, $2, $3, TRUE, 900, FALSE, TRUE, 0),
            ($4, $2, $5, TRUE, 1200, TRUE, TRUE, 1)
        "#,
    )
    .bind(standard_id)
    .bind(product_id)
    .bind(STANDARD_NAME)
    .bind(removed_standard_id)
    .bind(REMOVED_STANDARD_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed standard toppings");
    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs (
            id, product_id, name, left_topping_ids, right_topping_ids,
            half_and_half_surcharge_paise, is_active, sort_order
        ) VALUES ($1, $2, $3, $4::jsonb, $5::jsonb, 4000, TRUE, 0)
        "#,
    )
    .bind(half_config_id)
    .bind(product_id)
    .bind(HALF_NAME)
    .bind(json!([left_topping_id]).to_string())
    .bind(json!([right_topping_id]).to_string())
    .execute(&srv.pool)
    .await
    .expect("seed half config");

    ModifierFixture {
        cheese_id,
        sauce_id,
        standard_id,
        removed_standard_id,
        half_config_id,
        right_topping_id,
    }
}

fn full_modifier_item(seed: &Seed, modifiers: &ModifierFixture, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: seed.storefront.variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        topping_ids: vec![seed.storefront.topping.id.clone()],
        quantity,
        client_unit_price_paise: None,
        cheese_id: Some(CHEESE_ID.to_owned()),
        sauce_id: Some(SAUCE_ID.to_owned()),
        standard_topping_ids: vec![STANDARD_ID.to_owned()],
        half_and_half_config_id: Some(HALF_CONFIG_ID.to_owned()),
        half_and_half_left_topping_ids: vec![seed.storefront.topping.id.clone()],
        half_and_half_right_topping_ids: vec![modifiers.right_topping_id.to_string()],
    }
}

async fn assert_no_checkout_residue(pool: &PgPool, label: &str) {
    for table in [
        "orders",
        "payments",
        "payment_attempts",
        "inventory_reservations",
        // Initial recipe/restock rows exist from storefront seeding; checkout
        // residue is specifically any ledger entry tied to an order.
        "inventory_ledger:WHERE order_id IS NOT NULL",
        "coupon_reservations",
        "coupon_redemptions",
        "scheduled_slot_reservations",
    ] {
        let (table, filter) = table.split_once(':').unwrap_or((table, ""));
        let sql = format!("SELECT count(*)::bigint FROM {table} {filter}");
        let count: i64 = sqlx::query_scalar(&sql)
            .fetch_one(pool)
            .await
            .unwrap_or_else(|error| panic!("{label}: count {table}: {error}"));
        assert_eq!(count, 0, "{label}: {table} must have no residue");
    }
}

async fn cart_item_count(pool: &PgPool, user_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*)::bigint FROM cart_items \
         WHERE cart_id IN (SELECT id FROM carts WHERE user_id = $1)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("cart item count")
}

async fn persisted_order(pool: &PgPool, idempotency_key: &str) -> PersistedOrder {
    let row = sqlx::query(
        r#"
        SELECT id, status, fulfillment_type, schedule_type, subtotal_paise,
               discount_paise, delivery_fee_paise, tax_paise, total_paise,
               gst_bps_snapshot, coupon_code_snapshot, delivery_address_snapshot
        FROM orders
        WHERE idempotency_key = $1
        "#,
    )
    .bind(idempotency_key)
    .fetch_one(pool)
    .await
    .expect("persisted order");
    PersistedOrder {
        id: row.try_get("id").expect("order id"),
        status: row.try_get("status").expect("status"),
        fulfillment_type: row.try_get("fulfillment_type").expect("fulfillment"),
        schedule_type: row.try_get("schedule_type").expect("schedule"),
        subtotal_paise: row.try_get("subtotal_paise").expect("subtotal"),
        discount_paise: row.try_get("discount_paise").expect("discount"),
        delivery_fee_paise: row.try_get("delivery_fee_paise").expect("fee"),
        tax_paise: row.try_get("tax_paise").expect("tax"),
        total_paise: row.try_get("total_paise").expect("total"),
        gst_bps: row.try_get("gst_bps_snapshot").expect("gst"),
        coupon_code: row
            .try_get("coupon_code_snapshot")
            .expect("coupon snapshot"),
        address: row
            .try_get("delivery_address_snapshot")
            .expect("address snapshot"),
    }
}

async fn persisted_order_item(pool: &PgPool, order_id: Uuid) -> PersistedOrderItem {
    let row = sqlx::query(
        r#"
        SELECT product_id, variant_id, crust_id, cheese_id, sauce_id,
               topping_ids, toppings_snapshot, standard_topping_ids,
               standard_topping_removed_ids, half_and_half_config_id,
               half_and_half_left_topping_ids, half_and_half_right_topping_ids,
               modifiers_snapshot, unit_price_paise, quantity, line_total_paise
        FROM order_items
        WHERE order_id = $1
        ORDER BY id
        LIMIT 1
        "#,
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("persisted order item");
    PersistedOrderItem {
        product_id: row.try_get("product_id").expect("product"),
        variant_id: row.try_get("variant_id").expect("variant"),
        crust_id: row.try_get("crust_id").expect("crust"),
        cheese_id: row.try_get("cheese_id").expect("cheese"),
        sauce_id: row.try_get("sauce_id").expect("sauce"),
        topping_ids: row.try_get("topping_ids").expect("topping ids"),
        toppings_snapshot: row.try_get("toppings_snapshot").expect("toppings"),
        standard_topping_ids: row.try_get("standard_topping_ids").expect("standard ids"),
        standard_topping_removed_ids: row
            .try_get("standard_topping_removed_ids")
            .expect("removed standard ids"),
        half_and_half_config_id: row.try_get("half_and_half_config_id").expect("half config"),
        half_and_half_left_topping_ids: row
            .try_get("half_and_half_left_topping_ids")
            .expect("left half"),
        half_and_half_right_topping_ids: row
            .try_get("half_and_half_right_topping_ids")
            .expect("right half"),
        modifiers_snapshot: row
            .try_get("modifiers_snapshot")
            .expect("modifier snapshot"),
        unit_price_paise: row.try_get("unit_price_paise").expect("unit"),
        quantity: row.try_get("quantity").expect("quantity"),
        line_total_paise: row.try_get("line_total_paise").expect("line total"),
    }
}

async fn persisted_payment(pool: &PgPool, order_id: Uuid) -> PersistedPayment {
    let row = sqlx::query(
        "SELECT method, status, amount_paise, captured_paise, refunded_paise \
         FROM payments WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("persisted payment");
    PersistedPayment {
        method: row.try_get("method").expect("method"),
        status: row.try_get("status").expect("status"),
        amount_paise: row.try_get("amount_paise").expect("amount"),
        captured_paise: row.try_get("captured_paise").expect("captured"),
        refunded_paise: row.try_get("refunded_paise").expect("refunded"),
    }
}

async fn persisted_attempt(pool: &PgPool, order_id: Uuid) -> PersistedAttempt {
    let row = sqlx::query(
        r#"
        SELECT pa.method, pa.status, pa.amount_paise, pa.gateway_order_id
        FROM payment_attempts pa
        JOIN payments p ON p.id = pa.payment_id
        WHERE p.order_id = $1
        "#,
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("persisted payment attempt");
    PersistedAttempt {
        method: row.try_get("method").expect("attempt method"),
        status: row.try_get("status").expect("attempt status"),
        amount_paise: row.try_get("amount_paise").expect("attempt amount"),
        gateway_order_id: row.try_get("gateway_order_id").expect("gateway order id"),
    }
}

fn assert_delivery_snapshot(order: &PersistedOrder, seed: &Seed) {
    let address = order
        .address
        .as_ref()
        .expect("delivery address snapshot")
        .as_object()
        .expect("delivery address object");
    assert_eq!(address["address_id"], json!(seed.address_id));
    assert_eq!(address["pincode"], json!(PINCODE));
    assert_eq!(address["label"], json!("Office"));
    assert_eq!(address["line1"], json!("MG Road"));
    assert_eq!(address["city"], json!("Bengaluru"));
}

fn assert_modifier_snapshot(item: &PersistedOrderItem, seed: &Seed, modifiers: &ModifierFixture) {
    assert_eq!(item.product_id, uuid(&seed.storefront.product.id));
    assert_eq!(item.variant_id, uuid(&seed.storefront.variant_id));
    assert_eq!(item.crust_id, uuid(&seed.storefront.crust.id));
    assert_eq!(item.cheese_id, Some(modifiers.cheese_id));
    assert_eq!(item.sauce_id, Some(modifiers.sauce_id));
    assert_eq!(item.topping_ids, json!([seed.storefront.topping.id]));
    assert_eq!(
        item.toppings_snapshot,
        json!([seed.storefront.topping.name])
    );
    assert_eq!(
        item.standard_topping_ids,
        json!([modifiers.standard_id.to_string()])
    );
    assert_eq!(
        item.standard_topping_removed_ids,
        json!([modifiers.removed_standard_id.to_string()])
    );
    assert_eq!(item.half_and_half_config_id, Some(modifiers.half_config_id));
    assert_eq!(
        item.half_and_half_left_topping_ids,
        json!([seed.storefront.topping.id])
    );
    assert_eq!(
        item.half_and_half_right_topping_ids,
        json!([modifiers.right_topping_id.to_string()])
    );

    let snapshot = item.modifiers_snapshot.as_object().expect("snapshot map");
    assert_eq!(snapshot["variant_size"], json!("MEDIUM"));
    assert_eq!(snapshot["crust_name"], json!(seed.storefront.crust.name));
    assert_eq!(snapshot["cheese_name"], json!(CHEESE_NAME));
    assert_eq!(snapshot["sauce_name"], json!(SAUCE_NAME));
    assert_eq!(
        snapshot[&format!("standard_topping:{}", modifiers.standard_id)],
        json!(STANDARD_NAME)
    );
    assert_eq!(
        snapshot[&format!("standard_topping_removed:{}", modifiers.removed_standard_id)],
        json!(REMOVED_STANDARD_NAME)
    );
    assert_eq!(snapshot["half_and_half_config_name"], json!(HALF_NAME));
    assert_eq!(item.unit_price_paise, 47_400);
}

fn assert_payment(payment: &PersistedPayment, method: &str, status: &str, total_paise: i64) {
    assert_eq!(payment.method, method);
    assert_eq!(payment.status, status);
    assert_eq!(payment.amount_paise, total_paise);
    assert_eq!(payment.captured_paise, 0);
    assert_eq!(payment.refunded_paise, 0);
}

fn assert_attempt(attempt: &PersistedAttempt, method: &str, status: &str, total_paise: i64) {
    assert_eq!(attempt.method, method);
    assert_eq!(attempt.status, status);
    assert_eq!(attempt.amount_paise, total_paise);
    assert!(attempt.gateway_order_id.is_none());
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk02_empty_invalid_payment_schedule_store_and_zero_total() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let items = vec![cart_item(&seed, 2, true)];

    let empty_request = checkout_request(
        &seed,
        Vec::new(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let empty_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-empty-{tag}"))
        .json(&empty_request)
        .send()
        .await
        .expect("empty checkout");
    expect_error(empty_response, StatusCode::BAD_REQUEST, "EMPTY_CART").await;
    assert_no_checkout_residue(&srv.pool, "EMPTY_CART").await;

    let mut invalid_payment_body = serde_json::to_value(checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    ))
    .expect("checkout JSON");
    invalid_payment_body["payment_method"] = json!("WIRE");
    let invalid_payment = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-payment-{tag}"))
        .json(&invalid_payment_body)
        .send()
        .await
        .expect("invalid payment checkout");
    expect_error(
        invalid_payment,
        StatusCode::BAD_REQUEST,
        "MALFORMED_REQUEST",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "invalid payment").await;

    let mut asap_with_slot = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    asap_with_slot.scheduled_slot_id = Some(seed.storefront.delivery_slot.id.clone());
    let asap_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-asap-slot-{tag}"))
        .json(&asap_with_slot)
        .send()
        .await
        .expect("ASAP with slot checkout");
    expect_error(
        asap_response,
        StatusCode::BAD_REQUEST,
        "UNEXPECTED_SCHEDULED_SLOT",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "ASAP with slot").await;

    let mut scheduled_without_slot = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    scheduled_without_slot.schedule_type = ScheduleType::Scheduled;
    let missing_slot_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-scheduled-required-{tag}"))
        .json(&scheduled_without_slot)
        .send()
        .await
        .expect("scheduled checkout without slot");
    expect_error(
        missing_slot_response,
        StatusCode::BAD_REQUEST,
        "SCHEDULED_SLOT_REQUIRED",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "SCHEDULED_SLOT_REQUIRED").await;

    sqlx::query("UPDATE restaurant_settings SET is_accepting_orders = FALSE WHERE id = 1")
        .execute(&srv.pool)
        .await
        .expect("pause store");
    let store_closed_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let store_closed = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-closed-{tag}"))
        .json(&store_closed_request)
        .send()
        .await
        .expect("store-closed checkout");
    expect_error(store_closed, StatusCode::CONFLICT, "STORE_CLOSED").await;
    assert_no_checkout_residue(&srv.pool, "STORE_CLOSED").await;
    sqlx::query("UPDATE restaurant_settings SET is_accepting_orders = TRUE WHERE id = 1")
        .execute(&srv.pool)
        .await
        .expect("reopen store");

    let coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &format!("CHK02-ALL-{tag}"),
            80_000,
            0,
            "2020-01-01T00:00:00.000Z",
            "2099-01-01T00:00:00.000Z",
            true,
        ),
    )
    .await;
    let mut zero_total_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Pickup,
        PaymentMethod::Cod,
    );
    zero_total_request.address_id = None;
    zero_total_request.coupon_code = Some(coupon.code.clone());
    let zero_total = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-zero-{tag}"))
        .json(&zero_total_request)
        .send()
        .await
        .expect("zero-total checkout");
    expect_error(
        zero_total,
        StatusCode::UNPROCESSABLE_ENTITY,
        "ZERO_ORDER_TOTAL",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "ZERO_ORDER_TOTAL").await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk02_address_zone_unavailable_and_coupon_errors() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let regular_variant_id = add_regular_variant(&srv, &seed).await;
    let items = vec![cart_item(&seed, 2, true)];

    let request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let mut address_required = request.clone();
    address_required.address_id = None;
    let address_required_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-address-required-{tag}"))
        .json(&address_required)
        .send()
        .await
        .expect("address-required checkout");
    expect_error(
        address_required_response,
        StatusCode::BAD_REQUEST,
        "ADDRESS_REQUIRED",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "ADDRESS_REQUIRED").await;

    let missing_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let missing_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-address-missing-{tag}"))
        .json(&CheckoutRequest {
            address_id: Some(new_uuid_v4().to_string()),
            ..missing_request
        })
        .send()
        .await
        .expect("missing-address checkout");
    expect_error(missing_response, StatusCode::NOT_FOUND, "ADDRESS_NOT_FOUND").await;
    assert_no_checkout_residue(&srv.pool, "ADDRESS_NOT_FOUND").await;

    let (_, _, foreign_customer) = srv
        .register_and_verify_customer(&format!("chk02-foreign-{tag}"))
        .await;
    let foreign_address = create_address(&srv, &foreign_customer.access_token, PINCODE).await;
    let foreign_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let foreign_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-address-foreign-{tag}"))
        .json(&CheckoutRequest {
            address_id: Some(foreign_address.id.clone()),
            ..foreign_request
        })
        .send()
        .await
        .expect("foreign-address checkout");
    expect_error(foreign_response, StatusCode::FORBIDDEN, "FORBIDDEN").await;
    assert_no_checkout_residue(&srv.pool, "foreign address").await;

    let unserviceable_address =
        create_address(&srv, &seed.customer_token, UNSERVICEABLE_PINCODE).await;
    let unserviceable_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let unserviceable_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-zone-{tag}"))
        .json(&CheckoutRequest {
            address_id: Some(unserviceable_address.id.clone()),
            ..unserviceable_request
        })
        .send()
        .await
        .expect("unserviceable checkout");
    let unserviceable_envelope = expect_error(
        unserviceable_response,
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
        Some(UNSERVICEABLE_PINCODE)
    );
    assert_no_checkout_residue(&srv.pool, "ZONE_UNSERVICEABLE").await;

    let mut below_min_item = cart_item(&seed, 1, false);
    below_min_item.variant_id = regular_variant_id.clone();
    let below_min_request = checkout_request(
        &seed,
        vec![below_min_item],
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let below_min_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-min-order-{tag}"))
        .json(&below_min_request)
        .send()
        .await
        .expect("below-minimum checkout");
    let below_min_envelope = expect_error(
        below_min_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_eq!(
        below_min_envelope
            .error
            .details
            .get("min_order_paise")
            .map(String::as_str),
        Some("20000")
    );
    assert_no_checkout_residue(&srv.pool, "DELIVERY_MIN_ORDER_NOT_MET").await;

    deactivate_topping(&srv, &seed).await;
    let unavailable_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let unavailable_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-unavailable-{tag}"))
        .json(&unavailable_request)
        .send()
        .await
        .expect("unavailable checkout");
    let unavailable_envelope = expect_error(
        unavailable_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "CART_ITEMS_UNAVAILABLE",
    )
    .await;
    // Q-3 (D-03): the checkout carries the first unavailable item's first
    // issue message only — the details map stays empty.
    assert_eq!(
        unavailable_envelope.error.message,
        format!("{} is no longer available.", seed.storefront.topping.name)
    );
    assert!(unavailable_envelope.error.details.is_empty());
    assert_no_checkout_residue(&srv.pool, "CART_ITEMS_UNAVAILABLE").await;

    let no_topping_items = vec![cart_item(&seed, 2, false)];
    let missing_coupon = checkout_request(
        &seed,
        no_topping_items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let missing_coupon_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-coupon-missing-{tag}"))
        .json(&CheckoutRequest {
            coupon_code: Some("CHK02-DOES-NOT-EXIST".to_owned()),
            ..missing_coupon
        })
        .send()
        .await
        .expect("missing coupon checkout");
    expect_error(
        missing_coupon_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_NOT_FOUND",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "COUPON_NOT_FOUND").await;

    let inactive_coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &format!("CHK02-OFF-{tag}"),
            10_000,
            0,
            "2020-01-01T00:00:00.000Z",
            "2099-01-01T00:00:00.000Z",
            false,
        ),
    )
    .await;
    let inactive_coupon_request = checkout_request(
        &seed,
        no_topping_items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let inactive_coupon_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-coupon-inactive-{tag}"))
        .json(&CheckoutRequest {
            coupon_code: Some(inactive_coupon.code.clone()),
            ..inactive_coupon_request
        })
        .send()
        .await
        .expect("inactive coupon checkout");
    expect_error(
        inactive_coupon_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_INACTIVE",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "COUPON_INACTIVE").await;

    let expired_coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &format!("CHK02-EXP-{tag}"),
            10_000,
            0,
            "2020-01-01T00:00:00.000Z",
            "2021-01-01T00:00:00.000Z",
            true,
        ),
    )
    .await;
    let expired_coupon_request = checkout_request(
        &seed,
        no_topping_items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let expired_coupon_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-coupon-expired-{tag}"))
        .json(&CheckoutRequest {
            coupon_code: Some(expired_coupon.code.clone()),
            ..expired_coupon_request
        })
        .send()
        .await
        .expect("expired coupon checkout");
    expect_error(
        expired_coupon_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_EXPIRED",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "COUPON_EXPIRED").await;

    let high_min_coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &format!("CHK02-MIN-{tag}"),
            10_000,
            200_000,
            "2020-01-01T00:00:00.000Z",
            "2099-01-01T00:00:00.000Z",
            true,
        ),
    )
    .await;
    let high_min_coupon_request = checkout_request(
        &seed,
        no_topping_items,
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let high_min_coupon_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-coupon-min-{tag}"))
        .json(&CheckoutRequest {
            coupon_code: Some(high_min_coupon.code.clone()),
            ..high_min_coupon_request
        })
        .send()
        .await
        .expect("coupon minimum checkout");
    expect_error(
        high_min_coupon_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "COUPON_MIN_ORDER_NOT_MET").await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk02_schedule_and_slot_errors_leave_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let inactive_slot_id = create_inactive_slot(&srv, &seed).await;
    let items = vec![cart_item(&seed, 2, true)];

    let mut scheduled_without_slot = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    scheduled_without_slot.schedule_type = ScheduleType::Scheduled;
    let missing_slot_required = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-slot-required-{tag}"))
        .json(&scheduled_without_slot)
        .send()
        .await
        .expect("scheduled without slot");
    expect_error(
        missing_slot_required,
        StatusCode::BAD_REQUEST,
        "SCHEDULED_SLOT_REQUIRED",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "SCHEDULED_SLOT_REQUIRED").await;

    let mut scheduled_missing_slot = scheduled_without_slot.clone();
    scheduled_missing_slot.scheduled_slot_id = Some(new_uuid_v4().to_string());
    let missing_slot_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-slot-missing-{tag}"))
        .json(&scheduled_missing_slot)
        .send()
        .await
        .expect("missing slot checkout");
    expect_error(
        missing_slot_response,
        StatusCode::NOT_FOUND,
        "SLOT_NOT_FOUND",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "SLOT_NOT_FOUND").await;

    let mut scheduled_inactive_slot = scheduled_without_slot.clone();
    scheduled_inactive_slot.scheduled_slot_id = Some(inactive_slot_id.clone());
    let inactive_slot_response = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("chk02-slot-inactive-{tag}"))
        .json(&scheduled_inactive_slot)
        .send()
        .await
        .expect("inactive slot checkout");
    expect_error(
        inactive_slot_response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "SLOT_UNAVAILABLE",
    )
    .await;
    assert_no_checkout_residue(&srv.pool, "SLOT_UNAVAILABLE").await;

    let slot_reserved_count: i32 =
        sqlx::query_scalar("SELECT reserved_count FROM scheduled_slots WHERE id = $1")
            .bind(uuid(&inactive_slot_id))
            .fetch_one(&srv.pool)
            .await
            .expect("inactive slot reserved count");
    assert_eq!(slot_reserved_count, 0);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk05_cod_razorpay_snapshots_and_clear_cart() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let modifiers = seed_modifier_fixture(&srv, &seed, tag).await;
    let coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &format!("CHK05-FLAT-{tag}"),
            10_000,
            20_000,
            "2020-01-01T00:00:00.000Z",
            "2099-01-01T00:00:00.000Z",
            true,
        ),
    )
    .await;

    let items = vec![full_modifier_item(&seed, &modifiers, 2)];
    put_cart(&srv, &seed, &items).await;
    let cod_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
    );
    let mut cod_request = cod_request;
    cod_request.coupon_code = Some(coupon.code.clone());
    cod_request.clear_cart = false;
    let cod = checkout_ok(&srv, &seed, &cod_request, &format!("chk05-cod-{tag}")).await;
    assert_eq!(cod.order.status, pizzora_core::OrderStatus::Placed);
    assert_eq!(
        cod.order.payment.status,
        pizzora_core::PaymentStatus::CodPending
    );
    assert_eq!(cod.order.subtotal_paise, 94_800);
    assert_eq!(cod.order.discount_paise, 10_000);
    assert_eq!(cod.order.delivery_fee_paise, 4_000);
    assert_eq!(cod.order.tax_paise, 4_240);
    assert_eq!(cod.order.total_paise, 93_040);
    assert_eq!(
        cod.order.coupon_code_snapshot.as_deref(),
        Some(coupon.code.as_str())
    );
    assert_eq!(cart_item_count(&srv.pool, seed.customer_id).await, 1);

    let cod_order = persisted_order(&srv.pool, &format!("chk05-cod-{tag}")).await;
    assert_eq!(cod_order.status, "PLACED");
    assert_eq!(cod_order.fulfillment_type, "DELIVERY");
    assert_eq!(cod_order.schedule_type, "ASAP");
    assert_eq!(cod_order.subtotal_paise, 94_800);
    assert_eq!(cod_order.discount_paise, 10_000);
    assert_eq!(cod_order.delivery_fee_paise, 4_000);
    assert_eq!(cod_order.tax_paise, 4_240);
    assert_eq!(cod_order.total_paise, 93_040);
    assert_eq!(cod_order.gst_bps, 500);
    assert_eq!(cod_order.coupon_code, Some(coupon.code.clone()));
    assert_delivery_snapshot(&cod_order, &seed);
    let cod_item = persisted_order_item(&srv.pool, cod_order.id).await;
    assert_modifier_snapshot(&cod_item, &seed, &modifiers);
    assert_eq!(cod_item.quantity, 2);
    assert_eq!(cod_item.line_total_paise, 94_800);
    let cod_payment = persisted_payment(&srv.pool, cod_order.id).await;
    assert_payment(&cod_payment, "COD", "COD_PENDING", 93_040);
    let cod_attempt = persisted_attempt(&srv.pool, cod_order.id).await;
    assert_attempt(&cod_attempt, "COD", "AWAITING_CUSTOMER_PAYMENT", 93_040);

    let razorpay_request = checkout_request(
        &seed,
        items.clone(),
        FulfillmentType::Delivery,
        PaymentMethod::Razorpay,
    );
    let mut razorpay_request = razorpay_request;
    razorpay_request.clear_cart = true;
    let razorpay = checkout_ok(
        &srv,
        &seed,
        &razorpay_request,
        &format!("chk05-razorpay-{tag}"),
    )
    .await;
    assert_eq!(
        razorpay.order.status,
        pizzora_core::OrderStatus::PendingPayment
    );
    assert_eq!(
        razorpay.order.payment.status,
        pizzora_core::PaymentStatus::Unpaid
    );
    assert_eq!(razorpay.order.subtotal_paise, 94_800);
    assert_eq!(razorpay.order.discount_paise, 0);
    assert_eq!(razorpay.order.delivery_fee_paise, 4_000);
    assert_eq!(razorpay.order.tax_paise, 4_740);
    assert_eq!(razorpay.order.total_paise, 103_540);
    assert_eq!(cart_item_count(&srv.pool, seed.customer_id).await, 0);

    let razorpay_order = persisted_order(&srv.pool, &format!("chk05-razorpay-{tag}")).await;
    assert_eq!(razorpay_order.status, "PENDING_PAYMENT");
    assert_eq!(razorpay_order.fulfillment_type, "DELIVERY");
    assert_eq!(razorpay_order.schedule_type, "ASAP");
    assert_eq!(razorpay_order.subtotal_paise, 94_800);
    assert_eq!(razorpay_order.discount_paise, 0);
    assert_eq!(razorpay_order.delivery_fee_paise, 4_000);
    assert_eq!(razorpay_order.tax_paise, 4_740);
    assert_eq!(razorpay_order.total_paise, 103_540);
    assert_eq!(razorpay_order.gst_bps, 500);
    assert_eq!(razorpay_order.coupon_code, None);
    assert_delivery_snapshot(&razorpay_order, &seed);
    let razorpay_payment = persisted_payment(&srv.pool, razorpay_order.id).await;
    assert_payment(&razorpay_payment, "RAZORPAY", "UNPAID", 103_540);
    let razorpay_attempt = persisted_attempt(&srv.pool, razorpay_order.id).await;
    assert_attempt(&razorpay_attempt, "RAZORPAY", "INITIATING", 103_540);

    // Clearing the cart must not mutate the already-persisted COD snapshot.
    let cod_order_after_clear = persisted_order(&srv.pool, &format!("chk05-cod-{tag}")).await;
    let cod_item_after_clear = persisted_order_item(&srv.pool, cod_order.id).await;
    assert_eq!(cod_order_after_clear, cod_order);
    assert_eq!(cod_item_after_clear, cod_item);
    let cart_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM carts WHERE user_id = $1")
        .bind(seed.customer_id)
        .fetch_one(&srv.pool)
        .await
        .expect("cart row count after clear");
    assert_eq!(cart_rows, 1);
}
