//! M5-T07 package M5-CHK-03 live verification: stock reservation/decrement,
//! insufficient-stock rollback, and the deterministic concurrent final-unit
//! race.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. Stock is proven through direct database
//! assertions on `inventory`, `inventory_reservations`, and
//! `inventory_ledger` rather than HTTP responses alone. The concurrent
//! final-unit race uses barrier coordination plus the checkout transaction's
//! ordered `FOR UPDATE` inventory row locks, so exactly one winner is
//! guaranteed by real transaction locking rather than timing.
//!
//! Payment/cancel/expiry lifecycle (CHK-06), Q-3/B-20 parity, quote
//! verification, and full T07 completion are intentionally not claimed here.

mod common;

use std::sync::Arc;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{CartItemInputDto, CheckoutRequest};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{new_uuid_v4, AddressDto, UpsertAddressRequest};
use reqwest::StatusCode;
use uuid::Uuid;

const PINCODE: &str = "560001";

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

fn checkout_body(
    seed: &Seed,
    quantity: i32,
    fulfillment_type: FulfillmentType,
    scheduled_slot_id: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![CartItemInputDto {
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
        }],
        fulfillment_type,
        schedule_type: if scheduled_slot_id.is_some() {
            ScheduleType::Scheduled
        } else {
            ScheduleType::Asap
        },
        scheduled_slot_id,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code: None,
        clear_cart: false,
    }
}

async fn checkout(
    srv: &TestServer,
    token: &str,
    key: &str,
    body: &CheckoutRequest,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(token)
        .header("Idempotency-Key", key)
        .json(body)
        .send()
        .await
        .expect("checkout request")
}

struct Stock {
    on_hand: i64,
    reserved: i64,
}

async fn stock_of(pool: &sqlx::PgPool, ingredient_id: &str) -> Stock {
    let id = Uuid::parse_str(ingredient_id).expect("ingredient uuid");
    let row = sqlx::query_as::<_, (i64, i64)>(
        "SELECT on_hand_qty, reserved_qty FROM inventory WHERE ingredient_id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .expect("inventory row");
    Stock {
        on_hand: row.0,
        reserved: row.1,
    }
}

async fn order_reservations(pool: &sqlx::PgPool, order_id: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inventory_reservations WHERE order_id = $1")
        .bind(Uuid::parse_str(order_id).expect("order uuid"))
        .fetch_one(pool)
        .await
        .expect("inventory reservations for order")
}

async fn commit_ledger_rows_for_order(pool: &sqlx::PgPool, order_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM inventory_ledger WHERE order_id = $1 AND reason = 'COMMIT'",
    )
    .bind(Uuid::parse_str(order_id).expect("order uuid"))
    .fetch_one(pool)
    .await
    .expect("commit ledger rows")
}

async fn total_orders(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(pool)
        .await
        .expect("total orders")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk03_stock_reservation_and_decrement() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // Seeded storefront: dough 2000g on hand, cheese 500g on hand, reserved 0.
    // Recipes: 250g dough per variant unit, 50g cheese per topping unit.
    let dough_id = &seed.storefront.dough_ingredient.ingredient_id;
    let cheese_id = &seed.storefront.cheese_ingredient.ingredient_id;
    let dough_before = stock_of(&srv.pool, dough_id).await;
    let cheese_before = stock_of(&srv.pool, cheese_id).await;
    assert_eq!(dough_before.on_hand, 2_000);
    assert_eq!(dough_before.reserved, 0);
    assert_eq!(cheese_before.on_hand, 500);
    assert_eq!(cheese_before.reserved, 0);

    // ---- First checkout: qty 2 consumes 500g dough + 100g cheese ----
    let first = checkout(
        &srv,
        &seed.customer_token,
        &format!("chk3-a-{tag}"),
        &checkout_body(&seed, 2, FulfillmentType::Delivery, None),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first_order: pizzora_api::dto::CheckoutResponse =
        first.json().await.expect("CheckoutResponse");
    let order_id = first_order.order.id.clone();

    let dough = stock_of(&srv.pool, dough_id).await;
    assert_eq!(dough.on_hand, 1_500, "dough decremented by 2 x 250g");
    assert_eq!(
        dough.reserved, 0,
        "COD commit decrements on_hand, not reserved"
    );
    let cheese = stock_of(&srv.pool, cheese_id).await;
    assert_eq!(cheese.on_hand, 400, "cheese decremented by 2 x 50g");
    assert_eq!(cheese.reserved, 0);

    assert_eq!(order_reservations(&srv.pool, &order_id).await, 2);
    let res_rows: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT ingredient_id::text, quantity, status FROM inventory_reservations WHERE order_id = $1 ORDER BY ingredient_id",
    )
    .bind(Uuid::parse_str(&order_id).expect("order uuid"))
    .fetch_all(&srv.pool)
    .await
    .expect("reservation rows");
    for (ingredient, quantity, status) in &res_rows {
        assert_eq!(status, "COMMITTED", "COD reservation must be committed");
        let expected = if ingredient == dough_id { 500 } else { 100 };
        assert_eq!(*quantity, expected, "reservation quantity for {ingredient}");
    }
    assert_eq!(commit_ledger_rows_for_order(&srv.pool, &order_id).await, 2);
    let ledger_rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT ingredient_id::text, delta_on_hand, delta_reserved FROM inventory_ledger WHERE order_id = $1 AND reason = 'COMMIT' ORDER BY ingredient_id",
    )
    .bind(Uuid::parse_str(&order_id).expect("order uuid"))
    .fetch_all(&srv.pool)
    .await
    .expect("commit ledger rows");
    for (ingredient, delta_on_hand, delta_reserved) in &ledger_rows {
        let expected = if ingredient == dough_id { -500 } else { -100 };
        assert_eq!(
            *delta_on_hand, expected,
            "commit decrements on_hand by the recipe demand for {ingredient}"
        );
        assert_eq!(*delta_reserved, 0);
    }

    // ---- Second checkout: qty 1 consumes 250g dough + 50g cheese ----
    let second = checkout(
        &srv,
        &seed.customer_token,
        &format!("chk3-b-{tag}"),
        &checkout_body(&seed, 1, FulfillmentType::Delivery, None),
    )
    .await;
    assert_eq!(second.status(), StatusCode::CREATED);
    let dough = stock_of(&srv.pool, dough_id).await;
    assert_eq!(dough.on_hand, 1_250);
    let cheese = stock_of(&srv.pool, cheese_id).await;
    assert_eq!(cheese.on_hand, 350);
    assert_eq!(total_orders(&srv.pool).await, 2);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk03_insufficient_stock_rollback_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let coupon_code = format!("INV-{tag}");
    {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/coupons"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_db::CreateCouponRequest {
                code: coupon_code.clone(),
                discount_type: pizzora_core::DiscountType::FlatPaise,
                discount_value: 10_000,
                max_discount_paise: None,
                min_order_paise: 0,
                max_uses: Some(5),
                max_uses_per_user: 5,
                starts_at: chrono::Utc::now().to_rfc3339(),
                ends_at: (chrono::Utc::now() + chrono::Duration::days(7)).to_rfc3339(),
                is_active: true,
            })
            .send()
            .await
            .expect("create coupon");
        assert_eq!(resp.status(), StatusCode::CREATED);
    }
    let slot = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/slots"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateScheduledSlotRequest {
                slot_date: "2099-01-01".to_owned(),
                fulfillment_type: FulfillmentType::Delivery,
                start_time_ist: "19:00".to_owned(),
                end_time_ist: "23:30".to_owned(),
                cutoff_at: None,
                cutoff_minutes_before_start: Some(30),
                max_capacity: 2,
                is_active: true,
            })
            .send()
            .await
            .expect("create slot");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let slot: pizzora_api::dto::ScheduledSlotDto = resp.json().await.unwrap();
        slot
    };

    let dough_id = &seed.storefront.dough_ingredient.ingredient_id;
    let cheese_id = &seed.storefront.cheese_ingredient.ingredient_id;
    let dough_before = stock_of(&srv.pool, dough_id).await;
    let cheese_before = stock_of(&srv.pool, cheese_id).await;
    let baseline_orders = total_orders(&srv.pool).await;
    let baseline_ledger = ledger_rows(&srv.pool).await;
    let baseline_coupon_res = coupon_reservations(&srv.pool, &coupon_code).await;
    let baseline_redemptions = coupon_redemptions(&srv.pool, &coupon_code).await;
    let baseline_usage = coupon_usage(&srv.pool, &coupon_code).await;

    // qty 25 demands 6250g dough (250g x 25) against 2000g on hand: the
    // inventory stage fails INSUFFICIENT_INVENTORY after the order insert and
    // the in-transaction slot reservation.
    let oversized = checkout(
        &srv,
        &seed.customer_token,
        &format!("oversized-{tag}"),
        &checkout_body(&seed, 25, FulfillmentType::Delivery, Some(slot.id.clone())),
    )
    .await;
    let oversized_status = oversized.status();
    assert!(
        oversized_status.is_client_error(),
        "insufficient stock must fail as a client error, got {oversized_status}"
    );
    expect_canonical_insufficient(oversized).await;

    // Full residue: nothing from the failed checkout survives.
    assert_eq!(total_orders(&srv.pool).await, baseline_orders, "no order");
    assert_eq!(
        reserved_count(&srv.pool, &slot.id).await,
        0,
        "the in-transaction slot reservation rolls back"
    );
    assert_eq!(
        slot_reservations(&srv.pool, &slot.id).await,
        0,
        "no slot reservation row"
    );
    assert_eq!(
        coupon_reservations(&srv.pool, &coupon_code).await,
        baseline_coupon_res,
        "no coupon reservation"
    );
    assert_eq!(
        coupon_redemptions(&srv.pool, &coupon_code).await,
        baseline_redemptions
    );
    assert_eq!(coupon_usage(&srv.pool, &coupon_code).await, baseline_usage);
    assert_eq!(
        ledger_rows(&srv.pool).await,
        baseline_ledger,
        "no inventory ledger movement"
    );
    let dough = stock_of(&srv.pool, dough_id).await;
    assert_eq!(dough.on_hand, dough_before.on_hand, "stock unchanged");
    assert_eq!(dough.reserved, dough_before.reserved);
    let cheese = stock_of(&srv.pool, cheese_id).await;
    assert_eq!(cheese.on_hand, cheese_before.on_hand);
    assert_eq!(cheese.reserved, cheese_before.reserved);
    let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM carts")
        .fetch_one(&srv.pool)
        .await
        .expect("carts");
    assert_eq!(cart_count, 0, "no unintended cart mutation");

    // A second insufficient attempt (larger valid quantity) behaves identically.
    let oversized_2 = checkout(
        &srv,
        &seed.customer_token,
        &format!("oversized2-{tag}"),
        &checkout_body(&seed, 24, FulfillmentType::Delivery, Some(slot.id.clone())),
    )
    .await;
    let oversized_2_status = oversized_2.status();
    assert!(oversized_2_status.is_client_error());
    expect_canonical_insufficient(oversized_2).await;
    assert_eq!(total_orders(&srv.pool).await, baseline_orders);
    assert_eq!(reserved_count(&srv.pool, &slot.id).await, 0);
    assert_eq!(ledger_rows(&srv.pool).await, baseline_ledger);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk03_concurrent_final_unit_race() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let dough_id = &seed.storefront.dough_ingredient.ingredient_id;
    let cheese_id = &seed.storefront.cheese_ingredient.ingredient_id;

    // Three independent final-unit races. A qty-2 checkout consumes exactly
    // 500g dough (250g x 2) and 100g cheese; stock is set so dough has exactly
    // one checkout's worth available. The checkout transaction locks the
    // inventory rows FOR UPDATE in sorted order, so the loser deterministically
    // observes the post-winner stock and fails INSUFFICIENT_INVENTORY.
    for idx in 0..3 {
        let start = ["19:00", "20:00", "21:00"][idx];
        let _slot = create_slot(&srv, &seed.owner_token, start).await;

        // Scarcity setup: dough holds exactly one qty-2 checkout's worth
        // (500g); the contended resource is the final unit of dough.
        sqlx::query(
            "UPDATE inventory SET on_hand_qty = 500, reserved_qty = 0 WHERE ingredient_id = $1",
        )
        .bind(Uuid::parse_str(dough_id).expect("dough uuid"))
        .execute(&srv.pool)
        .await
        .expect("set dough scarcity");
        sqlx::query(
            "UPDATE inventory SET on_hand_qty = 500, reserved_qty = 0 WHERE ingredient_id = $1",
        )
        .bind(Uuid::parse_str(cheese_id).expect("cheese uuid"))
        .execute(&srv.pool)
        .await
        .expect("reset cheese stock");

        let body = checkout_body(&seed, 2, FulfillmentType::Delivery, None);
        let key = format!("race{idx}-{}", new_uuid_v4());

        // Both racers share the same checkout body; each uses its own key so
        // idempotency cannot mask the race.
        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let mut handles = Vec::new();
        for racer in ["a", "b"] {
            let client = srv.client.clone();
            let base = srv.base_url.clone();
            let token = seed.customer_token.clone();
            let body = body.clone();
            let key = format!("{key}-{racer}");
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

        let mut winners = 0;
        let mut insufficient = 0;
        let mut winner_order_id = None;
        for handle in handles {
            let (_, status, resp) = handle.await.expect("race task");
            match status {
                StatusCode::CREATED => {
                    winners += 1;
                    let body: pizzora_api::dto::CheckoutResponse =
                        resp.json().await.expect("CheckoutResponse");
                    winner_order_id = Some(body.order.id);
                }
                StatusCode::UNPROCESSABLE_ENTITY => {
                    insufficient += 1;
                    let body = resp.bytes().await.expect("error body");
                    let envelope: pizzora_api::error::ApiErrorEnvelope =
                        serde_json::from_slice(&body).expect("error envelope");
                    assert_eq!(
                        envelope.error.code, "INSUFFICIENT_INVENTORY",
                        "race {idx}: canonical loser error"
                    );
                }
                other => panic!(
                    "race {idx}: non-canonical status {other}; the final-unit loser must fail with 422 INSUFFICIENT_INVENTORY"
                ),
            }
        }
        assert_eq!(
            winners, 1,
            "race {idx}: exactly one checkout must win the final unit"
        );
        assert_eq!(
            insufficient, 1,
            "race {idx}: exactly one checkout must lose with INSUFFICIENT_INVENTORY"
        );

        // DB invariants: stock decremented exactly once, one order, and the
        // winner's reservation/ledger rows only.
        let dough = stock_of(&srv.pool, dough_id).await;
        assert_eq!(
            dough.on_hand, 0,
            "race {idx}: the final 500g dough is consumed exactly once"
        );
        assert_eq!(dough.reserved, 0);
        let cheese = stock_of(&srv.pool, cheese_id).await;
        assert_eq!(
            cheese.on_hand, 400,
            "race {idx}: cheese decremented once (100g)"
        );
        let order_id = winner_order_id.expect("winner order");
        assert_eq!(order_reservations(&srv.pool, &order_id).await, 2);
        assert_eq!(commit_ledger_rows_for_order(&srv.pool, &order_id).await, 2);
        assert_eq!(total_orders(&srv.pool).await, (idx + 1) as i64);
    }
}

async fn expect_canonical_insufficient(response: reqwest::Response) {
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|err| panic!("expected an error envelope ({err}): {body:?}"));
    assert_eq!(
        envelope.error.code, "INSUFFICIENT_INVENTORY",
        "canonical insufficient-stock error, got: {envelope:?}"
    );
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

async fn create_slot(
    srv: &TestServer,
    token: &str,
    start: &str,
) -> pizzora_api::dto::ScheduledSlotDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(token)
        .json(&pizzora_api::dto::CreateScheduledSlotRequest {
            slot_date: "2099-01-01".to_owned(),
            fulfillment_type: FulfillmentType::Delivery,
            start_time_ist: start.to_owned(),
            end_time_ist: "23:30".to_owned(),
            cutoff_at: None,
            cutoff_minutes_before_start: Some(30),
            max_capacity: 2,
            is_active: true,
        })
        .send()
        .await
        .expect("create slot");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("ScheduledSlotDto")
}
