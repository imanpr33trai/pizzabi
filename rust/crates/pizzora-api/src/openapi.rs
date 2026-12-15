use serde_json::{json, Value};

pub fn build_openapi_document(server_url: &str) -> Value {
    let server = if server_url.trim().is_empty() {
        "/"
    } else {
        server_url
    };
    let mut document = json!({
        "openapi": "3.1.0",
        "info": {
            "title": "PIZZORA Platform API",
            "version": "1.0.0",
            "description": "Firebase-free self-hosted Rust Axum REST & WebSocket API for PIZZORA customer ordering, Kitchen Display System (KDS), and Owner operations."
        },
        "servers": [{ "url": server }],
        "components": {
            "securitySchemes": {
                "BearerAuth": {
                    "type": "http",
                    "scheme": "bearer",
                    "bearerFormat": "JWT"
                }
            },
            "schemas": {
                "ApiErrorEnvelope": {
                    "type": "object",
                    "required": ["error", "correlation_id", "timestamp"],
                    "properties": {
                        "error": {
                            "type": "object",
                            "properties": {
                                "code": { "type": "string" },
                                "message": { "type": "string" },
                                "details": { "type": "object" }
                            }
                        },
                        "correlation_id": { "type": "string" },
                        "timestamp": { "type": "string" }
                    }
                },
                "HealthReadinessResponse": {
                    "type": "object",
                    "required": ["status", "dependencies", "service"],
                    "properties": {
                        "status": {
                            "type": "string",
                            "enum": ["HEALTHY", "DEGRADED", "UNHEALTHY"]
                        },
                        "dependencies": { "type": "object" },
                        "service": { "type": "string" }
                    }
                },
                "QuoteIdentityDto": {
                    "type": "object",
                    "description": "UD-10 (Option D): stateless HMAC-signed quote identity attached to every 200 pricing quote. Supply quote_id at checkout via the X-Quote-Token header; the token is verified after the idempotency replay check and before any write.",
                    "required": ["quote_id", "payload_hash", "issued_at", "expires_at"],
                    "properties": {
                        "quote_id": {
                            "type": "string",
                            "description": "Opaque signed token with the qz1.<payload>.<hmac> shape; carries the canonical item-set hash, persisted-cart fingerprint, issue/expiry times."
                        },
                        "payload_hash": {
                            "type": "string",
                            "description": "Hex SHA-256 of the canonical merged item-set string (observability; the token is authoritative)."
                        },
                        "issued_at": { "type": "string", "description": "RFC3339 issue time (UTC)." },
                        "expires_at": {
                            "type": "string",
                            "description": "RFC3339 expiry (UTC); the TTL is a fixed server-owned 900 seconds."
                        }
                    }
                },
                "QuoteStaleConflict": {
                    "type": "object",
                    "description": "409 QUOTE_STALE body: the standard error envelope plus a top-level quote field with a freshly computed PricingQuoteResponse. No order, payment, inventory, coupon, or slot residue is created.",
                    "required": ["error", "correlation_id", "timestamp", "quote"],
                    "properties": {
                        "error": {
                            "type": "object",
                            "properties": {
                                "code": { "type": "string" },
                                "message": { "type": "string" },
                                "details": { "type": "object" }
                            }
                        },
                        "correlation_id": { "type": "string" },
                        "timestamp": { "type": "string" },
                        "quote": { "type": "object", "description": "Freshly computed PricingQuoteResponse (including its QuoteIdentityDto)." }
                    }
                },
                "CartVersionConflict": {
                    "type": "object",
                    "description": "409 CART_VERSION_CONFLICT body (UD-11 Option B): the standard error envelope plus a top-level cart field with the fresh CartResponseDto (current version, items with per-line signatures). The rejected replace leaves zero residue.",
                    "required": ["error", "correlation_id", "timestamp", "cart"],
                    "properties": {
                        "error": {
                            "type": "object",
                            "properties": {
                                "code": { "type": "string" },
                                "message": { "type": "string" },
                                "details": { "type": "object" }
                            }
                        },
                        "correlation_id": { "type": "string" },
                        "timestamp": { "type": "string" },
                        "cart": { "type": "object", "description": "Fresh CartResponseDto including the current version and per-line signatures." }
                    }
                },
                "CartMutationDto": {
                    "type": "object",
                    "description": "UD-11 (Option B) mutation metadata on the PUT /api/v1/cart response.",
                    "required": ["action", "cart_version", "resulting_lines"],
                    "properties": {
                        "action": { "type": "string", "enum": ["REPLACED"] },
                        "cart_version": { "type": "integer", "format": "int64", "description": "Monotonic per-cart version after this replace (mirrored as the strong quoted ETag)." },
                        "resulting_lines": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["line_id", "signature", "unit_price_paise", "line_total_paise"],
                                "properties": {
                                    "correlation_id": { "type": "string", "description": "First-occurrence client id (CartItemInputDto.id) for the merged line, when supplied." },
                                    "line_id": { "type": "string", "description": "Fresh server-generated line id." },
                                    "signature": { "type": "string", "description": "Canonical modifier-inclusive line signature; stable across replaces for identical configurations." },
                                    "unit_price_paise": { "type": "integer", "format": "int64" },
                                    "line_total_paise": { "type": "integer", "format": "int64" }
                                }
                            }
                        }
                    }
                }
            }
        },
        "paths": {
            "/api/v1/health/live": {
                "get": { "summary": "API process liveness probe", "tags": ["Health"] }
            },
            "/api/v1/health/ready": {
                "get": { "summary": "Dependency readiness probe (Postgres required; Redis & MinIO optional unless REDIS_REQUIRED=true)", "tags": ["Health"] }
            },
            "/api/v1/openapi.json": {
                "get": { "summary": "OpenAPI 3.1 specification document", "tags": ["Docs"] }
            },
            "/metrics": {
                "get": { "summary": "Prometheus text exposition metrics", "tags": ["Ops"] }
            },
            "/api/v1/auth/register": { "post": { "summary": "Register customer account and queue verification email", "tags": ["Auth"] } },
            "/api/v1/auth/verify-email": { "post": { "summary": "Verify email address using single-use token", "tags": ["Auth"] } },
            "/api/v1/auth/resend-verification": { "post": { "summary": "Resend email verification link", "tags": ["Auth"] } },
            "/api/v1/auth/login": { "post": { "summary": "Authenticate user with email & password", "tags": ["Auth"] } },
            "/api/v1/auth/refresh": { "post": { "summary": "Rotate refresh token and mint fresh JWT access token", "tags": ["Auth"] } },
            "/api/v1/auth/forgot-password": { "post": { "summary": "Request password reset token via outbox email", "tags": ["Auth"] } },
            "/api/v1/auth/reset-password": { "post": { "summary": "Reset password using single-use token", "tags": ["Auth"] } },
            "/api/v1/auth/logout": { "post": { "summary": "Revoke active session", "tags": ["Auth"] } },
            "/api/v1/auth/ws-ticket": { "post": { "summary": "Mint single-use short-lived WebSocket connection ticket", "tags": ["Auth"] } },
            "/api/v1/me": {
                "get": { "summary": "Get authenticated user profile", "tags": ["Users"] },
                "patch": { "summary": "Update authenticated user profile", "tags": ["Users"] }
            },
            "/api/v1/me/addresses": {
                "get": { "summary": "List authenticated customer delivery addresses", "tags": ["Users"] },
                "post": { "summary": "Create delivery address", "tags": ["Users"] }
            },
            "/api/v1/owner/staff": {
                "get": { "summary": "List staff accounts (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create kitchen or owner staff user (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/catalog/categories": {
                "get": { "summary": "List active menu categories", "tags": ["Catalog"] }
            },
            "/api/v1/catalog/menu": {
                "get": { "summary": "Fetch full active public pizza menu, variants, crusts, toppings, and active images", "tags": ["Catalog"] }
            },
            "/api/v1/owner/categories": {
                "get": { "summary": "List all categories (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create category (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/owner/products": {
                "get": { "summary": "List all products and variants (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create product and size variants atomically (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/owner/products/{id}/images/presign": {
                "post": { "summary": "Generate S3/MinIO presigned PUT URL for product image upload (Owner)", "tags": ["Images"] }
            },
            "/api/v1/owner/products/{id}/images/confirm": {
                "post": { "summary": "Verify uploaded object via S3 HEAD + magic bytes and activate image (Owner)", "tags": ["Images"] }
            },
            "/api/v1/cart": {
                "get": {
                    "summary": "Fetch authenticated customer relational cart with live catalog validation",
                    "description": "UD-11 (Option B): the response carries the monotonic cart version (0 with cart_id null) and per-line canonical signatures; a strong quoted ETag \"<version>\" header is attached.",
                    "tags": ["Cart"],
                    "responses": {
                        "200": {
                            "description": "CartResponseDto with version and per-line signatures; ETag \"<version>\"",
                            "headers": {
                                "ETag": { "description": "Strong quoted cart version, e.g. \"3\".", "schema": { "type": "string" } }
                            }
                        }
                    }
                },
                "put": {
                    "summary": "Replace authenticated customer cart items and toppings",
                    "description": "UD-11 (Option B): an optional If-Match header carries the cart version precondition (\"<version>\"). Absent/blank keeps legacy replace; a matching precondition replaces and increments the version; a stale precondition returns 409 CART_VERSION_CONFLICT with the fresh cart embedded (CartVersionConflict) and zero residue; a malformed precondition returns 400 CART_VERSION_INVALID. The 200 response is the fresh cart plus an additive mutation object (action REPLACED, cart_version, correlation→line mapping with signatures and recomputed pricing) and the new ETag. Durable undo, mandatory preconditions, and new mutation routes are not authorized.",
                    "tags": ["Cart"],
                    "parameters": [
                        {
                            "name": "If-Match",
                            "in": "header",
                            "required": false,
                            "description": "Strong quoted cart version from a prior GET/PUT ETag, e.g. \"3\"; optional during adoption.",
                            "schema": { "type": "string" }
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Fresh CartResponseDto plus the mutation object; ETag \"<new version>\"",
                            "headers": {
                                "ETag": { "description": "Strong quoted new cart version.", "schema": { "type": "string" } }
                            }
                        },
                        "400": {
                            "description": "CART_VERSION_INVALID: malformed If-Match precondition; no writes",
                            "content": {
                                "application/json": { "schema": { "$ref": "#/components/schemas/ApiErrorEnvelope" } }
                            }
                        },
                        "409": {
                            "description": "CART_VERSION_CONFLICT: stale precondition; embeds the fresh cart and leaves zero residue",
                            "content": {
                                "application/json": { "schema": { "$ref": "#/components/schemas/CartVersionConflict" } }
                            }
                        }
                    }
                }
            },
            "/api/v1/cart/validate": {
                "post": { "summary": "Validate local offline cart items against server catalog and prices", "tags": ["Cart"] }
            },
            "/api/v1/coupons/available": {
                "get": { "summary": "List active non-expired coupons with customer usage limits and eligibility", "tags": ["Coupons"] }
            },
            "/api/v1/pricing/quote": {
                "post": {
                    "summary": "Compute authoritative integer-paise price breakdown",
                    "description": "UD-10 (Option D): the 200 response includes a stateless signed QuoteIdentityDto (opaque qz1 token, canonical payload hash, issue/expiry with a fixed 900s TTL) bound to the user, persisted-cart fingerprint, and merged item-set.",
                    "tags": ["Pricing"],
                    "responses": {
                        "200": {
                            "description": "PricingQuoteResponse with quote_identity",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "quote_identity": { "$ref": "#/components/schemas/QuoteIdentityDto" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/v1/owner/coupons": {
                "get": { "summary": "List all coupons (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create promotional coupon (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/owner/inventory": {
                "get": { "summary": "List all ingredients with on-hand, reserved, and available stock (Owner)", "tags": ["Inventory"] },
                "post": { "summary": "Create ingredient with initial stock and ledger entry (Owner)", "tags": ["Inventory"] }
            },
            "/api/v1/owner/inventory/adjust": {
                "post": { "summary": "Idempotently restock or adjust ingredient stock (Owner)", "tags": ["Inventory"] }
            },
            "/api/v1/owner/inventory/ledger": {
                "get": { "summary": "List immutable append-only inventory ledger movements (Owner)", "tags": ["Inventory"] }
            },
            "/api/v1/owner/recipes": {
                "get": { "summary": "List relational ingredient recipes for variants, crusts, and toppings (Owner)", "tags": ["Recipes"] },
                "put": { "summary": "Replace relational ingredient recipe for a variant, crust, or topping (Owner)", "tags": ["Recipes"] }
            },
            "/api/v1/checkout": {
                "post": {
                    "summary": "Create transactional order, reservations, payment attempt, and outbox event (requires Idempotency-Key)",
                    "description": "UD-10 (Option D): an optional X-Quote-Token header carries the opaque quote identity from POST /api/v1/pricing/quote. A supplied token is verified after the idempotency replay check and before any write: malformed or foreign tokens return 400 QUOTE_INVALID; expired, cart-mismatched, or item-set-mismatched tokens return 409 QUOTE_STALE with an embedded fresh quote (QuoteStaleConflict) and no residue. Absent tokens keep legacy behavior; a valid token also replays idempotent requests unchanged.",
                    "tags": ["Checkout"],
                    "parameters": [
                        {
                            "name": "X-Quote-Token",
                            "in": "header",
                            "required": false,
                            "description": "Opaque qz1 quote identity issued by /api/v1/pricing/quote; optional.",
                            "schema": { "type": "string" }
                        }
                    ],
                    "responses": {
                        "400": {
                            "description": "QUOTE_INVALID: malformed, unverifiable, or foreign-user token; no residue",
                            "content": {
                                "application/json": { "schema": { "$ref": "#/components/schemas/ApiErrorEnvelope" } }
                            }
                        },
                        "409": {
                            "description": "QUOTE_STALE: expired or binding-mismatched token; embeds a fresh quote and no residue",
                            "content": {
                                "application/json": { "schema": { "$ref": "#/components/schemas/QuoteStaleConflict" } }
                            }
                        }
                    }
                }
            },
            "/api/v1/orders": { "get": { "summary": "List customer order history", "tags": ["Orders"] } },
            "/api/v1/orders/{id}": { "get": { "summary": "Get detailed order breakdown", "tags": ["Orders"] } },
            "/api/v1/orders/{id}/cancel": { "post": { "summary": "Cancel order with atomic stock/slot restoration and refund enqueueing", "tags": ["Orders"] } },
            "/api/v1/orders/{id}/payment": { "get": { "summary": "Poll order payment status", "tags": ["Payments"] } },
            "/api/v1/orders/{id}/payments/retry": { "post": { "summary": "Create a new payment attempt", "tags": ["Payments"] } },
            "/api/v1/orders/{id}/payments/fail": { "post": { "summary": "Report failed Razorpay attempt", "tags": ["Payments"] } },
            "/api/v1/payments/razorpay/verify": { "post": { "summary": "Verify Razorpay HMAC-SHA256 checkout signature", "tags": ["Payments"] } },
            "/api/v1/webhooks/razorpay": { "post": { "summary": "Handle Razorpay signed webhooks", "tags": ["Webhooks"] } },
            "/api/v1/owner/orders/{id}/refund": { "post": { "summary": "Initiate or retry full/partial Razorpay refund (Owner)", "tags": ["Owner"] } },
            "/api/v1/owner/orders/{id}/status": { "patch": { "summary": "Transition order lifecycle status (Owner)", "tags": ["Owner"] } },
            "/api/v1/kds/tickets": { "get": { "summary": "List active kitchen display tickets", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/ack": { "post": { "summary": "Acknowledge placed order", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/start-prep": { "post": { "summary": "Start oven preparation", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/ready": { "post": { "summary": "Mark order ready", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/dispatch": { "post": { "summary": "Dispatch delivery order", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/complete": { "post": { "summary": "Complete order and settle COD", "tags": ["KDS"] } },
            "/api/v1/kds/orders/{id}/priority": { "patch": { "summary": "Toggle expedited kitchen priority flag", "tags": ["KDS"] } },
            "/api/v1/config/public": { "get": { "summary": "Public store status, name, GST bps, and prep SLA", "tags": ["Config"] } },
            "/api/v1/owner/dashboard": { "get": { "summary": "Owner KPI dashboard", "tags": ["Owner"] } },
            "/api/v1/owner/settings": {
                "get": { "summary": "Get store & GST settings (Owner)", "tags": ["Owner"] },
                "put": { "summary": "Update store settings (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/owner/orders": { "get": { "summary": "List all orders across customers (Owner)", "tags": ["Owner"] } },
            "/api/v1/events/replay": { "get": { "summary": "Replay room-authorized sequenced realtime events since stream_seq", "tags": ["Realtime"] } },
            "/ws/v1/events": { "get": { "summary": "WebSocket event stream authenticated via single-use ws-ticket or Bearer JWT", "tags": ["Realtime"] } },
            "/api/v1/delivery-zones/check": { "get": { "summary": "Check pincode delivery serviceability", "tags": ["Zones"] } },
            "/api/v1/slots": { "get": { "summary": "List active scheduled time slots for an Asia/Kolkata date", "tags": ["Slots"] } },
            "/api/v1/owner/delivery-zones": {
                "get": { "summary": "List all delivery zones (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create delivery zone (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/owner/slots": {
                "get": { "summary": "List scheduled slots with capacity usage (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create Asia/Kolkata scheduled time slot (Owner)", "tags": ["Owner"] }
            },
            "/api/v1/notifications": { "get": { "summary": "List user notification inbox", "tags": ["Notifications"] } },
            "/api/v1/notifications/{id}/read": { "post": { "summary": "Mark notification as read", "tags": ["Notifications"] } },
            "/api/v1/notifications/read-all": { "post": { "summary": "Mark all notifications as read", "tags": ["Notifications"] } },
            "/api/v1/notifications/preferences": {
                "get": { "summary": "Fetch notification preferences", "tags": ["Notifications"] },
                "put": { "summary": "Update notification preferences", "tags": ["Notifications"] }
            },
            "/api/v1/owner/reports/sales": { "get": { "summary": "Asia/Kolkata range sales and GST report (Owner)", "tags": ["Reports"] } },
            "/api/v1/owner/reports/operations": { "get": { "summary": "Asia/Kolkata range operational SLA and stock report (Owner)", "tags": ["Reports"] } },
            "/api/v1/owner/audit-logs": { "get": { "summary": "Paginated immutable audit trail (Owner)", "tags": ["Audit"] } }
        }
    });

    // T08.2 owner-approved documentation-only expansion. Keeping these entries
    // outside the large base json! literal avoids its recursion limit while
    // preserving the exact same OpenAPI paths and methods.
    let paths = document["paths"]
        .as_object_mut()
        .expect("OpenAPI paths must be an object");
    for (path, operation) in [
        (
            "/api/v1/owner/categories/{id}",
            json!({
                "patch": { "summary": "Update category (Owner)", "tags": ["Owner"] },
                "delete": { "summary": "Delete category (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/products/{id}",
            json!({
                "patch": { "summary": "Update product (Owner)", "tags": ["Owner"] },
                "delete": { "summary": "Delete product (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/products/{id}/variants",
            json!({
                "post": { "summary": "Add size variant to product (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/variants/{id}",
            json!({
                "patch": { "summary": "Update product size variant (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/products/{id}/images/{imgId}",
            json!({
                "delete": { "summary": "Delete product image (Owner)", "tags": ["Images"] }
            }),
        ),
        (
            "/api/v1/owner/crusts",
            json!({
                "get": { "summary": "List all crust options (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create crust option (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/crusts/{id}",
            json!({
                "patch": { "summary": "Update crust option (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/toppings",
            json!({
                "get": { "summary": "List all toppings (Owner)", "tags": ["Owner"] },
                "post": { "summary": "Create topping (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/toppings/{id}",
            json!({
                "patch": { "summary": "Update topping (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/coupons/{id}",
            json!({
                "patch": { "summary": "Update promotional coupon (Owner)", "tags": ["Owner"] },
                "delete": { "summary": "Delete promotional coupon (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/delivery-zones/{id}",
            json!({
                "patch": { "summary": "Update delivery zone (Owner)", "tags": ["Owner"] },
                "delete": { "summary": "Delete delivery zone (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/slots/{id}",
            json!({
                "patch": { "summary": "Update scheduled time slot (Owner)", "tags": ["Owner"] },
                "delete": { "summary": "Delete scheduled time slot (Owner)", "tags": ["Owner"] }
            }),
        ),
        (
            "/api/v1/owner/inventory/{id}",
            json!({
                "patch": { "summary": "Update ingredient details or active state (Owner)", "tags": ["Inventory"] }
            }),
        ),
    ] {
        paths.insert(path.to_owned(), operation);
    }
    document
}
