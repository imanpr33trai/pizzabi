//! M5-T06 hermetic delivery zone and scheduled slot contract tests.
//!
//! These tests consume the M5-T08.1 baseline (`common::m5`) and add the
//! delivery slice that stays provable without PostgreSQL: route/permission/ID
//! traceability for the `M5-ZONE`/`M5-SLOT` inventory, the zone and slot
//! create-path validations that were not asserted by the baseline
//! (`INVALID_AREA_NAME`, `INVALID_MIN_ORDER`, `INVALID_TIME`,
//! `INVALID_CUTOFF_MINUTES`), and OpenAPI method-level assertions for the
//! documented subset. Live serviceability, CRUD success, cutoff/capacity
//! boundaries, concurrency, and reservation lifecycle remain gated on the
//! authorized disposable PostgreSQL environment and are not asserted here.

mod common;

use std::collections::BTreeSet;

use common::m5::contract::{AuthContract, Surface, COMMERCE_ROUTES, KNOWN_CONTRACT_GAPS};
use common::m5::fixtures::{create_delivery_zone_request, create_scheduled_slot_request};
use common::m5::harness::lazy_pool;
use pizzora_api::services::slots::ScheduledSlotService;
use pizzora_api::services::zones::DeliveryZoneService;

fn api_error_code(error: pizzora_api::error::ApiError) -> String {
    error.code
}

#[test]
fn delivery_route_inventory_matches_the_accepted_m5_surface() {
    let delivery: Vec<_> = COMMERCE_ROUTES
        .iter()
        .filter(|route| route.surface == Surface::Delivery)
        .collect();
    assert_eq!(
        delivery.len(),
        10,
        "the M5-ZONE/M5-SLOT inventory must stay complete"
    );

    let mut ids = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    for route in &delivery {
        assert!(
            ids.insert(route.id),
            "duplicate delivery scenario ID {}",
            route.id
        );
        assert!(
            pairs.insert((route.method, route.path)),
            "duplicate delivery route {} {}",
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

    // Plan §4.1 delivery inventory: public zone check and slot listing plus
    // owner zone/slot CRUD under owner:zones_slots_manage.
    for expected in [
        ("GET", "/api/v1/delivery-zones/check"),
        ("GET", "/api/v1/slots"),
        ("GET", "/api/v1/owner/delivery-zones"),
        ("POST", "/api/v1/owner/delivery-zones"),
        ("PATCH", "/api/v1/owner/delivery-zones/{id}"),
        ("DELETE", "/api/v1/owner/delivery-zones/{id}"),
        ("GET", "/api/v1/owner/slots"),
        ("POST", "/api/v1/owner/slots"),
        ("PATCH", "/api/v1/owner/slots/{id}"),
        ("DELETE", "/api/v1/owner/slots/{id}"),
    ] {
        assert!(
            pairs.contains(&expected),
            "M5-ZONE/M5-SLOT inventory is missing {expected:?}"
        );
    }

    let public_paths: Vec<_> = delivery
        .iter()
        .filter(|route| matches!(route.auth, AuthContract::Public))
        .map(|route| route.path)
        .collect();
    assert_eq!(
        public_paths,
        vec!["/api/v1/delivery-zones/check", "/api/v1/slots"],
        "only the public zone check and slot listing are unauthenticated"
    );
    for route in &delivery {
        match route.auth {
            AuthContract::Public => {}
            AuthContract::Permission("owner:zones_slots_manage") => {}
            other => panic!(
                "{} must use owner:zones_slots_manage, got {other:?}",
                route.id
            ),
        }
    }
}

#[tokio::test]
async fn zone_creation_area_and_minimum_validation_is_hermetic() {
    let service = DeliveryZoneService::new(lazy_pool());

    let mut blank_area = create_delivery_zone_request();
    blank_area.area_name = "   ".to_owned();
    let error = service
        .create_zone(&blank_area, &common::m5::harness::audit_context())
        .await
        .expect_err("blank area name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_AREA_NAME");

    let mut long_area = create_delivery_zone_request();
    long_area.area_name = "x".repeat(101);
    let error = service
        .create_zone(&long_area, &common::m5::harness::audit_context())
        .await
        .expect_err("101-character area name must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_AREA_NAME");

    let mut negative_min_order = create_delivery_zone_request();
    negative_min_order.min_order_paise = -1;
    let error = service
        .create_zone(&negative_min_order, &common::m5::harness::audit_context())
        .await
        .expect_err("negative min_order_paise must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_MIN_ORDER");
}

#[tokio::test]
async fn slot_creation_time_and_cutoff_minutes_validation_is_hermetic() {
    let service = ScheduledSlotService::new(lazy_pool());
    let audit = common::m5::harness::audit_context();

    let mut bad_start_time = create_scheduled_slot_request();
    bad_start_time.start_time_ist = "25:00".to_owned();
    let error = service
        .create_slot(&bad_start_time, &audit)
        .await
        .expect_err("malformed start_time_ist must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_TIME");

    let mut bad_end_time = create_scheduled_slot_request();
    bad_end_time.end_time_ist = "not-a-time".to_owned();
    let error = service
        .create_slot(&bad_end_time, &audit)
        .await
        .expect_err("malformed end_time_ist must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_TIME");

    // cutoff_at takes precedence, so the negative-minutes path requires it to
    // be absent.
    let mut negative_cutoff_minutes = create_scheduled_slot_request();
    negative_cutoff_minutes.cutoff_at = None;
    negative_cutoff_minutes.cutoff_minutes_before_start = Some(-5);
    let error = service
        .create_slot(&negative_cutoff_minutes, &audit)
        .await
        .expect_err("negative cutoff_minutes_before_start must fail before DB");
    assert_eq!(api_error_code(error), "INVALID_CUTOFF_MINUTES");
}

#[test]
fn openapi_zone_and_slot_methods_match_the_documented_subset() {
    let document = pizzora_api::openapi::build_openapi_document("https://api.example.invalid");
    let paths = document["paths"].as_object().expect("OpenAPI paths");

    // Documented delivery operations today.
    for (path, method) in [
        ("/api/v1/delivery-zones/check", "get"),
        ("/api/v1/slots", "get"),
        ("/api/v1/owner/delivery-zones", "get"),
        ("/api/v1/owner/delivery-zones", "post"),
        ("/api/v1/owner/slots", "get"),
        ("/api/v1/owner/slots", "post"),
    ] {
        assert!(
            paths[path]
                .as_object()
                .unwrap_or_else(|| panic!("missing OpenAPI path {path}"))
                .contains_key(method),
            "OpenAPI {path} must document {method}"
        );
    }

    // Owner-approved T08.2 expansion: item-level delivery-zone and slot routes
    // are now documented. The former absence assertion is only a historical
    // baseline; each update/delete method must be present.
    let gap_registered = KNOWN_CONTRACT_GAPS
        .iter()
        .any(|gap| gap.id == "OPENAPI-ITEM-ROUTES");
    assert!(gap_registered, "OPENAPI-ITEM-ROUTES must stay registered");
    for (path, methods) in [
        (
            "/api/v1/owner/delivery-zones/{id}",
            &["patch", "delete"][..],
        ),
        ("/api/v1/owner/slots/{id}", &["patch", "delete"][..]),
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
