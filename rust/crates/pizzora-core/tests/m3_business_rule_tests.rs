//! M3 business-rule verification (hermetic): checkout/delivery arithmetic, coupon
//! eligibility rules, order/KDS/payment forbidden paths, and the canonical cart parse
//! normalization that defines configuration identity.

use pizzora_core::{
    CartItemInput, CartSyncAction, CartSyncPlanRequest, CartSyncPlanner, CartSyncTrigger,
    CartValidation, CouponCalculationSpec, CouponEvaluator, CouponRuleInput, DiscountType,
    FulfillmentType, Money, OrderStateMachine, OrderStatus, PaymentStateMachine, PricedLineInput,
    PricingEngine, SessionIdentity,
};

// ---------------------------------------------------------------------------
// M3-T07 — delivery / checkout calculations
// ---------------------------------------------------------------------------

#[test]
fn checkout_quote_applies_tax_to_net_of_discount_taxable_amount() {
    // 2 identical taxable lines, 10% flat coupon, 5% GST (500 bps), ₹40 delivery.
    let lines = [
        PricedLineInput {
            unit_price_paise: 29_900,
            quantity: 2,
            is_taxable: true,
        },
        PricedLineInput {
            unit_price_paise: 10_000,
            quantity: 1,
            is_taxable: true,
        },
    ];
    let coupon = CouponCalculationSpec {
        discount_type: DiscountType::FlatPaise,
        discount_value: 5_000,
        max_discount_paise: None,
        min_order_paise: 0,
        is_active: true,
    };
    let quote = PricingEngine::calculate_quote(&lines, 500, 4_000, Some(&coupon)).unwrap();

    assert_eq!(quote.subtotal_paise, 69_800);
    assert_eq!(quote.discount_paise, 5_000);
    assert_eq!(quote.taxable_amount_paise, 64_800);
    // 5% of 64800 = 3240 exactly.
    assert_eq!(quote.tax_paise, 3_240);
    assert_eq!(quote.cgst_paise, 1_620);
    assert_eq!(quote.sgst_paise, 1_620);
    assert_eq!(quote.total_paise, 64_800 + 4_000 + 3_240);
}

#[test]
fn checkout_quote_odd_tax_splits_with_cgst_floor() {
    // 500 bps of 1001 paise = 50.05 -> HALF_UP 50; cgst = 25, sgst = 25.
    let lines = [PricedLineInput {
        unit_price_paise: 1_001,
        quantity: 1,
        is_taxable: true,
    }];
    let quote = PricingEngine::calculate_quote(&lines, 500, 0, None).unwrap();
    assert_eq!(quote.tax_paise, 50);
    assert_eq!(quote.cgst_paise, 25);
    assert_eq!(quote.sgst_paise, 25);

    // 3 paise tax: cgst floor 1, sgst 2 — the split always re-adds to the tax.
    let lines = [PricedLineInput {
        unit_price_paise: 61,
        quantity: 1,
        is_taxable: true,
    }];
    let quote = PricingEngine::calculate_quote(&lines, 500, 0, None).unwrap();
    assert_eq!(quote.tax_paise, 3);
    assert_eq!(quote.cgst_paise + quote.sgst_paise, quote.tax_paise);
    assert_eq!(quote.cgst_paise, 1);
}

#[test]
fn checkout_quote_proportionally_allocates_discount_to_taxable_lines() {
    // Taxable 10000, non-taxable 10000, subtotal 20000, 25% percent coupon (2500 bps)
    // -> discount 5000. Taxable share = 5000 * 10000 / 20000 = 2500 -> taxable amount 7500.
    let lines = [
        PricedLineInput {
            unit_price_paise: 10_000,
            quantity: 1,
            is_taxable: true,
        },
        PricedLineInput {
            unit_price_paise: 10_000,
            quantity: 1,
            is_taxable: false,
        },
    ];
    let coupon = CouponCalculationSpec {
        discount_type: DiscountType::PercentBps,
        discount_value: 2_500,
        max_discount_paise: None,
        min_order_paise: 0,
        is_active: true,
    };
    let quote = PricingEngine::calculate_quote(&lines, 1_800, 0, Some(&coupon)).unwrap();
    assert_eq!(quote.subtotal_paise, 20_000);
    assert_eq!(quote.discount_paise, 5_000);
    assert_eq!(quote.taxable_amount_paise, 7_500);
    // 18% of 7500 = 1350 exactly.
    assert_eq!(quote.tax_paise, 1_350);
}

#[test]
fn checkout_quote_max_discount_cap_and_min_order_boundaries() {
    // Percent coupon capped: 20% of 50000 = 10000 -> capped at 8000.
    let coupon = CouponCalculationSpec {
        discount_type: DiscountType::PercentBps,
        discount_value: 2_000,
        max_discount_paise: Some(8_000),
        min_order_paise: 40_000,
        is_active: true,
    };
    // Boundary: subtotal exactly at min order qualifies.
    let discount = PricingEngine::calculate_discount_paise(40_000, Some(&coupon)).unwrap();
    assert_eq!(discount, 8_000);
    // One paise below min order yields no discount (eligibility gate, not error).
    let discount = PricingEngine::calculate_discount_paise(39_999, Some(&coupon)).unwrap();
    assert_eq!(discount, 0);
    // Discount never exceeds the subtotal.
    let coupon = CouponCalculationSpec {
        discount_type: DiscountType::FlatPaise,
        discount_value: 99_999,
        max_discount_paise: None,
        min_order_paise: 0,
        is_active: true,
    };
    let discount = PricingEngine::calculate_discount_paise(1_000, Some(&coupon)).unwrap();
    assert_eq!(discount, 1_000);
}

#[test]
fn gst_and_delivery_fee_boundaries_are_rejected_before_any_pricing() {
    let lines = [PricedLineInput {
        unit_price_paise: 1_000,
        quantity: 1,
        is_taxable: true,
    }];
    assert!(PricingEngine::calculate_quote(&lines, 2_801, 0, None).is_err());
    assert!(PricingEngine::calculate_quote(&lines, -1, 0, None).is_err());
    assert!(PricingEngine::calculate_quote(&lines, 2_800, 0, None).is_ok());
    assert!(PricingEngine::calculate_quote(&lines, 0, 0, None).is_ok());
    assert!(PricingEngine::calculate_quote(&lines, 500, -1, None).is_err());
}

// ---------------------------------------------------------------------------
// M3-T06 — coupon eligibility rules
// ---------------------------------------------------------------------------

fn coupon_rule() -> CouponRuleInput {
    CouponRuleInput {
        code: "SAVE20".to_owned(),
        discount_type: DiscountType::PercentBps,
        discount_value: 2_000,
        max_discount_paise: Some(5_000),
        min_order_paise: 10_000,
        max_uses: Some(100),
        max_uses_per_user: 2,
        usage_count: 10,
        active_global_reservations: 5,
        user_used_count: 1,
        starts_at_epoch_ms: 1_000,
        ends_at_epoch_ms: 2_000,
        is_active: true,
    }
}

#[test]
fn coupon_eligibility_error_codes_match_backend_contract() {
    let now = 1_500;

    // Percent discount of a qualifying subtotal uses HALF_UP bps math.
    let discount =
        CouponEvaluator::evaluate_eligibility(&coupon_rule(), 12_345, now, false).unwrap();
    assert_eq!(discount, 2_469); // 12345 * 2000 = 24.69M; +5000 -> 2469.0 exact

    // Inactive
    let mut rule = coupon_rule();
    rule.is_active = false;
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, now, false).unwrap_err();
    assert!(err.to_string().contains("COUPON_INACTIVE"));

    // Not started / expired boundaries: now == starts_at is eligible, now == ends_at is not.
    let rule = coupon_rule();
    CouponEvaluator::evaluate_eligibility(&rule, 50_000, 1_000, false).unwrap();
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, 2_000, false).unwrap_err();
    assert!(err.to_string().contains("COUPON_EXPIRED"));
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, 999, false).unwrap_err();
    assert!(err.to_string().contains("COUPON_NOT_STARTED"));

    // Min order compares the PRE-discount subtotal.
    let err = CouponEvaluator::evaluate_eligibility(&rule, 9_999, now, false).unwrap_err();
    assert!(err.to_string().contains("COUPON_MIN_ORDER_NOT_MET"));

    // Global usage limit: usage_count + active_global_reservations >= max_uses.
    let mut rule = coupon_rule();
    rule.max_uses = Some(15);
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, now, false).unwrap_err();
    assert!(err.to_string().contains("COUPON_USAGE_LIMIT_REACHED"));
    // The reservation-aware limit can surface as a CONFLICT on the redemption path.
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, now, true).unwrap_err();
    assert!(err.to_string().contains("COUPON_USAGE_LIMIT_REACHED"));

    // Per-user limit.
    let mut rule = coupon_rule();
    rule.user_used_count = 2;
    let err = CouponEvaluator::evaluate_eligibility(&rule, 50_000, now, true).unwrap_err();
    assert!(err.to_string().contains("COUPON_USER_LIMIT_REACHED"));
}

#[test]
fn coupon_listing_reports_remaining_counters_and_reasons() {
    // Exhausted global limit.
    let mut rule = coupon_rule();
    rule.usage_count = 95;
    rule.active_global_reservations = 5;
    let listing = CouponEvaluator::evaluate_listing(&rule, Some(50_000)).unwrap();
    assert!(!listing.is_eligible);
    assert_eq!(listing.remaining_global_uses, Some(0));
    assert_eq!(
        listing.ineligible_reason.as_deref(),
        Some("Coupon redemption limit reached.")
    );
    assert_eq!(listing.estimated_discount_paise, 0);

    // Exhausted per-user limit.
    let mut rule = coupon_rule();
    rule.user_used_count = 2;
    let listing = CouponEvaluator::evaluate_listing(&rule, Some(50_000)).unwrap();
    assert!(!listing.is_eligible);
    assert_eq!(listing.remaining_user_uses, 0);
    assert_eq!(
        listing.ineligible_reason.as_deref(),
        Some("Per-user usage limit reached.")
    );

    // Below min order: remaining counters are healthy, reason quotes the shortfall.
    let rule = coupon_rule();
    let listing = CouponEvaluator::evaluate_listing(&rule, Some(8_000)).unwrap();
    assert!(!listing.is_eligible);
    assert_eq!(listing.remaining_global_uses, Some(85));
    assert_eq!(listing.remaining_user_uses, 1);
    assert_eq!(
        listing.ineligible_reason.as_deref(),
        Some("Add ₹20.00 more (min order ₹100.00).")
    );
    assert_eq!(listing.estimated_discount_paise, 0);

    // Eligible: estimated discount applies the cap and half-up percent math.
    let listing = CouponEvaluator::evaluate_listing(&rule, Some(30_000)).unwrap();
    assert!(listing.is_eligible);
    assert!(listing.ineligible_reason.is_none());
    assert_eq!(listing.estimated_discount_paise, 5_000); // 20% of 30000 = 6000 -> cap 5000
}

// ---------------------------------------------------------------------------
// M3-T08 — order / KDS / payment forbidden paths
// ---------------------------------------------------------------------------

#[test]
fn kds_next_status_forbidden_paths_and_fulfillment_branching() {
    let delivery = FulfillmentType::Delivery;
    let pickup = FulfillmentType::Pickup;

    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::Placed, delivery),
        Some(OrderStatus::Accepted)
    );
    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::Accepted, pickup),
        Some(OrderStatus::Preparing)
    );
    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::Preparing, delivery),
        Some(OrderStatus::Ready)
    );
    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::Ready, delivery),
        Some(OrderStatus::OutForDelivery)
    );
    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::Ready, pickup),
        Some(OrderStatus::Completed)
    );
    assert_eq!(
        OrderStateMachine::next_kds_status(OrderStatus::OutForDelivery, pickup),
        Some(OrderStatus::Completed)
    );

    // Forbidden: terminal and pre-placement states have no KDS progression.
    for status in [
        OrderStatus::PendingPayment,
        OrderStatus::Completed,
        OrderStatus::Cancelled,
        OrderStatus::Expired,
    ] {
        assert_eq!(
            OrderStateMachine::next_kds_status(status, delivery),
            None,
            "{status:?} must not progress"
        );
    }
}

#[test]
fn payment_status_forbidden_paths_match_backend() {
    use pizzora_core::PaymentStatus;

    // Captured orders may only move to refund.
    for to in [
        PaymentStatus::Unpaid,
        PaymentStatus::CodPending,
        PaymentStatus::Captured,
        PaymentStatus::Expired,
        PaymentStatus::Cancelled,
    ] {
        assert!(!PaymentStateMachine::can_transition_payment(
            PaymentStatus::Captured,
            to
        ));
    }
    assert!(PaymentStateMachine::can_transition_payment(
        PaymentStatus::Captured,
        PaymentStatus::RefundPending
    ));

    // COD collected is terminal; refund chain is forward-only to Refunded.
    for to in [
        PaymentStatus::Captured,
        PaymentStatus::RefundPending,
        PaymentStatus::Refunded,
    ] {
        assert!(!PaymentStateMachine::can_transition_payment(
            PaymentStatus::CodCollected,
            to
        ));
    }
    assert!(!PaymentStateMachine::can_transition_payment(
        PaymentStatus::Refunded,
        PaymentStatus::RefundPending
    ));
    // COD paths never capture electronically.
    assert!(!PaymentStateMachine::can_transition_payment(
        PaymentStatus::CodPending,
        PaymentStatus::Captured
    ));
    // Unpaid never lands on refund states without capture.
    assert!(!PaymentStateMachine::can_transition_payment(
        PaymentStatus::Unpaid,
        PaymentStatus::RefundPending
    ));
}

// ---------------------------------------------------------------------------
// M3-T03 — configuration identity (parse normalization + merge + cart sync)
// ---------------------------------------------------------------------------

#[test]
fn modifier_id_arrays_are_deduplicated_and_sorted_at_parse() {
    let item = CartItemInput {
        id: None,
        product_id: "00000000-0000-0000-0000-000000000001".to_owned(),
        variant_id: "00000000-0000-0000-0000-000000000002".to_owned(),
        crust_id: "00000000-0000-0000-0000-000000000003".to_owned(),
        topping_ids: vec![
            "00000000-0000-0000-0000-000000000005".to_owned(),
            "00000000-0000-0000-0000-000000000004".to_owned(),
            "00000000-0000-0000-0000-000000000004".to_owned(),
        ],
        quantity: 1,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: vec![
            "00000000-0000-0000-0000-000000000009".to_owned(),
            "00000000-0000-0000-0000-000000000008".to_owned(),
            "00000000-0000-0000-0000-000000000008".to_owned(),
        ],
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: vec![
            "00000000-0000-0000-0000-000000000007".to_owned(),
            "00000000-0000-0000-0000-000000000006".to_owned(),
        ],
        half_and_half_right_topping_ids: vec![
            "00000000-0000-0000-0000-000000000011".to_owned(),
            "00000000-0000-0000-0000-000000000010".to_owned(),
        ],
    };

    let parsed = CartValidation::validate_and_parse_inputs(&[item]).unwrap();
    let parsed = &parsed[0];
    assert_eq!(
        parsed.topping_ids,
        vec![
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000004").unwrap(),
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000005").unwrap(),
        ]
    );
    assert_eq!(
        parsed.standard_topping_ids,
        vec![
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000008").unwrap(),
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000009").unwrap(),
        ]
    );
    assert_eq!(
        parsed.half_and_half_left_topping_ids,
        vec![
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000006").unwrap(),
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000007").unwrap(),
        ]
    );
    assert_eq!(
        parsed.half_and_half_right_topping_ids,
        vec![
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000010").unwrap(),
            uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000011").unwrap(),
        ]
    );
}

#[test]
fn merged_configurations_are_order_insensitive_and_quantity_capped() {
    let make = |left: Vec<&str>, right: Vec<&str>, qty: i32| CartItemInput {
        id: None,
        product_id: "00000000-0000-0000-0000-000000000001".to_owned(),
        variant_id: "00000000-0000-0000-0000-000000000002".to_owned(),
        crust_id: "00000000-0000-0000-0000-000000000003".to_owned(),
        topping_ids: vec![],
        quantity: qty,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: vec![],
        half_and_half_config_id: Some("00000000-0000-0000-0000-0000000000cc".to_owned()),
        half_and_half_left_topping_ids: left.into_iter().map(String::from).collect(),
        half_and_half_right_topping_ids: right.into_iter().map(String::from).collect(),
    };
    let a = "00000000-0000-0000-0000-00000000000a";
    let b = "00000000-0000-0000-0000-00000000000b";

    // Same halves in reversed order parse to the same configuration identity.
    let parsed = CartValidation::validate_and_parse_inputs(&[
        make(vec![a, b], vec![], 24),
        make(vec![b, a], vec![], 24),
    ])
    .unwrap();
    let merged = CartValidation::merge_duplicate_configurations(parsed);
    assert_eq!(merged.len(), 1, "reversed half arrays must merge");
    assert_eq!(merged[0].quantity, 25); // capped at MAX_ITEM_QUANTITY

    // Distinct halves stay distinct lines.
    let parsed = CartValidation::validate_and_parse_inputs(&[
        make(vec![a], vec![b], 1),
        make(vec![b], vec![a], 1),
    ])
    .unwrap();
    let merged = CartValidation::merge_duplicate_configurations(parsed);
    assert_eq!(merged.len(), 2);
}

#[test]
fn cart_sync_planner_preserves_session_authority_rules() {
    let captured = SessionIdentity {
        epoch: 7,
        user_id: "u1".to_owned(),
    };

    // Stale session always discards, regardless of trigger or content.
    let plan = CartSyncPlanner::plan(&CartSyncPlanRequest {
        active_session: Some(SessionIdentity {
            epoch: 8,
            user_id: "u1".to_owned(),
        }),
        captured_session: captured.clone(),
        trigger: CartSyncTrigger::ExplicitMutation,
        local_item_count: 3,
        persist_to_server: true,
        allow_empty_replace: false,
    });
    assert_eq!(plan, CartSyncAction::DiscardStaleSession);

    // Passive bootstrap never uploads local rows.
    let plan = CartSyncPlanner::plan(&CartSyncPlanRequest {
        active_session: Some(captured.clone()),
        captured_session: captured.clone(),
        trigger: CartSyncTrigger::PassiveBootstrap,
        local_item_count: 3,
        persist_to_server: true,
        allow_empty_replace: false,
    });
    assert_eq!(plan, CartSyncAction::FetchServerCart);

    // Empty local + explicit clear + persist -> replace with empty; validate-only otherwise.
    let plan = CartSyncPlanner::plan(&CartSyncPlanRequest {
        active_session: Some(captured.clone()),
        captured_session: captured.clone(),
        trigger: CartSyncTrigger::ExplicitClearOrRemove,
        local_item_count: 0,
        persist_to_server: true,
        allow_empty_replace: true,
    });
    assert_eq!(plan, CartSyncAction::ReplaceServerCartEmpty);

    let plan = CartSyncPlanner::plan(&CartSyncPlanRequest {
        active_session: Some(captured.clone()),
        captured_session: captured.clone(),
        trigger: CartSyncTrigger::PeriodicValidate,
        local_item_count: 0,
        persist_to_server: true,
        allow_empty_replace: true,
    });
    assert_eq!(plan, CartSyncAction::FetchServerCart);

    // Non-empty local, persist -> PUT with 422 validate fallback; validate-only otherwise.
    let plan = CartSyncPlanner::plan(&CartSyncPlanRequest {
        active_session: Some(captured),
        captured_session: SessionIdentity {
            epoch: 7,
            user_id: "u1".to_owned(),
        },
        trigger: CartSyncTrigger::ExplicitMutation,
        local_item_count: 2,
        persist_to_server: true,
        allow_empty_replace: false,
    });
    assert_eq!(plan, CartSyncAction::ReplaceServerCartWithValidateFallback);
    assert_eq!(
        CartSyncPlanner::fallback_action_on_replace_http_error(422),
        Some(CartSyncAction::ValidateCartOnly)
    );
    assert_eq!(
        CartSyncPlanner::fallback_action_on_replace_http_error(500),
        None
    );

    let _ = Money::format_inr(0); // keep import honest if assertions evolve
}
