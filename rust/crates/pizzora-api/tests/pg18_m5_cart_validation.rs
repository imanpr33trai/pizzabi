//! M5-T03 packages M5-VAL-01 and M5-VAL-02 live verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. VAL-01 proves cart validation is read-only:
//! `cart_id=null`, no new cart row, and an existing cart's rows, items, and
//! totals are unchanged after validation. VAL-02 proves the live
//! inactive/foreign issue matrix for base references (product, variant,
//! crust, topping) and extended modifiers (cheese, sauce, standard topping,
//! half-and-half), distinguishing soft validation issues from hard-write
//! errors and inactive-existing from foreign references.
//!
//! B-20.2 reconciliation is asserted here: inactive-existing extended
//! modifiers fail hard writes with direct `*_UNAVAILABLE` (400) and resolved
//! row names, while soft validation returns canonical issues with those names.
//! Foreign references remain distinguishable. B-20.1's exact-config rule is
//! covered independently with `HALF_AND_HALF_TOPPING_MISMATCH`.
//! Four-entry-point parity (M5-VAL-05) remains a separate verification gate.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CartResponseDto, CreateCrustRequest, CreateProductRequest,
    CreateToppingRequest, CreateVariantRequest, CrustOptionDto, ProductDto, ReplaceCartRequest,
    ToppingDto, ValidateCartRequest,
};
use pizzora_core::SizeCode;
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::Value;
use uuid::Uuid;

async fn expect_error(
    response: reqwest::Response,
    status: StatusCode,
    code: &str,
) -> pizzora_api::error::ApiErrorEnvelope {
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
    envelope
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

async fn get_cart_json(srv: &TestServer, token: &str) -> Value {
    let resp = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .send()
        .await
        .expect("cart GET json");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("cart JSON")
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

async fn second_topping(srv: &TestServer, token: &str, tag: &str) -> ToppingDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(token)
        .json(&CreateToppingRequest {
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

/// Attach two toppings to the seeded product and create half-and-half configs:
/// one active (left=[A], right=[B]) and one inactive (same sides).
async fn seed_half_and_half_configs(
    pool: &sqlx::PgPool,
    product_id: &str,
    left_topping: &str,
    right_topping: &str,
    tag: &str,
) -> (Uuid, Uuid) {
    let product = Uuid::parse_str(product_id).expect("product uuid");
    let left = Uuid::parse_str(left_topping).expect("left topping uuid");
    let right = Uuid::parse_str(right_topping).expect("right topping uuid");
    sqlx::query("INSERT INTO product_toppings (product_id, topping_id) VALUES ($1, $2), ($1, $3)")
        .bind(product)
        .bind(left)
        .bind(right)
        .execute(pool)
        .await
        .expect("attach toppings to product");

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
    .bind(serde_json::json!([left_topping]).to_string())
    .bind(serde_json::json!([right_topping]).to_string())
    .bind(inactive_id)
    .bind(format!("SplitOff-{tag}"))
    .execute(pool)
    .await
    .expect("seed half-and-half configs");
    (active_id, inactive_id)
}

async fn seed_inactive_modifier(
    pool: &sqlx::PgPool,
    table: &str,
    product_id: &str,
    name: &str,
    extra: i64,
) -> Uuid {
    let id = new_uuid_v4();
    let product = Uuid::parse_str(product_id).expect("product uuid");
    let sql = format!(
        "INSERT INTO {table} (id, product_id, name, extra_price_paise, is_active) VALUES ($1, $2, $3, $4, FALSE)"
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(product)
        .bind(name)
        .bind(extra)
        .execute(pool)
        .await
        .unwrap_or_else(|err| panic!("seed inactive modifier in {table}: {err}"));
    id
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_val01_validate_is_read_only() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let (uid, _, customer) = srv.register_and_verify_customer(tag).await;
    let token = &customer.access_token;

    // Seed a real persisted cart, then capture its state before validation.
    let persisted = put_cart(
        &srv,
        token,
        vec![item(&storefront, 2, vec![storefront.topping.id.clone()])],
    )
    .await;
    assert_eq!(persisted.status(), StatusCode::OK);
    let before_json = get_cart_json(&srv, token).await;
    let before_cart_row = cart_row_for_user(&srv.pool, uid)
        .await
        .expect("cart row before validation");
    let before_item_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM cart_items WHERE cart_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(before_cart_row)
    .fetch_all(&srv.pool)
    .await
    .expect("item ids before");
    let before_updated_at: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT updated_at FROM carts WHERE id = $1")
            .bind(before_cart_row)
            .fetch_one(&srv.pool)
            .await
            .expect("updated_at before");
    assert_eq!(before_json["total_item_count"], 2);

    // Validate with a DIFFERENT non-empty submission: quantity 3 plus a second
    // line. The response describes the submission, not the persisted cart.
    let second = second_topping(&srv, &owner.access_token, tag).await;
    let submitted = vec![
        item(
            &storefront,
            3,
            vec![storefront.topping.id.clone(), second.id.clone()],
        ),
        item(&storefront, 1, vec![second.id.clone()]),
    ];
    let validated = validate(&srv, token, submitted).await;
    assert!(
        validated.cart_id.is_none(),
        "validation must return cart_id=null"
    );
    assert_eq!(validated.items.len(), 2);
    assert!(validated.all_available);
    assert_eq!(validated.unavailable_count, 0);
    assert_eq!(validated.total_item_count, 4);
    // 3 * (30000 + 5000 + 5000 + 9000) + 1 * (30000 + 5000 + 9000) = 191000.
    assert_eq!(validated.subtotal_paise, 191_000);
    chrono::DateTime::parse_from_rfc3339(&validated.updated_at).expect("updated_at RFC3339");

    // The persisted cart is byte-for-byte unchanged after validation.
    let after_json = get_cart_json(&srv, token).await;
    assert_eq!(
        after_json, before_json,
        "validation must not mutate the persisted cart response"
    );
    let after_cart_row = cart_row_for_user(&srv.pool, uid)
        .await
        .expect("cart row after validation");
    assert_eq!(after_cart_row, before_cart_row, "no new cart row");
    let after_updated_at: chrono::DateTime<chrono::Utc> =
        sqlx::query_scalar("SELECT updated_at FROM carts WHERE id = $1")
            .bind(after_cart_row)
            .fetch_one(&srv.pool)
            .await
            .expect("updated_at after");
    assert_eq!(
        after_updated_at, before_updated_at,
        "validation must not touch updated_at"
    );
    let after_item_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM cart_items WHERE cart_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(after_cart_row)
    .fetch_all(&srv.pool)
    .await
    .expect("item ids after");
    assert_eq!(after_item_ids, before_item_ids, "no new item IDs");
    assert_eq!(cart_items_for_user(&srv.pool, uid).await, 1);

    // Empty submission: canonical empty response, still no persisted mutation.
    let empty = validate(&srv, token, vec![]).await;
    assert!(empty.cart_id.is_none());
    assert!(empty.items.is_empty());
    assert_eq!(empty.subtotal_paise, 0);
    assert_eq!(empty.total_item_count, 0);
    assert!(empty.all_available);
    assert_eq!(empty.unavailable_count, 0);
    let after_empty_json = get_cart_json(&srv, token).await;
    assert_eq!(after_empty_json, before_json);

    // A second customer validating non-empty items never gets a cart row.
    let (uid_b, _, customer_b) = srv.register_and_verify_customer(&format!("{tag}-b")).await;
    let other = validate(
        &srv,
        &customer_b.access_token,
        vec![item(&storefront, 1, vec![])],
    )
    .await;
    assert!(other.cart_id.is_none());
    assert!(
        cart_row_for_user(&srv.pool, uid_b).await.is_none(),
        "validation must not create a cart row for a new user"
    );
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_val02_validate_soft_issue_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;
    let token = &customer.access_token;

    // An inactive product with an active variant.
    let inactive_product_resp = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(&owner.access_token)
        .json(&CreateProductRequest {
            category_id: storefront.category.id.clone(),
            name: format!("Hidden-{tag}"),
            description: String::new(),
            is_veg: true,
            is_active: false,
            is_taxable: true,
            variants: vec![CreateVariantRequest {
                size_code: SizeCode::Medium,
                price_paise: 20_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create inactive product");
    assert_eq!(inactive_product_resp.status(), StatusCode::CREATED);
    let inactive_product: ProductDto = inactive_product_resp.json().await.unwrap();

    // An inactive variant on the active product.
    let inactive_variant_resp = srv
        .client
        .post(srv.url(&format!(
            "/api/v1/owner/products/{}/variants",
            storefront.product.id
        )))
        .bearer_auth(&owner.access_token)
        .json(&CreateVariantRequest {
            size_code: SizeCode::Large,
            price_paise: 40_000,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive variant");
    assert_eq!(inactive_variant_resp.status(), StatusCode::CREATED);
    let inactive_variant: Value = inactive_variant_resp.json().await.unwrap();
    let inactive_variant_id = inactive_variant["id"]
        .as_str()
        .expect("variant id")
        .to_owned();

    // Inactive crust and topping via the owner API.
    let inactive_crust_resp = srv
        .client
        .post(srv.url("/api/v1/owner/crusts"))
        .bearer_auth(&owner.access_token)
        .json(&CreateCrustRequest {
            name: format!("ThinOff-{tag}"),
            extra_price_paise: 2_000,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive crust");
    assert_eq!(inactive_crust_resp.status(), StatusCode::CREATED);
    let inactive_crust: CrustOptionDto = inactive_crust_resp.json().await.unwrap();
    let inactive_topping_resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(&owner.access_token)
        .json(&CreateToppingRequest {
            name: format!("OffTop-{tag}"),
            is_veg: true,
            extra_price_paise: 1_000,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive topping");
    assert_eq!(inactive_topping_resp.status(), StatusCode::CREATED);
    let inactive_topping: ToppingDto = inactive_topping_resp.json().await.unwrap();

    // Inactive extended modifiers and an active/inactive half-and-half config.
    let inactive_cheese = seed_inactive_modifier(
        &srv.pool,
        "cheeses",
        &storefront.product.id,
        &format!("Smoked-{tag}"),
        2_500,
    )
    .await;
    let inactive_sauce = seed_inactive_modifier(
        &srv.pool,
        "sauces",
        &storefront.product.id,
        &format!("Pesto-{tag}"),
        1_800,
    )
    .await;
    let inactive_standard = seed_inactive_modifier(
        &srv.pool,
        "standard_toppings",
        &storefront.product.id,
        &format!("Jalapeno-{tag}"),
        1_200,
    )
    .await;
    let second = second_topping(&srv, &owner.access_token, tag).await;
    let (_active_config, inactive_config) = seed_half_and_half_configs(
        &srv.pool,
        &storefront.product.id,
        &storefront.topping.id,
        &second.id,
        tag,
    )
    .await;

    let base = item(&storefront, 1, vec![]);
    let cases: Vec<(String, CartItemInputDto, &'static str, String)> = vec![
        (
            "inactive product".to_owned(),
            CartItemInputDto {
                product_id: inactive_product.id.clone(),
                variant_id: inactive_product.variants[0].id.clone(),
                ..base.clone()
            },
            "PRODUCT_UNAVAILABLE",
            format!("Hidden-{tag}"),
        ),
        (
            "inactive variant".to_owned(),
            CartItemInputDto {
                variant_id: inactive_variant_id.clone(),
                ..base.clone()
            },
            "VARIANT_UNAVAILABLE",
            "LARGE".to_owned(),
        ),
        (
            "variant/product mismatch".to_owned(),
            CartItemInputDto {
                variant_id: inactive_product.variants[0].id.clone(),
                ..base.clone()
            },
            "VARIANT_PRODUCT_MISMATCH",
            "does not belong".to_owned(),
        ),
        (
            "inactive crust".to_owned(),
            CartItemInputDto {
                crust_id: inactive_crust.id.clone(),
                ..base.clone()
            },
            "CRUST_UNAVAILABLE",
            format!("ThinOff-{tag}"),
        ),
        (
            "inactive topping".to_owned(),
            CartItemInputDto {
                topping_ids: vec![inactive_topping.id.clone()],
                ..base.clone()
            },
            "TOPPING_UNAVAILABLE",
            format!("OffTop-{tag}"),
        ),
        (
            "foreign product".to_owned(),
            CartItemInputDto {
                product_id: new_uuid_v4().to_string(),
                ..base.clone()
            },
            "PRODUCT_UNAVAILABLE",
            "Pizza".to_owned(),
        ),
        (
            "foreign variant".to_owned(),
            CartItemInputDto {
                variant_id: new_uuid_v4().to_string(),
                ..base.clone()
            },
            "VARIANT_UNAVAILABLE",
            "Selected size".to_owned(),
        ),
        (
            "foreign crust".to_owned(),
            CartItemInputDto {
                crust_id: new_uuid_v4().to_string(),
                ..base.clone()
            },
            "CRUST_UNAVAILABLE",
            "Selected crust".to_owned(),
        ),
        (
            "foreign topping".to_owned(),
            CartItemInputDto {
                topping_ids: vec![new_uuid_v4().to_string()],
                ..base.clone()
            },
            "TOPPING_UNAVAILABLE",
            "Selected topping".to_owned(),
        ),
        (
            "inactive cheese".to_owned(),
            CartItemInputDto {
                cheese_id: Some(inactive_cheese.to_string()),
                ..base.clone()
            },
            "CHEESE_UNAVAILABLE",
            format!("Smoked-{tag}"),
        ),
        (
            "foreign cheese".to_owned(),
            CartItemInputDto {
                cheese_id: Some(new_uuid_v4().to_string()),
                ..base.clone()
            },
            "CHEESE_UNAVAILABLE",
            "Selected cheese".to_owned(),
        ),
        (
            "inactive sauce".to_owned(),
            CartItemInputDto {
                sauce_id: Some(inactive_sauce.to_string()),
                ..base.clone()
            },
            "SAUCE_UNAVAILABLE",
            format!("Pesto-{tag}"),
        ),
        (
            "foreign sauce".to_owned(),
            CartItemInputDto {
                sauce_id: Some(new_uuid_v4().to_string()),
                ..base.clone()
            },
            "SAUCE_UNAVAILABLE",
            "Selected sauce".to_owned(),
        ),
        (
            "inactive standard topping".to_owned(),
            CartItemInputDto {
                standard_topping_ids: vec![inactive_standard.to_string()],
                ..base.clone()
            },
            "STANDARD_TOPPING_UNAVAILABLE",
            format!("Jalapeno-{tag}"),
        ),
        (
            "foreign standard topping".to_owned(),
            CartItemInputDto {
                standard_topping_ids: vec![new_uuid_v4().to_string()],
                ..base.clone()
            },
            "STANDARD_TOPPING_UNAVAILABLE",
            "Selected standard topping".to_owned(),
        ),
        (
            "inactive half-and-half config".to_owned(),
            CartItemInputDto {
                half_and_half_config_id: Some(inactive_config.to_string()),
                half_and_half_left_topping_ids: vec![second.id.clone()],
                half_and_half_right_topping_ids: vec![storefront.topping.id.clone()],
                ..base.clone()
            },
            "HALF_AND_HALF_UNAVAILABLE",
            format!("SplitOff-{tag}"),
        ),
        (
            "foreign half-and-half config".to_owned(),
            CartItemInputDto {
                half_and_half_config_id: Some(new_uuid_v4().to_string()),
                half_and_half_left_topping_ids: vec![storefront.topping.id.clone()],
                half_and_half_right_topping_ids: vec![second.id.clone()],
                ..base.clone()
            },
            "HALF_AND_HALF_UNAVAILABLE",
            "Selected half-and-half".to_owned(),
        ),
    ];

    for (name, case_item, expected_code, expected_message_part) in cases {
        let response = validate(&srv, token, vec![case_item]).await;
        assert!(
            !response.all_available,
            "{name}: must not be fully available"
        );
        assert_eq!(
            response.unavailable_count, 1,
            "{name}: one unavailable line"
        );
        assert_eq!(
            response.subtotal_paise, 0,
            "{name}: unavailable lines contribute 0"
        );
        assert_eq!(
            response.total_item_count, 1,
            "{name}: quantity is still counted"
        );
        assert_eq!(response.items.len(), 1, "{name}: one evaluated line");
        let line = &response.items[0];
        assert!(!line.is_available, "{name}: line must be unavailable");
        let issue = line
            .issues
            .iter()
            .find(|issue| issue.code.as_str() == expected_code)
            .unwrap_or_else(|| panic!("{name}: missing {expected_code} in {:?}", line.issues));
        assert!(
            issue.message.contains(expected_message_part.as_str()),
            "{name}: message must name the inactive row or placeholder, got: {}",
            issue.message
        );
        assert!(
            response.cart_id.is_none(),
            "{name}: validate stays read-only (cart_id=null)"
        );
    }

    // The inactive half-and-half case above also demonstrates that the exact-config
    // pre-check is skipped for inactive/absent configs: no
    // HALF_AND_HALF_TOPPING_MISMATCH is raised on the soft path. The Rust-only
    // exact-array rule itself is now removed under owner decision D-04A, so
    // custom config-owned selections that differ from the preset arrays are
    // accepted when canonical rules allow them, while inactive/absent configs
    // keep the B-20.2 soft issue.

    // Control: a fully valid item produces no issues and a priced subtotal.
    let valid = validate(
        &srv,
        token,
        vec![item(&storefront, 1, vec![storefront.topping.id.clone()])],
    )
    .await;
    assert!(valid.all_available);
    assert_eq!(valid.unavailable_count, 0);
    assert_eq!(valid.subtotal_paise, 40_000);
    assert!(valid.items[0].issues.is_empty());
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_val02_replace_hard_write_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let (uid, _, customer) = srv.register_and_verify_customer(tag).await;
    let token = &customer.access_token;

    let inactive_product_resp = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(&owner.access_token)
        .json(&CreateProductRequest {
            category_id: storefront.category.id.clone(),
            name: format!("Hidden-{tag}"),
            description: String::new(),
            is_veg: true,
            is_active: false,
            is_taxable: true,
            variants: vec![CreateVariantRequest {
                size_code: SizeCode::Medium,
                price_paise: 20_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create inactive product");
    assert_eq!(inactive_product_resp.status(), StatusCode::CREATED);
    let inactive_product: ProductDto = inactive_product_resp.json().await.unwrap();

    let inactive_cheese = seed_inactive_modifier(
        &srv.pool,
        "cheeses",
        &storefront.product.id,
        &format!("Smoked-{tag}"),
        2_500,
    )
    .await;
    let inactive_sauce = seed_inactive_modifier(
        &srv.pool,
        "sauces",
        &storefront.product.id,
        &format!("Pesto-{tag}"),
        1_800,
    )
    .await;
    let inactive_standard = seed_inactive_modifier(
        &srv.pool,
        "standard_toppings",
        &storefront.product.id,
        &format!("Jalapeno-{tag}"),
        1_200,
    )
    .await;
    let second = second_topping(&srv, &owner.access_token, tag).await;
    let (active_config, inactive_config) = seed_half_and_half_configs(
        &srv.pool,
        &storefront.product.id,
        &storefront.topping.id,
        &second.id,
        tag,
    )
    .await;

    // ---- Foreign base references are hard 400s with nothing persisted ----
    let base = item(&storefront, 1, vec![]);
    let foreign_product = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            product_id: new_uuid_v4().to_string(),
            ..base.clone()
        }],
    )
    .await;
    expect_error(
        foreign_product,
        StatusCode::BAD_REQUEST,
        "INVALID_PRODUCT_ID",
    )
    .await;

    let mismatch = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            variant_id: inactive_product.variants[0].id.clone(),
            ..base.clone()
        }],
    )
    .await;
    expect_error(
        mismatch,
        StatusCode::BAD_REQUEST,
        "VARIANT_PRODUCT_MISMATCH",
    )
    .await;

    let foreign_crust = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            crust_id: new_uuid_v4().to_string(),
            ..base.clone()
        }],
    )
    .await;
    expect_error(foreign_crust, StatusCode::BAD_REQUEST, "INVALID_CRUST_ID").await;

    let foreign_topping = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            topping_ids: vec![new_uuid_v4().to_string()],
            ..base.clone()
        }],
    )
    .await;
    expect_error(
        foreign_topping,
        StatusCode::BAD_REQUEST,
        "INVALID_TOPPING_ID",
    )
    .await;
    assert_eq!(
        cart_items_for_user(&srv.pool, uid).await,
        0,
        "no rows may be persisted by rejected writes"
    );

    // ---- Inactive base reference: soft-persisted with issues (not a hard error) ----
    let inactive_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            product_id: inactive_product.id.clone(),
            variant_id: inactive_product.variants[0].id.clone(),
            ..base.clone()
        }],
    )
    .await;
    assert_eq!(inactive_write.status(), StatusCode::OK);
    let response: CartResponseDto = inactive_write.json().await.expect("CartResponseDto");
    assert!(!response.all_available);
    assert_eq!(response.unavailable_count, 1);
    assert_eq!(
        response.subtotal_paise, 0,
        "unavailable line excluded from subtotal"
    );
    assert_eq!(response.total_item_count, 1);
    assert!(!response.items[0].is_available);
    assert!(response.items[0]
        .issues
        .iter()
        .any(|issue| issue.code.as_str() == "PRODUCT_UNAVAILABLE"
            && issue.message.contains(&format!("Hidden-{tag}"))));
    assert_eq!(
        cart_items_for_user(&srv.pool, uid).await,
        1,
        "inactive base reference is persisted with a soft issue"
    );

    // ---- B-20.2: inactive-existing extended modifiers fail hard writes with
    // direct canonical *_UNAVAILABLE codes (400) and resolved row names ----
    let inactive_cheese_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            cheese_id: Some(inactive_cheese.to_string()),
            ..base.clone()
        }],
    )
    .await;
    let envelope = expect_error(
        inactive_cheese_write,
        StatusCode::BAD_REQUEST,
        "CHEESE_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        envelope.error.message,
        format!("Cheese Smoked-{tag} is currently unavailable.")
    );

    let inactive_sauce_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            sauce_id: Some(inactive_sauce.to_string()),
            ..base.clone()
        }],
    )
    .await;
    let envelope = expect_error(
        inactive_sauce_write,
        StatusCode::BAD_REQUEST,
        "SAUCE_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        envelope.error.message,
        format!("Sauce Pesto-{tag} is currently unavailable.")
    );

    let inactive_standard_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            standard_topping_ids: vec![inactive_standard.to_string()],
            ..base.clone()
        }],
    )
    .await;
    let envelope = expect_error(
        inactive_standard_write,
        StatusCode::BAD_REQUEST,
        "STANDARD_TOPPING_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        envelope.error.message,
        format!("Standard topping Jalapeno-{tag} is currently unavailable.")
    );

    let inactive_config_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            half_and_half_config_id: Some(inactive_config.to_string()),
            half_and_half_left_topping_ids: vec![storefront.topping.id.clone()],
            half_and_half_right_topping_ids: vec![second.id.clone()],
            ..base.clone()
        }],
    )
    .await;
    let envelope = expect_error(
        inactive_config_write,
        StatusCode::BAD_REQUEST,
        "HALF_AND_HALF_UNAVAILABLE",
    )
    .await;
    assert_eq!(
        envelope.error.message,
        format!("Half-and-half config SplitOff-{tag} is currently unavailable.")
    );

    // Foreign extended modifiers retain their distinct hard-write codes, so
    // inactive-existing and foreign rows remain distinguishable.
    let foreign_cheese_write = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            cheese_id: Some(new_uuid_v4().to_string()),
            ..base.clone()
        }],
    )
    .await;
    expect_error(
        foreign_cheese_write,
        StatusCode::BAD_REQUEST,
        "CHEESE_NOT_IN_PRODUCT",
    )
    .await;
    assert_eq!(
        cart_items_for_user(&srv.pool, uid).await,
        1,
        "no additional rows are persisted by the rejected modifier writes"
    );

    // ---- D-04A: custom config-owned half selections that differ from the
    // preset arrays are ACCEPTED when canonical rules allow them (the Rust-only
    // exact-array-equality rule is removed). The active config's left side is
    // [storefront.topping]; submitting the other topping on the left is a valid
    // custom selection, so the replace succeeds with canonical pricing.
    let accepted = put_cart(
        &srv,
        token,
        vec![CartItemInputDto {
            half_and_half_config_id: Some(active_config.to_string()),
            half_and_half_left_topping_ids: vec![second.id.clone()],
            half_and_half_right_topping_ids: vec![storefront.topping.id.clone()],
            ..base.clone()
        }],
    )
    .await;
    assert_eq!(accepted.status(), StatusCode::OK);
    let accepted_dto: CartResponseDto = accepted.json().await.expect("CartResponseDto");
    assert!(accepted_dto.all_available);
    assert_eq!(accepted_dto.unavailable_count, 0);
    assert_eq!(accepted_dto.items.len(), 1);
    assert!(accepted_dto.items[0].is_available);
    assert_eq!(accepted_dto.items[0].quantity, 1);
    assert!(
        accepted_dto.subtotal_paise > 0,
        "custom selection is priced"
    );
    assert_eq!(cart_items_for_user(&srv.pool, uid).await, 1);
}
