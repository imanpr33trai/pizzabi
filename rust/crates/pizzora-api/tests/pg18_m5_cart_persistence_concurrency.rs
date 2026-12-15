//! M5-T02 live persistence and concurrency verification for CART-03/CART-04.
//!
//! Each ignored test uses a fresh migrated `pizzora_it_%` database and the real
//! HTTP router. Live execution is restricted to an explicitly granted serial
//! slot on the disposable PostgreSQL environment. Item-ID regeneration and
//! last-writer-wins are observed current behavior only, not UD-11 decisions.

mod common;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use common::m5::fixtures::{
    cart_item_input, legacy_cart_item_input, CART_ITEM_ID, CHEESE_ID, HALF_CONFIG_ID, SAUCE_ID,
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

const ALTERNATE_CHEESE_ID: &str = "00000000-0000-7000-8500-000000000102";
const SECOND_STANDARD_TOPPING_ID: &str = "00000000-0000-7000-8500-000000000103";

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

#[derive(Debug)]
struct PersistedLine {
    id: Uuid,
    configuration: LineConfiguration,
}

struct ModifierFixture {
    extra_toppings: Vec<ToppingDto>,
    alternate_cheese_id: Uuid,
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

fn expected_configurations(request: &ReplaceCartRequest) -> Vec<LineConfiguration> {
    let mut configurations: Vec<_> = request.items.iter().map(configuration_from_input).collect();
    configurations.sort();
    configurations
}

fn persisted_configurations(lines: &[PersistedLine]) -> Vec<LineConfiguration> {
    let mut configurations: Vec<_> = lines
        .iter()
        .map(|line| line.configuration.clone())
        .collect();
    configurations.sort();
    configurations
}

fn configurations_match(lines: &[PersistedLine], request: &ReplaceCartRequest) -> bool {
    persisted_configurations(lines) == expected_configurations(request)
}

fn response_item_ids(cart: &CartResponseDto) -> BTreeSet<Uuid> {
    cart.items.iter().map(|item| uuid(&item.id)).collect()
}

fn database_item_ids(lines: &[PersistedLine]) -> BTreeSet<Uuid> {
    lines.iter().map(|line| line.id).collect()
}

async fn decode_cart(response: reqwest::Response) -> HttpCart {
    let status = response.status();
    let body = response.text().await.expect("cart response body");
    assert_eq!(status, StatusCode::OK, "cart response body: {body}");
    let raw: Value = serde_json::from_str(&body).expect("cart JSON object");
    let dto: CartResponseDto = serde_json::from_str(&body).expect("CartResponseDto");
    HttpCart { dto, raw }
}

async fn put_cart(srv: &TestServer, token: &str, request: &ReplaceCartRequest) -> HttpCart {
    let response = srv
        .client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("PUT /api/v1/cart");
    decode_cart(response).await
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

fn simple_configuration_from_view(item: &CartItemViewDto) -> LineConfiguration {
    assert!(item.cheese.is_none());
    assert!(item.sauce.is_none());
    assert!(item.standard_toppings.is_empty());
    assert!(item.half_and_half.is_none());
    LineConfiguration {
        product_id: uuid(&item.product_id),
        variant_id: uuid(&item.variant_id),
        crust_id: uuid(&item.crust_id),
        topping_ids: normalized_uuid_set(
            &item
                .toppings
                .iter()
                .map(|topping| topping.topping_id.clone())
                .collect::<Vec<_>>(),
        ),
        quantity: item.quantity,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    }
}

fn assert_simple_http_payload(
    actual: &HttpCart,
    expected: &ReplaceCartRequest,
    subtotal_paise: i64,
    total_item_count: i32,
) {
    assert_eq!(actual.dto.items.len(), expected.items.len());
    let mut actual_configurations: Vec<_> = actual
        .dto
        .items
        .iter()
        .map(simple_configuration_from_view)
        .collect();
    actual_configurations.sort();
    assert_eq!(actual_configurations, expected_configurations(expected));
    assert_cart_totals(&actual.dto, subtotal_paise, total_item_count);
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

fn basic_item(storefront: &SeededStorefront) -> CartItemInputDto {
    let mut item = legacy_cart_item_input();
    item.product_id = storefront.product.id.clone();
    item.variant_id = storefront.variant_id.clone();
    item.crust_id = storefront.crust.id.clone();
    item.topping_ids.clear();
    item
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
                &format!("CART03-Topping-{index}-{tag}"),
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

    let alternate_cheese_id = uuid(ALTERNATE_CHEESE_ID);
    sqlx::query(
        r#"
        INSERT INTO cheeses (id, product_id, name, extra_price_paise, is_active, sort_order)
        VALUES
            ($1, $2, $4, 2000, TRUE, 0),
            ($3, $2, $5, 2500, TRUE, 1)
        "#,
    )
    .bind(uuid(CHEESE_ID))
    .bind(product_id)
    .bind(alternate_cheese_id)
    .bind(format!("CART03-Primary-Cheese-{tag}"))
    .bind(format!("CART03-Alternate-Cheese-{tag}"))
    .execute(&srv.pool)
    .await
    .expect("seed cheeses");

    sqlx::query(
        r#"
        INSERT INTO sauces (id, product_id, name, extra_price_paise, is_active, sort_order)
        VALUES ($1, $2, $3, 1500, TRUE, 0)
        "#,
    )
    .bind(uuid(SAUCE_ID))
    .bind(product_id)
    .bind(format!("CART03-Sauce-{tag}"))
    .execute(&srv.pool)
    .await
    .expect("seed sauce");

    let second_standard_topping_id = uuid(SECOND_STANDARD_TOPPING_ID);
    sqlx::query(
        r#"
        INSERT INTO standard_toppings (
            id, product_id, name, is_veg, extra_price_paise, is_default, is_active, sort_order
        )
        VALUES
            ($1, $2, $4, TRUE, 900, FALSE, TRUE, 0),
            ($3, $2, $5, TRUE, 1200, TRUE, TRUE, 1)
        "#,
    )
    .bind(uuid(STANDARD_TOPPING_ID))
    .bind(product_id)
    .bind(second_standard_topping_id)
    .bind(format!("CART03-Standard-{tag}"))
    .bind(format!("CART03-Default-Standard-{tag}"))
    .execute(&srv.pool)
    .await
    .expect("seed standard toppings");

    // Deliberately store both config arrays in a different order from the first
    // request. The current exact-config check must compare normalized sets.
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
    .bind(format!("CART03-Split-{tag}"))
    .bind(serde_json::json!([extra_toppings[0].id, storefront.topping.id]).to_string())
    .bind(serde_json::json!([extra_toppings[2].id, extra_toppings[1].id]).to_string())
    .execute(&srv.pool)
    .await
    .expect("seed half-and-half config");

    ModifierFixture {
        extra_toppings,
        alternate_cheese_id,
    }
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

fn line_for_cheese(cart: &CartResponseDto, cheese_id: Uuid) -> &CartItemViewDto {
    cart.items
        .iter()
        .find(|item| {
            item.cheese
                .as_ref()
                .is_some_and(|cheese| cheese.cheese_id == cheese_id.to_string())
        })
        .expect("line with selected cheese")
}

fn raw_line_for_cheese(cart: &HttpCart, cheese_id: Uuid) -> &Value {
    cart.raw["items"]
        .as_array()
        .expect("raw cart items")
        .iter()
        .find(|item| item["cheese"]["cheese_id"] == cheese_id.to_string())
        .expect("raw line with selected cheese")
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

    let primary = raw_line_for_cheese(cart, uuid(CHEESE_ID));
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
        assert!(
            primary.get(field).is_some(),
            "missing cart item wire field {field}"
        );
    }
    for field in ["cheese_id", "name", "extra_price_paise", "is_available"] {
        assert!(primary["cheese"].get(field).is_some());
    }
    for field in ["sauce_id", "name", "extra_price_paise", "is_available"] {
        assert!(primary["sauce"].get(field).is_some());
    }
    for topping in primary["toppings"].as_array().expect("extra toppings") {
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
    for topping in primary["standard_toppings"]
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

    let half = &primary["half_and_half"];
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
        assert!(half.get(field).is_some(), "missing half wire field {field}");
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

async fn persisted_lines(pool: &PgPool, user_id: Uuid) -> (Uuid, Vec<PersistedLine>) {
    let cart_id: Uuid = sqlx::query_scalar("SELECT id FROM carts WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .expect("persisted cart row");
    let rows = sqlx::query(
        r#"
        SELECT id, product_id, variant_id, crust_id, quantity,
               cheese_id, sauce_id, standard_topping_ids,
               half_and_half_config_id, half_and_half_left_topping_ids,
               half_and_half_right_topping_ids
        FROM cart_items
        WHERE cart_id = $1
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
    (cart_id, lines)
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_cart03_modifier_round_trip_merge_identity_and_regenerated_ids() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv
        .register_and_verify_customer(&format!("cart03-{tag}"))
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let modifiers = seed_modifier_fixture(&srv, &owner.access_token, &storefront, tag).await;

    let first = full_modifier_item(&storefront, &modifiers);
    assert_eq!(first.id.as_deref(), Some(CART_ITEM_ID));
    let mut reordered_duplicate = first.clone();
    reordered_duplicate.id = None;
    reordered_duplicate.quantity = 2;
    reordered_duplicate.topping_ids = vec![
        modifiers.extra_toppings[0].id.clone(),
        storefront.topping.id.clone(),
        modifiers.extra_toppings[0].id.clone(),
    ];
    reordered_duplicate.standard_topping_ids = vec![
        SECOND_STANDARD_TOPPING_ID.to_owned(),
        STANDARD_TOPPING_ID.to_owned(),
        SECOND_STANDARD_TOPPING_ID.to_owned(),
    ];
    reordered_duplicate.half_and_half_left_topping_ids = vec![
        modifiers.extra_toppings[0].id.clone(),
        storefront.topping.id.clone(),
        modifiers.extra_toppings[0].id.clone(),
    ];
    reordered_duplicate.half_and_half_right_topping_ids = vec![
        modifiers.extra_toppings[2].id.clone(),
        modifiers.extra_toppings[1].id.clone(),
        modifiers.extra_toppings[2].id.clone(),
    ];

    // Only the cheese changes. This line must not merge into the otherwise
    // identical full-modifier configuration, proving modifier-aware identity.
    let mut cheese_distinct = first.clone();
    cheese_distinct.id = None;
    cheese_distinct.cheese_id = Some(ALTERNATE_CHEESE_ID.to_owned());
    let request = ReplaceCartRequest {
        items: vec![first.clone(), reordered_duplicate, cheese_distinct.clone()],
    };

    let first_put = put_cart(&srv, &customer.access_token, &request).await;
    assert_eq!(first_put.dto.items.len(), 2);
    assert_cart_totals(&first_put.dto, 208_100, 4);
    let first_get = get_cart(&srv, &customer.access_token).await;
    // UD-11: the PUT body is the flattened cart plus an additive `mutation`
    // object; compare the cart portion against the GET body.
    let mut first_put_cart = first_put.raw.clone();
    first_put_cart
        .as_object_mut()
        .expect("object")
        .remove("mutation");
    assert_eq!(first_get.raw, first_put_cart);
    assert_eq!(first_get.dto, first_put.dto);
    assert_modifier_wire_fields(&first_get);

    let primary = line_for_cheese(&first_get.dto, uuid(CHEESE_ID));
    assert_ne!(primary.id, CART_ITEM_ID);
    assert_eq!(primary.product_id, storefront.product.id);
    assert_eq!(primary.variant_id, storefront.variant_id);
    assert_eq!(primary.crust_id, storefront.crust.id);
    assert_eq!(primary.crust_name, storefront.crust.name);
    assert_eq!(primary.base_price_paise, 30_000);
    assert_eq!(primary.crust_extra_price_paise, 5_000);
    assert_eq!(primary.quantity, 3);
    assert_eq!(primary.unit_price_paise, 51_900);
    assert_eq!(primary.line_total_paise, 155_700);
    assert_eq!(
        normalized_string_set(
            &primary
                .toppings
                .iter()
                .map(|topping| topping.topping_id.clone())
                .collect::<Vec<_>>()
        ),
        normalized_string_set(&first.topping_ids)
    );
    let topping_prices: HashMap<_, _> = primary
        .toppings
        .iter()
        .map(|topping| (topping.topping_id.as_str(), topping.extra_price_paise))
        .collect();
    assert_eq!(topping_prices[storefront.topping.id.as_str()], 5_000);
    assert_eq!(
        topping_prices[modifiers.extra_toppings[0].id.as_str()],
        3_000
    );

    let cheese = primary.cheese.as_ref().expect("primary cheese view");
    assert_eq!(cheese.cheese_id, CHEESE_ID);
    assert_eq!(cheese.extra_price_paise, 2_000);
    assert!(cheese.is_available);
    let sauce = primary.sauce.as_ref().expect("sauce view");
    assert_eq!(sauce.sauce_id, SAUCE_ID);
    assert_eq!(sauce.extra_price_paise, 1_500);
    assert!(sauce.is_available);

    assert_eq!(primary.standard_toppings.len(), 2);
    assert_eq!(
        primary.standard_toppings[0].standard_topping_id,
        STANDARD_TOPPING_ID
    );
    assert!(!primary.standard_toppings[0].is_default);
    assert!(!primary.standard_toppings[0].is_removed);
    assert_eq!(primary.standard_toppings[0].extra_price_paise, 900);
    assert_eq!(
        primary.standard_toppings[1].standard_topping_id,
        SECOND_STANDARD_TOPPING_ID
    );
    assert!(primary.standard_toppings[1].is_default);
    assert!(!primary.standard_toppings[1].is_removed);
    assert_eq!(primary.standard_toppings[1].extra_price_paise, 1_200);

    let half = primary.half_and_half.as_ref().expect("half-and-half view");
    assert_eq!(half.half_and_half_config_id, HALF_CONFIG_ID);
    assert_eq!(
        half.left_topping_ids,
        normalized_string_set(&first.half_and_half_left_topping_ids)
    );
    assert_eq!(
        half.right_topping_ids,
        normalized_string_set(&first.half_and_half_right_topping_ids)
    );
    assert_eq!(half.half_and_half_surcharge_paise, 4_000);
    assert!(half.is_available);
    assert_eq!(
        half.left_toppings
            .iter()
            .map(|topping| topping.topping_id.clone())
            .collect::<Vec<_>>(),
        half.left_topping_ids
    );
    assert_eq!(
        half.right_toppings
            .iter()
            .map(|topping| topping.topping_id.clone())
            .collect::<Vec<_>>(),
        half.right_topping_ids
    );

    // Half bases are (30000 + 5000 + 5000 + 3000) = 43000 and
    // (30000 + 5000 + 2000 + 7000) = 44000. Their average is 43500;
    // surcharge 4000 + cheese 2000 + sauce 1500 + non-default standard 900
    // produces 51900. The selected default standard contributes zero.
    let alternate = line_for_cheese(&first_get.dto, modifiers.alternate_cheese_id);
    assert_eq!(alternate.quantity, 1);
    assert_eq!(alternate.unit_price_paise, 52_400);
    assert_eq!(alternate.line_total_paise, 52_400);

    let cart_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM carts WHERE user_id = $1")
        .bind(customer_id)
        .fetch_one(&srv.pool)
        .await
        .expect("cart row count");
    assert_eq!(cart_rows, 1);
    let (cart_id, rows) = persisted_lines(&srv.pool, customer_id).await;
    assert_eq!(
        first_get.dto.cart_id.as_deref(),
        Some(cart_id.to_string().as_str())
    );
    assert_eq!(rows.len(), 2);
    let mut expected_primary = configuration_from_input(&first);
    expected_primary.quantity = 3;
    let expected_alternate = configuration_from_input(&cheese_distinct);
    assert_eq!(persisted_configurations(&rows), {
        let mut expected = vec![expected_primary, expected_alternate];
        expected.sort();
        expected
    });
    assert_eq!(database_item_ids(&rows), response_item_ids(&first_get.dto));

    // A second whole-cart replace currently deletes and reinserts every line.
    // Record fresh IDs as current behavior only; this is not a UD-11 decision.
    let second_put = put_cart(&srv, &customer.access_token, &request).await;
    let second_get = get_cart(&srv, &customer.access_token).await;
    let mut second_put_cart = second_put.raw.clone();
    second_put_cart
        .as_object_mut()
        .expect("object")
        .remove("mutation");
    assert_eq!(second_get.raw, second_put_cart);
    assert_cart_totals(&second_get.dto, 208_100, 4);
    let first_ids = response_item_ids(&first_get.dto);
    let second_ids = response_item_ids(&second_get.dto);
    assert!(first_ids.is_disjoint(&second_ids));
    assert!(!second_ids.contains(&uuid(CART_ITEM_ID)));
    let (_, second_rows) = persisted_lines(&srv.pool, customer_id).await;
    assert_eq!(database_item_ids(&second_rows), second_ids);
    println!("M5-CART-03 current behavior: all item IDs regenerated on second PUT");
}

#[tokio::test]
#[ignore = "Requires an explicitly granted serial slot on disposable live PostgreSQL 18.x"]
async fn pg18_m5_cart04_concurrent_whole_cart_put_never_interleaves_lines() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (customer_id, _, customer) = srv
        .register_and_verify_customer(&format!("cart04-{tag}"))
        .await;
    let storefront =
        seed_full_storefront_via_owner_api(&srv, &owner.access_token, tag, "560001").await;
    let second_topping = create_topping(
        &srv,
        &owner.access_token,
        &format!("CART04-Topping-{tag}"),
        3_000,
    )
    .await;

    let mut a_plain = basic_item(&storefront);
    a_plain.quantity = 2;
    let mut a_topped = basic_item(&storefront);
    a_topped.topping_ids = vec![storefront.topping.id.clone()];
    a_topped.quantity = 3;
    let payload_a = ReplaceCartRequest {
        items: vec![a_plain, a_topped],
    };

    let mut b_second = basic_item(&storefront);
    b_second.topping_ids = vec![second_topping.id.clone()];
    b_second.quantity = 5;
    let mut b_both = basic_item(&storefront);
    b_both.topping_ids = vec![storefront.topping.id.clone(), second_topping.id.clone()];
    b_both.quantity = 7;
    let payload_b = ReplaceCartRequest {
        items: vec![b_second, b_both],
    };

    // A: 2 * 35000 + 3 * 40000 = 190000, five items.
    // B: 5 * 38000 + 7 * 43000 = 491000, twelve items.
    let initial = put_cart(&srv, &customer.access_token, &payload_a).await;
    assert_simple_http_payload(&initial, &payload_a, 190_000, 5);

    for round in 0..3 {
        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let mut handles = Vec::new();
        for (label, request) in [("A", payload_a.clone()), ("B", payload_b.clone())] {
            let client = srv.client.clone();
            let url = srv.url("/api/v1/cart");
            let token = customer.access_token.clone();
            let barrier = barrier.clone();
            handles.push(tokio::spawn(async move {
                barrier.wait().await;
                let response = client
                    .put(url)
                    .bearer_auth(token)
                    .json(&request)
                    .send()
                    .await
                    .expect("concurrent PUT /api/v1/cart");
                (label, response)
            }));
        }

        let mut responses = BTreeMap::new();
        for handle in handles {
            let (label, response) = handle.await.expect("concurrent PUT task");
            responses.insert(label, decode_cart(response).await);
        }
        assert_simple_http_payload(&responses["A"], &payload_a, 190_000, 5);
        assert_simple_http_payload(&responses["B"], &payload_b, 491_000, 12);

        let final_get = get_cart(&srv, &customer.access_token).await;
        let (cart_id, rows) = persisted_lines(&srv.pool, customer_id).await;
        let matches_a = configurations_match(&rows, &payload_a);
        let matches_b = configurations_match(&rows, &payload_b);
        assert!(
            matches_a ^ matches_b,
            "round {round}: DB must equal exactly one complete payload; rows={}",
            rows.len()
        );
        let winner = if matches_a { "A" } else { "B" };
        let loser = if matches_a { "B" } else { "A" };
        let winning_request = if matches_a { &payload_a } else { &payload_b };
        let (expected_subtotal, expected_count) = if matches_a {
            (190_000, 5)
        } else {
            (491_000, 12)
        };

        let mut winner_put_cart = responses[winner].raw.clone();
        winner_put_cart
            .as_object_mut()
            .expect("object")
            .remove("mutation");
        assert_eq!(final_get.raw, winner_put_cart);
        assert_simple_http_payload(
            &final_get,
            winning_request,
            expected_subtotal,
            expected_count,
        );
        assert_eq!(
            final_get.dto.cart_id.as_deref(),
            Some(cart_id.to_string().as_str())
        );
        assert_eq!(rows.len(), 2);
        assert!(configurations_match(&rows, winning_request));
        assert_eq!(database_item_ids(&rows), response_item_ids(&final_get.dto));
        assert!(response_item_ids(&responses[loser].dto)
            .is_disjoint(&response_item_ids(&final_get.dto)));

        // The winner is whichever complete replacement acquired the cart row
        // lock last. No stale-write acceptance or UD-11 protection is asserted.
        println!(
            "M5-CART-04 round {round}: complete payload {winner} won with {} lines",
            rows.len()
        );
    }
}
