//! M5-T06 live delivery zone and scheduled slot verification.
//!
//! Every test runs against a fresh isolated `pizzora_it_%` PostgreSQL database
//! created by `setup_pool()` (migrations `0001`–`0011` applied) and drives the
//! real HTTP router serially. This suite proves the M5-T06 acceptance items
//! that cannot be proven hermetically: pincode serviceability hit/miss and
//! owner zone CRUD, public slot listing bookability/reasons, owner slot CRUD
//! and capacity guards, scheduled-checkout slot validation, the concurrent
//! final-seat race with database state assertions, and the in-use delete
//! guard. The COD commit/Razorpay-pending/failure/expiry/cancel release
//! reservation lifecycle belongs to M5-T07 and is intentionally not claimed
//! here. Q-1 quote-minimum parity is a separate open task and is not touched.

mod common;

use std::sync::Arc;

use common::{seed_full_storefront_via_owner_api, setup_pool, SeededStorefront, TestServer};
use pizzora_api::dto::{
    AvailableSlotsResponse, CartItemInputDto, CheckoutRequest, CheckoutResponse,
    CreateDeliveryZoneRequest, CreateScheduledSlotRequest, DeliveryZoneCheckResponse,
    DeliveryZoneDto, ScheduledSlotDto, UpdateDeliveryZoneRequest, UpdateScheduledSlotRequest,
};
use pizzora_core::{FulfillmentType, PaymentMethod, ScheduleType};
use pizzora_db::{new_uuid_v4, AddressDto, UpsertAddressRequest};
use reqwest::StatusCode;
use serde_json::Value;
use uuid::Uuid;

const FUTURE_DATE: &str = "2099-01-01";
const PAST_DATE: &str = "2020-01-01";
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

fn zone_request(tag: &str, pincode: &str) -> CreateDeliveryZoneRequest {
    CreateDeliveryZoneRequest {
        pincode: pincode.to_owned(),
        area_name: format!("Indiranagar-{tag}"),
        min_order_paise: 20_000,
        delivery_fee_paise: 4_000,
        estimated_mins: 30,
        is_active: true,
    }
}

fn slot_request(
    date: &str,
    fulfillment_type: FulfillmentType,
    start: &str,
    end: &str,
    capacity: i32,
) -> CreateScheduledSlotRequest {
    CreateScheduledSlotRequest {
        slot_date: date.to_owned(),
        fulfillment_type,
        start_time_ist: start.to_owned(),
        end_time_ist: end.to_owned(),
        cutoff_at: None,
        cutoff_minutes_before_start: Some(30),
        max_capacity: capacity,
        is_active: true,
    }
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

fn checkout_body(
    seed: &Seed,
    fulfillment_type: FulfillmentType,
    schedule_type: ScheduleType,
    scheduled_slot_id: Option<String>,
) -> CheckoutRequest {
    CheckoutRequest {
        items: vec![CartItemInputDto {
            id: None,
            product_id: seed.storefront.product.id.clone(),
            variant_id: seed.storefront.variant_id.clone(),
            crust_id: seed.storefront.crust.id.clone(),
            topping_ids: vec![seed.storefront.topping.id.clone()],
            quantity: 2,
            client_unit_price_paise: None,
            cheese_id: None,
            sauce_id: None,
            standard_topping_ids: Vec::new(),
            half_and_half_config_id: None,
            half_and_half_left_topping_ids: Vec::new(),
            half_and_half_right_topping_ids: Vec::new(),
        }],
        fulfillment_type,
        schedule_type,
        scheduled_slot_id,
        address_id: Some(seed.address_id.clone()),
        payment_method: PaymentMethod::Cod,
        coupon_code: None,
        clear_cart: false,
    }
}

async fn create_slot(
    srv: &TestServer,
    token: &str,
    request: &CreateScheduledSlotRequest,
) -> ScheduledSlotDto {
    let resp = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(token)
        .json(request)
        .send()
        .await
        .expect("create slot");
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.json().await.expect("ScheduledSlotDto")
}

async fn reserved_count(pool: &sqlx::PgPool, slot_id: &str) -> i32 {
    sqlx::query_scalar("SELECT reserved_count FROM scheduled_slots WHERE id = $1")
        .bind(Uuid::parse_str(slot_id).expect("slot uuid"))
        .fetch_one(pool)
        .await
        .expect("reserved_count")
}

async fn reservation_rows(pool: &sqlx::PgPool, slot_id: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM scheduled_slot_reservations WHERE slot_id = $1")
        .bind(Uuid::parse_str(slot_id).expect("slot uuid"))
        .fetch_one(pool)
        .await
        .expect("reservation rows")
}

async fn checkout(
    srv: &TestServer,
    customer_token: &str,
    idempotency_key: &str,
    body: &CheckoutRequest,
) -> reqwest::Response {
    srv.client
        .post(srv.url("/api/v1/checkout"))
        .bearer_auth(customer_token)
        .header("Idempotency-Key", idempotency_key)
        .json(body)
        .send()
        .await
        .expect("checkout request")
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_zone01_serviceability_and_owner_crud() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let (_, owner) = srv.bootstrap_and_login_owner(tag).await;
    let token = &owner.access_token;

    // ---- Owner create + serviceability hit ----
    let create = srv
        .client
        .post(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .json(&zone_request(tag, PINCODE))
        .send()
        .await
        .expect("create zone");
    assert_eq!(create.status(), StatusCode::CREATED);
    let zone: DeliveryZoneDto = create.json().await.unwrap();
    assert_eq!(zone.pincode, PINCODE);
    assert_eq!(zone.min_order_paise, 20_000);
    assert_eq!(zone.delivery_fee_paise, 4_000);

    let hit: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/delivery-zones/check?pincode={PINCODE}")))
        .send()
        .await
        .expect("zone check hit")
        .json()
        .await
        .expect("DeliveryZoneCheckResponse");
    assert!(hit.is_serviceable, "serviced pincode must be a hit");
    assert_eq!(hit.pincode, PINCODE);
    let zone_in_hit = hit.zone.expect("zone payload on hit");
    assert_eq!(zone_in_hit.min_order_paise, 20_000);
    assert_eq!(zone_in_hit.estimated_mins, 30);
    assert!(hit.message.contains("Delivery available"));

    // ---- Serviceability miss on a valid but unserviced pincode ----
    let miss: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url("/api/v1/delivery-zones/check?pincode=560099"))
        .send()
        .await
        .expect("zone check miss")
        .json()
        .await
        .expect("DeliveryZoneCheckResponse");
    assert!(!miss.is_serviceable, "unserviced pincode must be a miss");
    assert!(miss.zone.is_none(), "miss must not return a zone");

    // ---- Owner list, update, and conflict/not-found negatives ----
    let owner_list: Value = srv
        .client
        .get(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner zone list")
        .json()
        .await
        .expect("zone array");
    assert!(
        owner_list
            .as_array()
            .expect("zone array")
            .iter()
            .any(|z| z["id"] == zone.id),
        "owner list must include the zone"
    );

    let update = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/delivery-zones/{}", zone.id)))
        .bearer_auth(token)
        .json(&UpdateDeliveryZoneRequest {
            area_name: Some(format!("Indiranagar-Renamed-{tag}")),
            min_order_paise: Some(25_000),
            delivery_fee_paise: Some(5_000),
            estimated_mins: Some(45),
            is_active: None,
        })
        .send()
        .await
        .expect("update zone");
    assert_eq!(update.status(), StatusCode::OK);
    let updated: DeliveryZoneDto = update.json().await.unwrap();
    assert_eq!(updated.min_order_paise, 25_000);
    assert_eq!(updated.delivery_fee_paise, 5_000);
    assert_eq!(updated.estimated_mins, 45);
    assert_eq!(updated.area_name, format!("Indiranagar-Renamed-{tag}"));

    let duplicate = srv
        .client
        .post(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .json(&zone_request(tag, PINCODE))
        .send()
        .await
        .expect("duplicate zone");
    expect_error(duplicate, StatusCode::CONFLICT, "DELIVERY_ZONE_EXISTS").await;

    let missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/delivery-zones/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateDeliveryZoneRequest {
            area_name: Some("Ghost".to_owned()),
            min_order_paise: None,
            delivery_fee_paise: None,
            estimated_mins: None,
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing zone");
    expect_error(missing, StatusCode::NOT_FOUND, "ZONE_NOT_FOUND").await;

    // Non-negative minimum/fee boundaries are accepted.
    let boundary = srv
        .client
        .post(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .json(&CreateDeliveryZoneRequest {
            pincode: "560002".to_owned(),
            area_name: format!("Free-{tag}"),
            min_order_paise: 0,
            delivery_fee_paise: 0,
            estimated_mins: 1,
            is_active: true,
        })
        .send()
        .await
        .expect("boundary zone");
    assert_eq!(boundary.status(), StatusCode::CREATED);

    // ---- Deactivation hides the zone from serviceability but not the owner list ----
    let deactivate = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/delivery-zones/{}", zone.id)))
        .bearer_auth(token)
        .json(&UpdateDeliveryZoneRequest {
            area_name: None,
            min_order_paise: None,
            delivery_fee_paise: None,
            estimated_mins: None,
            is_active: Some(false),
        })
        .send()
        .await
        .expect("deactivate zone");
    assert_eq!(deactivate.status(), StatusCode::OK);
    let inactive_hit: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/delivery-zones/check?pincode={PINCODE}")))
        .send()
        .await
        .expect("zone check inactive")
        .json()
        .await
        .expect("DeliveryZoneCheckResponse");
    assert!(
        !inactive_hit.is_serviceable,
        "inactive zone must not be serviceable"
    );
    let owner_list: Value = srv
        .client
        .get(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner zone list after deactivate")
        .json()
        .await
        .expect("zone array");
    let still_present = owner_list
        .as_array()
        .unwrap()
        .iter()
        .find(|z| z["id"] == zone.id)
        .expect("inactive zone remains in owner list");
    assert_eq!(still_present["is_active"], false);

    // ---- Owner delete removes the zone ----
    let delete = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/delivery-zones/{}", zone.id)))
        .bearer_auth(token)
        .send()
        .await
        .expect("delete zone");
    assert_eq!(delete.status(), StatusCode::NO_CONTENT);
    let after_delete: DeliveryZoneCheckResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/delivery-zones/check?pincode={PINCODE}")))
        .send()
        .await
        .expect("zone check after delete")
        .json()
        .await
        .expect("DeliveryZoneCheckResponse");
    assert!(!after_delete.is_serviceable);
    let owner_list: Value = srv
        .client
        .get(srv.url("/api/v1/owner/delivery-zones"))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner zone list after delete")
        .json()
        .await
        .expect("zone array");
    assert!(!owner_list
        .as_array()
        .unwrap()
        .iter()
        .any(|z| z["id"] == zone.id));
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_slot01_listing_bookability_owner_crud_and_capacity_guards() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let token = &seed.owner_token;

    // ---- Public listing by type/date with bookability ----
    let slot = create_slot(
        &srv,
        token,
        &slot_request(FUTURE_DATE, FulfillmentType::Delivery, "18:00", "18:30", 3),
    )
    .await;
    let public: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={FUTURE_DATE}")))
        .send()
        .await
        .expect("public slot listing")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    assert_eq!(public.timezone, "Asia/Kolkata");
    let listed = public
        .slots
        .iter()
        .find(|s| s.id == slot.id)
        .expect("slot publicly listed");
    assert!(listed.is_bookable, "fresh slot must be bookable");
    assert!(listed.unavailable_reason.is_none());
    assert_eq!(listed.remaining_capacity, 3);
    assert_eq!(listed.reserved_count, 0);
    assert_eq!(listed.max_capacity, 3);

    // Fulfillment filter mismatch excludes the slot.
    let wrong_type: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=PICKUP&date={FUTURE_DATE}")))
        .send()
        .await
        .expect("public listing wrong type")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    assert!(!wrong_type.slots.iter().any(|s| s.id == slot.id));
    // A different date excludes the slot.
    let wrong_date: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={PAST_DATE}")))
        .send()
        .await
        .expect("public listing wrong date")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    assert!(!wrong_date.slots.iter().any(|s| s.id == slot.id));

    // Owner listing includes it, with optional filters.
    let owner_slots: Vec<ScheduledSlotDto> = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/owner/slots?type=DELIVERY&date={FUTURE_DATE}"
        )))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner slot list")
        .json()
        .await
        .expect("owner slots array");
    assert!(owner_slots.iter().any(|s| s.id == slot.id));

    // Duplicate date/type/start is rejected.
    let duplicate = srv
        .client
        .post(srv.url("/api/v1/owner/slots"))
        .bearer_auth(token)
        .json(&slot_request(
            FUTURE_DATE,
            FulfillmentType::Delivery,
            "18:00",
            "18:30",
            3,
        ))
        .send()
        .await
        .expect("duplicate slot");
    expect_error(duplicate, StatusCode::CONFLICT, "SLOT_ALREADY_EXISTS").await;

    // ---- Deactivated slot: hidden from public, visible to owner with reason ----
    let deactivate = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: None,
            is_active: Some(false),
        })
        .send()
        .await
        .expect("deactivate slot");
    assert_eq!(deactivate.status(), StatusCode::OK);
    let public_inactive: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={FUTURE_DATE}")))
        .send()
        .await
        .expect("public listing after deactivate")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    assert!(!public_inactive.slots.iter().any(|s| s.id == slot.id));
    let owner_slots: Vec<ScheduledSlotDto> = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/owner/slots?type=DELIVERY&date={FUTURE_DATE}"
        )))
        .bearer_auth(token)
        .send()
        .await
        .expect("owner slot list after deactivate")
        .json()
        .await
        .expect("owner slots array");
    let inactive = owner_slots
        .iter()
        .find(|s| s.id == slot.id)
        .expect("inactive slot in owner list");
    assert!(!inactive.is_bookable);
    assert_eq!(
        inactive.unavailable_reason.as_deref(),
        Some("Slot deactivated")
    );
    // Reactivate for the capacity/race scenarios below.
    let reactivate = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: None,
            is_active: Some(true),
        })
        .send()
        .await
        .expect("reactivate slot");
    assert_eq!(reactivate.status(), StatusCode::OK);

    // ---- Past-cutoff slot: bookable=false with cutoff reason ----
    let mut past_cutoff_req =
        slot_request(PAST_DATE, FulfillmentType::Delivery, "18:00", "18:30", 2);
    past_cutoff_req.cutoff_at = Some("2020-01-01T13:00:00.000Z".to_owned());
    past_cutoff_req.cutoff_minutes_before_start = None;
    let past_slot = create_slot(&srv, token, &past_cutoff_req).await;
    let public_past: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={PAST_DATE}")))
        .send()
        .await
        .expect("public listing past slot")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    let past = public_past
        .slots
        .iter()
        .find(|s| s.id == past_slot.id)
        .expect("past slot listed");
    assert!(!past.is_bookable);
    assert_eq!(
        past.unavailable_reason.as_deref(),
        Some("Booking cutoff passed")
    );

    // ---- Two real reservations, then capacity guards ----
    for key in ["cap-a", "cap-b"] {
        let resp = checkout(
            &srv,
            &seed.customer_token,
            &format!("{key}-{tag}"),
            &checkout_body(
                &seed,
                FulfillmentType::Delivery,
                ScheduleType::Scheduled,
                Some(slot.id.clone()),
            ),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::CREATED, "reservation {key}");
    }
    assert_eq!(reserved_count(&srv.pool, &slot.id).await, 2);
    assert_eq!(reservation_rows(&srv.pool, &slot.id).await, 2);

    let below = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: Some(1),
            is_active: None,
        })
        .send()
        .await
        .expect("capacity below reserved");
    expect_error(below, StatusCode::CONFLICT, "SLOT_CAPACITY_BELOW_RESERVED").await;

    let zero = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: Some(0),
            is_active: None,
        })
        .send()
        .await
        .expect("zero capacity");
    expect_error(zero, StatusCode::BAD_REQUEST, "INVALID_SLOT_CAPACITY").await;

    // Lowering capacity to exactly the reserved count is allowed and makes the
    // slot publicly full.
    let exact = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: Some(2),
            is_active: None,
        })
        .send()
        .await
        .expect("capacity equal to reserved");
    assert_eq!(exact.status(), StatusCode::OK);
    let public_full: AvailableSlotsResponse = srv
        .client
        .get(srv.url(&format!("/api/v1/slots?type=DELIVERY&date={FUTURE_DATE}")))
        .send()
        .await
        .expect("public listing full slot")
        .json()
        .await
        .expect("AvailableSlotsResponse");
    let full = public_full
        .slots
        .iter()
        .find(|s| s.id == slot.id)
        .expect("full slot listed");
    assert!(!full.is_bookable);
    assert_eq!(full.unavailable_reason.as_deref(), Some("Slot full"));
    assert_eq!(full.remaining_capacity, 0);
    assert_eq!(full.reserved_count, 2);

    // Unknown slot id on owner update.
    let missing = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", new_uuid_v4())))
        .bearer_auth(token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: Some(5),
            is_active: None,
        })
        .send()
        .await
        .expect("patch missing slot");
    expect_error(missing, StatusCode::NOT_FOUND, "SLOT_NOT_FOUND").await;
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_slot02_scheduled_checkout_validation_matrix() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let delivery_slot = &seed.storefront.delivery_slot;
    let pickup_slot = &seed.storefront.pickup_slot;

    // SCHEDULED without a slot id.
    let missing_id = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-none-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            None,
        ),
    )
    .await;
    expect_error(
        missing_id,
        StatusCode::BAD_REQUEST,
        "SCHEDULED_SLOT_REQUIRED",
    )
    .await;

    // ASAP with a slot id.
    let asap_with_slot = checkout(
        &srv,
        &seed.customer_token,
        &format!("asap-slot-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Asap,
            Some(delivery_slot.id.clone()),
        ),
    )
    .await;
    expect_error(
        asap_with_slot,
        StatusCode::BAD_REQUEST,
        "UNEXPECTED_SCHEDULED_SLOT",
    )
    .await;

    // Unknown slot id.
    let unknown = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-unknown-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(new_uuid_v4().to_string()),
        ),
    )
    .await;
    expect_error(unknown, StatusCode::NOT_FOUND, "SLOT_NOT_FOUND").await;

    // Fulfillment type mismatch: DELIVERY checkout on the PICKUP slot.
    let mismatch = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-mismatch-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(pickup_slot.id.clone()),
        ),
    )
    .await;
    expect_error(
        mismatch,
        StatusCode::UNPROCESSABLE_ENTITY,
        "SLOT_UNAVAILABLE",
    )
    .await;

    // Inactive slot.
    let deactivate = srv
        .client
        .patch(srv.url(&format!("/api/v1/owner/slots/{}", delivery_slot.id)))
        .bearer_auth(&seed.owner_token)
        .json(&UpdateScheduledSlotRequest {
            cutoff_at: None,
            cutoff_minutes_before_start: None,
            max_capacity: None,
            is_active: Some(false),
        })
        .send()
        .await
        .expect("deactivate delivery slot");
    assert_eq!(deactivate.status(), StatusCode::OK);
    let inactive = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-inactive-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(delivery_slot.id.clone()),
        ),
    )
    .await;
    expect_error(
        inactive,
        StatusCode::UNPROCESSABLE_ENTITY,
        "SLOT_UNAVAILABLE",
    )
    .await;

    // Cutoff already passed (explicit past cutoff on a future-dated slot).
    let mut past_req = slot_request(FUTURE_DATE, FulfillmentType::Delivery, "21:00", "21:30", 2);
    past_req.cutoff_at = Some("2020-01-01T13:00:00.000Z".to_owned());
    past_req.cutoff_minutes_before_start = None;
    let past_slot = create_slot(&srv, &seed.owner_token, &past_req).await;
    let cutoff = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-cutoff-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(past_slot.id.clone()),
        ),
    )
    .await;
    expect_error(
        cutoff,
        StatusCode::UNPROCESSABLE_ENTITY,
        "SLOT_CUTOFF_PASSED",
    )
    .await;

    // Full slot: fill its only seat with a real reservation first.
    let cap_one = create_slot(
        &srv,
        &seed.owner_token,
        &slot_request(FUTURE_DATE, FulfillmentType::Delivery, "22:00", "22:30", 1),
    )
    .await;
    let first = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-full-first-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(cap_one.id.clone()),
        ),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let second = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-full-second-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(cap_one.id.clone()),
        ),
    )
    .await;
    expect_error(second, StatusCode::CONFLICT, "SLOT_FULL").await;

    // Valid scheduled COD checkout on a fresh slot still succeeds.
    let valid_slot = create_slot(
        &srv,
        &seed.owner_token,
        &slot_request(FUTURE_DATE, FulfillmentType::Delivery, "23:00", "23:30", 2),
    )
    .await;
    let valid = checkout(
        &srv,
        &seed.customer_token,
        &format!("sched-valid-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(valid_slot.id.clone()),
        ),
    )
    .await;
    assert_eq!(valid.status(), StatusCode::CREATED);
    let order: CheckoutResponse = valid.json().await.expect("CheckoutResponse");
    assert!(!order.idempotent_replay);
    assert_eq!(order.order.status, pizzora_core::OrderStatus::Placed);
    assert_eq!(reserved_count(&srv.pool, &valid_slot.id).await, 1);

    // ASAP without a slot id also succeeds.
    let asap = checkout(
        &srv,
        &seed.customer_token,
        &format!("asap-valid-{tag}"),
        &checkout_body(&seed, FulfillmentType::Delivery, ScheduleType::Asap, None),
    )
    .await;
    assert_eq!(asap.status(), StatusCode::CREATED);
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_slot03_concurrent_final_seat_race() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let client = srv.client.clone();
    let base = srv.base_url.clone();
    let token = seed.customer_token.clone();

    // Three independent final-seat races on distinct capacity-1 slots. The
    // checkout transaction locks the slot row FOR UPDATE, so the outcome is
    // deterministic rather than timing-dependent.
    for (idx, start) in ["18:00", "19:00", "20:00"].into_iter().enumerate() {
        let slot = create_slot(
            &srv,
            &seed.owner_token,
            &slot_request(FUTURE_DATE, FulfillmentType::Delivery, start, "23:59", 1),
        )
        .await;

        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let mut handles = Vec::new();
        for racer in ["a", "b"] {
            let client = client.clone();
            let base = base.clone();
            let token = token.clone();
            let body = checkout_body(
                &seed,
                FulfillmentType::Delivery,
                ScheduleType::Scheduled,
                Some(slot.id.clone()),
            );
            let key = format!("race{idx}-{racer}-{tag}");
            let barrier = barrier.clone();
            handles.push(tokio::spawn(async move {
                barrier.wait().await;
                let resp = client
                    .post(format!("{base}/api/v1/checkout"))
                    .bearer_auth(&token)
                    .header("Idempotency-Key", &key)
                    .json(&body)
                    .send()
                    .await
                    .expect("race checkout");
                (racer, resp.status(), resp)
            }));
        }
        let mut winners = 0;
        let mut conflict: Option<reqwest::Response> = None;
        let mut all_statuses = Vec::new();
        for handle in handles {
            let (_, status, resp) = handle.await.expect("race task");
            all_statuses.push(status);
            match status {
                StatusCode::CREATED => winners += 1,
                StatusCode::CONFLICT => conflict = Some(resp),
                other => panic!("race {idx}: unexpected status {other}"),
            }
        }
        assert_eq!(
            winners, 1,
            "race {idx}: exactly one checkout must win, statuses: {all_statuses:?}"
        );
        expect_error(
            conflict.expect("race loser must be a conflict"),
            StatusCode::CONFLICT,
            "SLOT_FULL",
        )
        .await;

        assert_eq!(
            reserved_count(&srv.pool, &slot.id).await,
            1,
            "race {idx}: reserved_count must be exactly 1"
        );
        assert_eq!(
            reservation_rows(&srv.pool, &slot.id).await,
            1,
            "race {idx}: exactly one reservation row"
        );
        let orders_for_slot: i64 =
            sqlx::query_scalar("SELECT count(*) FROM orders WHERE scheduled_slot_id = $1")
                .bind(Uuid::parse_str(&slot.id).expect("slot uuid"))
                .fetch_one(&srv.pool)
                .await
                .expect("orders for slot");
        assert_eq!(orders_for_slot, 1, "race {idx}: exactly one order");
    }
}

#[tokio::test]
#[ignore = "Requires live disposable PostgreSQL 18.x at DATABASE_URL"]
async fn pg18_m5_slot04_boundary_in_use_delete_guard() {
    let pool = setup_pool().await;
    let srv = TestServer::spawn_default(pool).await;
    let tag = &new_uuid_v4().simple().to_string()[..8];
    let seed = seed_storefront_and_address(&srv, tag).await;
    let slot = &seed.storefront.delivery_slot;

    // Create an in-use slot with a real scheduled checkout. This exercises only
    // the delete guard; the reservation commit/release lifecycle remains
    // pending M5-T07 and is intentionally not asserted here.
    let placed = checkout(
        &srv,
        &seed.customer_token,
        &format!("inuse-{tag}"),
        &checkout_body(
            &seed,
            FulfillmentType::Delivery,
            ScheduleType::Scheduled,
            Some(slot.id.clone()),
        ),
    )
    .await;
    assert_eq!(placed.status(), StatusCode::CREATED);
    assert_eq!(reserved_count(&srv.pool, &slot.id).await, 1);
    assert!(reservation_rows(&srv.pool, &slot.id).await >= 1);

    let in_use = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/slots/{}", slot.id)))
        .bearer_auth(&seed.owner_token)
        .send()
        .await
        .expect("delete in-use slot");
    expect_error(in_use, StatusCode::CONFLICT, "SLOT_IN_USE").await;

    // An unused slot deletes cleanly.
    let unused = create_slot(
        &srv,
        &seed.owner_token,
        &slot_request(FUTURE_DATE, FulfillmentType::Delivery, "17:00", "17:30", 2),
    )
    .await;
    let deleted = srv
        .client
        .delete(srv.url(&format!("/api/v1/owner/slots/{}", unused.id)))
        .bearer_auth(&seed.owner_token)
        .send()
        .await
        .expect("delete unused slot");
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    let owner_slots: Vec<ScheduledSlotDto> = srv
        .client
        .get(srv.url(&format!(
            "/api/v1/owner/slots?type=DELIVERY&date={FUTURE_DATE}"
        )))
        .bearer_auth(&seed.owner_token)
        .send()
        .await
        .expect("owner slot list")
        .json()
        .await
        .expect("owner slots array");
    assert!(!owner_slots.iter().any(|s| s.id == unused.id));
}
