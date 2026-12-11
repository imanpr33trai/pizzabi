//! B-20.2 live inactive-versus-foreign modifier verification.
//!
//! Each ignored test uses a fresh disposable `pizzora_it_%` PostgreSQL database
//! and the real HTTP router. D-04B requires inactive-but-existing modifier rows
//! to reach the validation lookup and produce canonical `*_UNAVAILABLE`
//! outcomes, while public catalog display remains strictly active-only.

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CheckoutRequest, PricingQuoteRequest, ReplaceCartRequest, ValidateCartRequest,
};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::new_uuid_v4;
use reqwest::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

const PINCODE: &str = "560001";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModifierKind {
    Cheese,
    Sauce,
    StandardTopping,
    HalfAndHalf,
}

impl ModifierKind {
    fn inactive_code(self) -> &'static str {
        match self {
            Self::Cheese => "CHEESE_UNAVAILABLE",
            Self::Sauce => "SAUCE_UNAVAILABLE",
            Self::StandardTopping => "STANDARD_TOPPING_UNAVAILABLE",
            Self::HalfAndHalf => "HALF_AND_HALF_UNAVAILABLE",
        }
    }

    fn foreign_code(self) -> &'static str {
        match self {
            Self::Cheese => "CHEESE_NOT_IN_PRODUCT",
            Self::Sauce => "SAUCE_NOT_IN_PRODUCT",
            Self::StandardTopping => "STANDARD_TOPPING_NOT_IN_PRODUCT",
            Self::HalfAndHalf => "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
        }
    }

    fn row_name(self) -> &'static str {
        match self {
            Self::Cheese => "Inactive Cheese",
            Self::Sauce => "Inactive Sauce",
            Self::StandardTopping => "Inactive Standard",
            Self::HalfAndHalf => "Inactive Split",
        }
    }

    fn soft_placeholder(self) -> &'static str {
        match self {
            Self::Cheese => "Selected cheese",
            Self::Sauce => "Selected sauce",
            Self::StandardTopping => "Selected standard topping",
            Self::HalfAndHalf => "Selected half-and-half",
        }
    }
}

#[derive(Debug)]
struct Fixture {
    inactive_cheese_id: Uuid,
    inactive_sauce_id: Uuid,
    inactive_standard_id: Uuid,
    inactive_half_id: Uuid,
    active_cheese_id: Uuid,
    active_sauce_id: Uuid,
    active_standard_id: Uuid,
    active_half_id: Uuid,
    right_topping_id: Uuid,
}

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    address_id: String,
}

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("fixture UUID")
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
        .json(&json!({
            "label": "Office",
            "line1": "MG Road",
            "line2": null,
            "landmark": null,
            "pincode": PINCODE,
            "city": "Bengaluru",
            "is_default": true
        }))
        .send()
        .await
        .expect("create address");
    assert_eq!(address_response.status(), StatusCode::CREATED);
    let address: Value = address_response.json().await.expect("address JSON");
    Seed {
        storefront,
        owner_token: owner.access_token,
        customer_token: customer.access_token,
        address_id: address["id"].as_str().expect("address id").to_owned(),
    }
}

async fn expect_error(
    response: reqwest::Response,
    status: StatusCode,
    code: &str,
) -> pizzora_api::error::ApiErrorEnvelope {
    let actual = response.status();
    let body = response.bytes().await.expect("error body");
    let envelope: pizzora_api::error::ApiErrorEnvelope = serde_json::from_slice(&body)
        .unwrap_or_else(|error| {
            panic!(
                "expected {status} {code}, got {actual} with body {} ({error})",
                String::from_utf8_lossy(&body)
            )
        });
    assert_eq!(actual, status, "unexpected status for {code}: {envelope:?}");
    assert_eq!(envelope.error.code, code, "unexpected error code");
    envelope
}

async fn expect_inactive_hard_classification(response: reqwest::Response, kind: ModifierKind) {
    // B-20.2 makes the present-but-inactive row visible to core. The existing
    // API DomainError conversion then uses its generic 400 envelope while the
    // Display payload retains core's canonical code and resolved row name.
    // Changing that global envelope mapping is outside this loader-only task.
    let envelope = expect_error(response, StatusCode::BAD_REQUEST, "VALIDATION_ERROR").await;
    assert!(
        envelope
            .error
            .message
            .starts_with(&format!("{}: ", kind.inactive_code())),
        "{kind:?}: canonical core code missing from error message: {envelope:?}"
    );
    assert!(
        envelope.error.message.contains(kind.row_name()),
        "{kind:?}: resolved inactive row name missing from error message: {envelope:?}"
    );
}

async fn expect_soft_unavailable(
    response: reqwest::Response,
    kind: ModifierKind,
    expected_message_part: &str,
) {
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = response.json().await.expect("validate JSON");
    assert_eq!(body["items"][0]["is_available"], false);
    let issues = body["items"][0]["issues"]
        .as_array()
        .expect("validation issues");
    let issue = issues
        .iter()
        .find(|issue| issue["code"] == kind.inactive_code())
        .unwrap_or_else(|| panic!("{kind:?}: expected {} in {issues:?}", kind.inactive_code()));
    assert!(
        issue["message"]
            .as_str()
            .expect("issue message")
            .contains(expected_message_part),
        "{kind:?}: expected message containing {expected_message_part:?}, got {issue:?}"
    );
}

async fn seed_modifier_fixture(srv: &TestServer, seed: &Seed) -> Fixture {
    let product_id = uuid(&seed.storefront.product.id);
    let left_topping_id = uuid(&seed.storefront.topping.id);
    let right_topping_resp = srv
        .client
        .post(srv.url("/api/v1/owner/toppings"))
        .bearer_auth(&seed.owner_token)
        .json(&json!({
            "name": "B202 Right Topping",
            "is_veg": true,
            "extra_price_paise": 3000,
            "is_active": true
        }))
        .send()
        .await
        .expect("create right topping");
    assert_eq!(right_topping_resp.status(), StatusCode::CREATED);
    let right_topping: Value = right_topping_resp.json().await.expect("topping JSON");
    let right_topping_id = uuid(right_topping["id"].as_str().expect("right topping id"));

    sqlx::query(
        "INSERT INTO product_toppings (product_id, topping_id, sort_order) \
         VALUES ($1, $2, 0), ($1, $3, 1)",
    )
    .bind(product_id)
    .bind(left_topping_id)
    .bind(right_topping_id)
    .execute(&srv.pool)
    .await
    .expect("attach modifier toppings");

    let active_cheese_id = new_uuid_v4();
    let inactive_cheese_id = new_uuid_v4();
    sqlx::query(
        "INSERT INTO cheeses (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, 'Active Cheese', 2000, TRUE, 0), \
                ($3, $2, 'Inactive Cheese', 2000, FALSE, 2)",
    )
    .bind(active_cheese_id)
    .bind(product_id)
    .bind(inactive_cheese_id)
    .execute(&srv.pool)
    .await
    .expect("seed cheeses");

    let active_sauce_id = new_uuid_v4();
    let inactive_sauce_id = new_uuid_v4();
    sqlx::query(
        "INSERT INTO sauces (id, product_id, name, extra_price_paise, is_active, sort_order) \
         VALUES ($1, $2, 'Active Sauce', 1500, TRUE, 0), \
                ($3, $2, 'Inactive Sauce', 1500, FALSE, 2)",
    )
    .bind(active_sauce_id)
    .bind(product_id)
    .bind(inactive_sauce_id)
    .execute(&srv.pool)
    .await
    .expect("seed sauces");

    let active_standard_id = new_uuid_v4();
    let inactive_standard_id = new_uuid_v4();
    sqlx::query(
        r#"
        INSERT INTO standard_toppings (
            id, product_id, name, is_veg, extra_price_paise, is_default, is_active, sort_order
        ) VALUES
            ($1, $2, 'Active Standard', TRUE, 900, FALSE, TRUE, 2),
            ($3, $2, 'Inactive Standard', TRUE, 1200, FALSE, FALSE, 0)
        "#,
    )
    .bind(active_standard_id)
    .bind(product_id)
    .bind(inactive_standard_id)
    .execute(&srv.pool)
    .await
    .expect("seed standard toppings");

    let active_half_id = new_uuid_v4();
    let inactive_half_id = new_uuid_v4();
    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs (
            id, product_id, name, left_topping_ids, right_topping_ids,
            half_and_half_surcharge_paise, is_active, sort_order
        ) VALUES
            ($1, $2, 'Active Split', $3::jsonb, $4::jsonb, 4000, TRUE, 0),
            ($5, $2, 'Inactive Split', $3::jsonb, $4::jsonb, 4000, FALSE, 2)
        "#,
    )
    .bind(active_half_id)
    .bind(product_id)
    .bind(json!([left_topping_id]).to_string())
    .bind(json!([right_topping_id]).to_string())
    .bind(inactive_half_id)
    .execute(&srv.pool)
    .await
    .expect("seed half configs");

    Fixture {
        inactive_cheese_id,
        inactive_sauce_id,
        inactive_standard_id,
        inactive_half_id,
        active_cheese_id,
        active_sauce_id,
        active_standard_id,
        active_half_id,
        right_topping_id,
    }
}

fn cart_item(
    seed: &Seed,
    quantity: i32,
    kind: ModifierKind,
    fixture: &Fixture,
    foreign: bool,
) -> CartItemInputDto {
    let selected_id = if foreign {
        new_uuid_v4().to_string()
    } else {
        match kind {
            ModifierKind::Cheese => fixture.inactive_cheese_id.to_string(),
            ModifierKind::Sauce => fixture.inactive_sauce_id.to_string(),
            ModifierKind::StandardTopping => fixture.inactive_standard_id.to_string(),
            ModifierKind::HalfAndHalf => fixture.inactive_half_id.to_string(),
        }
    };
    let mut item = CartItemInputDto {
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
    };
    match kind {
        ModifierKind::Cheese => item.cheese_id = Some(selected_id),
        ModifierKind::Sauce => item.sauce_id = Some(selected_id),
        ModifierKind::StandardTopping => item.standard_topping_ids = vec![selected_id],
        ModifierKind::HalfAndHalf => {
            item.half_and_half_config_id = Some(selected_id);
            item.half_and_half_left_topping_ids = vec![seed.storefront.topping.id.clone()];
            item.half_and_half_right_topping_ids = vec![fixture.right_topping_id.to_string()];
        }
    }
    item
}

async fn put_cart(srv: &TestServer, seed: &Seed, item: &CartItemInputDto) -> reqwest::Response {
    srv.client
        .put(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .json(&ReplaceCartRequest {
            items: vec![item.clone()],
        })
        .send()
        .await
        .expect("PUT /api/v1/cart")
}

async fn validate_cart(
    srv: &TestServer,
    seed: &Seed,
    item: &CartItemInputDto,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/cart/validate"))
        .bearer_auth(&seed.customer_token)
        .json(&ValidateCartRequest {
            items: vec![item.clone()],
        })
        .send()
        .await
        .expect("POST /api/v1/cart/validate")
}

async fn quote(srv: &TestServer, seed: &Seed, item: &CartItemInputDto) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&PricingQuoteRequest {
            items: vec![item.clone()],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        })
        .send()
        .await
        .expect("POST /api/v1/pricing/quote")
}

async fn checkout(
    srv: &TestServer,
    seed: &Seed,
    item: &CartItemInputDto,
    tag: &str,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(&seed.customer_token)
        .header("Idempotency-Key", format!("b202-{tag}"))
        .json(&CheckoutRequest {
            items: vec![item.clone()],
            fulfillment_type: FulfillmentType::Delivery,
            schedule_type: ScheduleType::Asap,
            scheduled_slot_id: None,
            address_id: Some(seed.address_id.clone()),
            payment_method: PaymentMethod::Cod,
            coupon_code: None,
            clear_cart: false,
        })
        .send()
        .await
        .expect("POST /api/v1/checkout")
}

async fn public_menu(srv: &TestServer) -> Value {
    let response = srv
        .client
        .get(srv.url("/api/v1/catalog/menu"))
        .send()
        .await
        .expect("public menu");
    assert_eq!(response.status(), StatusCode::OK);
    response.json().await.expect("public menu JSON")
}

fn product_menu_ids(menu: &Value, product_id: &str, collection: &str) -> Vec<String> {
    menu["products"]
        .as_array()
        .expect("public menu products")
        .iter()
        .find(|product| product["id"] == product_id)
        .expect("seeded product in public menu")[collection]
        .as_array()
        .expect("product modifier collection")
        .iter()
        .map(|row| row["id"].as_str().expect("modifier id").to_owned())
        .collect()
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b202_inactive_modifiers_reach_core_classification_across_entry_points() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let fixture = seed_modifier_fixture(&srv, &seed).await;
    let kinds = [
        ModifierKind::Cheese,
        ModifierKind::Sauce,
        ModifierKind::StandardTopping,
        ModifierKind::HalfAndHalf,
    ];

    for kind in kinds {
        let inactive = cart_item(&seed, 1, kind, &fixture, false);
        let foreign = cart_item(&seed, 1, kind, &fixture, true);

        let put = put_cart(&srv, &seed, &inactive).await;
        expect_inactive_hard_classification(put, kind).await;
        let put = put_cart(&srv, &seed, &foreign).await;
        expect_error(put, StatusCode::BAD_REQUEST, kind.foreign_code()).await;

        let inactive_quote = quote(&srv, &seed, &inactive).await;
        expect_inactive_hard_classification(inactive_quote, kind).await;
        let foreign_quote = quote(&srv, &seed, &foreign).await;
        expect_error(foreign_quote, StatusCode::BAD_REQUEST, kind.foreign_code()).await;

        let inactive_checkout =
            checkout(&srv, &seed, &inactive, &format!("{kind:?}-inactive")).await;
        expect_inactive_hard_classification(inactive_checkout, kind).await;
        let foreign_checkout = checkout(&srv, &seed, &foreign, &format!("{kind:?}-foreign")).await;
        expect_error(
            foreign_checkout,
            StatusCode::BAD_REQUEST,
            kind.foreign_code(),
        )
        .await;

        // Soft validation resolves inactive rows by name and foreign rows by
        // placeholder. The existing API half-config pre-check rejects an
        // inactive config before soft evaluation; this is distinct from B-20.1's
        // exact-array comparison, which these fixtures satisfy.
        let validate = validate_cart(&srv, &seed, &inactive).await;
        if kind == ModifierKind::HalfAndHalf {
            expect_error(validate, StatusCode::BAD_REQUEST, kind.inactive_code()).await;
        } else {
            expect_soft_unavailable(validate, kind, kind.row_name()).await;
        }
        let validate = validate_cart(&srv, &seed, &foreign).await;
        expect_soft_unavailable(validate, kind, kind.soft_placeholder()).await;

        let cart_count: i64 = sqlx::query_scalar("SELECT count(*) FROM cart_items")
            .fetch_one(&srv.pool)
            .await
            .expect("cart item count");
        assert_eq!(cart_count, 0, "{kind:?}: failed writes leave no cart rows");
        let order_count: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
            .fetch_one(&srv.pool)
            .await
            .expect("order count");
        assert_eq!(order_count, 0, "{kind:?}: failed checkouts leave no orders");
    }
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_b202_public_menu_stays_active_only_and_soft_views_show_inactive_rows() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let fixture = seed_modifier_fixture(&srv, &seed).await;
    let product_id = seed.storefront.product.id.clone();

    // Public menu must expose only the active rows before deactivation.
    let menu_before = public_menu(&srv).await;
    for (collection, active_id, inactive_id) in [
        (
            "cheeses",
            fixture.active_cheese_id,
            fixture.inactive_cheese_id,
        ),
        ("sauces", fixture.active_sauce_id, fixture.inactive_sauce_id),
        (
            "standard_toppings",
            fixture.active_standard_id,
            fixture.inactive_standard_id,
        ),
        (
            "half_and_half_configs",
            fixture.active_half_id,
            fixture.inactive_half_id,
        ),
    ] {
        let ids = product_menu_ids(&menu_before, &product_id, collection);
        assert!(
            ids.contains(&active_id.to_string()),
            "{collection}: {ids:?}"
        );
        assert!(
            !ids.contains(&inactive_id.to_string()),
            "{collection}: {ids:?}"
        );
    }

    // Temporarily activate the rows whose later deactivation this test needs to
    // simulate. All selected references can then pass the hard write, including
    // B-20.1's exact half-config comparison and both standard-topping selections.
    for (table, id) in [
        ("cheeses", fixture.inactive_cheese_id),
        ("sauces", fixture.inactive_sauce_id),
        ("standard_toppings", fixture.inactive_standard_id),
        ("half_and_half_configs", fixture.inactive_half_id),
    ] {
        sqlx::query(&format!(
            "UPDATE {table} SET is_active = TRUE WHERE id = $1"
        ))
        .bind(id)
        .execute(&srv.pool)
        .await
        .unwrap_or_else(|error| panic!("activate {table} fixture: {error}"));
    }
    let mut item = cart_item(&seed, 2, ModifierKind::Cheese, &fixture, false);
    item.sauce_id = Some(fixture.inactive_sauce_id.to_string());
    item.standard_topping_ids = vec![
        fixture.inactive_standard_id.to_string(),
        fixture.active_standard_id.to_string(),
    ];
    item.half_and_half_config_id = Some(fixture.inactive_half_id.to_string());
    item.half_and_half_left_topping_ids = vec![seed.storefront.topping.id.clone()];
    item.half_and_half_right_topping_ids = vec![fixture.right_topping_id.to_string()];
    let put = put_cart(&srv, &seed, &item).await;
    assert_eq!(put.status(), StatusCode::OK, "active cart PUT body");

    // Deactivate exactly the persisted rows. The validation/view loader must
    // retain them while the independent public-menu queries continue to hide them.
    for (table, id) in [
        ("cheeses", fixture.inactive_cheese_id),
        ("sauces", fixture.inactive_sauce_id),
        ("standard_toppings", fixture.inactive_standard_id),
        ("half_and_half_configs", fixture.inactive_half_id),
    ] {
        sqlx::query(&format!(
            "UPDATE {table} SET is_active = FALSE WHERE id = $1"
        ))
        .bind(id)
        .execute(&srv.pool)
        .await
        .unwrap_or_else(|error| panic!("deactivate {table} fixture: {error}"));
    }

    let menu = public_menu(&srv).await;
    for (collection, active_id, inactive_id) in [
        (
            "cheeses",
            fixture.active_cheese_id,
            fixture.inactive_cheese_id,
        ),
        ("sauces", fixture.active_sauce_id, fixture.inactive_sauce_id),
        (
            "standard_toppings",
            fixture.active_standard_id,
            fixture.inactive_standard_id,
        ),
        (
            "half_and_half_configs",
            fixture.active_half_id,
            fixture.inactive_half_id,
        ),
    ] {
        let ids = product_menu_ids(&menu, &product_id, collection);
        assert!(
            ids.contains(&active_id.to_string()),
            "{collection}: {ids:?}"
        );
        assert!(
            !ids.contains(&inactive_id.to_string()),
            "{collection}: {ids:?}"
        );
    }

    let cart_response = srv
        .client
        .get(srv.url("/api/v1/cart"))
        .bearer_auth(&seed.customer_token)
        .send()
        .await
        .expect("GET cart");
    assert_eq!(cart_response.status(), StatusCode::OK);
    let cart: Value = cart_response.json().await.expect("cart JSON");
    assert_eq!(cart["items"][0]["is_available"], false);

    let cheese = &cart["items"][0]["cheese"];
    assert_eq!(cheese["cheese_id"], json!(fixture.inactive_cheese_id));
    assert_eq!(cheese["name"], json!("Inactive Cheese"));
    assert_eq!(cheese["is_available"], false);

    let sauce = &cart["items"][0]["sauce"];
    assert_eq!(sauce["sauce_id"], json!(fixture.inactive_sauce_id));
    assert_eq!(sauce["name"], json!("Inactive Sauce"));
    assert_eq!(sauce["is_available"], false);

    let standard = cart["items"][0]["standard_toppings"]
        .as_array()
        .expect("standard topping views");
    let standard_ids: Vec<String> = standard
        .iter()
        .map(|row| {
            row["standard_topping_id"]
                .as_str()
                .expect("standard id")
                .to_owned()
        })
        .collect();
    assert_eq!(
        standard_ids,
        vec![
            fixture.inactive_standard_id.to_string(),
            fixture.active_standard_id.to_string()
        ],
        "inactive standard rows must remain in canonical sort_order/name order"
    );
    assert_eq!(standard[0]["name"], json!("Inactive Standard"));
    assert_eq!(standard[0]["is_available"], false);
    assert_eq!(standard[1]["name"], json!("Active Standard"));
    assert_eq!(standard[1]["is_available"], true);

    let half = &cart["items"][0]["half_and_half"];
    assert_eq!(
        half["half_and_half_config_id"],
        json!(fixture.inactive_half_id)
    );
    assert_eq!(half["name"], json!("Inactive Split"));
    assert_eq!(half["is_available"], false);
    assert_eq!(
        half["left_topping_ids"],
        json!([seed.storefront.topping.id])
    );
    assert_eq!(half["right_topping_ids"], json!([fixture.right_topping_id]));
}
