//! M5-T05 hermetic coupon contract tests.
//!
//! These tests consume the M5-T08.1 baseline (`common::m5`) and add the coupon
//! slice that stays provable without PostgreSQL: route/permission/ID
//! traceability for the `M5-CPN` inventory, the owner create-path parameter
//! validations that the baseline did not assert (`INVALID_DISCOUNT_VALUE`,
//! `INVALID_PERCENT_BPS`, `INVALID_MAX_DISCOUNT`, `INVALID_MIN_ORDER`,
//! `INVALID_MAX_USES_PER_USER`), and OpenAPI method-level assertions for the
//! documented subset. `INVALID_COUPON_CODE`, `INVALID_COUPON_WINDOW`, and
//! `INVALID_MAX_USES` were already proven by the T08.1 baseline and are not
//! re-asserted. Live availability/eligibility, owner CRUD success, limits,
//! concurrent redemption, and reservation lifecycle remain gated on the
//! authorized disposable PostgreSQL environment and are not asserted here.

mod common;

use std::collections::BTreeSet;

use common::m5::contract::{AuthContract, Surface, COMMERCE_ROUTES, KNOWN_CONTRACT_GAPS};
use common::m5::fixtures::create_coupon_request;
use common::m5::harness::{audit_context, lazy_pool};
use pizzora_core::{DiscountType, DomainError};
use pizzora_db::{CouponService, DbError};

fn db_validation_code(error: DbError) -> String {
    match error {
        DbError::Validation { code, .. } => code.to_owned(),
        DbError::Domain(DomainError::Validation { code, .. }) => code.to_owned(),
        other => panic!("expected a domain validation error, got {other:?}"),
    }
}

#[test]
fn coupon_route_inventory_matches_the_accepted_m5_surface() {
    let coupons: Vec<_> = COMMERCE_ROUTES
        .iter()
        .filter(|route| route.surface == Surface::Coupons)
        .collect();
    assert_eq!(coupons.len(), 5, "the M5-CPN inventory must stay complete");

    let mut ids = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    for route in &coupons {
        assert!(
            ids.insert(route.id),
            "duplicate coupon scenario ID {}",
            route.id
        );
        assert!(
            pairs.insert((route.method, route.path)),
            "duplicate coupon route {} {}",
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

    // Plan §4.1 coupon inventory: the customer available list plus owner CRUD.
    for expected in [
        ("GET", "/api/v1/coupons/available"),
        ("GET", "/api/v1/owner/coupons"),
        ("POST", "/api/v1/owner/coupons"),
        ("PATCH", "/api/v1/owner/coupons/{id}"),
        ("DELETE", "/api/v1/owner/coupons/{id}"),
    ] {
        assert!(
            pairs.contains(&expected),
            "M5-CPN inventory is missing {expected:?}"
        );
    }

    for route in &coupons {
        match route.auth {
            AuthContract::Permission("cart:manage") => {
                assert_eq!(
                    route.id, "M5-CPN-001",
                    "only the available list uses cart:manage"
                );
            }
            AuthContract::Permission("owner:coupons_manage") => {}
            AuthContract::Public | AuthContract::Permission(_) => {
                panic!("{} has an unexpected coupon permission", route.id)
            }
        }
    }
}

#[tokio::test]
async fn coupon_creation_parameter_validation_is_hermetic() {
    let service = CouponService::new(lazy_pool());
    let audit = audit_context();

    let mut zero_discount = create_coupon_request();
    zero_discount.discount_value = 0;
    let error = service
        .create_coupon(&zero_discount, &audit)
        .await
        .expect_err("zero discount_value must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_DISCOUNT_VALUE");

    let mut excessive_bps = create_coupon_request();
    excessive_bps.discount_type = DiscountType::PercentBps;
    excessive_bps.discount_value = 10_001;
    let error = service
        .create_coupon(&excessive_bps, &audit)
        .await
        .expect_err("PERCENT_BPS discount above 10000 must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_PERCENT_BPS");

    let mut non_positive_cap = create_coupon_request();
    non_positive_cap.max_discount_paise = Some(0);
    let error = service
        .create_coupon(&non_positive_cap, &audit)
        .await
        .expect_err("non-positive max_discount_paise must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_MAX_DISCOUNT");

    let mut negative_min_order = create_coupon_request();
    negative_min_order.min_order_paise = -1;
    let error = service
        .create_coupon(&negative_min_order, &audit)
        .await
        .expect_err("negative min_order_paise must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_MIN_ORDER");

    let mut zero_per_user = create_coupon_request();
    zero_per_user.max_uses_per_user = 0;
    let error = service
        .create_coupon(&zero_per_user, &audit)
        .await
        .expect_err("zero max_uses_per_user must fail before DB");
    assert_eq!(db_validation_code(error), "INVALID_MAX_USES_PER_USER");
}

#[test]
fn openapi_coupon_methods_match_the_documented_subset() {
    let document = pizzora_api::openapi::build_openapi_document("https://api.example.invalid");
    let paths = document["paths"].as_object().expect("OpenAPI paths");

    // Documented coupon operations today.
    for (path, method) in [
        ("/api/v1/coupons/available", "get"),
        ("/api/v1/owner/coupons", "get"),
        ("/api/v1/owner/coupons", "post"),
    ] {
        assert!(
            paths[path]
                .as_object()
                .unwrap_or_else(|| panic!("missing OpenAPI path {path}"))
                .contains_key(method),
            "OpenAPI {path} must document {method}"
        );
    }

    // Owner-approved T08.2 expansion: the coupon item route is now documented
    // with update and delete methods. The former absence assertion is only a
    // historical baseline; the positive collection checks above are unchanged.
    let gap_registered = KNOWN_CONTRACT_GAPS
        .iter()
        .any(|gap| gap.id == "OPENAPI-ITEM-ROUTES");
    assert!(gap_registered, "OPENAPI-ITEM-ROUTES must stay registered");
    for method in ["patch", "delete"] {
        assert!(
            paths["/api/v1/owner/coupons/{id}"]
                .as_object()
                .expect("coupon item path in OpenAPI")
                .contains_key(method),
            "OpenAPI /api/v1/owner/coupons/{{id}} must document {method}"
        );
    }
}
