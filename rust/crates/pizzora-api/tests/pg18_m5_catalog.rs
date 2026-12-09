//! M5-T01 live catalog and product API verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router. This suite proves the M5-T01 acceptance items that cannot
//! be proven hermetically: active/inactive visibility, owner lists including
//! inactive rows, CRUD/soft-deactivation success paths, customer/kitchen `403`
//! versus owner success RBAC, cache invalidation after owner catalog writes,
//! and modifier wire fields with product scoping on live responses.
//!
//! Modifier rows (cheeses, sauces, standard toppings, half-and-half configs)
//! and `product_toppings` attachments have no owner API by design; they are
//! seeded through the approved test-only SQL path documented in the M5-T01
//! task constraints. Public display stays active-only, which is the accepted
//! catalog contract; the B-20.2 lookup divergence is recorded separately and
//! is intentionally not asserted or changed here.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, TestServer};
use pizzora_api::dto::{
    CategoryDto, CreateCategoryRequest, CreateCrustRequest, CreateProductRequest,
    CreateToppingRequest, CreateVariantRequest, CrustOptionDto, ProductDto, PublicMenuResponse,
    ToppingDto, UpdateCategoryRequest, UpdateCrustRequest, UpdateProductRequest,
    UpdateToppingRequest, UpdateVariantRequest,
};
use pizzora_core::SizeCode;
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::Value;
use sqlx::PgPool;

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

fn find_by_id<'a>(value: &'a Value, key: &str, id: &str) -> Option<&'a Value> {
    // Owner list endpoints return bare JSON arrays; keep the key parameter for
    // readable call sites while tolerating both shapes.
    let array = match value.get(key).and_then(Value::as_array) {
        Some(array) => array,
        None => value.as_array().expect("JSON array response"),
    };
    array.iter().find(|item| item["id"] == id)
}

/// Seed per-product modifier rows through the approved test-only SQL path.
/// Every kind gets one active and one inactive row so visibility rules can be
/// asserted from live data.
async fn seed_product_modifiers(
    pool: &PgPool,
    product_id: &str,
    tag: &str,
    left_topping_id: &str,
    right_topping_id: &str,
) {
    let product = uuid::Uuid::parse_str(product_id).expect("product uuid");
    let left_topping = uuid::Uuid::parse_str(left_topping_id).expect("left topping uuid");
    let right_topping = uuid::Uuid::parse_str(right_topping_id).expect("right topping uuid");

    sqlx::query("INSERT INTO product_toppings (product_id, topping_id) VALUES ($1, $2), ($1, $3)")
        .bind(product)
        .bind(left_topping)
        .bind(right_topping)
        .execute(pool)
        .await
        .expect("attach toppings to product");

    sqlx::query(
        r#"
        INSERT INTO cheeses (product_id, name, extra_price_paise, is_active)
        VALUES ($1, $2, 2000, TRUE), ($1, $3, 2500, FALSE)
        "#,
    )
    .bind(product)
    .bind(format!("Mozzarella-{tag}"))
    .bind(format!("Smoked-{tag}"))
    .execute(pool)
    .await
    .expect("seed cheeses");

    sqlx::query(
        r#"
        INSERT INTO sauces (product_id, name, extra_price_paise, is_active)
        VALUES ($1, $2, 1500, TRUE), ($1, $3, 1800, FALSE)
        "#,
    )
    .bind(product)
    .bind(format!("Marinara-{tag}"))
    .bind(format!("Pesto-{tag}"))
    .execute(pool)
    .await
    .expect("seed sauces");

    sqlx::query(
        r#"
        INSERT INTO standard_toppings (product_id, name, is_veg, extra_price_paise, is_default, is_active)
        VALUES ($1, $2, TRUE, 900, FALSE, TRUE), ($1, $3, TRUE, 1200, FALSE, FALSE)
        "#,
    )
    .bind(product)
    .bind(format!("Olives-{tag}"))
    .bind(format!("Jalapeno-{tag}"))
    .execute(pool)
    .await
    .expect("seed standard toppings");

    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs
            (product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise, is_active)
        VALUES
            ($1, $2, $3::jsonb, $4::jsonb, 4000, TRUE),
            ($1, $5, $3::jsonb, '[]'::jsonb, 4000, FALSE)
        "#,
    )
    .bind(product)
    .bind(format!("Split-{tag}"))
    .bind(serde_json::json!([left_topping_id]).to_string())
    .bind(serde_json::json!([right_topping_id]).to_string())
    .bind(format!("SplitOff-{tag}"))
    .execute(pool)
    .await
    .expect("seed half-and-half configs");
}

async fn public_menu(srv: &TestServer) -> PublicMenuResponse {
    let resp = srv
        .client
        .get(srv.url("/api/v1/catalog/menu"))
        .send()
        .await
        .expect("public menu request");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("PublicMenuResponse")
}

async fn owner_categories(srv: &TestServer, token: &str) -> Value {
    let resp = srv
        .client
        .get(srv.url("/api/v1/owner/categories"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner categories request");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("categories array")
}

async fn owner_products(srv: &TestServer, token: &str) -> Value {
    let resp = srv
        .client
        .get(srv.url("/api/v1/owner/products"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner products request");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("products array")
}

async fn owner_crusts(srv: &TestServer, token: &str) -> Value {
    let resp = srv
        .client
        .get(srv.url("/api/v1/owner/crusts"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner crusts request");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("crusts array")
}

async fn owner_toppings(srv: &TestServer, token: &str) -> Value {
    let resp = srv
        .client
        .get(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner toppings request");
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("toppings array")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_catalog_public_menu_active_only_and_modifier_wire_fields() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;

    // A second global topping attached to the product gives the half-and-half
    // config a distinct right-hand side.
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

    seed_product_modifiers(
        &srv.pool,
        &storefront.product.id,
        tag,
        &storefront.topping.id,
        &second_topping.id,
    )
    .await;

    let menu = public_menu(&srv).await;
    assert!(
        menu.categories
            .iter()
            .any(|c| c.id == storefront.category.id),
        "active category must be publicly visible"
    );
    assert!(
        menu.products.iter().any(|p| p.id == storefront.product.id),
        "active product must be publicly visible"
    );

    let product_in_menu = menu
        .products
        .iter()
        .find(|p| p.id == storefront.product.id)
        .expect("product in menu");
    assert_eq!(product_in_menu.category_name, storefront.category.name);
    assert_eq!(product_in_menu.variants.len(), 1);
    assert_eq!(product_in_menu.variants[0].size_code, SizeCode::Medium);
    assert_eq!(product_in_menu.variants[0].price_paise, 30_000);

    // Canonical modifier wire fields with product scoping; inactive rows and
    // rows of other products are excluded.
    assert_eq!(product_in_menu.cheeses.len(), 1);
    assert_eq!(product_in_menu.cheeses[0].name, format!("Mozzarella-{tag}"));
    assert_eq!(product_in_menu.cheeses[0].product_id, storefront.product.id);
    assert_eq!(product_in_menu.cheeses[0].extra_price_paise, 2_000);

    assert_eq!(product_in_menu.sauces.len(), 1);
    assert_eq!(product_in_menu.sauces[0].product_id, storefront.product.id);
    assert_eq!(product_in_menu.sauces[0].extra_price_paise, 1_500);

    assert_eq!(product_in_menu.standard_toppings.len(), 1);
    assert_eq!(
        product_in_menu.standard_toppings[0].name,
        format!("Olives-{tag}")
    );
    assert!(!product_in_menu.standard_toppings[0].is_default);
    assert_eq!(
        product_in_menu.standard_toppings[0].product_id,
        storefront.product.id
    );

    assert_eq!(product_in_menu.half_and_half_configs.len(), 1);
    let config = &product_in_menu.half_and_half_configs[0];
    assert_eq!(config.name, format!("Split-{tag}"));
    assert_eq!(config.product_id, storefront.product.id);
    assert_eq!(config.left_topping_ids, vec![storefront.topping.id.clone()]);
    assert_eq!(config.right_topping_ids, vec![second_topping.id.clone()]);
    assert_eq!(config.half_and_half_surcharge_paise, 4_000);

    // Top-level menu collections carry the active crust and active toppings
    // (the inactive topping belongs to another product and stays top-level).
    assert!(
        menu.crusts.iter().any(|c| c.id == storefront.crust.id),
        "active crust must be in the menu"
    );
    assert!(
        menu.toppings.iter().any(|t| t.id == storefront.topping.id),
        "active topping must be in the menu"
    );
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_catalog_inactive_row_exclusion_and_owner_lists() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;
    let storefront = seed_full_storefront_via_owner_api(&srv, token, tag, "560001").await;

    // An inactive category is created through the owner API and must stay
    // owner-visible while being publicly hidden.
    let inactive_resp = srv
        .client
        .post(srv.url("/api/v1/owner/categories"))
        .bearer_auth(token)
        .json(&CreateCategoryRequest {
            name: format!("Hidden-{tag}"),
            sort_order: 9,
            is_active: false,
        })
        .send()
        .await
        .expect("create inactive category");
    assert_eq!(inactive_resp.status(), StatusCode::CREATED);
    let inactive_category: CategoryDto = inactive_resp.json().await.unwrap();

    let menu = public_menu(&srv).await;
    assert!(
        !menu.categories.iter().any(|c| c.id == inactive_category.id),
        "inactive category must not appear publicly"
    );
    let owner_cats = owner_categories(&srv, token).await;
    assert!(
        find_by_id(&owner_cats, "categories", &inactive_category.id).is_some(),
        "owner category list must include inactive rows"
    );
    assert_eq!(
        find_by_id(&owner_cats, "categories", &inactive_category.id)
            .expect("inactive category in owner list")["is_active"],
        false
    );

    // Deactivating the category hides it and its product from the public menu
    // while both remain in the owner lists.
    let patch = srv
        .client
        .patch(srv.url(&format!(
            "/api/v1/owner/categories/{}",
            storefront.category.id
        )))
        .bearer_auth(token)
        .json(&UpdateCategoryRequest {
            name: None,
            sort_order: None,
            is_active: Some(false),
        })
        .send()
        .await
        .expect("deactivate category");
    assert_eq!(patch.status(), StatusCode::OK);

    let menu = public_menu(&srv).await;
    assert!(!menu
        .categories
        .iter()
        .any(|c| c.id == storefront.category.id));
    assert!(!menu.products.iter().any(|p| p.id == storefront.product.id));
    let owner_cats = owner_categories(&srv, token).await;
    assert!(find_by_id(&owner_cats, "categories", &storefront.category.id).is_some());
    let owner_prods = owner_products(&srv, token).await;
    assert!(
        find_by_id(&owner_prods, "products", &storefront.product.id).is_some(),
        "owner product list must include rows of inactive categories"
    );

    // Deactivating the product and crust/topping follows the same rule.
    for (path, deactivate) in [
        (
            format!("/api/v1/owner/products/{}", storefront.product.id),
            serde_json::json!({"is_active": false}),
        ),
        (
            format!("/api/v1/owner/crusts/{}", storefront.crust.id),
            serde_json::json!({"is_active": false}),
        ),
        (
            format!("/api/v1/owner/toppings/{}", storefront.topping.id),
            serde_json::json!({"is_active": false}),
        ),
    ] {
        let resp = srv
            .client
            .patch(srv.url(&path))
            .bearer_auth(token)
            .json(&deactivate)
            .send()
            .await
            .expect("deactivate row");
        assert_eq!(resp.status(), StatusCode::OK, "deactivate {path}");
    }

    let menu = public_menu(&srv).await;
    assert!(!menu.products.iter().any(|p| p.id == storefront.product.id));
    assert!(!menu.crusts.iter().any(|c| c.id == storefront.crust.id));
    assert!(!menu.toppings.iter().any(|t| t.id == storefront.topping.id));
    let owner_prods = owner_products(&srv, token).await;
    assert!(find_by_id(&owner_prods, "products", &storefront.product.id).is_some());
    let owner_crusts = owner_crusts(&srv, token).await;
    assert!(find_by_id(&owner_crusts, "crusts", &storefront.crust.id).is_some());
    let owner_tops = owner_toppings(&srv, token).await;
    assert!(find_by_id(&owner_tops, "toppings", &storefront.topping.id).is_some());
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_catalog_owner_crud_update_delete_and_conflicts() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;
    let storefront = seed_full_storefront_via_owner_api(&srv, token, tag, "560001").await;

    // ---- Category lifecycle ----
    let create = srv
        .client
        .post(srv.url("/api/v1/owner/categories"))
        .bearer_auth(token)
        .json(&CreateCategoryRequest {
            name: format!("Craft-{tag}"),
            sort_order: 5,
            is_active: true,
        })
        .send()
        .await
        .expect("create category");
    assert_eq!(create.status(), StatusCode::CREATED);
    let craft: CategoryDto = create.json().await.unwrap();

    let rename = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/categories/{}", craft.id)))
        .bearer_auth(token)
        .json(&UpdateCategoryRequest {
            name: Some(format!("Craft-Renamed-{tag}")),
            sort_order: Some(6),
            is_active: None,
        })
        .send()
        .await
        .expect("rename category");
    assert_eq!(rename.status(), StatusCode::OK);
    let renamed: CategoryDto = rename.json().await.unwrap();
    assert_eq!(renamed.name, format!("Craft-Renamed-{tag}"));
    assert_eq!(renamed.sort_order, 6);

    let duplicate = srv
        .client
        .post(srv.url("/api/v1/owner/categories"))
        .bearer_auth(token)
        .json(&CreateCategoryRequest {
            name: format!("Artisan-{tag}"),
            sort_order: 1,
            is_active: true,
        })
        .send()
        .await
        .expect("duplicate category");
    expect_error(duplicate, StatusCode::CONFLICT, "CATEGORY_EXISTS").await;

    let missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/categories/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateCategoryRequest {
            name: Some("Ghost".to_owned()),
            sort_order: None,
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing category");
    expect_error(missing, StatusCode::NOT_FOUND, "CATEGORY_NOT_FOUND").await;

    // Deleting the productless category removes it; deleting the storefront
    // category with a product soft-deactivates it.
    let delete_craft = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/categories/{}", craft.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete productless category");
    assert_eq!(delete_craft.status(), StatusCode::NO_CONTENT);
    let owner_cats = owner_categories(&srv, token).await;
    assert!(find_by_id(&owner_cats, "categories", &craft.id).is_none());

    let soft_delete = srv
        .client
        .delete(srv.url(&format!(
            "/api/v1/owner/categories/{}",
            storefront.category.id
        )))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete category with product");
    assert_eq!(soft_delete.status(), StatusCode::NO_CONTENT);
    let owner_cats = owner_categories(&srv, token).await;
    let soft_deleted = find_by_id(&owner_cats, "categories", &storefront.category.id)
        .expect("soft-deleted category stays in owner list");
    assert_eq!(soft_deleted["is_active"], false);
    let menu = public_menu(&srv).await;
    assert!(!menu
        .categories
        .iter()
        .any(|c| c.id == storefront.category.id));

    // ---- Product lifecycle ----
    let product_create = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(token)
        .json(&CreateProductRequest {
            category_id: storefront.category.id.clone(),
            name: format!("Diavola-{tag}"),
            description: "Spicy salami".to_owned(),
            is_veg: false,
            is_active: true,
            is_taxable: true,
            variants: vec![
                CreateVariantRequest {
                    size_code: SizeCode::Medium,
                    price_paise: 35_000,
                    is_active: true,
                },
                CreateVariantRequest {
                    size_code: SizeCode::Large,
                    price_paise: 45_000,
                    is_active: true,
                },
            ],
        })
        .send()
        .await
        .expect("create product");
    assert_eq!(product_create.status(), StatusCode::CREATED);
    let diavola: ProductDto = product_create.json().await.unwrap();
    assert_eq!(diavola.variants.len(), 2);

    let variant_add = srv
        .client
        .post(srv.url(&format!("/api/v1/owner/products/{}/variants", diavola.id)))
        .bearer_auth(token)
        .json(&CreateVariantRequest {
            size_code: SizeCode::Regular,
            price_paise: 25_000,
            is_active: true,
        })
        .send()
        .await
        .expect("add variant");
    assert_eq!(variant_add.status(), StatusCode::CREATED);

    let regular_variant = {
        let owner_prods = owner_products(&srv, token).await;
        let prod = find_by_id(&owner_prods, "products", &diavola.id)
            .expect("product in owner list")
            .clone();
        prod["variants"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["size_code"] == "REGULAR")
            .expect("regular variant")["id"]
            .as_str()
            .expect("variant id")
            .to_owned()
    };
    assert_eq!(
        owner_products(&srv, token)
            .await
            .as_array()
            .expect("owner products array")
            .iter()
            .find(|p| p["id"] == diavola.id)
            .expect("product")["variants"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    let variant_patch = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/variants/{regular_variant}")))
        .bearer_auth(token)
        .json(&UpdateVariantRequest {
            price_paise: Some(26_500),
            is_active: None,
        })
        .send()
        .await
        .expect("patch variant");
    assert_eq!(variant_patch.status(), StatusCode::OK);
    let owner_prods = owner_products(&srv, token).await;
    let patched_price = owner_prods
        .as_array()
        .expect("owner products array")
        .iter()
        .find(|p| p["id"] == diavola.id)
        .expect("product")["variants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == regular_variant)
        .expect("regular variant")["price_paise"]
        .as_i64()
        .expect("price");
    assert_eq!(patched_price, 26_500);

    let variant_missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/variants/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateVariantRequest {
            price_paise: Some(1),
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing variant");
    expect_error(variant_missing, StatusCode::NOT_FOUND, "VARIANT_NOT_FOUND").await;

    let product_missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/products/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateProductRequest {
            category_id: None,
            name: Some("Ghost".to_owned()),
            description: None,
            is_veg: None,
            is_active: None,
            is_taxable: None,
        })
        .send()
        .await
        .expect("patch missing product");
    expect_error(product_missing, StatusCode::NOT_FOUND, "PRODUCT_NOT_FOUND").await;

    let product_rename = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/products/{}", diavola.id)))
        .bearer_auth(token)
        .json(&UpdateProductRequest {
            category_id: None,
            name: Some(format!("Diavola-Renamed-{tag}")),
            description: None,
            is_veg: None,
            is_active: None,
            is_taxable: None,
        })
        .send()
        .await
        .expect("rename product");
    assert_eq!(product_rename.status(), StatusCode::OK);

    let product_delete = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/products/{}", diavola.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete product");
    assert_eq!(product_delete.status(), StatusCode::NO_CONTENT);
    let owner_prods = owner_products(&srv, token).await;
    assert!(find_by_id(&owner_prods, "products", &diavola.id).is_none());

    // ---- Crust and topping update/conflict paths ----
    let crust_create = srv
        .client
        .post(srv.url("/api/v1/owner/crusts"))
        .bearer_auth(token)
        .json(&CreateCrustRequest {
            name: format!("Thin-{tag}"),
            extra_price_paise: 3_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create crust");
    assert_eq!(crust_create.status(), StatusCode::CREATED);
    let crust: CrustOptionDto = crust_create.json().await.unwrap();

    let crust_dup = srv
        .client
        .post(srv.url("/api/v1/owner/crusts"))
        .bearer_auth(token)
        .json(&CreateCrustRequest {
            name: format!("Sourdough-{tag}"),
            extra_price_paise: 5_000,
            is_active: true,
        })
        .send()
        .await
        .expect("duplicate crust");
    expect_error(crust_dup, StatusCode::CONFLICT, "CRUST_EXISTS").await;

    let crust_patch = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/crusts/{}", crust.id)))
        .bearer_auth(token)
        .json(&UpdateCrustRequest {
            name: Some(format!("Thin-Renamed-{tag}")),
            extra_price_paise: Some(3_500),
            is_active: None,
        })
        .send()
        .await
        .expect("patch crust");
    assert_eq!(crust_patch.status(), StatusCode::OK);
    let owner_crusts = owner_crusts(&srv, token).await;
    assert_eq!(
        find_by_id(&owner_crusts, "crusts", &crust.id).expect("crust")["name"],
        format!("Thin-Renamed-{tag}")
    );

    let crust_missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/crusts/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateCrustRequest {
            name: Some("Ghost".to_owned()),
            extra_price_paise: None,
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing crust");
    expect_error(crust_missing, StatusCode::NOT_FOUND, "CRUST_NOT_FOUND").await;

    let topping_create = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(token)
        .json(&CreateToppingRequest {
            name: format!("Basil-{tag}"),
            is_veg: true,
            extra_price_paise: 1_000,
            is_active: true,
        })
        .send()
        .await
        .expect("create topping");
    assert_eq!(topping_create.status(), StatusCode::CREATED);
    let basil: ToppingDto = topping_create.json().await.unwrap();

    let topping_dup = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(token)
        .json(&CreateToppingRequest {
            name: format!("Burrata-{tag}"),
            is_veg: true,
            extra_price_paise: 5_000,
            is_active: true,
        })
        .send()
        .await
        .expect("duplicate topping");
    expect_error(topping_dup, StatusCode::CONFLICT, "TOPPING_EXISTS").await;

    let topping_patch = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/toppings/{}", basil.id)))
        .bearer_auth(token)
        .json(&UpdateToppingRequest {
            name: Some(format!("Basil-Renamed-{tag}")),
            is_veg: None,
            extra_price_paise: Some(1_200),
            is_active: None,
        })
        .send()
        .await
        .expect("patch topping");
    assert_eq!(topping_patch.status(), StatusCode::OK);
    let owner_tops = owner_toppings(&srv, token).await;
    assert_eq!(
        find_by_id(&owner_tops, "toppings", &basil.id).expect("topping")["name"],
        format!("Basil-Renamed-{tag}")
    );

    let topping_missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/toppings/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateToppingRequest {
            name: Some("Ghost".to_owned()),
            is_veg: None,
            extra_price_paise: None,
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing topping");
    expect_error(topping_missing, StatusCode::NOT_FOUND, "TOPPING_NOT_FOUND").await;
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_catalog_owner_rbac_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, kitchen) = srv
        .create_and_login_kitchen_staff(&owner.access_token, tag)
        .await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;

    // A scratch category/product/crust/topping gives PATCH/DELETE targets that
    // the owner may mutate inside this test.
    let scratch_category = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/categories"))
            .bearer_auth(&owner.access_token)
            .json(&CreateCategoryRequest {
                name: format!("Scratch-{tag}"),
                sort_order: 1,
                is_active: true,
            })
            .send()
            .await
            .expect("scratch category");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let cat: CategoryDto = resp.json().await.unwrap();
        cat
    };
    let scratch_crust = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/crusts"))
            .bearer_auth(&owner.access_token)
            .json(&CreateCrustRequest {
                name: format!("RBAC-Crust-{tag}"),
                extra_price_paise: 1_000,
                is_active: true,
            })
            .send()
            .await
            .expect("scratch crust");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let crust: CrustOptionDto = resp.json().await.unwrap();
        crust
    };
    let scratch_topping = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&owner.access_token)
            .json(&CreateToppingRequest {
                name: format!("RBAC-Topping-{tag}"),
                is_veg: true,
                extra_price_paise: 1_000,
                is_active: true,
            })
            .send()
            .await
            .expect("scratch topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: ToppingDto = resp.json().await.unwrap();
        topping
    };
    let scratch_product = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/products"))
            .bearer_auth(&owner.access_token)
            .json(&CreateProductRequest {
                category_id: scratch_category.id.clone(),
                name: format!("RBAC-Product-{tag}"),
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
            .expect("scratch product");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let product: ProductDto = resp.json().await.unwrap();
        product
    };
    let scratch_variant = scratch_product.variants[0].id.clone();

    // (method, path, success status) across every owner catalog write class.
    let owner_writes: Vec<(reqwest::Method, String, serde_json::Value, StatusCode)> = vec![
        (
            reqwest::Method::POST,
            "/api/v1/owner/categories".to_owned(),
            serde_json::json!({"name": format!("RBAC-Cat-{tag}"), "sort_order": 2, "is_active": true}),
            StatusCode::CREATED,
        ),
        (
            reqwest::Method::PATCH,
            format!("/api/v1/owner/categories/{}", scratch_category.id),
            serde_json::json!({"sort_order": 3}),
            StatusCode::OK,
        ),
        (
            reqwest::Method::POST,
            "/api/v1/owner/products".to_owned(),
            serde_json::json!({
                "category_id": scratch_category.id,
                "name": format!("RBAC-Prod2-{tag}"),
                "description": "",
                "is_veg": true,
                "is_active": true,
                "is_taxable": true,
                "variants": [{"size_code": "MEDIUM", "price_paise": 11_000, "is_active": true}]
            }),
            StatusCode::CREATED,
        ),
        (
            reqwest::Method::PATCH,
            format!("/api/v1/owner/products/{}", scratch_product.id),
            serde_json::json!({"is_taxable": false}),
            StatusCode::OK,
        ),
        (
            reqwest::Method::POST,
            format!("/api/v1/owner/products/{}/variants", scratch_product.id),
            serde_json::json!({"size_code": "LARGE", "price_paise": 12_000, "is_active": true}),
            StatusCode::CREATED,
        ),
        (
            reqwest::Method::PATCH,
            format!("/api/v1/owner/variants/{scratch_variant}"),
            serde_json::json!({"is_active": false}),
            StatusCode::OK,
        ),
        (
            reqwest::Method::POST,
            "/api/v1/owner/crusts".to_owned(),
            serde_json::json!({"name": format!("RBAC-Crust2-{tag}"), "extra_price_paise": 500, "is_active": true}),
            StatusCode::CREATED,
        ),
        (
            reqwest::Method::PATCH,
            format!("/api/v1/owner/crusts/{}", scratch_crust.id),
            serde_json::json!({"extra_price_paise": 600}),
            StatusCode::OK,
        ),
        (
            reqwest::Method::POST,
            "/api/v1/owner/toppings".to_owned(),
            serde_json::json!({"name": format!("RBAC-Top2-{tag}"), "is_veg": true, "extra_price_paise": 500, "is_active": true}),
            StatusCode::CREATED,
        ),
        (
            reqwest::Method::PATCH,
            format!("/api/v1/owner/toppings/{}", scratch_topping.id),
            serde_json::json!({"extra_price_paise": 700}),
            StatusCode::OK,
        ),
    ];

    for (method, path, body, success) in owner_writes {
        let url = srv.url(&path);
        let name = format!("{method} {path}");

        let anonymous = srv
            .client
            .request(method.clone(), &url)
            .json(&body)
            .send()
            .await
            .unwrap_or_else(|err| panic!("{name} anonymous request: {err}"));
        assert_eq!(
            anonymous.status(),
            StatusCode::UNAUTHORIZED,
            "{name} must reject missing tokens"
        );

        for (who, token) in [
            ("customer", &customer.access_token),
            ("kitchen", &kitchen.access_token),
        ] {
            let resp = srv
                .client
                .request(method.clone(), &url)
                .bearer_auth(token)
                .json(&body)
                .send()
                .await
                .unwrap_or_else(|err| panic!("{name} {who} request: {err}"));
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "{name} must reject {who}"
            );
            expect_error(resp, StatusCode::FORBIDDEN, "MISSING_PERMISSION").await;
        }

        let owner_resp = srv
            .client
            .request(method, &url)
            .bearer_auth(&owner.access_token)
            .json(&body)
            .send()
            .await
            .unwrap_or_else(|err| panic!("{name} owner request: {err}"));
        assert_eq!(
            owner_resp.status(),
            success,
            "{name} owner success mismatch: {:?}",
            owner_resp.text().await.unwrap_or_default()
        );
    }

    // Public catalog reads stay open to authenticated customers.
    for path in ["/api/v1/catalog/categories", "/api/v1/catalog/menu"] {
        let resp = srv
            .client
            .get(srv.url(path))
            .bearer_auth(&customer.access_token)
            .send()
            .await
            .expect("public read as customer");
        assert_eq!(resp.status(), StatusCode::OK, "public read {path}");
    }
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_catalog_public_menu_cache_invalidation_after_owner_writes() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;

    // Warm the cache, then verify each owner write class is reflected on the
    // very next public read.
    let warm = public_menu(&srv).await;
    assert!(warm.categories.is_empty(), "fresh store has no categories");

    let create = srv
        .client
        .post(srv.url("/api/v1/owner/categories"))
        .bearer_auth(token)
        .json(&CreateCategoryRequest {
            name: format!("Cache-{tag}"),
            sort_order: 1,
            is_active: true,
        })
        .send()
        .await
        .expect("create category");
    assert_eq!(create.status(), StatusCode::CREATED);
    let category: CategoryDto = create.json().await.unwrap();

    let after_create = public_menu(&srv).await;
    assert!(
        after_create.categories.iter().any(|c| c.id == category.id),
        "menu must reflect category create immediately (cache invalidated)"
    );

    let rename = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/categories/{}", category.id)))
        .bearer_auth(token)
        .json(&UpdateCategoryRequest {
            name: Some(format!("Cache-Renamed-{tag}")),
            sort_order: None,
            is_active: None,
        })
        .send()
        .await
        .expect("rename category");
    assert_eq!(rename.status(), StatusCode::OK);
    let after_rename = public_menu(&srv).await;
    assert_eq!(
        after_rename
            .categories
            .iter()
            .find(|c| c.id == category.id)
            .expect("renamed category")
            .name,
        format!("Cache-Renamed-{tag}"),
        "menu must reflect category update immediately"
    );

    let product_create = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(token)
        .json(&CreateProductRequest {
            category_id: category.id.clone(),
            name: format!("Cache-Product-{tag}"),
            description: String::new(),
            is_veg: true,
            is_active: true,
            is_taxable: true,
            variants: vec![CreateVariantRequest {
                size_code: SizeCode::Medium,
                price_paise: 15_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create product");
    assert_eq!(product_create.status(), StatusCode::CREATED);
    let product: ProductDto = product_create.json().await.unwrap();

    let after_product_create = public_menu(&srv).await;
    assert!(
        after_product_create
            .products
            .iter()
            .any(|p| p.id == product.id),
        "menu must reflect product create immediately"
    );

    let product_deactivate = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/products/{}", product.id)))
        .bearer_auth(token)
        .json(&UpdateProductRequest {
            category_id: None,
            name: None,
            description: None,
            is_veg: None,
            is_active: Some(false),
            is_taxable: None,
        })
        .send()
        .await
        .expect("deactivate product");
    assert_eq!(product_deactivate.status(), StatusCode::OK);
    let after_product_deactivate = public_menu(&srv).await;
    assert!(
        !after_product_deactivate
            .products
            .iter()
            .any(|p| p.id == product.id),
        "menu must reflect product deactivation immediately"
    );

    let category_delete = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/categories/{}", category.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete category");
    assert_eq!(category_delete.status(), StatusCode::NO_CONTENT);
    let after_delete = public_menu(&srv).await;
    assert!(
        !after_delete.categories.iter().any(|c| c.id == category.id),
        "menu must reflect category delete immediately"
    );
}
