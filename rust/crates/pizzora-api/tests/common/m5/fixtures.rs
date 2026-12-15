//! Deterministic DTO fixtures for the M5 commerce contract tests.
//!
//! UUIDs, timestamps, money values, pincode, coupon code, and idempotency key
//! are explicit constants. No fixture reads production data, the network, or
//! the wall clock. Response fixtures describe the current Rust wire contract;
//! they do not approve the open UD-10/UD-11 policies or the recorded B-20 gaps.

use pizzora_api::dto::{
    AvailableSlotsResponse, CartCheeseViewDto, CartHalfAndHalfViewDto, CartItemInputDto,
    CartItemViewDto, CartResponseDto, CartSauceViewDto, CartStandardToppingViewDto,
    CartToppingViewDto, CategoryDto, CheckoutRequest, CheckoutResponse, CheeseOptionDto,
    CreateCategoryRequest, CreateCrustRequest, CreateDeliveryZoneRequest, CreateProductRequest,
    CreateScheduledSlotRequest, CreateToppingRequest, CreateVariantRequest, CrustOptionDto,
    DeliveryZoneCheckResponse, DeliveryZoneDto, DeliveryZoneQuoteDto, HalfAndHalfConfigDto,
    PriceBreakdownDto, PricingQuoteRequest, PricingQuoteResponse, ProductDto, ProductImageDto,
    ProductVariantDto, PublicMenuResponse, QuoteIdentityDto, ReplaceCartRequest, SauceOptionDto,
    ScheduledSlotDto, StandardToppingDto, ToppingDto, ValidateCartRequest,
};
use pizzora_core::{
    DiscountType, FulfillmentType, OrderStatus, PaymentMethod, PaymentStatus, ScheduleType,
    SizeCode,
};
use pizzora_db::{
    AppliedCouponSummaryDto, AvailableCouponsResponse, CreateCouponRequest, CustomerCouponDto,
    DeliveryAddressSnapshotDto, OrderDetailDto, OrderItemDto, PaymentSummaryDto,
};
use serde_json::Map;

pub const CATEGORY_ID: &str = "00000000-0000-7000-8500-000000000001";
pub const PRODUCT_ID: &str = "00000000-0000-7000-8500-000000000002";
pub const VARIANT_ID: &str = "00000000-0000-7000-8500-000000000003";
pub const CRUST_ID: &str = "00000000-0000-7000-8500-000000000004";
pub const TOPPING_ID: &str = "00000000-0000-7000-8500-000000000005";
pub const CHEESE_ID: &str = "00000000-0000-7000-8500-000000000006";
pub const SAUCE_ID: &str = "00000000-0000-7000-8500-000000000007";
pub const STANDARD_TOPPING_ID: &str = "00000000-0000-7000-8500-000000000008";
pub const HALF_CONFIG_ID: &str = "00000000-0000-7000-8500-000000000009";
pub const CART_ID: &str = "00000000-0000-7000-8500-000000000010";
pub const CART_ITEM_ID: &str = "00000000-0000-7000-8500-000000000011";
pub const CUSTOMER_ID: &str = "00000000-0000-7000-8500-000000000012";
pub const ADDRESS_ID: &str = "00000000-0000-7000-8500-000000000013";
pub const ZONE_ID: &str = "00000000-0000-7000-8500-000000000014";
pub const SLOT_ID: &str = "00000000-0000-7000-8500-000000000015";
pub const COUPON_ID: &str = "00000000-0000-7000-8500-000000000016";
pub const ORDER_ID: &str = "00000000-0000-7000-8500-000000000017";
pub const ORDER_ITEM_ID: &str = "00000000-0000-7000-8500-000000000018";
pub const PAYMENT_ID: &str = "00000000-0000-7000-8500-000000000019";
pub const IMAGE_ID: &str = "00000000-0000-7000-8500-000000000020";
pub const RIGHT_TOPPING_ID: &str = "00000000-0000-7000-8500-000000000021";

pub const PINCODE: &str = "560001";
pub const COUPON_CODE: &str = "M5-FLAT-100";
pub const IDEMPOTENCY_KEY: &str = "m5-t08-1-checkout-0001";
pub const FIXED_TIMESTAMP: &str = "2026-01-02T03:04:05.000Z";
pub const FIXED_SLOT_DATE: &str = "2099-01-01";
pub const FIXED_CUTOFF: &str = "2099-01-01T13:00:00.000Z";

fn id(value: &str) -> String {
    value.to_owned()
}

pub fn create_category_request() -> CreateCategoryRequest {
    CreateCategoryRequest {
        name: "M5 Contract Category".to_owned(),
        sort_order: 1,
        is_active: true,
    }
}

pub fn category_dto() -> CategoryDto {
    CategoryDto {
        id: id(CATEGORY_ID),
        name: "M5 Contract Category".to_owned(),
        sort_order: 1,
        is_active: true,
        created_at: id(FIXED_TIMESTAMP),
    }
}

pub fn create_variant_request() -> CreateVariantRequest {
    CreateVariantRequest {
        size_code: SizeCode::Medium,
        price_paise: 30_000,
        is_active: true,
    }
}

pub fn create_product_request() -> CreateProductRequest {
    CreateProductRequest {
        category_id: id(CATEGORY_ID),
        name: "M5 Contract Margherita".to_owned(),
        description: "Deterministic contract fixture".to_owned(),
        is_veg: true,
        is_active: true,
        is_taxable: true,
        variants: vec![create_variant_request()],
    }
}

pub fn product_variant_dto() -> ProductVariantDto {
    ProductVariantDto {
        id: id(VARIANT_ID),
        product_id: id(PRODUCT_ID),
        size_code: SizeCode::Medium,
        price_paise: 30_000,
        is_active: true,
    }
}

pub fn cheese_option_dto() -> CheeseOptionDto {
    CheeseOptionDto {
        id: id(CHEESE_ID),
        product_id: id(PRODUCT_ID),
        name: "M5 Cheese".to_owned(),
        extra_price_paise: 2_000,
        is_active: true,
        sort_order: 0,
    }
}

pub fn sauce_option_dto() -> SauceOptionDto {
    SauceOptionDto {
        id: id(SAUCE_ID),
        product_id: id(PRODUCT_ID),
        name: "M5 Sauce".to_owned(),
        extra_price_paise: 1_500,
        is_active: true,
        sort_order: 0,
    }
}

pub fn standard_topping_dto() -> StandardToppingDto {
    StandardToppingDto {
        id: id(STANDARD_TOPPING_ID),
        product_id: id(PRODUCT_ID),
        name: "M5 Standard Topping".to_owned(),
        is_veg: true,
        extra_price_paise: 900,
        is_default: false,
        is_active: true,
        sort_order: 0,
    }
}

pub fn half_and_half_config_dto() -> HalfAndHalfConfigDto {
    HalfAndHalfConfigDto {
        id: id(HALF_CONFIG_ID),
        product_id: id(PRODUCT_ID),
        name: "M5 Half Config".to_owned(),
        left_topping_ids: vec![id(TOPPING_ID)],
        right_topping_ids: vec![id(RIGHT_TOPPING_ID)],
        half_and_half_surcharge_paise: 4_000,
        is_active: true,
        sort_order: 0,
    }
}

pub fn product_dto() -> ProductDto {
    ProductDto {
        id: id(PRODUCT_ID),
        category_id: id(CATEGORY_ID),
        category_name: "M5 Contract Category".to_owned(),
        name: "M5 Contract Margherita".to_owned(),
        description: "Deterministic contract fixture".to_owned(),
        is_veg: true,
        is_active: true,
        is_taxable: true,
        variants: vec![product_variant_dto()],
        images: vec![ProductImageDto {
            id: id(IMAGE_ID),
            product_id: id(PRODUCT_ID),
            object_key: "products/m5/margherita.jpg".to_owned(),
            public_url: "https://cdn.example.invalid/m5/margherita.jpg".to_owned(),
            mime_type: "image/jpeg".to_owned(),
            size_bytes: 128,
            status: pizzora_api::dto::ProductImageStatus::Active,
            sort_order: 0,
            created_at: id(FIXED_TIMESTAMP),
        }],
        cheeses: vec![cheese_option_dto()],
        sauces: vec![sauce_option_dto()],
        standard_toppings: vec![standard_topping_dto()],
        half_and_half_configs: vec![half_and_half_config_dto()],
    }
}

pub fn crust_dto() -> CrustOptionDto {
    CrustOptionDto {
        id: id(CRUST_ID),
        name: "M5 Sourdough".to_owned(),
        extra_price_paise: 5_000,
        is_active: true,
    }
}

pub fn create_crust_request() -> CreateCrustRequest {
    CreateCrustRequest {
        name: "M5 Sourdough".to_owned(),
        extra_price_paise: 5_000,
        is_active: true,
    }
}

pub fn topping_dto() -> ToppingDto {
    ToppingDto {
        id: id(TOPPING_ID),
        name: "M5 Burrata".to_owned(),
        is_veg: true,
        extra_price_paise: 5_000,
        is_active: true,
    }
}

pub fn create_topping_request() -> CreateToppingRequest {
    CreateToppingRequest {
        name: "M5 Burrata".to_owned(),
        is_veg: true,
        extra_price_paise: 5_000,
        is_active: true,
    }
}

pub fn public_menu_response() -> PublicMenuResponse {
    let product = product_dto();
    PublicMenuResponse {
        categories: vec![category_dto()],
        products: vec![product.clone()],
        crusts: vec![crust_dto()],
        toppings: vec![topping_dto()],
        cheeses: product.cheeses.clone(),
        sauces: product.sauces.clone(),
        standard_toppings: product.standard_toppings.clone(),
        half_and_half_configs: product.half_and_half_configs.clone(),
        gst_bps: 500,
        store_name: "M5 Contract Store".to_owned(),
        is_accepting_orders: true,
    }
}

pub fn cart_item_input() -> CartItemInputDto {
    CartItemInputDto {
        id: Some(id(CART_ITEM_ID)),
        product_id: id(PRODUCT_ID),
        variant_id: id(VARIANT_ID),
        crust_id: id(CRUST_ID),
        topping_ids: vec![id(TOPPING_ID)],
        quantity: 2,
        client_unit_price_paise: None,
        cheese_id: Some(id(CHEESE_ID)),
        sauce_id: Some(id(SAUCE_ID)),
        standard_topping_ids: vec![id(STANDARD_TOPPING_ID)],
        half_and_half_config_id: Some(id(HALF_CONFIG_ID)),
        half_and_half_left_topping_ids: vec![id(TOPPING_ID)],
        half_and_half_right_topping_ids: vec![id(RIGHT_TOPPING_ID)],
    }
}

pub fn legacy_cart_item_input() -> CartItemInputDto {
    CartItemInputDto {
        id: None,
        product_id: id(PRODUCT_ID),
        variant_id: id(VARIANT_ID),
        crust_id: id(CRUST_ID),
        topping_ids: vec![id(TOPPING_ID)],
        quantity: 1,
        client_unit_price_paise: None,
        cheese_id: None,
        sauce_id: None,
        standard_topping_ids: Vec::new(),
        half_and_half_config_id: None,
        half_and_half_left_topping_ids: Vec::new(),
        half_and_half_right_topping_ids: Vec::new(),
    }
}

pub fn replace_cart_request() -> ReplaceCartRequest {
    ReplaceCartRequest {
        items: vec![cart_item_input()],
    }
}

pub fn validate_cart_request() -> ValidateCartRequest {
    ValidateCartRequest {
        items: vec![cart_item_input()],
    }
}

pub fn cart_topping_view() -> CartToppingViewDto {
    CartToppingViewDto {
        topping_id: id(TOPPING_ID),
        name: "M5 Burrata".to_owned(),
        is_veg: true,
        extra_price_paise: 5_000,
        is_available: true,
    }
}

pub fn right_cart_topping_view() -> CartToppingViewDto {
    CartToppingViewDto {
        topping_id: id(RIGHT_TOPPING_ID),
        name: "M5 Basil".to_owned(),
        is_veg: true,
        extra_price_paise: 3_000,
        is_available: true,
    }
}

pub fn cart_item_view() -> CartItemViewDto {
    CartItemViewDto {
        id: id(CART_ITEM_ID),
        product_id: id(PRODUCT_ID),
        product_name: "M5 Contract Margherita".to_owned(),
        is_veg: true,
        image_url: Some("https://cdn.example.invalid/m5/margherita.jpg".to_owned()),
        variant_id: id(VARIANT_ID),
        size_code: Some(SizeCode::Medium),
        base_price_paise: 30_000,
        crust_id: id(CRUST_ID),
        crust_name: "M5 Sourdough".to_owned(),
        crust_extra_price_paise: 5_000,
        toppings: vec![cart_topping_view()],
        quantity: 2,
        unit_price_paise: 40_000,
        line_total_paise: 80_000,
        is_available: true,
        issues: Vec::new(),
        cheese: Some(CartCheeseViewDto {
            cheese_id: id(CHEESE_ID),
            name: "M5 Cheese".to_owned(),
            extra_price_paise: 2_000,
            is_available: true,
        }),
        sauce: Some(CartSauceViewDto {
            sauce_id: id(SAUCE_ID),
            name: "M5 Sauce".to_owned(),
            extra_price_paise: 1_500,
            is_available: true,
        }),
        standard_toppings: vec![CartStandardToppingViewDto {
            standard_topping_id: id(STANDARD_TOPPING_ID),
            name: "M5 Standard Topping".to_owned(),
            is_veg: true,
            extra_price_paise: 900,
            is_default: false,
            is_removed: false,
            is_available: true,
        }],
        half_and_half: Some(CartHalfAndHalfViewDto {
            half_and_half_config_id: id(HALF_CONFIG_ID),
            name: "M5 Half Config".to_owned(),
            left_topping_ids: vec![id(TOPPING_ID)],
            right_topping_ids: vec![id(RIGHT_TOPPING_ID)],
            left_toppings: vec![cart_topping_view()],
            right_toppings: vec![right_cart_topping_view()],
            half_and_half_surcharge_paise: 4_000,
            is_available: true,
        }),
        signature: "fixture-line-signature".to_owned(),
    }
}

pub fn cart_response() -> CartResponseDto {
    CartResponseDto {
        cart_id: Some(id(CART_ID)),
        items: vec![cart_item_view()],
        subtotal_paise: 80_000,
        total_item_count: 2,
        all_available: true,
        unavailable_count: 0,
        updated_at: id(FIXED_TIMESTAMP),
        version: 1,
    }
}

pub fn pricing_quote_request() -> PricingQuoteRequest {
    PricingQuoteRequest {
        items: vec![cart_item_input()],
        fulfillment_type: FulfillmentType::Delivery,
        address_id: Some(id(ADDRESS_ID)),
        pincode: Some(id(PINCODE)),
        coupon_code: Some(id(COUPON_CODE)),
    }
}

pub fn empty_pricing_quote_request() -> PricingQuoteRequest {
    PricingQuoteRequest {
        items: Vec::new(),
        fulfillment_type: FulfillmentType::Delivery,
        address_id: None,
        pincode: Some(id(PINCODE)),
        coupon_code: None,
    }
}

pub fn delivery_zone_quote_dto() -> DeliveryZoneQuoteDto {
    DeliveryZoneQuoteDto {
        pincode: id(PINCODE),
        area_name: "M5 Indiranagar".to_owned(),
        min_order_paise: 20_000,
        delivery_fee_paise: 4_000,
        estimated_mins: 30,
    }
}

pub fn price_breakdown() -> PriceBreakdownDto {
    PriceBreakdownDto {
        subtotal_paise: 80_000,
        taxable_subtotal_paise: 80_000,
        discount_paise: 10_000,
        taxable_amount_paise: 70_000,
        delivery_fee_paise: 4_000,
        gst_bps: 500,
        tax_paise: 3_500,
        cgst_paise: 1_750,
        sgst_paise: 1_750,
        total_paise: 77_500,
        cheese_extra_paise: 2_000,
        sauce_extra_paise: 1_500,
        standard_toppings_extra_paise: 900,
        half_and_half_surcharge_paise: 4_000,
        modifier_extra_paise: 8_400,
    }
}

pub fn applied_coupon_summary() -> AppliedCouponSummaryDto {
    AppliedCouponSummaryDto {
        id: id(COUPON_ID),
        code: id(COUPON_CODE),
        discount_type: DiscountType::FlatPaise,
        discount_value: 10_000,
        discount_paise: 10_000,
    }
}

/// UD-10 (Option D): opaque signed quote identity fixture.
pub fn quote_identity_dto() -> QuoteIdentityDto {
    QuoteIdentityDto {
        quote_id: "qz1.eyJ2IjoxfQ.c2ln".to_owned(),
        payload_hash: "deadbeef".to_owned(),
        issued_at: "2026-01-01T00:00:00Z".to_owned(),
        expires_at: "2026-01-01T00:15:00Z".to_owned(),
    }
}

pub fn pricing_quote_response() -> PricingQuoteResponse {
    PricingQuoteResponse {
        items: vec![cart_item_view()],
        fulfillment_type: FulfillmentType::Delivery,
        breakdown: price_breakdown(),
        applied_coupon: Some(applied_coupon_summary()),
        delivery_zone: Some(delivery_zone_quote_dto()),
        is_accepting_orders: true,
        gst_bps: 500,
        quote_identity: quote_identity_dto(),
    }
}

pub fn create_coupon_request() -> CreateCouponRequest {
    CreateCouponRequest {
        code: id(COUPON_CODE),
        discount_type: DiscountType::FlatPaise,
        discount_value: 10_000,
        max_discount_paise: None,
        min_order_paise: 20_000,
        max_uses: Some(100),
        max_uses_per_user: 1,
        starts_at: "2020-01-01T00:00:00.000Z".to_owned(),
        ends_at: "2099-01-01T00:00:00.000Z".to_owned(),
        is_active: true,
    }
}

pub fn available_coupons_response() -> AvailableCouponsResponse {
    AvailableCouponsResponse {
        coupons: vec![CustomerCouponDto {
            id: id(COUPON_ID),
            code: id(COUPON_CODE),
            discount_type: DiscountType::FlatPaise,
            discount_value: 10_000,
            max_discount_paise: None,
            min_order_paise: 20_000,
            max_uses: Some(100),
            max_uses_per_user: 1,
            user_usage_count: 0,
            remaining_global_uses: Some(100),
            remaining_user_uses: 1,
            starts_at: "2020-01-01T00:00:00.000Z".to_owned(),
            ends_at: "2099-01-01T00:00:00.000Z".to_owned(),
            is_eligible: true,
            ineligible_reason: None,
            estimated_discount_paise: 10_000,
        }],
        subtotal_paise: Some(80_000),
    }
}

pub fn create_delivery_zone_request() -> CreateDeliveryZoneRequest {
    CreateDeliveryZoneRequest {
        pincode: id(PINCODE),
        area_name: "M5 Indiranagar".to_owned(),
        min_order_paise: 20_000,
        delivery_fee_paise: 4_000,
        estimated_mins: 30,
        is_active: true,
    }
}

pub fn delivery_zone_dto() -> DeliveryZoneDto {
    DeliveryZoneDto {
        id: id(ZONE_ID),
        pincode: id(PINCODE),
        area_name: "M5 Indiranagar".to_owned(),
        min_order_paise: 20_000,
        delivery_fee_paise: 4_000,
        estimated_mins: 30,
        is_active: true,
    }
}

pub fn delivery_zone_check_response() -> DeliveryZoneCheckResponse {
    DeliveryZoneCheckResponse {
        pincode: id(PINCODE),
        is_serviceable: true,
        zone: Some(delivery_zone_dto()),
        message: "Delivery available in M5 Indiranagar (ETA ~30 mins).".to_owned(),
    }
}

pub fn create_scheduled_slot_request() -> CreateScheduledSlotRequest {
    CreateScheduledSlotRequest {
        slot_date: id(FIXED_SLOT_DATE),
        fulfillment_type: FulfillmentType::Delivery,
        start_time_ist: "19:00".to_owned(),
        end_time_ist: "19:30".to_owned(),
        cutoff_at: Some(id(FIXED_CUTOFF)),
        cutoff_minutes_before_start: None,
        max_capacity: 2,
        is_active: true,
    }
}

pub fn scheduled_slot_dto() -> ScheduledSlotDto {
    ScheduledSlotDto {
        id: id(SLOT_ID),
        slot_date: id(FIXED_SLOT_DATE),
        fulfillment_type: FulfillmentType::Delivery,
        start_time_ist: "19:00".to_owned(),
        end_time_ist: "19:30".to_owned(),
        cutoff_at: id(FIXED_CUTOFF),
        max_capacity: 2,
        reserved_count: 0,
        remaining_capacity: 2,
        is_active: true,
        is_bookable: true,
        unavailable_reason: None,
    }
}

pub fn available_slots_response() -> AvailableSlotsResponse {
    AvailableSlotsResponse {
        date: id(FIXED_SLOT_DATE),
        fulfillment_type: FulfillmentType::Delivery,
        timezone: "Asia/Kolkata".to_owned(),
        server_now: id(FIXED_TIMESTAMP),
        slots: vec![scheduled_slot_dto()],
    }
}

pub fn checkout_request() -> CheckoutRequest {
    CheckoutRequest {
        items: vec![cart_item_input()],
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        address_id: Some(id(ADDRESS_ID)),
        payment_method: PaymentMethod::Cod,
        coupon_code: Some(id(COUPON_CODE)),
        clear_cart: true,
    }
}

pub fn order_item_dto() -> OrderItemDto {
    OrderItemDto {
        id: id(ORDER_ITEM_ID),
        product_id: id(PRODUCT_ID),
        product_name: "M5 Contract Margherita".to_owned(),
        variant_size: "MEDIUM".to_owned(),
        crust_name: "M5 Sourdough".to_owned(),
        toppings: vec!["M5 Burrata".to_owned()],
        unit_price_paise: 40_000,
        quantity: 2,
        line_total_paise: 80_000,
        variant_id: Some(id(VARIANT_ID)),
        crust_id: Some(id(CRUST_ID)),
        cheese_id: Some(id(CHEESE_ID)),
        sauce_id: Some(id(SAUCE_ID)),
        topping_ids: vec![id(TOPPING_ID)],
        standard_topping_ids: vec![id(STANDARD_TOPPING_ID)],
        standard_topping_removed_ids: Vec::new(),
        half_and_half_config_id: Some(id(HALF_CONFIG_ID)),
        half_and_half_left_topping_ids: vec![id(TOPPING_ID)],
        half_and_half_right_topping_ids: vec![id(RIGHT_TOPPING_ID)],
        modifiers_snapshot: Map::new(),
    }
}

pub fn order_detail_dto() -> OrderDetailDto {
    OrderDetailDto {
        id: id(ORDER_ID),
        order_number: "PZ-000001-M500".to_owned(),
        customer_id: id(CUSTOMER_ID),
        fulfillment_type: FulfillmentType::Delivery,
        schedule_type: ScheduleType::Asap,
        scheduled_slot_id: None,
        delivery_address: Some(DeliveryAddressSnapshotDto {
            address_id: id(ADDRESS_ID),
            label: "M5 Home".to_owned(),
            line1: "1 Contract Way".to_owned(),
            line2: None,
            landmark: None,
            pincode: id(PINCODE),
            city: "Bengaluru".to_owned(),
        }),
        status: OrderStatus::Placed,
        version: 1,
        subtotal_paise: 80_000,
        discount_paise: 10_000,
        delivery_fee_paise: 4_000,
        tax_paise: 3_500,
        cgst_paise: 1_750,
        sgst_paise: 1_750,
        total_paise: 77_500,
        gst_bps_snapshot: 500,
        coupon_code_snapshot: Some(id(COUPON_CODE)),
        is_priority: false,
        accepted_at: None,
        prep_started_at: None,
        ready_at: None,
        completed_at: None,
        expires_at: None,
        created_at: id(FIXED_TIMESTAMP),
        items: vec![order_item_dto()],
        status_history: Vec::new(),
        payment: PaymentSummaryDto {
            id: id(PAYMENT_ID),
            method: PaymentMethod::Cod,
            status: PaymentStatus::CodPending,
            amount_paise: 77_500,
            captured_paise: 0,
            refunded_paise: 0,
            currency: "INR".to_owned(),
            latest_attempt: None,
        },
    }
}

pub fn checkout_response() -> CheckoutResponse {
    CheckoutResponse {
        order: order_detail_dto(),
        idempotent_replay: false,
    }
}
