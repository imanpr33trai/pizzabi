//! M5-T02 package CART-01 and CART-02 live verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. CART-01 proves ownership isolation: the cart is
//! keyed by the session principal's user id, never by client-supplied
//! identity, so one customer can neither read nor replace another's cart.
//! CART-02 proves whole-cart replace/clear semantics (empty PUT, no DELETE
//! route), modifier-inclusive duplicate merging with the quantity cap, raw
//! line/quantity/UUID validation, and the replace response shape including
//! totals, counts, availability, issues, and updated_at.
//!
//! The current no-version response shape is recorded as a UD-11 baseline only;
//! nothing here approves a versioning/If-Match/stale-write policy. B-20
//! divergences are separate gated work and are not asserted or changed.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CartResponseDto, CreateToppingRequest, ReplaceCartRequest, ToppingDto,
};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::Value;
use uuid::Uuid;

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

fn item(
    storefront: &SeededStorefront,
    quantity: i32,
    topping_ids: Vec<String>,
) -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: storefront.product.id.clone(),
        variant_id: storefront.variant_id.clone(),
        crust_id: storefront.crust.id.clone(),
        topping_ids,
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

async fn get_cart(srv: &TestServer, token: &str) -> CartResponseDto {
    let resp = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .send()
        .await
        .expect("cart GET");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("CartResponseDto")
}

async fn cart_items_for_user(pool: &sqlx::PgPool, user_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM cart_items WHERE cart_id = (SELECT id FROM carts WHERE user_id = $1)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .expect("cart_items for user")
}

async fn cart_row_for_user(pool: &sqlx::PgPool, user_id: Uuid) -> Option<Uuid> {
    sqlx::query_scalar("SELECT id FROM carts WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .expect("cart row for user")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cart01_ownership_and_principal_isolation() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let (uid_a, _, customer_a) = srv.register_and_verify_customer(&format!("{tag}-a")).await;
    let (uid_b, _, customer_b) = srv.register_and_verify_customer(&format!("{tag}-b")).await;

    // Anonymous access is rejected before any ownership logic runs.
    let anon_get = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .send()
        .await
        .expect("anon GET");
    assert_eq!(anon_get.status(), StatusCode::UNAUTHORIZED);
    expect_error(anon_get, StatusCode::UNAUTHORIZED, "UNAUTHORIZED").await;
    let anon_put = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .json(&ReplaceCartRequest { items: vec![] })
        .send()
        .await
        .expect("anon PUT");
    assert_eq!(anon_put.status(), StatusCode::UNAUTHORIZED);

    // A role without cart:manage is rejected with the canonical permission error.
    let (_, kitchen) = srv
        .create_and_login_kitchen_staff(&owner.access_token, tag)
        .await;
    let kitchen_get = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(&kitchen.access_token)
        .send()
        .await
        .expect("kitchen GET");
    expect_error(kitchen_get, StatusCode::FORBIDDEN, "MISSING_PERMISSION").await;
    let kitchen_put = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&kitchen.access_token)
        .json(&ReplaceCartRequest { items: vec![] })
        .send()
        .await
        .expect("kitchen PUT");
    expect_error(kitchen_put, StatusCode::FORBIDDEN, "MISSING_PERMISSION").await;

    // A writes a real cart.
    let item_a = item(&storefront, 2, vec![storefront.topping.id.clone()]);
    let cart_a = put_cart_ok(&srv, &customer_a.access_token, vec![item_a.clone()]).await;
    assert_eq!(cart_a.subtotal_paise, 80_000);
    assert_eq!(cart_a.total_item_count, 2);
    assert!(cart_a.cart_id.is_some());

    // B's read is B's own empty cart, never A's: no cart row exists for B yet.
    let b_empty = get_cart(&srv, &customer_b.access_token).await;
    assert!(
        b_empty.cart_id.is_none(),
        "B has no cart row before B writes"
    );
    assert!(b_empty.items.is_empty(), "B must not see A's items");
    assert_eq!(b_empty.subtotal_paise, 0);
    assert_eq!(b_empty.total_item_count, 0);
    assert!(b_empty.all_available);
    assert_eq!(b_empty.unavailable_count, 0);

    // B writes a different cart. A's cart is untouched.
    let item_b = item(&storefront, 1, vec![storefront.topping.id.clone()]);
    let cart_b = put_cart_ok(&srv, &customer_b.access_token, vec![item_b.clone()]).await;
    assert_eq!(cart_b.subtotal_paise, 40_000);
    assert_eq!(cart_b.total_item_count, 1);
    let a_after_b_write = get_cart(&srv, &customer_a.access_token).await;
    assert_eq!(a_after_b_write.subtotal_paise, 80_000);
    assert_eq!(a_after_b_write.total_item_count, 2);
    assert_eq!(a_after_b_write.items.len(), 1);
    assert_eq!(a_after_b_write.items[0].product_id, storefront.product.id);
    assert_ne!(a_after_b_write.cart_id, cart_b.cart_id);

    // B replaces its own cart with an empty list: B's cart clears while A's
    // persists unchanged.
    let b_cleared = put_cart_ok(&srv, &customer_b.access_token, vec![]).await;
    assert!(b_cleared.items.is_empty());
    assert_eq!(b_cleared.subtotal_paise, 0);
    let a_after_b_clear = get_cart(&srv, &customer_a.access_token).await;
    assert_eq!(a_after_b_clear.total_item_count, 2);

    // Database isolation: one cart per principal, independent item sets.
    assert_eq!(cart_items_for_user(&srv.pool, uid_a).await, 1);
    assert_eq!(cart_items_for_user(&srv.pool, uid_b).await, 0);
    let a_row = cart_row_for_user(&srv.pool, uid_a)
        .await
        .expect("A's cart row persists");
    let b_row = cart_row_for_user(&srv.pool, uid_b)
        .await
        .expect("B's cart row persists (empty but owned)");
    assert_ne!(a_row, b_row);
    let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM carts")
        .fetch_one(&srv.pool)
        .await
        .expect("cart count");
    assert_eq!(cart_count, 2, "one cart row per principal, never shared");
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_cart02_replace_clear_merge_limits_and_response_shape() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let (uid, _, customer) = srv.register_and_verify_customer(tag).await;
    let token = &customer.access_token;

    // A second topping makes order-insensitive modifier identity testable.
    let second_topping_resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(&owner.access_token)
        .json(&CreateToppingRequest {
            name: format!("Prosciutto-{tag}"),
            is_veg: false,
            extra_price_paise: 9_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create second topping");
    assert_eq!(second_topping_resp.status(), StatusCode::CREATED);
    let second_topping: ToppingDto = second_topping_resp.json().await.unwrap();

    // ---- Empty PUT on a fresh account creates an owned, empty whole-cart resource ----
    let empty = put_cart_ok(&srv, token, vec![]).await;
    assert!(empty.cart_id.is_some(), "replace creates the cart row");
    assert!(empty.items.is_empty());
    assert_eq!(empty.subtotal_paise, 0);
    assert_eq!(empty.total_item_count, 0);
    assert!(empty.all_available);
    assert_eq!(empty.unavailable_count, 0);
    assert!(!empty.updated_at.is_empty());
    chrono::DateTime::parse_from_rfc3339(&empty.updated_at).expect("updated_at is RFC3339");

    // ---- Duplicate configurations merge order-insensitively with modifier-inclusive identity ----
    let ab = item(
        &storefront,
        2,
        vec![storefront.topping.id.clone(), second_topping.id.clone()],
    );
    let ba = item(
        &storefront,
        3,
        vec![second_topping.id.clone(), storefront.topping.id.clone()],
    );
    let different_config = item(&storefront, 1, vec![storefront.topping.id.clone()]);
    let merged = put_cart_ok(&srv, token, vec![ab, ba, different_config]).await;

    assert_eq!(
        merged.items.len(),
        2,
        "A+B and B+A merge; A alone stays separate"
    );
    let merged_line = merged
        .items
        .iter()
        .find(|line| line.quantity == 5)
        .expect("merged line with quantity 5");
    assert_eq!(merged_line.toppings.len(), 2, "both toppings retained");
    assert_eq!(merged_line.unit_price_paise, 49_000);
    assert_eq!(merged_line.line_total_paise, 245_000);
    let other_line = merged
        .items
        .iter()
        .find(|line| line.quantity == 1)
        .expect("separate config line");
    assert_eq!(other_line.toppings.len(), 1);
    assert_eq!(other_line.line_total_paise, 40_000);
    assert_eq!(merged.subtotal_paise, 285_000);
    assert_eq!(merged.total_item_count, 6);
    assert!(merged.all_available);
    assert_eq!(merged.unavailable_count, 0);

    // Response shape: canonical fields, availability, issues, and regenerated
    // per-replace item IDs with no version/mutation fields (UD-11 baseline).
    let first_item_id = merged_line.id.clone();
    assert_eq!(merged_line.product_id, storefront.product.id);
    assert_eq!(merged_line.variant_id, storefront.variant_id);
    assert_eq!(merged_line.crust_id, storefront.crust.id);
    assert_eq!(merged_line.base_price_paise, 30_000);
    assert_eq!(merged_line.crust_extra_price_paise, 5_000);
    assert_eq!(merged_line.crust_name, storefront.crust.name);
    assert!(merged_line.is_available);
    assert!(
        merged_line.issues.is_empty(),
        "valid catalog produces no issues"
    );
    assert!(merged_line
        .toppings
        .iter()
        .all(|t| t.is_available && t.extra_price_paise > 0));
    chrono::DateTime::parse_from_rfc3339(&merged.updated_at).expect("updated_at RFC3339");
    let raw: Value = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .send()
        .await
        .expect("cart GET raw")
        .json()
        .await
        .expect("cart JSON");
    // UD-11 resolved (Option B, 2026-12-15): the response carries the
    // monotonic version; per-line signatures ride the item views; the
    // precondition/mutation fields live on headers and the replace flow.
    assert!(raw["version"].is_i64(), "UD-11 version must be present");
    for absent in ["etag", "if_match", "mutation", "resulting_item_id"] {
        assert!(
            raw.get(absent).is_none(),
            "UD-11: {absent} belongs to headers/ReplaceCartResponse, not the GET body"
        );
    }
    assert_eq!(cart_items_for_user(&srv.pool, uid).await, 2);

    // ---- Quantity cap 25: two 20s of the same config merge to the cap ----
    let cap_a = item(&storefront, 20, vec![storefront.topping.id.clone()]);
    let cap_b = item(&storefront, 20, vec![storefront.topping.id.clone()]);
    let capped = put_cart_ok(&srv, token, vec![cap_a, cap_b]).await;
    assert_eq!(capped.items.len(), 1);
    assert_eq!(capped.items[0].quantity, 25, "merge saturates at 25");
    assert_eq!(capped.items[0].line_total_paise, 1_000_000);
    assert_eq!(capped.total_item_count, 25);
    assert_eq!(capped.subtotal_paise, 1_000_000);
    assert_ne!(
        capped.items[0].id, first_item_id,
        "replace regenerates item IDs"
    );
    assert_eq!(cart_items_for_user(&srv.pool, uid).await, 1);

    // ---- Quantity 0 and 26 are rejected ----
    for quantity in [0, 26] {
        let resp = put_cart(&srv, token, vec![item(&storefront, quantity, vec![])]).await;
        expect_error(resp, StatusCode::BAD_REQUEST, "INVALID_QUANTITY").await;
    }

    // ---- More than 50 raw lines is rejected before merging ----
    let too_many: Vec<CartItemInputDto> = (0..51).map(|_| item(&storefront, 1, vec![])).collect();
    let too_many_resp = put_cart(&srv, token, too_many).await;
    expect_error(
        too_many_resp,
        StatusCode::BAD_REQUEST,
        "CART_LIMIT_EXCEEDED",
    )
    .await;

    // ---- Invalid UUID is rejected ----
    let mut bad_uuid = item(&storefront, 1, vec![]);
    bad_uuid.product_id = "not-a-uuid".to_owned();
    let bad_uuid_resp = put_cart(&srv, token, vec![bad_uuid]).await;
    expect_error(bad_uuid_resp, StatusCode::BAD_REQUEST, "INVALID_UUID").await;

    // The rejected writes left the previously capped cart intact.
    let unchanged = get_cart(&srv, token).await;
    assert_eq!(
        unchanged.total_item_count, 25,
        "rejected writes must not mutate the cart"
    );

    // ---- Empty PUT clears the whole cart; the cart row remains owned ----
    let cleared = put_cart_ok(&srv, token, vec![]).await;
    assert!(cleared.items.is_empty());
    assert_eq!(cleared.subtotal_paise, 0);
    assert_eq!(cleared.total_item_count, 0);
    assert!(cleared.all_available);
    assert_eq!(cleared.unavailable_count, 0);
    assert_eq!(cart_items_for_user(&srv.pool, uid).await, 0);
    assert!(cart_row_for_user(&srv.pool, uid).await.is_some());
}
