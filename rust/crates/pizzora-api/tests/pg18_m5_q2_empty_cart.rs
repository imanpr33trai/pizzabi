//! Q-2 live empty-quote boundary verification.
//!
//! Uses one fresh disposable `pizzora_it_%` database and the real HTTP router.
//! Empty quote input is rejected with the canonical Kotlin envelope; nonempty
//! quote behavior and the separate empty cart-validation contract are preserved.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CartResponseDto, PricingQuoteRequest, PricingQuoteResponse,
    ValidateCartRequest,
};
use pizzora_core::FulfillmentType;
use pizzora_db::{new_uuid_v4, AddressDto, UpsertAddressRequest};
use reqwest::StatusCode;

const PINCODE: &str = "560001";
const EMPTY_QUOTE_MESSAGE: &str = "At least one cart item is required for a pricing quote.";

struct Seed {
    storefront: SeededStorefront,
    customer_token: String,
    address_id: String,
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;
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
        customer_token: customer.access_token,
        address_id: address.id,
    }
}

fn one_item(seed: &Seed) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: seed.storefront.variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
        topping_ids: vec![seed.storefront.topping.id.clone()],
        quantity: 1,
        client_unit_price_paise: None,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    }
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_q2_empty_quote_rejected_and_cart_validate_stays_empty() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    // The guard precedes zone/address resolution: even a nonexistent address
    // cannot mask the canonical empty-list response.
    let empty_quote = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&PricingQuoteRequest {
            items: vec![],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(new_uuid_v4().to_string()),
            pincode: None,
            coupon_code: None,
        })
        .send()
        .await
        .expect("empty pricing quote");
    assert_eq!(empty_quote.status(), StatusCode::BAD_REQUEST);
    let envelope: pizzora_api::error::ApiErrorEnvelope = empty_quote
        .json()
        .await
        .expect("empty-quote error envelope");
    assert_eq!(envelope.error.code, "EMPTY_CART");
    assert_eq!(envelope.error.message, EMPTY_QUOTE_MESSAGE);
    assert!(envelope.error.details.is_empty());
    assert!(!envelope.correlation_id.is_empty());
    assert!(!envelope.timestamp.is_empty());

    // One ordinary delivery item retains the existing nonempty quote and Q-1
    // behavior: subtotal 40000, tax 2000, fee 4000, total 46000.
    let quote_response = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&PricingQuoteRequest {
            items: vec![one_item(&seed)],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        })
        .send()
        .await
        .expect("one-item pricing quote");
    let status = quote_response.status();
    let body = quote_response.text().await.expect("one-item quote body");
    assert_eq!(status, StatusCode::OK, "one-item quote body: {body}");
    let quote: PricingQuoteResponse = serde_json::from_str(&body).expect("PricingQuoteResponse");
    assert_eq!(quote.items.len(), 1);
    assert_eq!(quote.breakdown.subtotal_paise, 40_000);
    assert_eq!(quote.breakdown.discount_paise, 0);
    assert_eq!(quote.breakdown.tax_paise, 2_000);
    assert_eq!(quote.breakdown.delivery_fee_paise, 4_000);
    assert_eq!(quote.breakdown.total_paise, 46_000);
    assert!(quote.delivery_zone.is_some());

    // Empty cart validation remains a separate canonical 200 response and does
    // not inherit the quote-only EMPTY_CART guard or persist a cart.
    let validate_response = srv
        .client
        .post(srv.url("/api/v1/cart/validate"))
        .bearer_auth(&seed.customer_token)
        .json(&ValidateCartRequest { items: vec![] })
        .send()
        .await
        .expect("empty cart validation");
    assert_eq!(validate_response.status(), StatusCode::OK);
    let validated: CartResponseDto = validate_response.json().await.expect("CartResponseDto");
    assert!(validated.cart_id.is_none());
    assert!(validated.items.is_empty());
    assert_eq!(validated.subtotal_paise, 0);
    assert_eq!(validated.total_item_count, 0);
    assert!(validated.all_available);
    assert_eq!(validated.unavailable_count, 0);

    let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM carts")
        .fetch_one(&srv.pool)
        .await
        .expect("cart count");
    assert_eq!(cart_count, 0);
    let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&srv.pool)
        .await
        .expect("order count");
    assert_eq!(order_count, 0);
}
