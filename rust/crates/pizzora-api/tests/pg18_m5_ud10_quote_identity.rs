//! M5 UD-10 (Option D) live quote-identity verification.
//!
//! Every ignored test runs against a fresh isolated `pizzora_it_%` PostgreSQL
//! database and drives the real HTTP router serially. The suite proves the
//! approved UD-10 contract (scoped plan 2026-12-14, all six parameters):
//! every 200 quote carries the opaque `qz1` HMAC identity; checkout verifies
//! an optional `X-Quote-Token` after the idempotency replay check and before
//! any write; malformed/foreign tokens are 400 QUOTE_INVALID; expired,
//! cart-mismatched, or item-set-mismatched tokens are 409 QUOTE_STALE with a
//! fresh quote embedded and zero order/payment/coupon/slot/inventory residue;
//! the embedded fresh quote is itself usable; legacy no-token checkout and
//! idempotent replay behavior are unchanged.
//!
//! The stale-token cases mint locally signed tokens with the dev-default
//! `jwt_secret` (the TestServer runs without `JWT_SECRET`, so config falls
//! back to `pizzora_config::DEV_DEFAULT_JWT_SECRET`); the server-side TTL is
//! exercised at its boundary rather than by wall-clock waiting.

mod common;

use base64::Engine as _;
use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use hmac::{Hmac, Mac};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, PricingQuoteRequest, PricingQuoteResponse,
    ReplaceCartRequest,
};
use pizzora_config::DEV_DEFAULT_JWT_SECRET;
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::{json, Value};
use sha2::Sha256;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

const PINCODE: &str = "560001";
const HMAC_SECRET: &str = DEV_DEFAULT_JWT_SECRET;

struct Seed {
    storefront: SeededStorefront,
    customer_token: String,
    customer_id: Uuid,
    address_id: String,
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, PINCODE).await;
    let address: pizzora_db::AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&customer.access_token)
        .json(&pizzora_db::UpsertAddressRequest {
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
        customer_token: customer.access_token,
        customer_id,
        address_id: address.id,
    }
}

fn cart_item(seed: &Seed, quantity: i32) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: seed.storefront.product.id.clone(),
        variant_id: seed.storefront.variant_id.clone(),
        crust_id: seed.storefront.crust.id.clone(),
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

fn quote_request(seed: &Seed, items: Vec<CartItemInputDto>) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items,
        fulfillment_type: FulfillmentType::Delivery,
        address_id: Some(seed.address_id.clone()),
        pincode: None,
        coupon_code: None,
    }
}

fn checkout_request(seed: &Seed, items: Vec<CartItemInputDto>) -> CheckoutRequest {
    CheckoutRequest {
        items,
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code: None,
        clear_cart: false,
    }
}

async fn quote_ok(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
) -> PricingQuoteResponse {
    let resp = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(seed, items))
        .send()
        .await
        .expect("pricing quote request");
    let status = resp.status();
    let body = resp.text().await.expect("quote body");
    assert_eq!(status, StatusCode::OK, "quote body: {body}");
    let quote: PricingQuoteResponse = serde_json::from_str(&body).expect("PricingQuoteResponse");
    let identity = &quote.quote_identity;
    assert!(
        identity.quote_id.starts_with("qz1."),
        "quote_id must be the opaque qz1 token: {identity:?}"
    );
    assert_eq!(
        identity.payload_hash.len(),
        64,
        "payload_hash is hex sha256"
    );
    assert!(identity
        .issued_at
        .parse::<chrono::DateTime<chrono::Utc>>()
        .is_ok());
    assert!(identity
        .expires_at
        .parse::<chrono::DateTime<chrono::Utc>>()
        .is_ok());
    quote
}

async fn checkout_raw(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    idempotency_key: &str,
    quote_token: Option<&str>,
) -> reqwest::Response {
    let mut req = srv
        .client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", idempotency_key);
    if let Some(token) = quote_token {
        req = req.header("X-Quote-Token", token);
    }
    req.json(&checkout_request(seed, items))
        .send()
        .await
        .expect("checkout request")
}

/// Assert the canonical error envelope and return the parsed body.
async fn expect_error(resp: reqwest::Response, status: StatusCode, code: &str) -> Value {
    let actual = resp.status();
    let body = resp.bytes().await.expect("error body");
    let envelope: Value = serde_json::from_slice(&body).unwrap_or_else(|err| {
        panic!(
            "expected {status} {code} envelope, got {actual}: {} ({err})",
            String::from_utf8_lossy(&body)
        )
    });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope}");
    assert_eq!(envelope["error"]["code"], code, "envelope: {envelope}");
    envelope
}

async fn count_scalar(pool: &PgPool, sql: &str, customer_id: Uuid) -> i64 {
    let row = sqlx::query(sql)
        .bind(customer_id)
        .fetch_one(pool)
        .await
        .expect("count query");
    row.try_get::<i64, _>(0).expect("count scalar")
}

/// Zero residue: no orders, payments, coupon redemptions, slot reservations,
/// or inventory reservations for the customer after a rejected checkout.
async fn assert_no_residue(pool: &PgPool, customer_id: Uuid) {
    assert_eq!(
        count_scalar(
            pool,
            "SELECT count(*) FROM orders WHERE customer_id = $1",
            customer_id
        )
        .await,
        0,
        "no order rows may exist"
    );
    assert_eq!(
        count_scalar(
            pool,
            "SELECT count(*) FROM payments p JOIN orders o ON o.id = p.order_id WHERE o.customer_id = $1",
            customer_id
        )
        .await,
        0,
        "no payment rows may exist"
    );
    assert_eq!(
        count_scalar(
            pool,
            "SELECT count(*) FROM coupon_redemptions WHERE user_id = $1",
            customer_id
        )
        .await,
        0,
        "no coupon redemptions may exist"
    );
    assert_eq!(
        count_scalar(
            pool,
            "SELECT count(*) FROM scheduled_slot_reservations r JOIN orders o ON o.id = r.order_id WHERE o.customer_id = $1",
            customer_id
        )
        .await,
        0,
        "no slot reservations may exist"
    );
    assert_eq!(
        count_scalar(
            pool,
            "SELECT count(*) FROM inventory_reservations r JOIN orders o ON o.id = r.order_id WHERE o.customer_id = $1",
            customer_id
        )
        .await,
        0,
        "no inventory reservations may exist"
    );
}

/// Mint a locally signed `qz1` token. The test server runs with the dev
/// default `jwt_secret`, so these tokens are server-verifiable.
fn mint_token(sub: Uuid, ph: &str, cfp: &str, iat: i64, exp: i64) -> String {
    let payload =
        json!({"v": 1, "sub": sub.to_string(), "ph": ph, "cfp": cfp, "iat": iat, "exp": exp});
    let payload_bytes = serde_json::to_vec(&payload).expect("payload json");
    let mut mac = Hmac::<Sha256>::new_from_slice(HMAC_SECRET.as_bytes()).expect("hmac key");
    mac.update(b"qz1.");
    mac.update(&payload_bytes);
    let tag = mac.finalize().into_bytes();
    format!(
        "qz1.{}.{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&payload_bytes),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(tag)
    )
}

async fn replace_cart(srv: &TestServer, seed: &Seed, items: Vec<CartItemInputDto>) {
    let resp = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .json(&ReplaceCartRequest { items })
        .send()
        .await
        .expect("replace cart request");
    assert_eq!(resp.status(), StatusCode::OK, "cart replace must succeed");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l01_matching_token_checks_out_successfully() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 2)];
    let quote = quote_ok(&srv, &seed, items.clone()).await;
    let resp = checkout_raw(
        &srv,
        &seed,
        items,
        "ud10-l01-idem-01",
        Some(&quote.quote_identity.quote_id),
    )
    .await;
    let status = resp.status();
    let body = resp.text().await.expect("checkout body");
    assert!(
        status == StatusCode::CREATED || status == StatusCode::OK,
        "body: {body}"
    );
    let checkout: Value = serde_json::from_str(&body).expect("CheckoutResponse");
    assert_eq!(checkout["idempotent_replay"], false);
    assert_eq!(
        count_scalar(
            &pool,
            "SELECT count(*) FROM orders WHERE customer_id = $1",
            seed.customer_id
        )
        .await,
        1
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l02_no_token_keeps_legacy_checkout_behavior() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 1)];
    let resp = checkout_raw(&srv, &seed, items, "ud10-l02-idem-01", None).await;
    assert_eq!(
        resp.status(),
        StatusCode::CREATED,
        "legacy no-token checkout must be unchanged"
    );
    assert_eq!(
        count_scalar(
            &pool,
            "SELECT count(*) FROM orders WHERE customer_id = $1",
            seed.customer_id
        )
        .await,
        1
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l03_cart_mutation_invalidates_quote_with_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 2)];
    let quote = quote_ok(&srv, &seed, items.clone()).await;
    // Mutate the persisted cart after the quote: fingerprint changes.
    replace_cart(&srv, &seed, vec![cart_item(&seed, 5)]).await;

    let resp = checkout_raw(
        &srv,
        &seed,
        items,
        "ud10-l03-idem-01",
        Some(&quote.quote_identity.quote_id),
    )
    .await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "QUOTE_STALE").await;
    assert!(
        envelope["quote"].is_object(),
        "409 body must embed a fresh quote: {envelope}"
    );
    assert!(envelope["quote"]["quote_identity"]["quote_id"].is_string());
    assert_no_residue(&pool, seed.customer_id).await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l04_item_set_change_invalidates_quote_with_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let quoted = vec![cart_item(&seed, 2)];
    let quote = quote_ok(&srv, &seed, quoted).await;
    // Same cart state (no persisted cart), different submitted item set.
    let different = vec![cart_item(&seed, 3)];
    let resp = checkout_raw(
        &srv,
        &seed,
        different,
        "ud10-l04-idem-01",
        Some(&quote.quote_identity.quote_id),
    )
    .await;
    expect_error(resp, StatusCode::CONFLICT, "QUOTE_STALE").await;
    assert_no_residue(&pool, seed.customer_id).await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l05_expired_token_returns_stale_with_usable_fresh_quote() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let now = chrono::Utc::now().timestamp();
    let expired = mint_token(seed.customer_id, "ph", "none", now - 1800, now - 900);
    let resp = checkout_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1)],
        "ud10-l05-idem-01",
        Some(&expired),
    )
    .await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "QUOTE_STALE").await;
    let fresh_quote_id = envelope["quote"]["quote_identity"]["quote_id"]
        .as_str()
        .expect("fresh quote identity in 409 body")
        .to_owned();

    // The embedded fresh quote is itself usable for a successful checkout.
    let resp = checkout_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1)],
        "ud10-l05-idem-02",
        Some(&fresh_quote_id),
    )
    .await;
    assert_eq!(
        resp.status(),
        StatusCode::CREATED,
        "fresh quote must check out"
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l06_malformed_token_is_rejected_with_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let resp = checkout_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1)],
        "ud10-l06-idem-01",
        Some("garbage-token"),
    )
    .await;
    expect_error(resp, StatusCode::BAD_REQUEST, "QUOTE_INVALID").await;
    assert_no_residue(&pool, seed.customer_id).await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l07_foreign_user_token_is_rejected_with_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let now = chrono::Utc::now().timestamp();
    let foreign = mint_token(new_uuid_v4(), "ph", "none", now, now + 900);
    let resp = checkout_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1)],
        "ud10-l07-idem-01",
        Some(&foreign),
    )
    .await;
    expect_error(resp, StatusCode::BAD_REQUEST, "QUOTE_INVALID").await;
    assert_no_residue(&pool, seed.customer_id).await;
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l08_same_token_supports_multiple_distinct_checkouts() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 1)];
    let quote = quote_ok(&srv, &seed, items.clone()).await;
    for key in ["ud10-l08-idem-01", "ud10-l08-idem-02"] {
        let resp = checkout_raw(
            &srv,
            &seed,
            items.clone(),
            key,
            Some(&quote.quote_identity.quote_id),
        )
        .await;
        assert_eq!(
            resp.status(),
            StatusCode::CREATED,
            "each checkout with a valid token succeeds"
        );
    }
    assert_eq!(
        count_scalar(
            &pool,
            "SELECT count(*) FROM orders WHERE customer_id = $1",
            seed.customer_id
        )
        .await,
        2,
        "quote identity is stateless and not consumed"
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l09_idempotent_replay_is_unchanged_with_token() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 1)];
    let quote = quote_ok(&srv, &seed, items.clone()).await;
    let token = quote.quote_identity.quote_id;
    let first = checkout_raw(&srv, &seed, items.clone(), "ud10-l09-idem-01", Some(&token)).await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let replay = checkout_raw(&srv, &seed, items, "ud10-l09-idem-01", Some(&token)).await;
    assert_eq!(replay.status(), StatusCode::OK, "replay stays 200");
    let body: Value = replay.json().await.expect("replay body");
    assert_eq!(body["idempotent_replay"], true);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud10_l10_tampered_token_is_rejected_with_no_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;

    let items = vec![cart_item(&seed, 1)];
    let quote = quote_ok(&srv, &seed, items).await;
    let mut tampered = quote.quote_identity.quote_id.clone();
    // Flip one character inside the base64url payload section.
    let mid = tampered.len() / 2;
    let replacement = if tampered.as_bytes()[mid] == b'A' {
        'B'
    } else {
        'A'
    };
    tampered.replace_range(mid..mid + 1, &replacement.to_string());

    let resp = checkout_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1)],
        "ud10-l10-idem-01",
        Some(&tampered),
    )
    .await;
    expect_error(resp, StatusCode::BAD_REQUEST, "QUOTE_INVALID").await;
    assert_no_residue(&pool, seed.customer_id).await;
}
