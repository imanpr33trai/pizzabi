# PIZZORA — Canonical Request & Response DTO Contracts (`M1-03`)

> **Task ID:** `M1-03` — Define request and response DTOs  
> **Date:** 2026-12-08  
> **Modification Scope:** Documentation only (`/docs/RUST_PORT_DTO_CONTRACTS.md`, `/PROGRESS.md`). Zero `.rs`, `.kt`, `.sql`, `.ts`, `.tsx`, Docker, Railway, or CI files modified or deleted.  
> **Authoritative Architecture Decisions (`AD-01`..`AD-07`, `ADR-0001`):**
> - **Rust-only backend DTO authority (`AD-01`, `AD-03`):** All HTTP and WebSocket JSON payloads are serialized and deserialized solely by the Rust backend crates (`pizzora-core`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-api`, `pizzora-workers`). TypeScript/Node.js DTOs or backend APIs are prohibited.
> - **Custom Rust authentication DTOs (`AD-02`, `UD-09 / B-01 RESOLVED`):** Auth payloads map strictly to `pizzora-auth` (`RegisterRequest`, `LoginRequest`, `RefreshTokenRequest`, `VerifyEmailRequest`, `ResendVerificationRequest`, `ForgotPasswordRequest`, `ResetPasswordRequest`, `CreateStaffRequest`, `AuthTokensResponse`, `MessageResponse`, `WsTicketResponse`) and `shared/contracts/AuthDto.kt`. **Better Auth is `REJECTED` / NOT USED.**
> - **Kotlin/Android & Ktor wire parity (`AD-04`, `AD-05`, `AD-07`):** `shared/contracts/src/main/kotlin/com/pizzora/contracts/*.kt` and Android `PizzoraApiClient.kt` / `WebSocketEventClient.kt` remain the immutable client wire contract boundary. Every Rust wire key, enum string, nullability rule, default, integer representation, and Phase 8 `camelCase` reorder exception must preserve backward and forward compatibility with existing Android builds.
> - **Runtime Verification Status:** Static schema & field-level parity audit completed against all Kotlin `@Serializable` definitions, Rust crates, and golden vectors (`VERIFIED` in repo); Cargo/Gradle runtime compilation and execution remain `NOT_EXECUTED` (`BL-01`: `cargo`/`rustc` absent in container).

---

## 1. Scope, Cross-References & Wire Serialization Rules

This document locks every HTTP request DTO, HTTP response DTO, WebSocket frame/event payload, query-parameter struct, and enum contract across the Rust backend and Kotlin `shared/contracts/`:

- **Preceding `M1` Contracts:** Route ownership (`R-001`..`R-103`) is locked in [`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`](RUST_PORT_RESPONSIBILITY_MATRIX.md) (`M1-01`). Transport headers, rate limits, body caps, WS replay, and pagination bounds are locked in [`docs/RUST_PORT_API_CONTRACTS.md`](RUST_PORT_API_CONTRACTS.md) (`M1-02`).
- **Deferred `M1` Siblings:** Exhaustive `ApiError` error-code/HTTP-status mapping is deferred to `M1-04`; formal RBAC permission matrix to `M1-06`; Android client/UniFFI/Room parity to `M1-08`; owner sign-offs to `M1-09`.

### 1.1 JSON Serializer Configuration Parity (`VERIFIED`)

| Side | Location | Configuration | Wire Consequence |
|---|---|---|---|
| **Android Client (`PizzoraApiClient.kt`)** | `app/src/main/java/com/example/core/network/PizzoraApiClient.kt:152-155` | `Json { ignoreUnknownKeys = true; encodeDefaults = true }` (`explicitNulls` defaults `true`) | Always serializes default values and explicit `null` keys on outbound JSON requests; tolerates unknown additive fields on inbound responses (e.g., extra keys in `CouponRoiDto`) unless schema/field-type breaks decoding. |
| **Ktor Server (`Application.kt`)** | `backend/src/main/kotlin/com/pizzora/backend/Application.kt:224-227` | `Json { ignoreUnknownKeys = true; encodeDefaults = true }` | Same behavior: accepts omitted Kotlin-defaulted fields in requests, emits defaulted fields and explicit `null` keys in responses. |
| **Rust Server (`pizzora-api`)** | `serde` / `serde_json` (`ValidatedJson<T>`, `Json<T>`) | Strict unknown-tolerant `serde_json` unless `#[serde(deny_unknown_fields)]` (none set on wire DTOs). Non-`Option` fields require `#[serde(default)]` to accept omitted keys; `Option<T>` auto-defaults to `None` on decode and serializes `"field": null` unless `#[serde(skip_serializing_if = "Option::is_none")]`. | **Critical Rule:** Any request field with a Kotlin default (`= ...`) on a **non-nullable** property MUST carry `#[serde(default = ...)]` in Rust (`DTO-01`..`DTO-03`), otherwise clients omitting the defaulted key hit `400 MALFORMED_REQUEST`. Response `Option<T>` fields should NOT set `skip_serializing_if` unless contractually optional (`WsEventsFrame.resumed_from_seq`, `DTO-11`). |

### 1.2 Global Data-Type & Encoding Invariants

1. **Field Casing (`@SerialName` vs `#[serde]`):**
   - Standard across all HTTP/WS DTOs: **`snake_case`**.
   - **Canonical Exception — Phase 8 Reorder DTOs (`R-069`):** `ReorderResponseDto`, `ReorderItemDto`, and `ReorderUnavailableDto` serialize **`camelCase`** (`orderId`, `canReorder`, `orderItemId`, `productId`, `productName`, `variantId`, `crustId`, `cheeseId`, `sauceId`, `toppingIds`, `standardToppingIds`, `standardToppingRemovedIds`, `halfAndHalfConfigId`, `halfAndHalfLeftToppingIds`, `halfAndHalfRightToppingIds`, `isAvailable`, `modifierType`, `modifierId`, `modifierName`) per `shared/contracts/OrderDto.kt:193-229` and `Phase8SerializationTest.kt:431-486`. (`orders.rs:1407-1461` already carries `#[serde(rename_all = "camelCase")]`; deduplication of duplicate `dto.rs:592-645` tracked in `DTO-10`.)
   - **Renamed Reserved Keyword Field:** `WsEventsFrame.type` (`RealtimeDto.kt:46`: `@SerialName("type") val type: String`; `dto.rs:1038`: `#[serde(rename = "type")] pub frame_type: String`).
2. **Money & Numeric Types:**
   - Currency values (`*_paise`): signed 64-bit integer (`Rust i64` <-> `Kotlin Long`). Zero floats in money or pricing.
   - Tax basis points (`gst_bps`, `gst_bps_snapshot`): signed 32-bit integer (`Rust i32` <-> `Kotlin Int`).
   - Reporting rates/durations (`avg_prep_minutes`, `max_prep_minutes`, `avg_completion_minutes`, `sla_compliance_percent` on `OperationsReportResponse`): finite IEEE-754 `f64` <-> Kotlin `Double` (no `NaN`/`Infinity`).
   - **Integer-Width Guard (`DTO-04`):** Notification unread/marked counts (`unread_count`, `marked_count`) are typed `i64` in Rust `pizzora-db/src/notifications.rs` vs `Int` (`i32`) in `NotificationDto.kt`. Values must stay `<= i32::MAX` (`2,147,483,647`), or Kotlin/Rust should be harmonized (`i32` / `Long`) in `M8`/`M9`.
3. **Timestamps, Dates & IDs:**
   - **UUIDs:** Canonical lowercase hyphenated UUID strings (`String`), parsed via `parse_uuid_param` / `Uuid::parse_str`.
   - **Timestamps:** UTC RFC 3339 strings (`"YYYY-MM-DDTHH:MM:SS(.sss|.ffffff)Z"`). Note Rust `error.rs:now_iso8601()` / `format_iso8601()` uses `SecondsFormat::Millis`, whereas `pizzora-db` uses `DateTime<Utc>::to_rfc3339()` (`microseconds`); both are valid ISO-8601/RFC-3339 consumed as opaque `String` in `shared/contracts`.
   - **IST Dates & Timezones:** `YYYY-MM-DD` strings in `Asia/Kolkata` (`ScheduledSlotDto.slot_date`, `SalesReportResponse`, `OperationsReportResponse`, `DailySalesBucketDto.date`). Default `"timezone": "Asia/Kolkata"`.
4. **Structured Maps (`modifiers_snapshot`, `details`, `required_headers`, `dependencies`, `payload`):**
   - `OrderItemDto.modifiers_snapshot`: Kotlin types `Map<String, String>` (`OrderDto.kt:53`); Rust types `serde_json::Map<String, serde_json::Value>` (`orders.rs:91`). `checkout.rs:535-574` guarantees scalar JSON string values only (`DTO-07` invariant: Rust must NEVER insert non-string JSON values).
   - `ApiErrorDetail.details`, `PresignProductImageResponse.required_headers`: `BTreeMap<String, String>` <-> `Map<String, String>`.
   - `RealtimeEventDto.payload`: `serde_json::Map<String, serde_json::Value>` <-> `kotlinx.serialization.json.JsonObject`.

---

## 2. Complete Enum Wire Contract Registry (`VERIFIED`)

All **21** `@Serializable` enums in `shared/contracts/` plus Rust/Worker internal wire enums serialize as **`SCREAMING_SNAKE_CASE`** strings unless marked `[client-only]`. Exact audit verified **100% variant-by-variant equality** between Kotlin and Rust on every wire enum.

| Enum Name | Kotlin Source | Rust Source | Exact Wire Variants (`SCREAMING_SNAKE_CASE`) | Notes / Scope |
|---|---|---|---|---|
| `ReadinessState` | `ApiEnvelope.kt` | `pizzora-api/src/dto.rs:26` | `HEALTHY`, `DEGRADED`, `UNHEALTHY` | `R-001`, `R-002` |
| `DependencyHealthStatus` / `DependencyHealth` | `ApiEnvelope.kt` | `pizzora-db/src/lib.rs`, `pizzora-api/src/dto.rs:34` | `UP`, `DOWN` | Identical wire names under 2 Rust names |
| `WorkerReadinessState` | *(worker-only)* | `pizzora-workers/src/http.rs:21` | `HEALTHY`, `UNHEALTHY` | Worker `:8081 /health/worker` only (no `DEGRADED`) |
| `WorkerDependencyHealth` | *(worker-only)* | `pizzora-workers/src/http.rs:28` | `UP`, `DOWN` | Worker `:8081 /health/worker` only |
| `UserRole` | `CoreEnums.kt` | `pizzora-core/src/order_state.rs` | `CUSTOMER`, `KITCHEN_STAFF`, `OWNER` | RBAC authority enum |
| `OrderStatus` | `CoreEnums.kt` | `pizzora-core/src/order_state.rs` | `PENDING_PAYMENT`, `PLACED`, `ACCEPTED`, `PREPARING`, `READY`, `OUT_FOR_DELIVERY`, `COMPLETED`, `CANCELLED`, `EXPIRED` | Terminal: `COMPLETED`, `CANCELLED`, `EXPIRED` |
| `FulfillmentType` | `CoreEnums.kt` | `pizzora-core/src/order_state.rs` | `DELIVERY`, `PICKUP` | Query parsers case-insensitive |
| `ScheduleType` | `CoreEnums.kt` | `pizzora-core/src/order_state.rs` | `ASAP`, `SCHEDULED` | Checkout / orders |
| `PaymentMethod` | `CoreEnums.kt` | `pizzora-core/src/order_state.rs` | `RAZORPAY`, `COD` | Checkout / payments |
| `PaymentStatus` | `CoreEnums.kt` | `pizzora-core/src/payment_state.rs` | `UNPAID`, `COD_PENDING`, `COD_COLLECTED`, `CAPTURED`, `EXPIRED`, `CANCELLED`, `REFUND_PENDING`, `PARTIALLY_REFUNDED`, `REFUNDED` | — |
| `PaymentAttemptStatus` | `CoreEnums.kt` | `pizzora-core/src/payment_state.rs` | `INITIATING`, `AWAITING_CUSTOMER_PAYMENT`, `AUTHORIZED`, `CAPTURED`, `FAILED`, `EXPIRED`, `CANCELLED` | — |
| `RefundStatus` | `CoreEnums.kt` | `pizzora-core/src/payment_state.rs` | `PENDING`, `PROCESSING`, `PROCESSED`, `FAILED` | Refunds / order payment status |
| `DiscountType` | `CoreEnums.kt` | `pizzora-core/src/pricing.rs:9` | `PERCENT_BPS`, `FLAT_PAISE` | Note golden fixture `Q-02..Q-05` caveat in §5 |
| `IngredientUnit` | `CoreEnums.kt` | `pizzora-db/src/inventory.rs` | `GRAMS`, `ML`, `UNITS` | Inventory & operational stock movement |
| `InventoryLedgerReason` | `CoreEnums.kt` | `pizzora-db/src/inventory.rs` | `RESTOCK`, `RESERVE`, `COMMIT`, `RELEASE`, `EXPIRE_RELEASE`, `CANCEL_RESTORE`, `MANUAL_ADJUST` | `AdjustInventoryRequest.reason` default gap (`DTO-01` / `BL-06`) |
| `InventoryReservationStatus` | `CoreEnums.kt` | DB `CHECK` strings (`checkout.rs`, `inventory.rs`) | `ACTIVE`, `COMMITTED`, `RELEASED`, `EXPIRED`, `RESTORED` | DB-internal status enum (not directly serialized on REST) |
| `RecipeTargetType` | `CoreEnums.kt` | `pizzora-api/src/dto.rs` | `VARIANT`, `CRUST`, `TOPPING` | Recipes endpoints `R-094`, `R-095` |
| `SizeCode` | `CatalogDto.kt` | `pizzora-core/src/cart_validation.rs` | `REGULAR`, `MEDIUM`, `LARGE` | Catalog variants & cart views |
| `ProductImageStatus` | `CatalogDto.kt` | `pizzora-api/src/dto.rs:59` | `PENDING`, `ACTIVE`, `DELETED` | Catalog image upload lifecycle |
| `CartValidationIssueCode` | `CartDto.kt` | `pizzora-core/src/cart_validation.rs` | All **16** codes: `PRODUCT_UNAVAILABLE`, `VARIANT_UNAVAILABLE`, `CRUST_UNAVAILABLE`, `TOPPING_UNAVAILABLE`, `INVALID_QUANTITY`, `VARIANT_PRODUCT_MISMATCH`, `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `STANDARD_TOPPING_NOT_IN_PRODUCT`, `CHEESE_NOT_IN_PRODUCT`, `SAUCE_NOT_IN_PRODUCT`, `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` | Verified 16/16 against `pizzora_m3_core_parity.json` & `M3IssueCodeSerialNameParityTest` |
| `NotificationDeliveryStatus` | `NotificationDto.kt` | `pizzora-db/src/notifications.rs:13` | `PENDING`, `SENT_WS`, `SYNCED`, `FAILED` | Notification inbox |
| `ReorderUnavailableReason` | `OrderDto.kt` | `pizzora-db/src/orders.rs:1395`, `pizzora-api/src/dto.rs` | `PRODUCT_UNAVAILABLE`, `VARIANT_UNAVAILABLE`, `CRUST_UNAVAILABLE`, `TOPPING_UNAVAILABLE`, `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_CONFIG_UNAVAILABLE` | Canonical copy in `pizzora-db`; duplicate in `dto.rs` (`DTO-10`) |
| `RealtimeConnectionState` | `RealtimeDto.kt:10` | *(none — client-only)* | `DISCONNECTED`, `CONNECTING`, `CONNECTED`, `RECONNECTING` | Android UI WebSocket state only; never sent on wire |

> **String Constant Sets (`@Serializable` String fields):**
> - `NotificationCategory` (`NotificationDto.kt:21-27`): `"ORDER_UPDATE"`, `"PROMO_ALERT"`, `"PAYMENT_ALERT"`, `"REFUND_ALERT"`, `"SYSTEM_ALERT"` (`notifications.rs` defines `CATEGORY_ORDER_UPDATE` & `CATEGORY_PROMO_ALERT`; emitted as wire `String`).

---

## 3. Complete Wire DTO Schema Inventory

Every Kotlin `@Serializable` data class in `shared/contracts/` (`133` classes) and every Rust HTTP/WS wire struct (`pizzora-api`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`) is inventoried below by domain. For concise accuracy, field definitions use `wire_key: RustType (KotlinType)` where wire key is identical in both unless noted.

### 3.1 Common Envelope, Health & Worker `:8081` (`ApiEnvelope.kt`, `error.rs`, `health.rs`, `workers/http.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema (`wire_key: Rust / Kotlin`) & Defaults | Contract Notes |
|---|---|---|---|
| `ApiErrorDetail` | Error body (`All routes`) | `code: String`, `message: String`, `details: BTreeMap<String, String> / Map<String, String>` (`def={}`) | Embedded inside `ApiErrorEnvelope`. |
| `ApiErrorEnvelope` | Error body (`4xx`/`5xx`) | `error: ApiErrorDetail`, `correlation_id: String`, `timestamp: String` (UTC RFC 3339 millis `Z`) | Global 404/405 & all `ApiError` responses (`M1-04`). |
| `HealthReadinessResponse` | Res (`R-001`, `R-002`) | `status: ReadinessState`, `dependencies: BTreeMap<String, DependencyHealth> / Map<String, DependencyHealthStatus>` (`def={}`), `service: String` | **Mismatch `DTO-05`:** Rust emits `"pizzora-api"`; Kotlin default is `"pizzora-backend"`. |
| `WorkerHealthResponse` | Res (`:8081/health/worker`) | `status: WorkerReadinessState`, `dependencies: BTreeMap<String, WorkerDependencyHealth>`, `service: String` | Rust worker probe only (`"pizzora-worker"`). |

### 3.2 Auth, Users, Addresses & Staff (`AuthDto.kt`, `pizzora-auth`, `pizzora-db/users.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `RegisterRequest` | Req (`R-005`) | `email: String`, `password: String`, `full_name: String`, `phone: String` | — |
| `VerifyEmailRequest` | Req (`R-006`) | `token: String` | — |
| `ResendVerificationRequest` | Req (`R-007`) | `email: String` | — |
| `LoginRequest` | Req (`R-008`) | `email: String`, `password: String` | — |
| `RefreshTokenRequest` | Req (`R-009`) | `refresh_token: String` | — |
| `LogoutRequest` | *(Unused `AuthDto.kt:37`)* | Kotlin: `refresh_token: String? = null`; Rust: **absent** | **Mismatch `DTO-08`:** `R-010` (`POST /auth/logout`) takes no body in both Ktor and Rust `auth.rs:135`. |
| `ForgotPasswordRequest` | Req (`R-011`) | `email: String` | — |
| `ResetPasswordRequest` | Req (`R-012`) | `token: String`, `new_password: String` | — |
| `WsTicketResponse` | Res (`R-013`) | `ticket: String`, `expires_in_seconds: i64 / Long` | TTL `30s` default. |
| `MessageResponse` | Res (`R-006`, `R-007`, `R-010`..`R-012`, `R-074`..`R-077`) | `message: String` | — |
| `UserProfileDto` | Res (`R-005`, `R-008`, `R-009`, `R-014`, `R-015`) | `id: String`, `email: String`, `full_name: String`, `phone: String`, `role: UserRole`, `email_verified: bool/Boolean`, `is_active: bool/Boolean` | Embedded in `AuthTokensResponse` and returned by `/me`. |
| `AuthTokensResponse` | Res (`R-005`, `R-008`, `R-009`) | `access_token: String`, `refresh_token: String`, `token_type: String` (`"Bearer"`), `expires_in_seconds: i64 / Long`, `user: UserProfileDto` | — |
| `UpdateProfileRequest` | Req (`R-015`) | `full_name: String`, `phone: String` | — |
| `AddressDto` | Res (`R-016`..`R-018`) | `id: String`, `label: String`, `line1: String`, `line2: Option<String>/String?`, `landmark: Option<String>/String?`, `pincode: String`, `city: String`, `is_default: bool/Boolean` | `GET /me/addresses` returns `Vec<AddressDto>`. |
| `UpsertAddressRequest` | Req (`R-017`, `R-018`) | `label: String`, `line1: String`, `line2: Option<String>/String? (def=null)`, `landmark: Option<String>/String? (def=null)`, `pincode: String`, `city: String`, `is_default: bool/Boolean (def=false)` | Rust carries `#[serde(default)]` on `line2`, `landmark`, `is_default`. |
| `StaffMemberDto` | Res (`R-020`, `R-021`, `R-022`) | `id: String`, `email: String`, `full_name: String`, `phone: String`, `role: UserRole`, `email_verified: bool/Boolean`, `is_active: bool/Boolean`, `created_at: String` | `GET /owner/staff` returns `Vec<StaffMemberDto>`. |
| `CreateStaffRequest` | Req (`R-021`) | `email: String`, `password: String`, `full_name: String`, `phone: String`, `role: UserRole` | — |
| `UpdateStaffRequest` | Req (`R-022`) | `role: Option<UserRole>/UserRole?`, `is_active: Option<bool>/Boolean?`, `full_name: Option<String>/String?`, `phone: Option<String>/String?` | All optional partial-patch fields (`Default`). |

### 3.3 Catalog, Product Images & Phase 8 Modifiers (`CatalogDto.kt`, `dto.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `CategoryDto` | Res (`R-023`, `R-025`..`R-027`) | `id: String`, `name: String`, `sort_order: i32/Int`, `is_active: bool/Boolean` | — |
| `CreateCategoryRequest` | Req (`R-026`) | `name: String`, `sort_order: i32/Int (def=0)`, `is_active: bool/Boolean (def=true)` | Rust matches Kotlin defaults. |
| `UpdateCategoryRequest` | Req (`R-027`) | `name: Option<String>`, `sort_order: Option<i32/Int>`, `is_active: Option<bool>` | Partial patch. |
| `ProductVariantDto` | Res (`R-023`, `R-024`, `R-031`..`R-032`, `R-034`) | `id: String`, `product_id: String`, `size_code: SizeCode`, `price_paise: i64/Long`, `is_active: bool` | — |
| `CreateVariantRequest` | Req (`R-031`) | `size_code: SizeCode`, `price_paise: i64/Long`, `is_active: bool (def=true)` | Rust `#[serde(default = "default_true")]` matches. |
| `UpdateVariantRequest` | Req (`R-032`) | `price_paise: Option<i64/Long>`, `is_active: Option<bool>` | Partial patch. |
| `CrustOptionDto` | Res (`R-023`, `R-036`..`R-038`) | `id: String`, `name: String`, `extra_price_paise: i64/Long`, `is_active: bool` | — |
| `CreateCrustRequest` | Req (`R-037`) | `name: String`, `extra_price_paise: i64/Long (def=0)`, `is_active: bool (def=true)` | Matches defaults. |
| `UpdateCrustRequest` | Req (`R-038`) | `name: Option<String>`, `extra_price_paise: Option<i64/Long>`, `is_active: Option<bool>` | Partial patch. |
| `ToppingDto` | Res (`R-023`, `R-039`..`R-041`) | `id: String`, `name: String`, `is_veg: bool`, `extra_price_paise: i64/Long`, `is_active: bool` | — |
| `CreateToppingRequest` | Req (`R-040`) | `name: String`, `is_veg: bool (def=true)`, `extra_price_paise: i64/Long (def=0)`, `is_active: bool (def=true)` | Matches defaults. |
| `UpdateToppingRequest` | Req (`R-041`) | `name: Option<String>`, `is_veg: Option<bool>`, `extra_price_paise: Option<i64/Long>`, `is_active: Option<bool>` | Partial patch. |
| `ProductImageDto` | Res (`R-023`, `R-024`, `R-044`..`R-046`) | `id: String`, `product_id: String`, `object_key: String`, `public_url: String`, `mime_type: String`, `size_bytes: i64/Long`, `status: ProductImageStatus`, `sort_order: i32/Int` | — |
| `CheeseOptionDto` | Res (`R-023`, `R-024`, `R-047`..`R-050`) | `id: String`, `product_id: String`, `name: String`, `extra_price_paise: i64/Long`, `is_active: bool`, `sort_order: i32/Int` | Phase 8 modifier DTO (`Phase8SerializationTest`). |
| `SauceOptionDto` | Res (`R-023`, `R-024`, `R-047`..`R-050`) | `id: String`, `product_id: String`, `name: String`, `extra_price_paise: i64/Long`, `is_active: bool`, `sort_order: i32/Int` | Phase 8 modifier DTO. |
| `StandardToppingDto` | Res (`R-023`, `R-024`, `R-047`..`R-050`) | `id: String`, `product_id: String`, `name: String`, `is_veg: bool`, `extra_price_paise: i64/Long`, `is_default: bool`, `is_active: bool`, `sort_order: i32/Int` | Phase 8 modifier DTO. |
| `HalfAndHalfConfigDto` | Res (`R-023`, `R-024`, `R-047`..`R-050`) | `id: String`, `product_id: String`, `name: String`, `left_topping_ids: Vec<String> (def=[])`, `right_topping_ids: Vec<String> (def=[])`, `half_and_half_surcharge_paise: i64/Long (def=0)`, `is_active: bool (def=true)`, `sort_order: i32/Int (def=0)` | Phase 8 modifier DTO. |
| `ProductDto` | Res (`R-023`, `R-024`, `R-028`..`R-030`) | `id: String`, `category_id: String`, `category_name: String`, `name: String`, `description: String`, `is_veg: bool`, `is_active: bool`, `is_taxable: bool`, `variants: Vec<ProductVariantDto> (def=[])`, `images: Vec<ProductImageDto> (def=[])`, `cheeses: Vec<CheeseOptionDto> (def=[])`, `sauces: Vec<SauceOptionDto> (def=[])`, `standard_toppings: Vec<StandardToppingDto> (def=[])`, `half_and_half_configs: Vec<HalfAndHalfConfigDto> (def=[])` | Backward-compatible `#[serde(default)]` verified. |
| `CreateProductRequest` | Req (`R-029`) | `category_id: String`, `name: String`, `description: String (def="")`, `is_veg: bool (def=true)`, `is_active: bool (def=true)`, `is_taxable: bool (def=true)` | Matches defaults. |
| `UpdateProductRequest` | Req (`R-030`) | `category_id: Option<String>`, `name: Option<String>`, `description: Option<String>`, `is_veg: Option<bool>`, `is_active: Option<bool>`, `is_taxable: Option<bool>` | Partial patch. |
| `PublicMenuResponse` | Res (`R-023`) | `categories: Vec<CategoryDto>`, `products: Vec<ProductDto>`, `crusts: Vec<CrustOptionDto>`, `toppings: Vec<ToppingDto>`, `cheeses: Vec<CheeseOptionDto> (def=[])`, `sauces: Vec<SauceOptionDto> (def=[])`, `standard_toppings: Vec<StandardToppingDto> (def=[])`, `half_and_half_configs: Vec<HalfAndHalfConfigDto> (def=[])`, `gst_bps: i32/Int`, `store_name: String`, `is_accepting_orders: bool` | Top-level + per-product modifier lists (`Phase8SerializationTest`). |
| `PresignProductImageRequest` | Req (`R-044`) | `mime_type: String`, `size_bytes: i64/Long`, `sort_order: i32/Int (def=0)` | Matches defaults. |
| `PresignProductImageResponse` | Res (`R-044`) | `image_id: String`, `object_key: String`, `upload_url: String`, `method: String (def="PUT")`, `required_headers: BTreeMap<String, String> (def={})`, `expires_in_seconds: i64/Long`, `public_url: String` | Client uploads binary image directly to `upload_url`. |
| `ConfirmProductImageRequest` | Req (`R-045`) | `image_id: String` | — |

### 3.4 Cart, Coupons & Pricing (`CartDto.kt`, `PricingDto.kt`, `dto.rs`, `coupons.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `CartValidationIssueDto` | Res (`R-051`..`R-053`, `R-062`) | `code: CartValidationIssueCode`, `message: String` | — |
| `CartItemInputDto` | Req (`R-052`, `R-053`, `R-061`, `R-062`) | `id: Option<String>`, `product_id: String`, `variant_id: String`, `crust_id: String`, `topping_ids: Vec<String> (def=[])`, `quantity: i32/Int`, `client_unit_price_paise: Option<i64/Long>`, `cheese_id: Option<String>`, `sauce_id: Option<String>`, `standard_topping_ids: Vec<String> (def=[])`, `half_and_half_config_id: Option<String>`, `half_and_half_left_topping_ids: Vec<String> (def=[])`, `half_and_half_right_topping_ids: Vec<String> (def=[])` | Backward-compatible defaults verified (`Phase8SerializationTest:221`). |
| `ReplaceCartRequest` | Req (`R-052`) | `items: Vec<CartItemInputDto> (def=[])` | `Default` empty allowed. |
| `ValidateCartRequest` | Req (`R-053`) | `items: Vec<CartItemInputDto> (def=[])` | `Default` empty allowed. |
| `CartToppingViewDto` | Res (`R-051`..`R-053`) | `id: String`, `name: String`, `is_veg: bool`, `extra_price_paise: i64/Long`, `is_active: bool` | — |
| `CartCheeseViewDto` | Res (`R-051`..`R-053`) | `id: String`, `name: String`, `extra_price_paise: i64/Long`, `is_active: bool` | Phase 8 modifier view. |
| `CartSauceViewDto` | Res (`R-051`..`R-053`) | `id: String`, `name: String`, `extra_price_paise: i64/Long`, `is_active: bool` | Phase 8 modifier view. |
| `CartStandardToppingViewDto` | Res (`R-051`..`R-053`) | `id: String`, `name: String`, `is_veg: bool`, `extra_price_paise: i64/Long`, `is_default: bool`, `is_removed: bool`, `is_active: bool` | `is_removed = is_default && unselected`. |
| `CartHalfAndHalfViewDto` | Res (`R-051`..`R-053`) | `half_and_half_config_id: String`, `name: String`, `left_topping_ids: Vec<String> (def=[])`, `right_topping_ids: Vec<String> (def=[])`, `left_toppings: Vec<CartToppingViewDto> (def=[])`, `right_toppings: Vec<CartToppingViewDto> (def=[])`, `half_and_half_surcharge_paise: i64/Long (def=0)`, `is_available: bool (def=true)` | Phase 8 modifier view. |
| `CartItemViewDto` | Res (`R-051`..`R-053`) | `id: String`, `product_id: String`, `product_name: String`, `is_veg: bool`, `image_url: Option<String>`, `variant_id: String`, `size_code: SizeCode`, `base_price_paise: i64/Long`, `crust_id: String`, `crust_name: String`, `crust_extra_price_paise: i64/Long`, `toppings: Vec<CartToppingViewDto>`, `quantity: i32/Int`, `unit_price_paise: i64/Long`, `line_total_paise: i64/Long`, `is_available: bool`, `issues: Vec<CartValidationIssueDto> (def=[])`, `cheese: Option<CartCheeseViewDto>`, `sauce: Option<CartSauceViewDto>`, `standard_toppings: Vec<CartStandardToppingViewDto> (def=[])`, `half_and_half: Option<CartHalfAndHalfViewDto>` | Full resolved line view. |
| `CartResponseDto` | Res (`R-051`..`R-053`) | `items: Vec<CartItemViewDto>`, `subtotal_paise: i64/Long`, `item_count: i32/Int`, `all_available: bool`, `issues: Vec<CartValidationIssueDto> (def=[])` | — |
| `CouponDto` | Res (`R-056`..`R-059`) | `id: String`, `code: String`, `discount_type: DiscountType`, `discount_value: i64/Long`, `max_discount_paise: Option<i64/Long>`, `min_order_paise: i64/Long`, `max_uses: Option<i32/Int>`, `max_uses_per_user: Option<i32/Int>`, `used_count: i32/Int`, `starts_at: Option<String>`, `ends_at: Option<String>`, `is_active: bool`, `created_at: String` | — |
| `CreateCouponRequest` | Req (`R-058`) | `code: String`, `discount_type: DiscountType`, `discount_value: i64/Long`, `max_discount_paise: Option<i64/Long>`, `min_order_paise: i64/Long` (**Kotlin `= 0L`**), `max_uses: Option<i32/Int>`, `max_uses_per_user: Option<i32/Int>`, `starts_at: Option<String>`, `ends_at: Option<String>`, `is_active: bool` (**Rust `def=true`**) | **Mismatch `DTO-02`:** Rust `coupons.rs:80` lacks `#[serde(default)]` on `min_order_paise`. |
| `UpdateCouponRequest` | Req (`R-059`) | `discount_type: Option<DiscountType>`, `discount_value: Option<i64/Long>`, `max_discount_paise: Option<i64/Long>`, `min_order_paise: Option<i64/Long>`, `max_uses: Option<i32/Int>`, `max_uses_per_user: Option<i32/Int>`, `starts_at: Option<String>`, `ends_at: Option<String>`, `is_active: Option<bool>` | All optional patch fields. |
| `CustomerCouponDto` | Res (`R-055`) | `code: String`, `discount_type: DiscountType`, `discount_value: i64/Long`, `max_discount_paise: Option<i64/Long>`, `min_order_paise: i64/Long`, `starts_at: Option<String>`, `ends_at: Option<String>`, `is_eligible: bool (Kotlin def=true)`, `estimated_discount_paise: i64/Long (Kotlin def=0L)`, `reason_if_ineligible: Option<String>` | Rust always populates `is_eligible` & `estimated_discount_paise` in response (`DTO-12`). |
| `AvailableCouponsResponse` | Res (`R-055`) | `subtotal_paise: i64/Long`, `coupons: Vec<CustomerCouponDto>` | — |
| `PricingQuoteRequest` | Req (`R-061`) | `items: Vec<CartItemInputDto>`, `fulfillment_type: FulfillmentType (def=DELIVERY)`, `address_id: Option<String>`, `pincode: Option<String>`, `coupon_code: Option<String>` | Matches Kotlin defaults (`fulfillment_type`). |
| `DeliveryZoneQuoteDto` | Res (`R-061`) | `pincode: String`, `area_name: String`, `min_order_paise: i64/Long`, `delivery_fee_paise: i64/Long`, `estimated_mins: i32/Int`, `is_serviceable: bool` | — |
| `AppliedCouponSummaryDto` | Res (`R-061`) | `code: String`, `discount_type: DiscountType`, `discount_value: i64/Long`, `discount_paise: i64/Long` | — |
| `PriceBreakdownDto` | Res (`R-061`) | `subtotal_paise: i64/Long`, `taxable_subtotal_paise: i64/Long`, `discount_paise: i64/Long`, `taxable_amount_paise: i64/Long`, `delivery_fee_paise: i64/Long`, `gst_bps: i32/Int`, `tax_paise: i64/Long`, `cgst_paise: i64/Long`, `sgst_paise: i64/Long`, `total_paise: i64/Long`, `cheese_extra_paise: i64/Long (def=0)`, `sauce_extra_paise: i64/Long (def=0)`, `standard_toppings_extra_paise: i64/Long (def=0)`, `half_and_half_surcharge_paise: i64/Long (def=0)`, `modifier_extra_paise: i64/Long (def=0)` | Matches `PricingEngine` & `pizzora_core_parity.json` (`quote_vectors`). |
| `PricingQuoteResponse` | Res (`R-061`) | `items: Vec<CartItemViewDto>`, `all_available: bool`, `issues: Vec<CartValidationIssueDto> (def=[])`, `delivery_zone: Option<DeliveryZoneQuoteDto>`, `applied_coupon: Option<AppliedCouponSummaryDto>`, `breakdown: PriceBreakdownDto` | — |

### 3.5 Orders, Checkout & Reorder (`OrderDto.kt`, `pizzora-db/orders.rs`, `dto.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `CheckoutRequest` | Req (`R-062`) | `items: Vec<CartItemInputDto>`, `fulfillment_type: FulfillmentType (def=DELIVERY)`, `schedule_type: ScheduleType (def=ASAP)`, `scheduled_slot_id: Option<String>`, `address_id: Option<String>`, `payment_method: PaymentMethod (def=RAZORPAY)`, `coupon_code: Option<String>`, `clear_cart: bool (def=true)` | Rust matches all Kotlin defaults (`dto.rs:495-513`). |
| `DeliveryAddressSnapshotDto` | Res (`R-062`, `R-064`, `R-066`..`R-068`, `R-070`, `R-078`) | `address_id: String (def="")`, `label: String`, `line1: String`, `line2: Option<String>`, `landmark: Option<String>`, `pincode: String`, `city: String` | Embedded `Option<DeliveryAddressSnapshotDto>` in `OrderDetailDto`. |
| `OrderItemDto` | Res (`R-062`, `R-064`..`R-070`, `R-078`) | `id: String`, `product_id: String`, `product_name: String`, `variant_size: String`, `crust_name: String`, `toppings: Vec<String>` (`Kotlin def=[]`, Rust no `#[serde(default)]` on response), `unit_price_paise: i64/Long`, `quantity: i32/Int`, `line_total_paise: i64/Long`, `variant_id: Option<String>`, `crust_id: Option<String>`, `cheese_id: Option<String>`, `sauce_id: Option<String>`, `topping_ids: Vec<String> (def=[])`, `standard_topping_ids: Vec<String> (def=[])`, `standard_topping_removed_ids: Vec<String> (def=[])`, `half_and_half_config_id: Option<String>`, `half_and_half_left_topping_ids: Vec<String> (def=[])`, `half_and_half_right_topping_ids: Vec<String> (def=[])`, `modifiers_snapshot: serde_json::Map<String, Value> / Map<String, String> (def={})` | **CRITICAL `DTO-07`:** Rust `modifiers_snapshot` MUST only contain scalar JSON **strings** so Android `Map<String, String>` decoder succeeds (`checkout.rs:535-574`). |
| `OrderStatusHistoryDto` | Res (`OrderDetailDto`) | `id: String`, `from_status: Option<OrderStatus>`, `to_status: OrderStatus`, `changed_by: Option<String>`, `reason: Option<String>`, `created_at: String` | Ordered `created_at ASC, id ASC`. |
| `PaymentAttemptSummaryDto` | Res (`PaymentSummaryDto`, `OrderPaymentStatusResponse`) | `id: String`, `attempt_number: i32/Int`, `method: PaymentMethod`, `status: PaymentAttemptStatus`, `amount_paise: i64/Long`, `idempotency_receipt: String`, `gateway_order_id: Option<String>`, `gateway_payment_id: Option<String>`, `failure_code: Option<String>`, `failure_reason: Option<String>`, `expires_at: Option<String>`, `created_at: String` | — |
| `PaymentSummaryDto` | Res (`OrderDetailDto`, `OrderPaymentStatusResponse`) | `id: String`, `method: PaymentMethod`, `status: PaymentStatus`, `amount_paise: i64/Long`, `captured_paise: i64/Long`, `refunded_paise: i64/Long`, `currency: String` (`Kotlin def="INR"`), `latest_attempt: Option<PaymentAttemptSummaryDto>` | Always `"INR"` from DB/service. |
| `OrderSummaryDto` | Res (`R-063`, `R-065`) | `id: String`, `order_number: String`, `fulfillment_type: FulfillmentType`, `schedule_type: ScheduleType`, `status: OrderStatus`, `version: i64/Long`, `total_paise: i64/Long`, `item_count: i32/Int`, `payment_method: PaymentMethod`, `payment_status: PaymentStatus`, `is_priority: bool`, `created_at: String`, `expires_at: Option<String>`, `item_preview_summary: Option<String>` | Phase 8 `item_preview_summary` verified (`Phase8SerializationTest`). |
| `OrderListResponse` | Res (`R-063`, `R-065`) | `orders: Vec<OrderSummaryDto>` | — |
| `OrderDetailDto` | Res (`R-064`, `R-066`..`R-068`, `R-070`, `R-078`) | `id: String`, `order_number: String`, `customer_id: String`, `fulfillment_type: FulfillmentType`, `schedule_type: ScheduleType`, `scheduled_slot_id: Option<String>`, `delivery_address: Option<DeliveryAddressSnapshotDto>`, `status: OrderStatus`, `version: i64/Long`, `subtotal_paise: i64/Long`, `discount_paise: i64/Long`, `delivery_fee_paise: i64/Long`, `tax_paise: i64/Long`, `cgst_paise: i64/Long`, `sgst_paise: i64/Long`, `total_paise: i64/Long`, `gst_bps_snapshot: i32/Int`, `coupon_code_snapshot: Option<String>`, `is_priority: bool`, `accepted_at: Option<String>`, `prep_started_at: Option<String>`, `ready_at: Option<String>`, `completed_at: Option<String>`, `expires_at: Option<String>`, `created_at: String`, `items: Vec<OrderItemDto>`, `status_history: Vec<OrderStatusHistoryDto>`, `payment: PaymentSummaryDto` | — |
| `CheckoutResponse` | Res (`R-062`) | `order: OrderDetailDto`, `idempotent_replay: bool (def=false)` | `201 Created` (fresh) or `200 OK` (`idempotent_replay=true`). |
| `CancelOrderRequest` | Req (`R-067`, `R-068`) | `reason: Option<String> (def=null)` | Accepted via `OptionalJson<CancelOrderRequest>` (empty body ok). |
| `ReorderItemDto` | Res (`R-069` — **`camelCase`**) | `orderItemId: String`, `productId: String`, `productName: String`, `variantId: Option<String>`, `crustId: Option<String>`, `cheeseId: Option<String>`, `sauceId: Option<String>`, `toppingIds: Vec<String> (def=[])`, `standardToppingIds: Vec<String> (def=[])`, `standardToppingRemovedIds: Vec<String> (def=[])`, `halfAndHalfConfigId: Option<String>`, `halfAndHalfLeftToppingIds: Vec<String> (def=[])`, `halfAndHalfRightToppingIds: Vec<String> (def=[])`, `quantity: i32/Int`, `isAvailable: bool`, `issues: Vec<String> (def=[])` | Canonical Rust copy in `pizzora-db/orders.rs`; duplicate in `dto.rs` (`DTO-10`). Semantic reorder parity open in `BL-05` (`M6-04`). |
| `ReorderUnavailableDto` | Res (`R-069` — **`camelCase`**) | `orderItemId: String`, `productName: String`, `modifierType: String`, `modifierId: String`, `modifierName: String`, `reason: ReorderUnavailableReason` | `camelCase` (`Phase8SerializationTest`). |
| `ReorderResponseDto` | Res (`R-069` — **`camelCase`**) | `orderId: String`, `canReorder: bool`, `items: Vec<ReorderItemDto> (def=[])`, `unavailable: Vec<ReorderUnavailableDto> (def=[])`, `warnings: Vec<String> (def=[])` | `camelCase` (`Phase8SerializationTest`). |

### 3.6 Payments, Refunds & Razorpay Webhook (`PaymentDto.kt`, `pizzora-payments/src/dto.rs`, `webhook.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `RefundDto` | Res (`OrderPaymentStatusResponse`, `R-078`) | `id: String`, `payment_id: String`, `order_id: String`, `amount_paise: i64/Long`, `status: RefundStatus`, `gateway_refund_id: Option<String>`, `reason: Option<String>`, `created_at: String` | — |
| `OrderPaymentStatusResponse` | Res (`R-073`) | `order_id: String`, `order_status: OrderStatus`, `payment: PaymentSummaryDto`, `attempts: Vec<PaymentAttemptSummaryDto> (def=[])`, `refunds: Vec<RefundDto> (def=[])` | — |
| `RetryPaymentRequest` | Req (`R-074`) | `idempotency_key: Option<String> (def=null)` | Optional body (`OptionalJson`); header `Idempotency-Key` also supported. |
| `FailPaymentAttemptRequest` | Req (`R-075`) | `reason: Option<String> (def=null)`, `gateway_order_id: Option<String> (def=null)`, `error_code: Option<String> (def=null)` | Optional body (`OptionalJson`). |
| `VerifyRazorpayPaymentRequest` | Req (`R-076`) | `razorpay_order_id: String`, `razorpay_payment_id: String`, `razorpay_signature: String` | — |
| `VerifyRazorpayPaymentResponse` | Res (`R-076`) | `verified: bool`, `order_id: String`, `order_status: OrderStatus`, `payment_status: PaymentStatus`, `message: String` | — |
| `OwnerRefundRequest` | Req (`R-078`) | `amount_paise: Option<i64/Long> (def=null)`, `reason: Option<String> (def=null)`, `idempotency_key: Option<String> (def=null)` | Optional body (`OptionalJson`). `R-078` returns `OrderDetailDto`. |
| **Razorpay Webhook Inbound JSON** | Req (`R-077` — External Razorpay JSON) | `event: String` (`"payment.captured"` / `"payment.failed"` / `"refund.processed"` / `"refund.failed"`), `created_at: Option<i64>`, `payload.payment.entity.{id, order_id, amount, status, error_code, error_description}`, `payload.refund.entity.{id, payment_id, amount, status, notes}` | Parsed dynamically (`serde_json::Value`) **only after** raw-body `X-Razorpay-Signature` HMAC verification (`webhook.rs:76-276`). *(Note: `GatewayOrderResult`, `GatewayPaymentResult`, `GatewayRefundResult` in `pizzora-payments/src/dto.rs` are gateway-internal, never public API DTOs.)* |

### 3.7 Kitchen Display System (KDS) (`KdsDto.kt`, `RealtimeDto.kt`, `dto.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `KdsTicketItemDto` | Res (`KdsTicketDto`) | `product_name: String`, `variant_size: String`, `crust_name: String`, `toppings: Vec<String> (def=[])`, `quantity: i32/Int` | Note: KDS item uses summary view (`product_name`, `variant_size`, `crust_name`, `toppings`, `quantity`), not full `OrderItemDto`. |
| `KdsTicketDto` | Res (`R-079`, `R-080`..`R-084`) | `order_id: String`, `order_number: String`, `fulfillment_type: FulfillmentType`, `schedule_type: ScheduleType`, `status: OrderStatus`, `version: i64/Long`, `is_priority: bool`, `item_count: i32/Int`, `items: Vec<KdsTicketItemDto>`, `created_at: String`, `accepted_at: Option<String>`, `prep_started_at: Option<String>`, `ready_at: Option<String>`, `scheduled_slot_id: Option<String>` | Returned directly by `KdsTicketActionResponse.ticket`. |
| `KdsTicketsResponse` | Res (`R-079`) | `tickets: Vec<KdsTicketDto>`, `server_now: String` | — |
| `KdsActionRequest` | Req (`R-080`..`R-083`) | `reason: Option<String> (def=null)` | Optional body (`OptionalJson`). |
| `UpdateOrderPriorityRequest` | Req (`R-084`) | `is_priority: bool`, `reason: Option<String> (def=null)` | — |
| `KdsTicketActionResponse` | Res (`R-080`..`R-084`) | `ticket: KdsTicketDto` | — |
| `TransitionOrderStatusRequest` | Req (`R-070`) | `status: OrderStatus`, `reason: Option<String> (def=null)` | Shared across `POST /owner/orders/{id}/transition`. |

### 3.8 Owner Config, Dashboard, Zones & Scheduled Slots (`OwnerDto.kt`, `ZonesAndSlotsDto.kt`, `dto.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `PublicConfigResponse` | Res (`R-024`, `GET /config/public`) | `store_name: String`, `is_accepting_orders: bool`, `gst_bps: i32/Int`, `currency: String (def="INR")`, `razorpay_key_id: Option<String>` | Public config for Razorpay checkout key & store status. |
| `RestaurantSettingsDto` | Res (`R-085`, `R-086`) | `store_name: String`, `is_accepting_orders: bool`, `gst_bps: i32/Int`, `default_prep_mins: i32/Int`, `updated_at: String` | — |
| `UpdateRestaurantSettingsRequest` | Req (`R-086`) | `store_name: Option<String>`, `is_accepting_orders: Option<bool>`, `gst_bps: Option<i32/Int>`, `default_prep_mins: Option<i32/Int>` | Partial patch. |
| `OwnerDashboardResponse` | Res (`R-087`) | `store_name: String`, `is_accepting_orders: bool`, `pending_payment_orders: i64/Long`, `placed_orders: i64/Long`, `active_kitchen_orders: i64/Long`, `completed_today_orders: i64/Long`, `today_revenue_paise: i64/Long`, `low_stock_count: i64/Long`, `active_zones_count: i64/Long`, `active_coupons_count: i64/Long`, `server_now: String` | — |
| `DeliveryZoneDto` | Res (`R-089`..`R-091`) | `id: String`, `pincode: String`, `area_name: String`, `min_order_paise: i64/Long`, `delivery_fee_paise: i64/Long`, `estimated_mins: i32/Int`, `is_active: bool` | `GET /owner/delivery-zones` returns `Vec<DeliveryZoneDto>`. |
| `DeliveryZoneCheckResponse` | Res (`R-088`) | `pincode: String`, `is_serviceable: bool`, `zone: Option<DeliveryZoneDto>` | — |
| `CreateDeliveryZoneRequest` | Req (`R-090`) | `pincode: String`, `area_name: String`, `min_order_paise: i64/Long (def=0)`, `delivery_fee_paise: i64/Long (def=0)`, `estimated_mins: i32/Int (def=30)`, `is_active: bool (def=true)` | Rust `dto.rs` matches all 4 Kotlin defaults (`default_mins_30`, `default_true`, `0`). |
| `UpdateDeliveryZoneRequest` | Req (`R-091`) | `area_name: Option<String>`, `min_order_paise: Option<i64/Long>`, `delivery_fee_paise: Option<i64/Long>`, `estimated_mins: Option<i32/Int>`, `is_active: Option<bool>` | Partial patch. |
| `ScheduledSlotDto` | Res (`R-092`, `R-093`, `R-094`) | `id: String`, `slot_date: String` (IST `YYYY-MM-DD`), `start_time: String`, `end_time: String`, `fulfillment_type: FulfillmentType`, `max_capacity: i32/Int`, `reserved_count: i32/Int`, `remaining_capacity: i32/Int`, `cutoff_at: String`, `is_active: bool` | — |
| `AvailableSlotsResponse` | Res (`R-092`) | `date: String`, `fulfillment_type: FulfillmentType`, `slots: Vec<ScheduledSlotDto>`, `server_now: String` | — |
| `CreateScheduledSlotRequest` | Req (`R-093`) | `slot_date: String`, `start_time: String`, `end_time: String`, `fulfillment_type: FulfillmentType`, `max_capacity: i32/Int`, `cutoff_at: Option<String>`, `cutoff_minutes_before_start: Option<i32/Int>`, `is_active: bool (def=true)` | Matches defaults. |
| `UpdateScheduledSlotRequest` | Req (`R-094`) | `cutoff_at: Option<String>`, `cutoff_minutes_before_start: Option<i32/Int>`, `max_capacity: Option<i32/Int>`, `is_active: Option<bool>` | Partial patch. |

### 3.9 Inventory & Recipes (`InventoryDto.kt`, `pizzora-db/inventory.rs`, `dto.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `InventoryItemDto` | Res (`R-095`..`R-098`, `OperationsReportResponse`) | `id: String`, `name: String`, `unit: IngredientUnit`, `stock_qty: i64/Long`, `reserved_qty: i64/Long`, `available_qty: i64/Long`, `low_stock_threshold: i64/Long`, `is_low_stock: bool`, `is_active: bool` | — |
| `InventoryLedgerEntryDto` | Res (`R-099`) | `id: String`, `ingredient_id: String`, `order_id: Option<String>`, `delta_qty: i64/Long`, `reason: InventoryLedgerReason`, `note: Option<String>`, `created_by: Option<String>`, `created_at: String` | — |
| `CreateIngredientRequest` | Req (`R-096`) | `name: String`, `unit: IngredientUnit`, `low_stock_threshold: i64/Long` (**Kotlin `= 0L`**), `initial_stock_qty: i64/Long` (**Kotlin `= 0L`**), `is_active: bool (def=true)` | **Mismatch `DTO-03`:** Rust `inventory.rs:116-117` lacks `#[serde(default)]` on `low_stock_threshold` & `initial_stock_qty`. |
| `UpdateIngredientRequest` | Req (`R-097`) | `name: Option<String>`, `unit: Option<IngredientUnit>`, `low_stock_threshold: Option<i64/Long>`, `is_active: Option<bool>` | Partial patch. |
| `AdjustInventoryRequest` | Req (`R-098`) | `ingredient_id: String`, `delta_qty: i64/Long`, `reason: InventoryLedgerReason` (**Kotlin `= MANUAL_ADJUST`**), `note: Option<String>` | **Mismatch `DTO-01` (`BL-06`):** Rust `inventory.rs:135` lacks `#[serde(default)]` defaulting to `MANUAL_ADJUST`. |
| `RecipeIngredientLineRequest` | Req (`PutRecipeRequest`) | `ingredient_id: String`, `qty_required: i64/Long` | — |
| `RecipeIngredientLineDto` | Res (`RecipeBindingDto`) | `ingredient_id: String`, `ingredient_name: String`, `unit: IngredientUnit`, `qty_required: i64/Long` | — |
| `RecipeBindingDto` | Res (`R-094`, `R-095` — Inventory/Recipes) | `target_type: RecipeTargetType`, `target_id: String`, `target_label: String`, `ingredients: Vec<RecipeIngredientLineDto> (def=[])` | — |
| `RecipesOverviewResponse` | Res (`GET /owner/recipes`) | `recipes: Vec<RecipeBindingDto>` | — |
| `PutRecipeRequest` | Req (`PUT /owner/recipes`) | `target_type: RecipeTargetType`, `target_id: String`, `ingredients: Vec<RecipeIngredientLineRequest> (def=[])` | Matches defaults. |

### 3.10 Notifications (`NotificationDto.kt`, `pizzora-db/notifications.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `NotificationInboxItemDto` | Res (`NotificationInboxResponse`, `MarkNotificationReadResponse`) | `id: String`, `event_id: String`, `title: String`, `body: String`, `category: String`, `reference_id: Option<String>`, `is_read: bool`, `delivery_status: NotificationDeliveryStatus`, `created_at: String` | — |
| `NotificationInboxResponse` | Res (`R-079`) | `notifications: Vec<NotificationInboxItemDto>`, `unread_count: i64 / Int`, `server_now: String` | **Mismatch `DTO-04`:** Rust `i64` vs Kotlin `Int` (`32-bit`). |
| `MarkNotificationReadResponse` | Res (`R-080`) | `notification: NotificationInboxItemDto`, `unread_count: i64 / Int` | **Mismatch `DTO-04`:** Rust `i64` vs Kotlin `Int`. |
| `MarkAllNotificationsReadResponse` | Res (`R-081`) | `marked_count: i64 / Int`, `unread_count: i64 / Int` | **Mismatch `DTO-04`:** Rust `i64` vs Kotlin `Int`. |
| `NotificationPreferencesDto` | Res (`R-082`, `R-083`) | `user_id: String`, `order_updates: bool`, `promo_alerts: bool`, `kds_sound_enabled: bool`, `updated_at: String` | — |
| `UpdateNotificationPreferencesRequest` | Req (`R-083`) | `order_updates: Option<bool>`, `promo_alerts: Option<bool>`, `kds_sound_enabled: Option<bool>` | Partial patch (`Default`). |

### 3.11 Reports & Audit Logs (`ReportingAndAuditDto.kt`, `dto.rs`, `audit.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `DailySalesBucketDto` | Res (`SalesReportResponse`) | `date: String`, `order_count: i32/Int`, `gross_sales_paise: i64/Long`, `refunded_paise: i64/Long`, `net_sales_paise: i64/Long` | IST day buckets (`YYYY-MM-DD`). |
| `TopSellingProductDto` | Res (`SalesReportResponse`) | `product_id: String`, `product_name: String`, `quantity_sold: i32/Int`, `gross_revenue_paise: i64/Long` | — |
| `CouponRoiDto` | Res (`R-101`) | Kotlin (`ReportingAndAuditDto.kt:25-32`): `coupon_id`, `code`, `redemption_count: Int`, `total_discount_paise: Long`, `gross_order_revenue_paise: Long`, `net_order_revenue_paise: Long`. **Rust `dto.rs:930-940` adds:** `discount_type: DiscountType`, `discount_value: i64`, `max_discount_paise: Option<i64>`. | **Mismatch `DTO-06`:** Rust emits 3 extra fields not in Kotlin/Ktor (`ignoreUnknownKeys = true` allows Android decode, but breaks strict schema equality / Ktor fixture parity). |
| `SalesReportResponse` | Res (`R-101`) | `start_date: String`, `end_date: String`, `timezone: String (def="Asia/Kolkata")`, `order_count: i32/Int`, `cancelled_order_count: i32/Int`, `subtotal_paise: i64/Long`, `discount_paise: i64/Long`, `delivery_fee_paise: i64/Long`, `tax_paise: i64/Long`, `cgst_paise: i64/Long`, `sgst_paise: i64/Long`, `gross_sales_paise: i64/Long`, `refunded_paise: i64/Long`, `pending_refunds_paise: i64/Long`, `net_sales_paise: i64/Long`, `daily_breakdown: Vec<DailySalesBucketDto> (def=[])`, `top_products: Vec<TopSellingProductDto> (def=[])`, `coupon_performance: Vec<CouponRoiDto> (def=[])`, `server_now: String` | — |
| `OperationalStockMovementDto` | Res (`OperationsReportResponse`) | `ingredient_id: String`, `ingredient_name: String`, `unit: IngredientUnit`, `restocked_qty: i64/Long`, `consumed_qty: i64/Long`, `restored_qty: i64/Long`, `wastage_qty: i64/Long` | — |
| `OperationsReportResponse` | Res (`R-102`) | `start_date: String`, `end_date: String`, `timezone: String (def="Asia/Kolkata")`, `prep_sla_minutes: i32/Int`, `total_orders: i32/Int`, `completed_orders: i32/Int`, `cancelled_orders: i32/Int`, `expired_orders: i32/Int`, `delivery_orders: i32/Int`, `pickup_orders: i32/Int`, `scheduled_orders: i32/Int`, `measured_prep_orders: i32/Int`, `avg_prep_minutes: f64/Double`, `max_prep_minutes: f64/Double`, `avg_completion_minutes: f64/Double`, `sla_breached_count: i32/Int`, `sla_compliance_percent: f64/Double`, `restocked_units: i64/Long`, `consumed_units: i64/Long`, `restored_units: i64/Long`, `wastage_units: i64/Long`, `stock_movements: Vec<OperationalStockMovementDto> (def=[])`, `low_stock_items: Vec<InventoryItemDto> (def=[])`, `server_now: String` | Uses finite `f64`/`Double` metrics. |
| `AuditLogEntryDto` | Res (`R-103`) | `id: String`, `actor_user_id: Option<String>`, `actor_role: String`, `action: String`, `entity_type: String`, `entity_id: String`, `before_json: Option<String>`, `after_json: Option<String>`, `correlation_id: Option<String>`, `ip_address: Option<String>`, `created_at: String` | `before_json`/`after_json` are serialized JSON strings (`::text`), not nested JSON objects. |
| `AuditLogsResponse` | Res (`R-103`) | `entries: Vec<AuditLogEntryDto>`, `next_cursor: Option<String>`, `has_more: bool (def=false)`, `server_now: String` | Cursor is base64 `"<created_at_iso>|<uuid>"`. |

### 3.12 Realtime, WebSocket Frames & Event Payloads (`RealtimeDto.kt`, `dto.rs`, `services/realtime.rs`, `workers/broadcast.rs`)

| DTO Name | Direction / Routes | Exact Wire Schema & Defaults | Contract Notes |
|---|---|---|---|
| `RealtimeEventDto` | Res (`R-084`, `R-085`) | `event_id: String`, `stream_seq: i64/Long`, `event_type: String`, `aggregate_type: String`, `aggregate_id: String`, `aggregate_version: i64/Long`, `payload: serde_json::Map<String, Value> / JsonObject`, `sequenced_at: Option<String>`, `created_at: String` | **Dup `DTO-09`:** Identical struct duplicated in `pizzora-api/dto.rs` & `pizzora-workers/broadcast.rs`. |
| `EventsReplayResponse` | Res (`R-084` / `GET /events/replay`) | `events: Vec<RealtimeEventDto>`, `server_high_water_seq: i64/Long`, `has_more: bool (def=false)`, `server_now: String` | — |
| `WsEventsFrame` | WS Push (`R-085` / `/ws/v1/events`) | `type: String` (`"EVENTS"` or `"HEARTBEAT"`), `events: Vec<RealtimeEventDto> (def=[])`, `server_high_water_seq: i64/Long`, `server_now: String`, `resumed_from_seq: Option<i64/Long>` (**Rust `skip_serializing_if = "Option::is_none"`**) | **Diff `DTO-11`:** Rust omits `resumed_from_seq` when `None` (whereas Kotlin `encodeDefaults=true` would write `null`). Compatible with Kotlin `= null` default. |
| `RedisRealtimePubSubMessage` | Internal Redis (`pizzora:realtime:events`) | `wire_event: RealtimeEventDto` (`#[serde(alias = "wireEvent")]`), `rooms: BTreeSet<String> / Set<String>` | Matches Ktor `RealtimeModels.kt` (`@SerialName` default `wireEvent` handled by `alias`!). |

#### Emitted Realtime Event Types & `payload` Keys (`broadcast.rs` / `services/realtime.rs` / `RealtimeEventMapper.kt`)

| Raw `outbox_events.event_type` | Wire `RealtimeEventDto.event_type` | Expected `payload` Keys Consumed by Android (`OrdersViewModel`, `KdsViewModel`, `NotificationsViewModel`) | Internal / Filtered |
|---|---|---|---|
| `PAYMENT_GATEWAY_ORDER_REQUESTED`, `REFUND_REQUESTED`, `EMAIL_DELIVERY_REQUESTED` | *(Filtered — NEVER broadcast)* | Gateway / Refund / Encrypted Email worker command payloads | Excluded by `is_internal_worker_command`. |
| `PAYMENT_GATEWAY_READY` | `"payment.gateway_ready"` | `order_id`, `customer_id`, `payment_id`, `payment_attempt_id`, `gateway_order_id`, (`order_number`) | Triggers Razorpay sheet / order refresh. |
| `ORDER_PLACED` | `"order.created"` | `order_id`, `order_number`, `customer_id`, `status` (`"PLACED"`), `version`, `payment_method`, `total_paise` | Routed to user, KDS, owner. |
| `ORDER_STATUS_CHANGED`, `ORDER_CANCELLED`, `ORDER_EXPIRED` | `"order.status_changed"` | `order_id`, `order_number`, `customer_id`, `from_status`, `to_status`, `version` | `KdsViewModel` checks `to_status` / `from_status`. |
| `ORDER_PRIORITY_CHANGED` | `"order.priority_changed"` | `order_id`, `order_number`, `customer_id`, `is_priority`, `version` | Routed to user, KDS, owner. |
| `KITCHEN_ACKNOWLEDGED` | `"kitchen.acknowledged"` | `order_id`, `order_number`, `customer_id`, `version` | Routed to user, KDS, owner. |
| `INVENTORY_LOW_STOCK` | `"inventory.low_stock"` | `ingredient_id`, `ingredient_name`, `available_qty`, `low_stock_threshold` | Owner dashboard only. |
| `OWNER_DASHBOARD_UPDATED` | `"owner.dashboard_updated"` | Optional summary keys | Owner dashboard only. |
| `NOTIFICATION_CREATED` | `"notification.created"` | `user_id`, notification fields | User room. |

### 3.13 Axum HTTP Query Parameter Structs (`routes/*.rs` — Verified 12 Query Structs)

| Query Struct | Route File | Routes | Exact Query Parameter Names & Types |
|---|---|---|---|
| `AvailableCouponsQuery` | `commerce.rs:19` | `R-055` | `subtotal_paise: Option<i64>` (default `0`) |
| `KdsTicketsQuery` | `kitchen.rs:18` | `R-079` | `include_completed: Option<bool>` (`false`), `status: Option<String>`, `limit: Option<i64>` (`100`, clamped `1..=100`) |
| `CustomerOrdersQuery` | `orders_payments.rs:24` | `R-063` | `limit: Option<i64>` (`50`, clamped `1..=100`) |
| `OwnerOrdersQuery` | `orders_payments.rs:29` | `R-065` | `status: Option<String>`, `limit: Option<i64>` (`50`, clamped `1..=100`) |
| `PincodeCheckQuery` | `owner_ops.rs:73` | `R-088` | `pincode: Option<String>` (`""`) |
| `SlotsQuery` | `owner_ops.rs` | `R-092`, `R-092b` | `slot_type: Option<String>`, `fulfillment_type: Option<String>` (alias fallback), `date: Option<String>` (IST `YYYY-MM-DD`) |
| `InventoryLedgerQuery` | `owner_ops.rs:248` | `R-099` | `ingredient_id: Option<String>`, `limit: Option<i64>` (`50`, clamped `1..=200`) |
| `NotificationsQuery` | `owner_ops.rs:356` | `R-079` | `unread: Option<bool>` (`false`), `limit: Option<i64>` (`50`, clamped `1..=100`) |
| `ReportRangeQuery` | `owner_ops.rs:425` | `R-101`, `R-102` | `start_date: Option<String>`, `end_date: Option<String>` (IST `YYYY-MM-DD`; 7d default, max 366d) |
| `AuditLogsQuery` | `owner_ops.rs:431` | `R-103` | `entity_type: Option<String>`, `action: Option<String>`, `entity_id: Option<String>`, `cursor: Option<String>`, `limit: Option<i64>` (`50`, clamped `1..=100`) |
| `ReplayQuery` | `realtime.rs:16` | `R-084` | `since_seq: Option<i64>` (`0`), `limit: Option<i64>` (`100`, clamped `1..=200`) |
| `WsEventsQuery` | `realtime.rs:22` | `R-085` | `ticket: Option<String>`, `since_seq: Option<i64>` |

---

## 4. DTO Mismatch, Default Parity & Action Register (`M1-03`)

Every structural, serialization, type-width, default-value, and duplication divergence surfaced across `shared/contracts/*.kt`, Ktor `backend/`, Android `PizzoraApiClient.kt`, and Rust crates (`pizzora-core`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-api`, `pizzora-workers`) is cataloged below.

| ID | Affected DTO & Field(s) | Exact Divergence (`Kotlin/Ktor` vs `Rust`) | Severity & Runtime Impact | Required Remediation & Milestone |
|---|---|---|---|---|
| **DTO-01** *(matches **`BL-06`**)* | `AdjustInventoryRequest.reason` (`InventoryDto.kt:42` vs `pizzora-db/inventory.rs:135`) | Kotlin defaults `reason = InventoryLedgerReason.MANUAL_ADJUST`. Rust requires `reason` with no `#[serde(default)]`. | **Medium:** Raw/legacy JSON callers omitting `reason` receive `400 MALFORMED_REQUEST` from Rust (`M8-11`). *(Current Android with `encodeDefaults=true` sends `reason`, so passes.)* | Add `#[serde(default = "default_manual_adjust")]` in `pizzora-db/src/inventory.rs` (`M8-11`). |
| **DTO-02** | `CreateCouponRequest.min_order_paise` (`PricingDto.kt:28` vs `pizzora-db/coupons.rs:80`) | Kotlin defaults `minOrderPaise: Long = 0L`. Rust requires `min_order_paise: i64` with no `#[serde(default)]`. | **Medium:** Omitting `min_order_paise` succeeds in Ktor and fails with `400 MALFORMED_REQUEST` in Rust (`M5-05`). | Add `#[serde(default)]` to `CreateCouponRequest.min_order_paise` (`i64::default() == 0`) in `pizzora-db/src/coupons.rs` (`M5-05`). |
| **DTO-03** | `CreateIngredientRequest.low_stock_threshold`, `initial_stock_qty` (`InventoryDto.kt:24-25` vs `pizzora-db/inventory.rs:116-117`) | Kotlin defaults both to `0L`. Rust requires both non-nullable `i64` fields with no `#[serde(default)]`. | **Medium:** Omitting either field succeeds in Ktor and fails with `400 MALFORMED_REQUEST` in Rust (`M8-11`). | Add `#[serde(default)]` to both fields in `pizzora-db/src/inventory.rs` (`M8-11`). |
| **DTO-04** | Notification count fields: `NotificationInboxResponse.unread_count`, `MarkNotificationReadResponse.unread_count`, `MarkAllNotificationsReadResponse.{marked_count, unread_count}` (`NotificationDto.kt` vs `pizzora-db/notifications.rs:58-74`) | Kotlin types these fields as `Int` (signed 32-bit); Rust types them as `i64` (signed 64-bit, directly from PG `COUNT(*)::bigint`). | **Low (Latent):** Identical JSON number syntax for counts `< 2^31`; values `> 2,147,483,647` would crash Android `Int` decoding. Also keep consistent with other summary counts (`OrderSummaryDto.item_count: i32`, `DailySalesBucketDto.order_count: i32`). | Document `0..=i32::MAX` invariant or clamp/narrow to `i32` in Rust `notifications.rs` during `M8-06` (no wire change for normal values). |
| **DTO-05** | `HealthReadinessResponse.service` (`ApiEnvelope.kt:45` vs `pizzora-api/health.rs:16,68`) | Kotlin defaults `service = "pizzora-backend"`; Rust sets `"pizzora-api"`. Worker `:8081` uses `WorkerHealthResponse` (`"pizzora-worker"`, no `DEGRADED`). | **Info / Intentional:** Typed as `String`, harmless to decoders, but infra health-check scripts must not hardcode `"pizzora-backend"`. | Keep `"pizzora-api"` / `"pizzora-worker"`; document in infra health assertions (`M10-06`, `M11-03`). |
| **DTO-06** | `CouponRoiDto` (`ReportingAndAuditDto.kt:25-32` vs `pizzora-api/dto.rs:930-940`) | Rust adds 3 fields (`discount_type: DiscountType`, `discount_value: i64`, `max_discount_paise: Option<i64>`) absent in Kotlin `shared/contracts` and Ktor `ReportingService.kt:193-200`. | **Low:** Android decodes safely (`ignoreUnknownKeys = true`), **but fails strict exact-key JSON golden comparison** against Ktor unless resolved. | Either drop from Ktor/Rust comparison or add optional defaulted fields to `ReportingAndAuditDto.kt` (`M8-10` / `M9-02`). |
| **DTO-07** | `OrderItemDto.modifiers_snapshot` (`OrderDto.kt:53` vs `pizzora-db/orders.rs:91`) | Kotlin types `Map<String, String>`; Rust types `serde_json::Map<String, serde_json::Value>`. | **High Invariant:** `checkout.rs:535-574` writes `Value::String` only. If any future Rust writer or DB migration inserts a non-string JSON value (array/number/bool/object), Android throws `SerializationException`. | Enforce string-only invariant test in `M5-07` / `M6-02`; keep `orders.rs` reader tolerant or normalize scalars to string. |
| **DTO-08** | `LogoutRequest` (`AuthDto.kt:37-39` vs `pizzora-auth` / `routes/auth.rs:135`) & `LogoutAll` (`BL-14`) | `LogoutRequest` exists in Kotlin `shared/contracts`, is unused by Ktor `AuthRoutes.kt:82-86` and absent from Rust `routes/auth.rs` (`R-010` takes no body). Meanwhile user-initiated `logout-all-devices` (`BL-14` #4) has no DTO yet. | **Info / Tracking:** No live break (`R-010` ignores body). | Keep `R-010` bodyless for backward compatibility; specify any M4 session/logout-all DTO (`M4-02`, `M9-02`) cleanly without breaking `AuthDto.kt`. |
| **DTO-09** | `RealtimeEventDto` & `RedisRealtimePubSubMessage` duplicated across `pizzora-api` and `pizzora-workers` | Defined identically in both `pizzora-api/src/{dto.rs, services/realtime.rs}` and `pizzora-workers/src/broadcast.rs`. | **Low (Maintenance Drift Risk):** Any future field addition must update both crates unless consolidated into a shared crate (`pizzora-db`/`pizzora-core`). | Verify wire equality or consolidate cleanly in `M7-09` / `M8-07`. |
| **DTO-10** | `ReorderUnavailableReason`, `ReorderItemDto`, `ReorderUnavailableDto`, `ReorderResponseDto` duplicated in `pizzora-db/orders.rs:1395-1461` and `pizzora-api/dto.rs:579-645` | Both definitions currently match `#[serde(rename_all = "camelCase")]`, while `orders_payments.rs:6` imports from `pizzora_db`, leaving `dto.rs` copy unused dead code. Companion semantic reorder logic bugs tracked in `BL-05`. | **Medium (Drift Hazard):** Unimported `dto.rs` copy could diverge if modified independently. | Remove duplicate `Reorder*` definitions from `pizzora-api/src/dto.rs` (re-export from `pizzora_db`) and fix `BL-05` in `M6-04`. |
| **DTO-11** | `WsEventsFrame.resumed_from_seq` (`RealtimeDto.kt:50` vs `pizzora-api/dto.rs:1044`) | Rust sets `#[serde(default, skip_serializing_if = "Option::is_none")]`, omitting `"resumed_from_seq"` when `None`. Kotlin `encodeDefaults = true` emits `"resumed_from_seq": null`. | **Low:** Compatible with Android (`= null` default in `RealtimeDto.kt`), but golden JSON assertions must expect key omission when `None` in Rust. | Preserve behavior (explicitly documented); verify in `M8-07`/`M8-08` WS tests. |
| **DTO-12** | Response non-`Option` fields lacking `#[serde(default)]` in Rust (`CustomerCouponDto.{is_eligible, estimated_discount_paise}`, `OrderItemDto.toppings`, `PaymentSummaryDto.currency`, `AuditLogsResponse.entries`) | Kotlin specifies default values (`true`, `0L`, `emptyList()`, `"INR"`); Rust omits `#[serde(default)]`. | **Info (Deserialization-only):** Affects only Rust deserializing partial external test fixtures (server serialization always emits all fields). | Optionally add `#[serde(default)]` in `M5`/`M6` if Rust tests deserialize hand-written partial JSON fixtures. |
| **DTO-13** | Rust response field `Option<DateTime>` formatting precision (`pizzora-db` `.to_rfc3339()` vs `pizzora-api::error::format_iso8601`) | `error.rs`, `orders/auth/notifications/audit` may vary between millisecond (`.000Z`) and microsecond (`.000000Z`) fractional digits. | **Info:** Both conform strictly to RFC 3339 / `java.time.Instant.parse` / string equality unless regex asserts `.000Z` fixed length. | Standardize test assertions on RFC-3339 timestamp parsing (`M5`–`M8`). |
| **DTO-14** | `RealtimeEventDto.payload` type-safety conventions | Kotlin `JsonObject` vs Rust `serde_json::Map<String, Value>`; Ktor `RealtimeEventMapper` always ensures `"customer_id"` present on `ORDER` events when absent. | **Low:** Must keep `payload` keys (`order_id`, `order_number`, `customer_id`, `from_status`, `to_status`, `version`, etc.) aligned between `orders.rs`, `checkout.rs`, `kitchen.rs`, `expiry_sweep.rs`, and `broadcast.rs`. | Covered by `M7-09` & `M8-07` integration tests. |
| **DTO-15** | `pizzora-api/src/openapi.rs` incomplete schema registration (`M1-02`) | `openapi.rs` mounts 66/82 Axum routes and misses DTO schemas for the 16 unmounted routes (`/me/addresses*`, `/config/public`, `/pricing/quote`, `/delivery-zones/check`, `/slots`, `/owner/orders/{id}`, `/owner/coupons*`, `/owner/inventory*`, `/owner/recipes`, `/owner/reports/*`, `/owner/audit-logs`, etc.). | **Low:** Does not affect runtime JSON codecs (`serde_json`), only OpenAPI spec completeness. | Sync `openapi.rs` schemas with §3 when closing `M1-02`/`M8-12`. |

---

## 5. Golden JSON Schema & Core Contract Parity Mapping (`VERIFIED`)

| Artifact | Purpose & Coverage | Exact DTO / Serialization Parity Notes | Verification Status |
|---|---|---|---|
| `tools/golden-vectors/pizzora_core_parity.json` | Exported by `GoldenVectorParityExportTest.kt`: `money_bps_vectors`, `money_format_vectors`, `discount_vectors`, `quote_vectors` (`PriceBreakdownDto`), `order_cancel_vectors`, `order_transition_vectors`, `kds_next_vectors`, `payment_transition_vectors`, `attempt_transition_vectors`, `causal_trace` (`RealtimeEventDto`). | Matches wire `SCREAMING_SNAKE_CASE` enums (`PERCENT_BPS`, `FLAT_PAISE`, all `OrderStatus`, `FulfillmentType`, `UserRole`, `PaymentStatus`, `PaymentAttemptStatus`) and full 15-field `PriceBreakdownDto` (including Phase 8 modifier breakdown fields). | Kotlin/Rust execution `NOT_EXECUTED` (`BL-01`); JSON inspected & schema verified. |
| `tools/golden-vectors/pizzora_m3_core_parity.json` | M3 Phase 8 canonical modifier corpus: 16 `issue_code_serial_names`, 6 `half_and_half_rounding_vectors`, 11 `cart_modifier_evaluation_vectors` (`CE-01`..`CE-11`), `cart_modifier_catalog_fixture`. | Exact byte-for-byte match verified on all 16 `CartValidationIssueCode` enum wire strings across `CartDto.kt`, `pizzora-core/cart_validation.rs`, and `M3IssueCodeSerialNameParityTest.kt`. | Static parity `VERIFIED`; `cargo test` & Gradle `NOT_EXECUTED`. |
| `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` | 33 vectors: `U-01`..`U-28` unit pricing & overflow, `Q-01`..`Q-05` quote totals. | **Schema Note:** `Q-01`..`Q-05` `expected_quote` records the 10 core quote fields (omitting the 5 Phase 8 `0L`-defaulted modifier fields in `PriceBreakdownDto`), and `Q-02`..`Q-05` test fixture inputs use PascalCase `"PercentBps"`/`"FlatPaise"` (fixture-runner artifact, **never** HTTP wire `DiscountType` format which is `SCREAMING_SNAKE_CASE` `PERCENT_BPS`/`FLAT_PAISE`). | Static inspection `VERIFIED`; runtime `NOT_EXECUTED`. |
| `shared/contracts/.../Phase8SerializationTest.kt` | Round-trip & backward-compatibility deserialization tests for `CheeseOptionDto`, `SauceOptionDto`, `StandardToppingDto`, `HalfAndHalfConfigDto`, `ProductDto`, `PublicMenuResponse`, `CartItemInputDto`, `CartItemViewDto`, `OrderItemDto`, `OrderSummaryDto`, `CartValidationIssueCode`, and `ReorderResponseDto` (`camelCase`). | Locks backward compatibility when historical JSON lacks Phase 8 modifier fields and locks the `camelCase` exception for `ReorderResponseDto` / `ReorderItemDto` / `ReorderUnavailableDto` (`DTO-10`). | Static check `VERIFIED`; Gradle execution `NOT_EXECUTED`. |
