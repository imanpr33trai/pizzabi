//! M5 UD-11 (Option B) live cart versioning verification.
//!
//! Every ignored test runs against a fresh isolated `pizzora_it_%` PostgreSQL
//! database (migrations 0001–0012 applied by `setup_pool()`, exercising the
//! authorized additive cart-version column) and drives the real HTTP router
//! serially. The suite proves the approved UD-11 contract (scoped plan
//! 2026-12-15, all six parameters): monotonic cart version starting at 1 with
//! a strong quoted ETag; optional If-Match preconditions during adoption;
//! stale preconditions return 409 CART_VERSION_CONFLICT with the fresh cart
//! embedded and zero residue; malformed preconditions return 400
//! CART_VERSION_INVALID; the no-precondition last-writer-wins baseline is
//! preserved until mandatory rollout approval; server line IDs stay canonical
//! with first-occurrence client correlation keys and stable per-line
//! signatures; and the mutation response pricing equals the fresh cart.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{CartItemInputDto, ReplaceCartRequest};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::Value;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

struct Seed {
    storefront: SeededStorefront,
    customer_token: String,
    customer_id: Uuid,
}

async fn seed_storefront(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, "560001").await;
    Seed {
        storefront,
        customer_token: customer.access_token,
        customer_id,
    }
}

fn cart_item(seed: &Seed, quantity: i32, correlation_id: Option<&str>) -> CartItemInputDto {
    CartItemInputDto {
        id: correlation_id.map(str::to_owned),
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

async fn put_cart_raw(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    if_match: Option<&str>,
) -> reqwest::Response {
    let mut req = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .json(&ReplaceCartRequest { items });
    if let Some(match_header) = if_match {
        req = req.header("If-Match", match_header);
    }
    req.send().await.expect("cart PUT request")
}

/// Assert 200, return the parsed body and the ETag header value.
async fn put_cart_ok(
    srv: &TestServer,
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    if_match: Option<&str>,
) -> (Value, String) {
    let resp = put_cart_raw(srv, seed, items, if_match).await;
    let status = resp.status();
    let etag = resp
        .headers()
        .get("etag")
        .map(|v| v.to_str().expect("etag ascii").to_owned());
    let body = resp.text().await.expect("cart PUT body");
    assert_eq!(status, StatusCode::OK, "cart PUT body: {body}");
    (
        serde_json::from_str(&body).expect("ReplaceCartResponse"),
        etag.expect("ETag on PUT"),
    )
}

async fn get_cart_ok(srv: &TestServer, seed: &Seed) -> (Value, String) {
    let resp = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .send()
        .await
        .expect("cart GET request");
    assert_eq!(resp.status(), StatusCode::OK);
    let etag = resp
        .headers()
        .get("etag")
        .map(|v| v.to_str().expect("etag ascii").to_owned())
        .expect("ETag on GET");
    (resp.json().await.expect("CartResponseDto"), etag)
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

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l01_first_replace_creates_version_one_with_etag() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let (put_body, put_etag) =
        put_cart_ok(&srv, &seed, vec![cart_item(&seed, 2, Some("corr-1"))], None).await;
    assert_eq!(
        put_body["version"], 1,
        "first replace creates version 1: {put_body}"
    );
    assert_eq!(put_etag, "\"1\"", "ETag is the strong quoted version");
    assert_eq!(put_body["mutation"]["action"], "REPLACED");
    assert_eq!(put_body["mutation"]["cart_version"], 1);
    let lines = put_body["mutation"]["resulting_lines"]
        .as_array()
        .expect("lines");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["correlation_id"], "corr-1");
    assert_eq!(
        lines[0]["unit_price_paise"],
        lines[0]["line_total_paise"].as_i64().unwrap() / 2
    );
    assert_eq!(lines[0]["signature"].as_str().map(str::len), Some(64));

    let (get_body, get_etag) = get_cart_ok(&srv, &seed).await;
    assert_eq!(get_body["version"], 1);
    assert_eq!(get_etag, "\"1\"");
    assert_eq!(get_body["items"][0]["signature"], lines[0]["signature"]);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l02_no_precondition_put_is_allowed_during_adoption() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let items = vec![cart_item(&seed, 1, None)];
    let (_, etag1) = put_cart_ok(&srv, &seed, items.clone(), None).await;
    assert_eq!(etag1, "\"1\"");
    let (body2, etag2) = put_cart_ok(&srv, &seed, items, None).await;
    assert_eq!(body2["version"], 2);
    assert_eq!(etag2, "\"2\"");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l03_matching_if_match_replaces_and_increments() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let items = vec![cart_item(&seed, 1, None)];
    put_cart_ok(&srv, &seed, items.clone(), None).await;
    put_cart_ok(&srv, &seed, items.clone(), None).await;
    let (body, etag) = put_cart_ok(&srv, &seed, items, Some("\"2\"")).await;
    assert_eq!(body["version"], 3);
    assert_eq!(etag, "\"3\"");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l04_stale_if_match_conflicts_with_fresh_cart_and_zero_residue() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let items = vec![cart_item(&seed, 1, None)];
    put_cart_ok(&srv, &seed, items.clone(), None).await; // v1
    put_cart_ok(&srv, &seed, items, None).await; // v2

    let before = count_scalar(
        &pool,
        "SELECT count(*) FROM cart_items ci JOIN carts c ON c.id = ci.cart_id WHERE c.user_id = $1",
        seed.customer_id,
    )
    .await;
    let resp = put_cart_raw(&srv, &seed, vec![cart_item(&seed, 9, None)], Some("\"1\"")).await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "CART_VERSION_CONFLICT").await;
    assert_eq!(
        envelope["cart"]["version"], 2,
        "embedded fresh cart shows the current version"
    );
    assert!(envelope["cart"]["items"].as_array().expect("items").len() == 1);
    let after = count_scalar(
        &pool,
        "SELECT count(*) FROM cart_items ci JOIN carts c ON c.id = ci.cart_id WHERE c.user_id = $1",
        seed.customer_id,
    )
    .await;
    assert_eq!(before, after, "rejected replace must leave zero residue");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l05_malformed_if_match_is_invalid() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let resp = put_cart_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 1, None)],
        Some("\"abc\""),
    )
    .await;
    expect_error(resp, StatusCode::BAD_REQUEST, "CART_VERSION_INVALID").await;
    assert_eq!(
        count_scalar(
            &pool,
            "SELECT count(*) FROM carts WHERE user_id = $1",
            seed.customer_id
        )
        .await,
        0,
        "no cart row may be created by a rejected request"
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l06_last_writer_wins_baseline_is_preserved() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    // Both writers proceed without preconditions; the second wins. This
    // documents the accepted limitation until mandatory rollout approval.
    let items_a = vec![cart_item(&seed, 1, Some("device-a"))];
    let items_b = vec![cart_item(&seed, 3, Some("device-b"))];
    let (_, _) = put_cart_ok(&srv, &seed, items_a, None).await;
    let (body_b, _) = put_cart_ok(&srv, &seed, items_b, None).await;
    assert_eq!(body_b["version"], 2);
    assert_eq!(body_b["items"][0]["quantity"], 3);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l07_correlation_first_occurrence_and_stable_signatures() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    // Two identical configurations with different client ids merge into one
    // line; the first occurrence's id is the correlation key.
    let items = vec![
        cart_item(&seed, 1, Some("corr-first")),
        cart_item(&seed, 2, Some("corr-second")),
    ];
    let (body1, _) = put_cart_ok(&srv, &seed, items, None).await;
    let lines1 = body1["mutation"]["resulting_lines"]
        .as_array()
        .expect("lines");
    assert_eq!(lines1.len(), 1, "duplicate configurations merge");
    assert_eq!(lines1[0]["correlation_id"], "corr-first");
    assert_eq!(
        lines1[0]["line_total_paise"],
        lines1[0]["unit_price_paise"].as_i64().expect("unit price") * 3
    );
    let signature1 = lines1[0]["signature"]
        .as_str()
        .expect("signature")
        .to_owned();
    let line_id1 = lines1[0]["line_id"].as_str().expect("line id").to_owned();

    // Re-PUT the same configuration: same signature, fresh line id.
    let (body2, _) = put_cart_ok(
        &srv,
        &seed,
        vec![cart_item(&seed, 1, Some("corr-first"))],
        None,
    )
    .await;
    let lines2 = body2["mutation"]["resulting_lines"]
        .as_array()
        .expect("lines");
    assert_eq!(lines2.len(), 1);
    assert_eq!(lines2[0]["signature"].as_str(), Some(signature1.as_str()));
    assert_ne!(
        lines2[0]["line_id"].as_str(),
        Some(line_id1.as_str()),
        "line ids regenerate"
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l08_two_device_lost_update_is_prevented_by_if_match() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    // Device A writes v1; device B reads and writes v2; device A's stale
    // write conflicts and is retried against the fresh version.
    let (_, _) = put_cart_ok(&srv, &seed, vec![cart_item(&seed, 1, Some("a"))], None).await;
    let (_, a_etag) = get_cart_ok(&srv, &seed).await; // A holds v1
    let (b_body, _) = put_cart_ok(
        &srv,
        &seed,
        vec![cart_item(&seed, 2, Some("b"))],
        Some(&a_etag),
    )
    .await;
    assert_eq!(b_body["version"], 2);

    let resp = put_cart_raw(
        &srv,
        &seed,
        vec![cart_item(&seed, 5, Some("a"))],
        Some(&a_etag),
    )
    .await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "CART_VERSION_CONFLICT").await;
    assert_eq!(envelope["cart"]["version"], 2);

    let (retry, _) = put_cart_ok(
        &srv,
        &seed,
        vec![cart_item(&seed, 5, Some("a"))],
        Some("\"2\""),
    )
    .await;
    assert_eq!(retry["version"], 3);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l09_no_cart_row_treats_version_zero() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    // If-Match "5" against no cart row conflicts with the empty state.
    let resp = put_cart_raw(&srv, &seed, vec![cart_item(&seed, 1, None)], Some("\"5\"")).await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "CART_VERSION_CONFLICT").await;
    assert_eq!(envelope["cart"]["version"], 0);
    assert_eq!(envelope["cart"]["cart_id"], Value::Null);

    // If-Match "0" matches the no-cart state and proceeds to v1.
    let (created, _) =
        put_cart_ok(&srv, &seed, vec![cart_item(&seed, 1, None)], Some("\"0\"")).await;
    assert_eq!(created["version"], 1);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l10_mutation_pricing_matches_the_cart_computation() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    let (body, _) = put_cart_ok(&srv, &seed, vec![cart_item(&seed, 3, Some("corr"))], None).await;
    let lines = body["mutation"]["resulting_lines"]
        .as_array()
        .expect("lines");
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0]["line_total_paise"],
        lines[0]["unit_price_paise"].as_i64().unwrap() * 3
    );
    assert_eq!(
        lines[0]["line_total_paise"], body["subtotal_paise"],
        "single-line cart: line total equals the subtotal"
    );
    assert_eq!(
        lines[0]["unit_price_paise"],
        body["items"][0]["unit_price_paise"]
    );
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_ud11_l11_if_match_zero_on_existing_cart_conflicts() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool.clone()).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront(&srv, tag).await;

    // Build a non-empty cart (v1), then a stale "0" precondition must
    // conflict with the embedded fresh cart showing the real version.
    put_cart_ok(&srv, &seed, vec![cart_item(&seed, 2, None)], None).await;
    let resp = put_cart_raw(&srv, &seed, vec![cart_item(&seed, 4, None)], Some("\"0\"")).await;
    let envelope = expect_error(resp, StatusCode::CONFLICT, "CART_VERSION_CONFLICT").await;
    assert_eq!(envelope["cart"]["version"], 1);
    assert_eq!(
        count_scalar(&pool, "SELECT count(*) FROM cart_items ci JOIN carts c ON c.id = ci.cart_id WHERE c.user_id = $1", seed.customer_id).await,
        1,
        "rejected replace leaves the existing cart untouched"
    );
}
