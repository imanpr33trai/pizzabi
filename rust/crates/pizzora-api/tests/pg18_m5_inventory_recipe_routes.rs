//! M5-T08.2 prerequisite (owner-approved 2026-12-13, M5_T08_2_EXACT_SHA_PLAN.md
//! §5/§6/§10) focused live verification for the owner inventory and recipe
//! routes M5-CHK-S01 through M5-CHK-S07. Verification only — no production
//! behavior is changed or invented; every assertion mirrors the accepted
//! source contract in `routes/owner_ops.rs`, `services/recipes.rs`, and
//! `pizzora-db/src/inventory.rs`.
//!
//! Coverage: owner-only RBAC (customer and kitchen staff rejected with 403
//! MISSING_PERMISSION on all seven routes), inventory list/create with
//! on-hand/reserved/available fields and the initial RESTOCK ledger entry,
//! inventory update with INVALID_UUID/INGREDIENT_NOT_FOUND/validation errors,
//! inventory adjust with operation_id idempotent replay and
//! OPERATION_ID_CONFLICT, immutable newest-first ledger history, and recipe
//! overview/replace round-trips for variant/crust/topping targets. Each test
//! asserts zero unintended cart/order residue.
//!
//! Runs against a fresh isolated `pizzora_it_%` PostgreSQL database created
//! by `setup_pool()`; serial execution; no external services.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    PutRecipeRequest, RecipeBindingDto, RecipeIngredientLineRequest, RecipeTargetType,
    RecipesOverviewResponse,
};
use pizzora_db::{
    new_uuid_v4, AdjustInventoryRequest, CreateIngredientRequest, IngredientUnit, InventoryItemDto,
    InventoryLedgerEntryDto, InventoryLedgerReason, UpdateIngredientRequest,
};
use reqwest::{Method, StatusCode};
use serde_json::json;

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    kitchen_token: String,
}

async fn seed_owner_roles_and_storefront(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;
    let (_, kitchen) = srv
        .create_and_login_kitchen_staff(&owner.access_token, tag)
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, "560001").await;
    Seed {
        storefront,
        owner_token: owner.access_token,
        customer_token: customer.access_token,
        kitchen_token: kitchen.access_token,
    }
}

async fn expect_error_envelope(
    response: reqwest::Response,
    status: StatusCode,
    code: &str,
) -> pizzora_api::error::ApiErrorEnvelope {
    let actual = response.status();
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|error| {
            panic!(
                "expected {status} {code} envelope, got {actual} with body {} ({error})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope:?}");
    assert_eq!(envelope.error.code, code, "unexpected error code");
    envelope
}

fn ingredient_request(name: &str, threshold: i64, initial_stock: i64) -> CreateIngredientRequest {
    CreateIngredientRequest {
        name: name.to_owned(),
        unit: IngredientUnit::Grams,
        low_stock_threshold: threshold,
        initial_stock_qty: initial_stock,
        is_active: true,
    }
}

async fn create_ingredient(
    srv: &TestServer,
    token: &str,
    request: &CreateIngredientRequest,
) -> InventoryItemDto {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/inventory"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create ingredient");
    let status = response.status();
    let body = response.text().await.expect("ingredient body");
    assert_eq!(status, StatusCode::CREATED, "ingredient body: {body}");
    serde_json::from_str(&body).expect("InventoryItemDto")
}

async fn list_inventory(srv: &TestServer, token: &str) -> Vec<InventoryItemDto> {
    let response = srv
        .client
        .get(srv.url("/api/v1/owner/inventory"))
        .bearer_auth(token)
        .send()
        .await
        .expect("list inventory");
    assert_eq!(response.status(), StatusCode::OK);
    response.json().await.expect("Vec<InventoryItemDto>")
}

async fn patch_ingredient(
    srv: &TestServer,
    token: &str,
    id: &str,
    body: &UpdateIngredientRequest,
) -> reqwest::Response {
    srv.client
        .patch(srv.url(&format!("/api/v1/owner/inventory/{id}")))
        .bearer_auth(token)
        .json(body)
        .send()
        .await
        .expect("patch ingredient")
}

async fn adjust_inventory(
    srv: &TestServer,
    token: &str,
    request: &AdjustInventoryRequest,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/owner/inventory/adjust"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("adjust inventory")
}

async fn list_ledger(
    srv: &TestServer,
    token: &str,
    ingredient_id: Option<&str>,
) -> Vec<InventoryLedgerEntryDto> {
    let url = match ingredient_id {
        Some(id) => format!("/api/v1/owner/inventory/ledger?ingredient_id={id}"),
        None => "/api/v1/owner/inventory/ledger".to_owned(),
    };
    let response = srv
        .client
        .get(srv.url(&url))
        .bearer_auth(token)
        .send()
        .await
        .expect("list ledger");
    assert_eq!(response.status(), StatusCode::OK);
    response.json().await.expect("Vec<InventoryLedgerEntryDto>")
}

async fn get_recipes(srv: &TestServer, token: &str) -> RecipesOverviewResponse {
    let response = srv
        .client
        .get(srv.url("/api/v1/owner/recipes"))
        .bearer_auth(token)
        .send()
        .await
        .expect("get recipes");
    assert_eq!(response.status(), StatusCode::OK);
    response.json().await.expect("RecipesOverviewResponse")
}

async fn put_recipe(
    srv: &TestServer,
    token: &str,
    request: &PutRecipeRequest,
) -> reqwest::Response {
    srv.client
        .put(srv.url("/api/v1/owner/recipes"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("put recipe")
}

async fn assert_no_cart_or_order_residue(srv: &TestServer) {
    let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM cart_items")
        .fetch_one(&srv.pool)
        .await
        .expect("cart item count");
    let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&srv.pool)
        .await
        .expect("order count");
    assert_eq!(cart_count, 0, "unexpected cart residue");
    assert_eq!(order_count, 0, "unexpected order residue");
}

/// M5-CHK-S01..S07: every owner inventory/recipe route rejects customer and
/// kitchen staff with 403 MISSING_PERMISSION and succeeds for the owner with
/// the contract status. Rejected attempts must not mutate state.
#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk_s01_s07_owner_only_rbac_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_owner_roles_and_storefront(&srv, tag).await;
    let ingredient = create_ingredient(
        &srv,
        &seed.owner_token,
        &ingredient_request(&format!("RbacBase-{tag}"), 100, 1_000),
    )
    .await;

    // (route id, method, path, body, owner success status)
    let routes: Vec<(&str, Method, String, serde_json::Value, StatusCode)> = vec![
        (
            "M5-CHK-S01",
            Method::GET,
            "/api/v1/owner/inventory".to_owned(),
            json!(null),
            StatusCode::OK,
        ),
        (
            "M5-CHK-S02",
            Method::POST,
            "/api/v1/owner/inventory".to_owned(),
            json!({
                "name": format!("RbacCreate-{tag}"),
                "unit": "GRAMS",
                "low_stock_threshold": 50,
                "initial_stock_qty": 250,
                "is_active": true
            }),
            StatusCode::CREATED,
        ),
        (
            "M5-CHK-S03",
            Method::PATCH,
            format!("/api/v1/owner/inventory/{}", ingredient.ingredient_id),
            json!({ "low_stock_threshold": 42 }),
            StatusCode::OK,
        ),
        (
            "M5-CHK-S04",
            Method::POST,
            "/api/v1/owner/inventory/adjust".to_owned(),
            json!({
                "ingredient_id": ingredient.ingredient_id,
                "operation_id": format!("rbac-adjust-{tag}"),
                "delta_qty": 10,
                "reason": "RESTOCK"
            }),
            StatusCode::OK,
        ),
        (
            "M5-CHK-S05",
            Method::GET,
            format!(
                "/api/v1/owner/inventory/ledger?ingredient_id={}",
                ingredient.ingredient_id
            ),
            json!(null),
            StatusCode::OK,
        ),
        (
            "M5-CHK-S06",
            Method::GET,
            "/api/v1/owner/recipes".to_owned(),
            json!(null),
            StatusCode::OK,
        ),
        (
            "M5-CHK-S07",
            Method::PUT,
            "/api/v1/owner/recipes".to_owned(),
            json!({
                "target_type": "CRUST",
                "target_id": seed.storefront.crust.id,
                "ingredients": [{
                    "ingredient_id": ingredient.ingredient_id,
                    "quantity": 100
                }]
            }),
            StatusCode::OK,
        ),
    ];

    for (route_id, method, path, body, owner_status) in routes {
        for (role, token) in [
            ("customer", &seed.customer_token),
            ("kitchen", &seed.kitchen_token),
        ] {
            let response = srv
                .client
                .request(method.clone(), srv.url(&path))
                .bearer_auth(token)
                .json(&body)
                .send()
                .await
                .unwrap_or_else(|err| panic!("{route_id} {role} request: {err}"));
            expect_error_envelope(response, StatusCode::FORBIDDEN, "MISSING_PERMISSION").await;
        }
        let owner_response = srv
            .client
            .request(method, srv.url(&path))
            .bearer_auth(&seed.owner_token)
            .json(&body)
            .send()
            .await
            .unwrap_or_else(|err| panic!("{route_id} owner request: {err}"));
        let actual = owner_response.status();
        assert_eq!(actual, owner_status, "{route_id} owner must succeed");
    }

    // Rejected create attempts must not have inserted ingredients: only the
    // two seeded fixture ingredients, the RBAC base ingredient, and the single
    // owner-created RbacCreate ingredient exist.
    let items = list_inventory(&srv, &seed.owner_token).await;
    assert!(
        items
            .iter()
            .all(|item| !item.name.starts_with("RbacCreate-")
                || item.name == format!("RbacCreate-{tag}")),
        "customer/kitchen create attempts must not persist ingredients"
    );
    let rbac_create_count = items
        .iter()
        .filter(|item| item.name == format!("RbacCreate-{tag}"))
        .count();
    assert_eq!(rbac_create_count, 1, "exactly one owner-created ingredient");
    assert_no_cart_or_order_residue(&srv).await;
}

/// M5-CHK-S01/S02: list returns created ingredients with on-hand/reserved/
/// available fields in name order; create persists initial stock and exactly
/// one initial RESTOCK ledger entry (none for a zero initial quantity).
#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk_s01_s02_inventory_list_create_initial_ledger() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;

    let dough = create_ingredient(
        &srv,
        token,
        &ingredient_request(&format!("Dough-{tag}"), 500, 2_000),
    )
    .await;
    assert_eq!(dough.unit, IngredientUnit::Grams);
    assert_eq!(dough.low_stock_threshold, 500);
    assert_eq!(dough.on_hand_qty, 2_000);
    assert_eq!(dough.reserved_qty, 0);
    assert_eq!(dough.available_qty, 2_000);
    assert!(!dough.is_low_stock, "2000 available > 500 threshold");
    assert!(dough.is_active);

    let zero = create_ingredient(
        &srv,
        token,
        &ingredient_request(&format!("Empty-{tag}"), 100, 0),
    )
    .await;
    assert_eq!(zero.on_hand_qty, 0);
    assert_eq!(zero.available_qty, 0);
    assert!(zero.is_low_stock, "0 available <= 100 threshold");

    // List returns both ingredients ordered by name ASC, with stock fields.
    let items = list_inventory(&srv, token).await;
    assert_eq!(items.len(), 2, "only the two created ingredients exist");
    assert_eq!(items[0].name, format!("Dough-{tag}"));
    assert_eq!(items[1].name, format!("Empty-{tag}"));
    assert_eq!(items[0].ingredient_id, dough.ingredient_id);
    assert_eq!(items[1].ingredient_id, zero.ingredient_id);

    // The initial stock produces exactly one RESTOCK ledger entry with the
    // deterministic `initial:{ingredient_id}` operation id.
    let dough_ledger = list_ledger(&srv, token, Some(&dough.ingredient_id)).await;
    assert_eq!(dough_ledger.len(), 1);
    let initial = &dough_ledger[0];
    assert_eq!(
        initial.operation_id,
        format!("initial:{}", dough.ingredient_id)
    );
    assert_eq!(initial.reason, InventoryLedgerReason::Restock);
    assert_eq!(initial.delta_on_hand, 2_000);
    assert_eq!(initial.delta_reserved, 0);
    assert_eq!(initial.ingredient_id, dough.ingredient_id);
    assert_eq!(initial.ingredient_name, format!("Dough-{tag}"));
    assert_eq!(initial.unit, IngredientUnit::Grams);
    assert!(initial.order_id.is_none(), "initial stock has no order");

    // Zero initial stock creates no ledger rows.
    let zero_ledger = list_ledger(&srv, token, Some(&zero.ingredient_id)).await;
    assert!(zero_ledger.is_empty());
    assert_no_cart_or_order_residue(&srv).await;
}

/// M5-CHK-S03: PATCH updates allowed fields and returns the updated DTO with
/// stock untouched; invalid UUID, unknown ingredient, and validation errors
/// follow the accepted contract.
#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk_s03_inventory_update_and_errors() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;

    let created = create_ingredient(
        &srv,
        token,
        &ingredient_request(&format!("UpdateMe-{tag}"), 100, 1_000),
    )
    .await;

    let response = patch_ingredient(
        &srv,
        token,
        &created.ingredient_id,
        &UpdateIngredientRequest {
            name: Some(format!("Renamed-{tag}")),
            unit: None,
            low_stock_threshold: Some(200),
            is_active: Some(false),
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated: InventoryItemDto = response.json().await.expect("updated DTO");
    assert_eq!(updated.name, format!("Renamed-{tag}"));
    assert_eq!(updated.low_stock_threshold, 200);
    assert!(!updated.is_active);
    assert_eq!(updated.unit, IngredientUnit::Grams, "unit unchanged");
    assert_eq!(updated.on_hand_qty, 1_000, "stock untouched by PATCH");
    assert_eq!(updated.reserved_qty, 0);
    assert_eq!(updated.available_qty, 1_000);

    // Unit is an allowed update field.
    let response = patch_ingredient(
        &srv,
        token,
        &created.ingredient_id,
        &UpdateIngredientRequest {
            unit: Some(IngredientUnit::Units),
            ..Default::default()
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated: InventoryItemDto = response.json().await.expect("updated DTO");
    assert_eq!(updated.unit, IngredientUnit::Units);
    assert_eq!(updated.name, format!("Renamed-{tag}"), "name unchanged");

    // Invalid UUID is rejected per the route contract.
    let response = patch_ingredient(
        &srv,
        token,
        "not-a-uuid",
        &UpdateIngredientRequest::default(),
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_UUID").await;

    // Unknown but well-formed ingredient id is a 404 INGREDIENT_NOT_FOUND.
    let response = patch_ingredient(
        &srv,
        token,
        &new_uuid_v4().to_string(),
        &UpdateIngredientRequest::default(),
    )
    .await;
    expect_error_envelope(response, StatusCode::NOT_FOUND, "INGREDIENT_NOT_FOUND").await;

    // Field validation errors.
    let response = patch_ingredient(
        &srv,
        token,
        &created.ingredient_id,
        &UpdateIngredientRequest {
            name: Some("   ".to_owned()),
            ..Default::default()
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_INGREDIENT_NAME").await;
    let response = patch_ingredient(
        &srv,
        token,
        &created.ingredient_id,
        &UpdateIngredientRequest {
            low_stock_threshold: Some(-1),
            ..Default::default()
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_THRESHOLD").await;
    assert_no_cart_or_order_residue(&srv).await;
}

/// M5-CHK-S04/S05: adjust applies RESTOCK/MANUAL_ADJUST deltas with
/// operation_id idempotent replay (no double-apply, no extra ledger row),
/// OPERATION_ID_CONFLICT for a reused id with a different payload, and an
/// immutable newest-first ledger history. Validation and stock-floor errors
/// follow the accepted contract.
#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk_s04_s05_adjust_idempotency_and_ledger_history() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;

    let created = create_ingredient(
        &srv,
        token,
        &ingredient_request(&format!("AdjustMe-{tag}"), 100, 1_000),
    )
    .await;
    let id = &created.ingredient_id;
    let restock_op = format!("op-restock-{tag}");
    let manual_op = format!("op-manual-{tag}");

    // RESTOCK +500 applies once.
    let restock = AdjustInventoryRequest {
        ingredient_id: id.clone(),
        operation_id: restock_op.clone(),
        delta_qty: 500,
        reason: InventoryLedgerReason::Restock,
    };
    let response = adjust_inventory(&srv, token, &restock).await;
    assert_eq!(response.status(), StatusCode::OK);
    let after: InventoryItemDto = response.json().await.expect("adjusted DTO");
    assert_eq!(after.on_hand_qty, 1_500);
    assert_eq!(after.available_qty, 1_500);
    assert_eq!(after.reserved_qty, 0);

    // Idempotent replay: same operation_id and identical payload returns the
    // current item WITHOUT applying the delta again or adding a ledger row.
    let response = adjust_inventory(&srv, token, &restock).await;
    assert_eq!(response.status(), StatusCode::OK);
    let replayed: InventoryItemDto = response.json().await.expect("replay DTO");
    assert_eq!(
        replayed.on_hand_qty, 1_500,
        "idempotent replay must not double-apply"
    );
    let op_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM inventory_ledger WHERE operation_id = $1")
            .bind(&restock_op)
            .fetch_one(&srv.pool)
            .await
            .expect("operation ledger rows");
    assert_eq!(op_rows, 1, "replay must not append a second ledger row");
    let ledger_after_replay = list_ledger(&srv, token, Some(id)).await;
    assert_eq!(ledger_after_replay.len(), 2, "initial + one restock entry");

    // Same operation_id with a different payload is a 409 conflict and does
    // not change stock.
    let conflict = AdjustInventoryRequest {
        delta_qty: 400,
        ..restock.clone()
    };
    let response = adjust_inventory(&srv, token, &conflict).await;
    expect_error_envelope(response, StatusCode::CONFLICT, "OPERATION_ID_CONFLICT").await;
    let items = list_inventory(&srv, token).await;
    assert_eq!(
        items[0].on_hand_qty, 1_500,
        "conflict must not change stock"
    );

    // MANUAL_ADJUST -300 records a negative movement.
    let manual = AdjustInventoryRequest {
        ingredient_id: id.clone(),
        operation_id: manual_op.clone(),
        delta_qty: -300,
        reason: InventoryLedgerReason::ManualAdjust,
    };
    let response = adjust_inventory(&srv, token, &manual).await;
    assert_eq!(response.status(), StatusCode::OK);
    let after_manual: InventoryItemDto = response.json().await.expect("adjusted DTO");
    assert_eq!(after_manual.on_hand_qty, 1_200);

    // Ledger is immutable and newest-first (created_at DESC, id DESC): the
    // manual adjustment precedes the restock, which precedes the initial
    // entry; the initial entry keeps its original values (append-only).
    let ledger = list_ledger(&srv, token, Some(id)).await;
    assert_eq!(ledger.len(), 3);
    assert_eq!(ledger[0].operation_id, manual_op);
    assert_eq!(ledger[0].reason, InventoryLedgerReason::ManualAdjust);
    assert_eq!(ledger[0].delta_on_hand, -300);
    assert_eq!(ledger[1].operation_id, restock_op);
    assert_eq!(ledger[1].reason, InventoryLedgerReason::Restock);
    assert_eq!(ledger[1].delta_on_hand, 500);
    assert_eq!(ledger[2].operation_id, format!("initial:{id}"));
    assert_eq!(ledger[2].reason, InventoryLedgerReason::Restock);
    assert_eq!(ledger[2].delta_on_hand, 1_000);
    assert!(ledger
        .windows(2)
        .all(|pair| pair[0].created_at >= pair[1].created_at));

    // Unfiltered ledger listing returns the same history (only this
    // ingredient exists in this database).
    let unfiltered = list_ledger(&srv, token, None).await;
    assert_eq!(unfiltered.len(), 3);
    assert_eq!(unfiltered[0].operation_id, manual_op);

    // ---- Negative contract cases (none may mutate stock) ----
    // RESTOCK requires a positive delta.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: id.clone(),
            operation_id: format!("op-bad-restock-{tag}"),
            delta_qty: -5,
            reason: InventoryLedgerReason::Restock,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_DELTA_QTY").await;
    // Zero delta is rejected for MANUAL_ADJUST too.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: id.clone(),
            operation_id: format!("op-zero-{tag}"),
            delta_qty: 0,
            reason: InventoryLedgerReason::ManualAdjust,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_DELTA_QTY").await;
    // Only RESTOCK/MANUAL_ADJUST reasons are accepted by adjust.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: id.clone(),
            operation_id: format!("op-reason-{tag}"),
            delta_qty: 5,
            reason: InventoryLedgerReason::Reserve,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_ADJUST_REASON").await;
    // Invalid ingredient UUID.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: "not-a-uuid".to_owned(),
            operation_id: format!("op-uuid-{tag}"),
            delta_qty: 5,
            reason: InventoryLedgerReason::Restock,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_UUID").await;
    // Empty operation_id.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: id.clone(),
            operation_id: "   ".to_owned(),
            delta_qty: 5,
            reason: InventoryLedgerReason::Restock,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_OPERATION_ID").await;
    // Unknown ingredient.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: new_uuid_v4().to_string(),
            operation_id: format!("op-missing-{tag}"),
            delta_qty: 5,
            reason: InventoryLedgerReason::Restock,
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::NOT_FOUND, "INGREDIENT_NOT_FOUND").await;
    // Stock floor: on_hand cannot go below zero/reserved.
    let response = adjust_inventory(
        &srv,
        token,
        &AdjustInventoryRequest {
            ingredient_id: id.clone(),
            operation_id: format!("op-floor-{tag}"),
            delta_qty: -99_999,
            reason: InventoryLedgerReason::ManualAdjust,
        },
    )
    .await;
    expect_error_envelope(
        response,
        StatusCode::UNPROCESSABLE_ENTITY,
        "INSUFFICIENT_AVAILABLE_STOCK",
    )
    .await;

    // None of the rejected operations changed stock or appended ledger rows.
    let items = list_inventory(&srv, token).await;
    assert_eq!(items[0].on_hand_qty, 1_200);
    let final_ledger = list_ledger(&srv, token, Some(id)).await;
    assert_eq!(final_ledger.len(), 3, "rejected operations add no history");
    assert_no_cart_or_order_residue(&srv).await;
}

/// M5-CHK-S06/S07: the recipes overview exposes variant/crust/topping
/// bindings, PUT replaces (not appends) a target's recipe and returns the
/// RecipeBindingDto, and a subsequent GET reflects each replacement.
#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_chk_s06_s07_recipes_overview_and_replacement() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;
    let storefront = seed_full_storefront_via_owner_api(&srv, token, tag, "560001").await;

    // The seeded overview: one variant binding (dough 250), one crust binding
    // with no lines, one topping binding (cheese 50).
    let overview = get_recipes(&srv, token).await;
    assert_eq!(overview.variants.len(), 1);
    assert_eq!(overview.crusts.len(), 1);
    assert_eq!(overview.toppings.len(), 1);
    let variant = &overview.variants[0];
    assert_eq!(variant.target_type, RecipeTargetType::Variant);
    assert_eq!(variant.target_id, storefront.variant_id);
    assert!(variant.target_label.contains(&storefront.product.name));
    assert_eq!(variant.ingredients.len(), 1);
    assert_eq!(
        variant.ingredients[0].ingredient_id,
        storefront.dough_ingredient.ingredient_id
    );
    assert_eq!(variant.ingredients[0].quantity, 250);
    assert_eq!(
        variant.ingredients[0].ingredient_name,
        storefront.dough_ingredient.name
    );
    assert_eq!(overview.crusts[0].target_id, storefront.crust.id);
    assert!(overview.crusts[0].ingredients.is_empty());
    assert_eq!(overview.toppings[0].target_id, storefront.topping.id);
    assert_eq!(overview.toppings[0].ingredients.len(), 1);
    assert_eq!(
        overview.toppings[0].ingredients[0].ingredient_id,
        storefront.cheese_ingredient.ingredient_id
    );
    assert_eq!(overview.toppings[0].ingredients[0].quantity, 50);

    // PUT creates the crust recipe (dough 100) and returns the binding.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Crust,
            target_id: storefront.crust.id.clone(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                quantity: 100,
            }],
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let binding: RecipeBindingDto = response.json().await.expect("crust binding");
    assert_eq!(binding.target_type, RecipeTargetType::Crust);
    assert_eq!(binding.target_id, storefront.crust.id);
    assert_eq!(binding.ingredients.len(), 1);
    assert_eq!(binding.ingredients[0].quantity, 100);
    let overview = get_recipes(&srv, token).await;
    assert_eq!(overview.crusts[0].ingredients.len(), 1);
    assert_eq!(overview.crusts[0].ingredients[0].quantity, 100);

    // PUT replaces (does not append): the crust recipe becomes dough 50 +
    // cheese 20, and the old dough-100 line is gone.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Crust,
            target_id: storefront.crust.id.clone(),
            ingredients: vec![
                RecipeIngredientLineRequest {
                    ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                    quantity: 50,
                },
                RecipeIngredientLineRequest {
                    ingredient_id: storefront.cheese_ingredient.ingredient_id.clone(),
                    quantity: 20,
                },
            ],
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let binding: RecipeBindingDto = response.json().await.expect("replaced binding");
    assert_eq!(binding.ingredients.len(), 2);
    let overview = get_recipes(&srv, token).await;
    let crust_lines = &overview.crusts[0].ingredients;
    assert_eq!(crust_lines.len(), 2, "replacement, not append");
    let dough_line = crust_lines
        .iter()
        .find(|line| line.ingredient_id == storefront.dough_ingredient.ingredient_id)
        .expect("dough line");
    assert_eq!(dough_line.quantity, 50);
    let cheese_line = crust_lines
        .iter()
        .find(|line| line.ingredient_id == storefront.cheese_ingredient.ingredient_id)
        .expect("cheese line");
    assert_eq!(cheese_line.quantity, 20);

    // Variant replacement: dough 250 becomes dough 300 only.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Variant,
            target_id: storefront.variant_id.clone(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                quantity: 300,
            }],
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    // Topping replacement: cheese 50 becomes cheese 75 only.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Topping,
            target_id: storefront.topping.id.clone(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.cheese_ingredient.ingredient_id.clone(),
                quantity: 75,
            }],
        },
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let overview = get_recipes(&srv, token).await;
    assert_eq!(overview.variants[0].ingredients.len(), 1);
    assert_eq!(overview.variants[0].ingredients[0].quantity, 300);
    assert_eq!(overview.toppings[0].ingredients.len(), 1);
    assert_eq!(overview.toppings[0].ingredients[0].quantity, 75);
    assert_eq!(
        overview.crusts[0].ingredients.len(),
        2,
        "crust replacement persists across other target updates"
    );

    // ---- Negative contract cases ----
    // Non-positive quantity.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Crust,
            target_id: storefront.crust.id.clone(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                quantity: 0,
            }],
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_RECIPE_QUANTITY").await;
    // Unknown ingredient.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Crust,
            target_id: storefront.crust.id.clone(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: new_uuid_v4().to_string(),
                quantity: 10,
            }],
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INGREDIENT_NOT_FOUND").await;
    // Unknown variant target.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Variant,
            target_id: new_uuid_v4().to_string(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                quantity: 10,
            }],
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::NOT_FOUND, "VARIANT_NOT_FOUND").await;
    // Invalid target UUID.
    let response = put_recipe(
        &srv,
        token,
        &PutRecipeRequest {
            target_type: RecipeTargetType::Crust,
            target_id: "not-a-uuid".to_owned(),
            ingredients: vec![RecipeIngredientLineRequest {
                ingredient_id: storefront.dough_ingredient.ingredient_id.clone(),
                quantity: 10,
            }],
        },
    )
    .await;
    expect_error_envelope(response, StatusCode::BAD_REQUEST, "INVALID_UUID").await;
    assert_no_cart_or_order_residue(&srv).await;
}
