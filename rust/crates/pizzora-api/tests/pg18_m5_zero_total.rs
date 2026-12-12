//! D-01 / T07-ZERO-TOTAL Option A live contract verification.
//!
//! Every ignored test uses a fresh disposable `pizzora_it_%` database and the
//! real HTTP router. Razorpay activity is restricted to the in-memory gateway;
//! no external payment provider is called. The approved guard is final payable
//! total `(subtotal - discount) + delivery fee + tax > 0`.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CheckoutResponse, PricingQuoteRequest, PricingQuoteResponse,
};
use pizzora_core::{DiscountType, FulfillmentType, OrderStatus, PaymentMethod, ScheduleType};
use pizzora_db::{
    new_uuid_v4, AddressDto, AuditContext, CouponDto, CreateCouponRequest, UpsertAddressRequest,
};
use pizzora_payments::PaymentError;
use reqwest::StatusCode;
use serde_json::json;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

const PINCODE: &str = "560001";
const SUBTOTAL: i64 = 40_000;
const FULL_DISCOUNT: i64 = 40_000;
const DELIVERY_FEE: i64 = 4_000;

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_id: Uuid,
    customer_token: String,
    address_id: String,
}

#[derive(Debug, PartialEq, Eq)]
struct OrderMoney {
    status: String,
    subtotal_paise: i64,
    discount_paise: i64,
    delivery_fee_paise: i64,
    tax_paise: i64,
    total_paise: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct PaymentSnapshot {
    id: Uuid,
    status: String,
    amount_paise: i64,
    captured_paise: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct AttemptSnapshot {
    status: String,
    amount_paise: i64,
    gateway_order_id: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct InventoryReservation {
    ingredient_id: Uuid,
    status: String,
    quantity: i64,
}

#[derive(Debug, PartialEq, Eq)]
struct InventoryRow {
    on_hand_qty: i64,
    reserved_qty: i64,
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("fixture UUID")
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, PINCODE).await;
    let address_response = srv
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
        .expect("create address");
    assert_eq!(address_response.status(), StatusCode::CREATED);
    let address: AddressDto = address_response.json().await.expect("AddressDto");
    Seed {
        storefront,
        owner_token: owner.access_token,
        customer_id,
        customer_token: customer.access_token,
        address_id: address.id,
    }
}

fn cart_item(seed: &Seed, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: seed.storefront.variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        topping_ids: vec![seed.storefront.topping.id.clone()],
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
    quantity: i32,
    fulfillment_type: FulfillmentType,
    payment_method: PaymentMethod,
    coupon_code: Option<&str>,
    scheduled_slot_id: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![cart_item(seed, quantity)],
        fulfillment_type,
        schedule_type: if scheduled_slot_id.is_some() {
            ScheduleType::Scheduled
        } else {
            ScheduleType::Asap
        },
        scheduled_slot_id,
        address_id: (fulfillment_type == FulfillmentType::Delivery)
            .then(|| seed.address_id.clone()),
        payment_method,
        coupon_code: coupon_code.map(str::to_owned),
        clear_cart: false,
    }
}

fn quote_request(seed: &Seed, coupon_code: Option<&str>) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items: vec![cart_item(seed, 1)],
        fulfillment_type: FulfillmentType::Delivery,
        address_id: Some(seed.address_id.clone()),
        pincode: None,
        coupon_code: coupon_code.map(str::to_owned),
    }
}

async fn create_flat_coupon(srv: &TestServer, seed: &Seed, code: &str, amount: i64) -> CouponDto {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(&seed.owner_token)
        .json(&CreateCouponRequest {
            code: code.to_owned(),
            discount_type: DiscountType::FlatPaise,
            discount_value: amount,
            max_discount_paise: None,
            min_order_paise: 0,
            max_uses: Some(100),
            max_uses_per_user: 20,
            starts_at: "2020-01-01T00:00:00.000Z".to_owned(),
            ends_at: "2099-01-01T00:00:00.000Z".to_owned(),
            is_active: true,
        })
        .send()
        .await
        .expect("create coupon");
    let status = response.status();
    let body = response.text().await.expect("coupon body");
    assert_eq!(status, StatusCode::CREATED, "coupon body: {body}");
    serde_json::from_str(&body).expect("CouponDto")
}

async fn checkout_send(
    srv: &TestServer,
    seed: &Seed,
    request: &CheckoutRequest,
    key: &str,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", key)
        .json(request)
        .send()
        .await
        .expect("checkout request")
}

async fn checkout_created(
    srv: &TestServer,
    seed: &Seed,
    request: &CheckoutRequest,
    key: &str,
) -> CheckoutResponse {
    let response = checkout_send(srv, seed, request, key).await;
    let status = response.status();
    let body = response.text().await.expect("checkout body");
    assert_eq!(status, StatusCode::CREATED, "checkout body: {body}");
    let checkout: CheckoutResponse = serde_json::from_str(&body).expect("CheckoutResponse");
    assert!(!checkout.idempotent_replay);
    checkout
}

async fn checkout_replay(
    srv: &TestServer,
    seed: &Seed,
    request: &CheckoutRequest,
    key: &str,
    expected_order_id: &str,
) -> CheckoutResponse {
    let response = checkout_send(srv, seed, request, key).await;
    let status = response.status();
    let body = response.text().await.expect("replay body");
    assert_eq!(status, StatusCode::OK, "replay body: {body}");
    let replay: CheckoutResponse = serde_json::from_str(&body).expect("replay CheckoutResponse");
    assert!(replay.idempotent_replay);
    assert_eq!(replay.order.id, expected_order_id);
    replay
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

async fn cancel_order(srv: &TestServer, seed: &Seed, order_id: &str) {
    let response = srv
        .client
        .post(srv.url(&format!("/api/v1/orders/{order_id}/cancel")))
        .bearer_auth(&seed.customer_token)
        .json(&json!({ "reason": "D-01 fee-only lifecycle cancellation" }))
        .send()
        .await
        .expect("cancel order");
    assert_eq!(response.status(), StatusCode::OK);
}

async fn order_money(pool: &PgPool, order_id: Uuid) -> OrderMoney {
    let row = sqlx::query(
        "SELECT status, subtotal_paise, discount_paise, delivery_fee_paise, \
                tax_paise, total_paise FROM orders WHERE id = $1",
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("order money");
    OrderMoney {
        status: row.try_get("status").expect("order status"),
        subtotal_paise: row.try_get("subtotal_paise").expect("subtotal"),
        discount_paise: row.try_get("discount_paise").expect("discount"),
        delivery_fee_paise: row.try_get("delivery_fee_paise").expect("fee"),
        tax_paise: row.try_get("tax_paise").expect("tax"),
        total_paise: row.try_get("total_paise").expect("total"),
    }
}

async fn payment_snapshot(pool: &PgPool, order_id: Uuid) -> PaymentSnapshot {
    let row = sqlx::query(
        "SELECT id, status, amount_paise, captured_paise FROM payments WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("payment");
    PaymentSnapshot {
        id: row.try_get("id").expect("payment id"),
        status: row.try_get("status").expect("payment status"),
        amount_paise: row.try_get("amount_paise").expect("payment amount"),
        captured_paise: row.try_get("captured_paise").expect("captured amount"),
    }
}

async fn attempt_snapshot(pool: &PgPool, order_id: Uuid) -> AttemptSnapshot {
    let row = sqlx::query(
        "SELECT pa.status, pa.amount_paise, pa.gateway_order_id \
         FROM payment_attempts pa JOIN payments p ON p.id = pa.payment_id \
         WHERE p.order_id = $1 ORDER BY pa.attempt_number DESC LIMIT 1",
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("payment attempt");
    AttemptSnapshot {
        status: row.try_get("status").expect("attempt status"),
        amount_paise: row.try_get("amount_paise").expect("attempt amount"),
        gateway_order_id: row.try_get("gateway_order_id").expect("gateway order id"),
    }
}

async fn table_count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(pool)
        .await
        .unwrap_or_else(|error| panic!("count {table}: {error}"))
}

async fn assert_no_checkout_residue(pool: &PgPool) {
    for table in [
        "orders",
        "payments",
        "payment_attempts",
        "inventory_reservations",
        "coupon_reservations",
        "coupon_redemptions",
        "scheduled_slot_reservations",
    ] {
        assert_eq!(table_count(pool, table).await, 0, "{table} residue");
    }
    let ledger_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM inventory_ledger WHERE order_id IS NOT NULL")
            .fetch_one(pool)
            .await
            .expect("order ledger count");
    assert_eq!(ledger_count, 0, "inventory ledger residue");
    let gateway_outbox_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM outbox_events WHERE event_type = 'PAYMENT_GATEWAY_ORDER_REQUESTED'",
    )
    .fetch_one(pool)
    .await
    .expect("gateway outbox count");
    assert_eq!(gateway_outbox_count, 0, "gateway outbox residue");
}

async fn inventory_reservations(pool: &PgPool, order_id: Uuid) -> Vec<InventoryReservation> {
    sqlx::query(
        "SELECT ingredient_id, status, quantity FROM inventory_reservations \
         WHERE order_id = $1 ORDER BY ingredient_id",
    )
    .bind(order_id)
    .fetch_all(pool)
    .await
    .expect("inventory reservations")
    .iter()
    .map(|row| InventoryReservation {
        ingredient_id: row.try_get("ingredient_id").expect("ingredient id"),
        status: row.try_get("status").expect("reservation status"),
        quantity: row.try_get("quantity").expect("reservation quantity"),
    })
    .collect()
}

async fn inventory_row(pool: &PgPool, ingredient_id: &str) -> InventoryRow {
    let row =
        sqlx::query("SELECT on_hand_qty, reserved_qty FROM inventory WHERE ingredient_id = $1")
            .bind(uuid(ingredient_id))
            .fetch_one(pool)
            .await
            .expect("inventory row");
    InventoryRow {
        on_hand_qty: row.try_get("on_hand_qty").expect("on hand"),
        reserved_qty: row.try_get("reserved_qty").expect("reserved"),
    }
}

async fn coupon_reservation(pool: &PgPool, order_id: Uuid) -> (String, i64) {
    let row =
        sqlx::query("SELECT status, discount_paise FROM coupon_reservations WHERE order_id = $1")
            .bind(order_id)
            .fetch_one(pool)
            .await
            .expect("coupon reservation");
    (
        row.try_get("status").expect("coupon reservation status"),
        row.try_get("discount_paise").expect("coupon discount"),
    )
}

async fn coupon_usage(pool: &PgPool, code: &str) -> (i32, i64) {
    let usage: i32 = sqlx::query_scalar("SELECT usage_count FROM coupons WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
        .expect("coupon usage count");
    let redemptions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM coupon_redemptions r JOIN coupons c ON c.id = r.coupon_id \
         WHERE c.code = $1",
    )
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("coupon redemption count");
    (usage, redemptions)
}

async fn slot_reservation_status(pool: &PgPool, order_id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM scheduled_slot_reservations WHERE order_id = $1")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .expect("slot reservation")
}

async fn slot_reserved_count(pool: &PgPool, slot_id: &str) -> i32 {
    sqlx::query_scalar("SELECT reserved_count FROM scheduled_slots WHERE id = $1")
        .bind(uuid(slot_id))
        .fetch_one(pool)
        .await
        .expect("slot reserved count")
}

async fn ledger_reason_count(pool: &PgPool, order_id: Uuid, reason: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inventory_ledger WHERE order_id = $1 AND reason = $2")
        .bind(order_id)
        .bind(reason)
        .fetch_one(pool)
        .await
        .expect("ledger reason count")
}

async fn gateway_outbox_amount(pool: &PgPool, payment_id: Uuid) -> i64 {
    let raw: String = sqlx::query_scalar(
        "SELECT payload_json->>'amount_paise' FROM outbox_events \
         WHERE event_type = 'PAYMENT_GATEWAY_ORDER_REQUESTED' \
           AND payload_json->>'payment_id' = $1",
    )
    .bind(payment_id.to_string())
    .fetch_one(pool)
    .await
    .expect("gateway outbox amount");
    raw.parse().expect("numeric outbox amount")
}

fn assert_fee_only_money(money: &OrderMoney, expected_status: &str) {
    assert_eq!(money.status, expected_status);
    assert_eq!(money.subtotal_paise, SUBTOTAL);
    assert_eq!(money.discount_paise, FULL_DISCOUNT);
    assert_eq!(money.delivery_fee_paise, DELIVERY_FEE);
    assert_eq!(money.tax_paise, 0);
    assert_eq!(money.total_paise, DELIVERY_FEE);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a01_a07_a10_fee_only_cod_lifecycle_and_replay() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-COD-{tag}"), FULL_DISCOUNT).await;
    let request = checkout_request(
        &seed,
        1,
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
        Some(&coupon.code),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let key = format!("zt-a01-cod-{tag}");
    let checkout = checkout_created(&srv, &seed, &request, &key).await;
    let order_id = uuid(&checkout.order.id);

    // ZT-A-01: positive fee-only COD order, payment/attempt, committed inventory.
    assert_eq!(checkout.order.status, OrderStatus::Placed);
    assert_eq!(checkout.order.total_paise, DELIVERY_FEE);
    assert_fee_only_money(&order_money(&srv.pool, order_id).await, "PLACED");
    let payment = payment_snapshot(&srv.pool, order_id).await;
    assert_eq!(payment.status, "COD_PENDING");
    assert_eq!(payment.amount_paise, DELIVERY_FEE);
    let attempt = attempt_snapshot(&srv.pool, order_id).await;
    assert_eq!(attempt.status, "AWAITING_CUSTOMER_PAYMENT");
    assert_eq!(attempt.amount_paise, DELIVERY_FEE);
    let committed = inventory_reservations(&srv.pool, order_id).await;
    assert_eq!(committed.len(), 2);
    assert!(committed.iter().all(|row| row.status == "COMMITTED"));
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.dough_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 1_750,
            reserved_qty: 0,
        }
    );
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.cheese_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 450,
            reserved_qty: 0,
        }
    );
    assert_eq!(
        coupon_reservation(&srv.pool, order_id).await,
        ("COMMITTED".to_owned(), FULL_DISCOUNT)
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (1, 1));
    assert_eq!(
        slot_reservation_status(&srv.pool, order_id).await,
        "COMMITTED"
    );
    assert_eq!(
        slot_reserved_count(&srv.pool, &seed.storefront.delivery_slot.id).await,
        1
    );

    // ZT-A-10: accepted replay is 200 with the same order and no duplicate.
    checkout_replay(&srv, &seed, &request, &key, &checkout.order.id).await;
    assert_eq!(table_count(&srv.pool, "orders").await, 1);
    let mut conflict_request = request.clone();
    conflict_request.items[0].quantity = 2;
    let conflict = checkout_send(&srv, &seed, &conflict_request, &key).await;
    expect_error(conflict, StatusCode::CONFLICT, "IDEMPOTENCY_CONFLICT").await;
    assert_eq!(table_count(&srv.pool, "orders").await, 1);

    // ZT-A-07: COD cancellation restores committed inventory and releases the slot.
    cancel_order(&srv, &seed, &checkout.order.id).await;
    assert_eq!(order_money(&srv.pool, order_id).await.status, "CANCELLED");
    assert_eq!(
        payment_snapshot(&srv.pool, order_id).await.status,
        "CANCELLED"
    );
    assert_eq!(
        attempt_snapshot(&srv.pool, order_id).await.status,
        "CANCELLED"
    );
    let restored = inventory_reservations(&srv.pool, order_id).await;
    assert_eq!(restored.len(), 2);
    assert!(restored.iter().all(|row| row.status == "RESTORED"));
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.dough_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 2_000,
            reserved_qty: 0,
        }
    );
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.cheese_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 500,
            reserved_qty: 0,
        }
    );
    assert!(ledger_reason_count(&srv.pool, order_id, "CANCEL_RESTORE").await > 0);
    assert_eq!(
        slot_reservation_status(&srv.pool, order_id).await,
        "RELEASED"
    );
    assert_eq!(
        slot_reserved_count(&srv.pool, &seed.storefront.delivery_slot.id).await,
        0
    );
    // Current COD lifecycle keeps the already-committed coupon redeemed.
    assert_eq!(
        coupon_reservation(&srv.pool, order_id).await,
        ("COMMITTED".to_owned(), FULL_DISCOUNT)
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (1, 1));

    // ZT-A-10: replay after cancellation remains the same terminal order.
    let replay = checkout_replay(&srv, &seed, &request, &key, &checkout.order.id).await;
    assert_eq!(replay.order.status, OrderStatus::Cancelled);
    assert_eq!(table_count(&srv.pool, "orders").await, 1);
    assert_eq!(table_count(&srv.pool, "payments").await, 1);
    assert_eq!(table_count(&srv.pool, "payment_attempts").await, 1);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a02_a08_a10_fee_only_razorpay_cancel_and_replay() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-RZP-{tag}"), FULL_DISCOUNT).await;
    let request = checkout_request(
        &seed,
        1,
        FulfillmentType::Delivery,
        PaymentMethod::Razorpay,
        Some(&coupon.code),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let key = format!("zt-a02-razorpay-{tag}");
    let checkout = checkout_created(&srv, &seed, &request, &key).await;
    let order_id = uuid(&checkout.order.id);

    // ZT-A-02: pending fee-only Razorpay order with coherent positive amounts.
    assert_eq!(checkout.order.status, OrderStatus::PendingPayment);
    assert_fee_only_money(&order_money(&srv.pool, order_id).await, "PENDING_PAYMENT");
    let payment = payment_snapshot(&srv.pool, order_id).await;
    assert_eq!(payment.status, "UNPAID");
    assert_eq!(payment.amount_paise, DELIVERY_FEE);
    let attempt = attempt_snapshot(&srv.pool, order_id).await;
    assert_eq!(attempt.status, "INITIATING");
    assert_eq!(attempt.amount_paise, DELIVERY_FEE);
    assert_eq!(
        gateway_outbox_amount(&srv.pool, payment.id).await,
        DELIVERY_FEE
    );
    assert!(srv.gateway.created_orders().is_empty());
    assert!(inventory_reservations(&srv.pool, order_id)
        .await
        .iter()
        .all(|row| row.status == "ACTIVE"));
    assert_eq!(
        coupon_reservation(&srv.pool, order_id).await,
        ("ACTIVE".to_owned(), FULL_DISCOUNT)
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));
    assert_eq!(slot_reservation_status(&srv.pool, order_id).await, "ACTIVE");

    checkout_replay(&srv, &seed, &request, &key, &checkout.order.id).await;
    assert_eq!(table_count(&srv.pool, "orders").await, 1);

    // ZT-A-08: pending-payment cancellation releases active reservations.
    cancel_order(&srv, &seed, &checkout.order.id).await;
    assert_eq!(order_money(&srv.pool, order_id).await.status, "CANCELLED");
    assert_eq!(
        payment_snapshot(&srv.pool, order_id).await.status,
        "CANCELLED"
    );
    assert_eq!(
        attempt_snapshot(&srv.pool, order_id).await.status,
        "CANCELLED"
    );
    assert!(inventory_reservations(&srv.pool, order_id)
        .await
        .iter()
        .all(|row| row.status == "RELEASED"));
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.dough_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 2_000,
            reserved_qty: 0,
        }
    );
    assert_eq!(
        inventory_row(&srv.pool, &seed.storefront.cheese_ingredient.ingredient_id).await,
        InventoryRow {
            on_hand_qty: 500,
            reserved_qty: 0,
        }
    );
    assert!(ledger_reason_count(&srv.pool, order_id, "RELEASE").await > 0);
    assert_eq!(
        coupon_reservation(&srv.pool, order_id).await,
        ("RELEASED".to_owned(), FULL_DISCOUNT)
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));
    assert_eq!(
        slot_reservation_status(&srv.pool, order_id).await,
        "RELEASED"
    );
    assert_eq!(
        slot_reserved_count(&srv.pool, &seed.storefront.delivery_slot.id).await,
        0
    );

    let replay = checkout_replay(&srv, &seed, &request, &key, &checkout.order.id).await;
    assert_eq!(replay.order.status, OrderStatus::Cancelled);
    assert_eq!(table_count(&srv.pool, "orders").await, 1);
    assert!(srv.gateway.created_orders().is_empty());
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a09_fee_only_in_memory_capture_and_mismatch() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-CAP-{tag}"), FULL_DISCOUNT).await;
    let request = checkout_request(
        &seed,
        1,
        FulfillmentType::Delivery,
        PaymentMethod::Razorpay,
        Some(&coupon.code),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let checkout = checkout_created(&srv, &seed, &request, &format!("zt-a09-capture-{tag}")).await;
    let order_id = uuid(&checkout.order.id);
    let payment = payment_snapshot(&srv.pool, order_id).await;
    assert_eq!(
        gateway_outbox_amount(&srv.pool, payment.id).await,
        DELIVERY_FEE
    );

    srv.dispatch_pending_payment_outbox().await;
    let gateway_orders = srv.gateway.created_orders();
    assert_eq!(gateway_orders.len(), 1);
    assert_eq!(gateway_orders[0].amount_paise, DELIVERY_FEE);
    let gateway_order_id = attempt_snapshot(&srv.pool, order_id)
        .await
        .gateway_order_id
        .expect("in-memory gateway order id");
    let audit = AuditContext {
        actor_user_id: Some(seed.customer_id),
        actor_role: "CUSTOMER".to_owned(),
        correlation_id: new_uuid_v4().to_string(),
        ip_address: None,
    };

    // ZT-A-09: a supplied mismatch is rejected without changing pending state.
    let mismatch = srv
        .state
        .payment_service
        .process_payment_captured(
            "CLIENT_VERIFY",
            &format!("zt-a09-mismatch-{tag}"),
            &gateway_order_id,
            &format!("pay_zt_mismatch_{tag}"),
            Some(DELIVERY_FEE - 1),
            Some(order_id),
            Some(seed.customer_id),
            &json!({ "amount": DELIVERY_FEE - 1 }),
            &audit,
        )
        .await
        .expect_err("supplied amount mismatch must be rejected");
    assert!(
        matches!(
            &mismatch,
            PaymentError::Conflict {
                code: "PAYMENT_AMOUNT_MISMATCH",
                ..
            }
        ),
        "unexpected mismatch error: {mismatch:?}"
    );
    assert_eq!(
        order_money(&srv.pool, order_id).await.status,
        "PENDING_PAYMENT"
    );
    assert_eq!(
        payment_snapshot(&srv.pool, order_id).await.captured_paise,
        0
    );

    // Capture exactly the fee amount through the same in-memory gateway order.
    let captured = srv
        .state
        .payment_service
        .process_payment_captured(
            "CLIENT_VERIFY",
            &format!("zt-a09-captured-{tag}"),
            &gateway_order_id,
            &format!("pay_zt_captured_{tag}"),
            Some(DELIVERY_FEE),
            Some(order_id),
            Some(seed.customer_id),
            &json!({ "amount": DELIVERY_FEE }),
            &audit,
        )
        .await
        .expect("capture exact fee amount");
    assert_eq!(captured.order.status, OrderStatus::Placed);
    assert_eq!(captured.order.total_paise, DELIVERY_FEE);
    let payment = payment_snapshot(&srv.pool, order_id).await;
    assert_eq!(payment.status, "CAPTURED");
    assert_eq!(payment.amount_paise, DELIVERY_FEE);
    assert_eq!(payment.captured_paise, DELIVERY_FEE);
    assert_eq!(
        attempt_snapshot(&srv.pool, order_id).await.status,
        "CAPTURED"
    );
    assert!(inventory_reservations(&srv.pool, order_id)
        .await
        .iter()
        .all(|row| row.status == "COMMITTED"));
    assert_eq!(
        coupon_reservation(&srv.pool, order_id).await,
        ("COMMITTED".to_owned(), FULL_DISCOUNT)
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (1, 1));
    assert_eq!(
        slot_reservation_status(&srv.pool, order_id).await,
        "COMMITTED"
    );
    assert_eq!(srv.gateway.created_orders().len(), 1);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a03_a04_zero_total_rejections_leave_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-ZERO-{tag}"), FULL_DISCOUNT).await;
    sqlx::query("UPDATE delivery_zones SET delivery_fee_paise = 0 WHERE id = $1")
        .bind(uuid(&seed.storefront.zone.id))
        .execute(&srv.pool)
        .await
        .expect("zero delivery fee");

    for method in [PaymentMethod::Cod, PaymentMethod::Razorpay] {
        // ZT-A-03: full-discount delivery with fee zero is rejected for either method.
        let request = checkout_request(
            &seed,
            1,
            FulfillmentType::Delivery,
            method,
            Some(&coupon.code),
            Some(seed.storefront.delivery_slot.id.clone()),
        );
        let response =
            checkout_send(&srv, &seed, &request, &format!("zt-a03-{method:?}-{tag}")).await;
        let envelope = expect_error(
            response,
            StatusCode::UNPROCESSABLE_ENTITY,
            "ZERO_ORDER_TOTAL",
        )
        .await;
        assert_eq!(
            envelope.error.message,
            "Order total must be greater than zero."
        );
        assert_no_checkout_residue(&srv.pool).await;
        assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));
        assert_eq!(
            slot_reserved_count(&srv.pool, &seed.storefront.delivery_slot.id).await,
            0
        );
    }

    for method in [PaymentMethod::Cod, PaymentMethod::Razorpay] {
        // ZT-A-04: full-discount pickup has final total zero for either method.
        let request = checkout_request(
            &seed,
            1,
            FulfillmentType::Pickup,
            method,
            Some(&coupon.code),
            Some(seed.storefront.pickup_slot.id.clone()),
        );
        let response =
            checkout_send(&srv, &seed, &request, &format!("zt-a04-{method:?}-{tag}")).await;
        expect_error(
            response,
            StatusCode::UNPROCESSABLE_ENTITY,
            "ZERO_ORDER_TOTAL",
        )
        .await;
        assert_no_checkout_residue(&srv.pool).await;
        assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));
        assert_eq!(
            slot_reserved_count(&srv.pool, &seed.storefront.pickup_slot.id).await,
            0
        );
    }
    assert!(srv.gateway.created_orders().is_empty());
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a05_a06_partial_discount_delivery_and_pickup() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-PART-{tag}"), 10_000).await;

    // ZT-A-05: 40000 - 10000 + 4000 fee + 1500 tax = 35500.
    let delivery_request = checkout_request(
        &seed,
        1,
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
        Some(&coupon.code),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let delivery = checkout_created(
        &srv,
        &seed,
        &delivery_request,
        &format!("zt-a05-delivery-{tag}"),
    )
    .await;
    let delivery_id = uuid(&delivery.order.id);
    assert_eq!(delivery.order.total_paise, 35_500);
    let delivery_money = order_money(&srv.pool, delivery_id).await;
    assert_eq!(delivery_money.subtotal_paise, SUBTOTAL);
    assert_eq!(delivery_money.discount_paise, 10_000);
    assert_eq!(delivery_money.delivery_fee_paise, DELIVERY_FEE);
    assert_eq!(delivery_money.tax_paise, 1_500);
    assert_eq!(delivery_money.total_paise, 35_500);
    assert_eq!(
        payment_snapshot(&srv.pool, delivery_id).await.amount_paise,
        35_500
    );

    // ZT-A-06: pickup keeps discounted items and tax, with no delivery fee.
    let pickup_request = checkout_request(
        &seed,
        1,
        FulfillmentType::Pickup,
        PaymentMethod::Cod,
        Some(&coupon.code),
        Some(seed.storefront.pickup_slot.id.clone()),
    );
    let pickup = checkout_created(
        &srv,
        &seed,
        &pickup_request,
        &format!("zt-a06-pickup-{tag}"),
    )
    .await;
    let pickup_id = uuid(&pickup.order.id);
    assert_eq!(pickup.order.total_paise, 31_500);
    let pickup_money = order_money(&srv.pool, pickup_id).await;
    assert_eq!(pickup_money.subtotal_paise, SUBTOTAL);
    assert_eq!(pickup_money.discount_paise, 10_000);
    assert_eq!(pickup_money.delivery_fee_paise, 0);
    assert_eq!(pickup_money.tax_paise, 1_500);
    assert_eq!(pickup_money.total_paise, 31_500);
    assert_eq!(
        payment_snapshot(&srv.pool, pickup_id).await.amount_paise,
        31_500
    );
    assert_eq!(table_count(&srv.pool, "orders").await, 2);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_zt_a11_a12_quote_and_pre_discount_delivery_minimum() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_flat_coupon(&srv, &seed, &format!("ZT-QUOTE-{tag}"), FULL_DISCOUNT).await;

    // ZT-A-11: quote is stateless and returns the fee-only positive breakdown.
    let response = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(&seed, Some(&coupon.code)))
        .send()
        .await
        .expect("fee-only quote");
    let status = response.status();
    let body = response.text().await.expect("quote body");
    assert_eq!(status, StatusCode::OK, "quote body: {body}");
    let quote: PricingQuoteResponse = serde_json::from_str(&body).expect("PricingQuoteResponse");
    assert_eq!(quote.breakdown.subtotal_paise, SUBTOTAL);
    assert_eq!(quote.breakdown.discount_paise, FULL_DISCOUNT);
    assert_eq!(quote.breakdown.delivery_fee_paise, DELIVERY_FEE);
    assert_eq!(quote.breakdown.tax_paise, 0);
    assert_eq!(quote.breakdown.total_paise, DELIVERY_FEE);
    assert_no_checkout_residue(&srv.pool).await;
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));

    // ZT-A-12: the 40000 pre-discount subtotal is below the new 50000 minimum,
    // so checkout rejects before coupon reservation or zero-total evaluation.
    sqlx::query("UPDATE delivery_zones SET min_order_paise = 50000 WHERE id = $1")
        .bind(uuid(&seed.storefront.zone.id))
        .execute(&srv.pool)
        .await
        .expect("raise delivery minimum");
    let request = checkout_request(
        &seed,
        1,
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
        Some(&coupon.code),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let response = checkout_send(&srv, &seed, &request, &format!("zt-a12-min-{tag}")).await;
    let envelope = expect_error(
        response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "DELIVERY_MIN_ORDER_NOT_MET",
    )
    .await;
    assert_eq!(
        envelope.error.details.get("min_order_paise"),
        Some(&"50000".to_owned())
    );
    assert_no_checkout_residue(&srv.pool).await;
    assert_eq!(coupon_usage(&srv.pool, &coupon.code).await, (0, 0));
    assert_eq!(
        slot_reserved_count(&srv.pool, &seed.storefront.delivery_slot.id).await,
        0
    );
    assert!(srv.gateway.created_orders().is_empty());
}
