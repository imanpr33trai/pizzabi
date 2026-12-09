//! M5-T05 live coupon and discount verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. This suite proves the M5-T05 acceptance items
//! that cannot be proven hermetically: available-coupon filtering and
//! ineligibility reasons, remaining uses and estimated discounts, case
//! normalization, the inactive/not-started/expired/min-order/global/per-user
//! eligibility negative matrix, owner CRUD with usage-bound limits and
//! delete-unused versus soft-deactivate-used behavior, and the deterministic
//! two-checkout race for the final global use with database invariants.
//!
//! The reservation lifecycle (pending reservation, commit-on-success,
//! failure/expiry/cancel release, usage-increment-only-on-commit) belongs to
//! M5-T07 and is intentionally not claimed: DB assertions here cover
//! over-redemption invariants (counts) only, never reservation status
//! semantics. Q-1 zone delivery-minimum parity is unrelated and untouched.

mod common;

use std::sync::Arc;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, PricingQuoteRequest, PricingQuoteResponse,
};
use pizzora_core::{DiscountType, FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{
    new_uuid_v4, AddressDto, AvailableCouponsResponse, CouponDto, CreateCouponRequest,
    UpdateCouponRequest, UpsertAddressRequest,
};
use reqwest::StatusCode;
use serde_json::Value;

const PINCODE: &str = "560001";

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

// Every builder argument maps 1:1 to a coupon create-request field, so keeping
// them together makes the deterministic fixtures easier to audit than a struct.
#[expect(clippy::too_many_arguments)]
fn coupon_request(
    code: &str,
    discount_type: DiscountType,
    discount_value: i64,
    min_order_paise: i64,
    max_uses: Option<i32>,
    max_uses_per_user: i32,
    starts_at: &str,
    ends_at: &str,
) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type,
        discount_value,
        max_discount_paise: None,
        min_order_paise,
        max_uses,
        max_uses_per_user,
        starts_at: starts_at.to_owned(),
        ends_at: ends_at.to_owned(),
        is_active: true,
    }
}

fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339()
}

fn plus_days(days: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::days(days)).to_rfc3339()
}

async fn create_coupon(srv: &TestServer, token: &str, request: &CreateCouponRequest) -> CouponDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create coupon");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("CouponDto")
}

async fn available(
    srv: &TestServer,
    token: &str,
    subtotal_paise: Option<i64>,
) -> AvailableCouponsResponse {
    let path = match subtotal_paise {
        Some(sub) => format!("/api/v1/coupons/available?subtotal_paise={sub}"),
        None => "/api/v1/coupons/available".to_owned(),
    };
    let resp = srv
        .client
        .get(srv.url(&path))
        .bearer_auth(token)
        .send()
        .await
        .expect("available coupons");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("AvailableCouponsResponse")
}

async fn owner_coupons(srv: &TestServer, token: &str) -> Vec<Value> {
    let resp = srv
        .client
        .get(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner coupons list");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("coupons array")
}

fn checkout_body(seed: &Seed, coupon_code: Option<&str>) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![CartItemInputDto {
            id: None,
            product_id: seed.storefront.product.id.clone(),
            variant_id: seed.storefront.variant_id.clone(),
            crust_id: seed.storefront.crust.id.clone(),
            topping_ids: vec![seed.storefront.topping.id.clone()],
            quantity: 2,
            client_unit_price_paise: None,
            cheese_id: None,
            sauce_id: None,
            standard_topping_ids: Vec::new(),
            half_and_half_config_id: None,
            half_and_half_left_topping_ids: Vec::new(),
            half_and_half_right_topping_ids: Vec::new(),
        }],
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code: coupon_code.map(str::to_owned),
        clear_cart: false,
    }
}

async fn checkout(
    srv: &TestServer,
    customer_token: &str,
    idempotency_key: &str,
    body: &CheckoutRequest,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(customer_token)
        .header("Idempotency-Key", idempotency_key)
        .json(body)
        .send()
        .await
        .expect("checkout request")
}

async fn quote_for_seed(
    srv: &TestServer,
    seed: &Seed,
    coupon_code: Option<&str>,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&PricingQuoteRequest {
            items: checkout_body(seed, coupon_code).items,
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: coupon_code.map(str::to_owned),
        })
        .send()
        .await
        .expect("pricing quote")
}

async fn usage_count(pool: &sqlx::PgPool, code: &str) -> i32 {
    sqlx::query_scalar("SELECT usage_count FROM coupons WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
        .expect("usage_count")
}

async fn redemptions_for(pool: &sqlx::PgPool, code: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM coupon_redemptions WHERE coupon_id = (SELECT id FROM coupons WHERE code = $1)",
    )
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("redemptions")
}

async fn reservations_for(pool: &sqlx::PgPool, code: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM coupon_reservations WHERE coupon_id = (SELECT id FROM coupons WHERE code = $1)",
    )
    .bind(code)
    .fetch_one(pool)
    .await
    .expect("reservations")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cpn01_available_listing_reasons_remaining_and_normalization() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let token = &seed.owner_token;

    // Eligible coupon at the test subtotal (2 * (30000 + 5000 + 5000) = 80000).
    let eligible = create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("FLAT-{tag}"),
            DiscountType::FlatPaise,
            10_000,
            30_000,
            Some(5),
            2,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    // Min-order not met at subtotal 80000.
    let too_high = create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("HIGH-{tag}"),
            DiscountType::PercentBps,
            2_000,
            90_000,
            None,
            1,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    // Time/inactive filtered rows: not-started, expired, inactive.
    let not_started_req = coupon_request(
        &format!("FUTURE-{tag}"),
        DiscountType::FlatPaise,
        5_000,
        0,
        None,
        1,
        &plus_days(2),
        &plus_days(9),
    );
    create_coupon(&srv, token, &not_started_req).await;
    let expired_req = coupon_request(
        &format!("PAST-{tag}"),
        DiscountType::FlatPaise,
        5_000,
        0,
        None,
        1,
        "2020-01-01T00:00:00Z",
        "2021-01-01T00:00:00Z",
    );
    create_coupon(&srv, token, &expired_req).await;
    let mut inactive_req = coupon_request(
        &format!("OFF-{tag}"),
        DiscountType::FlatPaise,
        5_000,
        0,
        None,
        1,
        &now_rfc3339(),
        &plus_days(7),
    );
    inactive_req.is_active = false;
    create_coupon(&srv, token, &inactive_req).await;

    let list = available(&srv, &seed.customer_token, Some(80_000)).await;
    assert_eq!(list.subtotal_paise, Some(80_000));
    let codes: Vec<&str> = list.coupons.iter().map(|c| c.code.as_str()).collect();
    assert!(codes.contains(&eligible.code.as_str()));
    assert!(codes.contains(&too_high.code.as_str()));
    for excluded in [
        format!("FUTURE-{tag}"),
        format!("PAST-{tag}"),
        format!("OFF-{tag}"),
    ] {
        assert!(
            !codes.contains(&excluded.as_str()),
            "{excluded} must be filtered out of the available list"
        );
    }
    // min_order_paise ascending puts the eligible coupon first.
    assert_eq!(list.coupons[0].code, eligible.code);

    let flat = list
        .coupons
        .iter()
        .find(|c| c.code == eligible.code)
        .expect("eligible coupon listed");
    assert!(flat.is_eligible, "eligible coupon must be eligible");
    assert!(flat.ineligible_reason.is_none());
    assert_eq!(flat.remaining_global_uses, Some(5));
    assert_eq!(flat.remaining_user_uses, 2);
    assert_eq!(flat.user_usage_count, 0);
    assert_eq!(flat.estimated_discount_paise, 10_000);

    let high = list
        .coupons
        .iter()
        .find(|c| c.code == too_high.code)
        .expect("high-min coupon listed");
    assert!(!high.is_eligible, "below-min-order coupon is ineligible");
    let reason = high
        .ineligible_reason
        .as_deref()
        .expect("ineligibility reason");
    assert!(
        reason.starts_with("Add "),
        "reason is a top-up hint: {reason}"
    );
    assert!(
        reason.contains("min order"),
        "reason names the minimum: {reason}"
    );
    assert_eq!(high.estimated_discount_paise, 0);

    // Without a subtotal the min-order rule is not evaluated and no estimate is
    // produced.
    let no_subtotal = available(&srv, &seed.customer_token, None).await;
    let flat_none = no_subtotal
        .coupons
        .iter()
        .find(|c| c.code == eligible.code)
        .expect("eligible coupon without subtotal");
    assert!(flat_none.is_eligible);
    assert_eq!(flat_none.estimated_discount_paise, 0);
    let high_none = no_subtotal
        .coupons
        .iter()
        .find(|c| c.code == too_high.code)
        .expect("high-min coupon without subtotal");
    assert!(
        high_none.is_eligible,
        "no subtotal means no min-order filter"
    );
    assert_eq!(high_none.estimated_discount_paise, 0);

    // Case normalization at redemption: lowercase code input matches the
    // uppercase stored code and is echoed normalized.
    let lowercase_code = format!("flat-{tag}");
    let quote_resp = quote_for_seed(&srv, &seed, Some(&lowercase_code)).await;
    assert_eq!(quote_resp.status(), StatusCode::OK);
    let quote: PricingQuoteResponse = quote_resp.json().await.expect("PricingQuoteResponse");
    let applied = quote
        .applied_coupon
        .expect("lowercase code must redeem the uppercase coupon");
    assert_eq!(applied.code, eligible.code);
    assert_eq!(applied.discount_paise, 10_000);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cpn02_eligibility_negative_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let token = &seed.owner_token;

    let mut inactive_req = coupon_request(
        &format!("INACT-{tag}"),
        DiscountType::FlatPaise,
        10_000,
        0,
        Some(5),
        2,
        &now_rfc3339(),
        &plus_days(7),
    );
    inactive_req.is_active = false;
    create_coupon(&srv, token, &inactive_req).await;
    create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("NSTART-{tag}"),
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(5),
            2,
            &plus_days(2),
            &plus_days(9),
        ),
    )
    .await;
    create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("EXP-{tag}"),
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(5),
            2,
            "2020-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
        ),
    )
    .await;
    create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("MIN-{tag}"),
            DiscountType::FlatPaise,
            10_000,
            100_000,
            Some(5),
            2,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;

    for (code, expected) in [
        (format!("INACT-{tag}"), "COUPON_INACTIVE"),
        (format!("NSTART-{tag}"), "COUPON_NOT_STARTED"),
        (format!("EXP-{tag}"), "COUPON_EXPIRED"),
        (format!("MIN-{tag}"), "COUPON_MIN_ORDER_NOT_MET"),
    ] {
        let resp = quote_for_seed(&srv, &seed, Some(&code)).await;
        expect_error(resp, StatusCode::UNPROCESSABLE_ENTITY, expected).await;
    }
    // Lookup-by-code failures use DbError::Unprocessable (422), distinct from
    // the owner-CRUD by-id COUPON_NOT_FOUND (404) asserted in the CRUD test.
    let unknown = quote_for_seed(&srv, &seed, Some("NO-SUCH-COUPON")).await;
    expect_error(
        unknown,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_NOT_FOUND",
    )
    .await;

    // Global limit: after one COD redemption the second checkout is rejected.
    let global_code = format!("GLIM-{tag}");
    let global = create_coupon(
        &srv,
        token,
        &coupon_request(
            &global_code,
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(1),
            5,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    let first = checkout(
        &srv,
        &seed.customer_token,
        &format!("glim-first-{tag}"),
        &checkout_body(&seed, Some(&global.code)),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);
    assert_eq!(usage_count(&srv.pool, &global.code).await, 1);
    // The sequential second attempt is rejected at validate_coupon_for_quote
    // (use_conflict_on_limit=false => 422), before the reserve stage runs. The
    // concurrent race loser instead reaches reserve_coupon_for_order under the
    // row lock and receives 409 (see the race test).
    let second = checkout(
        &srv,
        &seed.customer_token,
        &format!("glim-second-{tag}"),
        &checkout_body(&seed, Some(&global.code)),
    )
    .await;
    expect_error(
        second,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_USAGE_LIMIT_REACHED",
    )
    .await;

    // Per-user limit: independent of the global cap.
    let user_code = format!("ULIM-{tag}");
    let user = create_coupon(
        &srv,
        token,
        &coupon_request(
            &user_code,
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(50),
            1,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    let first_user = checkout(
        &srv,
        &seed.customer_token,
        &format!("ulim-first-{tag}"),
        &checkout_body(&seed, Some(&user.code)),
    )
    .await;
    assert_eq!(first_user.status(), StatusCode::CREATED);
    let second_user = checkout(
        &srv,
        &seed.customer_token,
        &format!("ulim-second-{tag}"),
        &checkout_body(&seed, Some(&user.code)),
    )
    .await;
    expect_error(
        second_user,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_USER_LIMIT_REACHED",
    )
    .await;
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cpn03_owner_crud_usage_limits_and_delete_semantics() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let token = &seed.owner_token;

    // Create normalizes a lowercase code to uppercase at persistence time.
    let lowercase = format!("m5-crud-{tag}");
    let created = create_coupon(
        &srv,
        token,
        &coupon_request(
            &lowercase,
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(5),
            2,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    assert_eq!(
        created.code,
        format!("M5-CRUD-{}", tag.to_ascii_uppercase())
    );
    assert_eq!(created.usage_count, 0);
    let code = created.code.clone();

    let owner_list = owner_coupons(&srv, token).await;
    assert!(owner_list.iter().any(|c| c["code"] == code));

    // Owner update of pricing fields.
    let updated = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/coupons/{}", created.id)))
        .bearer_auth(token)
        .json(&UpdateCouponRequest {
            discount_type: None,
            discount_value: Some(12_000),
            max_discount_paise: None,
            clear_max_discount: false,
            min_order_paise: Some(1_000),
            max_uses: Some(10),
            clear_max_uses: false,
            max_uses_per_user: Some(3),
            starts_at: None,
            ends_at: None,
            is_active: None,
        })
        .send()
        .await
        .expect("update coupon");
    assert_eq!(updated.status(), StatusCode::OK);
    let updated_dto: CouponDto = updated.json().await.unwrap();
    assert_eq!(updated_dto.discount_value, 12_000);
    assert_eq!(updated_dto.min_order_paise, 1_000);
    assert_eq!(updated_dto.max_uses, Some(10));
    assert_eq!(updated_dto.max_uses_per_user, 3);

    let duplicate = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(&coupon_request(
            &code,
            DiscountType::FlatPaise,
            1_000,
            0,
            None,
            1,
            &now_rfc3339(),
            &plus_days(7),
        ))
        .send()
        .await
        .expect("duplicate coupon code");
    expect_error(duplicate, StatusCode::CONFLICT, "COUPON_CODE_EXISTS").await;

    let missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/coupons/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateCouponRequest {
            discount_type: None,
            discount_value: Some(1),
            max_discount_paise: None,
            clear_max_discount: false,
            min_order_paise: None,
            max_uses: None,
            clear_max_uses: false,
            max_uses_per_user: None,
            starts_at: None,
            ends_at: None,
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing coupon");
    expect_error(missing, StatusCode::NOT_FOUND, "COUPON_NOT_FOUND").await;

    // Live-only malformed timestamp (the pre-DB validator parses RFC3339).
    let mut bad_time = coupon_request(
        &format!("TIME-{tag}"),
        DiscountType::FlatPaise,
        1_000,
        0,
        None,
        1,
        "2026-13-40",
        &plus_days(7),
    );
    bad_time.starts_at = "not-a-timestamp".to_owned();
    let bad_time_resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(&bad_time)
        .send()
        .await
        .expect("malformed timestamp");
    expect_error(bad_time_resp, StatusCode::BAD_REQUEST, "INVALID_TIMESTAMP").await;

    // One real redemption to exercise usage-bound limits and delete-used.
    let placed = checkout(
        &srv,
        &seed.customer_token,
        &format!("crud-used-{tag}"),
        &checkout_body(&seed, Some(&code)),
    )
    .await;
    assert_eq!(placed.status(), StatusCode::CREATED);
    assert_eq!(usage_count(&srv.pool, &code).await, 1);

    let below_usage = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/coupons/{}", created.id)))
        .bearer_auth(token)
        .json(&UpdateCouponRequest {
            discount_type: None,
            discount_value: None,
            max_discount_paise: None,
            clear_max_discount: false,
            min_order_paise: None,
            max_uses: Some(0),
            clear_max_uses: false,
            max_uses_per_user: None,
            starts_at: None,
            ends_at: None,
            is_active: None,
        })
        .send()
        .await
        .expect("max_uses below usage");
    expect_error(below_usage, StatusCode::BAD_REQUEST, "INVALID_MAX_USES").await;

    let at_usage = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/coupons/{}", created.id)))
        .bearer_auth(token)
        .json(&UpdateCouponRequest {
            discount_type: None,
            discount_value: None,
            max_discount_paise: None,
            clear_max_discount: false,
            min_order_paise: None,
            max_uses: Some(1),
            clear_max_uses: false,
            max_uses_per_user: None,
            starts_at: None,
            ends_at: None,
            is_active: None,
        })
        .send()
        .await
        .expect("max_uses equal to usage");
    assert_eq!(at_usage.status(), StatusCode::OK);

    // Delete-used soft-deactivates: the row stays but is hidden from customers
    // and can no longer be redeemed.
    let delete_used = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/coupons/{}", created.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete used coupon");
    assert_eq!(delete_used.status(), StatusCode::NO_CONTENT);
    let owner_list = owner_coupons(&srv, token).await;
    let soft = owner_list
        .iter()
        .find(|c| c["id"] == created.id)
        .expect("used coupon soft-deactivated, not deleted");
    assert_eq!(soft["is_active"], false);
    let list = available(&srv, &seed.customer_token, None).await;
    assert!(
        !list.coupons.iter().any(|c| c.code == code),
        "soft-deactivated coupon must not be publicly available"
    );
    let redeem_again = quote_for_seed(&srv, &seed, Some(&code)).await;
    expect_error(
        redeem_again,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_INACTIVE",
    )
    .await;

    // Delete-unused hard-deletes: the row disappears.
    let unused = create_coupon(
        &srv,
        token,
        &coupon_request(
            &format!("DEL-{tag}"),
            DiscountType::FlatPaise,
            1_000,
            0,
            None,
            1,
            &now_rfc3339(),
            &plus_days(7),
        ),
    )
    .await;
    let delete_unused = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/coupons/{}", unused.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete unused coupon");
    assert_eq!(delete_unused.status(), StatusCode::NO_CONTENT);
    let owner_list = owner_coupons(&srv, token).await;
    assert!(!owner_list.iter().any(|c| c["id"] == unused.id));
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cpn04_concurrent_final_global_use() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // Three independent final-use races with fresh max_uses=1 coupons. The
    // reservation path locks the coupon row FOR UPDATE, but a loser that
    // validates after the winner commits sees 422; a loser that reaches the
    // locked reserve stage sees 409. Both are the same canonical limit code.
    for idx in 0..3 {
        let code = format!("RACE{idx}-{tag}");
        let coupon = create_coupon(
            &srv,
            &seed.owner_token,
            &coupon_request(
                &code,
                DiscountType::FlatPaise,
                10_000,
                0,
                Some(1),
                5,
                &now_rfc3339(),
                &plus_days(7),
            ),
        )
        .await;

        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let mut handles = Vec::new();
        for racer in ["a", "b"] {
            let client = srv.client.clone();
            let base = srv.base_url.clone();
            let token = seed.customer_token.clone();
            let body = checkout_body(&seed, Some(&coupon.code));
            let key = format!("race{idx}-{racer}-{tag}");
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
        let mut loser: Option<(StatusCode, reqwest::Response)> = None;
        let mut all_statuses = Vec::new();
        for handle in handles {
            let (_, status, resp) = handle.await.expect("race task");
            all_statuses.push(status);
            match status {
                StatusCode::CREATED => winners += 1,
                StatusCode::UNPROCESSABLE_ENTITY | StatusCode::CONFLICT => {
                    assert!(loser.is_none(), "race {idx}: at most one loser is expected");
                    loser = Some((status, resp));
                }
                other => panic!("race {idx}: unexpected status {other}"),
            }
        }
        assert_eq!(
            winners, 1,
            "race {idx}: exactly one redemption must succeed, statuses: {all_statuses:?}"
        );
        let (loser_status, loser_response) =
            loser.expect("race loser must be a usage-limit response");
        expect_error(loser_response, loser_status, "COUPON_USAGE_LIMIT_REACHED").await;

        assert_eq!(
            usage_count(&srv.pool, &coupon.code).await,
            1,
            "race {idx}: usage_count must be exactly 1"
        );
        assert_eq!(
            redemptions_for(&srv.pool, &coupon.code).await,
            1,
            "race {idx}: exactly one redemption row"
        );
        assert_eq!(
            reservations_for(&srv.pool, &coupon.code).await,
            1,
            "race {idx}: exactly one reservation row"
        );
        let orders_for_coupon: i64 =
            sqlx::query_scalar("SELECT count(*) FROM orders WHERE coupon_code_snapshot = $1")
                .bind(&coupon.code)
                .fetch_one(&srv.pool)
                .await
                .expect("orders for coupon");
        assert_eq!(
            orders_for_coupon, 1,
            "race {idx}: exactly one order must be created"
        );
        // CPN-05 lifecycle (pending/commit/release semantics) is deliberately
        // not asserted here; only over-redemption invariants are checked.
    }
}
