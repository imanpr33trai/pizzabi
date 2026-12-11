//! M5-T04/T07 Q-3 (owner decision D-03) focused live verification.
//!
//! Both the stateless pricing quote and checkout return the canonical plural
//! 422 CART_ITEMS_UNAVAILABLE. The quote carries the first unavailable item's
//! first issue message plus `issue_code`/`product_id` details; checkout
//! carries the first issue message with an empty details map. These tests
//! prove first-issue selection order (product before crust within an item,
//! first submitted item across items) and that unrelated validation errors
//! are unchanged.
//!
//! Runs against a fresh isolated `pizzora_it_%` PostgreSQL database created
//! by `setup_pool()`; serial execution; no external services.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{CartItemInputDto, PricingQuoteRequest};
use pizzora_core::{DiscountType, FulfillmentType, PaymentMethod};
use pizzora_db::{new_uuid_v4, AddressDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::Value;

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

async fn quote(srv: &TestServer, token: &str, request: &PricingQuoteRequest) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("pricing quote")
}

async fn checkout(
    srv: &TestServer,
    token: &str,
    key: &str,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(token)
        .header("Idempotency-Key", key)
        .json(&pizzora_api::dto::CheckoutRequest {
            items,
            fulfillment_type,
            schedule_type: pizzora_core::ScheduleType::Asap,
            scheduled_slot_id: None,
            address_id: None,
            payment_method: PaymentMethod::Cod,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .expect("checkout request")
}

/// Creates an inactive product (with one active variant) through the owner API
/// and returns (product_id, variant_id, product_name).
async fn create_inactive_product(
    srv: &TestServer,
    token: &str,
    category_id: &str,
    name: &str,
) -> (String, String, String) {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(token)
        .json(&pizzora_api::dto::CreateProductRequest {
            category_id: category_id.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            is_veg: true,
            is_active: false,
            is_taxable: true,
            variants: vec![pizzora_api::dto::CreateVariantRequest {
                size_code: pizzora_core::SizeCode::Medium,
                price_paise: 20_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create inactive product");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let product: Value = resp.json().await.expect("product JSON");
    (
        product["id"].as_str().expect("product id").to_owned(),
        product["variants"][0]["id"]
            .as_str()
            .expect("variant id")
            .to_owned(),
        name.to_owned(),
    )
}

/// Creates an inactive crust through the owner API.
async fn create_inactive_crust(srv: &TestServer, token: &str, name: &str) -> String {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/crusts"))
        .bearer_auth(token)
        .json(&pizzora_api::dto::CreateCrustRequest {
            name: name.to_owned(),
            extra_price_paise: 2_000,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive crust");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let crust: Value = resp.json().await.expect("crust JSON");
    crust["id"].as_str().expect("crust id").to_owned()
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q3_quote_plural_code_message_and_first_issue_details() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let (inactive_product_id, inactive_variant_id, inactive_product_name) =
        create_inactive_product(
            &srv,
            &seed.owner_token,
            &seed.storefront.category.id,
            &format!("Hidden-{tag}"),
        )
        .await;
    let inactive_crust_id =
        create_inactive_crust(&srv, &seed.owner_token, &format!("ThinOff-{tag}")).await;

    // One item carrying TWO unavailable references: an inactive product and an
    // inactive crust. The evaluation pushes the product issue first, so the
    // first unavailable item's first issue is PRODUCT_UNAVAILABLE — proving
    // first-issue selection order within an item.
    let multi_issue_item = CartItemInputDto {
        product_id: inactive_product_id.clone(),
        variant_id: inactive_variant_id.clone(),
        crust_id: inactive_crust_id.clone(),
        ..base_item(&seed.storefront, 1)
    };
    let quote_resp = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: vec![multi_issue_item],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;

    assert_eq!(quote_resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        quote_resp.json().await.expect("error envelope");
    assert_eq!(
        envelope.error.code, "CART_ITEMS_UNAVAILABLE",
        "canonical plural code (D-03)"
    );
    assert_eq!(
        envelope.error.message,
        format!("{inactive_product_name} is currently unavailable."),
        "first issue message names the inactive product (product precedes crust)"
    );
    assert_eq!(
        envelope.error.details.get("issue_code").map(String::as_str),
        Some("PRODUCT_UNAVAILABLE"),
        "issue_code detail carries the first issue's canonical wire name"
    );
    assert_eq!(
        envelope.error.details.get("product_id").map(String::as_str),
        Some(inactive_product_id.as_str()),
        "product_id detail carries the first unavailable item's product"
    );

    // Multi-item first-issue selection: the first submitted unavailable item
    // (the inactive product) wins over a second unavailable item that follows
    // it in the submission order.
    let (second_product_id, second_variant_id, second_product_name) = create_inactive_product(
        &srv,
        &seed.owner_token,
        &seed.storefront.category.id,
        &format!("Hidden2-{tag}"),
    )
    .await;
    let two_unavailable = vec![
        CartItemInputDto {
            product_id: inactive_product_id.clone(),
            variant_id: inactive_variant_id.clone(),
            crust_id: inactive_crust_id.clone(),
            ..base_item(&seed.storefront, 1)
        },
        CartItemInputDto {
            product_id: second_product_id.clone(),
            variant_id: second_variant_id.clone(),
            crust_id: seed.storefront.crust.id.clone(),
            ..base_item(&seed.storefront, 1)
        },
    ];
    let first_wins = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_unavailable,
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    assert_eq!(first_wins.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        first_wins.json().await.expect("error envelope");
    assert_eq!(envelope.error.code, "CART_ITEMS_UNAVAILABLE");
    assert_eq!(
        envelope.error.message,
        format!("{inactive_product_name} is currently unavailable."),
        "the first submitted unavailable item selects the issue"
    );
    assert_eq!(
        envelope.error.details.get("product_id").map(String::as_str),
        Some(inactive_product_id.as_str()),
        "product_id detail references the first submitted unavailable item, not {second_product_name}"
    );
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q3_checkout_plural_code_message_no_details() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let (inactive_product_id, inactive_variant_id, inactive_product_name) =
        create_inactive_product(
            &srv,
            &seed.owner_token,
            &seed.storefront.category.id,
            &format!("Hidden-{tag}"),
        )
        .await;

    let unavailable_item = CartItemInputDto {
        product_id: inactive_product_id.clone(),
        variant_id: inactive_variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        ..base_item(&seed.storefront, 1)
    };
    let resp = checkout(
        &srv,
        &seed.customer_token,
        &format!("q3-checkout-{tag}"),
        vec![unavailable_item],
        FulfillmentType::Delivery,
    )
    .await;

    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let envelope: pizzora_api::error::ApiErrorEnvelope = resp.json().await.expect("error envelope");
    assert_eq!(
        envelope.error.code, "CART_ITEMS_UNAVAILABLE",
        "canonical plural code (D-03)"
    );
    assert_eq!(
        envelope.error.message,
        format!("{inactive_product_name} is currently unavailable."),
        "first issue message; no invented checkout fields"
    );
    assert!(
        envelope.error.details.is_empty(),
        "checkout carries no issue details (D-03 approved detail set)"
    );
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_q3_other_validation_errors_unchanged() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let two_units = vec![base_item(&seed.storefront, 2)];

    // ZONE_UNSERVICEABLE is unchanged on the quote path.
    let unserviceable = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: Some("560099".to_owned()),
            coupon_code: None,
        },
    )
    .await;
    assert_eq!(unserviceable.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        unserviceable.json().await.expect("error envelope");
    assert_eq!(envelope.error.code, "ZONE_UNSERVICEABLE");
    assert_eq!(
        envelope.error.details.get("pincode").map(String::as_str),
        Some("560099"),
        "zone detail preserved"
    );

    // ADDRESS_NOT_FOUND is unchanged on the quote path.
    let missing_address = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(new_uuid_v4().to_string()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    assert_eq!(missing_address.status(), StatusCode::NOT_FOUND);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        missing_address.json().await.expect("error envelope");
    assert_eq!(envelope.error.code, "ADDRESS_NOT_FOUND");

    // COUPON_EXPIRED is unchanged on the quote path.
    let expired_code = format!("Q3EXP-{tag}");
    let coupon_resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(&seed.owner_token)
        .json(&CreateCouponRequest {
            code: expired_code.clone(),
            discount_type: DiscountType::FlatPaise,
            discount_value: 10_000,
            max_discount_paise: None,
            min_order_paise: 0,
            max_uses: Some(5),
            max_uses_per_user: 5,
            starts_at: "2020-01-01T00:00:00Z".to_owned(),
            ends_at: "2021-01-01T00:00:00Z".to_owned(),
            is_active: true,
        })
        .send()
        .await
        .expect("create expired coupon");
    assert_eq!(coupon_resp.status(), StatusCode::CREATED);
    let expired = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: Some(expired_code),
        },
    )
    .await;
    assert_eq!(expired.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        expired.json().await.expect("error envelope");
    assert_eq!(envelope.error.code, "COUPON_EXPIRED");

    // FORBIDDEN on a foreign delivery address is unchanged on the quote path.
    let (_, _, other_customer) = srv.register_and_verify_customer(&format!("{tag}-b")).await;
    let foreign_address: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&other_customer.access_token)
        .json(&UpsertAddressRequest {
            label: "Home".to_owned(),
            line1: "Other Street".to_owned(),
            line2: None,
            landmark: None,
            pincode: PINCODE.to_owned(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .expect("create foreign address")
        .json()
        .await
        .expect("AddressDto");
    let forbidden = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units,
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(foreign_address.id),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
    let envelope: pizzora_api::error::ApiErrorEnvelope =
        forbidden.json().await.expect("error envelope");
    assert_eq!(envelope.error.code, "FORBIDDEN");
}
