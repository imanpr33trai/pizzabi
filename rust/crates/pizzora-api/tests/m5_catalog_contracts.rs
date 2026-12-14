//! M5-T01 hermetic catalog contract tests.
//!
//! These tests consume the M5-T08.1 baseline (`common::m5`) and add the catalog
//! slice that stays provable without PostgreSQL: route/permission/ID
//! traceability for the `M5-CAT` inventory, crust/topping/variant/category
//! fixture round trips, and create-path service validations that run before the
//! first database query. Live visibility, CRUD success, RBAC, and cache
//! invalidation remain gated on the authorized disposable PostgreSQL
//! environment and are intentionally not asserted here.

mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use common::m5::contract::{AuthContract, Surface, COMMERCE_ROUTES, KNOWN_CONTRACT_GAPS};
use common::m5::fixtures::*;
use common::m5::harness::{audit_context, lazy_pool};
use common::MockObjectStorageClient;
use pizzora_api::services::catalog::CatalogService;
use pizzora_api::services::categories::CategoriesService;
use pizzora_db::InMemoryCacheStore;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

fn round_trip<T>(value: &T) -> Value
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_value(value).expect("fixture serializes");
    let decoded: T = serde_json::from_value(json.clone()).expect("fixture deserializes");
    assert_eq!(&decoded, value, "JSON round trip must preserve the DTO");
    json
}

fn api_error_code(error: pizzora_api::error::ApiError) -> String {
    error.code
}

#[test]
fn catalog_route_inventory_matches_the_accepted_m5_surface() {
    let catalog: Vec<_> = COMMERCE_ROUTES
        .iter()
        .filter(|route| route.surface == Surface::Catalog)
        .collect();
    assert_eq!(catalog.len(), 21, "the M5-CAT inventory must stay complete");

    let mut ids = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    for route in &catalog {
        assert!(
            ids.insert(route.id),
            "duplicate catalog scenario ID {}",
            route.id
        );
        assert!(
            pairs.insert((route.method, route.path)),
            "duplicate catalog route {} {}",
            route.method,
            route.path
        );
        assert!(!route.response_dto.is_empty(), "{} response DTO", route.id);
        assert!(
            !route.success_status.is_empty(),
            "{} success status",
            route.id
        );
    }

    // Plan §4.1 catalog inventory: public reads plus owner CRUD, variants,
    // crusts, toppings, and the image lifecycle under owner:catalog_manage.
    for expected in [
        ("GET", "/api/v1/catalog/categories"),
        ("GET", "/api/v1/catalog/menu"),
        ("GET", "/api/v1/owner/categories"),
        ("POST", "/api/v1/owner/categories"),
        ("PATCH", "/api/v1/owner/categories/{id}"),
        ("DELETE", "/api/v1/owner/categories/{id}"),
        ("GET", "/api/v1/owner/products"),
        ("POST", "/api/v1/owner/products"),
        ("PATCH", "/api/v1/owner/products/{id}"),
        ("DELETE", "/api/v1/owner/products/{id}"),
        ("POST", "/api/v1/owner/products/{id}/variants"),
        ("PATCH", "/api/v1/owner/variants/{id}"),
        ("POST", "/api/v1/owner/products/{id}/images/presign"),
        ("POST", "/api/v1/owner/products/{id}/images/confirm"),
        ("DELETE", "/api/v1/owner/products/{id}/images/{imgId}"),
        ("GET", "/api/v1/owner/crusts"),
        ("POST", "/api/v1/owner/crusts"),
        ("PATCH", "/api/v1/owner/crusts/{id}"),
        ("GET", "/api/v1/owner/toppings"),
        ("POST", "/api/v1/owner/toppings"),
        ("PATCH", "/api/v1/owner/toppings/{id}"),
    ] {
        assert!(
            pairs.contains(&expected),
            "M5-CAT inventory is missing {expected:?}"
        );
    }

    let public_rows: Vec<_> = catalog
        .iter()
        .filter(|route| matches!(route.auth, AuthContract::Public))
        .map(|route| (route.method, route.path))
        .collect();
    assert_eq!(
        public_rows.len(),
        2,
        "public menu and category reads stay unauthenticated"
    );
    for route in &catalog {
        match route.auth {
            AuthContract::Public => {}
            AuthContract::Permission("owner:catalog_manage") => {}
            other => panic!("{} must use owner:catalog_manage, got {other:?}", route.id),
        }
    }

    // Public display stays active-only and owner lists stay separate routes.
    assert!(catalog.iter().any(|route| route.id == "M5-CAT-001"));
    assert!(catalog.iter().any(|route| route.id == "M5-CAT-003"));
}

#[test]
fn catalog_modifier_fixtures_round_trip_with_canonical_wire_fields() {
    let category = round_trip(&create_category_request());
    assert_eq!(category["name"], "M5 Contract Category");
    let stored_category = round_trip(&category_dto());
    assert_eq!(stored_category["id"], CATEGORY_ID);
    assert_eq!(stored_category["created_at"], FIXED_TIMESTAMP);

    let variant_request = round_trip(&create_variant_request());
    assert_eq!(variant_request["size_code"], "MEDIUM");
    assert_eq!(variant_request["price_paise"], 30_000);
    let variant = round_trip(&product_variant_dto());
    assert_eq!(variant["product_id"], PRODUCT_ID);

    let crust_request = round_trip(&create_crust_request());
    assert_eq!(crust_request["extra_price_paise"], 5_000);
    let crust = round_trip(&crust_dto());
    assert_eq!(crust["id"], CRUST_ID);
    assert_eq!(crust["name"], "M5 Sourdough");

    let topping_request = round_trip(&create_topping_request());
    assert_eq!(topping_request["is_veg"], true);
    let topping = round_trip(&topping_dto());
    assert_eq!(topping["id"], TOPPING_ID);
    assert_eq!(topping["extra_price_paise"], 5_000);
}

#[tokio::test]
async fn category_creation_validation_is_hermetic() {
    let service = CategoriesService::new(lazy_pool(), Arc::new(InMemoryCacheStore::new()));

    let mut blank_name = create_category_request();
    blank_name.name = "   ".to_owned();
    let error = service
        .create_category(&blank_name, &audit_context())
        .await
        .expect_err("blank category name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_CATEGORY_NAME");

    let mut long_name = create_category_request();
    long_name.name = "x".repeat(81);
    let error = service
        .create_category(&long_name, &audit_context())
        .await
        .expect_err("81-character category name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_CATEGORY_NAME");

    let mut negative_sort = create_category_request();
    negative_sort.sort_order = -1;
    let error = service
        .create_category(&negative_sort, &audit_context())
        .await
        .expect_err("negative sort_order must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_SORT_ORDER");
}

#[tokio::test]
async fn crust_and_topping_creation_validation_is_hermetic() {
    let service = CatalogService::new(
        lazy_pool(),
        Arc::new(InMemoryCacheStore::new()),
        Arc::new(MockObjectStorageClient::new()),
    );

    let mut blank_crust = create_crust_request();
    blank_crust.name = " ".to_owned();
    let error = service
        .create_crust(&blank_crust, &audit_context())
        .await
        .expect_err("blank crust name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_CRUST_NAME");

    let mut negative_crust_price = create_crust_request();
    negative_crust_price.extra_price_paise = -1;
    let error = service
        .create_crust(&negative_crust_price, &audit_context())
        .await
        .expect_err("negative crust price must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PRICE");

    let mut blank_topping = create_topping_request();
    blank_topping.name = String::new();
    let error = service
        .create_topping(&blank_topping, &audit_context())
        .await
        .expect_err("blank topping name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_TOPPING_NAME");

    let mut negative_topping_price = create_topping_request();
    negative_topping_price.extra_price_paise = -1;
    let error = service
        .create_topping(&negative_topping_price, &audit_context())
        .await
        .expect_err("negative topping price must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PRICE");
}

#[tokio::test]
async fn variant_creation_price_validation_is_hermetic() {
    let service = CatalogService::new(
        lazy_pool(),
        Arc::new(InMemoryCacheStore::new()),
        Arc::new(MockObjectStorageClient::new()),
    );
    let product = uuid::Uuid::parse_str(PRODUCT_ID).expect("product UUID fixture");

    let mut negative_price = create_variant_request();
    negative_price.price_paise = -1;
    let error = service
        .add_variant(product, &negative_price, &audit_context())
        .await
        .expect_err("negative variant price must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_PRICE");
}

#[test]
fn openapi_owner_catalog_methods_match_the_documented_subset() {
    let document = pizzora_api::openapi::build_openapi_document("https://api.example.invalid");
    let paths = document["paths"].as_object().expect("OpenAPI paths");

    // Documented owner catalog operations today.
    for (path, method) in [
        ("/api/v1/owner/categories", "get"),
        ("/api/v1/owner/categories", "post"),
        ("/api/v1/owner/products", "get"),
        ("/api/v1/owner/products", "post"),
        ("/api/v1/owner/products/{id}/images/presign", "post"),
        ("/api/v1/owner/products/{id}/images/confirm", "post"),
    ] {
        assert!(
            paths[path]
                .as_object()
                .unwrap_or_else(|| panic!("missing OpenAPI path {path}"))
                .contains_key(method),
            "OpenAPI {path} must document {method}"
        );
    }

    // Owner-approved T08.2 expansion: item-level catalog, crust, topping, and
    // image routes are now documented. The former absence assertion is only a
    // historical baseline; every newly documented method must be present.
    let gap_registered = KNOWN_CONTRACT_GAPS
        .iter()
        .any(|gap| gap.id == "OPENAPI-ITEM-ROUTES");
    assert!(gap_registered, "OPENAPI-ITEM-ROUTES must stay registered");
    for (path, methods) in [
        ("/api/v1/owner/categories/{id}", &["patch", "delete"][..]),
        ("/api/v1/owner/products/{id}", &["patch", "delete"][..]),
        ("/api/v1/owner/products/{id}/variants", &["post"][..]),
        ("/api/v1/owner/variants/{id}", &["patch"][..]),
        ("/api/v1/owner/crusts", &["get", "post"][..]),
        ("/api/v1/owner/crusts/{id}", &["patch"][..]),
        ("/api/v1/owner/toppings", &["get", "post"][..]),
        ("/api/v1/owner/toppings/{id}", &["patch"][..]),
        (
            "/api/v1/owner/products/{id}/images/{imgId}",
            &["delete"][..],
        ),
    ] {
        for method in methods {
            assert!(
                paths[path]
                    .as_object()
                    .unwrap_or_else(|| panic!("missing OpenAPI path {path}"))
                    .contains_key(*method),
                "OpenAPI {path} must document {method}"
            );
        }
    }
}
