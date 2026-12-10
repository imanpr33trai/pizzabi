//! M5-T07 packages M5-CHK-01 and M5-CHK-04 live verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. CHK-01 proves checkout idempotency: key
//! validation, same-key identical-payload replay, same-key different-payload
//! conflict, modifier-sensitive and order-insensitive request hashing, and a
//! deterministic concurrent identical-key race with database invariants.
//! CHK-04 proves coupon/slot failure residue: checkouts that fail at or after
//! the reservation stages leave no order, no coupon reservation/redemption, no
//! slot reservation or reserved_count increment, no inventory movement, and no
//! cart mutation, with a real successful reservation as the control.
//!
//! Payment/cancel/expiry lifecycle (CHK-06) is intentionally not claimed. The
//! concurrent same-key race loser's status is recorded as observed behavior;
//! Q-3/B-20 parity and quote-identity concerns are out of scope.

mod common;

use std::sync::Arc;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, CheckoutResponse, CreateScheduledSlotRequest,
};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{new_uuid_v4, AddressDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use uuid::Uuid;

const PINCODE: &str = "560001";
const FUTURE_DATE: &str = "2099-01-01";

async fn expect_error(response: reqwest::Response, status: StatusCode, code: &str) {
    let actual = response.status();
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|err| {
            panic!(
                "expected {status} {code} envelope, got {actual} with body {} ({err})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope:?}");
    assert_eq!(envelope.error.code, code, "unexpected error code");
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

fn rich_item(storefront: &SeededStorefront, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: storefront.product.id.clone(),
        variant_id: storefront.variant_id.clone(),
        crust_id: storefront.crust.id.clone(),
        topping_ids: vec![storefront.topping.id.clone()],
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

fn checkout_body(
    seed: &Seed,
    quantity: i32,
    coupon_code: Option<String>,
    fulfillment_type: FulfillmentType,
    scheduled_slot_id: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![rich_item(&seed.storefront, quantity)],
        fulfillment_type,
        schedule_type: if scheduled_slot_id.is_some() {
            ScheduleType::Scheduled
        } else {
            ScheduleType::Asap
        },
        scheduled_slot_id,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code,
        clear_cart: false,
    }
}

async fn checkout(
    srv: &TestServer,
    token: &str,
    key: Option<&str>,
    body: &CheckoutRequest,
) -> reqwest::Response {
    let mut request = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(token)
        .json(body);
    if let Some(key) = key {
        request = request.header("Idempotency-Key", key);
    }
    request.send().await.expect("checkout request")
}

async fn create_coupon(srv: &TestServer, token: &str, request: &CreateCouponRequest) {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create coupon");
    assert_eq!(resp.status(), StatusCode::CREATED);
}

fn flat_coupon(code: &str, max_uses: i32, per_user: i32) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type: pizzora_core::DiscountType::FlatPaise,
        discount_value: 10_000,
        max_discount_paise: None,
        min_order_paise: 0,
        max_uses: Some(max_uses),
        max_uses_per_user: per_user,
        starts_at: chrono::Utc::now().to_rfc3339(),
        ends_at: (chrono::Utc::now() + chrono::Duration::days(7)).to_rfc3339(),
        is_active: true,
    }
}

async fn create_slot(
    srv: &TestServer,
    token: &str,
    start: &str,
    capacity: i32,
) -> pizzora_api::dto::ScheduledSlotDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(token)
        .json(&CreateScheduledSlotRequest {
            slot_date: FUTURE_DATE.to_owned(),
            fulfillment_type: FulfillmentType::Delivery,
            start_time_ist: start.to_owned(),
            end_time_ist: "23:30".to_owned(),
            cutoff_at: None,
            cutoff_minutes_before_start: Some(30),
            max_capacity: capacity,
            is_active: true,
        })
        .send()
        .await
        .expect("create slot");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("ScheduledSlotDto")
}

async fn orders_with_key(pool: &sqlx::PgPool, key: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM orders WHERE idempotency_key = $1")
        .bind(key)
        .fetch_one(pool)
        .await
        .expect("orders with key")
}

async fn total_orders(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(pool)
        .await
        .expect("total orders")
}

async fn reserved_count(pool: &sqlx::PgPool, slot_id: &str) -> i32 {
    sqlx::query_scalar("SELECT reserved_count FROM scheduled_slots WHERE id = $1")
        .bind(Uuid::parse_str(slot_id).expect("slot uuid"))
        .fetch_one(pool)
        .await
        .expect("reserved_count")
}

async fn slot_reservations(pool: &sqlx::PgPool, slot_id: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM scheduled_slot_reservations WHERE slot_id = $1")
        .bind(Uuid::parse_str(slot_id).expect("slot uuid"))
        .fetch_one(pool)
        .await
        .expect("slot reservations")
}

async fn coupon_reservations(pool: &sqlx::PgPool, code: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM coupon_reservations WHERE coupon_id = (SELECT id FROM coupons WHERE code = $1)",
    )
    .bind(code.to_ascii_uppercase())
    .fetch_one(pool)
    .await
    .expect("coupon reservations")
}

async fn coupon_redemptions(pool: &sqlx::PgPool, code: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM coupon_redemptions WHERE coupon_id = (SELECT id FROM coupons WHERE code = $1)",
    )
    .bind(code.to_ascii_uppercase())
    .fetch_one(pool)
    .await
    .expect("coupon redemptions")
}

async fn coupon_usage(pool: &sqlx::PgPool, code: &str) -> i32 {
    sqlx::query_scalar("SELECT usage_count FROM coupons WHERE code = $1")
        .bind(code.to_ascii_uppercase())
        .fetch_one(pool)
        .await
        .expect("coupon usage_count")
}

async fn ledger_rows(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inventory_ledger")
        .fetch_one(pool)
        .await
        .expect("inventory ledger rows")
}

async fn outbox_count(pool: &sqlx::PgPool, event_type: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM outbox_events WHERE event_type = $1")
        .bind(event_type)
        .fetch_one(pool)
        .await
        .expect("outbox events")
}

async fn payment_count(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM payments")
        .fetch_one(pool)
        .await
        .expect("payments")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk01_idempotency_keys_replay_conflict_and_hash_sensitivity() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon_code = format!("CHK-{tag}");
    create_coupon(&srv, &seed.owner_token, &flat_coupon(&coupon_code, 5, 5)).await;
    let body = checkout_body(
        &seed,
        2,
        Some(coupon_code.clone()),
        FulfillmentType::Delivery,
        None,
    );

    // ---- Key validation ----
    let missing = checkout(&srv, &seed.customer_token, None, &body).await;
    expect_error(missing, StatusCode::BAD_REQUEST, "MISSING_IDEMPOTENCY_KEY").await;
    let blank = checkout(&srv, &seed.customer_token, Some("   "), &body).await;
    expect_error(blank, StatusCode::BAD_REQUEST, "MISSING_IDEMPOTENCY_KEY").await;
    let overlong = checkout(&srv, &seed.customer_token, Some(&"k".repeat(129)), &body).await;
    expect_error(overlong, StatusCode::BAD_REQUEST, "INVALID_IDEMPOTENCY_KEY").await;
    assert_eq!(
        total_orders(&srv.pool).await,
        0,
        "invalid keys never create orders"
    );

    // ---- Successful checkout with key K1 ----
    let key = format!("chk-{tag}");
    let first = checkout(&srv, &seed.customer_token, Some(&key), &body).await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first_order: CheckoutResponse = first.json().await.expect("CheckoutResponse");
    assert!(!first_order.idempotent_replay);
    let order_id = first_order.order.id.clone();

    // Database state: one order with the key and a SHA-256 request hash, one
    // COD payment, one coupon reservation + redemption, one ORDER_PLACED
    // outbox event, and no gateway event for COD.
    assert_eq!(orders_with_key(&srv.pool, &key).await, 1);
    assert_eq!(total_orders(&srv.pool).await, 1);
    let stored_hash: String = sqlx::query_scalar("SELECT request_hash FROM orders WHERE id = $1")
        .bind(Uuid::parse_str(&order_id).expect("order uuid"))
        .fetch_one(&srv.pool)
        .await
        .expect("stored hash");
    assert_eq!(
        stored_hash.len(),
        64,
        "request_hash is a SHA-256 hex digest"
    );
    assert_eq!(payment_count(&srv.pool).await, 1);
    let payment_status: String =
        sqlx::query_scalar("SELECT status FROM payments ORDER BY created_at ASC LIMIT 1")
            .fetch_one(&srv.pool)
            .await
            .expect("payment status");
    assert_eq!(payment_status, "COD_PENDING");
    assert_eq!(coupon_reservations(&srv.pool, &coupon_code).await, 1);
    assert_eq!(coupon_redemptions(&srv.pool, &coupon_code).await, 1);
    assert_eq!(coupon_usage(&srv.pool, &coupon_code).await, 1);
    assert_eq!(outbox_count(&srv.pool, "ORDER_PLACED").await, 1);
    assert_eq!(
        outbox_count(&srv.pool, "PAYMENT_GATEWAY_ORDER_REQUESTED").await,
        0
    );

    // ---- Same key + identical payload replays without side effects ----
    let replay = checkout(&srv, &seed.customer_token, Some(&key), &body).await;
    assert_eq!(replay.status(), StatusCode::OK, "replay returns 200");
    let replay_order: CheckoutResponse = replay.json().await.expect("replay response");
    assert!(replay_order.idempotent_replay);
    assert_eq!(
        replay_order.order.id, order_id,
        "replay returns the same order"
    );
    assert_eq!(total_orders(&srv.pool).await, 1);
    assert_eq!(payment_count(&srv.pool).await, 1);
    assert_eq!(
        coupon_usage(&srv.pool, &coupon_code).await,
        1,
        "replay must not double-increment usage"
    );
    assert_eq!(coupon_redemptions(&srv.pool, &coupon_code).await, 1);
    assert_eq!(
        outbox_count(&srv.pool, "ORDER_PLACED").await,
        1,
        "replay must not duplicate events"
    );

    // ---- Modifier-inclusive, order-insensitive hashing: a topping-order
    // permutation of the same logical request replays rather than conflicting.
    // The base checkout must carry both toppings for the permutation to be
    // meaningful. ----
    let second_topping_resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(&seed.owner_token)
        .json(&pizzora_api::dto::CreateToppingRequest {
            name: format!("Prosciutto-{tag}"),
            is_veg: false,
            extra_price_paise: 9_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create second topping");
    assert_eq!(second_topping_resp.status(), StatusCode::CREATED);
    let second_topping: pizzora_api::dto::ToppingDto = second_topping_resp.json().await.unwrap();

    // New key with a two-topping cart: [A, B].
    let key2 = format!("chk2-{tag}");
    let base_two = checkout_body(
        &seed,
        2,
        Some(coupon_code.clone()),
        FulfillmentType::Delivery,
        None,
    );
    let two_topping_body = CheckoutRequest {
        items: vec![CartItemInputDto {
            topping_ids: vec![
                seed.storefront.topping.id.clone(),
                second_topping.id.clone(),
            ],
            ..rich_item(&seed.storefront, 2)
        }],
        ..base_two.clone()
    };
    let two_first = checkout(&srv, &seed.customer_token, Some(&key2), &two_topping_body).await;
    assert_eq!(two_first.status(), StatusCode::CREATED);
    let two_order: CheckoutResponse = two_first.json().await.expect("two-topping order");

    // The permutation [B, A] hashes identically: same order replays.
    let permutated = CheckoutRequest {
        items: vec![CartItemInputDto {
            topping_ids: vec![
                second_topping.id.clone(),
                seed.storefront.topping.id.clone(),
            ],
            ..rich_item(&seed.storefront, 2)
        }],
        ..base_two.clone()
    };
    let permutation_replay = checkout(&srv, &seed.customer_token, Some(&key2), &permutated).await;
    assert_eq!(
        permutation_replay.status(),
        StatusCode::OK,
        "a topping-order permutation must replay, not conflict"
    );
    let permutation_order: CheckoutResponse = permutation_replay.json().await.expect("permutation");
    assert!(permutation_order.idempotent_replay);
    assert_eq!(permutation_order.order.id, two_order.order.id);
    // A real modifier change (dropping one topping) conflicts instead.
    let dropped = CheckoutRequest {
        items: vec![rich_item(&seed.storefront, 2)],
        ..base_two.clone()
    };
    let dropped_resp = checkout(&srv, &seed.customer_token, Some(&key2), &dropped).await;
    expect_error(dropped_resp, StatusCode::CONFLICT, "IDEMPOTENCY_CONFLICT").await;
    assert_eq!(total_orders(&srv.pool).await, 2);

    // ---- Same key + different payloads conflict without side effects ----
    let orders_before_conflicts = total_orders(&srv.pool).await;
    for (name, conflicting) in [
        (
            "quantity",
            checkout_body(
                &seed,
                3,
                Some(coupon_code.clone()),
                FulfillmentType::Delivery,
                None,
            ),
        ),
        (
            "coupon",
            checkout_body(&seed, 2, None, FulfillmentType::Delivery, None),
        ),
        (
            "fulfillment",
            checkout_body(
                &seed,
                2,
                Some(coupon_code.clone()),
                FulfillmentType::Pickup,
                None,
            ),
        ),
    ] {
        let resp = checkout(&srv, &seed.customer_token, Some(&key), &conflicting).await;
        expect_error(resp, StatusCode::CONFLICT, "IDEMPOTENCY_CONFLICT").await;
        assert_eq!(
            total_orders(&srv.pool).await,
            orders_before_conflicts,
            "{name} conflict must not create an order"
        );
    }
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk01_concurrent_identical_key_barrier() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let body = checkout_body(&seed, 2, None, FulfillmentType::Delivery, None);

    for idx in 0..3 {
        let key = format!("race{idx}-{tag}");
        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let mut handles = Vec::new();
        for racer in ["a", "b"] {
            let client = srv.client.clone();
            let base = srv.base_url.clone();
            let token = seed.customer_token.clone();
            let body = body.clone();
            let key = key.clone();
            let barrier = barrier.clone();
            handles.push(tokio::spawn(async move {
                barrier.wait().await;
                let resp = client
                    .post(format!("{base}/api/v1/checkout"))
                    .bearer_auth(&token)
                    .header("Idempotency-Key", &key)
                    .json(&body)
                    .send()
                    .await
                    .expect("race checkout");
                (racer, resp.status(), resp)
            }));
        }

        // Canonical concurrent outcomes: every request succeeds (201 create or
        // 200 replay of the same order), exactly one create happened, and the
        // database holds exactly one order for the key.
        let mut creates = 0;
        let mut replays = 0;
        let mut order_ids = Vec::new();
        for handle in handles {
            let (_, status, resp) = handle.await.expect("race task");
            let body: CheckoutResponse = match status {
                StatusCode::CREATED | StatusCode::OK => resp.json().await.expect("race response"),
                other => panic!(
                    "race {idx}: non-canonical status {other}; concurrent identical-key \
                     requests must create once and replay otherwise"
                ),
            };
            if status == StatusCode::CREATED {
                assert!(
                    !body.idempotent_replay,
                    "race {idx}: the create must not be a replay"
                );
                creates += 1;
            } else {
                assert!(
                    body.idempotent_replay,
                    "race {idx}: a 200 response must be an idempotent replay"
                );
                replays += 1;
            }
            order_ids.push(body.order.id);
        }
        assert_eq!(creates, 1, "race {idx}: exactly one create");
        assert_eq!(replays, 1, "race {idx}: the other request must replay");
        assert_eq!(
            order_ids[0], order_ids[1],
            "race {idx}: both responses must reference the same order"
        );

        assert_eq!(
            orders_with_key(&srv.pool, &key).await,
            1,
            "race {idx}: exactly one order exists for the raced key"
        );
        assert_eq!(total_orders(&srv.pool).await, (idx + 1) as i64);
        assert_eq!(payment_count(&srv.pool).await, (idx + 1) as i64);
        assert_eq!(
            outbox_count(&srv.pool, "ORDER_PLACED").await,
            (idx + 1) as i64,
            "race {idx}: no duplicate ORDER_PLACED events"
        );
    }
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk04_reservation_failure_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon_code = format!("RES-{tag}");
    create_coupon(&srv, &seed.owner_token, &flat_coupon(&coupon_code, 5, 5)).await;

    // ---- Control: a real successful scheduled reservation ----
    let control_slot = create_slot(&srv, &seed.owner_token, "18:00", 2).await;
    let control = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("control-{tag}")),
        &checkout_body(
            &seed,
            2,
            Some(coupon_code.clone()),
            FulfillmentType::Delivery,
            Some(control_slot.id.clone()),
        ),
    )
    .await;
    assert_eq!(control.status(), StatusCode::CREATED);
    assert_eq!(total_orders(&srv.pool).await, 1);
    assert_eq!(reserved_count(&srv.pool, &control_slot.id).await, 1);
    assert_eq!(slot_reservations(&srv.pool, &control_slot.id).await, 1);
    assert_eq!(coupon_reservations(&srv.pool, &coupon_code).await, 1);
    assert_eq!(coupon_redemptions(&srv.pool, &coupon_code).await, 1);
    assert_eq!(coupon_usage(&srv.pool, &coupon_code).await, 1);
    let baseline_ledger = ledger_rows(&srv.pool).await;
    assert!(
        baseline_ledger > 0,
        "successful checkout records inventory movements"
    );
    let baseline_coupon_res = coupon_reservations(&srv.pool, &coupon_code).await;
    let baseline_redemptions = coupon_redemptions(&srv.pool, &coupon_code).await;
    let baseline_usage = coupon_usage(&srv.pool, &coupon_code).await;

    // ---- Failure A: full slot (409 SLOT_FULL at the slot stage) ----
    let full_slot = create_slot(&srv, &seed.owner_token, "19:00", 1).await;
    let fill = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("fill-{tag}")),
        &checkout_body(
            &seed,
            1,
            None,
            FulfillmentType::Delivery,
            Some(full_slot.id.clone()),
        ),
    )
    .await;
    assert_eq!(fill.status(), StatusCode::CREATED);
    assert_eq!(reserved_count(&srv.pool, &full_slot.id).await, 1);
    let baseline_orders = total_orders(&srv.pool).await;
    let baseline_ledger = ledger_rows(&srv.pool).await;

    let full_attempt = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("full-{tag}")),
        &checkout_body(
            &seed,
            1,
            None,
            FulfillmentType::Delivery,
            Some(full_slot.id.clone()),
        ),
    )
    .await;
    expect_error(full_attempt, StatusCode::CONFLICT, "SLOT_FULL").await;
    assert_eq!(
        total_orders(&srv.pool).await,
        baseline_orders,
        "SLOT_FULL leaves no order"
    );
    assert_eq!(reserved_count(&srv.pool, &full_slot.id).await, 1);
    assert_eq!(slot_reservations(&srv.pool, &full_slot.id).await, 1);
    assert_eq!(
        ledger_rows(&srv.pool).await,
        baseline_ledger,
        "SLOT_FULL leaves no inventory movement"
    );

    // ---- Failure B: coupon exhaustion after the slot reservation (rolled back) ----
    let exhausted_code = format!("EXH-{tag}");
    create_coupon(&srv, &seed.owner_token, &flat_coupon(&exhausted_code, 1, 5)).await;
    let exhaust = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("exhaust-{tag}")),
        &checkout_body(
            &seed,
            1,
            Some(exhausted_code.clone()),
            FulfillmentType::Delivery,
            None,
        ),
    )
    .await;
    assert_eq!(exhaust.status(), StatusCode::CREATED);
    assert_eq!(coupon_usage(&srv.pool, &exhausted_code).await, 1);
    // The exhaust checkout itself created an order and ledger rows; re-baseline
    // so the coupon-failure residue assertions isolate only their own effects.
    let baseline_orders = total_orders(&srv.pool).await;
    let baseline_ledger = ledger_rows(&srv.pool).await;
    let fresh_slot = create_slot(&srv, &seed.owner_token, "20:00", 2).await;
    let coupon_fail = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("cfail-{tag}")),
        &checkout_body(
            &seed,
            1,
            Some(exhausted_code.clone()),
            FulfillmentType::Delivery,
            Some(fresh_slot.id.clone()),
        ),
    )
    .await;
    expect_error(
        coupon_fail,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_USAGE_LIMIT_REACHED",
    )
    .await;
    assert_eq!(
        reserved_count(&srv.pool, &fresh_slot.id).await,
        0,
        "the slot reservation made before the coupon failure must roll back"
    );
    assert_eq!(slot_reservations(&srv.pool, &fresh_slot.id).await, 0);
    assert_eq!(total_orders(&srv.pool).await, baseline_orders);
    assert_eq!(ledger_rows(&srv.pool).await, baseline_ledger);

    // ---- Failure C: insufficient inventory after order + slot + coupon reservations ----
    let inventory_fail_slot = create_slot(&srv, &seed.owner_token, "21:00", 2).await;
    let inventory_fail = checkout(
        &srv,
        &seed.customer_token,
        Some(&format!("invfail-{tag}")),
        &checkout_body(
            &seed,
            25,
            Some(coupon_code.clone()),
            FulfillmentType::Delivery,
            Some(inventory_fail_slot.id.clone()),
        ),
    )
    .await;
    let inventory_fail_status = inventory_fail.status();
    assert!(
        inventory_fail_status.is_client_error(),
        "insufficient inventory must fail as a client error, got {inventory_fail_status}"
    );
    assert_eq!(
        total_orders(&srv.pool).await,
        baseline_orders,
        "the inventory failure must roll back the order insert"
    );
    assert_eq!(
        reserved_count(&srv.pool, &inventory_fail_slot.id).await,
        0,
        "the slot reservation must roll back"
    );
    assert_eq!(
        slot_reservations(&srv.pool, &inventory_fail_slot.id).await,
        0
    );
    assert_eq!(
        coupon_reservations(&srv.pool, &coupon_code).await,
        baseline_coupon_res,
        "the coupon reservation must roll back"
    );
    assert_eq!(
        coupon_redemptions(&srv.pool, &coupon_code).await,
        baseline_redemptions
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon_code).await, baseline_usage);
    assert_eq!(
        ledger_rows(&srv.pool).await,
        baseline_ledger,
        "no inventory movement from the failed checkout"
    );

    // ---- No cart mutation from any checkout (clear_cart=false, no prior cart) ----
    let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM carts")
        .fetch_one(&srv.pool)
        .await
        .expect("carts");
    assert_eq!(
        cart_count, 0,
        "checkouts with clear_cart=false must not create or mutate carts"
    );
}
