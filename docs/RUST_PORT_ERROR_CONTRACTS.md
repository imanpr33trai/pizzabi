# PIZZORA — Canonical HTTP Status & Error Contracts (`M1-04`)

> **Task ID:** `M1-04` — Define HTTP status and error contracts  
> **Date:** 2026-12-08  
> **Modification Scope:** Documentation only (`/docs/RUST_PORT_ERROR_CONTRACTS.md`, `/PROGRESS.md`). Zero `.rs`, `.kt`, `.sql`, `.ts`, `.tsx`, Docker, Railway, or CI files modified or deleted.  
> **Authoritative Architecture Decisions (`AD-01`..`AD-07`, `ADR-0001`):**
> - **Rust-only backend error authority (`AD-01`, `AD-03`):** All HTTP error envelopes, status codes, header policies, and domain-to-HTTP translations are served solely by the Rust crates (`pizzora-api`, `pizzora-core`, `pizzora-auth`, `pizzora-db`, `pizzora-payments`, `pizzora-config`, `pizzora-workers`). TypeScript/Node.js error handlers are prohibited.
> - **Custom Rust authentication errors (`AD-02`, `UD-09 / B-01 RESOLVED`):** Auth and RBAC rejections originate solely from `pizzora-auth` and `pizzora-api` extractors (`UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`, `INVALID_WS_TICKET`, `INVALID_CREDENTIALS`, `EMAIL_NOT_VERIFIED`, `ACCOUNT_DISABLED`, `MISSING_PERMISSION`, etc.). **Better Auth is `REJECTED` / NOT USED.**
> - **Kotlin/Android & Ktor compatibility (`AD-04`, `AD-05`, `AD-07`):** `shared/contracts/ApiEnvelope.kt` and Android `PizzoraApiClient.kt` (`PizzoraApiException`) remain the immutable client boundary. Existing HTTP status expectations, `error.code` values, and `error.details` keys consumed by Android (`min_order_paise`, `pincode`, `401` refresh interception, `422` cart sync fallback) must be preserved or explicitly reconciled.
> - **Runtime Verification Status:** Static source and Python cross-crate parity audit completed across all Rust crates, Ktor services/routes, and Android callers (`VERIFIED` in repo); Cargo/Gradle/PostgreSQL runtime verification remains `NOT_EXECUTED` (`BL-01`: `cargo`/`rustc` absent in container).

---

## 1. Scope & Contract Hierarchy

This specification reconciles every HTTP status code, JSON error envelope, non-JSON wire rejection, response header, domain error translation, `details` payload key, and security non-leakage rule across:

- **Shared Contract Envelope:** `shared/contracts/src/main/kotlin/com/pizzora/contracts/ApiEnvelope.kt` (`ApiErrorEnvelope`, `ApiErrorDetail`)
- **Rust API Error & Transport Layer:** `rust/crates/pizzora-api/src/{error.rs, listener.rs, middleware.rs, rate_limit.rs, extractors.rs, router.rs, health.rs, routes/*, services/*}`
- **Rust Crate Error Enums:** `pizzora-core/src/error.rs` (`DomainError`), `pizzora-db/src/error.rs` (`DbError`), `pizzora-auth/src/error.rs` (`AuthError`), `pizzora-payments/src/error.rs` (`PaymentError`, `RazorpayGatewayError`), `pizzora-config/src/lib.rs` (`ConfigError`), `pizzora-workers/src/http.rs`
- **Ktor Legacy Reference:** `backend/src/main/kotlin/com/pizzora/backend/core/error/ErrorHandling.kt`, `SecurityHardening.kt`, `RealtimeRoutes.kt`, and domain services
- **Android Client Consumer:** `app/src/main/java/com/example/core/network/PizzoraApiClient.kt` and ViewModel/Repository callers (`CheckoutQuoteViewModel.kt`, `CheckoutViewModel.kt`, `CartRepository.kt`, `OrdersViewModel.kt`, `OrderSyncWorker.kt`, `AuthViewModel.kt`)

**Preceding Contracts:** Route ownership (`R-001`..`R-103`) is locked in [`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`](RUST_PORT_RESPONSIBILITY_MATRIX.md) (`M1-01`); transport middleware, rate limits, body caps, and WS/replay protocols in [`docs/RUST_PORT_API_CONTRACTS.md`](RUST_PORT_API_CONTRACTS.md) (`M1-02`); DTO shapes in [`docs/RUST_PORT_DTO_CONTRACTS.md`](RUST_PORT_DTO_CONTRACTS.md) (`M1-03`). Formal RBAC matrices follow in `M1-06`.

---

## 2. Canonical Wire Error Envelope, Headers & Non-JSON Responses

### 2.1 `ApiErrorEnvelope` Schema (`VERIFIED` Parity)

Every JSON error response returned by `pizzora-api` (via `ApiError::to_envelope` in `error.rs:113-123` and `HttpValidationListener` in `listener.rs:321-334`) and Ktor (`ErrorHandling.kt:100-108`) uses the identical nested envelope defined in `shared/contracts/ApiEnvelope.kt:6-18`:

```json
{
  "error": {
    "code": "SCREAMING_SNAKE_CASE",
    "message": "Human-readable sanitized explanation.",
    "details": {
      "key": "string_value"
    }
  },
  "correlation_id": "request-correlation-id",
  "timestamp": "2026-12-08T10:15:30.123Z"
}
```

| Field | Wire Type | Rust Source (`error.rs:15-28`) | Ktor Source (`ApiEnvelope.kt:6-18`) | Contract Rule |
|---|---|---|---|---|
| `error.code` | `String` | `ApiErrorDetail.code` | `ApiErrorDetail.code` | Stable `SCREAMING_SNAKE_CASE` identifier; machine-branching key for clients. |
| `error.message` | `String` | `ApiErrorDetail.message` | `ApiErrorDetail.message` | Human-readable, sanitized summary. Must never expose SQL queries, stack traces, secrets, or unredacted PII. |
| `error.details` | `Map<String, String>` | `BTreeMap<String, String>` (`#[serde(default)]`) | `Map<String, String> = emptyMap()` | Always encoded as a JSON object (`{}` when empty); values are strictly scalar strings. |
| `correlation_id` | `String` | Validated inbound `X-Request-Id` or generated UUIDv4 (`middleware.rs:33-53`) | `call.callId ?: UUID.randomUUID().toString()` | Echoed in both JSON body and `X-Request-Id` response header. |
| `timestamp` | `String` | `Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)` | `Instant.now().toString()` | UTC RFC 3339 timestamp with `Z` suffix (millisecond precision in Rust; nanosecond/millis in JVM `Instant`). |

### 2.2 Standard Response Headers on Errors & Rejections

| Header | When Emitted | Exact Behavior & Parity |
|---|---|---|
| `Content-Type` | Always | `application/json` for all `ApiErrorEnvelope` responses; `text/plain; charset=utf-8` on explicit non-JSON responses (§2.3). |
| `X-Request-Id` | Every HTTP response (success and error) | `correlation_id_middleware` (`middleware.rs:33-53`) validates inbound `X-Request-Id` against `^[A-Za-z0-9._-]{1,64}$`; invalid/absent values are replaced with fresh UUIDv4. Also attached directly in `ApiError::into_response_with_correlation` (`error.rs:129-132`) and `HttpValidationListener` (`listener.rs:341`). |
| `Retry-After` | `429 TOO_MANY_REQUESTS` | Integer seconds string (`error.rs:133-137` via `retry_after_secs`; Ktor `ErrorHandling.kt:92-97` reads `details["retry_after_seconds"] ?: "60"`). Currently always integer seconds (`"60"` for global/auth limiters; exact remaining seconds in auth `AuthRoutes.kt` / `routes/auth.rs` cooldown or `60`). |
| `X-Content-Type-Options` | Every response | `nosniff` (`middleware.rs:56`, `listener.rs:336`, `SecurityHardening.kt`). |
| `X-Frame-Options` | Every response | `DENY` (`middleware.rs:60`, `listener.rs:337`, `SecurityHardening.kt`). |
| `Referrer-Policy` | Every response | `no-referrer` (`middleware.rs:64`, `listener.rs:338`, `SecurityHardening.kt`). |
| `Cache-Control` | Every response | `no-store` (`middleware.rs:68`, `listener.rs:339`, `SecurityHardening.kt`). |
| `X-XSS-Protection` | Every response | `0` (`middleware.rs:72`, `listener.rs:340`, `SecurityHardening.kt`). |
| `Strict-Transport-Security` | Production (`PIZZORA_ENV=production`) | `max-age=31536000; includeSubDomains` (`middleware.rs:75-91`). |
| `Access-Control-*` | CORS responses | `CorsLayer::allow_origin(Any)` currently active in `router.rs:36` (`BL-11` tracks restricting origin). Pre-Axum TCP `listener.rs` rejections omit CORS headers because `HttpValidationListener` runs before Tower `CorsLayer`. |

### 2.3 Non-`ApiErrorEnvelope` Wire Responses (Intentional & Unintentional)

Clients and automated probes MUST account for endpoints and transport conditions that do **not** return `ApiErrorEnvelope`:

| Condition / Endpoint | HTTP Status / Wire Format | Body / Frame Contract | Source | Parity / Action |
|---|---|---|---|---|
| `GET /ws/v1/events` without WS Upgrade headers (post-auth, `R-075`) | **`426 Upgrade Required`**, `text/plain; charset=utf-8` | `"WebSocket upgrade headers are required."` | Rust `routes/realtime.rs:60-64` == Ktor `RealtimeRoutes.kt:44` | **Canonical intentional parity.** Android WS client upgrades directly; plain HTTP probes receive `426 text/plain`. |
| `GET /api/v1/health/ready` (`R-002`) | **`200 OK`** (`HEALTHY`/`DEGRADED`) or **`503 Service Unavailable`** (`UNHEALTHY`), `application/json` | `HealthReadinessResponse { status, dependencies, service }` (`service="pizzora-api"` in Rust vs `"pizzora-backend"` in Ktor; `DTO-05`) | Rust `health.rs` vs Ktor `HealthService.kt:64-66` | Intentional non-error readiness JSON on `503`. |
| Worker `GET /health/worker` (`:8081`) | **`200 OK`** (`HEALTHY`) or **`503 Service Unavailable`** (`UNHEALTHY`), `application/json` | `WorkerHealthResponse { status, dependencies, service: "pizzora-worker", last_heartbeat_epoch_ms }` | `pizzora-workers/src/http.rs` vs `WorkerMain.kt:181-182` | Intentional internal worker health JSON on `503`. |
| `GET /metrics` (`R-003` & worker `:8081`) | **`200 OK`**, `text/plain; version=0.0.4; charset=utf-8` | Prometheus text exposition metrics | `routes/ops.rs:26-38`, `pizzora-workers/src/http.rs:144-152` | Plain Prometheus text; auth restriction tracked in `BL-11`. |
| Authenticated WebSocket in-session failure (`R-075`) | WS Close frame (`Message::Close(None)`) | Unserializable/dropped frame (`realtime.rs:94`), inbound frame > `64 KiB` (`realtime.rs:185`), broadcast receiver closed (`realtime.rs:191`) | `routes/realtime.rs` vs Ktor `RealtimeRoutes.kt` (`CloseReason.Codes.INTERNAL_ERROR` / `VIOLATED_POLICY`) | **`ERR-14` (Low):** Rust closes with empty close code (`Close(None)`) instead of policy/internal close reason. |
| Malformed `Query<T>` parameter in Axum (`R-010`, `R-065`, `R-085`, `R-090`, `R-098`, etc.) | **`400 Bad Request`**, `text/plain; charset=utf-8` | Axum default `QueryRejection` message (e.g. `"Failed to deserialize query string: ..."`) | All route files use raw `axum::extract::Query<T>` without custom rejection wrapper | **`ERR-12` (Medium):** Non-integer `?limit=abc` or invalid boolean/enum query params return Axum `text/plain` 400 instead of JSON `ApiErrorEnvelope` (triggering Android `HTTP_400` synthetic fallback). Must wrap with custom `ValidatedQuery<T>` or parse string params explicitly. |
| Malformed HTTP/1.1 framing rejected by Hyper/Axum below header guard | **`400`/`431`/`501`**, empty/plain body | Transport-level HTTP parse errors outside application router | Hyper HTTP/1.x server | Standard HTTP transport framing behavior. |

---

## 3. Request Rejection & Middleware Error Pipeline

Requests traverse the following strict ordering in `pizzora-api`, where earlier layers short-circuit before downstream extractors or services run:

| Stage | Component & Location | Rejection Condition | Status | Wire `error.code` & `details` | Ktor Parity |
|---|---|---|---|---|---|
| **1. Raw TCP Listener** | `HttpValidationListener` (`listener.rs:307-346`) | Malformed, empty, negative, non-ASCII-digit, `> u64::MAX`, or conflicting duplicate `Content-Length` headers in raw HTTP/1.x head (`<= 64 KiB`) | `400` | `INVALID_CONTENT_LENGTH`, `details: {}` + all security headers + `X-Request-Id` + `Connection: close` | Matches `SecurityHardening.kt:75` (`400 INVALID_CONTENT_LENGTH`), running earlier at TCP read stage. |
| **2. Correlation & Security Headers** | `correlation_id_middleware` (`middleware.rs:33-53`), `security_headers_middleware` (`middleware.rs:55-96`) | Never rejects; assigns/validates `X-Request-Id` and injects response security headers on both inner responses and middleware errors | — | — | Parity with Ktor `CallId` + `SecurityHardening.kt`. |
| **3. Body Size Limit** | `body_size_limit_middleware` (`middleware.rs:98-181`) | Duplicate conflicting `Content-Length` (`400 INVALID_CONTENT_LENGTH`); declared `Content-Length` or streamed body exceeding limit (`512 KiB` webhooks vs `256 KiB` JSON) | `400` / `413` | `INVALID_CONTENT_LENGTH` (`400`, `{}`); `PAYLOAD_TOO_LARGE` (`413`, `details: { "max_bytes": "<limit>" }`) | **Full parity** with `SecurityHardening.kt:75-118` (`details.max_bytes`). |
| **4. Rate Limiter** | `rate_limit_middleware` (`middleware.rs:183-214`, `rate_limit.rs`) + handler IP limiters (`routes/auth.rs`) | Quota exceeded for route group or auth IP bucket (`CLIENT_UNAVAILABLE` check skipped via `middleware.rs:198` `ApiError::rate_limited`) | `429` | `RATE_LIMITED`, header `Retry-After: <secs>`, `details: { "group": "<group>", "retry_after_seconds": "<secs>" }` | **Full parity** with `SecurityHardening.kt:142-146` (`Retry-After` + `group` + `retry_after_seconds`). Note `BL-14` `extract_client_ip` spoofing risk. |
| **5. Auth Extractor** | `AuthPrincipal` (`extractors.rs:47-105`), `authenticate_ws_parts` (`extractors.rs:163-250`) | Missing/malformed `Bearer` or `?ticket=` (`401 UNAUTHORIZED` / `INVALID_WS_TICKET`); bad/expired JWT (`401 INVALID_TOKEN`); inactive/revoked DB session (`401 SESSION_REVOKED`) | `401` | `UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`, `INVALID_WS_TICKET` (`{}`) | Ktor `StatusPages` (`status(401)`) emits `401 UNAUTHORIZED` uniformly; Rust exposes more specific `401` codes (`ERR-13`). |
| **6. RBAC Guard** | `require_permission` (`extractors.rs:252-270`) | `AuthorizationService::has_permission` denies role permission | `403` | `MISSING_PERMISSION` (`AuthorizationService.kt:100` parity; or `FORBIDDEN` if principal missing) | **Full parity** (`M1-06` locks exact permission table). |
| **7. JSON / UUID Extractors** | `ValidatedJson<T>` / `OptionalJson<T>` (`extractors.rs:107-161`), `parse_uuid_param` (`extractors.rs:272-286`) | Missing/non-JSON `Content-Type` (`400 UNSUPPORTED_MEDIA_TYPE`); invalid JSON syntax / missing required field / deserialize failure (`400 MALFORMED_REQUEST`); invalid UUID path/body string (`400 INVALID_UUID`) | `400` | `UNSUPPORTED_MEDIA_TYPE`, `MALFORMED_REQUEST`, `INVALID_UUID` (`{}`) | Ktor Netty returns 415/400 (`BadRequestException` -> `400 MALFORMED_REQUEST`); Rust unifies wrong Content-Type under `400 UNSUPPORTED_MEDIA_TYPE`. |
| **8. Router Fallbacks** | `json_not_found`, `json_method_not_allowed` (`router.rs:20-32,304-305`) | Unmatched path or wrong HTTP method on matched path | `404` / `405` | `NOT_FOUND` (`404`, `{}`), `METHOD_NOT_ALLOWED` (`405`, `{}`) | Improvement over Ktor (which left Netty empty-body 404/405 for unmatched routes). |

---

## 4. Canonical HTTP Status Mapping & Internal Error Conversions

### 4.1 HTTP Status Code Summary (`pizzora-api` <-> Ktor)

| HTTP Status | Canonical Semantics | Rust Constructor / Source | Ktor Exception Class | Wire Envelope? |
|---|---|---|---|---|
| `101 Switching Protocols` | Successful WS handshake (`R-075`) | Axum `WebSocketUpgrade` | Ktor `webSocket` | No (WS frames) |
| `200 OK` / `201 Created` / `204 No Content` | Success (`204` on deletes, `mark-read`, `POST /auth/logout` in Ktor parity check) | Route handlers | Route handlers | Response DTO / empty |
| `400 Bad Request` | Validation errors, malformed JSON, bad UUID, unsupported media type, invalid `Content-Length`, arithmetic/price/date bounds, Razorpay malformed webhook payload | `ApiError::validation`, `ValidatedJson`, `HttpValidationListener` | `ValidationException`, `BadRequestException` | **Yes** (except raw `Query<T>`, `ERR-12`) |
| `401 Unauthorized` | Missing/invalid/expired JWT, revoked session, invalid credentials, invalid/reused refresh token, invalid WS ticket, invalid payment/webhook HMAC | `ApiError::unauthorized`, `AuthPrincipal`, `PaymentError::Unauthorized` | `UnauthorizedException`, `StatusPages status(401)` | **Yes** |
| `403 Forbidden` | Missing RBAC permission, cross-tenant IDOR/ownership denial, disabled account, unverified email login | `ApiError::forbidden` | `ForbiddenException` | **Yes** |
| `404 Not Found` | Missing route or missing domain entity (product, variant, category, order, user, address, zone, coupon, slot, notification, etc.) | `ApiError::not_found`, `json_not_found` | `NotFoundException` | **Yes** |
| `405 Method Not Allowed` | Valid route path invoked with unsupported HTTP verb | `json_method_not_allowed` | *(Ktor Netty empty 405)* | **Yes** |
| `409 Conflict` | Unique constraint / duplicate resource, store closed, idempotency conflict, slot full/in-use/capacity below reserved, invalid order state transition, payment settled/amount mismatch/already refunded, coupon concurrency limit | `ApiError::conflict` | `ConflictException` | **Yes** |
| `413 Payload Too Large` | Request body > `256 KiB` (API) or `512 KiB` (Razorpay webhook) | `body_size_limit_middleware` | `PayloadTooLargeException` | **Yes** (`max_bytes`) |
| `422 Unprocessable Entity` | Semantic/business-rule rejection on syntactically valid payload: unavailable cart/stock/slot, zone unserviceable, min order not met, coupon expired/inactive/min order/not started, zero order total, invalid image signature, unsupported refund method | `ApiError::unprocessable` | `UnprocessableEntityException` | **Yes** |
| `426 Upgrade Required` | Plain HTTP request to `GET /ws/v1/events` | `routes/realtime.rs:60-64` | `RealtimeRoutes.kt:44` | **No** (`text/plain`) |
| `429 Too Many Requests` | Rate-limit quota exhausted | `ApiError::rate_limited` | `TooManyRequestsException` | **Yes** + `Retry-After` |
| `500 Internal Server Error` | Unhandled SQLx, Crypto, Config, Cache, Email, CatalogInvariant, Migrate, or internal logic bug | `ApiError::internal` | `Throwable` / `InternalServerException` | **Yes** (sanitized) |
| `502 Bad Gateway` | Upstream Razorpay HTTP/network/parse/not-configured gateway error (`PaymentError::Gateway`) | `ApiError::from(PaymentError::Gateway)` | `RazorpayGatewayException` / `ServiceUnavailableException` (`ERR-14` note) | **Yes** (sanitized) |
| `503 Service Unavailable` | Dependency outage (`OBJECT_STORAGE_UNAVAILABLE` on image presign/confirm) or `UNHEALTHY` readiness probe | `ApiError::service_unavailable`, `health.rs` | `ServiceUnavailableException`, `HealthService.kt` | JSON (`ApiError` or Health DTO) |

### 4.2 Rust Crate Error Conversion Matrix (`pizzora-api/src/error.rs:153-247`)

| Source Crate Type | Variant(s) | Target HTTP Status & Wire Code | Sanitization / Bug Status |
|---|---|---|---|
| **`DomainError`** (`pizzora-core/src/error.rs:4-70`) | `Validation { code, message }` | `400 <code >` (`details: {}`) | **WARNING (`ERR-01`):** `error.rs:153-164` matches **only** `Validation`, `Unprocessable`, `Conflict`, and `InvalidObjectKey`! |
| `DomainError` | `Unprocessable { code, message }` | `422 <code>` (`details: {}`) | Loses `details` map if Ktor expected `min_order_paise` (`ERR-04`). |
| `DomainError` | `Conflict { code, message }` | `409 <code>` (`details: {}`) | Preserves `COUPON_USAGE_LIMIT_REACHED`, `COUPON_USER_LIMIT_REACHED`. |
| `DomainError` | `InvalidObjectKey(msg)` | `400 INVALID_OBJECT_KEY` | Parity with `SecurityHardening.kt:29,43`. |
| `DomainError` | **6 named Phase-8 variants** (`CheeseUnavailable`, `SauceUnavailable`, `StandardToppingUnavailable`, `HalfAndHalfUnavailable`, `HalfAndHalfToppingLimitExceeded`, `HalfAndHalfLeftRightOverlap`) + `4 *NotInProduct` + **6 numeric/generic variants** (`NegativeAmount`, `QuantityOutOfRange`, `NonPositiveQuantity`, `RangeViolation`, `NonPositiveValue`, `ArithmeticOverflow`) | **`400 VALIDATION_ERROR`** (`error.rs:162`: `other => Self::validation("VALIDATION_ERROR", other.to_string())`) | **CRITICAL BUG (`ERR-01`):** Destroys exact error codes (`CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `ARITHMETIC_OVERFLOW`, `INVALID_QUANTITY`, etc.) when propagated via `?` on `/cart`, `/pricing/quote`, or `/checkout`! |
| **`DbError`** (`pizzora-db/src/error.rs:7-60`) | `Validation`, `Unauthorized`, `Forbidden`, `NotFound`, `Conflict`, `Unprocessable` | Direct `400`/`401`/`403`/`404`/`409`/`422` + `code` (`details: {}`) | Preserves code/message; cannot carry `details` (`ERR-05`: `INSUFFICIENT_INVENTORY` drops `ingredient_id` / `ingredient_name`). |
| `DbError` | `Domain(DomainError)` | Delegates to `From<DomainError>` | Inherits `ERR-01` if a non-`Validation` `DomainError` wraps through `DbError`. |
| `DbError` | `Sqlx`, `Migrate`, `CatalogInvariantViolation`, `MigrationChecksumMismatch`, `FlywayHistoryInvalid`, `UnsafeDatabaseState`, `AdvisoryLock`, `SqlxChecksumMismatch`, `Cache` | `500 INTERNAL_ERROR` | `tracing::error!` logs raw cause internally; client sees static `"An unexpected server error occurred."` |
| **`AuthError`** (`pizzora-auth/src/error.rs:22-52`) | `Validation`, `Unauthorized`, `Forbidden`, `Conflict`, `NotFound` | Direct `400`/`401`/`403`/`404`/`409` + `code` (`details: {}`) | **Clean.** Note `AuthError::From<DbError>` forwards `DbError::Unprocessable` into `AuthError::Db` which `error.rs:193` unpacks back to `422`. |
| `AuthError` | `Crypto`, `Email`, `Config`, `Sqlx` | `500 INTERNAL_ERROR` | `tracing::error!` logs internally; zero secret/SMTP credential leakage. |
| **`PaymentError`** (`pizzora-payments/src/error.rs:42-72`) | `Validation`, `Unauthorized`, `Forbidden`, `NotFound`, `Conflict`, `Unprocessable` | Direct `400`/`401`/`403`/`404`/`409`/`422` + `code` (`details: {}`) | Clean; audit gap on `PAYMENT_AMOUNT_MISMATCH` tracked in `BL-07` (`ERR-14`). |
| `PaymentError` | `Gateway(RazorpayGatewayError)` | `502 GATEWAY_ERROR` (`"Payment gateway communication failed."`) | Logs `gw.code` internally; sanitizes upstream Razorpay error details (`error.rs:213-220`). Ktor throws `RazorpayGatewayException` (`502` or unhandled -> check `ERR-14`). |
| `PaymentError` | `Sqlx`, `Db(...)`, `Domain(...)` | `500 INTERNAL_ERROR` or delegates to `DbError`/`DomainError` | Clean sanitization. |
| **`ConfigError` / `sqlx::Error`** | Any | `500 INTERNAL_ERROR` (`error.rs:235-247`) | `tracing::error!` internally; static `"An unexpected server error occurred."` |

---

## 5. Reconciled Parity & Mismatch Register (`ERR-01`..`ERR-14`)

Every confirmed HTTP status, error code, `details` map, and behavioral divergence between Rust (`pizzora-api`/`pizzora-core`/`pizzora-db`/`pizzora-payments`/`pizzora-auth`), Ktor (`backend/`), and Android (`app/`) is assigned a tracked ID below for remediation in `M3`–`M9`:

| ID | Affected Area / Routes | Verified Rust Behavior | Verified Ktor / Android Expectation | Impact & Required Resolution Target |
|---|---|---|---|---|
| **`ERR-01`** | `From<DomainError> for ApiError` (`pizzora-api/src/error.rs:153-165`), `R-025`, `R-034`, `R-055` | Catch-all `other => Self::validation("VALIDATION_ERROR", other.to_string())` flattens **6 named Phase-8 variants** (`CheeseUnavailable`, `SauceUnavailable`, `StandardToppingUnavailable`, `HalfAndHalfUnavailable`, `HalfAndHalfToppingLimitExceeded`, `HalfAndHalfLeftRightOverlap`), `4 *NotInProduct` variants, and **6 numeric/overflow variants** into `"VALIDATION_ERROR"`. | Ktor throws exact codes (`CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `ARITHMETIC_OVERFLOW`). | **P0 (`M3`/`M5`):** Match every named `DomainError` variant explicitly in `From<DomainError> for ApiError` to preserve `.code` + `"VALIDATION_ERROR"` only for uncoded math errors (or preserve `ARITHMETIC_OVERFLOW`). |
| **`ERR-02`** | `POST /api/v1/pricing/quote` (`R-034`: `services/pricing.rs`) | **Omits `DELIVERY_MIN_ORDER_NOT_MET`** (`422` + `details.min_order_paise`) — returns `200 OK` on `/pricing/quote` (only enforcing it in `/checkout` `checkout.rs:199`). Also omits empty-items **`400 EMPTY_CART`** check (returns `200 OK` with ₹0 quote). | Ktor `PricingService.kt:43-45` throws `400 EMPTY_CART`; `121-127` throws `422 DELIVERY_MIN_ORDER_NOT_MET` (`details["min_order_paise"]`). **Android `CheckoutQuoteViewModel.kt:611,703,784-785` explicitly branches on `DELIVERY_MIN_ORDER_NOT_MET` and parses `details["min_order_paise"]`!** | **P0 (`M5-04`):** Add `EMPTY_CART` guard (`400`) and `DELIVERY_MIN_ORDER_NOT_MET` (`422` + `details["min_order_paise"]`) in `services/pricing.rs`. |
| **`ERR-03`** | `POST /pricing/quote` (`R-034`) & `POST /checkout` (`R-055`) | Emits singular **`422 CART_ITEM_UNAVAILABLE`** with `details: {}` (`pricing.rs:72`, `checkout.rs:133`). | Ktor (`PricingService.kt:91-95`, `CheckoutService.kt:652`) emits plural **`422 CART_ITEMS_UNAVAILABLE`** AND attaches `details: {"issue_code": ..., "product_id": ...}` on `/pricing/quote`. | **P1 (`M5-04`, `M5-07`):** Standardize on `CART_ITEMS_UNAVAILABLE` + `details.{issue_code, product_id}` parity across Rust & Ktor (or document client tolerance). |
| **`ERR-04`** | Coupons (`COUPON_MIN_ORDER_NOT_MET`) across `R-034`, `R-035`, `R-055` | `pizzora-core/src/pricing.rs:606` returns `DomainError::Unprocessable { code: "COUPON_MIN_ORDER_NOT_MET", ... }` with **empty `details: {}`**. | Ktor `CouponService.kt:596-600` includes `details: {"min_order_paise": coupon.minOrderPaise.toString()}`. | **P1 (`M3`/`M5-05`):** Propagate `min_order_paise` into `ApiError.details["min_order_paise"]` for `COUPON_MIN_ORDER_NOT_MET`. |
| **`ERR-05`** | Inventory deduction (`INSUFFICIENT_INVENTORY`) on `R-055` | `pizzora-db/src/inventory.rs:597-603` returns `DbError::Unprocessable { code: "INSUFFICIENT_INVENTORY", ... }` with **empty `details: {}`**. | Ktor `InventoryService.kt:368-373` attaches `details: {"ingredient_id": ..., "ingredient_name": ...}`. | **P2 (`M5-07`/`M8-11`):** Carry `ingredient_id` / `ingredient_name` into `DbError` or `ApiError.details`. |
| **`ERR-06`** | `POST /api/v1/orders/{id}/reorder` (`R-069`) when feature disabled (`BL-05`) | `routes/orders_payments.rs:258` returns **`404 FEATURE_DISABLED`**. | Ktor `Phase8Modifiers.kt:394` (`ValidationException`) returns **`400 FEATURE_DISABLED`**. | **P1 (`M6-04`):** Align disabled `FEATURE_DISABLED` status to `400 Bad Request` matching Ktor `Phase8Modifiers`. |
| **`ERR-07`** | `PUT /api/v1/owner/recipes` (`R-095`: `services/recipes.rs`) | (1) Unknown `ingredient_id`: **`400 INGREDIENT_NOT_FOUND`** (`recipes.rs:122`); (2) Missing target: `404 VARIANT_NOT_FOUND` / `CRUST_NOT_FOUND` / `TOPPING_NOT_FOUND` (`recipes.rs:99,106,113`); (3) Duplicate `ingredient_id` in list: silently merged/summed (`recipes.rs:86-87`). | Ktor `RecipeService.kt`: (1) **`404 INGREDIENT_NOT_FOUND`** (`line 71`); (2) **`404 RECIPE_TARGET_NOT_FOUND`** (`line 57`); (3) **`400 DUPLICATE_RECIPE_INGREDIENT`** (`line 51`). | **P1 (`M8-11`):** Decide canonical recipe error codes/duplicate behavior in `M8-11`; return `404 INGREDIENT_NOT_FOUND` and reject duplicate `ingredient_id`s per Ktor. |
| **`ERR-08`** | `DELETE /api/v1/owner/categories/{id}` (`R-042`) | `categories.rs:252-264` softly deactivates (`is_active = FALSE`) even when referenced by products and returns **`204 No Content`**. | Ktor `CategoriesService.kt:219` refuses deletion and returns **`409 CATEGORY_IN_USE`**. | **P1 (`M5-01`):** Reconcile category delete contract with Ktor `409 CATEGORY_IN_USE` vs soft-deactivation before cutover. |
| **`ERR-09`** | Catalog / Zone / KDS error code renames across Rust vs Ktor | Rust uses `CATEGORY_EXISTS`, `VARIANT_EXISTS`, `CRUST_EXISTS`, `TOPPING_EXISTS` (`409`); `ZONE_NOT_FOUND` (`404`); `INVALID_ETA` (`400`); `INVALID_STATUS` (`400` on `/kds/tickets` `kitchen.rs:507`); `HALF_AND_HALF_TOPPING_MISMATCH` (`400` `cart.rs:545`). | Ktor uses `CATEGORY_NAME_EXISTS`, `VARIANT_SIZE_EXISTS`, `CRUST_NAME_EXISTS`, `TOPPING_NAME_EXISTS` (`409`); `DELIVERY_ZONE_NOT_FOUND` (`404`); `INVALID_ESTIMATED_MINS` (`400`); `INVALID_STATUS_FILTER` (`400` on `/kds/tickets` `KitchenRoutes.kt:44`); `INVALID_CATEGORY_ID` (`CatalogService.kt:113` vs Rust `INVALID_UUID`). | **P1 (`M5-01`, `M5-06`, `M8-05`):** Reconcile wire code aliases in `M5`/`M8` (keep `*_NAME_EXISTS` / `VARIANT_SIZE_EXISTS` / `DELIVERY_ZONE_NOT_FOUND` / `INVALID_STATUS_FILTER` / `INVALID_ESTIMATED_MINS` parity or verify owner UI tolerates both). |
| **`ERR-10`** | `ARITHMETIC_OVERFLOW` HTTP status (`R-025`, `R-034`, `R-055`) | Rust `pricing.rs:29,35,224` returns `400 ARITHMETIC_OVERFLOW` (and `pizzora-core` `DomainError::ArithmeticOverflow` collapses to `400 VALIDATION_ERROR` via `ERR-01`). | Ktor `PricingService.kt:212` returns `400 ARITHMETIC_OVERFLOW`, whereas Ktor `CartService.kt:615` / `Phase8Modifiers.kt:615` returns **`422 ARITHMETIC_OVERFLOW`**. | **P2 (`M3`/`M5`):** Harmonize `ARITHMETIC_OVERFLOW` status (`400` vs `422`) with `ERR-01` fix. |
| **`ERR-11`** | `OVERFLOW` / missing DB error specificity (`pizzora-db/src/inventory.rs:460`) | `inventory.rs:460` returns **`400 OVERFLOW`**; `pizzora-core` uses `ArithmeticOverflow`. Config bootstrap uses `INVALID_OWNER_EMAIL`, `INVALID_OWNER_NAME`, `WEAK_OWNER_PASSWORD`, `RESTAURANT_SETTINGS_MISSING`. | Ktor does not expose CLI bootstrap errors via HTTP; inventory overflow maps cleanly when non-negative bounds fail. | **P2 (`M8-11`):** Keep `OVERFLOW` documented or align with `ARITHMETIC_OVERFLOW` (`400`). |
| **`ERR-12`** | Malformed query parameters (`Query<T>`) across ~15 GET endpoints | Routes bind `axum::extract::Query<T>` directly without a custom rejection extractor -> non-integer `?limit=abc` returns **Axum `400 text/plain`**, violating `ApiErrorEnvelope` contract! | Ktor converts numeric defaults/nulls (`?.toIntOrNull()`) or throws `ValidationException` (`400 ApiErrorEnvelope`). | **P1 (`M5`–`M8`):** Add custom `ValidatedQuery<T>` extractor (parallel to `ValidatedJson<T>`) returning `400 INVALID_QUERY_PARAM` / `MALFORMED_REQUEST` `ApiErrorEnvelope`. |
| **`ERR-13`** | Auth `401` code granularity & Verify/Reset token status split | Auth Bearer failures (`extractors.rs`): `401 UNAUTHORIZED`, `401 INVALID_TOKEN`, `401 SESSION_REVOKED`, `401 INVALID_WS_TICKET`; internal `INVALID_ACCESS_TOKEN` (`jwt.rs`) mapped to `INVALID_TOKEN`. Email verify/reset bad token format (`pizzora-auth/src/service.rs:242,777`): **`400 INVALID_TOKEN`**. | Ktor `StatusPages status(401)` returns **`401 UNAUTHORIZED`** on all Bearer/WS rejections; `AuthService.kt` also emits `400 INVALID_TOKEN` on verify/reset. | **Keep Rust behavior (`AD-02`):** Android `PizzoraApiClient` intercepts on HTTP `statusCode == 401`, NOT `code == "UNAUTHORIZED"`, so richer Rust `401` codes (`SESSION_REVOKED`, `INVALID_TOKEN`, `INVALID_WS_TICKET`) are wire-safe and superior for diagnostics. |
| **`ERR-14`** | Payment audit omission (`BL-07`), Razorpay error codes, WS close reasons | (1) `capture.rs:121` returns `409 PAYMENT_AMOUNT_MISMATCH` without writing `PAYMENT_AMOUNT_MISMATCH` audit row; (2) `PaymentError::Gateway` returns `502 GATEWAY_ERROR` for all Razorpay failures (`RAZORPAY_NOT_CONFIGURED`, `RAZORPAY_NETWORK_ERROR`, `RAZORPAY_CALL_ERROR`, `RAZORPAY_INVALID_JSON`); (3) WS closes with `Message::Close(None)`. | Ktor writes `PAYMENT_AMOUNT_MISMATCH` audit row before throwing (`PaymentService.kt:484`), defines granular `RAZORPAY_*` gateway codes, and closes WS with `CloseReason.Codes`. | **P0 (`BL-07` / `M6-06`):** Write `PAYMENT_AMOUNT_MISMATCH` audit log before returning `409`; keep `502 GATEWAY_ERROR` sanitized; add WS `CloseFrame` reason codes in `M8-07`. |

---

## 6. Complete Reconciled Error Code Catalog (All Domains)

> **Coverage Note:** Every HTTP `error.code` string found across `rust/crates/**/src/**/*.rs` (191 code identifiers across 364 emission sites) and `backend/src/main/kotlin/**/*.kt` (189 code identifiers across 385 throw sites) is cataloged below (with internal crate-only startup/config/test tokens distinguished cleanly). Notice `details` maps are `{}` everywhere **except** the explicit keys noted in parentheses.

### 6.1 Transport, Routing, Security & Global Fallbacks

| HTTP Status | Canonical `error.code` | `details` Keys | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|---|
| `400` | `INVALID_CONTENT_LENGTH` | `{}` | `listener.rs:315`, `middleware.rs:121` | `SecurityHardening.kt:75` | Raw TCP & middleware check (`Content-Length` invalid/negative/conflicting). |
| `400` | `MALFORMED_REQUEST` | `{}` | `extractors.rs:112` (`ValidatedJson`/`OptionalJson`) | `ErrorHandling.kt:119` (`BadRequestException`) | Invalid JSON syntax or missing required field. |
| `400` | `UNSUPPORTED_MEDIA_TYPE` | `{}` | `extractors.rs:114,153` | Netty/Ktor `415`/`BadRequestException` | Non-`application/json` `Content-Type` on JSON route. |
| `400` | `INVALID_UUID` | `{}` | `extractors.rs:279` (`parse_uuid_param`), `cart_validation.rs`, `inventory.rs` | `parseUuid(...)` (`CartService.kt:667`, etc.) | Malformed UUID in path, query, or JSON field (`CatalogService.kt:113` uses `INVALID_CATEGORY_ID` for category_id). |
| `400` | `INVALID_OBJECT_KEY` | `{}` | `error.rs:159` (`DomainError::InvalidObjectKey`) | `SecurityHardening.kt:29,43` | Path traversal (`..`), whitespace, or illegal object key chars. |
| `404` | `NOT_FOUND` | `{}` | `router.rs:21` (`json_not_found`) | `ErrorHandling.kt:44` (default `NotFoundException`) | Global fallback for unmatched routes. |
| `405` | `METHOD_NOT_ALLOWED` | `{}` | `router.rs:26` (`json_method_not_allowed`) | *(Ktor Netty empty 405)* | Global fallback for wrong HTTP verb on matched route. |
| `413` | `PAYLOAD_TOO_LARGE` | `max_bytes` | `middleware.rs:135` | `SecurityHardening.kt:85,112`, `ErrorHandling.kt:68` | Exceeded `256 KiB` API cap or `512 KiB` webhook cap. |
| `429` | `RATE_LIMITED` (+ `Retry-After` header) | `group`, `retry_after_seconds` | `middleware.rs:198`, `error.rs:97`, `routes/auth.rs` | `SecurityHardening.kt:142`, `AuthRoutes.kt:33`, `ErrorHandling.kt:62` | Exact header + details parity. |
| `500` | `INTERNAL_ERROR` | `{}` | `error.rs:108` (`ApiError::internal`) | `ErrorHandling.kt:135` | Unhandled server/DB/crypto/config fault; static message only. |

### 6.2 Authentication, Sessions, Tokens & RBAC

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_NAME` | `pizzora-auth/src/service.rs:127` | `AuthService.kt:45` | Full parity (`register`, `users`). |
| `400` | `INVALID_PHONE` | `pizzora-auth/src/service.rs:134` | `AuthService.kt:48` | Full parity. |
| `400` | `INVALID_EMAIL` | `pizzora-auth/src/service.rs:909` | `AuthService.kt:571` | Full parity. |
| `400` | `WEAK_PASSWORD` | `pizzora-auth/src/password.rs:73` | `AuthService.kt:577` | Full parity. |
| `400` | `INVALID_TOKEN` | `pizzora-auth/src/service.rs:242,777` | `AuthService.kt:103,560` | Used for malformed verify-email / reset-password token payloads. |
| `400` | `INVALID_OR_EXPIRED_TOKEN` | `pizzora-auth/src/service.rs:264` | `AuthService.kt:137` | Email verification / password reset token lookup expired/invalid. |
| `400` | `INVALID_OWNER_EMAIL` / `INVALID_OWNER_NAME` / `WEAK_OWNER_PASSWORD` | `pizzora-auth/src/bootstrap.rs:27,33,40` | *(Rust CLI/bootstrap only)* | Not thrown on public HTTP routes; bootstrap startup gate (`BL-11`). |
| `401` | `UNAUTHORIZED` | `extractors.rs:60,169` | `AuthRoutes.kt:84`, `ErrorHandling.kt:32,150` | Missing/malformed `Authorization: Bearer` header. |
| `401` | `INVALID_TOKEN` | `extractors.rs:77,226` (maps `pizzora-auth/src/jwt.rs:104` `INVALID_ACCESS_TOKEN`) | `StatusPages status(401)` -> `UNAUTHORIZED` | See `ERR-13`: Rust exposes granular `INVALID_TOKEN`; `INVALID_ACCESS_TOKEN` never leaks onto wire. |
| `401` | `SESSION_REVOKED` | `extractors.rs:86,189,235` | `StatusPages status(401)` -> `UNAUTHORIZED` | Session revoked or expired in DB (`ERR-13`). |
| `401` | `INVALID_WS_TICKET` | `extractors.rs:178` | `StatusPages status(401)` -> `UNAUTHORIZED` | Single-use WS ticket missing/expired/reused (`ERR-13`). |
| `401` | `INVALID_CREDENTIALS` | `pizzora-auth/src/service.rs:397` | `AuthService.kt:228` | Bad email or password on `POST /auth/login`. |
| `401` | `INVALID_REFRESH_TOKEN` | `pizzora-auth/src/service.rs:511` | `AuthService.kt:306` | Missing/malformed/unknown refresh token. |
| `401` | `REFRESH_TOKEN_EXPIRED` | `pizzora-auth/src/service.rs:658` | `AuthService.kt:449` | Expired refresh session. |
| `401` | `REFRESH_TOKEN_REUSED` | `pizzora-auth/src/service.rs:654` | `AuthService.kt:448` | Replay detected; revokes entire session family. |
| `403` | `ACCOUNT_DISABLED` | `pizzora-auth/src/service.rs:433` | `AuthService.kt:237` | Disabled user/staff login/refresh rejected. |
| `403` | `EMAIL_NOT_VERIFIED` | `pizzora-auth/src/service.rs:441` | `AuthService.kt:241` | Customer unverified email blocked from login. |
| `403` | `MISSING_PERMISSION` | `pizzora-auth/src/rbac.rs:99` | `AuthorizationService.kt:100` | Role lacks required route permission (`M1-06`). |
| `403` | `FORBIDDEN` | `extractors.rs` / services (`checkout.rs:173`, `users.rs`, etc.) | `AuthorizationService.kt:98`, `ErrorHandling.kt:38` | Missing principal or resource ownership failure (IDOR guard). |
| `409` | `EMAIL_ALREADY_EXISTS` | `pizzora-auth/src/service.rs:170` | `AuthService.kt:94` | Duplicate email on register or staff creation. |

### 6.3 Users, Staff & Customer Addresses

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_STAFF_ROLE` | `pizzora-db/src/users.rs:398` | `UsersService.kt:252` | Rejects non-staff role (`CUSTOMER`/`OWNER` disallowed on staff create). |
| `400` | `INVALID_EMPLOYEE_CODE` | `pizzora-auth/src/service.rs:860`, `pizzora-db/src/users.rs` | `UsersService.kt:257` | Length/format bounds on employee code. |
| `400` | `INVALID_ADDRESS` / `INVALID_ADDRESS_LABEL` / `INVALID_ADDRESS_LINE` / `INVALID_LANDMARK` | `pizzora-db/src/users.rs:631` (and address helpers) | `UsersService.kt:473` (and helpers) | Address line, label, landmark, city/state bounds. |
| `400` | `INVALID_PINCODE` | `pizzora-api/src/services/zones.rs:313`, `pizzora-db/src/users.rs` | `UsersService.kt:476`, `DeliveryZoneService.kt` | Must match 6-digit Indian pincode format (`^[1-9][0-9]{5}$`). |
| `400` | `USER_PROFILE_ERROR` / specific field errors | `pizzora-db/src/users.rs` | `UsersService.kt` | Also `INVALID_NAME`, `INVALID_PHONE`. |
| `404` | `ADDRESS_NOT_FOUND` | `checkout.rs:166`, `pricing.rs:104`, `users.rs` | `CheckoutService.kt:539`, `PricingService.kt:237`, `UsersService.kt` | Missing saved address (or non-owned on address delete/update). |
| `404` | `STAFF_NOT_FOUND` | `pizzora-db/src/users.rs:526` | `UsersService.kt:356` | Missing staff account on `PATCH /owner/staff/{userId}`. |
| `404` | `USER_NOT_FOUND` | `pizzora-db/src/notifications.rs:376`, `users.rs` | `NotificationService.kt:201`, `UsersService.kt` | Missing user record. |
| `409` | `EMPLOYEE_CODE_EXISTS` | `pizzora-db/src/users.rs:426` | `UsersService.kt:282` | Duplicate unique `employee_code`. |
| `409` | `ADDRESS_LIMIT_EXCEEDED` *(if enforced)* / ownership `403 FORBIDDEN` | `pizzora-db/src/users.rs`, `checkout.rs:173`, `pricing.rs:111` | `UsersService.kt`, `CheckoutService.kt` | Cross-user address access in `/checkout` & `/pricing/quote` returns `403 FORBIDDEN`. |

### 6.4 Store Config, Delivery Zones & Scheduled Slots

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_STORE_NAME` / `INVALID_GST_BPS` / `INVALID_PREP_MINS` | `services/config.rs:94,108,118` | `RestaurantConfigService.kt:66,69,72` | Full parity on store settings validation. |
| `400` | `INVALID_AREA_NAME` / `INVALID_MIN_ORDER` / `INVALID_DELIVERY_FEE` | `services/zones.rs:84,90,96` | `DeliveryZoneService.kt:84,87,90` | Full parity (`INVALID_MIN_ORDER` shared with coupons). |
| `400` | `INVALID_ETA` *(Rust)* vs `INVALID_ESTIMATED_MINS` *(Ktor)* | `services/zones.rs:102` | `DeliveryZoneService.kt:93` | **`ERR-09`:** Code name mismatch (`INVALID_ETA` vs `INVALID_ESTIMATED_MINS`). |
| `400` | `INVALID_FULFILLMENT_TYPE` / `INVALID_DATE` / `INVALID_TIME` / `INVALID_SLOT_WINDOW` / `INVALID_SLOT_CAPACITY` / `INVALID_CUTOFF_AT` / `INVALID_CUTOFF_MINUTES` | `services/slots.rs:25,123,129,375,392,400` | `ScheduledSlotService.kt:119,122,354,359,368,381` | Full parity across scheduled delivery/pickup slots. |
| `404` | `RESTAURANT_SETTINGS_MISSING` | `services/config.rs:57` | *(Ktor falls back / seeded row `id=1`)* | Rust fails explicitly if `restaurant_settings` row `1` is missing (`GET /owner/config`). |
| `404` | `ZONE_NOT_FOUND` *(Rust)* vs `DELIVERY_ZONE_NOT_FOUND` *(Ktor)* | `services/zones.rs:175` | `DeliveryZoneService.kt:166` | **`ERR-09`:** Code name mismatch on `PUT /owner/zones/{id}`. |
| `404` | `SLOT_NOT_FOUND` | `services/checkout.rs:259`, `services/slots.rs` | `CheckoutService.kt:488`, `ScheduledSlotService.kt` | Missing scheduled slot. |
| `409` | `DELIVERY_ZONE_EXISTS` | `services/zones.rs:129` | `DeliveryZoneService.kt:117` | Duplicate active/existing pincode zone. |
| `409` | `SLOT_ALREADY_EXISTS` / `SLOT_CAPACITY_BELOW_RESERVED` / `SLOT_IN_USE` / `SLOT_FULL` | `services/slots.rs:166,235,327`, `checkout.rs:284` | `ScheduledSlotService.kt:155,233,324`, `CheckoutService.kt:507` | Full parity on slot conflicts & capacity exhaustion. |
| `422` | `SLOT_UNAVAILABLE` / `SLOT_CUTOFF_PASSED` | `services/checkout.rs:272,278` | `CheckoutService.kt:501,504` | Inactive slot or booking past cutoff window. |

### 6.5 Catalog, Categories, Modifiers & Product Images

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_CATEGORY_NAME` | `services/categories.rs:78` | `CategoriesService.kt:84` | Full parity. |
| `400` | `INVALID_SORT_ORDER` | `services/categories.rs:84` | *(Ktor allows / clamps or validates elsewhere)* | Rust validates `sort_order >= 0`. |
| `400` | `INVALID_PRODUCT_NAME` / `MISSING_VARIANTS` / `DUPLICATE_VARIANT_SIZE` / `INVALID_PRICE` / `INVALID_CRUST_NAME` / `INVALID_TOPPING_NAME` / `INVALID_SIZE_CODE` | `services/catalog.rs:35,239,246,254,260,641,797` | `CatalogService.kt:99,102,105,109,398,476` | Full parity (`CatalogService.kt:113` emits `INVALID_CATEGORY_ID` vs Rust `INVALID_UUID`, `ERR-09`). |
| `400` | `UNSUPPORTED_IMAGE_TYPE` / `IMAGE_TOO_LARGE` / `IMAGE_NOT_UPLOADED` / `IMAGE_DELETED` | `services/images.rs:55,63,187`, `storage.rs:328` | `ProductImagesService.kt:51,57,180,193` | Full parity on image MIME, size limits, S3 verification, deleted state. |
| `404` | `CATEGORY_NOT_FOUND` / `PRODUCT_NOT_FOUND` / `VARIANT_NOT_FOUND` / `CRUST_NOT_FOUND` / `TOPPING_NOT_FOUND` / `IMAGE_NOT_FOUND` | `services/catalog.rs:274,347,577,709,869`, `services/images.rs:177` | `CatalogService.kt:121,297,355,443,537`, `ProductImagesService.kt:168` | Full parity. |
| `409` | `CATEGORY_EXISTS` vs `CATEGORY_NAME_EXISTS`; `VARIANT_EXISTS` vs `VARIANT_SIZE_EXISTS`; `CRUST_EXISTS` vs `CRUST_NAME_EXISTS`; `TOPPING_EXISTS` vs `TOPPING_NAME_EXISTS` | `categories.rs:107`, `catalog.rs:535,670,827` | `CategoriesService.kt:118`, `CatalogService.kt:329,421,514` | **`ERR-09`:** Rust uses `*_EXISTS`; Ktor uses `*_NAME_EXISTS` / `*_SIZE_EXISTS`. |
| `409` | `CATEGORY_IN_USE` *(Ktor)* vs `204 No Content` *(Rust)* | `categories.rs:252-264` (soft-deactivates) | `CategoriesService.kt:219` (`409 CATEGORY_IN_USE`) | **`ERR-08`:** Behavioral + status divergence on `DELETE /owner/categories/{id}`. |
| `422` | `INVALID_IMAGE_SIGNATURE` | `services/images.rs:243` | `ProductImagesService.kt:215` | Uploaded S3 object magic bytes do not match declared MIME type. |
| `503` | `OBJECT_STORAGE_UNAVAILABLE` | `services/images.rs:72` | `S3ObjectStorageClient.kt:28`, `ProductImagesService.kt:64` | S3/R2 storage endpoint missing or unconfigured. |

### 6.6 Cart, Phase 8 Modifiers, Pricing Quote, Coupons & Checkout

| HTTP Status | Canonical `error.code` (`details`) | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `EMPTY_CART` | `checkout.rs:70` *(missing in `pricing.rs`!)* | `CheckoutService.kt:74`, `PricingService.kt:44` | **`ERR-02`:** Add to Rust `services/pricing.rs`. |
| `400` | `CART_LIMIT_EXCEEDED` / `INVALID_QUANTITY` | `cart_validation.rs:334,345` | `CartService.kt:178,182`, `PricingService.kt:47,55` | Max 50 distinct line items; 1..20 qty per line. |
| `400` | `INVALID_PRODUCT_ID` / `INVALID_VARIANT_ID` / `INVALID_CRUST_ID` / `INVALID_TOPPING_ID` / `VARIANT_PRODUCT_MISMATCH` | `cart_validation.rs:474,484,493,500` | `CartService.kt:75,78,84,88` | Full parity on cart/quote FK reference errors. |
| `400` | `CHEESE_NOT_IN_PRODUCT` / `SAUCE_NOT_IN_PRODUCT` / `STANDARD_TOPPING_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` | `cart_validation.rs:512,535,557`, `cart.rs:531` | `CartService.kt:372,382,392,409` | Full parity on Phase 8 product-modifier ownership. |
| `400` *(broken in Rust `ERR-01`)* | `CHEESE_UNAVAILABLE` / `SAUCE_UNAVAILABLE` / `STANDARD_TOPPING_UNAVAILABLE` / `HALF_AND_HALF_UNAVAILABLE` / `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED` / `HALF_AND_HALF_LEFT_RIGHT_OVERLAP` | `cart_validation.rs:521,544,566,616,641`, `cart.rs:537` | `CartService.kt:369,379,389,404,422,428` | **`ERR-01`:** Named `DomainError` variants collapse to `VALIDATION_ERROR` in `error.rs:162`! (`cart.rs:537` emits `HALF_AND_HALF_UNAVAILABLE` directly via `ApiError::validation`). |
| `400` | `HALF_AND_HALF_TOPPING_MISMATCH` | `cart.rs:545` | *(BL-08 Rust extra exact-match check)* | `BL-08` / `ERR-09`: Rust rejects mismatched left/right topping lists against `half_and_half_configs`. |
| `400` | `FEATURE_DISABLED` | `cart.rs` (`ensure_modifier_features_enabled`), `orders_payments.rs:258` (`404` bug!) | `Phase8Modifiers.kt:394` (`400`) | **`ERR-06`:** Reorder route returns `404 FEATURE_DISABLED` instead of `400`. |
| `400` / `422` | `ARITHMETIC_OVERFLOW` | `pricing.rs:29,35,224` (`400`); `pizzora-core` collapsed via `ERR-01` | `PricingService.kt:212` (`400`), `CartService.kt:615` (`422`) | **`ERR-01` & `ERR-10`:** Harmonize `400` vs `422`. |
| `400` | `INVALID_COUPON_CODE` / `INVALID_DISCOUNT_TYPE` / `INVALID_DISCOUNT_VALUE` / `INVALID_PERCENT_BPS` / `INVALID_MAX_DISCOUNT` / `INVALID_MIN_ORDER` / `INVALID_MAX_USES` / `INVALID_MAX_USES_PER_USER` / `INVALID_COUPON_WINDOW` / `INVALID_SUBTOTAL` / `INVALID_TIMESTAMP` | `pizzora-core/src/pricing.rs:509-570,673`, `pizzora-db/src/coupons.rs:872,889` | `CouponService.kt:180,555,684-716`, `CouponRoutes.kt:41` | Full parity (`INVALID_DISCOUNT_TYPE` parsed via serde/manual helper in Rust). |
| `400` | `MISSING_IDEMPOTENCY_KEY` / `INVALID_IDEMPOTENCY_KEY` | `checkout.rs:53,59` | `CheckoutService.kt:70` | `Idempotency-Key` header required (`1..=128` printable ASCII) on `POST /checkout`. |
| `400` | `ADDRESS_REQUIRED` / `SCHEDULED_SLOT_REQUIRED` / `UNEXPECTED_SCHEDULED_SLOT` / `INVALID_FULFILLMENT_TYPE` / `INVALID_PAYMENT_METHOD` / `INVALID_SCHEDULE_TYPE` | `checkout.rs:149,241,305` | `CheckoutService.kt:115,121,124` | Delivery address vs pickup/slot rules. |
| `404` | `COUPON_NOT_FOUND` | `pizzora-db/src/coupons.rs:248` | `CouponService.kt:146` | Owner coupon endpoints (`404`; quote/checkout uses `422 COUPON_NOT_FOUND`). |
| `409` | `COUPON_CODE_EXISTS` | `pizzora-db/src/coupons.rs:203` | `CouponService.kt:111` | Duplicate normalized uppercase coupon code. |
| `409` | `STORE_CLOSED` | `checkout.rs:122` | `CheckoutService.kt:171` | `restaurant_settings.is_accepting_orders = FALSE`. |
| `409` | `IDEMPOTENCY_CONFLICT` | `checkout.rs:97` | `CheckoutService.kt:159` | Same `Idempotency-Key` reused with a different checkout payload hash. |
| `409` | `COUPON_USAGE_LIMIT_REACHED` / `COUPON_USER_LIMIT_REACHED` | `pizzora-core/src/pricing.rs:626,645` (`use_conflict_on_limit = true`) | `CouponService.kt:617,648` | Global or per-user redemption limit hit during transactional **checkout**. |
| `422` | `COUPON_NOT_FOUND` / `COUPON_INACTIVE` / `COUPON_NOT_STARTED` / `COUPON_EXPIRED` | `pizzora-core/src/pricing.rs:588-600`, `coupons.rs` | `CouponService.kt:587-593` | Semantically invalid coupon on quote/checkout. |
| `422` | `COUPON_MIN_ORDER_NOT_MET` (`details: min_order_paise`) | `pizzora-core/src/pricing.rs:606` *(empty details!)* | `CouponService.kt:596` (`details: {"min_order_paise"}`) | **`ERR-04`:** Rust currently loses `details["min_order_paise"]`. |
| `422` | `COUPON_USAGE_LIMIT_REACHED` / `COUPON_USER_LIMIT_REACHED` | `pizzora-core/src/pricing.rs:631,650` (`use_conflict_on_limit = false`) | `CouponService.kt` (`UnprocessableEntityException`) | Limit hit during non-mutating **quote** preview returns `422` instead of `409`. |
| `422` | `ZONE_UNSERVICEABLE` (`details: pincode`) | `pricing.rs:141`, `checkout.rs:190` | `PricingService.kt:117`, `CheckoutService.kt:185` | **Full parity** (`details["pincode"]` populated in both Rust & Ktor; consumed by Android `CheckoutQuoteViewModel.kt:247,452,610,702`). |
| `422` | `DELIVERY_MIN_ORDER_NOT_MET` (`details: min_order_paise`) | `checkout.rs:199` *(missing on `/pricing/quote`!)* | `PricingService.kt:123`, `CheckoutService.kt:191` | **`ERR-02`:** `checkout.rs` populates `details["min_order_paise"]`, `pricing.rs` omits the check entirely! |
| `422` | `CART_ITEMS_UNAVAILABLE` *(Ktor)* / `CART_ITEM_UNAVAILABLE` *(Rust)* (`details: issue_code, product_id`) | `pricing.rs:72`, `checkout.rs:133` | `PricingService.kt:91` (`details`), `CheckoutService.kt:652` | **`ERR-03`:** Plural + `details` in Ktor vs singular + `{}` in Rust. |
| `422` | `ZERO_ORDER_TOTAL` | `checkout.rs:347` | `CheckoutService.kt:220` | Final total `<= 0` when online Razorpay payment is selected. |

### 6.7 Orders, Cancellation, Reorder, KDS & Notifications

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `CANCEL_REASON_REQUIRED` / `INVALID_STATUS` / `INVALID_STATUS_FILTER` / `INVALID_PRIORITY_REASON` | `pizzora-db/src/orders.rs:593`, `kitchen.rs:507` (`INVALID_STATUS`) | `OrderService.kt:128`, `OwnerRoutes.kt:29` (`INVALID_STATUS`), `KitchenRoutes.kt:44` (`INVALID_STATUS_FILTER`) | **`ERR-09`:** `GET /kds/tickets?status=` uses `INVALID_STATUS` in Rust vs `INVALID_STATUS_FILTER` in Ktor. |
| `403` | `FORBIDDEN` | `orders.rs`, `checkout.rs`, `notifications.rs` | `OrderService.kt`, `NotificationService.kt` | Non-owner customer accessing another user's order or notification. |
| `404` | `ORDER_NOT_FOUND` | `orders.rs`, `kitchen.rs:160`, `pizzora-payments` | `OrderService.kt`, `KitchenService.kt:99`, `PaymentService.kt` | Full parity across customer, KDS, payment, and owner order routes. |
| `404` | `NOTIFICATION_NOT_FOUND` | `pizzora-db/src/notifications.rs:199` | `NotificationService.kt:108` | Full parity on `PATCH /notifications/{id}/read`. |
| `404` *(bug)* | `FEATURE_DISABLED` (on `POST /orders/{id}/reorder`) | `routes/orders_payments.rs:258` | `Phase8Modifiers.kt:394` (`400`) | **`ERR-06`:** Rust uses `404`; Ktor uses `400`. |
| `409` | `INVALID_ORDER_TRANSITION` / `INVALID_PRIORITY_STATE` / `ORDER_NOT_CANCELLABLE` | `pizzora-db/src/orders.rs:615`, `kitchen.rs:209` | `OrderService.kt:162`, `KitchenService.kt:140` | Enforces `OrderStateMachine` state-transition & priority invariants. |

### 6.8 Payments, Verification, Webhooks & Refunds (`pizzora-payments`)

| HTTP Status | Canonical `error.code` | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_IDEMPOTENCY_KEY` / `INVALID_VERIFY_PAYLOAD` / `INVALID_REFUND_REASON` / `INVALID_RECEIPT_INPUT` | `retry_and_verify.rs`, `verify_client.rs:23`, `refund_ops.rs:164`, `receipts.rs:24` | `PaymentService.kt:82,344,937` | `INVALID_RECEIPT_INPUT` is Rust internal receipt formatter validation (`500`/`400`). |
| `400` | `MALFORMED_WEBHOOK_JSON` / `MISSING_WEBHOOK_EVENT` / `MISSING_PAYMENT_ENTITY` / `MISSING_GATEWAY_PAYMENT_ID` / `MISSING_GATEWAY_ORDER_ID` / `MISSING_REFUND_ENTITY` / `MISSING_GATEWAY_REFUND_ID` | `webhook.rs:77,87,104,112,121,193,200` | `WebhookService.kt:68,72,79,81,83,128,130` | **100% parity**; HMAC check runs *before* all JSON parsing! |
| `401` | `INVALID_PAYMENT_SIGNATURE` | `verify_client.rs:64` | `PaymentService.kt:379` | Client checkout HMAC mismatch. |
| `401` | `INVALID_WEBHOOK_SIGNATURE` | `webhook.rs:70` | `WebhookService.kt:63` | Razorpay webhook HMAC mismatch; both audit `RAZORPAY_WEBHOOK_INVALID_SIGNATURE` first. |
| `404` | `PAYMENT_NOT_FOUND` / `PAYMENT_ATTEMPT_NOT_FOUND` / `REFUND_NOT_FOUND` | `repo.rs:103`, `capture.rs:46`, `refund_ops.rs:71` | `PaymentService.kt:433,1341` | `REFUND_NOT_FOUND` used in webhook/retry edge paths. |
| `409` | `ORDER_NOT_RETRYABLE` / `PAYMENT_METHOD_NOT_RETRYABLE` / `PAYMENT_WINDOW_EXPIRED` / `PAYMENT_ALREADY_SETTLED` / `IDEMPOTENCY_KEY_CONFLICT` / `GATEWAY_ORDER_MISMATCH` / `NO_CAPTURED_FUNDS` / `ALREADY_REFUNDED` / `REFUND_CONFLICT` | `retry_and_verify.rs:71,83,94,100,125`, `capture.rs:56`, `refund_ops.rs:182,326,368` | `PaymentService.kt:101,108,116,119,140,437,949,1046,1074` | **Full parity** on payment state/idempotency conflicts. |
| `409` | `PAYMENT_AMOUNT_MISMATCH` | `capture.rs:121` | `PaymentService.kt:484` | **`BL-07` / `ERR-14`:** Rust omits `PAYMENT_AMOUNT_MISMATCH` audit row before rejection. |
| `422` | `REFUND_UNSUPPORTED_METHOD` / `INVALID_REFUND_AMOUNT` | `refund_ops.rs:176,337` | `PaymentService.kt:946,1051` | COD refunds disallowed (`REFUND_UNSUPPORTED_METHOD`); refund `<= 0` or exceeding remaining captured amount. |
| `502` | `GATEWAY_ERROR` *(Rust)* / `RAZORPAY_*` *(Ktor internal/gateway)* | `error.rs:217` (`PaymentError::Gateway`) | `RazorpayClient.kt:29,104,325,341,366` (`RAZORPAY_NOT_CONFIGURED`, `RAZORPAY_NETWORK_ERROR`, `RAZORPAY_CALL_ERROR`, `RAZORPAY_INVALID_JSON`, `GATEWAY_ORDER_ERROR`, `GATEWAY_REFUND_ERROR`) | **`ERR-14`:** Rust collapses all gateway transport errors into sanitized `502 GATEWAY_ERROR`. |

### 6.9 Inventory, Recipes, Reporting, Audit & Internal/System Codes

| HTTP Status | Canonical `error.code` (`details`) | Rust Source | Ktor Source | Parity / Notes |
|---|---|---|---|---|
| `400` | `INVALID_INGREDIENT_NAME` / `INVALID_THRESHOLD` / `INVALID_INITIAL_STOCK` / `INVALID_OPERATION_ID` / `INVALID_ADJUST_REASON` / `INVALID_DELTA_QTY` / `OVERFLOW` | `pizzora-db/src/inventory.rs:179,185,191,372,381,387,460` | `InventoryService.kt:58,61,64,191,194,197` | `OVERFLOW` tracked in `ERR-11`. |
| `400` | `INVALID_RECIPE_QUANTITY` | `services/recipes.rs:80` | `RecipeService.kt:45` | Quantity must be `> 0`. |
| `400` | `DUPLICATE_RECIPE_INGREDIENT` *(Ktor only)* | *(Rust merges duplicates — `ERR-07`)* | `RecipeService.kt:51` | `ERR-07` reconciliation item. |
| `400` | `INVALID_DATE_RANGE` / `DATE_RANGE_TOO_LARGE` / `INVALID_DATE` | `services/reporting.rs:437,445,456` | `ReportingService.kt:426,430,438` | `from > to`, `> 90` days, or invalid `YYYY-MM-DD`. |
| `400` | `INVALID_CURSOR` | `pizzora-db/src/audit.rs:233` | `AuditService.kt:130` | Invalid keyset pagination cursor on `/owner/audit-logs`. |
| `404` *(Ktor)* / `400` *(Rust recipes)* | `INGREDIENT_NOT_FOUND` | `pizzora-db/src/inventory.rs` (`404`/`422`), `services/recipes.rs:122` (`400`) | `InventoryService.kt:115` (`404`/`422`), `RecipeService.kt:71` (`404`) | **`ERR-07`:** Align `recipes.rs` to `404 INGREDIENT_NOT_FOUND`. |
| `404` | `RECIPE_TARGET_NOT_FOUND` *(Ktor)* vs `VARIANT_NOT_FOUND`/`CRUST_NOT_FOUND`/`TOPPING_NOT_FOUND` *(Rust)* | `services/recipes.rs:99,106,113` | `RecipeService.kt:57` | **`ERR-07`:** Variant/crust/topping target not found. |
| `409` | `INGREDIENT_EXISTS` / `OPERATION_ID_CONFLICT` | `pizzora-db/src/inventory.rs:214,439` | `InventoryService.kt:85,248` | Full parity on duplicate ingredient name & reused `operation_id` with different delta. |
| `422` | `INGREDIENT_UNAVAILABLE` / `INSUFFICIENT_AVAILABLE_STOCK` / `INSUFFICIENT_INVENTORY` (`details: ingredient_id, ingredient_name`) | `pizzora-db/src/inventory.rs:465,590,597` | `InventoryService.kt:258,361,368` (`details`) | **`ERR-05`:** Rust `pizzora-db` drops `details.{ingredient_id, ingredient_name}` on `INSUFFICIENT_INVENTORY`. |
| Internal (`500` / startup) | `INVALID_DATABASE_SSLMODE`, `FLYWAY_CHECKSUM_MISMATCH`, `FLYWAY_HISTORY_INVALID`, `CATALOG_INVARIANT_VIOLATION`, `UNSAFE_DATABASE_STATE`, `SQLX_CHECKSUM_MISMATCH`, `SMTP_INVALID_FROM_ADDRESS`, `SMTP_INVALID_RECIPIENT`, `SMTP_MESSAGE_BUILD_FAILED` | `pizzora-db/src/{pool.rs,error.rs}`, `pizzora-workers` | `DatabaseFactory.kt`, `EmailSender.kt` | Internal startup, migration, or worker errors; never emitted as raw code on public HTTP (`500 INTERNAL_ERROR` if reached during request). |

### 6.10 Embedded Cart Validation Soft Issues (`CartValidationIssueCode` — NOT HTTP Errors)

On `GET /api/v1/cart` (`R-024`) and `PUT /api/v1/cart` (`R-025`), unavailable or deactivated catalog/modifier items are **persisted and returned inside `200 OK` (`CartResponseDto.items[*].issues[*]`)** rather than failing the HTTP response, unless a structural FK reference fails (`400 *NOT_IN_PRODUCT` / `INVALID_*_ID`):

- **`CartValidationIssueCode` (16/16 parity verified in `M1-03`):** `PRODUCT_UNAVAILABLE`, `VARIANT_UNAVAILABLE`, `CRUST_UNAVAILABLE`, `TOPPING_UNAVAILABLE`, `INVALID_QUANTITY`, `VARIANT_PRODUCT_MISMATCH`, `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, `HALF_AND_HALF_UNAVAILABLE`, `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`, `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`, `STANDARD_TOPPING_NOT_IN_PRODUCT`, `CHEESE_NOT_IN_PRODUCT`, `SAUCE_NOT_IN_PRODUCT`, `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`.
- **When Promoted to HTTP Error:** On `POST /api/v1/pricing/quote` (`R-034`) and `POST /api/v1/checkout` (`R-055`), any remaining unavailable item (`!evaluated.all_available`) blocks the quote/order with **`422 CART_ITEMS_UNAVAILABLE`** / **`CART_ITEM_UNAVAILABLE`** (`ERR-03`).

---

## 7. Security, Non-Leakage & Android Client Error Contract (`AD-04`)

### 7.1 Server Error Sanitization Invariants

1. **Zero Secret / SQL / Infrastructure Leakage:** `ConfigError`, `sqlx::Error`, `DbError::Migrate`, `DbError::AdvisoryLock`, `DbError::MigrationChecksumMismatch`, `AuthError::Crypto`, `AuthError::Email`, and `PaymentError::Gateway` MUST log raw diagnostics solely to structured server `tracing` logs and emit only static sanitized `ApiError::internal()` (`500 INTERNAL_ERROR`) or `502 GATEWAY_ERROR` (`"Payment gateway communication failed."`) to clients.
2. **Webhook Anti-Oracle Rule:** `/api/v1/webhooks/razorpay` (`R-077`) MUST verify HMAC-SHA256 on raw request bytes (`<= 512 KiB`) **before** any JSON deserialization or database lookup, returning `401 INVALID_WEBHOOK_SIGNATURE` on signature mismatch without confirming whether an order/payment ID exists.
3. **Auth Timing & Audit Hardening (`BL-14`):** `INVALID_CREDENTIALS` MUST remain indistinguishable across wrong-password and unknown-email login attempts; unknown-email constant-time dummy Argon2id hardening is queued for `M4-02`.

### 7.2 Android `PizzoraApiClient.kt` Error Handling Rules (Must Not Break)

Direct source inspection of `app/src/main/java/com/example/core/network/PizzoraApiClient.kt` (`136-141, 420-426, 1029-1045`) and callers establishes these hard client invariants:

1. **Primary Decode & Synthetic Fallback:** `throwDecodedError()` parses `ApiErrorEnvelope`. If parsing fails (e.g., proxy gateway error or Axum raw `Query<T>` text response `ERR-12`), Android constructs `PizzoraApiException(statusCode, code = "HTTP_${response.status.value}", message = body.ifBlank { status.description })`.
2. **Automatic Single-Flight Token Refresh (`401`):** Ktor client `Auth` plugin triggers `/api/v1/auth/refresh` strictly on **HTTP `statusCode == 401`** (not specific `error.code` strings). Only if refresh fails with invalid/revoked/expired refresh token (`401`/`403`) does `SessionTransitionCoordinator` clear tokens.
3. **Cart Sync `422` Fallback (`KotlinContractsDomainBridge.kt:113-114`, `CartRepository.kt:536-544`):** When `PUT /api/v1/cart` returns HTTP **`422`**, Android automatically switches to `CartSyncAction.VALIDATE_CART_ONLY` (`POST /api/v1/cart/validate`). Backend must never repurpose `422` on `/cart` for unrelated structural rejections that belong on `400`.
4. **Quote & Checkout Branching on `code` + `details` (`CheckoutQuoteViewModel.kt:247,452,610-611,702-703,784-785`, `CheckoutViewModel.kt:464-466`):**
   - `error.code == "ZONE_UNSERVICEABLE"` or `"INVALID_PINCODE"` -> displays zone unserviceability UI.
   - `error.code == "DELIVERY_MIN_ORDER_NOT_MET"` -> parses `error.details["min_order_paise"]?.toLongOrNull()` as `Long` paise to display formatted INR minimum order threshold. **(Fixing `ERR-02` on `pizzora-api` `/pricing/quote` is mandatory for parity!)**
5. **Background Sync & Order Detail HTTP Status Branching:**
   - `OrderSyncWorker.kt:41`: stops background retry (`Result.failure()`) on any `statusCode in 400..499`; retries on `5xx` or network failure.
   - `OrdersViewModel.kt:126-128`: maps `403` to access-denied UI and `404` to order-not-found UI.
