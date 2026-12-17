use serde_json::{json, Map, Value};

pub fn build_openapi_document(server_url: &str) -> Value {
    let server = if server_url.trim().is_empty() {
        "/"
    } else {
        server_url
    };

    let mut paths = Map::new();
    for operation in operations() {
        let path_entry = paths
            .entry(operation.path.to_owned())
            .or_insert_with(|| json!({}));
        let path_object = path_entry
            .as_object_mut()
            .expect("OpenAPI path entry must be an object");
        path_object.insert(
            operation.method.to_ascii_lowercase(),
            operation_json(&operation),
        );
    }

    json!({
        "openapi": "3.1.0",
        "info": {
            "title": "PIZZORA Platform API",
            "version": "1.0.0",
            "description": "Firebase-free self-hosted Rust Axum REST & WebSocket API for PIZZORA customer ordering, Kitchen Display System (KDS), and Owner operations. Auth/permission and error metadata describe implemented behavior only."
        },
        "servers": [{ "url": server }],
        "tags": [
            { "name": "Health" }, { "name": "Docs" }, { "name": "Ops" },
            { "name": "Auth" }, { "name": "Users" }, { "name": "Owner" },
            { "name": "Catalog" }, { "name": "Images" }, { "name": "Cart" },
            { "name": "Coupons" }, { "name": "Pricing" }, { "name": "Checkout" },
            { "name": "Orders" }, { "name": "Payments" }, { "name": "Webhooks" },
            { "name": "Notifications" }, { "name": "Realtime" }, { "name": "KDS" },
            { "name": "Config" }, { "name": "Zones" }, { "name": "Slots" },
            { "name": "Inventory" }, { "name": "Recipes" }, { "name": "Reports" },
            { "name": "Audit" }
        ],
        "security": [{ "BearerAuth": [] }],
        "components": components(),
        "paths": Value::Object(paths),
        "x-pizzora-artifacts": {
            "openapi": "rust/crates/pizzora-api/src/openapi.rs",
            "websocket_contract": "docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md",
            "parity_test": "rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs",
            "implementation_report": "docs/reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md"
        }
    })
}

fn ref_schema(name: &str) -> Value {
    json!({ "$ref": format!("#/components/schemas/{name}") })
}

fn object_schema(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({ "type": "object", "properties": properties });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

fn string_schema() -> Value {
    json!({ "type": "string" })
}

fn nullable_string_schema() -> Value {
    json!({ "type": ["string", "null"] })
}

fn integer_schema(format: &str) -> Value {
    json!({ "type": "integer", "format": format })
}

fn boolean_schema() -> Value {
    json!({ "type": "boolean" })
}

fn number_schema() -> Value {
    json!({ "type": "number", "format": "double" })
}

fn timestamp_schema() -> Value {
    json!({ "type": "string", "format": "date-time" })
}

fn date_schema() -> Value {
    json!({ "type": "string", "format": "date" })
}

fn uuid_schema() -> Value {
    json!({ "type": "string", "format": "uuid" })
}

fn array_schema(items: Value) -> Value {
    json!({ "type": "array", "items": items })
}

fn string_map_schema() -> Value {
    json!({ "type": "object", "additionalProperties": { "type": "string" } })
}

fn enum_schema(values: &[&str]) -> Value {
    json!({ "type": "string", "enum": values })
}

fn insert_schema(schemas: &mut Map<String, Value>, name: &str, schema: Value) {
    schemas.insert(name.to_owned(), schema);
}

fn components() -> Value {
    let mut schemas = Map::new();

    insert_schema(
        &mut schemas,
        "ApiErrorDetail",
        object_schema(
            json!({
                "code": string_schema(),
                "message": string_schema(),
                "details": { "type": "object", "additionalProperties": { "type": "string" } }
            }),
            &["code", "message"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ApiErrorEnvelope",
        object_schema(
            json!({
                "error": ref_schema("ApiErrorDetail"),
                "correlation_id": string_schema(),
                "timestamp": timestamp_schema()
            }),
            &["error", "correlation_id", "timestamp"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartVersionConflict",
        object_schema(
            json!({
                "error": ref_schema("ApiErrorDetail"),
                "correlation_id": string_schema(),
                "timestamp": timestamp_schema(),
                "cart": ref_schema("CartResponseDto")
            }),
            &["error", "correlation_id", "timestamp", "cart"],
        ),
    );
    insert_schema(
        &mut schemas,
        "QuoteStaleConflict",
        object_schema(
            json!({
                "error": ref_schema("ApiErrorDetail"),
                "correlation_id": string_schema(),
                "timestamp": timestamp_schema(),
                "quote": ref_schema("PricingQuoteResponse")
            }),
            &["error", "correlation_id", "timestamp", "quote"],
        ),
    );

    insert_schema(
        &mut schemas,
        "ReadinessState",
        enum_schema(&["HEALTHY", "DEGRADED", "UNHEALTHY"]),
    );
    insert_schema(
        &mut schemas,
        "DependencyHealth",
        enum_schema(&["UP", "DOWN"]),
    );
    insert_schema(
        &mut schemas,
        "HealthReadinessResponse",
        object_schema(
            json!({
                "status": ref_schema("ReadinessState"),
                "dependencies": { "type": "object", "additionalProperties": ref_schema("DependencyHealth") },
                "service": string_schema()
            }),
            &["status", "dependencies", "service"],
        ),
    );
    insert_schema(
        &mut schemas,
        "PrometheusMetricText",
        json!({
            "type": "string",
            "description": "Prometheus text exposition format, version 0.0.4."
        }),
    );
    insert_schema(
        &mut schemas,
        "AvailableCouponsResponse",
        object_schema(
            json!({
                "coupons": array_schema(ref_schema("CustomerCouponDto")),
                "subtotal_paise": integer_schema("int64")
            }),
            &["coupons"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CustomerCouponDto",
        object_schema(
            json!({
                "id": uuid_schema(),
                "code": string_schema(),
                "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"),
                "max_discount_paise": integer_schema("int64"),
                "min_order_paise": integer_schema("int64"),
                "max_uses": integer_schema("int32"),
                "max_uses_per_user": integer_schema("int32"),
                "user_usage_count": integer_schema("int32"),
                "remaining_global_uses": integer_schema("int32"),
                "remaining_user_uses": integer_schema("int32"),
                "starts_at": timestamp_schema(),
                "ends_at": timestamp_schema(),
                "is_eligible": boolean_schema(),
                "ineligible_reason": nullable_string_schema(),
                "estimated_discount_paise": integer_schema("int64")
            }),
            &[
                "id",
                "code",
                "discount_type",
                "discount_value",
                "min_order_paise",
                "max_uses_per_user",
                "user_usage_count",
                "remaining_user_uses",
                "starts_at",
                "ends_at",
                "is_eligible",
                "estimated_discount_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateCouponRequest",
        object_schema(
            json!({
                "code": string_schema(),
                "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"),
                "max_discount_paise": integer_schema("int64"),
                "min_order_paise": integer_schema("int64"),
                "max_uses": integer_schema("int32"),
                "max_uses_per_user": integer_schema("int32"),
                "starts_at": timestamp_schema(),
                "ends_at": timestamp_schema(),
                "is_active": boolean_schema()
            }),
            &[
                "code",
                "discount_type",
                "discount_value",
                "min_order_paise",
                "max_uses_per_user",
                "starts_at",
                "ends_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateCouponRequest",
        object_schema(
            json!({
                "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"),
                "max_discount_paise": integer_schema("int64"),
                "clear_max_discount": boolean_schema(),
                "min_order_paise": integer_schema("int64"),
                "max_uses": integer_schema("int32"),
                "clear_max_uses": boolean_schema(),
                "max_uses_per_user": integer_schema("int32"),
                "starts_at": timestamp_schema(),
                "ends_at": timestamp_schema(),
                "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "CouponDto",
        object_schema(
            json!({
                "id": uuid_schema(),
                "code": string_schema(),
                "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"),
                "max_discount_paise": integer_schema("int64"),
                "min_order_paise": integer_schema("int64"),
                "max_uses": integer_schema("int32"),
                "max_uses_per_user": integer_schema("int32"),
                "usage_count": integer_schema("int32"),
                "starts_at": timestamp_schema(),
                "ends_at": timestamp_schema(),
                "is_active": boolean_schema()
            }),
            &[
                "id",
                "code",
                "discount_type",
                "discount_value",
                "min_order_paise",
                "max_uses_per_user",
                "usage_count",
                "starts_at",
                "ends_at",
                "is_active",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OpenApiDocument",
        object_schema(
            json!({
                "openapi": string_schema(),
                "info": { "type": "object" },
                "servers": { "type": "array", "items": { "type": "object" } },
                "components": { "type": "object" },
                "paths": { "type": "object", "additionalProperties": { "type": "object", "additionalProperties": { "type": "object" } } }
            }),
            &["openapi", "info", "servers", "components", "paths"],
        ),
    );

    insert_schema(
        &mut schemas,
        "UserRole",
        enum_schema(&["CUSTOMER", "KITCHEN_STAFF", "OWNER"]),
    );
    insert_schema(
        &mut schemas,
        "MessageResponse",
        object_schema(
            json!({
                "message": string_schema()
            }),
            &["message"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RegisterRequest",
        object_schema(
            json!({
                "email": string_schema(),
                "password": string_schema(),
                "full_name": string_schema(),
                "phone": string_schema()
            }),
            &["email", "password", "full_name", "phone"],
        ),
    );
    insert_schema(
        &mut schemas,
        "VerifyEmailRequest",
        object_schema(
            json!({
                "token": string_schema()
            }),
            &["token"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ResendVerificationRequest",
        object_schema(
            json!({
                "email": string_schema()
            }),
            &["email"],
        ),
    );
    insert_schema(
        &mut schemas,
        "LoginRequest",
        object_schema(
            json!({
                "email": string_schema(),
                "password": string_schema(),
                "device_name": string_schema()
            }),
            &["email", "password", "device_name"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RefreshTokenRequest",
        object_schema(
            json!({
                "refresh_token": string_schema()
            }),
            &["refresh_token"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ForgotPasswordRequest",
        object_schema(
            json!({
                "email": string_schema()
            }),
            &["email"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ResetPasswordRequest",
        object_schema(
            json!({
                "token": string_schema(),
                "new_password": string_schema()
            }),
            &["token", "new_password"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UserProfileDto",
        object_schema(
            json!({
                "id": uuid_schema(),
                "email": string_schema(),
                "email_verified": boolean_schema(),
                "full_name": string_schema(),
                "phone": string_schema(),
                "role": ref_schema("UserRole"),
                "is_active": boolean_schema()
            }),
            &[
                "id",
                "email",
                "email_verified",
                "full_name",
                "phone",
                "role",
                "is_active",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "AuthTokensResponse",
        object_schema(
            json!({
                "access_token": string_schema(),
                "refresh_token": string_schema(),
                "expires_in_seconds": integer_schema("int64"),
                "user": ref_schema("UserProfileDto")
            }),
            &[
                "access_token",
                "refresh_token",
                "expires_in_seconds",
                "user",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateProfileRequest",
        object_schema(
            json!({
                "full_name": string_schema(),
                "phone": string_schema()
            }),
            &["full_name", "phone"],
        ),
    );
    insert_schema(
        &mut schemas,
        "AddressDto",
        object_schema(
            json!({
                "id": uuid_schema(),
                "label": string_schema(),
                "line1": string_schema(),
                "line2": nullable_string_schema(),
                "landmark": nullable_string_schema(),
                "pincode": string_schema(),
                "city": string_schema(),
                "is_default": boolean_schema()
            }),
            &["id", "label", "line1", "pincode", "city", "is_default"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpsertAddressRequest",
        object_schema(
            json!({
                "label": string_schema(),
                "line1": string_schema(),
                "line2": nullable_string_schema(),
                "landmark": nullable_string_schema(),
                "pincode": string_schema(),
                "city": string_schema(),
                "is_default": boolean_schema()
            }),
            &["label", "line1", "pincode", "city"],
        ),
    );
    insert_schema(
        &mut schemas,
        "StaffMemberDto",
        object_schema(
            json!({
                "user_id": uuid_schema(),
                "email": string_schema(),
                "full_name": string_schema(),
                "phone": string_schema(),
                "role": ref_schema("UserRole"),
                "employee_code": string_schema(),
                "is_active": boolean_schema()
            }),
            &[
                "user_id",
                "email",
                "full_name",
                "phone",
                "role",
                "employee_code",
                "is_active",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateStaffRequest",
        object_schema(
            json!({
                "role": ref_schema("UserRole"),
                "full_name": string_schema(),
                "phone": string_schema(),
                "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateStaffRequest",
        object_schema(
            json!({
                "email": string_schema(),
                "password": string_schema(),
                "full_name": string_schema(),
                "phone": string_schema(),
                "role": ref_schema("UserRole"),
                "employee_code": string_schema()
            }),
            &[
                "email",
                "password",
                "full_name",
                "phone",
                "role",
                "employee_code",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "WsTicketResponse",
        object_schema(
            json!({
                "ticket": string_schema(),
                "expires_in_seconds": integer_schema("int64")
            }),
            &["ticket", "expires_in_seconds"],
        ),
    );

    insert_schema(
        &mut schemas,
        "ProductImageStatus",
        enum_schema(&["PENDING", "ACTIVE", "DELETED"]),
    );
    insert_schema(
        &mut schemas,
        "SizeCode",
        enum_schema(&["REGULAR", "MEDIUM", "LARGE"]),
    );
    insert_schema(
        &mut schemas,
        "CategoryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "name": string_schema(), "sort_order": integer_schema("int32"),
                "is_active": boolean_schema(), "created_at": timestamp_schema()
            }),
            &["id", "name", "sort_order", "is_active", "created_at"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateCategoryRequest",
        object_schema(
            json!({
                "name": string_schema(), "sort_order": integer_schema("int32"), "is_active": boolean_schema()
            }),
            &["name"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateCategoryRequest",
        object_schema(
            json!({
                "name": string_schema(), "sort_order": integer_schema("int32"), "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "ProductVariantDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "size_code": ref_schema("SizeCode"),
                "price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &["id", "product_id", "size_code", "price_paise", "is_active"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateVariantRequest",
        object_schema(
            json!({
                "size_code": ref_schema("SizeCode"), "price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &["size_code", "price_paise"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateVariantRequest",
        object_schema(
            json!({
                "price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "CrustOptionDto",
        object_schema(
            json!({
                "id": uuid_schema(), "name": string_schema(), "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &["id", "name", "extra_price_paise", "is_active"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateCrustRequest",
        object_schema(
            json!({
                "name": string_schema(), "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &["name", "extra_price_paise"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateCrustRequest",
        object_schema(
            json!({
                "name": string_schema(), "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "ToppingDto",
        object_schema(
            json!({
                "id": uuid_schema(), "name": string_schema(), "is_veg": boolean_schema(),
                "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &["id", "name", "is_veg", "extra_price_paise", "is_active"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateToppingRequest",
        object_schema(
            json!({
                "name": string_schema(), "is_veg": boolean_schema(), "extra_price_paise": integer_schema("int64"),
                "is_active": boolean_schema()
            }),
            &["name", "extra_price_paise"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateToppingRequest",
        object_schema(
            json!({
                "name": string_schema(), "is_veg": boolean_schema(), "extra_price_paise": integer_schema("int64"),
                "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "ProductImageDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "object_key": string_schema(),
                "public_url": string_schema(), "mime_type": string_schema(), "size_bytes": integer_schema("int64"),
                "status": ref_schema("ProductImageStatus"), "sort_order": integer_schema("int32"), "created_at": timestamp_schema()
            }),
            &[
                "id",
                "product_id",
                "object_key",
                "public_url",
                "mime_type",
                "size_bytes",
                "status",
                "sort_order",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CheeseOptionDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "name": string_schema(),
                "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema(), "sort_order": integer_schema("int32")
            }),
            &[
                "id",
                "product_id",
                "name",
                "extra_price_paise",
                "is_active",
                "sort_order",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "SauceOptionDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "name": string_schema(),
                "extra_price_paise": integer_schema("int64"), "is_active": boolean_schema(), "sort_order": integer_schema("int32")
            }),
            &[
                "id",
                "product_id",
                "name",
                "extra_price_paise",
                "is_active",
                "sort_order",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "StandardToppingDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "name": string_schema(), "is_veg": boolean_schema(),
                "extra_price_paise": integer_schema("int64"), "is_default": boolean_schema(), "is_active": boolean_schema(),
                "sort_order": integer_schema("int32")
            }),
            &[
                "id",
                "product_id",
                "name",
                "is_veg",
                "extra_price_paise",
                "is_default",
                "is_active",
                "sort_order",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "HalfAndHalfConfigDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "name": string_schema(),
                "left_topping_ids": array_schema(string_schema()), "right_topping_ids": array_schema(string_schema()),
                "half_and_half_surcharge_paise": integer_schema("int64"), "is_active": boolean_schema(),
                "sort_order": integer_schema("int32")
            }),
            &[
                "id",
                "product_id",
                "name",
                "half_and_half_surcharge_paise",
                "is_active",
                "sort_order",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "ProductDto",
        object_schema(
            json!({
                "id": uuid_schema(), "category_id": uuid_schema(), "category_name": string_schema(),
                "name": string_schema(), "description": string_schema(), "is_veg": boolean_schema(),
                "is_active": boolean_schema(), "is_taxable": boolean_schema(),
                "variants": array_schema(ref_schema("ProductVariantDto")),
                "images": array_schema(ref_schema("ProductImageDto")),
                "cheeses": array_schema(ref_schema("CheeseOptionDto")),
                "sauces": array_schema(ref_schema("SauceOptionDto")),
                "standard_toppings": array_schema(ref_schema("StandardToppingDto")),
                "half_and_half_configs": array_schema(ref_schema("HalfAndHalfConfigDto"))
            }),
            &[
                "id",
                "category_id",
                "category_name",
                "name",
                "description",
                "is_veg",
                "is_active",
                "is_taxable",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateProductRequest",
        object_schema(
            json!({
                "category_id": uuid_schema(), "name": string_schema(), "description": string_schema(),
                "is_veg": boolean_schema(), "is_active": boolean_schema(), "is_taxable": boolean_schema(),
                "variants": array_schema(ref_schema("CreateVariantRequest"))
            }),
            &["category_id", "name", "variants"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateProductRequest",
        object_schema(
            json!({
                "category_id": uuid_schema(), "name": string_schema(), "description": string_schema(),
                "is_veg": boolean_schema(), "is_active": boolean_schema(), "is_taxable": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "PublicMenuResponse",
        object_schema(
            json!({
                "categories": array_schema(ref_schema("CategoryDto")), "products": array_schema(ref_schema("ProductDto")),
                "crusts": array_schema(ref_schema("CrustOptionDto")), "toppings": array_schema(ref_schema("ToppingDto")),
                "cheeses": array_schema(ref_schema("CheeseOptionDto")), "sauces": array_schema(ref_schema("SauceOptionDto")),
                "standard_toppings": array_schema(ref_schema("StandardToppingDto")),
                "half_and_half_configs": array_schema(ref_schema("HalfAndHalfConfigDto")),
                "gst_bps": integer_schema("int32"), "store_name": string_schema(), "is_accepting_orders": boolean_schema()
            }),
            &[
                "categories",
                "products",
                "crusts",
                "toppings",
                "gst_bps",
                "store_name",
                "is_accepting_orders",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "PresignProductImageRequest",
        object_schema(
            json!({
                "mime_type": string_schema(), "size_bytes": integer_schema("int64"), "sort_order": integer_schema("int32")
            }),
            &["mime_type", "size_bytes"],
        ),
    );
    insert_schema(
        &mut schemas,
        "PresignProductImageResponse",
        object_schema(
            json!({
                "image_id": uuid_schema(), "object_key": string_schema(), "upload_url": string_schema(),
                "method": string_schema(), "required_headers": string_map_schema(),
                "expires_in_seconds": integer_schema("int64"), "public_url": string_schema()
            }),
            &[
                "image_id",
                "object_key",
                "upload_url",
                "method",
                "expires_in_seconds",
                "public_url",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "ConfirmProductImageRequest",
        object_schema(
            json!({
                "image_id": uuid_schema()
            }),
            &["image_id"],
        ),
    );

    insert_schema(
        &mut schemas,
        "CartValidationIssueCode",
        enum_schema(&[
            "PRODUCT_UNAVAILABLE",
            "VARIANT_UNAVAILABLE",
            "CRUST_UNAVAILABLE",
            "TOPPING_UNAVAILABLE",
            "INVALID_QUANTITY",
            "VARIANT_PRODUCT_MISMATCH",
            "CHEESE_UNAVAILABLE",
            "SAUCE_UNAVAILABLE",
            "STANDARD_TOPPING_UNAVAILABLE",
            "HALF_AND_HALF_UNAVAILABLE",
            "HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED",
            "HALF_AND_HALF_LEFT_RIGHT_OVERLAP",
            "STANDARD_TOPPING_NOT_IN_PRODUCT",
            "CHEESE_NOT_IN_PRODUCT",
            "SAUCE_NOT_IN_PRODUCT",
            "HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT",
        ]),
    );
    insert_schema(
        &mut schemas,
        "CartValidationIssueDto",
        object_schema(
            json!({
                "code": ref_schema("CartValidationIssueCode"), "message": string_schema()
            }),
            &["code", "message"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartItemInputDto",
        object_schema(
            json!({
                "id": nullable_string_schema(), "product_id": uuid_schema(), "variant_id": uuid_schema(),
                "crust_id": uuid_schema(), "topping_ids": array_schema(string_schema()),
                "quantity": integer_schema("int32"), "client_unit_price_paise": integer_schema("int64"),
                "cheese_id": nullable_string_schema(), "sauce_id": nullable_string_schema(),
                "standard_topping_ids": array_schema(string_schema()),
                "half_and_half_config_id": nullable_string_schema(),
                "half_and_half_left_topping_ids": array_schema(string_schema()),
                "half_and_half_right_topping_ids": array_schema(string_schema())
            }),
            &["product_id", "variant_id", "crust_id", "quantity"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ReplaceCartRequest",
        object_schema(
            json!({
                "items": array_schema(ref_schema("CartItemInputDto"))
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "ValidateCartRequest",
        object_schema(
            json!({
                "items": array_schema(ref_schema("CartItemInputDto"))
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartToppingViewDto",
        object_schema(
            json!({
                "topping_id": uuid_schema(), "name": string_schema(), "is_veg": boolean_schema(),
                "extra_price_paise": integer_schema("int64"), "is_available": boolean_schema()
            }),
            &[
                "topping_id",
                "name",
                "is_veg",
                "extra_price_paise",
                "is_available",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartCheeseViewDto",
        object_schema(
            json!({
                "cheese_id": uuid_schema(), "name": string_schema(), "extra_price_paise": integer_schema("int64"),
                "is_available": boolean_schema()
            }),
            &["cheese_id", "name", "extra_price_paise", "is_available"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartSauceViewDto",
        object_schema(
            json!({
                "sauce_id": uuid_schema(), "name": string_schema(), "extra_price_paise": integer_schema("int64"),
                "is_available": boolean_schema()
            }),
            &["sauce_id", "name", "extra_price_paise", "is_available"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartStandardToppingViewDto",
        object_schema(
            json!({
                "standard_topping_id": uuid_schema(), "name": string_schema(), "is_veg": boolean_schema(),
                "extra_price_paise": integer_schema("int64"), "is_default": boolean_schema(),
                "is_removed": boolean_schema(), "is_available": boolean_schema()
            }),
            &[
                "standard_topping_id",
                "name",
                "is_veg",
                "extra_price_paise",
                "is_default",
                "is_removed",
                "is_available",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartHalfAndHalfViewDto",
        object_schema(
            json!({
                "half_and_half_config_id": uuid_schema(), "name": string_schema(),
                "left_topping_ids": array_schema(string_schema()), "right_topping_ids": array_schema(string_schema()),
                "left_toppings": array_schema(ref_schema("CartToppingViewDto")),
                "right_toppings": array_schema(ref_schema("CartToppingViewDto")),
                "half_and_half_surcharge_paise": integer_schema("int64"), "is_available": boolean_schema()
            }),
            &[
                "half_and_half_config_id",
                "name",
                "half_and_half_surcharge_paise",
                "is_available",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartItemViewDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "product_name": string_schema(),
                "is_veg": boolean_schema(), "image_url": nullable_string_schema(), "variant_id": uuid_schema(),
                "size_code": ref_schema("SizeCode"), "base_price_paise": integer_schema("int64"),
                "crust_id": uuid_schema(), "crust_name": string_schema(),
                "crust_extra_price_paise": integer_schema("int64"),
                "toppings": array_schema(ref_schema("CartToppingViewDto")),
                "quantity": integer_schema("int32"), "unit_price_paise": integer_schema("int64"),
                "line_total_paise": integer_schema("int64"), "is_available": boolean_schema(),
                "issues": array_schema(ref_schema("CartValidationIssueDto")),
                "cheese": ref_schema("CartCheeseViewDto"), "sauce": ref_schema("CartSauceViewDto"),
                "standard_toppings": array_schema(ref_schema("CartStandardToppingViewDto")),
                "half_and_half": ref_schema("CartHalfAndHalfViewDto"), "signature": string_schema()
            }),
            &[
                "id",
                "product_id",
                "product_name",
                "is_veg",
                "variant_id",
                "base_price_paise",
                "crust_id",
                "crust_name",
                "crust_extra_price_paise",
                "quantity",
                "unit_price_paise",
                "line_total_paise",
                "is_available",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartResponseDto",
        object_schema(
            json!({
                "cart_id": nullable_string_schema(), "items": array_schema(ref_schema("CartItemViewDto")),
                "subtotal_paise": integer_schema("int64"), "total_item_count": integer_schema("int32"),
                "all_available": boolean_schema(), "unavailable_count": integer_schema("int32"),
                "updated_at": timestamp_schema(), "version": integer_schema("int64")
            }),
            &[
                "items",
                "subtotal_paise",
                "total_item_count",
                "all_available",
                "unavailable_count",
                "updated_at",
                "version",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartLineCorrelationDto",
        object_schema(
            json!({
                "correlation_id": nullable_string_schema(), "line_id": uuid_schema(), "signature": string_schema(),
                "unit_price_paise": integer_schema("int64"), "line_total_paise": integer_schema("int64")
            }),
            &[
                "line_id",
                "signature",
                "unit_price_paise",
                "line_total_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CartMutationDto",
        object_schema(
            json!({
                "action": string_schema(), "cart_version": integer_schema("int64"),
                "resulting_lines": array_schema(ref_schema("CartLineCorrelationDto"))
            }),
            &["action", "cart_version", "resulting_lines"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ReplaceCartResponse",
        object_schema(
            json!({
                "cart_id": nullable_string_schema(), "items": array_schema(ref_schema("CartItemViewDto")),
                "subtotal_paise": integer_schema("int64"), "total_item_count": integer_schema("int32"),
                "all_available": boolean_schema(), "unavailable_count": integer_schema("int32"),
                "updated_at": timestamp_schema(), "version": integer_schema("int64"),
                "mutation": ref_schema("CartMutationDto")
            }),
            &[
                "items",
                "subtotal_paise",
                "total_item_count",
                "all_available",
                "unavailable_count",
                "updated_at",
                "version",
                "mutation",
            ],
        ),
    );

    insert_schema(
        &mut schemas,
        "DiscountType",
        enum_schema(&["PERCENT_BPS", "FLAT_PAISE"]),
    );
    insert_schema(
        &mut schemas,
        "AppliedCouponSummaryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "code": string_schema(), "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"), "discount_paise": integer_schema("int64")
            }),
            &[
                "id",
                "code",
                "discount_type",
                "discount_value",
                "discount_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "DeliveryZoneQuoteDto",
        object_schema(
            json!({
                "pincode": string_schema(), "area_name": string_schema(), "min_order_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "estimated_mins": integer_schema("int32")
            }),
            &[
                "pincode",
                "area_name",
                "min_order_paise",
                "delivery_fee_paise",
                "estimated_mins",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "PriceBreakdownDto",
        object_schema(
            json!({
                "subtotal_paise": integer_schema("int64"), "taxable_subtotal_paise": integer_schema("int64"),
                "discount_paise": integer_schema("int64"), "taxable_amount_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "gst_bps": integer_schema("int32"),
                "tax_paise": integer_schema("int64"), "cgst_paise": integer_schema("int64"),
                "sgst_paise": integer_schema("int64"), "total_paise": integer_schema("int64"),
                "cheese_extra_paise": integer_schema("int64"), "sauce_extra_paise": integer_schema("int64"),
                "standard_toppings_extra_paise": integer_schema("int64"),
                "half_and_half_surcharge_paise": integer_schema("int64"), "modifier_extra_paise": integer_schema("int64")
            }),
            &[
                "subtotal_paise",
                "taxable_subtotal_paise",
                "discount_paise",
                "taxable_amount_paise",
                "delivery_fee_paise",
                "gst_bps",
                "tax_paise",
                "cgst_paise",
                "sgst_paise",
                "total_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "QuoteIdentityDto",
        object_schema(
            json!({
                "quote_id": string_schema(), "payload_hash": string_schema(),
                "issued_at": timestamp_schema(), "expires_at": timestamp_schema()
            }),
            &["quote_id", "payload_hash", "issued_at", "expires_at"],
        ),
    );
    insert_schema(
        &mut schemas,
        "PricingQuoteResponse",
        object_schema(
            json!({
                "items": array_schema(ref_schema("CartItemViewDto")), "fulfillment_type": ref_schema("FulfillmentType"),
                "breakdown": ref_schema("PriceBreakdownDto"), "applied_coupon": ref_schema("AppliedCouponSummaryDto"),
                "delivery_zone": ref_schema("DeliveryZoneQuoteDto"), "is_accepting_orders": boolean_schema(),
                "gst_bps": integer_schema("int32"), "quote_identity": ref_schema("QuoteIdentityDto")
            }),
            &[
                "items",
                "fulfillment_type",
                "breakdown",
                "is_accepting_orders",
                "gst_bps",
                "quote_identity",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "PricingQuoteRequest",
        object_schema(
            json!({
                "items": array_schema(ref_schema("CartItemInputDto")), "fulfillment_type": ref_schema("FulfillmentType"),
                "address_id": nullable_string_schema(), "pincode": nullable_string_schema(),
                "coupon_code": nullable_string_schema()
            }),
            &["items", "fulfillment_type"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ValidateCartResponse",
        ref_schema("CartResponseDto"),
    );

    insert_schema(
        &mut schemas,
        "FulfillmentType",
        enum_schema(&["DELIVERY", "PICKUP"]),
    );
    insert_schema(
        &mut schemas,
        "ScheduleType",
        enum_schema(&["ASAP", "SCHEDULED"]),
    );
    insert_schema(
        &mut schemas,
        "PaymentMethod",
        enum_schema(&["RAZORPAY", "COD"]),
    );
    insert_schema(
        &mut schemas,
        "PaymentStatus",
        enum_schema(&[
            "UNPAID",
            "COD_PENDING",
            "COD_COLLECTED",
            "CAPTURED",
            "EXPIRED",
            "CANCELLED",
            "REFUND_PENDING",
            "PARTIALLY_REFUNDED",
            "REFUNDED",
        ]),
    );
    insert_schema(
        &mut schemas,
        "PaymentAttemptStatus",
        enum_schema(&[
            "INITIATING",
            "AWAITING_CUSTOMER_PAYMENT",
            "AUTHORIZED",
            "CAPTURED",
            "FAILED",
            "EXPIRED",
            "CANCELLED",
        ]),
    );
    insert_schema(
        &mut schemas,
        "RefundStatus",
        enum_schema(&["PENDING", "PROCESSING", "PROCESSED", "FAILED"]),
    );
    insert_schema(
        &mut schemas,
        "OrderStatus",
        enum_schema(&[
            "PENDING_PAYMENT",
            "PLACED",
            "ACCEPTED",
            "PREPARING",
            "READY",
            "OUT_FOR_DELIVERY",
            "COMPLETED",
            "CANCELLED",
            "EXPIRED",
        ]),
    );
    insert_schema(
        &mut schemas,
        "DeliveryAddressSnapshotDto",
        object_schema(
            json!({
                "address_id": string_schema(), "label": string_schema(), "line1": string_schema(),
                "line2": nullable_string_schema(), "landmark": nullable_string_schema(),
                "pincode": string_schema(), "city": string_schema()
            }),
            &["label", "line1", "pincode", "city"],
        ),
    );
    insert_schema(
        &mut schemas,
        "PaymentAttemptSummaryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "attempt_number": integer_schema("int32"), "method": ref_schema("PaymentMethod"),
                "status": ref_schema("PaymentAttemptStatus"), "amount_paise": integer_schema("int64"),
                "idempotency_receipt": string_schema(), "gateway_order_id": nullable_string_schema(),
                "gateway_payment_id": nullable_string_schema(), "failure_code": nullable_string_schema(),
                "failure_reason": nullable_string_schema(), "expires_at": nullable_string_schema(),
                "created_at": timestamp_schema()
            }),
            &[
                "id",
                "attempt_number",
                "method",
                "status",
                "amount_paise",
                "idempotency_receipt",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "PaymentSummaryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "method": ref_schema("PaymentMethod"), "status": ref_schema("PaymentStatus"),
                "amount_paise": integer_schema("int64"), "captured_paise": integer_schema("int64"),
                "refunded_paise": integer_schema("int64"), "currency": string_schema(),
                "latest_attempt": ref_schema("PaymentAttemptSummaryDto")
            }),
            &[
                "id",
                "method",
                "status",
                "amount_paise",
                "captured_paise",
                "refunded_paise",
                "currency",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderStatusHistoryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "from_status": ref_schema("OrderStatus"), "to_status": ref_schema("OrderStatus"),
                "changed_by": nullable_string_schema(), "reason": nullable_string_schema(), "created_at": timestamp_schema()
            }),
            &["id", "to_status", "created_at"],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderItemDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "product_name": string_schema(),
                "variant_size": string_schema(), "crust_name": string_schema(), "toppings": array_schema(string_schema()),
                "unit_price_paise": integer_schema("int64"), "quantity": integer_schema("int32"),
                "line_total_paise": integer_schema("int64"), "variant_id": nullable_string_schema(),
                "crust_id": nullable_string_schema(), "cheese_id": nullable_string_schema(),
                "sauce_id": nullable_string_schema(), "topping_ids": array_schema(string_schema()),
                "standard_topping_ids": array_schema(string_schema()),
                "standard_topping_removed_ids": array_schema(string_schema()),
                "half_and_half_config_id": nullable_string_schema(),
                "half_and_half_left_topping_ids": array_schema(string_schema()),
                "half_and_half_right_topping_ids": array_schema(string_schema()),
                "modifiers_snapshot": { "type": "object", "additionalProperties": true }
            }),
            &[
                "id",
                "product_id",
                "product_name",
                "variant_size",
                "crust_name",
                "unit_price_paise",
                "quantity",
                "line_total_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderDetailDto",
        object_schema(
            json!({
                "id": uuid_schema(), "order_number": string_schema(), "customer_id": uuid_schema(),
                "fulfillment_type": ref_schema("FulfillmentType"), "schedule_type": ref_schema("ScheduleType"),
                "scheduled_slot_id": nullable_string_schema(), "delivery_address": ref_schema("DeliveryAddressSnapshotDto"),
                "status": ref_schema("OrderStatus"), "version": integer_schema("int64"),
                "subtotal_paise": integer_schema("int64"), "discount_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "tax_paise": integer_schema("int64"),
                "cgst_paise": integer_schema("int64"), "sgst_paise": integer_schema("int64"),
                "total_paise": integer_schema("int64"), "gst_bps_snapshot": integer_schema("int32"),
                "coupon_code_snapshot": nullable_string_schema(), "is_priority": boolean_schema(),
                "accepted_at": nullable_string_schema(), "prep_started_at": nullable_string_schema(),
                "ready_at": nullable_string_schema(), "completed_at": nullable_string_schema(),
                "expires_at": nullable_string_schema(), "created_at": timestamp_schema(),
                "items": array_schema(ref_schema("OrderItemDto")),
                "status_history": array_schema(ref_schema("OrderStatusHistoryDto")),
                "payment": ref_schema("PaymentSummaryDto")
            }),
            &[
                "id",
                "order_number",
                "customer_id",
                "fulfillment_type",
                "schedule_type",
                "status",
                "version",
                "subtotal_paise",
                "discount_paise",
                "delivery_fee_paise",
                "tax_paise",
                "cgst_paise",
                "sgst_paise",
                "total_paise",
                "gst_bps_snapshot",
                "is_priority",
                "created_at",
                "items",
                "status_history",
                "payment",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderSummaryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "order_number": string_schema(),
                "fulfillment_type": ref_schema("FulfillmentType"), "schedule_type": ref_schema("ScheduleType"),
                "status": ref_schema("OrderStatus"), "version": integer_schema("int64"),
                "total_paise": integer_schema("int64"), "item_count": integer_schema("int32"),
                "payment_method": ref_schema("PaymentMethod"), "payment_status": ref_schema("PaymentStatus"),
                "is_priority": boolean_schema(), "created_at": timestamp_schema(), "expires_at": nullable_string_schema(),
                "item_preview_summary": nullable_string_schema()
            }),
            &[
                "id",
                "order_number",
                "fulfillment_type",
                "schedule_type",
                "status",
                "version",
                "total_paise",
                "item_count",
                "payment_method",
                "payment_status",
                "is_priority",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderListResponse",
        object_schema(
            json!({
                "orders": array_schema(ref_schema("OrderSummaryDto"))
            }),
            &["orders"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CancelOrderRequest",
        object_schema(
            json!({
                "reason": nullable_string_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "TransitionOrderStatusRequest",
        object_schema(
            json!({
                "to_status": ref_schema("OrderStatus"), "reason": nullable_string_schema()
            }),
            &["to_status"],
        ),
    );
    insert_schema(
        &mut schemas,
        "ReorderUnavailableReason",
        enum_schema(&[
            "PRODUCT_UNAVAILABLE",
            "VARIANT_UNAVAILABLE",
            "CRUST_UNAVAILABLE",
            "TOPPING_UNAVAILABLE",
            "CHEESE_UNAVAILABLE",
            "SAUCE_UNAVAILABLE",
            "STANDARD_TOPPING_UNAVAILABLE",
            "HALF_AND_HALF_UNAVAILABLE",
            "HALF_AND_HALF_CONFIG_UNAVAILABLE",
        ]),
    );
    insert_schema(
        &mut schemas,
        "ReorderItemDto",
        object_schema(
            json!({
                "order_item_id": string_schema(), "product_id": string_schema(), "product_name": string_schema(),
                "variant_id": nullable_string_schema(), "crust_id": nullable_string_schema(),
                "cheese_id": nullable_string_schema(), "sauce_id": nullable_string_schema(),
                "topping_ids": array_schema(string_schema()), "standard_topping_ids": array_schema(string_schema()),
                "standard_topping_removed_ids": array_schema(string_schema()),
                "half_and_half_config_id": nullable_string_schema(),
                "half_and_half_left_topping_ids": array_schema(string_schema()),
                "half_and_half_right_topping_ids": array_schema(string_schema()),
                "quantity": integer_schema("int32"), "is_available": boolean_schema(), "issues": array_schema(string_schema())
            }),
            &[
                "order_item_id",
                "product_id",
                "product_name",
                "quantity",
                "is_available",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "ReorderUnavailableDto",
        object_schema(
            json!({
                "order_item_id": string_schema(), "product_name": string_schema(), "modifier_type": string_schema(),
                "modifier_id": string_schema(), "modifier_name": string_schema(),
                "reason": ref_schema("ReorderUnavailableReason")
            }),
            &[
                "order_item_id",
                "product_name",
                "modifier_type",
                "modifier_id",
                "modifier_name",
                "reason",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "ReorderResponseDto",
        object_schema(
            json!({
                "order_id": string_schema(), "can_reorder": boolean_schema(),
                "items": array_schema(ref_schema("ReorderItemDto")),
                "unavailable": array_schema(ref_schema("ReorderUnavailableDto")),
                "warnings": array_schema(string_schema())
            }),
            &["order_id", "can_reorder"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RefundDto",
        object_schema(
            json!({
                "id": uuid_schema(), "payment_id": uuid_schema(), "payment_attempt_id": nullable_string_schema(),
                "order_id": uuid_schema(), "idempotency_key": string_schema(), "amount_paise": integer_schema("int64"),
                "status": ref_schema("RefundStatus"), "gateway_refund_id": nullable_string_schema(),
                "reason": string_schema(), "initiated_by": nullable_string_schema(),
                "created_at": timestamp_schema(), "updated_at": timestamp_schema()
            }),
            &[
                "id",
                "payment_id",
                "order_id",
                "idempotency_key",
                "amount_paise",
                "status",
                "reason",
                "created_at",
                "updated_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "RetryPaymentRequest",
        object_schema(
            json!({
                "reason": nullable_string_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "FailPaymentAttemptRequest",
        object_schema(
            json!({
                "attempt_id": nullable_string_schema(), "gateway_order_id": nullable_string_schema(),
                "failure_code": nullable_string_schema(), "failure_reason": nullable_string_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "VerifyRazorpayPaymentRequest",
        object_schema(
            json!({
                "order_id": string_schema(), "razorpay_order_id": string_schema(),
                "razorpay_payment_id": string_schema(), "razorpay_signature": string_schema()
            }),
            &[
                "order_id",
                "razorpay_order_id",
                "razorpay_payment_id",
                "razorpay_signature",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "VerifyRazorpayPaymentResponse",
        object_schema(
            json!({
                "order": ref_schema("OrderDetailDto"), "already_captured": boolean_schema(),
                "late_capture_refund_triggered": boolean_schema()
            }),
            &["order", "already_captured", "late_capture_refund_triggered"],
        ),
    );
    insert_schema(
        &mut schemas,
        "OrderPaymentStatusResponse",
        object_schema(
            json!({
                "order_id": uuid_schema(), "order_number": string_schema(), "order_status": ref_schema("OrderStatus"),
                "payment": ref_schema("PaymentSummaryDto"), "razorpay_key_id": nullable_string_schema(),
                "can_retry": boolean_schema(), "expires_at": nullable_string_schema(),
                "refunds": array_schema(ref_schema("RefundDto"))
            }),
            &[
                "order_id",
                "order_number",
                "order_status",
                "payment",
                "can_retry",
                "refunds",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OwnerRefundRequest",
        object_schema(
            json!({
                "amount_paise": integer_schema("int64"), "reason": string_schema()
            }),
            &["reason"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CheckoutRequest",
        object_schema(
            json!({
                "items": array_schema(ref_schema("CartItemInputDto")), "fulfillment_type": ref_schema("FulfillmentType"),
                "schedule_type": ref_schema("ScheduleType"), "scheduled_slot_id": nullable_string_schema(),
                "address_id": nullable_string_schema(), "payment_method": ref_schema("PaymentMethod"),
                "coupon_code": nullable_string_schema(), "clear_cart": boolean_schema()
            }),
            &["items", "fulfillment_type", "payment_method"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CheckoutResponse",
        object_schema(
            json!({
                "order": ref_schema("OrderDetailDto"), "idempotent_replay": boolean_schema()
            }),
            &["order", "idempotent_replay"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RazorpayWebhookEvent",
        json!({
            "type": "object",
            "description": "Razorpay event envelope. The handler verifies the raw signed bytes before dispatch; event shape is treated as opaque.",
            "additionalProperties": true
        }),
    );

    insert_schema(
        &mut schemas,
        "KdsTicketItemDto",
        object_schema(
            json!({
                "id": uuid_schema(), "product_id": uuid_schema(), "product_name": string_schema(),
                "variant_size": string_schema(), "crust_name": string_schema(), "toppings": array_schema(string_schema()),
                "quantity": integer_schema("int32")
            }),
            &[
                "id",
                "product_id",
                "product_name",
                "variant_size",
                "crust_name",
                "quantity",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "KdsTicketDto",
        object_schema(
            json!({
                "id": uuid_schema(), "order_number": string_schema(), "customer_name": string_schema(),
                "customer_phone": nullable_string_schema(), "fulfillment_type": ref_schema("FulfillmentType"),
                "schedule_type": ref_schema("ScheduleType"), "status": ref_schema("OrderStatus"),
                "version": integer_schema("int64"), "is_priority": boolean_schema(),
                "payment_method": ref_schema("PaymentMethod"), "payment_status": ref_schema("PaymentStatus"),
                "total_paise": integer_schema("int64"), "delivery_area": nullable_string_schema(),
                "accepted_at": nullable_string_schema(), "prep_started_at": nullable_string_schema(),
                "ready_at": nullable_string_schema(), "completed_at": nullable_string_schema(),
                "created_at": timestamp_schema(), "items": array_schema(ref_schema("KdsTicketItemDto"))
            }),
            &[
                "id",
                "order_number",
                "customer_name",
                "fulfillment_type",
                "schedule_type",
                "status",
                "version",
                "is_priority",
                "payment_method",
                "payment_status",
                "total_paise",
                "created_at",
                "items",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "KdsTicketsResponse",
        object_schema(
            json!({
                "tickets": array_schema(ref_schema("KdsTicketDto")), "server_now": timestamp_schema(),
                "prep_sla_minutes": integer_schema("int32"), "priority_count": integer_schema("int32")
            }),
            &[
                "tickets",
                "server_now",
                "prep_sla_minutes",
                "priority_count",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "KdsActionRequest",
        object_schema(
            json!({
                "reason": nullable_string_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateOrderPriorityRequest",
        object_schema(
            json!({
                "is_priority": boolean_schema(), "reason": nullable_string_schema()
            }),
            &["is_priority"],
        ),
    );
    insert_schema(
        &mut schemas,
        "KdsTicketActionResponse",
        object_schema(
            json!({
                "ticket": ref_schema("KdsTicketDto"), "server_now": timestamp_schema(),
                "prep_sla_minutes": integer_schema("int32")
            }),
            &["ticket", "server_now", "prep_sla_minutes"],
        ),
    );

    insert_schema(
        &mut schemas,
        "PublicConfigResponse",
        object_schema(
            json!({
                "store_name": string_schema(), "is_accepting_orders": boolean_schema(), "gst_bps": integer_schema("int32"),
                "default_prep_mins": integer_schema("int32"), "timezone": string_schema()
            }),
            &[
                "store_name",
                "is_accepting_orders",
                "gst_bps",
                "default_prep_mins",
                "timezone",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "RestaurantSettingsDto",
        object_schema(
            json!({
                "store_name": string_schema(), "is_accepting_orders": boolean_schema(), "gst_bps": integer_schema("int32"),
                "default_prep_mins": integer_schema("int32"), "timezone": string_schema(), "updated_at": timestamp_schema()
            }),
            &[
                "store_name",
                "is_accepting_orders",
                "gst_bps",
                "default_prep_mins",
                "timezone",
                "updated_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateRestaurantSettingsRequest",
        object_schema(
            json!({
                "store_name": string_schema(), "is_accepting_orders": boolean_schema(), "gst_bps": integer_schema("int32"),
                "default_prep_mins": integer_schema("int32")
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "OwnerDashboardResponse",
        object_schema(
            json!({
                "today_revenue_paise": integer_schema("int64"), "today_order_count": integer_schema("int32"),
                "active_order_count": integer_schema("int32"), "pending_payment_count": integer_schema("int32"),
                "completed_today_count": integer_schema("int32"), "low_stock_count": integer_schema("int32"),
                "low_stock_items": array_schema(ref_schema("InventoryItemDto")),
                "recent_orders": array_schema(ref_schema("OrderSummaryDto")),
                "settings": ref_schema("RestaurantSettingsDto"), "server_now": timestamp_schema()
            }),
            &[
                "today_revenue_paise",
                "today_order_count",
                "active_order_count",
                "pending_payment_count",
                "completed_today_count",
                "low_stock_count",
                "settings",
                "server_now",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "DeliveryZoneDto",
        object_schema(
            json!({
                "id": uuid_schema(), "pincode": string_schema(), "area_name": string_schema(),
                "min_order_paise": integer_schema("int64"), "delivery_fee_paise": integer_schema("int64"),
                "estimated_mins": integer_schema("int32"), "is_active": boolean_schema()
            }),
            &[
                "id",
                "pincode",
                "area_name",
                "min_order_paise",
                "delivery_fee_paise",
                "estimated_mins",
                "is_active",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "DeliveryZoneCheckResponse",
        object_schema(
            json!({
                "pincode": string_schema(), "is_serviceable": boolean_schema(), "zone": ref_schema("DeliveryZoneDto"),
                "message": string_schema()
            }),
            &["pincode", "is_serviceable", "message"],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateDeliveryZoneRequest",
        object_schema(
            json!({
                "pincode": string_schema(), "area_name": string_schema(), "min_order_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "estimated_mins": integer_schema("int32"),
                "is_active": boolean_schema()
            }),
            &[
                "pincode",
                "area_name",
                "min_order_paise",
                "delivery_fee_paise",
                "estimated_mins",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateDeliveryZoneRequest",
        object_schema(
            json!({
                "area_name": string_schema(), "min_order_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "estimated_mins": integer_schema("int32"),
                "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "ScheduledSlotDto",
        object_schema(
            json!({
                "id": uuid_schema(), "slot_date": date_schema(), "fulfillment_type": ref_schema("FulfillmentType"),
                "start_time_ist": string_schema(), "end_time_ist": string_schema(), "cutoff_at": timestamp_schema(),
                "max_capacity": integer_schema("int32"), "reserved_count": integer_schema("int32"),
                "remaining_capacity": integer_schema("int32"), "is_active": boolean_schema(),
                "is_bookable": boolean_schema(), "unavailable_reason": nullable_string_schema()
            }),
            &[
                "id",
                "slot_date",
                "fulfillment_type",
                "start_time_ist",
                "end_time_ist",
                "cutoff_at",
                "max_capacity",
                "reserved_count",
                "remaining_capacity",
                "is_active",
                "is_bookable",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "AvailableSlotsResponse",
        object_schema(
            json!({
                "date": date_schema(), "fulfillment_type": ref_schema("FulfillmentType"), "timezone": string_schema(),
                "server_now": timestamp_schema(), "slots": array_schema(ref_schema("ScheduledSlotDto"))
            }),
            &[
                "date",
                "fulfillment_type",
                "timezone",
                "server_now",
                "slots",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateScheduledSlotRequest",
        object_schema(
            json!({
                "slot_date": date_schema(), "fulfillment_type": ref_schema("FulfillmentType"),
                "start_time_ist": string_schema(), "end_time_ist": string_schema(), "cutoff_at": timestamp_schema(),
                "cutoff_minutes_before_start": integer_schema("int32"), "max_capacity": integer_schema("int32"),
                "is_active": boolean_schema()
            }),
            &[
                "slot_date",
                "fulfillment_type",
                "start_time_ist",
                "end_time_ist",
                "max_capacity",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateScheduledSlotRequest",
        object_schema(
            json!({
                "cutoff_at": timestamp_schema(), "cutoff_minutes_before_start": integer_schema("int32"),
                "max_capacity": integer_schema("int32"), "is_active": boolean_schema()
            }),
            &[],
        ),
    );

    insert_schema(
        &mut schemas,
        "IngredientUnit",
        enum_schema(&["GRAMS", "ML", "UNITS"]),
    );
    insert_schema(
        &mut schemas,
        "InventoryLedgerReason",
        enum_schema(&[
            "RESTOCK",
            "RESERVE",
            "COMMIT",
            "RELEASE",
            "EXPIRE_RELEASE",
            "CANCEL_RESTORE",
            "MANUAL_ADJUST",
        ]),
    );
    insert_schema(
        &mut schemas,
        "InventoryItemDto",
        object_schema(
            json!({
                "ingredient_id": uuid_schema(), "name": string_schema(), "unit": ref_schema("IngredientUnit"),
                "low_stock_threshold": integer_schema("int64"), "is_active": boolean_schema(),
                "on_hand_qty": integer_schema("int64"), "reserved_qty": integer_schema("int64"),
                "available_qty": integer_schema("int64"), "is_low_stock": boolean_schema(),
                "updated_at": timestamp_schema()
            }),
            &[
                "ingredient_id",
                "name",
                "unit",
                "low_stock_threshold",
                "is_active",
                "on_hand_qty",
                "reserved_qty",
                "available_qty",
                "is_low_stock",
                "updated_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "InventoryLedgerEntryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "ingredient_id": uuid_schema(), "ingredient_name": string_schema(),
                "unit": ref_schema("IngredientUnit"), "order_id": nullable_string_schema(),
                "operation_id": string_schema(), "delta_on_hand": integer_schema("int64"),
                "delta_reserved": integer_schema("int64"), "reason": ref_schema("InventoryLedgerReason"),
                "actor_user_id": nullable_string_schema(), "created_at": timestamp_schema()
            }),
            &[
                "id",
                "ingredient_id",
                "ingredient_name",
                "unit",
                "operation_id",
                "delta_on_hand",
                "delta_reserved",
                "reason",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CreateIngredientRequest",
        object_schema(
            json!({
                "name": string_schema(), "unit": ref_schema("IngredientUnit"),
                "low_stock_threshold": integer_schema("int64"), "initial_stock_qty": integer_schema("int64"),
                "is_active": boolean_schema()
            }),
            &["name", "unit", "low_stock_threshold", "initial_stock_qty"],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateIngredientRequest",
        object_schema(
            json!({
                "name": string_schema(), "unit": ref_schema("IngredientUnit"),
                "low_stock_threshold": integer_schema("int64"), "is_active": boolean_schema()
            }),
            &[],
        ),
    );
    insert_schema(
        &mut schemas,
        "AdjustInventoryRequest",
        object_schema(
            json!({
                "ingredient_id": uuid_schema(), "operation_id": string_schema(), "delta_qty": integer_schema("int64"),
                "reason": ref_schema("InventoryLedgerReason")
            }),
            &["ingredient_id", "operation_id", "delta_qty", "reason"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RecipeTargetType",
        enum_schema(&["VARIANT", "CRUST", "TOPPING"]),
    );
    insert_schema(
        &mut schemas,
        "RecipeIngredientLineRequest",
        object_schema(
            json!({
                "ingredient_id": uuid_schema(), "quantity": integer_schema("int32")
            }),
            &["ingredient_id", "quantity"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RecipeIngredientLineDto",
        object_schema(
            json!({
                "id": uuid_schema(), "ingredient_id": uuid_schema(), "ingredient_name": string_schema(),
                "unit": ref_schema("IngredientUnit"), "quantity": integer_schema("int32")
            }),
            &["id", "ingredient_id", "ingredient_name", "unit", "quantity"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RecipeBindingDto",
        object_schema(
            json!({
                "target_type": ref_schema("RecipeTargetType"), "target_id": string_schema(),
                "target_label": string_schema(), "ingredients": array_schema(ref_schema("RecipeIngredientLineDto"))
            }),
            &["target_type", "target_id", "target_label", "ingredients"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RecipesOverviewResponse",
        object_schema(
            json!({
                "variants": array_schema(ref_schema("RecipeBindingDto")),
                "crusts": array_schema(ref_schema("RecipeBindingDto")),
                "toppings": array_schema(ref_schema("RecipeBindingDto"))
            }),
            &["variants", "crusts", "toppings"],
        ),
    );
    insert_schema(
        &mut schemas,
        "PutRecipeRequest",
        object_schema(
            json!({
                "target_type": ref_schema("RecipeTargetType"), "target_id": uuid_schema(),
                "ingredients": array_schema(ref_schema("RecipeIngredientLineRequest"))
            }),
            &["target_type", "target_id", "ingredients"],
        ),
    );
    insert_schema(
        &mut schemas,
        "NotificationDeliveryStatus",
        enum_schema(&["PENDING", "SENT_WS", "SYNCED", "FAILED"]),
    );
    insert_schema(
        &mut schemas,
        "NotificationInboxItemDto",
        object_schema(
            json!({
                "id": uuid_schema(), "event_id": string_schema(), "title": string_schema(), "body": string_schema(),
                "category": string_schema(), "reference_id": nullable_string_schema(), "is_read": boolean_schema(),
                "delivery_status": ref_schema("NotificationDeliveryStatus"), "created_at": timestamp_schema()
            }),
            &[
                "id",
                "event_id",
                "title",
                "body",
                "category",
                "is_read",
                "delivery_status",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "NotificationInboxResponse",
        object_schema(
            json!({
                "notifications": array_schema(ref_schema("NotificationInboxItemDto")),
                "unread_count": integer_schema("int64"), "server_now": timestamp_schema()
            }),
            &["notifications", "unread_count", "server_now"],
        ),
    );
    insert_schema(
        &mut schemas,
        "MarkNotificationReadResponse",
        object_schema(
            json!({
                "notification": ref_schema("NotificationInboxItemDto"), "unread_count": integer_schema("int64")
            }),
            &["notification", "unread_count"],
        ),
    );
    insert_schema(
        &mut schemas,
        "MarkAllNotificationsReadResponse",
        object_schema(
            json!({
                "marked_count": integer_schema("int64"), "unread_count": integer_schema("int64")
            }),
            &["marked_count", "unread_count"],
        ),
    );
    insert_schema(
        &mut schemas,
        "NotificationPreferencesDto",
        object_schema(
            json!({
                "user_id": uuid_schema(), "order_updates": boolean_schema(), "promo_alerts": boolean_schema(),
                "kds_sound_enabled": boolean_schema(), "updated_at": timestamp_schema()
            }),
            &[
                "user_id",
                "order_updates",
                "promo_alerts",
                "kds_sound_enabled",
                "updated_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "UpdateNotificationPreferencesRequest",
        object_schema(
            json!({
                "order_updates": boolean_schema(), "promo_alerts": boolean_schema(), "kds_sound_enabled": boolean_schema()
            }),
            &[],
        ),
    );

    insert_schema(
        &mut schemas,
        "DailySalesBucketDto",
        object_schema(
            json!({
                "date": date_schema(), "order_count": integer_schema("int32"), "gross_sales_paise": integer_schema("int64"),
                "refunded_paise": integer_schema("int64"), "net_sales_paise": integer_schema("int64"),
                "tax_paise": integer_schema("int64")
            }),
            &[
                "date",
                "order_count",
                "gross_sales_paise",
                "refunded_paise",
                "net_sales_paise",
                "tax_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "TopSellingProductDto",
        object_schema(
            json!({
                "product_id": uuid_schema(), "product_name": string_schema(), "quantity_sold": integer_schema("int32"),
                "gross_revenue_paise": integer_schema("int64")
            }),
            &[
                "product_id",
                "product_name",
                "quantity_sold",
                "gross_revenue_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "CouponRoiDto",
        object_schema(
            json!({
                "coupon_id": uuid_schema(), "code": string_schema(), "discount_type": ref_schema("DiscountType"),
                "discount_value": integer_schema("int64"), "max_discount_paise": integer_schema("int64"),
                "redemption_count": integer_schema("int32"), "total_discount_paise": integer_schema("int64"),
                "gross_order_revenue_paise": integer_schema("int64"), "net_order_revenue_paise": integer_schema("int64")
            }),
            &[
                "coupon_id",
                "code",
                "discount_type",
                "discount_value",
                "redemption_count",
                "total_discount_paise",
                "gross_order_revenue_paise",
                "net_order_revenue_paise",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "SalesReportResponse",
        object_schema(
            json!({
                "start_date": date_schema(), "end_date": date_schema(), "timezone": string_schema(),
                "order_count": integer_schema("int32"), "cancelled_order_count": integer_schema("int32"),
                "subtotal_paise": integer_schema("int64"), "discount_paise": integer_schema("int64"),
                "delivery_fee_paise": integer_schema("int64"), "tax_paise": integer_schema("int64"),
                "cgst_paise": integer_schema("int64"), "sgst_paise": integer_schema("int64"),
                "gross_sales_paise": integer_schema("int64"), "refunded_paise": integer_schema("int64"),
                "pending_refunds_paise": integer_schema("int64"), "net_sales_paise": integer_schema("int64"),
                "daily_breakdown": array_schema(ref_schema("DailySalesBucketDto")),
                "top_products": array_schema(ref_schema("TopSellingProductDto")),
                "coupon_performance": array_schema(ref_schema("CouponRoiDto")), "server_now": timestamp_schema()
            }),
            &[
                "start_date",
                "end_date",
                "timezone",
                "order_count",
                "cancelled_order_count",
                "subtotal_paise",
                "discount_paise",
                "delivery_fee_paise",
                "tax_paise",
                "cgst_paise",
                "sgst_paise",
                "gross_sales_paise",
                "refunded_paise",
                "pending_refunds_paise",
                "net_sales_paise",
                "server_now",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OperationalStockMovementDto",
        object_schema(
            json!({
                "ingredient_id": uuid_schema(), "ingredient_name": string_schema(), "unit": ref_schema("IngredientUnit"),
                "restocked_qty": integer_schema("int64"), "consumed_qty": integer_schema("int64"),
                "restored_qty": integer_schema("int64"), "wastage_qty": integer_schema("int64")
            }),
            &[
                "ingredient_id",
                "ingredient_name",
                "unit",
                "restocked_qty",
                "consumed_qty",
                "restored_qty",
                "wastage_qty",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "OperationsReportResponse",
        object_schema(
            json!({
                "start_date": date_schema(), "end_date": date_schema(), "timezone": string_schema(),
                "prep_sla_minutes": integer_schema("int32"), "total_orders": integer_schema("int32"),
                "completed_orders": integer_schema("int32"), "cancelled_orders": integer_schema("int32"),
                "expired_orders": integer_schema("int32"), "delivery_orders": integer_schema("int32"),
                "pickup_orders": integer_schema("int32"), "scheduled_orders": integer_schema("int32"),
                "measured_prep_orders": integer_schema("int32"), "avg_prep_minutes": number_schema(),
                "max_prep_minutes": number_schema(), "avg_completion_minutes": number_schema(),
                "sla_breached_count": integer_schema("int32"), "sla_compliance_percent": number_schema(),
                "restocked_units": integer_schema("int64"), "consumed_units": integer_schema("int64"),
                "restored_units": integer_schema("int64"), "wastage_units": integer_schema("int64"),
                "stock_movements": array_schema(ref_schema("OperationalStockMovementDto")),
                "low_stock_items": array_schema(ref_schema("InventoryItemDto")), "server_now": timestamp_schema()
            }),
            &[
                "start_date",
                "end_date",
                "timezone",
                "prep_sla_minutes",
                "total_orders",
                "completed_orders",
                "cancelled_orders",
                "expired_orders",
                "delivery_orders",
                "pickup_orders",
                "scheduled_orders",
                "measured_prep_orders",
                "avg_prep_minutes",
                "max_prep_minutes",
                "avg_completion_minutes",
                "sla_breached_count",
                "sla_compliance_percent",
                "restocked_units",
                "consumed_units",
                "restored_units",
                "wastage_units",
                "server_now",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "AuditLogEntryDto",
        object_schema(
            json!({
                "id": uuid_schema(), "actor_user_id": nullable_string_schema(), "actor_email": nullable_string_schema(),
                "actor_name": nullable_string_schema(), "actor_role": string_schema(), "action": string_schema(),
                "entity_type": string_schema(), "entity_id": string_schema(), "before_json": nullable_string_schema(),
                "after_json": nullable_string_schema(), "correlation_id": string_schema(),
                "ip_address": nullable_string_schema(), "created_at": timestamp_schema()
            }),
            &[
                "id",
                "actor_role",
                "action",
                "entity_type",
                "entity_id",
                "correlation_id",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "AuditLogsResponse",
        object_schema(
            json!({
                "entries": array_schema(ref_schema("AuditLogEntryDto")), "next_cursor": nullable_string_schema(),
                "server_now": timestamp_schema()
            }),
            &["entries", "server_now"],
        ),
    );
    insert_schema(
        &mut schemas,
        "RealtimeEventDto",
        object_schema(
            json!({
                "event_id": string_schema(), "stream_seq": integer_schema("int64"), "event_type": string_schema(),
                "aggregate_type": string_schema(), "aggregate_id": string_schema(),
                "aggregate_version": integer_schema("int64"), "payload": { "type": "object", "additionalProperties": true },
                "sequenced_at": nullable_string_schema(), "created_at": timestamp_schema()
            }),
            &[
                "event_id",
                "stream_seq",
                "event_type",
                "aggregate_type",
                "aggregate_id",
                "aggregate_version",
                "payload",
                "created_at",
            ],
        ),
    );
    insert_schema(
        &mut schemas,
        "EventsReplayResponse",
        object_schema(
            json!({
                "events": array_schema(ref_schema("RealtimeEventDto")), "server_high_water_seq": integer_schema("int64"),
                "has_more": boolean_schema(), "server_now": timestamp_schema()
            }),
            &["events", "server_high_water_seq", "has_more", "server_now"],
        ),
    );
    insert_schema(
        &mut schemas,
        "WsEventsFrame",
        object_schema(
            json!({
                "type": enum_schema(&["EVENTS", "HEARTBEAT"]),
                "events": array_schema(ref_schema("RealtimeEventDto")),
                "server_high_water_seq": integer_schema("int64"), "server_now": timestamp_schema(),
                "resumed_from_seq": integer_schema("int64")
            }),
            &["type", "server_high_water_seq", "server_now"],
        ),
    );

    json!({
        "securitySchemes": {
            "BearerAuth": { "type": "http", "scheme": "bearer", "bearerFormat": "JWT" }
        },
        "schemas": schemas
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AuthMode {
    Public,
    Bearer,
    WebhookSignature,
    WsTicketOrBearer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ParamKind {
    Path,
    Query,
    Header,
}

#[derive(Clone, Copy, Debug)]
enum ParamSchema {
    Uuid,
    I64,
    Bool,
    Text,
    Date,
}

#[derive(Clone, Debug)]
struct Parameter {
    name: &'static str,
    kind: ParamKind,
    required: bool,
    description: &'static str,
    schema: ParamSchema,
}

#[derive(Clone, Debug)]
struct RequestBody {
    schema: &'static str,
    required: bool,
    description: &'static str,
}

#[derive(Clone, Debug)]
struct Response {
    status: u16,
    schema: Option<&'static str>,
    content_type: &'static str,
    description: &'static str,
    etag: bool,
}

#[derive(Clone, Debug)]
struct ErrorSpec {
    status: u16,
    codes: &'static [&'static str],
    schema: &'static str,
    description: &'static str,
}

#[derive(Clone, Debug)]
struct Operation {
    path: &'static str,
    method: &'static str,
    summary: &'static str,
    tag: &'static str,
    description: &'static str,
    auth: AuthMode,
    permission: Option<&'static str>,
    parameters: Vec<Parameter>,
    request: Option<RequestBody>,
    successes: Vec<Response>,
    errors: Vec<ErrorSpec>,
}

#[allow(clippy::too_many_arguments)]
fn operation(
    path: &'static str,
    method: &'static str,
    summary: &'static str,
    tag: &'static str,
    description: &'static str,
    auth: AuthMode,
    permission: Option<&'static str>,
) -> Operation {
    Operation {
        path,
        method,
        summary,
        tag,
        description,
        auth,
        permission,
        parameters: Vec::new(),
        request: None,
        successes: Vec::new(),
        errors: Vec::new(),
    }
}

fn uuid_param(name: &'static str, description: &'static str) -> Parameter {
    Parameter {
        name,
        kind: ParamKind::Path,
        required: true,
        description,
        schema: ParamSchema::Uuid,
    }
}

fn query_param(
    name: &'static str,
    required: bool,
    description: &'static str,
    schema: ParamSchema,
) -> Parameter {
    Parameter {
        name,
        kind: ParamKind::Query,
        required,
        description,
        schema,
    }
}

fn header_param(
    name: &'static str,
    required: bool,
    description: &'static str,
    schema: ParamSchema,
) -> Parameter {
    Parameter {
        name,
        kind: ParamKind::Header,
        required,
        description,
        schema,
    }
}

fn request(schema: &'static str, required: bool, description: &'static str) -> Option<RequestBody> {
    Some(RequestBody {
        schema,
        required,
        description,
    })
}

fn response(
    status: u16,
    schema: Option<&'static str>,
    content_type: &'static str,
    description: &'static str,
) -> Response {
    Response {
        status,
        schema,
        content_type,
        description,
        etag: false,
    }
}

fn etag_response(
    status: u16,
    schema: &'static str,
    content_type: &'static str,
    description: &'static str,
) -> Response {
    Response {
        status,
        schema: Some(schema),
        content_type,
        description,
        etag: true,
    }
}

fn error(status: u16, codes: &'static [&'static str], description: &'static str) -> ErrorSpec {
    ErrorSpec {
        status,
        codes,
        schema: "ApiErrorEnvelope",
        description,
    }
}

fn param_schema(schema: ParamSchema) -> Value {
    match schema {
        ParamSchema::Uuid => uuid_schema(),
        ParamSchema::I64 => integer_schema("int64"),
        ParamSchema::Bool => boolean_schema(),
        ParamSchema::Text => string_schema(),
        ParamSchema::Date => date_schema(),
    }
}

fn parameter_json(parameter: &Parameter) -> Value {
    json!({
        "name": parameter.name,
        "in": match parameter.kind {
            ParamKind::Path => "path",
            ParamKind::Query => "query",
            ParamKind::Header => "header",
        },
        "required": parameter.required,
        "description": parameter.description,
        "schema": param_schema(parameter.schema)
    })
}

fn response_json(response: &Response) -> Value {
    let mut value = json!({ "description": response.description });
    if let Some(schema) = response.schema {
        value["content"] = json!({
            response.content_type: { "schema": ref_schema(schema) }
        });
    }
    if response.etag {
        value["headers"] = json!({
            "ETag": {
                "description": "Strong quoted cart version.",
                "required": true,
                "schema": string_schema()
            }
        });
    }
    value
}

fn error_json(error: &ErrorSpec) -> Value {
    json!({
        "description": error.description,
        "content": { "application/json": { "schema": ref_schema(error.schema) } },
        "x-pizzora-error-codes": error.codes
    })
}

fn operation_json(operation: &Operation) -> Value {
    let security = match operation.auth {
        AuthMode::Bearer => json!([{ "BearerAuth": [] }]),
        AuthMode::Public | AuthMode::WebhookSignature => json!([]),
        AuthMode::WsTicketOrBearer => json!([{ "BearerAuth": [] }]),
    };
    let auth_name = match operation.auth {
        AuthMode::Public => "PUBLIC",
        AuthMode::Bearer => "BEARER",
        AuthMode::WebhookSignature => "WEBHOOK_SIGNATURE",
        AuthMode::WsTicketOrBearer => "WS_TICKET_OR_BEARER",
    };

    let mut responses: Map<String, Value> = operation
        .successes
        .iter()
        .map(|r| (r.status.to_string(), response_json(r)))
        .collect();
    responses.extend(
        operation
            .errors
            .iter()
            .map(|e| (e.status.to_string(), error_json(e))),
    );

    let mut value = json!({
        "summary": operation.summary,
        "description": operation.description,
        "tags": [operation.tag],
        "security": security,
        "x-pizzora-auth": auth_name,
        "x-pizzora-permission": operation.permission,
        "responses": responses
    });

    if !operation.parameters.is_empty() {
        value["parameters"] =
            Value::Array(operation.parameters.iter().map(parameter_json).collect());
    }
    if let Some(body) = &operation.request {
        value["requestBody"] = json!({
            "required": body.required,
            "description": body.description,
            "content": { "application/json": { "schema": ref_schema(body.schema) } }
        });
    }
    if operation.path == "/ws/v1/events" && operation.method == "GET" {
        value["x-pizzora-websocket"] = json!({
            "contract": "docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md",
            "contract_version": "1.0.0",
            "protocol": "websocket",
            "auth_modes": ["SINGLE_USE_TICKET_QUERY", "BEARER_ACCESS_TOKEN"],
            "handshake_query": { "ticket": "optional", "since_seq": "optional" },
            "upgrade_success": { "status": 101, "description": "WebSocket protocol upgrade accepted." },
            "upgrade_failure_statuses": [401, 426],
            "server_to_client_frames": { "$ref": "#/components/schemas/WsEventsFrame" },
            "replay_page_limit": 100,
            "close_codes": { "POLICY": 1008 }
        });
    }
    value
}

fn operations() -> Vec<Operation> {
    let mut ops = Vec::new();

    let mut op = operation(
        "/api/v1/health/live",
        "GET",
        "API process liveness probe",
        "Health",
        "Returns process liveness without requiring dependency checks.",
        AuthMode::Public,
        None,
    );
    op.successes.push(response(
        200,
        Some("HealthReadinessResponse"),
        "application/json",
        "Process is live.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/health/ready", "GET", "Dependency readiness probe (Postgres required; Redis & MinIO optional unless REDIS_REQUIRED=true)", "Health",
        "Evaluates PostgreSQL and the configured optional dependencies.", AuthMode::Public, None);
    op.successes.push(response(
        200,
        Some("HealthReadinessResponse"),
        "application/json",
        "All required dependencies are healthy.",
    ));
    op.successes.push(response(
        503,
        Some("HealthReadinessResponse"),
        "application/json",
        "A required dependency is unhealthy.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/openapi.json",
        "GET",
        "OpenAPI 3.1 specification document",
        "Docs",
        "Returns the machine-readable API contract.",
        AuthMode::Public,
        None,
    );
    op.successes.push(response(
        200,
        Some("OpenApiDocument"),
        "application/json",
        "OpenAPI document.",
    ));
    ops.push(op);

    let mut op = operation("/metrics", "GET", "Prometheus text exposition metrics", "Ops",
        "Returns the current Prometheus scrape. Exposure policy remains governed by M6-OPS-T03 and is not changed by this documentation.", AuthMode::Public, None);
    op.successes.push(response(
        200,
        Some("PrometheusMetricText"),
        "text/plain; version=0.0.4; charset=utf-8",
        "Prometheus exposition.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/register",
        "POST",
        "Register customer account and queue verification email",
        "Auth",
        "Creates a customer account and queues verification email delivery.",
        AuthMode::Public,
        None,
    );
    op.request = request("RegisterRequest", true, "Customer registration payload.");
    op.successes.push(response(
        201,
        Some("MessageResponse"),
        "application/json",
        "Account created and verification email queued.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_EMAIL",
            "INVALID_NAME",
            "INVALID_PHONE",
            "WEAK_PASSWORD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Registration validation failed.",
    ));
    op.errors.push(error(
        409,
        &["EMAIL_ALREADY_EXISTS"],
        "Email is already registered.",
    ));
    op.errors.push(error(
        429,
        &["RATE_LIMITED"],
        "Registration rate limit exceeded.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/verify-email",
        "POST",
        "Verify email address using single-use token",
        "Auth",
        "Marks an account email-verified after validating a single-use token.",
        AuthMode::Public,
        None,
    );
    op.request = request("VerifyEmailRequest", true, "Email verification token.");
    op.successes.push(response(
        200,
        Some("MessageResponse"),
        "application/json",
        "Email verified.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_VERIFY_PAYLOAD",
            "INVALID_OR_EXPIRED_TOKEN",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Verification failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/resend-verification",
        "POST",
        "Resend email verification link",
        "Auth",
        "Queues a new verification email for an existing unverified customer.",
        AuthMode::Public,
        None,
    );
    op.request = request(
        "ResendVerificationRequest",
        true,
        "Email to resend verification for.",
    );
    op.successes.push(response(
        202,
        Some("MessageResponse"),
        "application/json",
        "Verification email queued.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_EMAIL",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Email validation failed.",
    ));
    op.errors
        .push(error(429, &["RATE_LIMITED"], "Resend rate limit exceeded."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/login",
        "POST",
        "Authenticate user with email & password",
        "Auth",
        "Verifies credentials and issues access and refresh tokens.",
        AuthMode::Public,
        None,
    );
    op.request = request("LoginRequest", true, "Login credentials.");
    op.successes.push(response(
        200,
        Some("AuthTokensResponse"),
        "application/json",
        "Authentication succeeded.",
    ));
    op.errors.push(error(
        400,
        &["MALFORMED_REQUEST", "UNSUPPORTED_MEDIA_TYPE"],
        "Login payload is malformed.",
    ));
    op.errors.push(error(
        401,
        &["INVALID_CREDENTIALS", "EMAIL_NOT_VERIFIED"],
        "Credentials are invalid or email is unverified.",
    ));
    op.errors
        .push(error(403, &["ACCOUNT_DISABLED"], "Account is disabled."));
    op.errors
        .push(error(429, &["RATE_LIMITED"], "Login rate limit exceeded."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/refresh",
        "POST",
        "Rotate refresh token and mint fresh JWT access token",
        "Auth",
        "Rotates a valid refresh token and issues a new access token.",
        AuthMode::Public,
        None,
    );
    op.request = request("RefreshTokenRequest", true, "Current refresh token.");
    op.successes.push(response(
        200,
        Some("AuthTokensResponse"),
        "application/json",
        "Tokens refreshed.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_REFRESH_TOKEN",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Refresh token is malformed or invalid.",
    ));
    op.errors.push(error(
        401,
        &["REFRESH_TOKEN_EXPIRED", "REFRESH_TOKEN_REUSED"],
        "Refresh token expired or reuse was detected.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/forgot-password",
        "POST",
        "Request password reset token via outbox email",
        "Auth",
        "Queues a password-reset email without revealing whether the account exists.",
        AuthMode::Public,
        None,
    );
    op.request = request("ForgotPasswordRequest", true, "Account email.");
    op.successes.push(response(
        202,
        Some("MessageResponse"),
        "application/json",
        "Reset request accepted.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_EMAIL",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Email validation failed.",
    ));
    op.errors.push(error(
        429,
        &["RATE_LIMITED"],
        "Password-reset request rate limit exceeded.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/reset-password",
        "POST",
        "Reset password using single-use token",
        "Auth",
        "Consumes a single-use password-reset token and updates the password.",
        AuthMode::Public,
        None,
    );
    op.request = request(
        "ResetPasswordRequest",
        true,
        "Reset token and new password.",
    );
    op.successes.push(response(
        200,
        Some("MessageResponse"),
        "application/json",
        "Password reset.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_OR_EXPIRED_TOKEN",
            "WEAK_PASSWORD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Reset validation failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/logout",
        "POST",
        "Revoke active session",
        "Auth",
        "Revokes the session associated with the presented bearer access token.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("MessageResponse"),
        "application/json",
        "Session revoked.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed or session is no longer active.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/auth/ws-ticket",
        "POST",
        "Mint single-use short-lived WebSocket connection ticket",
        "Auth",
        "Issues a hashed-at-rest opaque ticket for one WebSocket connection.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("WsTicketResponse"),
        "application/json",
        "WebSocket ticket minted.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/me",
        "GET",
        "Get authenticated user profile",
        "Users",
        "Returns the authenticated principal's profile.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("UserProfileDto"),
        "application/json",
        "Profile returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/me",
        "PATCH",
        "Update authenticated user profile",
        "Users",
        "Updates full name and phone for the authenticated principal.",
        AuthMode::Bearer,
        None,
    );
    op.request = request("UpdateProfileRequest", true, "Profile update payload.");
    op.successes.push(response(
        200,
        Some("UserProfileDto"),
        "application/json",
        "Profile updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_NAME",
            "INVALID_PHONE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Profile validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/me/addresses",
        "GET",
        "List authenticated customer delivery addresses",
        "Users",
        "Lists addresses owned by the authenticated customer.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("AddressDto"),
        "application/json",
        "Addresses returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/me/addresses",
        "POST",
        "Create delivery address",
        "Users",
        "Creates an address for the authenticated customer.",
        AuthMode::Bearer,
        None,
    );
    op.request = request("UpsertAddressRequest", true, "Address payload.");
    op.successes.push(response(
        201,
        Some("AddressDto"),
        "application/json",
        "Address created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_ADDRESS",
            "INVALID_PINCODE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Address validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/me/addresses/{id}",
        "PATCH",
        "Update authenticated customer delivery address",
        "Users",
        "Updates an address only when it is owned by the authenticated customer.",
        AuthMode::Bearer,
        None,
    );
    op.parameters
        .push(uuid_param("id", "Address UUID owned by the caller."));
    op.request = request("UpsertAddressRequest", true, "Address replacement payload.");
    op.successes.push(response(
        200,
        Some("AddressDto"),
        "application/json",
        "Address updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_ADDRESS",
            "INVALID_PINCODE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Address validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        404,
        &["ADDRESS_NOT_FOUND"],
        "Address was not found for the current user.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/me/addresses/{id}", "DELETE", "Delete authenticated customer delivery address", "Users",
        "Deletes an address only when it is owned by the authenticated customer and restores a default if needed.", AuthMode::Bearer, None);
    op.parameters
        .push(uuid_param("id", "Address UUID owned by the caller."));
    op.successes
        .push(response(204, None, "application/json", "Address deleted."));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Address UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        404,
        &["ADDRESS_NOT_FOUND"],
        "Address was not found for the current user.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/staff",
        "GET",
        "List staff accounts (Owner)",
        "Users",
        "Lists all staff accounts.",
        AuthMode::Bearer,
        Some("owner:staff_manage"),
    );
    op.successes.push(response(
        200,
        Some("StaffMemberDto"),
        "application/json",
        "Staff accounts returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:staff_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/staff",
        "POST",
        "Create kitchen or owner staff user (Owner)",
        "Users",
        "Creates a staff account with an audited owner context.",
        AuthMode::Bearer,
        Some("owner:staff_manage"),
    );
    op.request = request("CreateStaffRequest", true, "Staff creation payload.");
    op.successes.push(response(
        201,
        Some("StaffMemberDto"),
        "application/json",
        "Staff account created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_OWNER_EMAIL",
            "INVALID_OWNER_NAME",
            "INVALID_PHONE",
            "INVALID_EMPLOYEE_CODE",
            "INVALID_STAFF_ROLE",
            "WEAK_OWNER_PASSWORD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Staff creation validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:staff_manage.",
    ));
    op.errors.push(error(
        409,
        &["EMAIL_ALREADY_EXISTS", "EMPLOYEE_CODE_EXISTS"],
        "Staff email or employee code already exists.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/staff/{userId}",
        "PATCH",
        "Update staff account (Owner)",
        "Users",
        "Updates role, profile fields, or active state; last-active-owner removal is protected.",
        AuthMode::Bearer,
        Some("owner:staff_manage"),
    );
    op.parameters
        .push(uuid_param("userId", "Target staff user UUID."));
    op.request = request("UpdateStaffRequest", true, "Staff update payload.");
    op.successes.push(response(
        200,
        Some("StaffMemberDto"),
        "application/json",
        "Staff account updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_STAFF_ROLE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Staff update validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:staff_manage.",
    ));
    op.errors.push(error(
        404,
        &["STAFF_NOT_FOUND"],
        "Staff member was not found.",
    ));
    op.errors.push(error(
        409,
        &["LAST_OWNER_PROTECTED"],
        "Cannot deactivate or demote the last active owner.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/config/public",
        "GET",
        "Public store status, name, GST bps, and prep SLA",
        "Config",
        "Returns non-secret public restaurant configuration.",
        AuthMode::Public,
        None,
    );
    op.successes.push(response(
        200,
        Some("PublicConfigResponse"),
        "application/json",
        "Public configuration returned.",
    ));
    op.errors.push(error(
        500,
        &["INTERNAL_ERROR"],
        "Configuration lookup failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/delivery-zones/check",
        "GET",
        "Check pincode delivery serviceability",
        "Zones",
        "Checks whether a pincode is serviceable and returns the matching public zone.",
        AuthMode::Public,
        None,
    );
    op.parameters.push(query_param(
        "pincode",
        false,
        "Six-digit pincode to check.",
        ParamSchema::Text,
    ));
    op.successes.push(response(
        200,
        Some("DeliveryZoneCheckResponse"),
        "application/json",
        "Serviceability result returned.",
    ));
    op.errors
        .push(error(500, &["INTERNAL_ERROR"], "Zone lookup failed."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/slots",
        "GET",
        "List active scheduled time slots for an Asia/Kolkata date",
        "Slots",
        "Lists bookable slots for a date and fulfillment type.",
        AuthMode::Public,
        None,
    );
    op.parameters.push(query_param(
        "type",
        false,
        "Fulfillment type filter; defaults to DELIVERY.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "fulfillment_type",
        false,
        "Legacy alias for type.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "date",
        false,
        "Asia/Kolkata date.",
        ParamSchema::Date,
    ));
    op.successes.push(response(
        200,
        Some("AvailableSlotsResponse"),
        "application/json",
        "Slots returned.",
    ));
    op.errors.push(error(
        400,
        &["INVALID_FULFILLMENT_TYPE", "INVALID_DATE", "INVALID_TIME"],
        "Slot query validation failed.",
    ));
    op.errors
        .push(error(500, &["INTERNAL_ERROR"], "Slot lookup failed."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/catalog/categories",
        "GET",
        "List active menu categories",
        "Catalog",
        "Lists public, active categories.",
        AuthMode::Public,
        None,
    );
    op.successes.push(response(
        200,
        Some("CategoryDto"),
        "application/json",
        "Categories returned.",
    ));
    op.errors
        .push(error(500, &["INTERNAL_ERROR"], "Category lookup failed."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/catalog/menu",
        "GET",
        "Fetch full active public pizza menu, variants, crusts, toppings, and active images",
        "Catalog",
        "Returns the public menu and Phase 8 modifier options.",
        AuthMode::Public,
        None,
    );
    op.successes.push(response(
        200,
        Some("PublicMenuResponse"),
        "application/json",
        "Public menu returned.",
    ));
    op.errors
        .push(error(500, &["INTERNAL_ERROR"], "Menu lookup failed."));
    ops.push(op);

    let mut op = operation("/api/v1/cart", "GET", "Fetch authenticated customer relational cart with live catalog validation", "Cart",
        "Returns the customer's cart with monotonic version and per-line signatures; a strong quoted ETag is attached.", AuthMode::Bearer, Some("cart:manage"));
    op.successes.push(etag_response(
        200,
        "CartResponseDto",
        "application/json",
        "Current cart returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks cart:manage.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/cart", "PUT", "Replace authenticated customer cart items and toppings", "Cart",
        "Replaces the cart. Optional If-Match carries a strong cart-version precondition; stale versions return 409 with the fresh cart embedded. The response is a fresh cart plus the additive mutation object and a new ETag.", AuthMode::Bearer, Some("cart:manage"));
    op.parameters.push(header_param(
        "If-Match",
        false,
        "Strong quoted cart version from a prior GET/PUT ETag; optional during adoption.",
        ParamSchema::Text,
    ));
    op.request = request("ReplaceCartRequest", true, "Replacement cart lines.");
    op.successes.push(etag_response(
        200,
        "ReplaceCartResponse",
        "application/json",
        "Cart replaced; mutation metadata included.",
    ));
    op.errors.push(error(
        400,
        &[
            "CART_VERSION_INVALID",
            "EMPTY_CART",
            "INVALID_QUANTITY",
            "MAX_CART_LINES_EXCEEDED",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Cart replacement validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks cart:manage.",
    ));
    op.errors.push(error(
        409,
        &["CART_VERSION_CONFLICT"],
        "Cart version conflict; fresh cart embedded.",
    ));
    op.errors.push(ErrorSpec {
        status: 409,
        codes: &["CART_VERSION_CONFLICT"],
        schema: "CartVersionConflict",
        description: "Stale If-Match precondition; fresh cart embedded and zero residue.",
    });
    op.errors.push(error(
        422,
        &[
            "PRODUCT_UNAVAILABLE",
            "VARIANT_UNAVAILABLE",
            "CRUST_UNAVAILABLE",
            "TOPPING_UNAVAILABLE",
            "CHEESE_UNAVAILABLE",
            "SAUCE_UNAVAILABLE",
            "STANDARD_TOPPING_UNAVAILABLE",
            "HALF_AND_HALF_UNAVAILABLE",
        ],
        "Cart lines are unavailable.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/cart/validate",
        "POST",
        "Validate local offline cart items against server catalog and prices",
        "Cart",
        "Validates input without persisting a cart and returns the canonical resolved cart view.",
        AuthMode::Bearer,
        Some("cart:manage"),
    );
    op.request = request("ValidateCartRequest", true, "Cart items to validate.");
    op.successes.push(response(
        200,
        Some("CartResponseDto"),
        "application/json",
        "Validation result returned.",
    ));
    op.errors.push(error(
        400,
        &["EMPTY_CART", "MALFORMED_REQUEST", "UNSUPPORTED_MEDIA_TYPE"],
        "Validation request failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks cart:manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/coupons/available",
        "GET",
        "List active non-expired coupons with customer usage limits and eligibility",
        "Coupons",
        "Returns coupons visible to the caller, with optional subtotal-based estimates.",
        AuthMode::Bearer,
        Some("cart:manage"),
    );
    op.parameters.push(query_param(
        "subtotal_paise",
        false,
        "Optional subtotal used for eligibility/estimated discount.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("AvailableCouponsResponse"),
        "application/json",
        "Available coupons returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks cart:manage.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/pricing/quote", "POST", "Compute authoritative integer-paise price breakdown", "Pricing",
        "Computes an authoritative quote. UD-10 attaches a stateless signed QuoteIdentityDto to every 200 response.", AuthMode::Bearer, Some("cart:manage"));
    op.request = request("PricingQuoteRequest", true, "Items and quote context.");
    op.successes.push(response(
        200,
        Some("PricingQuoteResponse"),
        "application/json",
        "Pricing quote returned.",
    ));
    op.errors.push(error(
        400,
        &[
            "EMPTY_CART",
            "INVALID_SUBTOTAL",
            "INVALID_COUPON_CODE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Quote validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks cart:manage.",
    ));
    op.errors.push(error(
        422,
        &["CART_ITEMS_UNAVAILABLE", "DELIVERY_MIN_ORDER_NOT_MET"],
        "Quote cannot be fulfilled for the supplied items/context.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/checkout", "POST", "Create transactional order, reservations, payment attempt, and outbox event (requires Idempotency-Key)", "Checkout",
        "Creates an order atomically. A valid optional X-Quote-Token is verified after idempotency replay and before writes; stale tokens return 409 with a fresh quote and no residue. First success is 201; idempotent replay is 200.", AuthMode::Bearer, Some("checkout:create"));
    op.parameters.push(header_param(
        "Idempotency-Key",
        true,
        "Idempotency key for checkout submission.",
        ParamSchema::Text,
    ));
    op.parameters.push(header_param(
        "X-Quote-Token",
        false,
        "Opaque qz1 quote identity issued by /api/v1/pricing/quote.",
        ParamSchema::Text,
    ));
    op.request = request("CheckoutRequest", true, "Checkout request.");
    op.successes.push(response(
        200,
        Some("CheckoutResponse"),
        "application/json",
        "Idempotent replay of a prior successful checkout.",
    ));
    op.successes.push(response(
        201,
        Some("CheckoutResponse"),
        "application/json",
        "Order and payment attempt created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_IDEMPOTENCY_KEY",
            "QUOTE_INVALID",
            "EMPTY_CART",
            "INVALID_ADDRESS",
            "SCHEDULED_SLOT_REQUIRED",
            "UNEXPECTED_SCHEDULED_SLOT",
            "STORE_CLOSED",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Checkout validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks checkout:create.",
    ));
    op.errors.push(error(
        409,
        &["IDEMPOTENCY_KEY_CONFLICT", "QUOTE_STALE"],
        "Idempotency conflict or stale quote.",
    ));
    op.errors.push(ErrorSpec {
        status: 409,
        codes: &["QUOTE_STALE"],
        schema: "QuoteStaleConflict",
        description: "Quote token is expired or mismatched; fresh quote embedded and no residue.",
    });
    op.errors.push(error(
        422,
        &[
            "CART_ITEMS_UNAVAILABLE",
            "DELIVERY_MIN_ORDER_NOT_MET",
            "SLOT_UNAVAILABLE",
            "SLOT_CUTOFF_PASSED",
            "SLOT_FULL",
            "INSUFFICIENT_INVENTORY",
        ],
        "Checkout cannot be fulfilled.",
    ));
    op.errors.push(error(
        429,
        &["RATE_LIMITED"],
        "Checkout rate limit exceeded.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/orders",
        "GET",
        "List customer order history",
        "Orders",
        "Lists orders owned by the authenticated customer.",
        AuthMode::Bearer,
        Some("orders:read_own"),
    );
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum orders to return; clamped to 1..=100 and defaults to 50.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("OrderListResponse"),
        "application/json",
        "Order history returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks orders:read_own.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/orders/{id}", "GET", "Get detailed order breakdown", "Orders",
        "Returns an order detail with items, status history, and payment; customers are ownership-checked.", AuthMode::Bearer, Some("orders:read_own"));
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.successes.push(response(
        200,
        Some("OrderDetailDto"),
        "application/json",
        "Order detail returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Order UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors
        .push(error(404, &["ORDER_NOT_FOUND"], "Order was not found."));
    ops.push(op);

    let mut op = operation("/api/v1/orders/{id}/cancel", "POST", "Cancel order with atomic stock/slot restoration and refund enqueueing", "Orders",
        "Cancels an eligible customer order and atomically restores inventory/slot reservations where applicable.", AuthMode::Bearer, Some("orders:cancel_own"));
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.request = request("CancelOrderRequest", false, "Optional cancellation reason.");
    op.successes.push(response(
        200,
        Some("OrderDetailDto"),
        "application/json",
        "Order cancelled.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "CANCEL_REASON_REQUIRED",
            "INVALID_ORDER_TRANSITION",
            "MALFORMED_REQUEST",
        ],
        "Cancellation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors
        .push(error(404, &["ORDER_NOT_FOUND"], "Order was not found."));
    op.errors.push(error(
        409,
        &["INVALID_ORDER_TRANSITION"],
        "Order is not in a cancellable state.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/orders/{id}/payment",
        "GET",
        "Poll order payment status",
        "Payments",
        "Returns the customer-visible payment status and refund summaries.",
        AuthMode::Bearer,
        Some("orders:read_own"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.successes.push(response(
        200,
        Some("OrderPaymentStatusResponse"),
        "application/json",
        "Payment status returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Order UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors.push(error(
        404,
        &["ORDER_NOT_FOUND", "PAYMENT_NOT_FOUND"],
        "Order or payment was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/orders/{id}/payments/retry",
        "POST",
        "Create a new payment attempt",
        "Payments",
        "Creates a retryable payment attempt; an Idempotency-Key prevents duplicate attempts.",
        AuthMode::Bearer,
        Some("payments:retry_own"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.parameters.push(header_param(
        "Idempotency-Key",
        false,
        "Idempotency key for retry creation.",
        ParamSchema::Text,
    ));
    op.request = request("RetryPaymentRequest", false, "Optional retry context.");
    op.successes.push(response(
        200,
        Some("OrderPaymentStatusResponse"),
        "application/json",
        "Payment attempt created or replayed.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "ORDER_NOT_RETRYABLE",
            "PAYMENT_METHOD_NOT_RETRYABLE",
            "MALFORMED_REQUEST",
        ],
        "Retry validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors.push(error(
        404,
        &[
            "ORDER_NOT_FOUND",
            "PAYMENT_NOT_FOUND",
            "PAYMENT_ATTEMPT_NOT_FOUND",
        ],
        "Order/payment/attempt was not found.",
    ));
    op.errors.push(error(
        409,
        &["PAYMENT_ALREADY_SETTLED", "IDEMPOTENCY_KEY_CONFLICT"],
        "Payment is settled or idempotency conflicts.",
    ));
    op.errors.push(error(
        502,
        &["GATEWAY_ORDER_ERROR"],
        "Payment gateway rejected order creation.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/orders/{id}/payments/fail",
        "POST",
        "Report failed Razorpay attempt",
        "Payments",
        "Records a customer-reported failed payment attempt.",
        AuthMode::Bearer,
        Some("payments:retry_own"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.request = request(
        "FailPaymentAttemptRequest",
        false,
        "Optional failure details.",
    );
    op.successes.push(response(
        200,
        Some("OrderPaymentStatusResponse"),
        "application/json",
        "Failure recorded.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "PAYMENT_ATTEMPT_NOT_FOUND",
            "MALFORMED_REQUEST",
        ],
        "Failure report failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors.push(error(
        404,
        &["ORDER_NOT_FOUND", "PAYMENT_NOT_FOUND"],
        "Order/payment was not found.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/orders/{id}/reorder", "POST", "Reconcile a prior order for reorder", "Orders",
        "Returns available and unavailable prior-order items with reasons; it does not mutate the cart.", AuthMode::Bearer, Some("orders:read_own"));
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.successes.push(response(
        200,
        Some("ReorderResponseDto"),
        "application/json",
        "Reorder reconciliation returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Order UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors.push(error(
        404,
        &["ORDER_NOT_FOUND", "FEATURE_DISABLED"],
        "Order not found or reorder feature disabled.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/payments/razorpay/verify",
        "POST",
        "Verify Razorpay HMAC-SHA256 checkout signature",
        "Payments",
        "Verifies the client payment signature and captures the payment transactionally.",
        AuthMode::Bearer,
        Some("payments:retry_own"),
    );
    op.request = request(
        "VerifyRazorpayPaymentRequest",
        true,
        "Razorpay verification payload.",
    );
    op.successes.push(response(
        200,
        Some("VerifyRazorpayPaymentResponse"),
        "application/json",
        "Payment verified or already captured.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_RECEIPT_INPUT",
            "PAYMENT_AMOUNT_MISMATCH",
            "PAYMENT_WINDOW_EXPIRED",
            "INVALID_PAYMENT_SIGNATURE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Payment verification failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION", "FORBIDDEN"],
        "Permission denied or order is foreign.",
    ));
    op.errors.push(error(
        404,
        &["ORDER_NOT_FOUND", "PAYMENT_NOT_FOUND"],
        "Order/payment was not found.",
    ));
    op.errors.push(error(
        409,
        &["PAYMENT_ALREADY_SETTLED", "ALREADY_REFUNDED"],
        "Payment/refund state conflicts.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/webhooks/razorpay",
        "POST",
        "Handle Razorpay signed webhooks",
        "Webhooks",
        "Verifies the raw-body HMAC signature and event id, then processes the event idempotently.",
        AuthMode::WebhookSignature,
        None,
    );
    op.parameters.push(header_param(
        "X-Razorpay-Signature",
        true,
        "Razorpay HMAC signature.",
        ParamSchema::Text,
    ));
    op.parameters.push(header_param(
        "X-Razorpay-Event-ID",
        true,
        "Razorpay event id.",
        ParamSchema::Text,
    ));
    op.request = request(
        "RazorpayWebhookEvent",
        true,
        "Raw Razorpay webhook event bytes.",
    );
    op.successes.push(response(
        200,
        Some("MessageResponse"),
        "application/json",
        "Webhook processed.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_WEBHOOK_SIGNATURE",
            "MALFORMED_WEBHOOK_JSON",
            "MISSING_WEBHOOK_EVENT",
        ],
        "Webhook verification failed.",
    ));
    op.errors.push(error(
        409,
        &["GATEWAY_ORDER_MISMATCH"],
        "Webhook entity mismatch.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/notifications",
        "GET",
        "List user notification inbox",
        "Notifications",
        "Lists notifications for the authenticated user.",
        AuthMode::Bearer,
        None,
    );
    op.parameters.push(query_param(
        "unread",
        false,
        "When true, return only unread notifications.",
        ParamSchema::Bool,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum notifications; clamped to 1..=100 and defaults to 50.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("NotificationInboxResponse"),
        "application/json",
        "Notifications returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/notifications/{id}/read",
        "POST",
        "Mark notification as read",
        "Notifications",
        "Marks a user-owned notification read.",
        AuthMode::Bearer,
        None,
    );
    op.parameters.push(uuid_param("id", "Notification UUID."));
    op.successes.push(response(
        200,
        Some("MarkNotificationReadResponse"),
        "application/json",
        "Notification marked read.",
    ));
    op.errors.push(error(
        400,
        &["INVALID_UUID"],
        "Notification UUID is invalid.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        404,
        &["NOTIFICATION_NOT_FOUND"],
        "Notification was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/notifications/read-all",
        "POST",
        "Mark all notifications as read",
        "Notifications",
        "Marks every notification for the authenticated user read.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("MarkAllNotificationsReadResponse"),
        "application/json",
        "All notifications marked read.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/notifications/preferences",
        "GET",
        "Fetch notification preferences",
        "Notifications",
        "Returns notification preferences for the authenticated user.",
        AuthMode::Bearer,
        None,
    );
    op.successes.push(response(
        200,
        Some("NotificationPreferencesDto"),
        "application/json",
        "Preferences returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/notifications/preferences",
        "PUT",
        "Update notification preferences",
        "Notifications",
        "Updates notification preferences for the authenticated user.",
        AuthMode::Bearer,
        None,
    );
    op.request = request(
        "UpdateNotificationPreferencesRequest",
        true,
        "Preference updates.",
    );
    op.successes.push(response(
        200,
        Some("NotificationPreferencesDto"),
        "application/json",
        "Preferences updated.",
    ));
    op.errors.push(error(
        400,
        &["MALFORMED_REQUEST", "UNSUPPORTED_MEDIA_TYPE"],
        "Preference payload is malformed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation("/api/v1/events/replay", "GET", "Replay room-authorized sequenced realtime events since stream_seq", "Realtime",
        "Returns a page of authorized sequenced events; the realtime service enforces room/ownership authorization.", AuthMode::Bearer, None);
    op.parameters.push(query_param(
        "since_seq",
        false,
        "Sequence cursor; defaults to 0.",
        ParamSchema::I64,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum events; defaults to 100.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("EventsReplayResponse"),
        "application/json",
        "Replay page returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_CURSOR"], "Replay cursor is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    ops.push(op);

    let mut op = operation("/ws/v1/events", "GET", "WebSocket event stream authenticated via single-use ws-ticket or Bearer JWT", "Realtime",
        "Upgrades to the authorized event stream. See x-pizzora-websocket and docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md for connection, frames, replay, heartbeat, paging, close, and resume semantics.", AuthMode::WsTicketOrBearer, None);
    op.parameters.push(query_param(
        "ticket",
        false,
        "Single-use opaque WebSocket ticket; takes precedence over Bearer.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "since_seq",
        false,
        "Optional sequence cursor for bounded replay.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        101,
        None,
        "application/json",
        "WebSocket upgrade accepted.",
    ));
    op.errors.push(error(
        401,
        &[
            "UNAUTHORIZED",
            "INVALID_TOKEN",
            "SESSION_REVOKED",
            "INVALID_WS_TICKET",
        ],
        "WebSocket authentication failed.",
    ));
    op.errors.push(error(
        426,
        &["UPGRADE_REQUIRED"],
        "WebSocket upgrade headers are required.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/kds/tickets",
        "GET",
        "List active kitchen display tickets",
        "KDS",
        "Lists KDS tickets with optional completed/status filters.",
        AuthMode::Bearer,
        Some("kds:read"),
    );
    op.parameters.push(query_param(
        "include_completed",
        false,
        "When true, include completed tickets.",
        ParamSchema::Bool,
    ));
    op.parameters.push(query_param(
        "status",
        false,
        "Order-status filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum tickets; defaults to 100.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("KdsTicketsResponse"),
        "application/json",
        "KDS tickets returned.",
    ));
    op.errors.push(error(
        400,
        &["INVALID_ORDER_STATUS"],
        "Status filter is invalid.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks kds:read.",
    ));
    ops.push(op);

    for (path, summary, _target) in [
        (
            "/api/v1/kds/orders/{id}/ack",
            "Acknowledge placed order",
            "ACCEPTED",
        ),
        (
            "/api/v1/kds/orders/{id}/start-prep",
            "Start oven preparation",
            "PREPARING",
        ),
        ("/api/v1/kds/orders/{id}/ready", "Mark order ready", "READY"),
        (
            "/api/v1/kds/orders/{id}/dispatch",
            "Dispatch delivery order",
            "OUT_FOR_DELIVERY",
        ),
        (
            "/api/v1/kds/orders/{id}/complete",
            "Complete order and settle COD",
            "COMPLETED",
        ),
    ] {
        let mut op = operation(path, "POST", summary, "KDS",
            "Transitions a kitchen ticket through the accepted state machine with an optional reason.", AuthMode::Bearer, Some("kds:update_status"));
        op.parameters.push(uuid_param("id", "Order UUID."));
        op.request = request("KdsActionRequest", false, "Optional action reason.");
        op.successes.push(response(
            200,
            Some("KdsTicketActionResponse"),
            "application/json",
            "Ticket transitioned.",
        ));
        op.errors.push(error(
            400,
            &[
                "INVALID_UUID",
                "INVALID_ORDER_TRANSITION",
                "CANCEL_REASON_REQUIRED",
                "MALFORMED_REQUEST",
            ],
            "Ticket transition failed.",
        ));
        op.errors.push(error(
            401,
            &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
            "Authentication failed.",
        ));
        op.errors.push(error(
            403,
            &["MISSING_PERMISSION"],
            "Caller lacks kds:update_status.",
        ));
        op.errors
            .push(error(404, &["ORDER_NOT_FOUND"], "Order was not found."));
        op.errors.push(error(
            409,
            &["INVALID_ORDER_TRANSITION"],
            "Order is not in the expected state.",
        ));
        ops.push(op);
    }

    let mut op = operation(
        "/api/v1/kds/orders/{id}/priority",
        "PATCH",
        "Toggle expedited kitchen priority flag",
        "KDS",
        "Sets or clears kitchen priority for an order.",
        AuthMode::Bearer,
        Some("kds:prioritize"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.request = request("UpdateOrderPriorityRequest", true, "Priority update.");
    op.successes.push(response(
        200,
        Some("KdsTicketActionResponse"),
        "application/json",
        "Priority updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Priority update failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks kds:prioritize.",
    ));
    op.errors
        .push(error(404, &["ORDER_NOT_FOUND"], "Order was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/dashboard",
        "GET",
        "Owner KPI dashboard",
        "Owner",
        "Returns owner dashboard KPIs and low-stock/recent-order summaries.",
        AuthMode::Bearer,
        Some("owner:dashboard"),
    );
    op.successes.push(response(
        200,
        Some("OwnerDashboardResponse"),
        "application/json",
        "Dashboard returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:dashboard.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/settings",
        "GET",
        "Get store & GST settings (Owner)",
        "Owner",
        "Returns owner settings.",
        AuthMode::Bearer,
        Some("owner:settings_manage"),
    );
    op.successes.push(response(
        200,
        Some("RestaurantSettingsDto"),
        "application/json",
        "Settings returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:settings_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/settings",
        "PUT",
        "Update store settings (Owner)",
        "Owner",
        "Updates owner settings with audit context.",
        AuthMode::Bearer,
        Some("owner:settings_manage"),
    );
    op.request = request("UpdateRestaurantSettingsRequest", true, "Settings updates.");
    op.successes.push(response(
        200,
        Some("RestaurantSettingsDto"),
        "application/json",
        "Settings updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_OWNER_NAME",
            "INVALID_THRESHOLD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Settings validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:settings_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/orders",
        "GET",
        "List all orders across customers (Owner)",
        "Owner",
        "Lists owner-visible orders with optional status filter.",
        AuthMode::Bearer,
        Some("owner:orders_manage"),
    );
    op.parameters.push(query_param(
        "status",
        false,
        "Order-status filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum orders; clamped to 1..=100 and defaults to 50.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("OrderListResponse"),
        "application/json",
        "Owner orders returned.",
    ));
    op.errors.push(error(
        400,
        &["INVALID_ORDER_STATUS"],
        "Status filter is invalid.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:orders_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/orders/{id}/status",
        "PATCH",
        "Transition order lifecycle status (Owner)",
        "Owner",
        "Transitions an order status with audit context and state-machine enforcement.",
        AuthMode::Bearer,
        Some("owner:orders_manage"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.request = request(
        "TransitionOrderStatusRequest",
        true,
        "Target status and optional reason.",
    );
    op.successes.push(response(
        200,
        Some("OrderDetailDto"),
        "application/json",
        "Order status changed.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_ORDER_TRANSITION",
            "CANCEL_REASON_REQUIRED",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Transition validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:orders_manage.",
    ));
    op.errors
        .push(error(404, &["ORDER_NOT_FOUND"], "Order was not found."));
    op.errors.push(error(
        409,
        &["INVALID_ORDER_TRANSITION"],
        "Order is not in a transitionable state.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/orders/{id}/refund",
        "POST",
        "Initiate or retry full/partial Razorpay refund (Owner)",
        "Owner",
        "Initiates an audited Razorpay refund; Idempotency-Key prevents duplicate refund requests.",
        AuthMode::Bearer,
        Some("owner:refund_execute"),
    );
    op.parameters.push(uuid_param("id", "Order UUID."));
    op.parameters.push(header_param(
        "Idempotency-Key",
        false,
        "Idempotency key for refund initiation.",
        ParamSchema::Text,
    ));
    op.request = request("OwnerRefundRequest", true, "Refund amount and reason.");
    op.successes.push(response(
        202,
        Some("RefundDto"),
        "application/json",
        "Refund accepted.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_REFUND_AMOUNT",
            "INVALID_REFUND_REASON",
            "REFUND_UNSUPPORTED_METHOD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Refund validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:refund_execute.",
    ));
    op.errors.push(error(
        404,
        &[
            "ORDER_NOT_FOUND",
            "PAYMENT_NOT_FOUND",
            "REFUND_NOT_FOUND",
            "MISSING_REFUND_ENTITY",
        ],
        "Order/payment/refund was not found.",
    ));
    op.errors.push(error(
        409,
        &["REFUND_CONFLICT", "ALREADY_REFUNDED", "NO_CAPTURED_FUNDS"],
        "Refund state conflict.",
    ));
    op.errors.push(error(
        502,
        &["GATEWAY_REFUND_ERROR"],
        "Payment gateway rejected refund.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/categories",
        "GET",
        "List all categories (Owner)",
        "Owner",
        "Lists all categories including inactive rows.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.successes.push(response(
        200,
        Some("CategoryDto"),
        "application/json",
        "Categories returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/categories",
        "POST",
        "Create category (Owner)",
        "Owner",
        "Creates an audited catalog category.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.request = request("CreateCategoryRequest", true, "Category payload.");
    op.successes.push(response(
        201,
        Some("CategoryDto"),
        "application/json",
        "Category created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_NAME",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Category validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/categories/{id}",
        "PATCH",
        "Update category (Owner)",
        "Owner",
        "Updates an audited catalog category.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Category UUID."));
    op.request = request("UpdateCategoryRequest", true, "Category updates.");
    op.successes.push(response(
        200,
        Some("CategoryDto"),
        "application/json",
        "Category updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_NAME",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Category validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors.push(error(
        404,
        &["CATEGORY_NOT_FOUND"],
        "Category was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/categories/{id}",
        "DELETE",
        "Delete category (Owner)",
        "Owner",
        "Deletes an unused category with audit context.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Category UUID."));
    op.successes
        .push(response(204, None, "application/json", "Category deleted."));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Category UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors.push(error(
        404,
        &["CATEGORY_NOT_FOUND"],
        "Category was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products",
        "GET",
        "List all products and variants (Owner)",
        "Owner",
        "Lists all products, variants, images, and Phase 8 modifier options.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.successes.push(response(
        200,
        Some("ProductDto"),
        "application/json",
        "Products returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products",
        "POST",
        "Create product and size variants atomically (Owner)",
        "Owner",
        "Creates an audited product with variants.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.request = request("CreateProductRequest", true, "Product and variant payload.");
    op.successes.push(response(
        201,
        Some("ProductDto"),
        "application/json",
        "Product created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_NAME",
            "CATEGORY_NOT_FOUND",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Product validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}",
        "PATCH",
        "Update product (Owner)",
        "Owner",
        "Updates an audited product.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.request = request("UpdateProductRequest", true, "Product updates.");
    op.successes.push(response(
        200,
        Some("ProductDto"),
        "application/json",
        "Product updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_NAME",
            "CATEGORY_NOT_FOUND",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Product validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["PRODUCT_NOT_FOUND"], "Product was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}",
        "DELETE",
        "Delete product (Owner)",
        "Owner",
        "Deletes or deactivates a product with audit context.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.successes
        .push(response(204, None, "application/json", "Product deleted."));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Product UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["PRODUCT_NOT_FOUND"], "Product was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}/variants",
        "POST",
        "Add size variant to product (Owner)",
        "Owner",
        "Adds an audited size variant to a product.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.request = request("CreateVariantRequest", true, "Variant payload.");
    op.successes.push(response(
        201,
        Some("ProductVariantDto"),
        "application/json",
        "Variant created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "VARIANT_EXISTS",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Variant validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["PRODUCT_NOT_FOUND"], "Product was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}/images/presign",
        "POST",
        "Generate S3/MinIO presigned PUT URL for product image upload (Owner)",
        "Images",
        "Creates a pending image and presigned upload URL.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.request = request("PresignProductImageRequest", true, "Image upload metadata.");
    op.successes.push(response(
        201,
        Some("PresignProductImageResponse"),
        "application/json",
        "Presigned upload created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_MIME_TYPE",
            "INVALID_IMAGE_SIZE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Image presign failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["PRODUCT_NOT_FOUND"], "Product was not found."));
    op.errors.push(error(
        503,
        &["STORAGE_UNAVAILABLE"],
        "Object storage is unavailable.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}/images/confirm",
        "POST",
        "Verify uploaded object via S3 HEAD + magic bytes and activate image (Owner)",
        "Images",
        "Confirms a pending uploaded image after storage verification.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.request = request("ConfirmProductImageRequest", true, "Pending image id.");
    op.successes.push(response(
        200,
        Some("ProductImageDto"),
        "application/json",
        "Image activated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "IMAGE_NOT_FOUND",
            "INVALID_IMAGE_CONTENT",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Image confirmation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors.push(error(
        404,
        &["PRODUCT_NOT_FOUND", "IMAGE_NOT_FOUND"],
        "Product/image was not found.",
    ));
    op.errors.push(error(
        503,
        &["STORAGE_UNAVAILABLE"],
        "Object storage is unavailable.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/products/{id}/images/{imgId}",
        "DELETE",
        "Delete product image (Owner)",
        "Images",
        "Deletes an audited product image.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Product UUID."));
    op.parameters.push(uuid_param("imgId", "Image UUID."));
    op.successes
        .push(response(204, None, "application/json", "Image deleted."));
    op.errors.push(error(
        400,
        &["INVALID_UUID"],
        "Product or image UUID is invalid.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors.push(error(
        404,
        &["PRODUCT_NOT_FOUND", "IMAGE_NOT_FOUND"],
        "Product/image was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/variants/{id}",
        "PATCH",
        "Update product size variant (Owner)",
        "Owner",
        "Updates an audited product variant.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Variant UUID."));
    op.request = request("UpdateVariantRequest", true, "Variant updates.");
    op.successes.push(response(
        200,
        Some("ProductVariantDto"),
        "application/json",
        "Variant updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_PRICE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Variant validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["VARIANT_NOT_FOUND"], "Variant was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/crusts",
        "GET",
        "List all crust options (Owner)",
        "Owner",
        "Lists all crust options.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.successes.push(response(
        200,
        Some("CrustOptionDto"),
        "application/json",
        "Crusts returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/crusts",
        "POST",
        "Create crust option (Owner)",
        "Owner",
        "Creates an audited crust option.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.request = request("CreateCrustRequest", true, "Crust payload.");
    op.successes.push(response(
        201,
        Some("CrustOptionDto"),
        "application/json",
        "Crust created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_NAME",
            "INVALID_PRICE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Crust validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(409, &["CRUST_EXISTS"], "Crust name already exists."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/crusts/{id}",
        "PATCH",
        "Update crust option (Owner)",
        "Owner",
        "Updates an audited crust option.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Crust UUID."));
    op.request = request("UpdateCrustRequest", true, "Crust updates.");
    op.successes.push(response(
        200,
        Some("CrustOptionDto"),
        "application/json",
        "Crust updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_NAME",
            "INVALID_PRICE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Crust validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["CRUST_NOT_FOUND"], "Crust was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/toppings",
        "GET",
        "List all toppings (Owner)",
        "Owner",
        "Lists all toppings.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.successes.push(response(
        200,
        Some("ToppingDto"),
        "application/json",
        "Toppings returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/toppings",
        "POST",
        "Create topping (Owner)",
        "Owner",
        "Creates an audited topping.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.request = request("CreateToppingRequest", true, "Topping payload.");
    op.successes.push(response(
        201,
        Some("ToppingDto"),
        "application/json",
        "Topping created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_NAME",
            "INVALID_PRICE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Topping validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors.push(error(
        409,
        &["TOPPING_EXISTS"],
        "Topping name already exists.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/toppings/{id}",
        "PATCH",
        "Update topping (Owner)",
        "Owner",
        "Updates an audited topping.",
        AuthMode::Bearer,
        Some("owner:catalog_manage"),
    );
    op.parameters.push(uuid_param("id", "Topping UUID."));
    op.request = request("UpdateToppingRequest", true, "Topping updates.");
    op.successes.push(response(
        200,
        Some("ToppingDto"),
        "application/json",
        "Topping updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_NAME",
            "INVALID_PRICE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Topping validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:catalog_manage.",
    ));
    op.errors
        .push(error(404, &["TOPPING_NOT_FOUND"], "Topping was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/coupons",
        "GET",
        "List all coupons (Owner)",
        "Owner",
        "Lists all coupons.",
        AuthMode::Bearer,
        Some("owner:coupons_manage"),
    );
    op.successes.push(response(
        200,
        Some("CouponDto"),
        "application/json",
        "Coupons returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:coupons_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/coupons",
        "POST",
        "Create promotional coupon (Owner)",
        "Owner",
        "Creates an audited coupon.",
        AuthMode::Bearer,
        Some("owner:coupons_manage"),
    );
    op.request = request("CreateCouponRequest", true, "Coupon payload.");
    op.successes.push(response(
        201,
        Some("CouponDto"),
        "application/json",
        "Coupon created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_COUPON_CODE",
            "INVALID_DISCOUNT_VALUE",
            "INVALID_PERCENT_BPS",
            "INVALID_MAX_DISCOUNT",
            "INVALID_MIN_ORDER",
            "INVALID_MAX_USES",
            "INVALID_MAX_USES_PER_USER",
            "INVALID_TIMESTAMP",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Coupon validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:coupons_manage.",
    ));
    op.errors.push(error(
        409,
        &["COUPON_CODE_EXISTS"],
        "Coupon code already exists.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/coupons/{id}",
        "PATCH",
        "Update promotional coupon (Owner)",
        "Owner",
        "Updates an audited coupon.",
        AuthMode::Bearer,
        Some("owner:coupons_manage"),
    );
    op.parameters.push(uuid_param("id", "Coupon UUID."));
    op.request = request("UpdateCouponRequest", true, "Coupon updates.");
    op.successes.push(response(
        200,
        Some("CouponDto"),
        "application/json",
        "Coupon updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_COUPON_CODE",
            "INVALID_DISCOUNT_VALUE",
            "INVALID_PERCENT_BPS",
            "INVALID_MAX_DISCOUNT",
            "INVALID_MIN_ORDER",
            "INVALID_MAX_USES",
            "INVALID_MAX_USES_PER_USER",
            "INVALID_TIMESTAMP",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Coupon validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:coupons_manage.",
    ));
    op.errors
        .push(error(404, &["COUPON_NOT_FOUND"], "Coupon was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/coupons/{id}",
        "DELETE",
        "Delete promotional coupon (Owner)",
        "Owner",
        "Deletes an unused coupon or soft-deactivates a used coupon.",
        AuthMode::Bearer,
        Some("owner:coupons_manage"),
    );
    op.parameters.push(uuid_param("id", "Coupon UUID."));
    op.successes.push(response(
        204,
        None,
        "application/json",
        "Coupon deleted or deactivated.",
    ));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Coupon UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:coupons_manage.",
    ));
    op.errors
        .push(error(404, &["COUPON_NOT_FOUND"], "Coupon was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/delivery-zones",
        "GET",
        "List all delivery zones (Owner)",
        "Zones",
        "Lists all delivery zones.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.successes.push(response(
        200,
        Some("DeliveryZoneDto"),
        "application/json",
        "Zones returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/delivery-zones",
        "POST",
        "Create delivery zone (Owner)",
        "Zones",
        "Creates an audited delivery zone.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.request = request("CreateDeliveryZoneRequest", true, "Zone payload.");
    op.successes.push(response(
        201,
        Some("DeliveryZoneDto"),
        "application/json",
        "Zone created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_PINCODE",
            "INVALID_AREA_NAME",
            "INVALID_MIN_ORDER",
            "INVALID_TIME",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Zone validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors.push(error(
        409,
        &["ZONE_EXISTS"],
        "Zone pincode/area already exists.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/delivery-zones/{id}",
        "PATCH",
        "Update delivery zone (Owner)",
        "Zones",
        "Updates an audited delivery zone.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.parameters.push(uuid_param("id", "Zone UUID."));
    op.request = request("UpdateDeliveryZoneRequest", true, "Zone updates.");
    op.successes.push(response(
        200,
        Some("DeliveryZoneDto"),
        "application/json",
        "Zone updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_AREA_NAME",
            "INVALID_MIN_ORDER",
            "INVALID_TIME",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Zone validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors
        .push(error(404, &["ZONE_NOT_FOUND"], "Zone was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/delivery-zones/{id}",
        "DELETE",
        "Delete delivery zone (Owner)",
        "Zones",
        "Deletes an audited delivery zone.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.parameters.push(uuid_param("id", "Zone UUID."));
    op.successes
        .push(response(204, None, "application/json", "Zone deleted."));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Zone UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors
        .push(error(404, &["ZONE_NOT_FOUND"], "Zone was not found."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/slots",
        "GET",
        "List scheduled slots with capacity usage (Owner)",
        "Slots",
        "Lists owner-visible scheduled slots.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.parameters.push(query_param(
        "type",
        false,
        "Fulfillment type filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "fulfillment_type",
        false,
        "Legacy alias for type.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "date",
        false,
        "Asia/Kolkata date filter.",
        ParamSchema::Date,
    ));
    op.successes.push(response(
        200,
        Some("ScheduledSlotDto"),
        "application/json",
        "Slots returned.",
    ));
    op.errors.push(error(
        400,
        &["INVALID_FULFILLMENT_TYPE", "INVALID_DATE", "INVALID_TIME"],
        "Slot query validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/slots",
        "POST",
        "Create Asia/Kolkata scheduled time slot (Owner)",
        "Slots",
        "Creates an audited scheduled slot.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.request = request("CreateScheduledSlotRequest", true, "Slot payload.");
    op.successes.push(response(
        201,
        Some("ScheduledSlotDto"),
        "application/json",
        "Slot created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_FULFILLMENT_TYPE",
            "INVALID_SLOT_WINDOW",
            "INVALID_SLOT_CAPACITY",
            "INVALID_CUTOFF_AT",
            "INVALID_DATE",
            "INVALID_TIME",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Slot validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors
        .push(error(409, &["SLOT_EXISTS"], "Slot already exists."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/slots/{id}",
        "PATCH",
        "Update scheduled time slot (Owner)",
        "Slots",
        "Updates an audited scheduled slot.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.parameters.push(uuid_param("id", "Slot UUID."));
    op.request = request("UpdateScheduledSlotRequest", true, "Slot updates.");
    op.successes.push(response(
        200,
        Some("ScheduledSlotDto"),
        "application/json",
        "Slot updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_SLOT_WINDOW",
            "INVALID_SLOT_CAPACITY",
            "INVALID_CUTOFF_AT",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Slot validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors
        .push(error(404, &["SLOT_NOT_FOUND"], "Slot was not found."));
    op.errors.push(error(
        409,
        &["SLOT_IN_USE"],
        "Slot has reservations and cannot be changed in the requested way.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/slots/{id}",
        "DELETE",
        "Delete scheduled time slot (Owner)",
        "Slots",
        "Deletes an unused scheduled slot; in-use slots are rejected.",
        AuthMode::Bearer,
        Some("owner:zones_slots_manage"),
    );
    op.parameters.push(uuid_param("id", "Slot UUID."));
    op.successes
        .push(response(204, None, "application/json", "Slot deleted."));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Slot UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:zones_slots_manage.",
    ));
    op.errors
        .push(error(404, &["SLOT_NOT_FOUND"], "Slot was not found."));
    op.errors
        .push(error(409, &["SLOT_IN_USE"], "Slot has reservations."));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/inventory",
        "GET",
        "List all ingredients with on-hand, reserved, and available stock (Owner)",
        "Inventory",
        "Lists inventory rows.",
        AuthMode::Bearer,
        Some("owner:inventory_manage"),
    );
    op.successes.push(response(
        200,
        Some("InventoryItemDto"),
        "application/json",
        "Inventory returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:inventory_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/inventory",
        "POST",
        "Create ingredient with initial stock and ledger entry (Owner)",
        "Inventory",
        "Creates an ingredient with audited initial stock.",
        AuthMode::Bearer,
        Some("owner:inventory_manage"),
    );
    op.request = request("CreateIngredientRequest", true, "Ingredient payload.");
    op.successes.push(response(
        201,
        Some("InventoryItemDto"),
        "application/json",
        "Ingredient created.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_INGREDIENT_NAME",
            "INVALID_THRESHOLD",
            "INVALID_INITIAL_STOCK",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Ingredient validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:inventory_manage.",
    ));
    op.errors.push(error(
        409,
        &["INGREDIENT_EXISTS"],
        "Ingredient name already exists.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/inventory/{id}",
        "PATCH",
        "Update ingredient details or active state (Owner)",
        "Inventory",
        "Updates an audited ingredient.",
        AuthMode::Bearer,
        Some("owner:inventory_manage"),
    );
    op.parameters.push(uuid_param("id", "Ingredient UUID."));
    op.request = request("UpdateIngredientRequest", true, "Ingredient updates.");
    op.successes.push(response(
        200,
        Some("InventoryItemDto"),
        "application/json",
        "Ingredient updated.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_INGREDIENT_NAME",
            "INVALID_THRESHOLD",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Ingredient validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:inventory_manage.",
    ));
    op.errors.push(error(
        404,
        &["INGREDIENT_NOT_FOUND"],
        "Ingredient was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/inventory/adjust",
        "POST",
        "Idempotently restock or adjust ingredient stock (Owner)",
        "Inventory",
        "Applies an idempotent inventory adjustment and writes a ledger entry.",
        AuthMode::Bearer,
        Some("owner:inventory_manage"),
    );
    op.request = request("AdjustInventoryRequest", true, "Inventory adjustment.");
    op.successes.push(response(
        200,
        Some("InventoryItemDto"),
        "application/json",
        "Inventory adjusted.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INVALID_OPERATION_ID",
            "INVALID_DELTA_QTY",
            "INVALID_ADJUST_REASON",
            "OVERFLOW",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Inventory adjustment failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:inventory_manage.",
    ));
    op.errors.push(error(
        404,
        &["INGREDIENT_NOT_FOUND"],
        "Ingredient was not found.",
    ));
    op.errors.push(error(
        409,
        &["OPERATION_ID_CONFLICT"],
        "Operation id was already used with a different payload.",
    ));
    op.errors.push(error(
        422,
        &["INSUFFICIENT_AVAILABLE_STOCK"],
        "Adjustment would make stock negative.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/inventory/ledger",
        "GET",
        "List immutable append-only inventory ledger movements (Owner)",
        "Inventory",
        "Lists inventory ledger movements.",
        AuthMode::Bearer,
        Some("owner:inventory_manage"),
    );
    op.parameters.push(query_param(
        "ingredient_id",
        false,
        "Ingredient UUID filter.",
        ParamSchema::Uuid,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum entries; defaults to 50.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("InventoryLedgerEntryDto"),
        "application/json",
        "Ledger entries returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_UUID"], "Ingredient UUID is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:inventory_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/recipes",
        "GET",
        "List relational ingredient recipes for variants, crusts, and toppings (Owner)",
        "Recipes",
        "Lists all recipe bindings.",
        AuthMode::Bearer,
        Some("owner:recipes_manage"),
    );
    op.successes.push(response(
        200,
        Some("RecipesOverviewResponse"),
        "application/json",
        "Recipes returned.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:recipes_manage.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/recipes",
        "PUT",
        "Replace relational ingredient recipe for a variant, crust, or topping (Owner)",
        "Recipes",
        "Replaces an audited recipe binding.",
        AuthMode::Bearer,
        Some("owner:recipes_manage"),
    );
    op.request = request("PutRecipeRequest", true, "Recipe replacement.");
    op.successes.push(response(
        200,
        Some("RecipeBindingDto"),
        "application/json",
        "Recipe replaced.",
    ));
    op.errors.push(error(
        400,
        &[
            "INVALID_UUID",
            "INGREDIENT_UNAVAILABLE",
            "MALFORMED_REQUEST",
            "UNSUPPORTED_MEDIA_TYPE",
        ],
        "Recipe validation failed.",
    ));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:recipes_manage.",
    ));
    op.errors.push(error(
        404,
        &["INGREDIENT_NOT_FOUND"],
        "Recipe target or ingredient was not found.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/reports/sales",
        "GET",
        "Asia/Kolkata range sales and GST report (Owner)",
        "Reports",
        "Returns sales/GST aggregates for an optional date range.",
        AuthMode::Bearer,
        Some("owner:reports_read"),
    );
    op.parameters.push(query_param(
        "start_date",
        false,
        "Inclusive start date.",
        ParamSchema::Date,
    ));
    op.parameters.push(query_param(
        "end_date",
        false,
        "Inclusive end date.",
        ParamSchema::Date,
    ));
    op.successes.push(response(
        200,
        Some("SalesReportResponse"),
        "application/json",
        "Sales report returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_DATE"], "Date range is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:reports_read.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/reports/operations",
        "GET",
        "Asia/Kolkata range operational SLA and stock report (Owner)",
        "Reports",
        "Returns operational SLA and stock aggregates for an optional date range.",
        AuthMode::Bearer,
        Some("owner:reports_read"),
    );
    op.parameters.push(query_param(
        "start_date",
        false,
        "Inclusive start date.",
        ParamSchema::Date,
    ));
    op.parameters.push(query_param(
        "end_date",
        false,
        "Inclusive end date.",
        ParamSchema::Date,
    ));
    op.successes.push(response(
        200,
        Some("OperationsReportResponse"),
        "application/json",
        "Operations report returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_DATE"], "Date range is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:reports_read.",
    ));
    ops.push(op);

    let mut op = operation(
        "/api/v1/owner/audit-logs",
        "GET",
        "Paginated immutable audit trail (Owner)",
        "Audit",
        "Returns an audit-log page with optional entity/action filters and cursor.",
        AuthMode::Bearer,
        Some("owner:audit_read"),
    );
    op.parameters.push(query_param(
        "entity_type",
        false,
        "Entity-type filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "action",
        false,
        "Action filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "entity_id",
        false,
        "Entity-id filter.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "cursor",
        false,
        "Opaque pagination cursor.",
        ParamSchema::Text,
    ));
    op.parameters.push(query_param(
        "limit",
        false,
        "Maximum entries; clamped to 1..=100 and defaults to 50.",
        ParamSchema::I64,
    ));
    op.successes.push(response(
        200,
        Some("AuditLogsResponse"),
        "application/json",
        "Audit entries returned.",
    ));
    op.errors
        .push(error(400, &["INVALID_CURSOR"], "Cursor is invalid."));
    op.errors.push(error(
        401,
        &["UNAUTHORIZED", "INVALID_TOKEN", "SESSION_REVOKED"],
        "Authentication failed.",
    ));
    op.errors.push(error(
        403,
        &["MISSING_PERMISSION"],
        "Caller lacks owner:audit_read.",
    ));
    ops.push(op);

    ops
}
