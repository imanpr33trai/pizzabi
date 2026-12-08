# PIZZORA — Android Integration & Rust Parity Specification (`M1-08`)

> **Task ID:** `M1-08` — Document Android integration requirements  
> **Date:** 2026-12-08  
> **Modification Scope:** Documentation only (`/docs/RUST_PORT_ANDROID_INTEGRATION.md`, `/PROGRESS.md`). Zero `.kt`, `.rs`, `.sql`, `.ts`, `.tsx`, Gradle, Docker, Railway, or CI files modified or deleted.  
> **Authoritative Architecture Decisions (`AD-01`..`AD-07`, `ADR-0001`):**
> - **Kotlin + Jetpack Compose Mobile App (`AD-04`):** Android stays native Kotlin and Jetpack Compose (`app/`, `:shared:contracts`), talking directly to the Rust-only Axum backend (`AD-01`, `AD-03`) over HTTPS/WSS (`PizzoraApiClient.kt`, `WebSocketEventClient.kt`). React/Vite/Next.js/TypeScript websites or backends are prohibited.
> - **Custom Rust Authentication (`AD-02`, `UD-09 / B-01 RESOLVED`):** Android integrates exclusively with `pizzora-auth` (`/api/v1/auth/*` HS256 JWT + Argon2id + refresh rotation/reuse detection + single-use WS tickets). **Better Auth is `REJECTED` / NOT USED.**
> - **Contract & Cutover Compatibility (`AD-05`, `AD-06`, `AD-07`):** `:shared:contracts` and Android wire behavior remain the client compatibility boundary during backend transition (`backend/` Ktor retained until verified Rust replacement + owner cutover). All integer money representations stay `Long` paise (`i64`), enums stay `SCREAMING_SNAKE_CASE`, and Phase 8 reorder DTOs preserve their `camelCase` wire exception.
> - **Open Owner Decisions:** `UD-07 / B-12` (Android Room `v3` vs `v4` schema evolution for Phase 8 modifiers & client mutation queue) and `B-09 / UD-10 / UD-11` (durable client retry/refund `Idempotency-Key` persistence vs ViewModel ephemeral keys) remain **`OWNER_DECISION_REQUIRED`**.
> - **Verification Status:** Static source audit completed across Android `app/`, `:shared:contracts/`, and Rust `pizzora-uniffi` (`VERIFIED` in repo). Gradle (`:shared:contracts:test`, `:app:testDebugUnitTest`), Robolectric with/without `-PpizzoraRequireRust=true`, Android instrumented tests, and Cargo runtime execution remain **`NOT_EXECUTED`** (`BL-01`: `cargo`/`rustc` absent in container; documentation-only session).

---

## 1. Android Architecture Boundary (`AD-04`, `AD-05`)

The PIZZORA Android client (`app/` + `:shared:contracts`) is a single-APK multi-role application (**Customer**, **Kitchen Staff / KDS**, **Owner**) built strictly on Kotlin + Jetpack Compose + Material 3 + Room + Ktor Client + UniFFI.

| Layer / Module | Key Files & Artifacts | Verified Responsibility | Rust Backend / Crate Boundary |
|---|---|---|---|
| **Entry & DI Composition** | `app/src/main/java/com/example/PizzoraApplication.kt`, `MainActivity.kt`, `core/di/AppContainer.kt`, `navigation/PizzoraNavHost.kt` | Initializes `PizzoraDatabase`, `TokenManager`, `SessionTransitionCoordinator`, `PizzoraApiClient`, `WebSocketEventClient`, `RustDomainBridge`, repositories, `PizzoraWorkerFactory`, and `PaymentResultWithDataListener`. | Connects exclusively to `BuildConfig.API_BASE_URL` (`pizzora-api`); no local JS/Node runtime. |
| **Shared Wire & Domain Contracts** | `shared/contracts/src/main/kotlin/com/pizzora/contracts/*.kt` (`18` source files, `8` unit test files) | Authoritative Kotlin `@Serializable` wire DTOs (`133` wire classes), `21` wire enums + `1` client-only enum (`RealtimeConnectionState`), plus pure Kotlin mirrors (`Money`, `PricingEngine`, `OrderStateMachine`, `PaymentStateMachine`, `OrderCausalTracker`). | Mirrored by `pizzora-core`, `pizzora-api/src/dto.rs`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`. |
| **Network & Realtime** | `core/network/PizzoraApiClient.kt` (`1,046` lines), `WebSocketEventClient.kt`, `core/security/TransportSecurityPolicy.kt` | Ktor `OkHttp` client (with `MockEngine` override in tests), single-flight bearer refresh, 3-client split (`httpClient`, `refreshClient`, `rawUploadClient`), WS ticket auth, exponential backoff, HTTP replay catch-up. | Targets `/api/v1/*`, `/ws/v1/events`, `/api/v1/events/replay` (`R-001`..`R-103` in `RUST_PORT_API_CONTRACTS.md`). |
| **Native Rust Domain Bridge** | `core/domain/{DomainBridge.kt, KotlinContractsDomainBridge.kt, RustDomainBridge.kt}`, `app/src/uniffiBridge/.../UniffiRustDomainBridge.kt`, `app/src/uniffiFallback/.../PlatformRustDomainBridgeProvider.kt` | Delegates pure pricing math, coupon normalization, order/payment transitions, cart sync planning, storage object-key validation, and causal event tracking to `libpizzora_uniffi.so` when built with Cargo/NDK, or falls back cleanly to `KotlinContractsDomainBridge`. | Generated via `rust/crates/pizzora-uniffi/src/lib.rs` (wrapping `pizzora-core`). `6` Phase 8 exports remain unwrapped (`BL-13`). |
| **Security & Session Isolation** | `core/security/{TokenManager.kt, SessionTransitionCoordinator.kt}` | Hardware/Keystore `AES/GCM/NoPadding` (`256`-bit) token encryption in DataStore `pizzora_secure_prefs`; monotonic `sessionEpoch` guard canceling stale jobs and wiping Room/WS/auth cache on session changes. | Aligned with `pizzora-auth` JWT + refresh rotation (`AD-02`, `M1-06`). |
| **Local Cache & Background Sync** | `core/database/{PizzoraDatabase.kt, Entities.kt, Daos.kt}`, `notifications/OrderSyncWorker.kt`, `app/schemas/.../{2.json,3.json}` | Room SQLite `v3` (`pizzora.db`, `5` entities), offline cart persistence & catalog snapshot cache, WorkManager `OrderNotificationSyncer` (`15m` periodic + expedited sync). | Room `v3` vs `v4` modifier/queue evolution gated on `UD-07 / B-12`. |
| **Payments, Media & Self-Update** | `orders/{RazorpayCheckoutLauncher.kt, RazorpayPaymentSheet.kt}`, `core/media/{ImageCompressor.kt, ProductImageUploader.kt}`, `update/*` (`10` files) | Official Razorpay Android SDK (`com.razorpay:checkout`), JPEG compression (`<=1280px`, `<=1500 KB` target / `5 MB` cap) + direct presigned S3 PUT, GitHub Releases `update.json` + SHA-256 + signing-cert APK self-updater. | Razorpay key/orders verified by `pizzora-payments`; S3 presign/confirm by `services/images.rs`; update checks bypass backend via GitHub Releases HTTPS allowlist. |

### 1.1 Build & Runtime Target Profile (`app/build.gradle.kts`, `AndroidManifest.xml`)

- **Application ID & Versioning (`app/build.gradle.kts:23-29`):** `applicationId = "com.aistudio.pizzora.xkqzmw"`, `minSdk = 24`, `targetSdk = 36`, `compileSdk { version = release(36) { minorApiLevel = 1 } }` (`36.1`), `ndkVersion = "27.2.12479018"`, `versionCode = 1`, `versionName = "1.0"`.
- **Supported Native ABIs (`app/build.gradle.kts:42-44, 323-325`):** `arm64-v8a`, `x86_64` (built by `cargo-ndk` when Cargo is active).
- **Manifest Permissions & Receivers (`app/src/main/AndroidManifest.xml:6-50`):**
  - Permissions: `INTERNET`, `ACCESS_NETWORK_STATE`, `POST_NOTIFICATIONS`, `REQUEST_INSTALL_PACKAGES`.
  - Security attributes: `android:networkSecurityConfig="@xml/network_security_config"`, `android:usesCleartextTraffic="false"` (debug overlay exempts emulator loopback), `android:enableOnBackInvokedCallback="true"`.
  - Custom WorkManager initialization: default `androidx.work.WorkManagerInitializer` is explicitly removed (`tools:node="remove"`) so `PizzoraApplication` supplies `Configuration.Provider` (`PizzoraWorkerFactory`).
  - Self-update receiver: `com.example.update.UpdateInstallStatusReceiver` (`exported="false"`).

---

## 2. API Integration (`PizzoraApiClient.kt`)

### 2.1 Base URLs, Transport Security & Network Config

| Build Type / Source | Default / Env Override | Security Enforcement (`TransportSecurityPolicy.kt` & XML) |
|---|---|---|
| **`debug`** (`app/build.gradle.kts:48-55`) | Default `"http://10.0.2.2:8080"`; overridable via `PIZZORA_DEBUG_API_BASE_URL` | `app/src/debug/res/xml/network_security_config.xml` keeps `cleartextTrafficPermitted="false"` globally and permits cleartext HTTP **only** to `10.0.2.2`, `localhost`, and `127.0.0.1` (`TransportSecurityPolicy.kt` enforces same loopback allowlist on `http://`). |
| **`release`** (`app/build.gradle.kts:62-66`) | Default `"https://api.pizzora.app"`; overridable via `PIZZORA_API_BASE_URL` (trimmed, trailing `/` stripped) | `TransportSecurityPolicy.requireValidEndpointUrl()` enforces `https://` strictly for all non-loopback hosts, rejects embedded `user:pass@` userinfo, rejects fragments (`#`) and unparseable URIs. **Release APK rejects HTTP cleartext unconditionally.** |
| **Presigned Image Upload** (`PizzoraApiClient.kt:409-427`) | Full `uploadUrl` returned by `POST /owner/products/{id}/images/presign` | Validated via `TransportSecurityPolicy.requireValidEndpointUrl(uploadUrl)` before `rawUploadClient.put(...)` runs; S3/MinIO/R2 production URLs must therefore use `https://` (except local loopback emulator MinIO in dev/debug). |

### 2.2 Three-Client Architecture & Pipeline Interceptors (`PizzoraApiClient.kt:150-252`)

`PizzoraApiClient` isolates three Ktor `HttpClient` instances sharing the configured `HttpClientEngine` (`OkHttp.create()` in production; `MockEngine` in tests):

1. **`httpClient` (`PizzoraApiClient.kt:169-247`):**
   - Plugins: `ContentNegotiation { json(wireJson) }`, `WebSockets`, `defaultRequest { url(normalizedBaseUrl) }`, and `Auth { bearer { ... } }`.
   - `sendWithoutRequest` (`lines 224-233`): attaches `Authorization: Bearer` proactively on all routes **except** public auth endpoints (`/api/v1/auth/{login,register,refresh,verify-email,resend-verification,forgot-password,reset-password}`). *(Note: public catalog/zone/slot/config routes do not fail if a stale header were omitted, and `BearerAuthProvider` sends Bearer tokens cleanly when a session is active.)*
   - Stale-header interceptor (`lines 238-247`): inspects `HttpRequestPipeline.Before`; if `tokenStorage.awaitSession()?.accessToken != lastLoadedAccessToken`, calls `clearAuthTokenCache()` and removes stale `Authorization` header before Ktor's `Auth` plugin re-loads tokens.
2. **`refreshClient` (`lines 160-164`):** separate client **without** the `Auth` plugin dedicated exclusively to `POST /api/v1/auth/refresh`, preventing recursive `401` refresh deadlocks.
3. **`rawUploadClient` (`lines 166-167`):** bare `HttpClient(engine)` without `defaultRequest(baseUrl)` or `Auth` plugin so presigned S3/R2 `PUT` requests never leak PIZZORA JWTs to object storage and never fail S3 signature checks due to extraneous `Authorization` headers.

### 2.3 API Endpoint Coverage vs `R-001`..`R-103` (`RUST_PORT_API_CONTRACTS.md`)

`PizzoraApiClient.kt` implements **`97` HTTP wrapper methods** (mapped to `/api/v1/*`), **`1` WebSocket URL builder** (`wsEventsUrl` for `R-085`), and **`1` external presigned S3 PUT helper** (`uploadBytesToPresignedUrl`):

| Domain | Implemented Android Methods (`PizzoraApiClient.kt`) | Server Routes Deliberately Not Called by Android | Integration Notes / Required Rust Parity |
|---|---|---|---|
| **Auth & Profile (`R-005`..`R-019`)** | `register`, `verifyEmail`, `resendVerification`, `login`, `logout`, `forgotPassword`, `resetPassword`, `mintWsTicket`, `getMe`, `updateMe`, `getAddresses`, `createAddress`, `updateAddress`, `deleteAddress` | None (`token refresh` runs via `refreshClient` on `R-009`). | Missing `logout-all-devices` endpoint (`DTO-08`, `BL-14`); auth `401` codes (`ERR-13`) safe because Android intercepts on HTTP `401` status, not code string. |
| **Catalog & Owner Catalog (`R-023`..`R-050`)** | `getPublicCategories`, `getPublicMenu`, `getPublicConfig`, `getOwnerCategories`, `createCategory`, `updateCategory`, `deleteCategory`, `getOwnerProducts`, `createProduct`, `updateProduct`, `deleteProduct`, `presignProductImage`, `uploadBytesToPresignedUrl`, `confirmProductImage`, `deleteProductImage`, `addProductVariant`, `updateProductVariant`, `getOwnerCrusts`, `createOwnerCrust`, `updateOwnerCrust`, `getOwnerToppings`, `createOwnerTopping`, `updateOwnerTopping` | Phase 8 modifier admin CRUD routes (`R-047`..`R-050`: cheeses/sauces/standard-toppings/half-and-half owner admin endpoints are not yet exposed in `PizzoraApiClient.kt`; read-only modifier options arrive via `GET /catalog/menu`). Also `deleteProductVariant`, `deleteOwnerCrust`, `deleteOwnerTopping` not wired. | **`ERR-08`:** `deleteCategory` expects standard HTTP success (`204`) or `ApiErrorEnvelope` (`409 CATEGORY_IN_USE` in Ktor vs `204` soft-deactivate in Rust). **`ERR-09`:** Owner forms display `error.message` directly; differing `*_EXISTS` vs `*_NAME_EXISTS` codes don't break UI unless tests assert exact codes. |
| **Cart, Coupons, Pricing (`R-051`..`R-061`)** | `getCart`, `replaceCart`, `validateCart`, `getAvailableCoupons`, `quotePricing`, `getOwnerCoupons`, `createOwnerCoupon`, `updateOwnerCoupon`, `deleteOwnerCoupon` | `deleteOwnerCoupon` is wired on `PizzoraApiClient.kt:500`; note `checkout.rs` / `pricing.rs` server contracts. | **`ERR-02` P0:** `CheckoutQuoteViewModel` (`610-611,702-703,784-785`) explicitly branches on `DELIVERY_MIN_ORDER_NOT_MET` + `details["min_order_paise"]` on `POST /pricing/quote`. **`CartRepository.kt:537`** falls back to `POST /cart/validate` specifically on HTTP `422`. |
| **Checkout, Orders, Reorder (`R-062`..`R-072`)** | `checkout(idempotencyKey, ...)`, `getOrders`, `getOrderDetail`, `cancelOrder`, `reorderOrder`, `getOwnerOrders`, `transitionOwnerOrderStatus` | — | **`POST /checkout` (`R-062`)** sends `Idempotency-Key` header sourced from `CheckoutViewModel.currentIdempotencyKey` (stable across identical draft retries; rotated on change or completion). **`OrdersViewModel.kt:126-128`** maps `403` and `404` on `/reorder`. **`ERR-06`:** Rust currently returns `404 FEATURE_DISABLED` instead of `400`. |
| **Payments & Refunds (`R-073`..`R-078`)** | `getOrderPaymentStatus`, `retryOrderPayment(orderId, idempotencyKey, ...)`, `reportPaymentFailure`, `verifyRazorpayPayment`, `refundOwnerOrder(orderId, idempotencyKey, ...)` | `POST /api/v1/webhooks/razorpay` (`R-077` — Razorpay S2S only). | **Gap (`B-09 / UD-11`):** `OrdersViewModel.kt:339` and `OwnerViewModel.kt:655` allocate a fresh `UUID.randomUUID()` per tap instead of persisting a per-mutation key across network retries/process death. |
| **KDS (`R-079`..`R-084` / Ops)** | `getKdsTickets`, `ackKdsOrder`, `startPrepKdsOrder`, `markReadyKdsOrder`, `dispatchKdsOrder`, `completeKdsOrder`, `updateKdsOrderPriority` | — | `KdsRepository` / `KdsViewModel` use status actions; note `getKdsTickets(includeCompleted)` passes `?include_completed=` (`ERR-12` requires Rust `ValidatedQuery<T>` so malformed query fails with JSON `ApiErrorEnvelope`). |
| **Zones, Slots, Inventory, Recipes, Config (`R-085`..`R-100`)** | `getOwnerDashboard`, `getOwnerSettings`, `updateOwnerSettings`, `checkDeliveryZone`, `getAvailableSlots`, `getOwnerInventory`, `createIngredient`, `adjustInventory`, `getInventoryLedger`, `getOwnerRecipes`, `putOwnerRecipe`, `updateIngredient`, `getOwnerDeliveryZones`, `createOwnerDeliveryZone`, `updateOwnerDeliveryZone`, `deleteOwnerDeliveryZone`, `getOwnerSlots`, `createOwnerSlot`, `updateOwnerSlot`, `deleteOwnerSlot` | `DELETE /owner/inventory/{id}`, `DELETE /owner/recipes/{type}/{id}` (if any), `PATCH`/`DELETE` routes already covered where defined. | **`PizzoraApiClient.kt:585, 892`** sends `?type=${type.name}` (`DELIVERY` / `PICKUP`), whereas Rust `SlotsQuery` (`owner_ops.rs`) accepts both `slot_type` and `fulfillment_type` (`RUST_PORT_API_CONTRACTS.md:278` — verify exact `type` vs `slot_type` parameter acceptance in `M5`/`M8`!). |
| **Notifications, Realtime, Reports, Audit (`R-079`..`R-103`)** | `getNotifications`, `markNotificationRead`, `markAllNotificationsRead`, `getNotificationPreferences`, `updateNotificationPreferences`, `getOwnerSalesReport`, `getOwnerOperationsReport`, `getOwnerAuditLogs`, `mintWsTicket`, `replayEvents`, `wsEventsUrl` | `GET /health/live` (`R-001`), `GET /health/ready` (`R-002`), `GET /metrics` (`R-003`), `GET /openapi.json` (`R-004`). | **Slots Query Check:** Note `PizzoraApiClient.kt:585,892` sends query key `type=...` on `/slots` and `/owner/slots`, while `RUST_PORT_DTO_CONTRACTS.md` notes `SlotsQuery` reads `slot_type`/`fulfillment_type` (`owner_ops.rs` must bind/alias `type` cleanly in `M8`!). |

> **Important Verified Query Parameter Finding:** Inspection of `PizzoraApiClient.kt:585` (`"/api/v1/slots?type=${type.name}"`) and `892` (`"/api/v1/owner/slots?type=${type.name}"`) reveals Android sends query parameter **`type`** (`DELIVERY`/`PICKUP`), whereas `rust/crates/pizzora-api/src/routes/owner_ops.rs` (`SlotsQuery`) currently defines `slot_type` / `fulfillment_type` (`RUST_PORT_DTO_CONTRACTS.md:309`). In `M5`/`M8`, Rust `SlotsQuery` MUST alias/accept `type` (in addition to `slot_type`/`fulfillment_type`) or `GET /slots?type=PICKUP` would ignore the filter!

### 2.4 Request Headers, Timeout, Error Decoding & Correlation Contract

- **Headers sent by Android:**
  - `Authorization: Bearer <accessToken>` on all protected routes (stripped on login/register/refresh/verify/resend/forgot/reset).
  - `Content-Type: application/json` explicitly set on all JSON `POST`/`PUT`/`PATCH` calls.
  - `Idempotency-Key` sent on `checkout`, `retryOrderPayment`, and `refundOwnerOrder`.
- **Error Decoding (`PizzoraApiClient.kt:1029-1045`):**
  1. Attempts `json.decodeFromString<ApiErrorEnvelope>(text)`. If successful, throws `PizzoraApiException(statusCode, envelope.error.code, envelope.error.message, envelope.error.details)`.
  2. If body is non-JSON (e.g., proxy gateway error or Axum raw `Query<T>` rejection `ERR-12`), falls back to synthetic `PizzoraApiException(statusCode, code = "HTTP_${status}", message = text.ifBlank { status.description })`.
- **Rate Limits & Response Security Headers:** Android handles `429` via `PizzoraApiException(429, "RATE_LIMITED", ...)` and treats standard security headers (`Cache-Control: no-store`, `X-Content-Type-Options: nosniff`, `X-Request-Id`, etc.) transparently.

---

## 3. DTO & Serialization Compatibility (`shared/contracts` <-> Rust `serde_json`)

### 3.1 `WireJson` Codec Behavior (`PizzoraApiClient.kt:152-155`, `CatalogRepository.kt:29`)

```kotlin
Json {
  ignoreUnknownKeys = true
  encodeDefaults = true
}
```

- **Outbound Requests (`encodeDefaults = true`, `explicitNulls = true`):** Android serializes **every** property default and explicit `null` key (so omitted optional fields arrive on the server as `"field": null`). However, non-Android/future/custom callers relying on Kotlin property defaults (`= 0L`, `= MANUAL_ADJUST`) still depend on Rust carrying matching `#[serde(default)]` attributes (`DTO-01`..`DTO-03`).
- **Inbound Responses (`ignoreUnknownKeys = true`):** Android tolerates extra additive server fields (`DTO-06` `CouponRoiDto`) and omitted nullable defaults (`DTO-11` `WsEventsFrame.resumed_from_seq`), **PROVIDED**:
  1. Every non-nullable field without a Kotlin default is always present in Rust JSON;
  2. Every field type strictly matches Kotlin's expected JSON type (`Long`/`Int`, `String`, `Boolean`, nested object, `Map<String, String>`);
  3. Phase 8 reorder DTOs (`R-069`) preserve `camelCase` keys (`OrderDto.kt:193-229`).

### 3.2 Android Impact Reconciliation Matrix (`DTO-01`..`DTO-15` & `ERR-01`..`ERR-14`)

Full catalog schemas and server error codes reside in [`docs/RUST_PORT_DTO_CONTRACTS.md`](RUST_PORT_DTO_CONTRACTS.md) and [`docs/RUST_PORT_ERROR_CONTRACTS.md`](RUST_PORT_ERROR_CONTRACTS.md). The table below isolates **exact Android runtime & test impact**:

| Contract ID | Android Component / Line Reference | Severity to Android | Exact Runtime Impact & Resolution Requirement |
|---|---|---|---|
| **`ERR-02`** | `CheckoutQuoteViewModel.kt:610-612, 702-705, 782-794` | **P0 Break (UI/Flow)** | Android quote logic explicitly catches `code == "DELIVERY_MIN_ORDER_NOT_MET"` and parses `details["min_order_paise"]` on `POST /api/v1/pricing/quote`, plus expects `400 EMPTY_CART`. Rust `services/pricing.rs` currently returns `200 OK` without these errors -> **must fix in `M5-04`**. |
| **`ERR-01`** | `PizzaBuilderScreen.kt`, `CartViewModel.kt`, `CheckoutQuoteViewModel.kt` | **P0 Break (Diagnostics)** | `From<DomainError> for ApiError` (`error.rs:162`) collapses 6 named Phase 8 modifier errors (`CHEESE_UNAVAILABLE`, etc.), 4 `*NOT_IN_PRODUCT` errors, and math overflow into `"VALIDATION_ERROR"`. Breaks error-code telemetry and any client mapping expecting exact Phase 8 issue codes -> **must fix in `M3`/`M5`**. |
| **`DTO-07`** | `OrderItemDto.modifiersSnapshot: Map<String, String>` (`OrderDto.kt:53`) | **High (Crash Hazard)** | `kotlinx.serialization` throws `SerializationException` decoding `OrderDetailDto` if Rust `modifiers_snapshot` ever emits a JSON number, boolean, array, or object instead of scalar JSON string -> enforce string-only values (`checkout.rs:535-574`) + parity test in `M5-07`/`M6-02`. |
| **`ERR-03`** | `CartRepository.kt:537`, `CheckoutQuoteViewModel.kt`, `Phase4UniFfiDomainBridgeRobolectricTest.kt` | **Medium (Protocol/Test Parity)** | `CartRepository` checks HTTP `statusCode == 422` (not `code`) to fall back from `PUT /cart` to `POST /cart/validate`, so runtime fallback works; however `pricing.rs`/`checkout.rs` emit singular `CART_ITEM_UNAVAILABLE` without `details.{issue_code, product_id}` vs Ktor `CART_ITEMS_UNAVAILABLE` -> align in `M5-04`/`M5-07`. |
| **`DTO-01`..`DTO-03`** | `AdjustInventoryRequest` (`BL-06`), `CreateCouponRequest`, `CreateIngredientRequest` | **Low on current Android; Medium for raw callers** | Current Android sends `encodeDefaults = true`, so keys are populated. Raw callers/old builds omitting defaulted keys fail `400 MALFORMED_REQUEST` until Rust adds `#[serde(default)]` (`M5-05`, `M8-11`). |
| **`DTO-04`** | `NetworkNotificationRepository.kt:122` (`response.unreadCount: Int`) | **Low (Latent Overflow)** | Rust returns `i64`; Kotlin expects `Int` (`32-bit`). Safe while `< 2^31`, clamp/narrow to `i32` in Rust (`M8-06`). |
| **`ERR-04` / `ERR-05`** | `CheckoutQuoteViewModel.kt`, `CheckoutViewModel.kt` | **Medium (User UX)** | `COUPON_MIN_ORDER_NOT_MET` (`ERR-04`) and `INSUFFICIENT_INVENTORY` (`ERR-05`) lose `details` keys (`min_order_paise`, `ingredient_id`, `ingredient_name`) -> restore `details` in `M3`/`M5`. |
| **`ERR-06`** | `OrdersViewModel.kt:125-132` (`friendlyReorderErrorMessage`) | **Low/Medium (`BL-05`)** | Only `403` and `404` have custom user copy; `else` renders `error.message` (e.g. `"Feature disabled"`). Rust currently returns `404 FEATURE_DISABLED` (causing Android to falsely say `"This order is no longer available for reordering"`) instead of Ktor `400`! **Must fix `404 -> 400` in `M6-04`.** |
| **`ERR-07`..`ERR-11`** | `OwnerViewModel.kt`, `CatalogRepository`, `KdsViewModel` | **Medium (Owner/KDS)** | Category delete `204` vs `409 CATEGORY_IN_USE` (`ERR-08`), `recipes` `400` vs `404` (`ERR-07`), `ZONE_NOT_FOUND` vs `DELIVERY_ZONE_NOT_FOUND` / `*_EXISTS` aliases (`ERR-09`), `ARITHMETIC_OVERFLOW` `400` vs `422` (`ERR-10`) require parity reconciliation (`M5`–`M8`). |
| **`ERR-12`** | `OrdersViewModel`, `KdsViewModel`, `OwnerViewModel`, `NotificationsViewModel` | **Medium (`text/plain` Fallback)** | Malformed query param (`?limit=abc`) produces Axum `text/plain` 400; `PizzoraApiClient.throwDecodedError` degrades to synthetic `HTTP_400` -> wrap Axum `Query<T>` with `ValidatedQuery<T>` (`M5`–`M8`). |
| **`ERR-13`** | `PizzoraApiClient.kt:181-223`, `OrderSyncWorker.kt:41` | **No Break (Verified Safe)** | Refresh interceptor triggers on HTTP `statusCode == 401`, tolerant of granular Rust codes (`UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`, `INVALID_WS_TICKET`). `OrderSyncWorker` treats all `400..499` uniformly as non-retryable failure. |
| **`DTO-06` / `DTO-10` / `DTO-11`** | `ReportingAndAuditDto.kt`, `OrdersViewModel`, `WebSocketEventClient` | **Safe on Android (Test Alert)** | `ignoreUnknownKeys = true` handles extra `CouponRoiDto` fields (`DTO-06`); `orders.rs` already uses `camelCase` matching `Phase8SerializationTest` (`DTO-10` removes duplicate dead `dto.rs` copy); omitted `resumed_from_seq` (`DTO-11`) defaults to `null`. |
| **Slots Query Alias** | `PizzoraApiClient.kt:585, 892` (`?type=`) | **High (Filter Ignored!)** | Android sends `type=DELIVERY|PICKUP`, whereas Rust `SlotsQuery` currently reads `slot_type` / `fulfillment_type` -> **Rust `SlotsQuery` MUST accept `type` alias in `M5`/`M8`**. |

---

## 4. Authentication Integration (`AD-02`, Custom Rust Auth Only)

Better Auth is **rejected** (`ADR-0001`). Android integrates cleanly with `pizzora-auth` via `NetworkAuthRepository`, `TokenManager`, `SessionTransitionCoordinator`, and `PizzoraApiClient`:

### 4.1 Token Storage & AndroidKeyStore Encryption (`TokenManager.kt`)

- **Storage Medium:** Jetpack DataStore Preferences (`"pizzora_secure_prefs"`). Keys:
  - `enc_access_token` (`String`)
  - `enc_refresh_token` (`String`)
  - `user_profile_json` (`String` — encrypted `WireJson` serialized `UserProfileDto`)
  - `kds_sound_muted` (`Boolean` — persisted KDS mute preference independent of auth clear on `KdsViewModel.clearSessionState()`, cleared/overwritten separately via `setKdsSoundMuted`)
- **Cryptographic Cipher (`AndroidKeystoreTokenCipher`):**
  - Uses Android KeyStore key alias `"pizzora_token_cipher_v1"`, `AES-256`, `BLOCK_MODE_GCM`, `ENCRYPTION_PADDING_NONE`, `12`-byte random IV, `128`-bit GCM authentication tag, serialized as `"gcm:<base64_iv>:<base64_ciphertext>"`.
  - **Robolectric-Only Plaintext Rule (`TokenManager.kt`):** Prefix `"plain:"` is permitted **only** when `Build.FINGERPRINT.equals("robolectric", ignoreCase = true)`. Any unencrypted `"plain:"` payload encountered on a physical device or emulator fails validation, triggering `clearSession()` and forcing re-login.
  - Corrupted ciphertext, GCM tag failure, or missing profile forces full `clearSession()` atomic recovery (`_sessionFlow.value = null`) rather than partial/stale session state.

### 4.2 Refresh Rotation, Reuse Detection & Concurrency (`PizzoraApiClient.kt:173-252`)

1. **Single-Flight Lock:** `PizzoraApiClient.refreshTokens` acquires `refreshMutex.withLock`.
2. **Double-Check Deduplication:** If concurrent API calls both hit `401`, the second caller compares `attemptedAccessToken` against `tokenStorage.awaitSession()?.accessToken`; if already rotated by caller #1, it immediately returns the fresh `BearerTokens` **without** sending a second `/api/v1/auth/refresh` (which would otherwise trigger `pizzora-auth` **refresh token reuse detection** -> `401 REFRESH_TOKEN_REUSED` and revoke the whole session family!).
3. **Identity Continuity Check (`lines 195-203`):** Before saving refreshed tokens, verifies `refreshed.user.id == latest.user.id`. Any user mismatch aborts and triggers session cleanup.
4. **401 Refresh Failure / Reuse Revocation (`lines 214-220`):** Invokes `coordinator.onRefreshFailure(expectedUserId = latest.user.id)` and `clearAuthTokenCache()`, signing the user out cleanly.

### 4.3 Session Boundary Isolation (`SessionTransitionCoordinator.kt`)

`SessionTransitionCoordinator` eliminates cross-user leakage (`Phase1SessionCartIsolationRobolectricTest.kt`):
- Maintains monotonic `StateFlow<SessionIdentityState>` (`epoch: Long`, `userId: String?`).
- On `onLoginSuccess(newSession)`, `onLogout(remoteLogout)`, or `onRefreshFailure(expectedUserId)`:
  1. Serializes under `transitionMutex` and cancels all registered `inFlightJobs` for prior epochs.
  2. Executes `DefaultSessionScopeCleaner.cleanForSessionChange()` inside `withContext(NonCancellable)`:
     - `cartDao.clearAllUserCarts()`
     - `notificationInboxDao.clearAll()`
     - `webSocketEventStream?.resetForSessionChange()` (`lastHighWaterSeq = 0`, stops active socket)
     - `apiClient.clearAuthTokenCache()`
     - `OrderSyncScheduler.cancelSync(appContext)`
  3. On `onRefreshFailure(expectedUserId)`, verifies active `userId == expectedUserId` and `!isLogoutTransitionActive` so a slow `401` cannot log out a newly signed-in second user.
- All ViewModels (`CartViewModel`, `CheckoutViewModel`, `CheckoutQuoteViewModel`, `OrdersViewModel`, `KdsViewModel`, `OwnerViewModel`, `ProfileViewModel`, `NotificationsViewModel`) are additionally guarded via `clearSessionState()` on navigation sign-out (`PizzoraNavHost.kt`).

### 4.4 Known Auth Parity Gaps (`BL-14`)

- **Gap `BL-14 #4` (`logout-all-devices`):** No route (`R-*`) or Android UI button exists yet for revoking all active user sessions across devices (`DTO-08`); `POST /api/v1/auth/logout` revokes only the current `session_id`.
- **Server Hardening (`M4-02`/`M4-03`):** JWT `aud` claim check (`jwt.rs`), live DB role lookup vs 15m stale JWT role claim (`extractors.rs`), account brute-force lockout, resend/forgot cooldown persistence, and trusted-proxy `extract_client_ip` (`middleware.rs`) operate server-side transparently to Android.

---

## 5. WebSocket & Realtime Integration (`WebSocketEventClient.kt`)

### 5.1 Connection & Ticket Handshake Protocol (`R-013`, `R-084`, `R-085`)

| Step | Android Behavior (`WebSocketEventClient.kt` & `PizzoraApiClient.kt`) | Server Contract (`routes/realtime.rs`, `services/realtime.rs`) |
|---|---|---|
| **1. Ticket Minting** | Calls `apiClient.mintWsTicket()` -> `POST /api/v1/auth/ws-ticket` (Bearer JWT attached). | Mints opaque 30s single-use ticket in `ws_tickets` (`WsTicketResponse`). |
| **2. URL Construction** | `apiClient.wsEventsUrl(ticket, sinceSeq)`: rewrites `https://` -> `wss://`, `http://` -> `ws://`, appends `/ws/v1/events?ticket=<urlEncoded>&since_seq=<lastHighWaterSeq>`. | `authenticate_ws_parts` consumes ticket once (atomic `DELETE ... RETURNING` / row-lock) and validates `is_session_active`. Non-upgrade HTTP gets `426 Upgrade Required` (`text/plain`). |
| **3. Initial Cursor & Replay** | Passes `sinceSeq` initialized from `causalTracker.lastSeenStreamSeq` (starts at `0` on login / reset). | Server replays missed room-scoped outbox events (`stream_seq > since_seq`, bounded `200`) with `resumed_from_seq` and streams live Redis Pub/Sub events (`pizzora:realtime:events`). |
| **4. Keepalive & Close** | Sends/responds to WebSocket Ping/Pong; cancels cleanly on `stop()` / `resetForSessionChange()`. | Server heartbeats `WsEventsFrame(type="HEARTBEAT")` every 20s and enforces `64 KiB` max frame limit. **Gap (`ERR-14`):** Rust sends empty `Message::Close(None)` instead of close code/reason; Android reconnect loop treats any close as reconnect trigger cleanly. |

### 5.2 Reconnect Backoff & HTTP Replay Fallback

- **Exponential Backoff (`WebSocketEventClient.kt`):** On connection failure or socket drop while started, sets `connectionState = RECONNECTING`, retries with backoff starting at `500 ms` doubling up to `15,000 ms` max cap (respecting coroutine `CancellationException`).
- **HTTP Replay Catch-Up (`R-084`):** Before/between reconnect attempts when stream disconnects or gaps occur, calls `apiClient.replayEvents(sinceSeq, limit = 100)` (`GET /api/v1/events/replay?since_seq=...&limit=100`), draining up to **5 pages** (`hasMore == true`) per pass and emitting synthetic `WsEventsFrame(type = "REPLAY", ...)` into the shared `frames` `SharedFlow` for consumers.

### 5.3 Causal Ordering & Snapshot Resync (`OrdersViewModel.kt`, `KdsViewModel.kt`)

Both `OrdersViewModel` (`lines 871-1057`) and `KdsViewModel` (`lines 281-404`) instantiate `domainBridge.createCausalTracker()` (`OrderCausalTracker` / `FfiOrderCausalTracker`):
1. Calls `causalTracker.recordSnapshot(orderId, version)` whenever REST fetches (`getOrders`, `getOrderDetail`, `cancelOrder`, `verifyRazorpayPayment`, `getKdsTickets`, KDS transitions/priority updates) succeed.
2. On every `WsEventsFrame`, calls `causalTracker.advanceCursor(frame.serverHighWaterSeq)` and `realtimeEventStream.updateHighWaterSeq(causalTracker.lastSeenStreamSeq)`.
3. Evaluates each `RealtimeEventDto` through `causalTracker.evaluate(event)`:
   - `IgnoreDuplicate` / `IgnoreStale` -> dropped safely.
   - `ApplyNonOrderEvent` -> ignored by order/KDS trackers.
   - `ApplyOrderEvent` -> patches local state in place (`payment.gateway_ready`, `order.created`, `order.status_changed`, `order.cancelled`, `order.expired`, `order.priority_changed`, `kitchen.acknowledged`). If an unseen `order.created` / `PLACED` ticket arrives on KDS, `KdsViewModel` still triggers `refreshTickets(silent = true)` + plays `KdsChimePlayer` chime (unless `isMuted`).
   - `TriggerResync(orderId)` -> version gap detected (`event.aggregateVersion > trackedVersion + 1`): triggers deduplicated REST snapshot resync (`fetchOrderDetail(orderId)` in `OrdersViewModel`, `refreshTickets(silent = true)` in `KdsViewModel`) and increments `resyncCount`.

---

## 6. UniFFI Integration (`pizzora-uniffi` <-> `DomainBridge`)

### 6.1 Dual Source-Set & Gradle Cargo/NDK Toolchain (`app/build.gradle.kts:42-44, 224-365`)

Android isolates native Rust bindings behind compile-time Gradle source sets so developers/CI environments without Cargo can still compile & run Kotlin fallback unit tests while production/CI Cargo builds verify native parity:

- **Toggle Resolution (`app/build.gradle.kts:224-230`):**
  - `hasCargoBinary` checks whether `cargo` is on `PATH` (or `~/.cargo/bin/cargo`).
  - `pizzoraRequireRust` Gradle property (`-PpizzoraRequireRust=true|false`): defaults to `hasCargoBinary` (`false` in Cargo-less environments like the verification container). If `pizzoraRequireRust=true` and `cargo` is missing, Gradle fails fast with a clear `GradleException`.
- **Source-Set Switch (`lines 234-240`):**
  - **`useRustDomainBridge == true`:** compiles `app/src/uniffiBridge/kotlin` (`UniffiRustDomainBridge.kt`) + generated `app/build/generated/uniffi/kotlin` + compiled `.so` artifacts in `app/build/generated/uniffi/jniLibs` (Android ABIs `arm64-v8a`, `x86_64`) + host library `.so`/`.dylib` (for Robolectric JVM tests via `jna.library.path` / `java.library.path`).
  - **`useRustDomainBridge == false`:** compiles `app/src/uniffiFallback/kotlin` (`PlatformRustDomainBridgeProvider.kt` returning `null`), causing `RustDomainBridge.kt` to instantiate `KotlinContractsDomainBridge()`.
- **Gradle Tasks (`lines 245-360`):**
  1. `buildHostRustLib`: runs `cargo build -p pizzora-uniffi --release` for JVM host tests.
  2. `generateUniFfiKotlinBindings`: runs `cargo run -p pizzora-uniffi --bin uniffi-bindgen generate --library <hostLib> --language kotlin --out-dir app/build/generated/uniffi/kotlin`.
  3. `buildAndroidRustLibs`: runs `cargo ndk -t arm64-v8a -t x86_64 -o app/build/generated/uniffi/jniLibs build --release` (`NDK 27.2.12479018`).

### 6.2 Runtime Resolution (`RustDomainBridge.kt`)

```text
Caller (CartRepository, CartViewModel, ProductImageUploader, OrdersViewModel, KdsViewModel)
  └─> DomainBridge (default: RustDomainBridge singleton)
        ├─ overrideForTesting() set? ──> test override (e.g., SpyDomainBridge / fallback)
        ├─ PlatformRustDomainBridgeProvider.createOrNull() non-null?
        │     └─ UniffiRustDomainBridge (JNI -> libpizzora_uniffi.so -> pizzora-core)
        └─ else / catch(Throwable)
              └─ KotlinContractsDomainBridge (:shared:contracts Kotlin mirrors)
```

### 6.3 Complete Inventory of `pizzora-uniffi` Exports vs Android Wiring (`lib.rs` vs `DomainBridge.kt` / `UniffiRustDomainBridge.kt`)

Direct inspection of `rust/crates/pizzora-uniffi/src/lib.rs` verifies **`23` top-level `#[uniffi::export]` functions** plus **`1` `#[uniffi::export]` stateful object (`FfiOrderCausalTracker`)**:

| Category | Rust `#[uniffi::export]` Symbol (`lib.rs`) | Wrapped in `DomainBridge.kt` & `UniffiRustDomainBridge.kt`? | Android Production / Test Consumer & Parity Status |
|---|---|---|---|
| **Diagnostics & Money** | `pizzora_core_version` (`lib.rs:767`) | **YES** (`domainVersion()`) | Bridge health probe (`UniffiRustDomainBridge.kt:48-50`, `Phase4UniFfiDomainBridgeRobolectricTest`). |
| | `money_bps_of` (`lib.rs:772`) | **YES** (`bpsOf()`) | Golden parity verified (`pizzora_core_parity.json`). |
| | `money_format_inr` (`lib.rs:777`) | **YES** (`formatInr()`) | Golden parity verified (`₹...`). |
| **Core Pricing & Coupons** | `pricing_calculate_line_total_paise` (`lib.rs:784`) | **YES** (`calculateLineTotalPaise()`) | Overflow-checked line arithmetic parity. |
| | `pricing_calculate_discount_paise` (`lib.rs:792`) | **YES** (`calculateDiscountPaise()`) | Discount calculation parity (`PERCENT_BPS`, `FLAT_PAISE`). |
| | `pricing_calculate_quote` (`lib.rs:802`) | **YES** (`calculateQuote()`) | Maps 10 core `PriceBreakdownDto` fields (Phase 8 `*_extra_paise` breakdown fields stay `0L` in `UniffiRustDomainBridge.kt:94-105`). |
| | `coupon_normalize_code` (`lib.rs:1973`) | **YES** (`normalizeCouponCode()`) | Trim + uppercase + regex (`^[A-Z0-9_-]{3,32}$`). |
| **State Machines** | `order_can_customer_cancel` (`lib.rs:1980`) | **YES** (`canCustomerCancel()`) | `OrderStateMachine` parity. |
| | `order_can_owner_cancel` (`lib.rs:1985`) | **YES** (`canOwnerCancel()`) | `OrderStateMachine` parity. |
| | `order_can_cancel` (`lib.rs:1990`) | **YES** (`canCancelOrder()`) | Golden vector parity. |
| | `order_can_transition` (`lib.rs:1995`) | **YES** (`canTransitionOrder()`) | Golden vector parity. |
| | `order_next_kds_status` (`lib.rs:2010`) | **YES** (`nextKdsStatus()`) | **Production active:** `KdsViewModel.advanceTicketStage()` (`line 198`). |
| | `payment_can_transition_payment` (`lib.rs:2020`) | **YES** (`canTransitionPayment()`) | `PaymentStateMachine` parity. |
| | `payment_can_transition_attempt` (`lib.rs:2025`) | **YES** (`canTransitionPaymentAttempt()`) | `PaymentStateMachine` parity. |
| **Cart Sync & Storage Security** | `cart_plan_sync` (`lib.rs:2035`) | **YES** (`planCartSync()`) | **Production active:** `NetworkCartRepository` (`lines 404, 475`). |
| | `cart_fallback_on_replace_http_error` (`lib.rs:2054`) | **YES** (`fallbackOnReplaceHttpError()`) | **Production active:** `NetworkCartRepository` (`line 537`: `422 -> VALIDATE_CART_ONLY`). |
| | `storage_validate_object_key` (`lib.rs:2064`) | **YES** (`validateStorageObjectKey()`) | **Production active:** `ProductImageUploader` (`lines 19, 46`) rejects traversal/unsafe keys client-side before presign PUT. |
| **Realtime Causal Object** | `FfiOrderCausalTracker` (`lib.rs:706-760`: constructor + 6 methods) | **YES** (`createCausalTracker()`) | **Production active:** `OrdersViewModel.kt:201` & `KdsViewModel.kt:98`. |
| **Phase 8 Modifier & Reorder Exports (`BL-13`)** | `pricing_calculate_unit_price_paise` (`lib.rs:823`) | **NO (`BL-13`)** | Currently calculated directly in Kotlin (`PizzaBuilderScreen.kt` / `CartRepository` / `:shared:contracts/PricingEngine.kt`). |
| | `pricing_calculate_standard_toppings_extra_paise` (`lib.rs:842`) | **NO (`BL-13`)** | Standard topping replacement delta computed in Kotlin today; export must be wrapped in `DomainBridge` during `M3-03`/`M9-03`. |
| | `pricing_validate_half_and_half` (`lib.rs:860`) | **NO (`BL-13`)** | **Verified source fix on disk:** `lib.rs:860-946` already checks ID-keyed overlap/distinct count when `left_ids`/`right_ids` are supplied (`UD-09` sibling remediation), but still lacks `UniffiRustDomainBridge` wrapper + Android wiring! |
| | `cart_validate_with_modifiers` (`lib.rs:969`) | **NO (`BL-13`)** | Unwrapped in Android; `Add`/`Edit` in `CartViewModel.addCartItemWithModifiers()` delegates modifier validation directly to `PUT /api/v1/cart` HTTP call. |
| | `catalog_check_modifier_availability` (`lib.rs:1401`) | **NO (`BL-13`)** | Unwrapped in Android; modifier availability evaluated in `PizzaBuilderScreen` Kotlin logic + server cart/menu responses. |
| | `reorder_validate_items` (`lib.rs:1522`) | **NO (`BL-13`)** | Unwrapped in Android; reorder reconciliation runs server-side via `POST /api/v1/orders/{id}/reorder` (`R-069`) + `reorderItemToCartInput()`. |

> **`BL-13` Remediation Scope (`M3-03` / `M9-03`):** Expose the **6** Phase 8 exports above on `DomainBridge`, implement them in `UniffiRustDomainBridge` and `KotlinContractsDomainBridge` (backed by `:shared:contracts`), and verify parity against `tools/golden-vectors/pizzora_m3_core_parity.json` and `pizzora_phase8_modifier_vectors.json` under both Cargo-present (`-PpizzoraRequireRust=true`) and fallback modes.

---

## 7. Offline, Room & Sync Behavior (`PizzoraDatabase.kt`, `CartRepository.kt`, `OrderSyncWorker.kt`)

### 7.1 Current Room `v3` Schema (`PizzoraDatabase.kt`, `Entities.kt`, `Daos.kt`)

`PizzoraDatabase` (`pizzora.db`, `version = 3`, `exportSchema = true`, `app/schemas/com.example.core.database.PizzoraDatabase/{2.json, 3.json}`) contains **5 tables**, all enforcing `PRAGMA foreign_keys = ON` via `FOREIGN_KEY_CALLBACK` and `MIGRATION_2_3`:

| Table (`Entities.kt`) | Primary / Foreign Keys & Indexes | Purpose & Known Gap |
|---|---|---|
| `cart_items` | PK `id`; Index `user_id` | Stores user-scoped active cart lines (`product_id`, `variant_id`, `crust_id`, `unit_price_paise`, `quantity`, `is_available`, `unavailable_reason`, `updated_at_ms`). **Gap (`UD-07`):** Does **not** store Phase 8 modifier columns (`cheese_id`, `sauce_id`, `standard_topping_ids`, `half_and_half_*`). |
| `cart_item_toppings` | Composite PK `(cart_item_id, topping_id)`; FK `cart_item_id -> cart_items(id) ON DELETE CASCADE` | Normalized extra toppings for legacy/standard cart lines (`topping_name`, `extra_price_paise`). |
| `cached_products` | PK `id` (`product_id`) | Offline product list sorted by `(category_name, name)` with `payload_json` (`ProductDto` serialized JSON). |
| `cached_menu_snapshot` | Singleton PK `id = 1` | Full `PublicMenuResponse` JSON snapshot (`payload_json`) including Phase 8 top-level `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`. |
| `notification_inbox` | PK `id`; Unique index `(user_id, event_id)`; Index `user_id` | Deduplicates synced inbox rows per user across foreground & `OrderSyncWorker` background fetches. |

### 7.2 Cart Sync State Machine & Phase 8 Persistence Asymmetry (`CartRepository.kt`, `CartViewModel.kt`, `UD-07`)

Android currently has **two** mutation paths in `CartViewModel.kt`:
1. **Offline-First Standard Cart Path (`NetworkCartRepository`):** Writes locally to `CartDao` immediately (`epoch + userId` session-guarded), plans HTTP action via `domainBridge.planCartSync()` (`FETCH_SERVER_CART`, `REPLACE_SERVER_CART_EMPTY`, `REPLACE_SERVER_CART_WITH_VALIDATE_FALLBACK`, `VALIDATE_CART_ONLY`, `NO_OP_EMPTY_LOCAL`), falls back to `POST /cart/validate` on HTTP `422`, and reconciles Room with server response (`replaceAllItemsForUser`). On network error, sets `isOffline = true` and retains local Room cart until next validation.
2. **Online-First Phase 8 Modifier Builder & Reorder Path (`CartViewModel.addCartItemWithModifiers`, `updateCartItemWithModifiers`, `addAvailableReorderItems`):** Because Room `v3` `CartItemEntity` omits `cheese_id`, `sauce_id`, `standard_topping_*`, and `half_and_half_*` columns, Phase 8 edits call `api.getCart()` + `api.replaceCart(...)` directly online and refresh `serverCartItems` + `cartRepository.bootstrapFromServer()`. Offline edits with Phase 8 modifiers cannot persist locally in Room `v3` (`CartDao.replaceAllItemsForUser` only caches core display fields in Room `v3` while preserving `unitPricePaise`).

> **`OWNER_DECISION_REQUIRED` — `UD-07 / B-12` (Room `v3` Freeze vs Room `v4` Migration):**
> - **Option A (Keep Room `v3` for Launch Cutover):** Treat Phase 8 customized cart writes as online-only (current `CartViewModel` design), relying on `cached_menu_snapshot` (`PublicMenuResponse`) + `serverCartItems` without altering `PizzoraDatabase.kt` or creating `4.json` before `M1-09` / `M9`.
> - **Option B (Upgrade to Room `v4`):** Add `MIGRATION_3_4` + `4.json` adding modifier columns/tables and optional offline mutation/idempotency tables. **Blocked until owner decision in `M1-09`.**

### 7.3 Ephemeral Retry / Refund `Idempotency-Key` Gap (`B-09 / UD-11` `OWNER_DECISION_REQUIRED`)

- **Checkout (`CheckoutViewModel.kt:64, 423-428, 443-444`):** Keeps `currentIdempotencyKey` tied to `currentDraftSignature` in ViewModel memory (resets on parameter change or success; regenerates on process death).
- **Payment Retry (`OrdersViewModel.kt:339`) & Owner Refund (`OwnerViewModel.kt:655`):** Generates a **brand-new** `UUID.randomUUID()` on **every invocation** (`"owner-refund-${UUID.randomUUID()}"`), which protects double-tap inside the same call only if guarded by `inFlight` flags, **not** across network timeout retries where the user taps Retry/Refund a second time! Durable client storage (`Room` or `DataStore`) for failed-attempt retry/refund keys is gated on **`B-09 / UD-11` (`OWNER_DECISION_REQUIRED`)**.

### 7.4 Background WorkManager Sync (`OrderSyncWorker.kt`, `MainActivity.kt:149-155`)

- Scheduled via `OrderSyncScheduler.schedulePeriodicSync()` (`15`-minute `PeriodicWorkRequest`, `NetworkType.CONNECTED`, `ExistingPeriodicWorkPolicy.KEEP`) and `triggerExpeditedSync()` (on `MainActivity.onResume()` when authenticated).
- Checks `tokenStorage.awaitSession()` first (returns `Result.success()` silently when logged out).
- Fetches `notificationRepository.syncInbox(unreadOnly = true, limit = 50)`, cancels cleanly on session epoch mismatch (`CancellationException`), posts system notifications via `NotificationHelper` for `newlyInserted` rows, stops permanently (`Result.failure()`) on `4xx` `PizzoraApiException`, and schedules `Result.retry()` on `5xx` or network I/O errors.
- Cancelled on logout / refresh failure inside `DefaultSessionScopeCleaner` (`AppContainer.kt:91`).

---

## 8. Android-to-Rust Compatibility & Migration Matrix

### 8.1 Third-Party & External Service Integrations

| Integration | Android Implementation | Rust Backend Dependency (`pizzora-api` / `pizzora-config`) | Compatibility / Cutover Requirement |
|---|---|---|---|
| **Razorpay Android SDK** (`com.razorpay:checkout`) | `RazorpayCheckoutLauncher.kt` sets `checkout.setKeyID(request.razorpayKeyId)` (sourced from `OrderPaymentStatusResponse.razorpayKeyId`), disables Razorpay SDK built-in retry (`"retry": {"enabled": false}`), sets `amount` in paise & `order_id = gatewayOrderId`. `MainActivity` implements `PaymentResultWithDataListener` and persists `pendingRazorpayLaunch` across process/config recreation via `onSaveInstanceState`. On success, calls `OrdersViewModel.onRazorpaySdkSuccess()` -> `POST /api/v1/payments/razorpay/verify`; on error (`!= PAYMENT_CANCELED`), calls `POST /api/v1/orders/{id}/payments/fail`. | `POST /checkout` (`R-062`), `GET /orders/{id}/payment` (`R-073`), `POST /orders/{id}/payments/retry` (`R-074`), `POST /orders/{id}/payments/fail` (`R-075`), `POST /payments/razorpay/verify` (`R-076`), `POST /webhooks/razorpay` (`R-077`), `pizzora-workers` `GatewayOrderSyncJob`. | **Key invariants:** (1) `OrderPaymentStatusResponse` from Rust MUST always include non-blank `razorpay_key_id` matching the Razorpay account that generated `gateway_order_id`; (2) `POST /payments/razorpay/verify` HMAC-SHA256 verification and `late_capture_refund_triggered` flag must match `OrdersViewModel.kt:607`; (3) `GET /orders/{id}/payment` polling cadence (`250ms`..`2000ms` x `20` attempts) expects `INITIATING` -> `AWAITING_CUSTOMER_PAYMENT` worker transition or WS `payment.gateway_ready` push (`M7`, `M8-08`). |
| **Product Image Upload (S3 / MinIO / R2)** | `ProductImageUploader.kt` compresses gallery image via `ImageCompressor` (JPEG, max `1280px`, target `<=1500 KB`, hard cap `5 MB`), calls `POST /owner/products/{id}/images/presign`, validates `objectKey` via `DomainBridge.validateStorageObjectKey()`, `PUT`s raw bytes to `presign.uploadUrl` with `Content-Type`, then calls `POST /owner/products/{id}/images/confirm`. Customer & cart UIs load `ProductImageDto.publicUrl` via Coil (`AsyncImage`). | `pizzora-api/src/services/images.rs` (`MIN=16 B`, `MAX=5 MiB`, allowed `image/jpeg`, `image/png`, `image/webp`, 300s expiry, magic-byte MIME verification), `pizzora-config/src/storage.rs` (`S3_ENDPOINT`, `S3_BUCKET`, `S3_PUBLIC_URL`, `S3_REGION`). | **Key invariants:** (1) `presign.required_headers` currently ignored by `uploadBytesToPresignedUrl()` (`PizzoraApiClient.kt:409-427` sets only `Content-Type`); Rust S3 presigner MUST NOT require custom signed headers beyond `Content-Type`/`Host` (`presign` parity); (2) `publicUrl` returned by Rust `S3_PUBLIC_URL` MUST be HTTPS in release builds (Coil + `usesCleartextTraffic=false` blocks cleartext `http://` image loads in release APKs!). |
| **In-App APK Self-Updater (`update/*`)** | Independent of PIZZORA API server. `GitHubUpdateRepository` fetches `https://api.github.com/repos/imanpr33trai/pizzabi/releases/latest` (supports ETag `304`, excludes `draft`/`prerelease`), parses `update.json` asset (`schemaVersion=1`, `applicationId="com.aistudio.pizzora.xkqzmw"`, `minSdk`, `supportedAbis`, `apkSha256`, `minimumSupportedVersionCode`), validates all hosts/redirects against `UpdateUrlPolicy.DEFAULT_ALLOWED_HOSTS` (`api.github.com`, `github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`, `github-releases.githubusercontent.com`), verifies SHA-256 + `versionCode > installed` + APK signing cert continuity (`ApkIntegrityVerifier`), and installs via `PackageInstaller` (`UpdateInstallStatusReceiver`). | `.github/scripts/generate-release-metadata.py` produces `update.json`; backend migration leaves GitHub Release flow untouched. | **Cutover rule:** New Android release APKs pointing at Rust production (`PIZZORA_API_BASE_URL`) MUST preserve `applicationId = "com.aistudio.pizzora.xkqzmw"`, monotonically bump `versionCode`, and be signed by the **exact same release keystore SHA-256 certificate** (`ApkIntegrityVerifier.kt:159-166`) so existing APK installs can self-update seamlessly without `SIGNATURE_MISMATCH`. |

### 8.2 Staging, Cutover & Rollback Client Compatibility Rules

1. **Zero Client Code Rewrite Needed for Cutover (`AD-05`):** An Android APK configured via `PIZZORA_API_BASE_URL` (Release) or `PIZZORA_DEBUG_API_BASE_URL` (Debug) switches between Ktor and Rust (`pizzora-api`) purely by endpoint DNS / URL routing once all `M5`–`M8` parity issues (`ERR-01`..`ERR-07`, `DTO-01`..`DTO-03`, `DTO-07`, `SlotsQuery` `?type=` alias) are resolved.
2. **Rollback Window Safety (`AD-06`):** Because existing Flyway `V1`–`V3` tables stay backward-compatible and `OrdersViewModel` / `CartRepository` tolerate additive fields (`ignoreUnknownKeys = true`), rolling Railway traffic back to Ktor (`.railway/railway.ktor-rollback.ts`) requires **no client downgrade** (subject to `UD-05`/`UD-06` additive-only DB migration discipline documented in `RUST_PORT_DATABASE_MIGRATION.md`).
3. **Token Continuity Across Cutover / Rollback:** Both Ktor (`AuthService`) and Rust (`pizzora-auth`) MUST share the same `JWT_SECRET`, `JWT_ISSUER` (`"pizzora-api"`), refresh-token HMAC/SHA-256 scheme, and `user_sessions` DB schema (`AD-02`, `M1-06`) if active user sessions are expected to survive DNS cutover or rollback without `401 SESSION_REVOKED` forced sign-out.

---

## 9. Android Acceptance Checklist (`M4`, `M8`, `M9`–`M11`)

> **Current Verification Status:** All Gradle, Robolectric, Android Instrumented, and Cargo UniFFI builds/tests below remain **`NOT_EXECUTED`** in this documentation-only session (`BL-01`).

### 9.1 Local & CI Automated Verification Matrix

| Suite / Command | What It Verifies | Required Pre-Cutover Result | Current Status |
|---|---|---|---|
| `./gradlew :shared:contracts:test` | Wire `@Serializable` round-trips (`Phase8SerializationTest`), `M3IssueCodeSerialNameParityTest` (16/16), `PricingEngineTest`, `OrderStateMachineTest`, `PaymentStateMachineTest`, `OrderCausalTrackerTest`. | 100% PASS | `NOT_EXECUTED` |
| `./gradlew :app:testDebugUnitTest` (fallback `KotlinContractsDomainBridge`) | Pure Kotlin domain parity + all 20-phase unit & Robolectric suites (`Phase1`..`Phase20` Robolectric tests, `RazorpayCheckoutIntegrationTest`, `Phase4UniFfiDomainBridgeRobolectricTest`, `Phase5CheckoutQuoteIntegrityRobolectricTest`). | 100% PASS | `NOT_EXECUTED` |
| `./gradlew :app:testDebugUnitTest -PpizzoraRequireRust=true` (native Rust UniFFI) | Compiles `pizzora-uniffi` host library, generates UniFFI Kotlin bindings, and runs `Phase4UniFfiDomainBridgeRobolectricTest` + all `Phase8*` tests against native Rust FFI (`UniffiRustDomainBridge.isNativeRustActive == true`), including new `BL-13` Phase 8 wrappers. | 100% PASS (Zero parity drift vs `KotlinContractsDomainBridge` & golden vectors) | `NOT_EXECUTED` |
| `./gradlew :app:assembleRelease` (with NDK `27.2.12479018`) | Produces signed release APK containing `lib/arm64-v8a/libpizzora_uniffi.so` & `lib/x86_64/libpizzora_uniffi.so`, validates ProGuard/R8 rules (`app/proguard-rules.pro`) preserve `@Serializable`, Razorpay SDK, and UniFFI JNI symbols. | Build succeeds; APK installs cleanly | `NOT_EXECUTED` |
| `./gradlew :app:connectedDebugAndroidTest` (Android Emulator / Device) | Instrumented AndroidKeyStore AES-GCM cipher verification, Room `v2->v3` on-device migration, WorkManager execution, `UpdateSystemInstrumentedTest`. | 100% PASS on API 24+ & API 36 | `NOT_EXECUTED` |

### 9.2 Staging End-to-End Integration Acceptance Criteria (Against Live Rust `pizzora-api` + `pizzora-workers`)

1. **Auth & Session Isolation:** Register, email verification, login, automatic single-flight `/auth/refresh` on `401`, refresh reuse revocation -> forced clean wipe (`CartDao`, `NotificationInboxDao`, `WebSocketEventClient`), and cross-user login isolation (`Account A -> Logout -> Account B`).
2. **Menu, Builder, Cart & Quote Parity:** Load `GET /catalog/menu` (with Phase 8 modifiers), offline `cached_menu_snapshot` fallback, `PUT /cart` + `422` `POST /cart/validate` fallback, `POST /pricing/quote` enforcing `400 EMPTY_CART`, `422 DELIVERY_MIN_ORDER_NOT_MET` (`details.min_order_paise`), `COUPON_*` fallback, and `SlotsQuery` `?type=PICKUP|DELIVERY`.
3. **Checkout & Razorpay E2E:** `POST /checkout` (`Idempotency-Key` replay returns identical order with `idempotent_replay=true`), worker payment gateway order transition pushes `payment.gateway_ready` via WSS, Razorpay SDK payment capture & `POST /payments/razorpay/verify`, payment expiry/failure + retry flow, and `POST /orders/{id}/reorder` parity (`400 FEATURE_DISABLED` when off, `camelCase` DTO decode when on).
4. **KDS & Realtime Causal Ordering:** Connect `WSS /ws/v1/events?ticket=...&since_seq=...`, verify out-of-order/gap events trigger `TriggerResync`, verify reconnect exponential backoff & `/events/replay` catch-up, and advance order stages (`ack -> start-prep -> ready -> dispatch -> complete`) via `KdsViewModel` + `UniffiRustDomainBridge.nextKdsStatus`.
5. **Owner Ops, Media & Self-Update:** Presign -> `rawUploadClient` S3 PUT -> confirm image -> HTTPS Coil render (`S3_PUBLIC_URL`), inventory ledger/recipes CRUD, IST date-bounded sales/ops reports, audit log keyset pagination, and release signing continuity check for `update.json` OTA upgrade.
