//! M5-T03 live persistence, legacy-default, and feature-flag verification.
//!
//! VAL-04 uses dedicated process configuration only: every invocation selects
//! exactly one disabled flag, explicitly enables the other three, and runs one
//! filtered test serially. This file never mutates process-global environment
//! variables. No shared harness or production change is required.

mod common;

use std::collections::{BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use common::m5::fixtures::{
    cart_item_input, legacy_cart_item_input, CHEESE_ID, HALF_CONFIG_ID, SAUCE_ID,
    STANDARD_TOPPING_ID,
};
use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CartItemViewDto, CartResponseDto, CreateToppingRequest, ReplaceCartRequest,
    ToppingDto,
};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::Value;
use sqlx::{PgPool, Row as _};
use uuid::Uuid;

const SECOND_STANDARD_TOPPING_ID: &str = "00000000-0000-7000-8500-000000000103";
const CHEESE_NAME: &str = "VAL03 Cheese";
const SAUCE_NAME: &str = "VAL03 Sauce";
const STANDARD_NAME: &str = "VAL03 Standard";
const DEFAULT_STANDARD_NAME: &str = "VAL03 Default Standard";
const HALF_NAME: &str = "VAL03 Split";

#[derive(Clone, Debug)]
struct HttpCart {
    dto: CartResponseDto,
    raw: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LineConfiguration {
    product_id: Uuid,
    variant_id: Uuid,
    crust_id: Uuid,
    topping_ids: Vec<Uuid>,
    quantity: i32,
    cheese_id: Option<Uuid>,
    sauce_id: Option<Uuid>,
    standard_topping_ids: Vec<Uuid>,
    half_and_half_config_id: Option<Uuid>,
    half_and_half_left_topping_ids: Vec<Uuid>,
    half_and_half_right_topping_ids: Vec<Uuid>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PersistedLine {
    id: Uuid,
    configuration: LineConfiguration,
}

#[derive(Debug, PartialEq, Eq)]
struct CartSnapshot {
    cart_id: Uuid,
    updated_at: DateTime<Utc>,
    lines: Vec<PersistedLine>,
}

struct ModifierFixture {
    extra_toppings: Vec<ToppingDto>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DisabledFeature {
    Cheese,
    Sauce,
    StandardToppings,
    HalfAndHalf,
}

impl DisabledFeature {
    const ALL: [Self; 4] = [
        Self::Cheese,
        Self::Sauce,
        Self::StandardToppings,
        Self::HalfAndHalf,
    ];

    fn env_var(self) -> &'static str {
        match self {
            Self::Cheese => "PIZZORA_FEATURE_CHEESE",
            Self::Sauce => "PIZZORA_FEATURE_SAUCE",
            Self::StandardToppings => "PIZZORA_FEATURE_STANDARD_TOPPINGS",
            Self::HalfAndHalf => "PIZZORA_FEATURE_HALF_AND_HALF",
        }
    }

    fn canonical_message(self) -> &'static str {
        match self {
            Self::Cheese => "Cheese selection is currently disabled.",
            Self::Sauce => "Sauce selection is currently disabled.",
            Self::StandardToppings => "Standard topping selection is currently disabled.",
            Self::HalfAndHalf => "Half-and-half selection is currently disabled.",
        }
    }

    fn remove_from(self, item: &mut CartItemInputDto) {
        match self {
            Self::Cheese => item.cheese_id = None,
            Self::Sauce => item.sauce_id = None,
            Self::StandardToppings => item.standard_topping_ids.clear(),
            Self::HalfAndHalf => {
                item.half_and_half_config_id = None;
                item.half_and_half_left_topping_ids.clear();
                item.half_and_half_right_topping_ids.clear();
            }
        }
    }
}

fn selected_feature_from_process() -> DisabledFeature {
    let mut selected = None;
    for feature in DisabledFeature::ALL {
        let value = std::env::var(feature.env_var()).unwrap_or_else(|_| {
            panic!(
                "{} must be explicitly true or false for isolated VAL-04 execution",
                feature.env_var()
            )
        });
        match value.as_str() {
            "true" => {}
            "false" => {
                assert!(
                    selected.is_none(),
                    "VAL-04 requires exactly one disabled feature per process"
                );
                selected = Some(feature);
            }
            other => panic!(
                "{}={other:?}; use explicit true/false process configuration",
                feature.env_var()
            ),
        }
    }
    selected.expect("VAL-04 requires exactly one disabled feature per process")
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("fixture UUID")
}

fn normalized_uuid_set(values: &[String]) -> Vec<Uuid> {
    values
        .iter()
        .map(|value| uuid(value))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn normalized_string_set(values: &[String]) -> Vec<String> {
    normalized_uuid_set(values)
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn configuration_from_input(item: &CartItemInputDto) -> LineConfiguration {
    LineConfiguration {
        product_id: uuid(&item.product_id),
        variant_id: uuid(&item.variant_id),
        crust_id: uuid(&item.crust_id),
        topping_ids: normalized_uuid_set(&item.topping_ids),
        quantity: item.quantity,
        cheese_id: item.cheese_id.as_deref().map(uuid),
        sauce_id: item.sauce_id.as_deref().map(uuid),
        standard_topping_ids: normalized_uuid_set(&item.standard_topping_ids),
        half_and_half_config_id: item.half_and_half_config_id.as_deref().map(uuid),
        half_and_half_left_topping_ids: normalized_uuid_set(&item.half_and_half_left_topping_ids),
        half_and_half_right_topping_ids: normalized_uuid_set(&item.half_and_half_right_topping_ids),
    }
}

async fn decode_cart(response: reqwest::Response) -> HttpCart {
    let status = response.status();
    let body = response.text().await.expect("cart response body");
    assert_eq!(status, StatusCode::OK, "cart response body: {body}");
    let raw: Value = serde_json::from_str(&body).expect("cart JSON object");
    let dto: CartResponseDto = serde_json::from_str(&body).expect("CartResponseDto");
    HttpCart { dto, raw }
}

async fn send_put_json(srv: &TestServer, token: &str, body: &Value) -> reqwest::Response {
    srv.client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .json(body)
        .send()
        .await
        .expect("PUT /api/v1/cart")
}

async fn put_cart(srv: &TestServer, token: &str, request: &ReplaceCartRequest) -> HttpCart {
    let body = serde_json::to_value(request).expect("cart request JSON");
    decode_cart(send_put_json(srv, token, &body).await).await
}

async fn put_cart_json(srv: &TestServer, token: &str, body: &Value) -> HttpCart {
    decode_cart(send_put_json(srv, token, body).await).await
}

async fn get_cart(srv: &TestServer, token: &str) -> HttpCart {
    let response = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .send()
        .await
        .expect("GET /api/v1/cart");
    decode_cart(response).await
}

async fn expect_feature_disabled(response: reqwest::Response, feature: DisabledFeature) {
    let status = response.status();
    let body = response.bytes().await.expect("feature-disabled error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|error| {
            panic!(
                "expected FEATURE_DISABLED envelope, got {status} with body {} ({error})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(envelope.error.code, "FEATURE_DISABLED");
    assert_eq!(envelope.error.message, feature.canonical_message());
    assert!(envelope.error.details.is_empty());
}

async fn create_topping(
    srv: &TestServer,
    owner_token: &str,
    name: &str,
    extra_price_paise: i64,
) -> ToppingDto {
    let response = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(owner_token)
        .json(&CreateToppingRequest {
            name: name.to_owned(),
            is_veg: true,
            extra_price_paise,
            is_active: true,
        })
        .send()
        .await
        .expect("create topping");
    let status = response.status();
    let body = response.text().await.expect("create topping body");
    assert_eq!(status, StatusCode::CREATED, "create topping body: {body}");
    serde_json::from_str(&body).expect("ToppingDto")
}

async fn seed_modifier_fixture(
    srv: &TestServer,
    owner_token: &str,
    storefront: &SeededStorefront,
    tag: &str,
) -> ModifierFixture {
    let mut extra_toppings = Vec::new();
    for (index, price) in [3_000, 2_000, 7_000].into_iter().enumerate() {
        extra_toppings.push(
            create_topping(
                srv,
                owner_token,
                &format!("VAL-Topping-{index}-{tag}"),
                price,
            )
            .await,
        );
    }

    let product_id = uuid(&storefront.product.id);
    for (index, topping) in std::iter::once(&storefront.topping)
        .chain(extra_toppings.iter())
        .enumerate()
    {
        sqlx::query(
            "INSERT INTO product_toppings (product_id, topping_id, sort_order) \
             VALUES ($1, $2, $3)",
        )
        .bind(product_id)
        .bind(uuid(&topping.id))
        .bind(index as i32)
        .execute(&srv.pool)
        .await
        .expect("attach modifier topping to product");
    }

    sqlx::query(
        "INSERT INTO cheeses (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, $3, 2000, TRUE, 0)",
    )
    .bind(uuid(CHEESE_ID))
    .bind(product_id)
    .bind(CHEESE_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed cheese");
    sqlx::query(
        "INSERT INTO sauces (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, $3, 1500, TRUE, 0)",
    )
    .bind(uuid(SAUCE_ID))
    .bind(product_id)
    .bind(SAUCE_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed sauce");
    sqlx::query(
        r#"
        INSERT INTO standard_toppings (
            id, product_id, name, is_veg, extra_price_paise, is_default, is_active, sort_order
        )
        VALUES
            ($1, $2, $3, TRUE, 900, FALSE, TRUE, 0),
            ($4, $2, $5, TRUE, 1200, TRUE, TRUE, 1)
        "#,
    )
    .bind(uuid(STANDARD_TOPPING_ID))
    .bind(product_id)
    .bind(STANDARD_NAME)
    .bind(uuid(SECOND_STANDARD_TOPPING_ID))
    .bind(DEFAULT_STANDARD_NAME)
    .execute(&srv.pool)
    .await
    .expect("seed standard toppings");

    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs (
            id, product_id, name, left_topping_ids, right_topping_ids,
            half_and_half_surcharge_paise, is_active, sort_order
        )
        VALUES ($1, $2, $3, $4::jsonb, $5::jsonb, 4000, TRUE, 0)
        "#,
    )
    .bind(uuid(HALF_CONFIG_ID))
    .bind(product_id)
    .bind(HALF_NAME)
    .bind(serde_json::json!([extra_toppings[0].id, storefront.topping.id]).to_string())
    .bind(serde_json::json!([extra_toppings[2].id, extra_toppings[1].id]).to_string())
    .execute(&srv.pool)
    .await
    .expect("seed half-and-half config");

    ModifierFixture { extra_toppings }
}

fn full_modifier_item(
    storefront: &SeededStorefront,
    modifiers: &ModifierFixture,
) -> CartItemInputDto {
    let mut item = cart_item_input();
    item.product_id = storefront.product.id.clone();
    item.variant_id = storefront.variant_id.clone();
    item.crust_id = storefront.crust.id.clone();
    item.topping_ids = vec![
        storefront.topping.id.clone(),
        modifiers.extra_toppings[0].id.clone(),
    ];
    item.quantity = 1;
    item.cheese_id = Some(CHEESE_ID.to_owned());
    item.sauce_id = Some(SAUCE_ID.to_owned());
    item.standard_topping_ids = vec![
        STANDARD_TOPPING_ID.to_owned(),
        SECOND_STANDARD_TOPPING_ID.to_owned(),
    ];
    item.half_and_half_config_id = Some(HALF_CONFIG_ID.to_owned());
    item.half_and_half_left_topping_ids = vec![
        storefront.topping.id.clone(),
        modifiers.extra_toppings[0].id.clone(),
    ];
    item.half_and_half_right_topping_ids = vec![
        modifiers.extra_toppings[1].id.clone(),
        modifiers.extra_toppings[2].id.clone(),
    ];
    item
}

async fn cart_snapshot(pool: &PgPool, user_id: Uuid) -> CartSnapshot {
    let cart_row = sqlx::query("SELECT id, updated_at FROM carts WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .expect("persisted cart row");
    let cart_id: Uuid = cart_row.try_get("id").expect("cart ID");
    let updated_at: DateTime<Utc> = cart_row.try_get("updated_at").expect("cart updated_at");
    let rows = sqlx::query(
        r#"
        SELECT id, product_id, variant_id, crust_id, quantity,
               cheese_id, sauce_id, standard_topping_ids,
               half_and_half_config_id, half_and_half_left_topping_ids,
               half_and_half_right_topping_ids
        FROM cart_items
        WHERE cart_id = $1
        ORDER BY id
        "#,
    )
    .bind(cart_id)
    .fetch_all(pool)
    .await
    .expect("persisted cart item rows");
    let topping_rows = sqlx::query(
        r#"
        SELECT cit.cart_item_id, cit.topping_id
        FROM cart_item_toppings cit
        JOIN cart_items ci ON ci.id = cit.cart_item_id
        WHERE ci.cart_id = $1
        "#,
    )
    .bind(cart_id)
    .fetch_all(pool)
    .await
    .expect("persisted cart item topping rows");

    let mut toppings_by_item: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for row in topping_rows {
        toppings_by_item
            .entry(row.try_get("cart_item_id").expect("cart item ID"))
            .or_default()
            .push(row.try_get("topping_id").expect("topping ID"));
    }

    let mut lines = Vec::with_capacity(rows.len());
    for row in rows {
        let id: Uuid = row.try_get("id").expect("line ID");
        let mut topping_ids = toppings_by_item.remove(&id).unwrap_or_default();
        topping_ids.sort();
        let standard_json: Value = row.try_get("standard_topping_ids").expect("standard JSON");
        let left_json: Value = row
            .try_get("half_and_half_left_topping_ids")
            .expect("left half JSON");
        let right_json: Value = row
            .try_get("half_and_half_right_topping_ids")
            .expect("right half JSON");
        lines.push(PersistedLine {
            id,
            configuration: LineConfiguration {
                product_id: row.try_get("product_id").expect("product ID"),
                variant_id: row.try_get("variant_id").expect("variant ID"),
                crust_id: row.try_get("crust_id").expect("crust ID"),
                topping_ids,
                quantity: row.try_get("quantity").expect("quantity"),
                cheese_id: row.try_get("cheese_id").expect("cheese ID"),
                sauce_id: row.try_get("sauce_id").expect("sauce ID"),
                standard_topping_ids: serde_json::from_value(standard_json)
                    .expect("persisted standard topping IDs"),
                half_and_half_config_id: row
                    .try_get("half_and_half_config_id")
                    .expect("half config ID"),
                half_and_half_left_topping_ids: serde_json::from_value(left_json)
                    .expect("persisted left half topping IDs"),
                half_and_half_right_topping_ids: serde_json::from_value(right_json)
                    .expect("persisted right half topping IDs"),
            },
        });
    }
    CartSnapshot {
        cart_id,
        updated_at,
        lines,
    }
}

fn assert_ud11_mutation_stripped_cart_equality(put: &HttpCart, get: &HttpCart) {
    let mutation = put
        .raw
        .get("mutation")
        .cloned()
        .expect("UD-11 additive mutation object");
    assert!(mutation.is_object(), "UD-11 mutation must be an object");
    let mut put_without_mutation = put.raw.clone();
    assert_eq!(
        put_without_mutation
            .as_object_mut()
            .expect("PUT cart JSON object")
            .remove("mutation"),
        Some(mutation)
    );
    assert!(get.raw.get("mutation").is_none());
    assert_eq!(get.raw, put_without_mutation);
}

fn assert_cart_totals(cart: &CartResponseDto, subtotal_paise: i64, total_item_count: i32) {
    assert_eq!(cart.subtotal_paise, subtotal_paise);
    assert_eq!(cart.total_item_count, total_item_count);
    assert!(cart.all_available);
    assert_eq!(cart.unavailable_count, 0);
    assert_eq!(
        cart.items
            .iter()
            .map(|item| item.line_total_paise)
            .sum::<i64>(),
        subtotal_paise
    );
    for item in &cart.items {
        assert!(item.is_available);
        assert!(item.issues.is_empty());
        assert_eq!(
            item.line_total_paise,
            item.unit_price_paise * i64::from(item.quantity)
        );
    }
    chrono::DateTime::parse_from_rfc3339(&cart.updated_at).expect("updated_at must be RFC3339");
}

fn assert_modifier_wire_fields(cart: &HttpCart) {
    for field in [
        "cart_id",
        "items",
        "subtotal_paise",
        "total_item_count",
        "all_available",
        "unavailable_count",
        "updated_at",
    ] {
        assert!(cart.raw.get(field).is_some(), "missing cart field {field}");
    }
    let item = &cart.raw["items"][0];
    for field in [
        "id",
        "product_id",
        "product_name",
        "is_veg",
        "image_url",
        "variant_id",
        "size_code",
        "base_price_paise",
        "crust_id",
        "crust_name",
        "crust_extra_price_paise",
        "toppings",
        "quantity",
        "unit_price_paise",
        "line_total_paise",
        "is_available",
        "issues",
        "cheese",
        "sauce",
        "standard_toppings",
        "half_and_half",
    ] {
        assert!(item.get(field).is_some(), "missing item field {field}");
    }
    for field in ["cheese_id", "name", "extra_price_paise", "is_available"] {
        assert!(item["cheese"].get(field).is_some());
    }
    for field in ["sauce_id", "name", "extra_price_paise", "is_available"] {
        assert!(item["sauce"].get(field).is_some());
    }
    for topping in item["toppings"].as_array().expect("extra toppings") {
        for field in [
            "topping_id",
            "name",
            "is_veg",
            "extra_price_paise",
            "is_available",
        ] {
            assert!(topping.get(field).is_some());
        }
    }
    for topping in item["standard_toppings"]
        .as_array()
        .expect("standard toppings")
    {
        for field in [
            "standard_topping_id",
            "name",
            "is_veg",
            "extra_price_paise",
            "is_default",
            "is_removed",
            "is_available",
        ] {
            assert!(topping.get(field).is_some());
        }
    }
    let half = &item["half_and_half"];
    for field in [
        "half_and_half_config_id",
        "name",
        "left_topping_ids",
        "right_topping_ids",
        "left_toppings",
        "right_toppings",
        "half_and_half_surcharge_paise",
        "is_available",
    ] {
        assert!(half.get(field).is_some(), "missing half field {field}");
    }
    for side in ["left_toppings", "right_toppings"] {
        for topping in half[side].as_array().expect("resolved half toppings") {
            for field in [
                "topping_id",
                "name",
                "is_veg",
                "extra_price_paise",
                "is_available",
            ] {
                assert!(topping.get(field).is_some());
            }
        }
    }
}

fn assert_resolved_toppings(
    actual: &[pizzora_api::dto::CartToppingViewDto],
    expected_ids: &[String],
    storefront: &SeededStorefront,
    modifiers: &ModifierFixture,
) {
    assert_eq!(
        normalized_string_set(
            &actual
                .iter()
                .map(|topping| topping.topping_id.clone())
                .collect::<Vec<_>>()
        ),
        normalized_string_set(expected_ids)
    );
    let expected_prices: HashMap<&str, i64> = [
        (storefront.topping.id.as_str(), 5_000),
        (modifiers.extra_toppings[0].id.as_str(), 3_000),
        (modifiers.extra_toppings[1].id.as_str(), 2_000),
        (modifiers.extra_toppings[2].id.as_str(), 7_000),
    ]
    .into_iter()
    .collect();
    for topping in actual {
        assert_eq!(
            topping.extra_price_paise,
            expected_prices[topping.topping_id.as_str()]
        );
        assert!(topping.is_available);
        let expected_name = match topping.topping_id.as_str() {
            id if id == storefront.topping.id => storefront.topping.name.as_str(),
            id if id == modifiers.extra_toppings[0].id => modifiers.extra_toppings[0].name.as_str(),
            id if id == modifiers.extra_toppings[1].id => modifiers.extra_toppings[1].name.as_str(),
            id if id == modifiers.extra_toppings[2].id => modifiers.extra_toppings[2].name.as_str(),
            other => panic!("unexpected topping {other}"),
        };
        assert_eq!(topping.name, expected_name);
    }
}

fn assert_full_modifier_views(
    actual: &HttpCart,
    expected: &CartItemInputDto,
    storefront: &SeededStorefront,
    modifiers: &ModifierFixture,
) {
    assert_modifier_wire_fields(actual);
    assert_eq!(actual.dto.items.len(), 1);
    assert_cart_totals(
        &actual.dto,
        51_900 * i64::from(expected.quantity),
        expected.quantity,
    );
    let item: &CartItemViewDto = &actual.dto.items[0];
    assert_eq!(item.product_id, expected.product_id);
    assert_eq!(item.product_name, storefront.product.name);
    assert_eq!(item.variant_id, expected.variant_id);
    assert_eq!(item.crust_id, expected.crust_id);
    assert_eq!(item.crust_name, storefront.crust.name);
    assert_eq!(item.base_price_paise, 30_000);
    assert_eq!(item.crust_extra_price_paise, 5_000);
    assert_eq!(item.quantity, expected.quantity);
    assert_eq!(item.unit_price_paise, 51_900);
    assert_resolved_toppings(&item.toppings, &expected.topping_ids, storefront, modifiers);

    let cheese = item.cheese.as_ref().expect("resolved cheese");
    assert_eq!(cheese.cheese_id, CHEESE_ID);
    assert_eq!(cheese.name, CHEESE_NAME);
    assert_eq!(cheese.extra_price_paise, 2_000);
    assert!(cheese.is_available);
    let sauce = item.sauce.as_ref().expect("resolved sauce");
    assert_eq!(sauce.sauce_id, SAUCE_ID);
    assert_eq!(sauce.name, SAUCE_NAME);
    assert_eq!(sauce.extra_price_paise, 1_500);
    assert!(sauce.is_available);

    assert_eq!(item.standard_toppings.len(), 2);
    let standard = &item.standard_toppings[0];
    assert_eq!(standard.standard_topping_id, STANDARD_TOPPING_ID);
    assert_eq!(standard.name, STANDARD_NAME);
    assert!(!standard.is_default);
    assert!(!standard.is_removed);
    assert_eq!(standard.extra_price_paise, 900);
    assert!(standard.is_available);
    let default_standard = &item.standard_toppings[1];
    assert_eq!(
        default_standard.standard_topping_id,
        SECOND_STANDARD_TOPPING_ID
    );
    assert_eq!(default_standard.name, DEFAULT_STANDARD_NAME);
    assert!(default_standard.is_default);
    assert!(!default_standard.is_removed);
    assert_eq!(default_standard.extra_price_paise, 1_200);
    assert!(default_standard.is_available);

    let half = item.half_and_half.as_ref().expect("resolved half-and-half");
    assert_eq!(half.half_and_half_config_id, HALF_CONFIG_ID);
    assert_eq!(half.name, HALF_NAME);
    assert_eq!(half.half_and_half_surcharge_paise, 4_000);
    assert!(half.is_available);
    assert_eq!(
        half.left_topping_ids,
        normalized_string_set(&expected.half_and_half_left_topping_ids)
    );
    assert_eq!(
        half.right_topping_ids,
        normalized_string_set(&expected.half_and_half_right_topping_ids)
    );
    assert_resolved_toppings(
        &half.left_toppings,
        &expected.half_and_half_left_topping_ids,
        storefront,
        modifiers,
    );
    assert_resolved_toppings(
        &half.right_toppings,
        &expected.half_and_half_right_topping_ids,
        storefront,
        modifiers,
    );
}

async fn restore_disabled_feature(
    pool: &PgPool,
    line_id: Uuid,
    feature: DisabledFeature,
    full: &CartItemInputDto,
) {
    let result = match feature {
        DisabledFeature::Cheese => {
            sqlx::query("UPDATE cart_items SET cheese_id = $2 WHERE id = $1")
                .bind(line_id)
                .bind(uuid(full.cheese_id.as_deref().expect("full cheese")))
                .execute(pool)
                .await
                .expect("restore pre-existing cheese")
        }
        DisabledFeature::Sauce => sqlx::query("UPDATE cart_items SET sauce_id = $2 WHERE id = $1")
            .bind(line_id)
            .bind(uuid(full.sauce_id.as_deref().expect("full sauce")))
            .execute(pool)
            .await
            .expect("restore pre-existing sauce"),
        DisabledFeature::StandardToppings => {
            sqlx::query("UPDATE cart_items SET standard_topping_ids = $2::jsonb WHERE id = $1")
                .bind(line_id)
                .bind(
                    serde_json::to_string(&normalized_uuid_set(&full.standard_topping_ids))
                        .expect("standard IDs JSON"),
                )
                .execute(pool)
                .await
                .expect("restore pre-existing standard toppings")
        }
        DisabledFeature::HalfAndHalf => sqlx::query(
            r#"
            UPDATE cart_items
            SET half_and_half_config_id = $2,
                half_and_half_left_topping_ids = $3::jsonb,
                half_and_half_right_topping_ids = $4::jsonb
            WHERE id = $1
            "#,
        )
        .bind(line_id)
        .bind(uuid(
            full.half_and_half_config_id
                .as_deref()
                .expect("full half config"),
        ))
        .bind(
            serde_json::to_string(&normalized_uuid_set(&full.half_and_half_left_topping_ids))
                .expect("left half IDs JSON"),
        )
        .bind(
            serde_json::to_string(&normalized_uuid_set(&full.half_and_half_right_topping_ids))
                .expect("right half IDs JSON"),
        )
        .execute(pool)
        .await
        .expect("restore pre-existing half-and-half"),
    };
    assert_eq!(result.rows_affected(), 1);
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_val03_phase8_modifiers_persist_and_resolve_through_put_get() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv
        .register_and_verify_customer(&format!("val03-full-{tag}"))
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let modifiers = seed_modifier_fixture(&srv, &owner.access_token, &storefront, tag).await;

    let mut full = full_modifier_item(&storefront, &modifiers);
    full.quantity = 2;
    let request = ReplaceCartRequest {
        items: vec![full.clone()],
    };
    let put = put_cart(&srv, &customer.access_token, &request).await;
    assert_full_modifier_views(&put, &full, &storefront, &modifiers);

    let get = get_cart(&srv, &customer.access_token).await;
    assert_ud11_mutation_stripped_cart_equality(&put, &get);
    assert_eq!(get.dto, put.dto);
    assert_full_modifier_views(&get, &full, &storefront, &modifiers);

    let snapshot = cart_snapshot(&srv.pool, customer_id).await;
    assert_eq!(
        get.dto.cart_id.as_deref(),
        Some(snapshot.cart_id.to_string().as_str())
    );
    assert_eq!(snapshot.lines.len(), 1);
    assert_eq!(
        snapshot.lines[0].configuration,
        configuration_from_input(&full)
    );
    assert_eq!(snapshot.lines[0].id, uuid(&get.dto.items[0].id));
    println!("M5-VAL-03: every Phase 8 modifier persisted and resolved through PUT/GET");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_val03_legacy_omitted_fields_keep_defaults_without_modifiers() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv
        .register_and_verify_customer(&format!("val03-legacy-{tag}"))
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let _modifiers = seed_modifier_fixture(&srv, &owner.access_token, &storefront, tag).await;

    let mut legacy = legacy_cart_item_input();
    legacy.product_id = storefront.product.id.clone();
    legacy.variant_id = storefront.variant_id.clone();
    legacy.crust_id = storefront.crust.id.clone();
    legacy.topping_ids = vec![storefront.topping.id.clone()];
    legacy.quantity = 2;
    let request = ReplaceCartRequest {
        items: vec![legacy.clone()],
    };
    let mut raw_request = serde_json::to_value(&request).expect("legacy request JSON");
    let raw_item = raw_request["items"][0]
        .as_object_mut()
        .expect("legacy raw item object");
    for omitted in [
        "id",
        "client_unit_price_paise",
        "cheese_id",
        "sauce_id",
        "standard_topping_ids",
        "half_and_half_config_id",
        "half_and_half_left_topping_ids",
        "half_and_half_right_topping_ids",
    ] {
        assert!(raw_item.remove(omitted).is_some());
        assert!(raw_item.get(omitted).is_none());
    }

    let put = put_cart_json(&srv, &customer.access_token, &raw_request).await;
    let get = get_cart(&srv, &customer.access_token).await;
    assert_ud11_mutation_stripped_cart_equality(&put, &get);
    assert_cart_totals(&get.dto, 80_000, 2);
    assert_eq!(get.dto.items.len(), 1);
    let item = &get.dto.items[0];
    assert_eq!(item.unit_price_paise, 40_000);
    assert_eq!(item.line_total_paise, 80_000);
    assert!(item.cheese.is_none());
    assert!(item.sauce.is_none());
    assert!(item.half_and_half.is_none());
    assert_eq!(item.toppings.len(), 1);
    assert_eq!(item.toppings[0].topping_id, storefront.topping.id);

    // The resolved standard view describes the catalog, not a persisted legacy
    // selection: the omitted default is removed with zero credit and the
    // non-default row adds no charge. Direct DB assertions below prove [].
    assert_eq!(item.standard_toppings.len(), 2);
    assert!(!item.standard_toppings[0].is_default);
    assert!(!item.standard_toppings[0].is_removed);
    assert!(item.standard_toppings[1].is_default);
    assert!(item.standard_toppings[1].is_removed);

    let snapshot = cart_snapshot(&srv.pool, customer_id).await;
    assert_eq!(snapshot.lines.len(), 1);
    assert_eq!(
        snapshot.lines[0].configuration,
        configuration_from_input(&legacy)
    );
    assert!(snapshot.lines[0]
        .configuration
        .standard_topping_ids
        .is_empty());
    assert!(snapshot.lines[0]
        .configuration
        .half_and_half_left_topping_ids
        .is_empty());
    assert!(snapshot.lines[0]
        .configuration
        .half_and_half_right_topping_ids
        .is_empty());
    assert!(snapshot.lines[0].configuration.cheese_id.is_none());
    assert!(snapshot.lines[0].configuration.sauce_id.is_none());
    assert!(snapshot.lines[0]
        .configuration
        .half_and_half_config_id
        .is_none());
    println!("M5-VAL-03: omitted legacy fields retained defaults and persisted no modifiers");
}

#[tokio::test]
#[ignore = "Requires one explicitly disabled flag in a dedicated serial live-PG process"]
async fn pg18_m5_val04_feature_disabled_write_and_read() {
    // Read-only process configuration is validated before creating a database.
    let feature = selected_feature_from_process();
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv
        .register_and_verify_customer(&format!("val04-{feature:?}-{tag}"))
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let modifiers = seed_modifier_fixture(&srv, &owner.access_token, &storefront, tag).await;
    let full = full_modifier_item(&storefront, &modifiers);

    // Establish a valid cart using only features enabled in this process.
    let mut baseline = full.clone();
    feature.remove_from(&mut baseline);
    let baseline_request = ReplaceCartRequest {
        items: vec![baseline],
    };
    let baseline_cart = put_cart(&srv, &customer.access_token, &baseline_request).await;
    assert_eq!(baseline_cart.dto.items.len(), 1);
    let line_id = uuid(&baseline_cart.dto.items[0].id);

    // Model a modifier persisted before the flag was disabled. GET has no
    // feature gate, so the complete pre-existing configuration must remain
    // readable with resolved views even while its new writes are forbidden.
    restore_disabled_feature(&srv.pool, line_id, feature, &full).await;
    let before_error = get_cart(&srv, &customer.access_token).await;
    assert_full_modifier_views(&before_error, &full, &storefront, &modifiers);
    let before_snapshot = cart_snapshot(&srv.pool, customer_id).await;
    assert_eq!(before_snapshot.lines.len(), 1);
    assert_eq!(before_snapshot.lines[0].id, line_id);
    assert_eq!(
        before_snapshot.lines[0].configuration,
        configuration_from_input(&full)
    );

    let disabled_request = ReplaceCartRequest {
        items: vec![full.clone()],
    };
    let body = serde_json::to_value(&disabled_request).expect("disabled request JSON");
    let response = send_put_json(&srv, &customer.access_token, &body).await;
    expect_feature_disabled(response, feature).await;

    let after_snapshot = cart_snapshot(&srv.pool, customer_id).await;
    assert_eq!(after_snapshot, before_snapshot);
    let after_error = get_cart(&srv, &customer.access_token).await;
    assert_eq!(after_error.raw, before_error.raw);
    assert_full_modifier_views(&after_error, &full, &storefront, &modifiers);
    println!(
        "M5-VAL-04 {feature:?}: FEATURE_DISABLED; pre-existing modifier stayed readable and DB unchanged"
    );
}
