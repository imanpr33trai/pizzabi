//! M5-T04 packages M5-QUOTE-01 and M5-QUOTE-02 live verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. QUOTE-01 proves canonical live pricing for
//! delivery and pickup, GST/fees, flat/percent/capped discounts, modifier
//! extras (including half-and-half averaging), and the canonical totals with
//! the round-half-up paise boundaries. QUOTE-02 proves the live error matrix
//! (unserviceable zone, missing/foreign address, unavailable items,
//! invalid/expired/unknown coupon, empty items). Q-1 delivery-minimum quote
//! enforcement is reconciled here to the canonical checkout envelope (owner
//! decision D-05 approved the M5 plan); Q-3 was resolved under D-03; Q-2
//! (no EMPTY_CART guard on quote) remains recorded on the zone-free path.
//!
//! Gated work that is deliberately NOT claimed here: Q-2 production changes
//! (separate task), four-entry-point parity (VAL-05), and any quote
//! identity/TTL/generation/binding/stale behavior (M5-QUOTE-04 is blocked on
//! UD-10; the stateless response shape is recorded as the UD-10 baseline).

mod common;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    CartItemInputDto, CreateDeliveryZoneRequest, PricingQuoteRequest, PricingQuoteResponse,
};
use pizzora_core::{DiscountType, FulfillmentType};
use pizzora_db::{new_uuid_v4, AddressDto, CreateCouponRequest, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::Value;
use uuid::Uuid;

const PINCODE: &str = "560001";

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

struct Seed {
    storefront: SeededStorefront,
    owner_token: String,
    customer_token: String,
    address_id: String,
}

async fn seed_storefront_and_address(srv: &TestServer, tag: &str) -> Seed {
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let (_, _, customer) = srv.register_and_verify_customer(tag).await;
    let storefront =
        seed_full_storefront_via_owner_api(srv, &owner.access_token, tag, PINCODE).await;
    let address: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&customer.access_token)
        .json(&UpsertAddressRequest {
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
        owner_token: owner.access_token,
        customer_token: customer.access_token,
        address_id: address.id,
    }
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

async fn quote(srv: &TestServer, token: &str, request: &PricingQuoteRequest) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("pricing quote")
}

async fn quote_ok(
    srv: &TestServer,
    token: &str,
    request: &PricingQuoteRequest,
) -> PricingQuoteResponse {
    let resp = quote(srv, token, request).await;
    assert_eq!(resp.status(), StatusCode::OK);
    resp.json().await.expect("PricingQuoteResponse")
}

fn quote_request(
    seed: &Seed,
    items: Vec<CartItemInputDto>,
    fulfillment_type: FulfillmentType,
    coupon_code: Option<String>,
    pincode: Option<String>,
) -> PricingQuoteRequest {
    PricingQuoteRequest {
        items,
        fulfillment_type,
        address_id: Some(seed.address_id.clone()),
        pincode,
        coupon_code,
    }
}

async fn create_coupon(srv: &TestServer, token: &str, request: &CreateCouponRequest) {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/coupons"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create coupon");
    assert_eq!(resp.status(), StatusCode::CREATED);
}

fn coupon_request(
    code: &str,
    discount_type: DiscountType,
    discount_value: i64,
    min_order_paise: i64,
    max_uses: Option<i32>,
    max_discount_paise: Option<i64>,
) -> CreateCouponRequest {
    CreateCouponRequest {
        code: code.to_owned(),
        discount_type,
        discount_value,
        max_discount_paise,
        min_order_paise,
        max_uses,
        max_uses_per_user: 5,
        starts_at: chrono::Utc::now().to_rfc3339(),
        ends_at: (chrono::Utc::now() + chrono::Duration::days(7)).to_rfc3339(),
        is_active: true,
    }
}

/// Attach two toppings to the seeded product and create one active half
/// config: left=[A], right=[B], surcharge 4000.
async fn seed_active_half_config(
    pool: &sqlx::PgPool,
    product_id: &str,
    left_topping: &str,
    right_topping: &str,
    tag: &str,
) -> Uuid {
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
    let id = new_uuid_v4();
    sqlx::query(
        r#"
        INSERT INTO half_and_half_configs
            (id, product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise, is_active)
        VALUES ($1, $2, $3, $4::jsonb, $5::jsonb, 4000, TRUE)
        "#,
    )
    .bind(id)
    .bind(product)
    .bind(format!("Split-{tag}"))
    .bind(serde_json::json!([left_topping]).to_string())
    .bind(serde_json::json!([right_topping]).to_string())
    .execute(pool)
    .await
    .expect("seed active half config");
    id
}

async fn seed_active_modifier(
    pool: &sqlx::PgPool,
    table: &str,
    product_id: &str,
    name: &str,
    extra: i64,
) -> Uuid {
    let id = new_uuid_v4();
    let product = Uuid::parse_str(product_id).expect("product uuid");
    let sql = format!(
        "INSERT INTO {table} (id, product_id, name, extra_price_paise, is_active) VALUES ($1, $2, $3, $4, TRUE)"
    );
    sqlx::query(&sql)
        .bind(id)
        .bind(product)
        .bind(name)
        .bind(extra)
        .execute(pool)
        .await
        .unwrap_or_else(|err| panic!("seed active modifier in {table}: {err}"));
    id
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_quote01_canonical_pricing_delivery_pickup_discounts_modifiers() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let second = {
        let resp = srv
            .client
            .post(srv.url("/api/v1/owner/toppings"))
            .bearer_auth(&seed.owner_token)
            .json(&pizzora_api::dto::CreateToppingRequest {
                name: format!("Prosciutto-{tag}"),
                is_veg: false,
                extra_price_paise: 9_000,
                is_active: true,
            })
            .send()
            .await
            .expect("create second topping");
        assert_eq!(resp.status(), StatusCode::CREATED);
        let topping: pizzora_api::dto::ToppingDto = resp.json().await.unwrap();
        topping
    };
    let active_config = seed_active_half_config(
        &srv.pool,
        &seed.storefront.product.id,
        &seed.storefront.topping.id,
        &second.id,
        tag,
    )
    .await;
    let cheese = seed_active_modifier(
        &srv.pool,
        "cheeses",
        &seed.storefront.product.id,
        &format!("Mozzarella-{tag}"),
        2_500,
    )
    .await;
    let sauce = seed_active_modifier(
        &srv.pool,
        "sauces",
        &seed.storefront.product.id,
        &format!("Marinara-{tag}"),
        1_500,
    )
    .await;
    let standard = seed_active_modifier(
        &srv.pool,
        "standard_toppings",
        &seed.storefront.product.id,
        &format!("Olives-{tag}"),
        1_200,
    )
    .await;

    let two_units = vec![item(
        &seed.storefront,
        2,
        vec![seed.storefront.topping.id.clone()],
    )];

    // ---- Case A: delivery, no coupon. subtotal 80000, tax 4000, fee 4000, total 88000.
    let delivery = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    assert_eq!(delivery.breakdown.subtotal_paise, 80_000);
    assert_eq!(delivery.breakdown.taxable_subtotal_paise, 80_000);
    assert_eq!(delivery.breakdown.discount_paise, 0);
    assert_eq!(delivery.breakdown.taxable_amount_paise, 80_000);
    assert_eq!(delivery.breakdown.delivery_fee_paise, 4_000);
    assert_eq!(delivery.breakdown.gst_bps, 500);
    assert_eq!(delivery.breakdown.tax_paise, 4_000);
    assert_eq!(delivery.breakdown.cgst_paise, 2_000);
    assert_eq!(delivery.breakdown.sgst_paise, 2_000);
    assert_eq!(delivery.breakdown.total_paise, 88_000);
    assert!(delivery.applied_coupon.is_none());
    let zone = delivery
        .delivery_zone
        .as_ref()
        .expect("delivery zone resolved");
    assert_eq!(zone.pincode, PINCODE);
    assert_eq!(zone.min_order_paise, 20_000);
    assert_eq!(zone.delivery_fee_paise, 4_000);
    assert_eq!(zone.estimated_mins, 30);
    assert_eq!(delivery.fulfillment_type, FulfillmentType::Delivery);
    assert!(delivery.is_accepting_orders);
    assert_eq!(delivery.items.len(), 1);
    assert_eq!(delivery.items[0].line_total_paise, 80_000);
    // UD-10 baseline: the stateless quote carries no identity fields.
    let raw: Value = srv
        .client
        .post(srv.url("/api/v1/pricing/quote"))
        .bearer_auth(&seed.customer_token)
        .json(&quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            None,
            None,
        ))
        .send()
        .await
        .expect("raw quote")
        .json()
        .await
        .expect("quote JSON");
    for absent in [
        "quote_id",
        "quote_hash",
        "generation",
        "issued_at",
        "expires_at",
        "cart_version",
    ] {
        assert!(
            raw.get(absent).is_none(),
            "UD-10 baseline: {absent} must not exist on the stateless quote"
        );
    }

    // ---- Case B: pickup. fee 0, no zone, tax 4000, total 84000.
    let pickup = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Pickup,
            None,
            None,
        ),
    )
    .await;
    assert_eq!(pickup.breakdown.delivery_fee_paise, 0);
    assert!(pickup.delivery_zone.is_none(), "pickup resolves no zone");
    assert_eq!(pickup.breakdown.tax_paise, 4_000);
    assert_eq!(pickup.breakdown.total_paise, 84_000);

    // ---- Case C: flat discount 10000. taxable 70000, tax 3500, total 77500.
    let flat_code = format!("FLAT-{tag}");
    create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &flat_code,
            DiscountType::FlatPaise,
            10_000,
            0,
            Some(5),
            None,
        ),
    )
    .await;
    let flat = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some(flat_code.clone()),
            None,
        ),
    )
    .await;
    assert_eq!(flat.breakdown.discount_paise, 10_000);
    assert_eq!(flat.breakdown.taxable_amount_paise, 70_000);
    assert_eq!(flat.breakdown.tax_paise, 3_500);
    assert_eq!(flat.breakdown.cgst_paise, 1_750);
    assert_eq!(flat.breakdown.sgst_paise, 1_750);
    assert_eq!(flat.breakdown.total_paise, 77_500);
    let applied = flat.applied_coupon.expect("applied coupon");
    assert_eq!(
        applied.code,
        flat_code.to_ascii_uppercase(),
        "the applied code echoes the normalized (uppercase) code"
    );
    assert_eq!(applied.discount_paise, 10_000);

    // ---- Case D: percent 20% uncapped. discount 16000, tax 3200, total 71200.
    let pct_code = format!("PCT-{tag}");
    create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(&pct_code, DiscountType::PercentBps, 2_000, 0, Some(5), None),
    )
    .await;
    let pct = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some(pct_code.clone()),
            None,
        ),
    )
    .await;
    assert_eq!(pct.breakdown.discount_paise, 16_000);
    assert_eq!(pct.breakdown.taxable_amount_paise, 64_000);
    assert_eq!(pct.breakdown.tax_paise, 3_200);
    assert_eq!(pct.breakdown.total_paise, 71_200);

    // ---- Case E: percent 50% capped at 10000. Same outcome as the flat case.
    let cap_code = format!("CAP-{tag}");
    create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &cap_code,
            DiscountType::PercentBps,
            5_000,
            0,
            Some(5),
            Some(10_000),
        ),
    )
    .await;
    let capped = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some(cap_code.clone()),
            None,
        ),
    )
    .await;
    assert_eq!(
        capped.breakdown.discount_paise, 10_000,
        "50% of 80000 = 40000 is capped to 10000"
    );
    assert_eq!(capped.breakdown.tax_paise, 3_500);
    assert_eq!(capped.breakdown.total_paise, 77_500);

    // ---- Case F: round-half-up boundary. flat 9990 -> taxable 70010 -> tax 3501.
    let boundary_code = format!("BOUND-{tag}");
    create_coupon(
        &srv,
        &seed.owner_token,
        &coupon_request(
            &boundary_code,
            DiscountType::FlatPaise,
            9_990,
            0,
            Some(5),
            None,
        ),
    )
    .await;
    let boundary = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some(boundary_code.clone()),
            None,
        ),
    )
    .await;
    assert_eq!(boundary.breakdown.discount_paise, 9_990);
    assert_eq!(boundary.breakdown.taxable_amount_paise, 70_010);
    // 70010 * 500 bps = 3500.5 paise -> rounds half-up to 3501.
    assert_eq!(boundary.breakdown.tax_paise, 3_501);
    assert_eq!(boundary.breakdown.cgst_paise, 1_750);
    assert_eq!(boundary.breakdown.sgst_paise, 1_751);
    assert_eq!(boundary.breakdown.total_paise, 70_010 + 4_000 + 3_501);

    // ---- Case G: modifier extras with half-and-half averaging.
    // unit = avg(variant+crust+left, variant+crust+right) + surcharge
    //      = avg(40000, 44000) + 4000 + 2500 + 1500 + 1200 = 42000 + 9200 = 51200.
    let half_item = CartItemInputDto {
        half_and_half_config_id: Some(active_config.to_string()),
        half_and_half_left_topping_ids: vec![seed.storefront.topping.id.clone()],
        half_and_half_right_topping_ids: vec![second.id.clone()],
        cheese_id: Some(cheese.to_string()),
        sauce_id: Some(sauce.to_string()),
        standard_topping_ids: vec![standard.to_string()],
        ..item(&seed.storefront, 1, vec![])
    };
    let half_quote = quote_ok(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            vec![half_item],
            FulfillmentType::Delivery,
            None,
            None,
        ),
    )
    .await;
    assert_eq!(half_quote.breakdown.subtotal_paise, 51_200);
    assert_eq!(half_quote.breakdown.modifier_extra_paise, 9_200);
    // 51200 * 500 bps = 2560 paise exactly.
    assert_eq!(half_quote.breakdown.tax_paise, 2_560);
    assert_eq!(half_quote.breakdown.cgst_paise, 1_280);
    assert_eq!(half_quote.breakdown.sgst_paise, 1_280);
    assert_eq!(half_quote.breakdown.total_paise, 51_200 + 4_000 + 2_560);
    let half_line = &half_quote.items[0];
    assert_eq!(
        half_line
            .cheese
            .as_ref()
            .expect("cheese view")
            .extra_price_paise,
        2_500
    );
    assert_eq!(
        half_line
            .sauce
            .as_ref()
            .expect("sauce view")
            .extra_price_paise,
        1_500
    );
    assert_eq!(half_line.standard_toppings[0].extra_price_paise, 1_200);
    let half_view = half_line.half_and_half.as_ref().expect("half view");
    assert_eq!(half_view.half_and_half_surcharge_paise, 4_000);
    assert!(half_view.is_available);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_quote02_error_matrix_and_observed_divergences() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let two_units = vec![item(
        &seed.storefront,
        2,
        vec![seed.storefront.topping.id.clone()],
    )];
    let single_unit = vec![item(&seed.storefront, 1, vec![])];

    // ---- Unserviceable zone (pincode outside the delivery area) ----
    let unserviceable = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            None,
            Some("560099".to_owned()),
        ),
    )
    .await;
    let unserviceable_status = unserviceable.status();
    assert_eq!(unserviceable_status, StatusCode::UNPROCESSABLE_ENTITY);
    expect_error(
        unserviceable,
        StatusCode::UNPROCESSABLE_ENTITY,
        "ZONE_UNSERVICEABLE",
    )
    .await;

    // ---- Missing address (ADDRESS_NOT_FOUND) ----
    let missing = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(new_uuid_v4().to_string()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    expect_error(missing, StatusCode::NOT_FOUND, "ADDRESS_NOT_FOUND").await;

    // ---- Foreign address (another customer's address) ----
    let (_, _, other_customer) = srv.register_and_verify_customer(&format!("{tag}-b")).await;
    let foreign_address: AddressDto = srv
        .client
        .post(srv.url("/api/v1/me/addresses"))
        .bearer_auth(&other_customer.access_token)
        .json(&UpsertAddressRequest {
            label: "Home".to_owned(),
            line1: "Other Street".to_owned(),
            line2: None,
            landmark: None,
            pincode: PINCODE.to_owned(),
            city: "Bengaluru".to_owned(),
            is_default: true,
        })
        .send()
        .await
        .expect("create foreign address")
        .json()
        .await
        .expect("AddressDto");
    let foreign = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: two_units.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(foreign_address.id.clone()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    expect_error(foreign, StatusCode::FORBIDDEN, "FORBIDDEN").await;

    // ---- Unavailable item (inactive product) -> Q-3 singular code observed ----
    let inactive_product_resp = srv
        .client
        .post(srv.url("/api/v1/owner/products"))
        .bearer_auth(&seed.owner_token)
        .json(&pizzora_api::dto::CreateProductRequest {
            category_id: seed.storefront.category.id.clone(),
            name: format!("Hidden-{tag}"),
            description: String::new(),
            is_veg: true,
            is_active: false,
            is_taxable: true,
            variants: vec![pizzora_api::dto::CreateVariantRequest {
                size_code: pizzora_core::SizeCode::Medium,
                price_paise: 20_000,
                is_active: true,
            }],
        })
        .send()
        .await
        .expect("create inactive product");
    assert_eq!(inactive_product_resp.status(), StatusCode::CREATED);
    let inactive_product: Value = inactive_product_resp.json().await.unwrap();
    let unavailable_quote = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: vec![CartItemInputDto {
                id: None,
                product_id: inactive_product["id"]
                    .as_str()
                    .expect("product id")
                    .to_owned(),
                variant_id: inactive_product["variants"][0]["id"]
                    .as_str()
                    .expect("variant id")
                    .to_owned(),
                crust_id: seed.storefront.crust.id.clone(),
                topping_ids: vec![],
                quantity: 1,
                client_unit_price_paise: None,
                cheese_id: None,
                sauce_id: None,
                standard_topping_ids: Vec::new(),
                half_and_half_config_id: None,
                half_and_half_left_topping_ids: Vec::new(),
                half_and_half_right_topping_ids: Vec::new(),
            }],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    // Q-3 (D-03): plural canonical code with the first unavailable item's
    // first issue message and issue_code/product_id details.
    let unavailable_envelope: pizzora_api::error::ApiErrorEnvelope =
        unavailable_quote.json().await.expect("error envelope");
    assert_eq!(
        unavailable_envelope.error.code, "CART_ITEMS_UNAVAILABLE",
        "canonical plural code"
    );
    assert_eq!(
        unavailable_envelope.error.message,
        format!("Hidden-{tag} is currently unavailable."),
        "first issue message names the inactive product"
    );
    assert_eq!(
        unavailable_envelope
            .error
            .details
            .get("issue_code")
            .map(String::as_str),
        Some("PRODUCT_UNAVAILABLE"),
        "issue_code detail carries the canonical issue wire name"
    );
    assert_eq!(
        unavailable_envelope
            .error
            .details
            .get("product_id")
            .map(String::as_str),
        inactive_product["id"].as_str(),
        "product_id detail carries the unavailable product"
    );

    // ---- Foreign product (hard FK check on the quote path) ----
    let foreign_product = quote(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: vec![CartItemInputDto {
                id: None,
                product_id: new_uuid_v4().to_string(),
                variant_id: seed.storefront.variant_id.clone(),
                crust_id: seed.storefront.crust.id.clone(),
                topping_ids: vec![],
                quantity: 1,
                client_unit_price_paise: None,
                cheese_id: None,
                sauce_id: None,
                standard_topping_ids: Vec::new(),
                half_and_half_config_id: None,
                half_and_half_left_topping_ids: Vec::new(),
                half_and_half_right_topping_ids: Vec::new(),
            }],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: Some(seed.address_id.clone()),
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    expect_error(
        foreign_product,
        StatusCode::BAD_REQUEST,
        "INVALID_PRODUCT_ID",
    )
    .await;

    // ---- Expired and unknown coupons ----
    let expired_code = format!("EXP-{tag}");
    create_coupon(
        &srv,
        &seed.owner_token,
        &CreateCouponRequest {
            code: expired_code.clone(),
            discount_type: DiscountType::FlatPaise,
            discount_value: 10_000,
            max_discount_paise: None,
            min_order_paise: 0,
            max_uses: Some(5),
            max_uses_per_user: 5,
            starts_at: "2020-01-01T00:00:00Z".to_owned(),
            ends_at: "2021-01-01T00:00:00Z".to_owned(),
            is_active: true,
        },
    )
    .await;
    let expired = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some(expired_code),
            None,
        ),
    )
    .await;
    expect_error(expired, StatusCode::UNPROCESSABLE_ENTITY, "COUPON_EXPIRED").await;
    let unknown = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            Some("NO-SUCH-COUPON".to_owned()),
            None,
        ),
    )
    .await;
    expect_error(
        unknown,
        StatusCode::UNPROCESSABLE_ENTITY,
        "COUPON_NOT_FOUND",
    )
    .await;

    // ---- Q-1 reconciled (D-05 approved plan): the quote now enforces the
    // delivery minimum exactly as checkout does. A below-minimum delivery
    // quote returns 422 DELIVERY_MIN_ORDER_NOT_MET with the checkout
    // envelope — the same message form and the zone minimum in the
    // `min_order_paise` detail.
    let high_min_zone = CreateDeliveryZoneRequest {
        pincode: "560002".to_owned(),
        area_name: format!("Premium-{tag}"),
        min_order_paise: 100_000,
        delivery_fee_paise: 5_000,
        estimated_mins: 40,
        is_active: true,
    };
    let zone_resp = srv
        .client
        .post(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(&seed.owner_token)
        .json(&high_min_zone)
        .send()
        .await
        .expect("create high-min zone");
    assert_eq!(zone_resp.status(), StatusCode::CREATED);
    let below_min = quote(
        &srv,
        &seed.customer_token,
        &quote_request(
            &seed,
            two_units.clone(),
            FulfillmentType::Delivery,
            None,
            Some("560002".to_owned()),
        ),
    )
    .await;
    let below_min_status = below_min.status();
    let below_min_body = below_min.bytes().await.expect("error body");
    let below_min_envelope: pizzora_api::error::ApiErrorEnvelope =
        serde_json::from_slice(&below_min_body).unwrap_or_else(|err| {
            panic!(
                "expected 422 DELIVERY_MIN_ORDER_NOT_MET envelope, got {below_min_status} with body {} ({err})",
                String::from_utf8_lossy(&below_min_body)
            )
        });
    assert_eq!(below_min_status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(below_min_envelope.error.code, "DELIVERY_MIN_ORDER_NOT_MET");
    assert_eq!(
        below_min_envelope.error.message, "Minimum order amount for delivery to 560002 is Rs 1000.",
        "quote mirrors the checkout message form"
    );
    assert_eq!(
        below_min_envelope
            .error
            .details
            .get("min_order_paise")
            .map(String::as_str),
        Some("100000"),
        "the zone minimum is carried in the details"
    );

    // ---- Q-2 observed divergence (recorded on the zone-free path): an empty
    // item list still quotes successfully instead of the canonical
    // 400 EMPTY_CART. With Q-1 enforcement, a zone-resolving delivery quote
    // now hits the delivery minimum first, so the Q-2 observation is isolated
    // on a delivery request with no address and no pincode: no zone resolves,
    // the delivery minimum does not apply, and the quote still accepts empty
    // items.
    let empty = quote_ok(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: vec![],
            fulfillment_type: FulfillmentType::Delivery,
            address_id: None,
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    assert!(empty.items.is_empty());
    assert_eq!(empty.breakdown.subtotal_paise, 0);
    assert_eq!(empty.breakdown.tax_paise, 0);
    assert_eq!(empty.breakdown.delivery_fee_paise, 0);
    assert_eq!(empty.breakdown.total_paise, 0);

    // ---- Delivery without address or pincode resolves no zone and no fee ----
    let no_zone = quote_ok(
        &srv,
        &seed.customer_token,
        &PricingQuoteRequest {
            items: single_unit.clone(),
            fulfillment_type: FulfillmentType::Delivery,
            address_id: None,
            pincode: None,
            coupon_code: None,
        },
    )
    .await;
    assert!(no_zone.delivery_zone.is_none());
    assert_eq!(no_zone.breakdown.delivery_fee_paise, 0);
    assert_eq!(no_zone.breakdown.total_paise, 35_000 + 1_750);
}
