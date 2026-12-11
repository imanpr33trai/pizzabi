//! M5-T02/T03/T04/T07 B-20.1 (owner decision D-04A) live four-entry-point matrix.
//!
//! The Rust-only exact left/right array-equality rejection for ACTIVE
//! half-and-half configs is removed. Custom config-owned half selections that
//! differ from the preset arrays are accepted when canonical rules allow them
//! (reordered/subset arrays and product-allowed toppings outside the preset).
//! Wrong-product configs still return HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT;
//! inactive configs retain the B-20.2 behavior (soft 200 issue on direct
//! validate and direct 400 HALF_AND_HALF_UNAVAILABLE on hard replace/quote/
//! checkout). Per-half limits, overlap, distinct-count, and topping-membership
//! behavior are unchanged; no compatibility flag and no migration.
//!
//! Recorded mapping gap (not fixed here): on the hard replace path,
//! HalfAndHalfToppingLimitExceeded and HalfAndHalfLeftRightOverlap currently
//! fall through `From<DomainError> for ApiError`'s catch-all arm and surface
//! as 400 VALIDATION_ERROR, while the direct validate path returns the
//! specific canonical issue codes. This is a pre-existing mapping divergence
//! outside B-20.1's scope and is recorded in the implementation report.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CartResponseDto, CheckoutRequest, CheckoutResponse, CreateProductRequest,
    CreateVariantRequest, PricingQuoteRequest, PricingQuoteResponse, ProductDto,
    ReplaceCartRequest, ToppingDto, ValidateCartRequest,
};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType, SizeCode};
use pizzora_db::{new_uuid_v4, AddressDto, UpsertAddressRequest};
use reqwest::StatusCode;
use uuid::Uuid;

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

fn base_item(storefront: &SeededStorefront, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: storefront.product.id.clone(),
        variant_id: storefront.variant_id.clone(),
        crust_id: storefront.crust.id.clone(),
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

async fn create_second_topping(srv: &TestServer, token: &str, tag: &str) -> ToppingDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(token)
        .json(&pizzora_api::dto::CreateToppingRequest {
            name: format!("Prosciutto-{tag}"),
            is_veg: false,
            extra_price_paise: 9_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create second topping");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("ToppingDto")
}

/// Attach three toppings to the seeded product and create one active and one
/// inactive half-and-half config, both with left=[A], right=[B], surcharge 4000.
async fn seed_half_configs(
    pool: &sqlx::PgPool,
    product_id: &str,
    a: &str,
    b: &str,
    c: &str,
    tag: &str,
) -> (Uuid, Uuid) {
    let product = Uuid::parse_str(product_id).expect("product uuid");
    for topping in [a, b, c] {
        let topping_uuid = Uuid::parse_str(topping).expect("topping uuid");
        sqlx::query("INSERT INTO product_toppings (product_id, topping_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(product)
            .bind(topping_uuid)
            .execute(pool)
            .await
            .expect("attach topping to product");
    }
    let active_id = new_uuid_v4();
    let inactive_id = new_uuid_v4();
    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs
            (id, product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise, is_active)
        VALUES
            ($1, $2, $3, $4::jsonb, $5::jsonb, 4000, TRUE),
            ($6, $2, $7, $4::jsonb, $5::jsonb, 4000, FALSE)
        "#,
    )
    .bind(active_id)
    .bind(product)
    .bind(format!("Split-{tag}"))
    .bind(serde_json::json!([a]).to_string())
    .bind(serde_json::json!([b]).to_string())
    .bind(inactive_id)
    .bind(format!("SplitOff-{tag}"))
    .execute(pool)
    .await
    .expect("seed half-and-half configs");
    (active_id, inactive_id)
}

fn half_item(
    storefront: &SeededStorefront,
    config_id: Uuid,
    left: Vec<String>,
    right: Vec<String>,
) -> CartItemInputDto {
    CartItemInputDto {
        half_and_half_config_id: Some(config_id.to_string()),
        half_and_half_left_topping_ids: left,
        half_and_half_right_topping_ids: right,
        ..base_item(storefront, 1)
    }
}

async fn put_cart(
    srv: &TestServer,
    token: &str,
    items: Vec<CartItemInputDto>,
) -> reqwest::Response {
    srv.client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .json(&ReplaceCartRequest { items })
        .send()
        .await
        .expect("cart PUT")
}

async fn put_cart_ok(
    srv: &TestServer,
    token: &str,
    items: Vec<CartItemInputDto>,
) -> CartResponseDto {
    let resp = put_cart(srv, token, items).await;
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("CartResponseDto")
}

async fn validate(srv: &TestServer, token: &str, items: Vec<CartItemInputDto>) -> CartResponseDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/cart/validate"))
        .bearer_auth(token)
        .json(&ValidateCartRequest { items })
        .send()
        .await
        .expect("cart validate");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("CartResponseDto")
}

async fn quote(srv: &TestServer, token: &str, request: &PricingQuoteRequest) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("pricing quote")
}

async fn quote_ok(
    srv: &TestServer,
    token: &str,
    request: &PricingQuoteRequest,
) -> PricingQuoteResponse {
    let resp = quote(srv, token, request).await;
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("PricingQuoteResponse")
}

fn quote_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    pincode: Option<String>,
) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items,
        fulfillment_type,
        address_id: Some(seed.address_id.clone()),
        pincode,
        coupon_code: None,
    }
}

async fn checkout(
    srv: &TestServer,
    token: &str,
    address_id: &str,
    key: &str,
    items: Vec<CartItemInputDto>,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(token)
        .header("Idempotency-Key", key)
        .json(&CheckoutRequest {
            items,
            fulfillment_type: FulfillmentType::Delivery,
            schedule_type: ScheduleType::Asap,
            scheduled_slot_id: None,
            address_id: Some(address_id.to_owned()),
            payment_method: PaymentMethod::Cod,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .expect("checkout request")
}

/// Creates a second active product (with one active variant) used to prove the
/// wrong-product ownership error.
async fn create_other_product(
    srv: &TestServer,
    token: &str,
    category_id: &str,
    tag: &str,
) -> ProductDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(token)
        .json(&CreateProductRequest {
            category_id: category_id.to_owned(),
            name: format!("Other-{tag}"),
            description: String::new(),
            is_veg: true,
            is_active: true,
            is_taxable: true,
            variants: vec![CreateVariantRequest {
                size_code: SizeCode::Medium,
                price_paise: 10_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create other product");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("ProductDto")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b201_custom_config_owned_selection_accepted_all_four_paths() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let second = create_second_topping(&srv, &seed.owner_token, tag).await;
    // Third topping attached to the product but absent from the config's
    // preset arrays: proves outside-the-preset acceptance where applicable.
    let third = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Truffle-{tag}"),
                is_veg: true,
                extra_price_paise: 9_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create third topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        topping
    };
    let (active_config, _inactive) = seed_half_configs(
        &srv.pool,
        &seed.storefront.product.id,
        &seed.storefront.topping.id,
        &second.id,
        &third.id,
        tag,
    )
    .await;

    // Custom selection: left=[third] (outside the preset), right=[A] (subset
    // of the preset's right side but reordered semantics — the config's left
    // is [A], right is [B]). Both halves differ from the config's arrays and
    // are canonical-allowed (active, product-owned, toppings attached).
    let custom = half_item(
        &seed.storefront,
        active_config,
        vec![third.id.clone()],
        vec![seed.storefront.topping.id.clone()],
    );
    // left_base = 30000 + 5000 + 9000 = 44000; right_base = 40000;
    // average = (44000 + 40000 + 1) / 2 = 42000; surcharge 4000 -> unit 46000.
    let expected_subtotal = 46_000;

    // ---- Cart replace (hard write) ----
    let replaced = put_cart_ok(&srv, &seed.customer_token, vec![custom.clone()]).await;
    assert!(replaced.all_available);
    assert_eq!(replaced.unavailable_count, 0);
    assert_eq!(replaced.items.len(), 1);
    assert!(replaced.items[0].is_available);
    assert_eq!(replaced.items[0].unit_price_paise, expected_subtotal);
    assert_eq!(replaced.items[0].line_total_paise, expected_subtotal);
    assert_eq!(replaced.subtotal_paise, expected_subtotal);
    let half_view = replaced.items[0]
        .half_and_half
        .as_ref()
        .expect("half-and-half view");
    assert_eq!(half_view.half_and_half_surcharge_paise, 4_000);
    assert_eq!(
        half_view.left_topping_ids,
        vec![third.id.clone()],
        "custom left side (outside the preset) is preserved"
    );
    assert_eq!(
        half_view.right_topping_ids,
        vec![seed.storefront.topping.id.clone()],
        "custom right side is preserved"
    );

    // ---- Direct validate (soft path) ----
    let validated = validate(&srv, &seed.customer_token, vec![custom.clone()]).await;
    assert!(validated.all_available);
    assert_eq!(validated.unavailable_count, 0);
    assert_eq!(validated.subtotal_paise, expected_subtotal);
    assert!(validated.items[0].is_available);
    assert!(validated.items[0].issues.is_empty());
    assert!(validated.cart_id.is_none(), "validate stays read-only");

    // ---- Pricing quote ----
    let quoted = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            vec![custom.clone()],
            FulfillmentType::Delivery,
            Some(PINCODE.to_owned()),
        ),
    )
    .await;
    assert_eq!(quoted.breakdown.subtotal_paise, expected_subtotal);
    assert_eq!(quoted.breakdown.delivery_fee_paise, 4_000);
    // 46000 * 500 bps = 2300 paise (rounds down from 2300.5).
    assert_eq!(quoted.breakdown.tax_paise, 2_300);
    assert_eq!(
        quoted.breakdown.total_paise,
        expected_subtotal + 4_000 + 2_300
    );
    assert_eq!(quoted.breakdown.gst_bps, 500);

    // ---- Checkout ----
    let placed = checkout(
        &srv,
        &seed.customer_token,
        &seed.address_id,
        &format!("b201-custom-{tag}"),
        vec![custom.clone()],
    )
    .await;
    assert_eq!(placed.status(), StatusCode::CREATED);
    let order: CheckoutResponse = placed.json().await.expect("CheckoutResponse");
    assert!(!order.idempotent_replay);
    assert_eq!(order.order.subtotal_paise, expected_subtotal);
    assert_eq!(order.order.total_paise, expected_subtotal + 4_000 + 2_300);
    assert_eq!(order.order.items.len(), 1);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b201_wrong_product_and_inactive_config_canonical_errors() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let second = create_second_topping(&srv, &seed.owner_token, tag).await;
    let third = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Truffle-{tag}"),
                is_veg: true,
                extra_price_paise: 9_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create third topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        topping
    };
    let (active_config, inactive_config) = seed_half_configs(
        &srv.pool,
        &seed.storefront.product.id,
        &seed.storefront.topping.id,
        &second.id,
        &third.id,
        tag,
    )
    .await;
    let other =
        create_other_product(&srv, &seed.owner_token, &seed.storefront.category.id, tag).await;

    // Wrong product: the config belongs to the seeded product, but the item
    // references the other product -> HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT on
    // all four entry points.
    let wrong_item = CartItemInputDto {
        product_id: other.id.clone(),
        variant_id: other.variants[0].id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        half_and_half_config_id: Some(active_config.to_string()),
        half_and_half_left_topping_ids: vec![third.id.clone()],
        half_and_half_right_topping_ids: vec![seed.storefront.topping.id.clone()],
        ..base_item(&seed.storefront, 1)
    };

    let replace_resp = put_cart(&srv, &seed.customer_token, vec![wrong_item.clone()]).await;
    expect_error(
        replace_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
    )
    .await;

    let validate_resp = srv
        .client
        .post(srv.url("/api/v1/cart/validate"))
        .bearer_auth(&seed.customer_token)
        .json(&ValidateCartRequest {
            items: vec![wrong_item.clone()],
        })
        .send()
        .await
        .expect("validate wrong product");
    expect_error(
        validate_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
    )
    .await;

    let quote_resp = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            vec![wrong_item.clone()],
            FulfillmentType::Delivery,
            Some(PINCODE.to_owned()),
        ),
    )
    .await;
    expect_error(
        quote_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
    )
    .await;

    let checkout_resp = checkout(
        &srv,
        &seed.customer_token,
        &seed.address_id,
        &format!("b201-wrong-{tag}"),
        vec![wrong_item.clone()],
    )
    .await;
    expect_error(
        checkout_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
    )
    .await;

    // Inactive config: direct validate returns a 200 soft issue, while the
    // hard replace/quote/checkout paths return direct 400
    // HALF_AND_HALF_UNAVAILABLE (B-20.2 behavior preserved).
    let inactive_item = half_item(
        &seed.storefront,
        inactive_config,
        vec![third.id.clone()],
        vec![seed.storefront.topping.id.clone()],
    );

    let validated = validate(&srv, &seed.customer_token, vec![inactive_item.clone()]).await;
    assert!(!validated.all_available);
    assert_eq!(validated.unavailable_count, 1);
    assert_eq!(validated.subtotal_paise, 0);
    assert!(validated.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "HALF_AND_HALF_UNAVAILABLE"));
    assert!(validated.cart_id.is_none());

    let replace_resp = put_cart(&srv, &seed.customer_token, vec![inactive_item.clone()]).await;
    expect_error(
        replace_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_UNAVAILABLE",
    )
    .await;

    let quote_resp = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            vec![inactive_item.clone()],
            FulfillmentType::Delivery,
            Some(PINCODE.to_owned()),
        ),
    )
    .await;
    expect_error(
        quote_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_UNAVAILABLE",
    )
    .await;

    let checkout_resp = checkout(
        &srv,
        &seed.customer_token,
        &seed.address_id,
        &format!("b201-inactive-{tag}"),
        vec![inactive_item.clone()],
    )
    .await;
    expect_error(
        checkout_resp,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_UNAVAILABLE",
    )
    .await;
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b201_half_limits_overlap_distinct_and_membership_unchanged() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let second = create_second_topping(&srv, &seed.owner_token, tag).await;
    let third = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Truffle-{tag}"),
                is_veg: true,
                extra_price_paise: 9_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create third topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        topping
    };
    let (active_config, _inactive) = seed_half_configs(
        &srv.pool,
        &seed.storefront.product.id,
        &seed.storefront.topping.id,
        &second.id,
        &third.id,
        tag,
    )
    .await;

    // ---- Per-half limit exceeded: the evaluator counts DISTINCT toppings on
    // a side. Eleven distinct attached toppings on the left with a different
    // attached topping on the right avoids overlap and the distinct-count
    // limit, so the per-half rule fires alone.
    let mut per_half_left: Vec<String> = Vec::new();
    for (i, name) in [
        seed.storefront.topping.id.clone(),
        second.id.clone(),
        third.id.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        per_half_left.push(name);
        let _ = i;
    }
    // Nine more distinct toppings through the owner API (all attached).
    for i in 0..8 {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("PerHalf-{i}-{tag}"),
                is_veg: true,
                extra_price_paise: 1_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create per-half topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        per_half_left.push(topping.id);
    }
    // A dedicated right-side topping (not in the left set) keeps overlap and
    // the distinct-count limit from firing.
    let right_side: ToppingDto = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("RightSide-{tag}"),
                is_veg: true,
                extra_price_paise: 500,
                is_active: true,
            })
            .send()
            .await
            .expect("create right-side topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        resp.json().await.unwrap()
    };
    for tid in per_half_left
        .iter()
        .skip(3)
        .chain(std::iter::once(&right_side.id))
    {
        let product = Uuid::parse_str(&seed.storefront.product.id).expect("product uuid");
        let tid_uuid = Uuid::parse_str(tid).expect("topping uuid");
        sqlx::query("INSERT INTO product_toppings (product_id, topping_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(product)
            .bind(tid_uuid)
            .execute(&srv.pool)
            .await
            .expect("attach per-half topping");
    }
    let too_many_left = half_item(
        &seed.storefront,
        active_config,
        per_half_left.clone(),
        vec![right_side.id.clone()],
    );
    // MAX_HALF_AND_HALF_TOPPINGS_PER_HALF = 10; eleven DISTINCT left toppings exceeds it.
    let validated = validate(&srv, &seed.customer_token, vec![too_many_left.clone()]).await;
    assert!(!validated.all_available);
    assert!(validated.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED"));
    let replace_resp = put_cart(&srv, &seed.customer_token, vec![too_many_left.clone()]).await;
    expect_error(replace_resp, StatusCode::BAD_REQUEST, "VALIDATION_ERROR").await;

    // ---- Left/right overlap: a topping appears on both halves.
    let overlapping = half_item(
        &seed.storefront,
        active_config,
        vec![seed.storefront.topping.id.clone()],
        vec![seed.storefront.topping.id.clone()],
    );
    let validated = validate(&srv, &seed.customer_token, vec![overlapping.clone()]).await;
    assert!(!validated.all_available);
    assert!(validated.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "HALF_AND_HALF_LEFT_RIGHT_OVERLAP"));
    let replace_resp = put_cart(&srv, &seed.customer_token, vec![overlapping.clone()]).await;
    expect_error(replace_resp, StatusCode::BAD_REQUEST, "VALIDATION_ERROR").await;

    // ---- Distinct-count limit exceeded (>15 distinct toppings across halves):
    // use only real, attached toppings so membership is not the trigger. The
    // evaluator counts distinct IDs across both halves; 16 distinct on the
    // left exceeds the 15-topping total (and also exceeds the per-half limit,
    // which shares the same wire code — documented in the report).
    let mut distinct_toppings: Vec<String> = vec![
        seed.storefront.topping.id.clone(),
        second.id.clone(),
        third.id.clone(),
    ];
    for i in 0..13 {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Bulk-{i}-{tag}"),
                is_veg: true,
                extra_price_paise: 1_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create bulk topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        distinct_toppings.push(topping.id);
    }
    for tid in distinct_toppings.iter().skip(3) {
        let product = Uuid::parse_str(&seed.storefront.product.id).expect("product uuid");
        let tid_uuid = Uuid::parse_str(tid).expect("topping uuid");
        sqlx::query("INSERT INTO product_toppings (product_id, topping_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(product)
            .bind(tid_uuid)
            .execute(&srv.pool)
            .await
            .expect("attach bulk topping");
    }
    let distinct_item = CartItemInputDto {
        half_and_half_config_id: Some(active_config.to_string()),
        half_and_half_left_topping_ids: distinct_toppings.clone(),
        half_and_half_right_topping_ids: Vec::new(),
        ..base_item(&seed.storefront, 1)
    };
    let validated = validate(&srv, &seed.customer_token, vec![distinct_item.clone()]).await;
    assert!(!validated.all_available);
    assert!(validated.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED"));
    let replace_resp = put_cart(&srv, &seed.customer_token, vec![distinct_item.clone()]).await;
    expect_error(replace_resp, StatusCode::BAD_REQUEST, "VALIDATION_ERROR").await;

    // ---- Topping membership violation: a topping not attached to the product
    // is rejected on both paths (soft issue and hard 400 TOPPING_UNAVAILABLE).
    let unattached = create_second_topping(&srv, &seed.owner_token, &format!("free-{tag}")).await;
    let membership_item = CartItemInputDto {
        half_and_half_config_id: Some(active_config.to_string()),
        half_and_half_left_topping_ids: vec![unattached.id.clone()],
        half_and_half_right_topping_ids: vec![seed.storefront.topping.id.clone()],
        ..base_item(&seed.storefront, 1)
    };
    let validated = validate(&srv, &seed.customer_token, vec![membership_item.clone()]).await;
    assert!(!validated.all_available);
    assert!(validated.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "TOPPING_UNAVAILABLE"));
    let replace_resp = put_cart(&srv, &seed.customer_token, vec![membership_item.clone()]).await;
    expect_error(replace_resp, StatusCode::BAD_REQUEST, "TOPPING_UNAVAILABLE").await;
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b201_exact_preset_config_control_succeeds() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let second = create_second_topping(&srv, &seed.owner_token, tag).await;
    let third = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Truffle-{tag}"),
                is_veg: true,
                extra_price_paise: 9_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create third topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        topping
    };
    let (active_config, _inactive) = seed_half_configs(
        &srv.pool,
        &seed.storefront.product.id,
        &seed.storefront.topping.id,
        &second.id,
        &third.id,
        tag,
    )
    .await;

    // Exact preset arrays: left=[A], right=[B] exactly as configured.
    let exact = half_item(
        &seed.storefront,
        active_config,
        vec![seed.storefront.topping.id.clone()],
        vec![second.id.clone()],
    );
    let replaced = put_cart_ok(&srv, &seed.customer_token, vec![exact.clone()]).await;
    assert!(replaced.all_available);
    assert_eq!(replaced.subtotal_paise, 46_000);
    assert_eq!(replaced.items.len(), 1);
    assert_eq!(replaced.items[0].unit_price_paise, 46_000);

    let quoted = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            vec![exact.clone()],
            FulfillmentType::Delivery,
            Some(PINCODE.to_owned()),
        ),
    )
    .await;
    assert_eq!(quoted.breakdown.subtotal_paise, 46_000);
    assert_eq!(quoted.breakdown.total_paise, 46_000 + 4_000 + 2_300);

    let placed = checkout(
        &srv,
        &seed.customer_token,
        &seed.address_id,
        &format!("b201-exact-{tag}"),
        vec![exact.clone()],
    )
    .await;
    assert_eq!(placed.status(), StatusCode::CREATED);
}
