//! M5-T07 live payment and cancellation lifecycle verification for CHK-06.
//!
//! Each ignored test uses a fresh migrated `pizzora_it_%` database and the real
//! HTTP router. Razorpay is limited to the authorized in-memory test gateway;
//! no outbox dispatch, real gateway call, capture, retry lifecycle, or external
//! payment provider is used. The expiry worker is not a direct dependency of
//! `pizzora-api`, so cancellation is the asserted release path here and expiry
//! is explicitly not claimed.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{CartItemInputDto, CheckoutRequest, CheckoutResponse};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{new_uuid_v4, AddressDto, CouponDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::json;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

const PINCODE: &str = "560001";

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReservationSnapshot {
    status: String,
    order_id: Uuid,
    ingredient_id: Uuid,
    quantity: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CouponReservationSnapshot {
    status: String,
    coupon_id: Uuid,
    order_id: Uuid,
    discount_paise: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SlotReservationSnapshot {
    status: String,
    slot_id: Uuid,
    order_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InventoryRow {
    ingredient_id: Uuid,
    on_hand_qty: i64,
    reserved_qty: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PaymentAttempt {
    method: String,
    status: String,
    failure_code: Option<String>,
    failure_reason: Option<String>,
    gateway_order_id: Option<String>,
}

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    address_id: String,
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("fixture UUID")
}

fn rich_item(seed: &Seed, quantity: i32) -> CartItemInputDto {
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
    coupon_code: Option<String>,
    scheduled_slot_id: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![rich_item(seed, quantity)],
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
        coupon_code,
        clear_cart: false,
    }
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

fn flat_coupon(code: &str, discount_value: i64) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type: pizzora_core::DiscountType::FlatPaise,
        discount_value,
        max_discount_paise: None,
        min_order_paise: 0,
        max_uses: Some(100),
        max_uses_per_user: 2,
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

async fn checkout_created(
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

async fn fail_payment(srv: &TestServer, seed: &Seed, order_id: &str) -> reqwest::Response {
    srv.client
        .post(srv.url(&format!("/api/v1/orders/{order_id}/payments/fail")))
        .bearer_auth(&seed.customer_token)
        .json(&json!({
            "failure_code": "CLIENT_CANCELLED",
            "failure_reason": "Customer stopped payment in test infrastructure"
        }))
        .send()
        .await
        .expect("payment failure request")
}

async fn cancel_order(srv: &TestServer, seed: &Seed, order_id: &str) -> reqwest::Response {
    srv.client
        .post(srv.url(&format!("/api/v1/orders/{order_id}/cancel")))
        .bearer_auth(&seed.customer_token)
        .json(&json!({ "reason": "Lifecycle test cancellation" }))
        .send()
        .await
        .expect("cancel request")
}

async fn order_idempotency_key(pool: &PgPool, order_id: Uuid) -> String {
    sqlx::query_scalar("SELECT idempotency_key FROM orders WHERE id = $1")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .expect("order idempotency key")
}

async fn inventory_reservations(pool: &PgPool, order_id: Uuid) -> Vec<ReservationSnapshot> {
    let rows = sqlx::query(
        "SELECT status, order_id, ingredient_id, quantity \
         FROM inventory_reservations WHERE order_id = $1 ORDER BY ingredient_id",
    )
    .bind(order_id)
    .fetch_all(pool)
    .await
    .expect("inventory reservations");
    rows.iter()
        .map(|row| ReservationSnapshot {
            status: row.try_get("status").expect("reservation status"),
            order_id: row.try_get("order_id").expect("reservation order"),
            ingredient_id: row.try_get("ingredient_id").expect("ingredient"),
            quantity: row.try_get("quantity").expect("quantity"),
        })
        .collect()
}

async fn coupon_reservation(pool: &PgPool, code: &str) -> CouponReservationSnapshot {
    let row = sqlx::query(
        r#"
        SELECT cr.status, cr.coupon_id, cr.order_id, cr.discount_paise
        FROM coupon_reservations cr
        JOIN coupons c ON c.id = cr.coupon_id
        WHERE UPPER(c.code) = $1
        "#,
    )
    .bind(code.to_ascii_uppercase())
    .fetch_one(pool)
    .await
    .expect("coupon reservation");
    CouponReservationSnapshot {
        status: row.try_get("status").expect("coupon reservation status"),
        coupon_id: row.try_get("coupon_id").expect("coupon id"),
        order_id: row.try_get("order_id").expect("coupon order"),
        discount_paise: row.try_get("discount_paise").expect("discount"),
    }
}

async fn coupon_redemption_count(pool: &PgPool, code: &str) -> i64 {
    sqlx::query_scalar(
        r#"
        SELECT count(*)
        FROM coupon_redemptions r
        JOIN coupons c ON c.id = r.coupon_id
        WHERE UPPER(c.code) = $1
        "#,
    )
    .bind(code.to_ascii_uppercase())
    .fetch_one(pool)
    .await
    .expect("coupon redemption count")
}

async fn coupon_usage_count(pool: &PgPool, code: &str) -> i32 {
    sqlx::query_scalar("SELECT usage_count FROM coupons WHERE UPPER(code) = $1")
        .bind(code.to_ascii_uppercase())
        .fetch_one(pool)
        .await
        .expect("coupon usage count")
}

async fn slot_reservation(pool: &PgPool, order_id: Uuid) -> SlotReservationSnapshot {
    let row = sqlx::query(
        "SELECT status, slot_id, order_id \
         FROM scheduled_slot_reservations WHERE order_id = $1",
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("slot reservation");
    SlotReservationSnapshot {
        status: row.try_get("status").expect("slot reservation status"),
        slot_id: row.try_get("slot_id").expect("slot id"),
        order_id: row.try_get("order_id").expect("slot order"),
    }
}

async fn slot_reserved_count(pool: &PgPool, slot_id: Uuid) -> i32 {
    sqlx::query_scalar("SELECT reserved_count FROM scheduled_slots WHERE id = $1")
        .bind(slot_id)
        .fetch_one(pool)
        .await
        .expect("slot reserved count")
}

async fn inventory_rows(pool: &PgPool, ingredient_ids: &[Uuid]) -> Vec<InventoryRow> {
    let rows = sqlx::query(
        "SELECT ingredient_id, on_hand_qty, reserved_qty \
         FROM inventory WHERE ingredient_id = ANY($1) ORDER BY ingredient_id",
    )
    .bind(ingredient_ids)
    .fetch_all(pool)
    .await
    .expect("inventory rows");
    rows.iter()
        .map(|row| InventoryRow {
            ingredient_id: row.try_get("ingredient_id").expect("ingredient"),
            on_hand_qty: row.try_get("on_hand_qty").expect("on hand"),
            reserved_qty: row.try_get("reserved_qty").expect("reserved"),
        })
        .collect()
}

async fn ledger_reason_count(pool: &PgPool, order_id: Uuid, reason: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inventory_ledger WHERE order_id = $1 AND reason = $2")
        .bind(order_id)
        .bind(reason)
        .fetch_one(pool)
        .await
        .expect("inventory ledger reason count")
}

async fn payment_attempt(pool: &PgPool, order_id: Uuid) -> PaymentAttempt {
    let row = sqlx::query(
        r#"
        SELECT pa.method, pa.status, pa.failure_code, pa.failure_reason,
               pa.gateway_order_id
        FROM payment_attempts pa
        JOIN payments p ON p.id = pa.payment_id
        WHERE p.order_id = $1
        ORDER BY pa.attempt_number DESC
        LIMIT 1
        "#,
    )
    .bind(order_id)
    .fetch_one(pool)
    .await
    .expect("payment attempt");
    PaymentAttempt {
        method: row.try_get("method").expect("attempt method"),
        status: row.try_get("status").expect("attempt status"),
        failure_code: row.try_get("failure_code").expect("failure code"),
        failure_reason: row.try_get("failure_reason").expect("failure reason"),
        gateway_order_id: row.try_get("gateway_order_id").expect("gateway id"),
    }
}

async fn order_status(pool: &PgPool, order_id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM orders WHERE id = $1")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .expect("order status")
}

async fn payment_status(pool: &PgPool, order_id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM payments WHERE order_id = $1")
        .bind(order_id)
        .fetch_one(pool)
        .await
        .expect("payment status")
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk06_payment_failure_cancel_releases_and_replay_is_stable() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon = create_coupon(
        &srv,
        &seed.owner_token,
        &flat_coupon(&format!("CHK06-CANCEL-{tag}"), 10_000),
    )
    .await;
    let slot_id = uuid(&seed.storefront.delivery_slot.id);
    let request = checkout_request(
        &seed,
        2,
        FulfillmentType::Delivery,
        PaymentMethod::Razorpay,
        Some(coupon.code.clone()),
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let key = format!("chk06-cancel-{tag}");
    let checkout = checkout_created(&srv, &seed, &request, &key).await;
    let order_id = uuid(&checkout.order.id);
    let key = order_idempotency_key(&srv.pool, order_id).await;

    assert_eq!(order_status(&srv.pool, order_id).await, "PENDING_PAYMENT");
    assert_eq!(payment_status(&srv.pool, order_id).await, "UNPAID");
    let inventory_before_cancel = inventory_reservations(&srv.pool, order_id).await;
    assert!(!inventory_before_cancel.is_empty());
    assert!(inventory_before_cancel
        .iter()
        .all(|reservation| reservation.status == "ACTIVE"));
    let inventory_before = inventory_rows(
        &srv.pool,
        &inventory_before_cancel
            .iter()
            .map(|reservation| reservation.ingredient_id)
            .collect::<Vec<_>>(),
    )
    .await;
    let coupon_before_cancel = coupon_reservation(&srv.pool, &coupon.code).await;
    assert_eq!(coupon_before_cancel.status, "ACTIVE");
    let slot_before_cancel = slot_reservation(&srv.pool, order_id).await;
    assert_eq!(slot_before_cancel.status, "ACTIVE");
    assert_eq!(slot_reserved_count(&srv.pool, slot_id).await, 1);
    assert_eq!(coupon_redemption_count(&srv.pool, &coupon.code).await, 0);
    assert_eq!(coupon_usage_count(&srv.pool, &coupon.code).await, 0);

    let failure_response = fail_payment(&srv, &seed, &checkout.order.id).await;
    assert_eq!(failure_response.status(), StatusCode::OK);
    let failed_attempt = payment_attempt(&srv.pool, order_id).await;
    assert_eq!(failed_attempt.status, "FAILED");
    assert_eq!(
        failed_attempt.failure_code.as_deref(),
        Some("CLIENT_CANCELLED")
    );
    assert!(failed_attempt.gateway_order_id.is_none());
    assert_eq!(order_status(&srv.pool, order_id).await, "PENDING_PAYMENT");
    assert_eq!(payment_status(&srv.pool, order_id).await, "UNPAID");
    assert_eq!(
        inventory_reservations(&srv.pool, order_id).await,
        inventory_before_cancel
    );
    assert_eq!(
        coupon_reservation(&srv.pool, &coupon.code).await,
        coupon_before_cancel
    );
    assert_eq!(
        slot_reservation(&srv.pool, order_id).await,
        slot_before_cancel
    );
    assert_eq!(slot_reserved_count(&srv.pool, slot_id).await, 1);

    let cancel_response = cancel_order(&srv, &seed, &checkout.order.id).await;
    assert_eq!(cancel_response.status(), StatusCode::OK);
    let cancelled: pizzora_db::OrderDetailDto = cancel_response
        .json()
        .await
        .expect("cancelled OrderDetailDto");
    assert_eq!(cancelled.status, pizzora_core::OrderStatus::Cancelled);
    assert_eq!(order_status(&srv.pool, order_id).await, "CANCELLED");
    assert_eq!(payment_status(&srv.pool, order_id).await, "CANCELLED");

    let inventory_after_cancel = inventory_reservations(&srv.pool, order_id).await;
    assert!(!inventory_after_cancel.is_empty());
    assert!(inventory_after_cancel
        .iter()
        .all(|reservation| reservation.status == "RELEASED"));
    let inventory_after = inventory_rows(
        &srv.pool,
        &inventory_after_cancel
            .iter()
            .map(|reservation| reservation.ingredient_id)
            .collect::<Vec<_>>(),
    )
    .await;
    for reservation in &inventory_after_cancel {
        let before = inventory_before
            .iter()
            .find(|row| row.ingredient_id == reservation.ingredient_id)
            .expect("inventory row before cancellation");
        let after = inventory_after
            .iter()
            .find(|row| row.ingredient_id == reservation.ingredient_id)
            .expect("inventory row after cancellation");
        assert_eq!(
            after.reserved_qty,
            before.reserved_qty - reservation.quantity,
            "cancellation must release the reserved quantity"
        );
        assert_eq!(after.on_hand_qty, before.on_hand_qty);
    }
    assert!(ledger_reason_count(&srv.pool, order_id, "RELEASE").await > 0);

    let coupon_after_cancel = coupon_reservation(&srv.pool, &coupon.code).await;
    assert_eq!(coupon_after_cancel.status, "RELEASED");
    assert_eq!(coupon_redemption_count(&srv.pool, &coupon.code).await, 0);
    assert_eq!(coupon_usage_count(&srv.pool, &coupon.code).await, 0);
    let slot_after_cancel = slot_reservation(&srv.pool, order_id).await;
    assert_eq!(slot_after_cancel.status, "RELEASED");
    assert_eq!(slot_reserved_count(&srv.pool, slot_id).await, 0);

    let replay = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", &key)
        .json(&request)
        .send()
        .await
        .expect("stable replay after cancellation");
    assert_eq!(replay.status(), StatusCode::OK);
    let replay_order: CheckoutResponse = replay.json().await.expect("replay response");
    assert!(replay_order.idempotent_replay);
    assert_eq!(replay_order.order.id, checkout.order.id);
    assert_eq!(
        replay_order.order.status,
        pizzora_core::OrderStatus::Cancelled
    );
    assert_eq!(order_status(&srv.pool, order_id).await, "CANCELLED");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_chk06_cod_cancellation_restores_committed_inventory_and_slot() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let slot_id = uuid(&seed.storefront.delivery_slot.id);
    let request = checkout_request(
        &seed,
        2,
        FulfillmentType::Delivery,
        PaymentMethod::Cod,
        None,
        Some(seed.storefront.delivery_slot.id.clone()),
    );
    let checkout =
        checkout_created(&srv, &seed, &request, &format!("chk06-cod-cancel-{tag}")).await;
    let order_id = uuid(&checkout.order.id);

    assert_eq!(order_status(&srv.pool, order_id).await, "PLACED");
    assert_eq!(payment_status(&srv.pool, order_id).await, "COD_PENDING");
    let committed = inventory_reservations(&srv.pool, order_id).await;
    assert!(!committed.is_empty());
    assert!(committed
        .iter()
        .all(|reservation| reservation.status == "COMMITTED"));
    let inventory_before_cancel = inventory_rows(
        &srv.pool,
        &committed
            .iter()
            .map(|reservation| reservation.ingredient_id)
            .collect::<Vec<_>>(),
    )
    .await;
    let slot_before_cancel = slot_reservation(&srv.pool, order_id).await;
    assert_eq!(slot_before_cancel.status, "COMMITTED");
    assert_eq!(slot_reserved_count(&srv.pool, slot_id).await, 1);

    let cancel_response = cancel_order(&srv, &seed, &checkout.order.id).await;
    assert_eq!(cancel_response.status(), StatusCode::OK);
    assert_eq!(order_status(&srv.pool, order_id).await, "CANCELLED");
    assert_eq!(payment_status(&srv.pool, order_id).await, "CANCELLED");
    let attempt = payment_attempt(&srv.pool, order_id).await;
    assert_eq!(attempt.status, "CANCELLED");

    let restored = inventory_reservations(&srv.pool, order_id).await;
    assert!(!restored.is_empty());
    assert!(restored
        .iter()
        .all(|reservation| reservation.status == "RESTORED"));
    let inventory_after_cancel = inventory_rows(
        &srv.pool,
        &restored
            .iter()
            .map(|reservation| reservation.ingredient_id)
            .collect::<Vec<_>>(),
    )
    .await;
    for reservation in &restored {
        let before = inventory_before_cancel
            .iter()
            .find(|row| row.ingredient_id == reservation.ingredient_id)
            .expect("committed inventory before cancellation");
        let after = inventory_after_cancel
            .iter()
            .find(|row| row.ingredient_id == reservation.ingredient_id)
            .expect("committed inventory after cancellation");
        assert_eq!(
            after.on_hand_qty,
            before.on_hand_qty + reservation.quantity,
            "COD cancellation must restore the committed on-hand quantity"
        );
        assert_eq!(after.reserved_qty, before.reserved_qty);
    }
    assert!(
        ledger_reason_count(&srv.pool, order_id, "CANCEL_RESTORE").await > 0,
        "COD cancellation must record a CANCEL_RESTORE ledger row"
    );
    let slot_after_cancel = slot_reservation(&srv.pool, order_id).await;
    assert_eq!(slot_after_cancel.status, "RELEASED");
    assert_eq!(slot_reserved_count(&srv.pool, slot_id).await, 0);
}
