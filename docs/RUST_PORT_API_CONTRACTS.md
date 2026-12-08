# PIZZORA — Canonical Rust Axum API Contracts (`M1-02`)

> **Task ID:** `M1-02` — Define Rust API contracts  
> **Date:** 2026-12-08  
> **Modification Scope:** Documentation only (`/docs/RUST_PORT_API_CONTRACTS.md`, `/PROGRESS.md`). Zero `.rs`, `.kt`, `.sql`, `.ts`, `.tsx`, Docker, Railway, or CI files modified or deleted.  
> **Authoritative Architecture Decisions (`AD-01`..`AD-07`, `ADR-0001`):**
> - **Rust-only target HTTP/Worker backend (`AD-01`, `AD-03`):** `pizzora-api` (Axum/Tokio/Tower/SQLx/Redis) owns the entire public HTTP and WebSocket surface (`/api/v1/*`, `/ws/v1/events`, `/metrics`), backed exclusively by the 8 existing Rust crates (`pizzora-core`, `pizzora-uniffi`, `pizzora-config`, `pizzora-db`, `pizzora-auth`, `pizzora-payments`, `pizzora-workers`, `pizzora-api`). **TypeScript/Node.js backend routes, APIs, auth, or business logic are prohibited.**
> - **Custom Rust authentication (`AD-02`, `UD-09 / B-01 RESOLVED`):** Authentication uses `pizzora-auth` (HS256 JWT `iss = "pizzora-api"`, Argon2id, SHA-256 refresh token single-use rotation & family reuse detection, 30s single-use WS tickets, server DB RBAC). **Better Auth is `REJECTED` / NOT USED.**
> - **Kotlin/Android & Ktor parity boundary (`AD-04`, `AD-05`, `AD-07`):** Android remains Kotlin + Jetpack Compose (`PizzoraApiClient.kt`, `WebSocketEventClient.kt`, `shared/contracts/`). Wire paths, HTTP verbs, query parameters, headers, status codes, pagination/clamping rules, and envelopes preserve Ktor & `shared/contracts/` compatibility. Ktor (`backend/`) stays untouched until staging parity, explicit production cutover (`M12-01`), and separate Ktor retirement approval (`M12-11`).
> - **Runtime Verification Status:** Static specification verified against source on disk (`VERIFIED` in repo); Cargo/PostgreSQL/Redis/Android runtime execution remains `NOT_EXECUTED` (`BL-01`: `cargo`/`rustc` absent in container).

---

## 1. Scope, Authority & Task Boundaries

This document locks the transport- and route-level HTTP/WebSocket API contract for the Rust `pizzora-api` service (and internal `pizzora-workers` `:8081` operational endpoints) as required by `M1-02`:

1. **Covered by `M1-02` (This Document):**
   - Canonical base paths, versioning, global `404`/`405` fallbacks, and worker `:8081` endpoints (§2).
   - Middleware execution order, correlation ID (`X-Request-Id`), security response headers, CORS behavior, special request headers (`Authorization`, `Idempotency-Key`, `X-Razorpay-Signature`, `X-Razorpay-Event-Id`), and request/WS body limits (§3).
   - Route-group and auth-endpoint rate limiting policies, keys, and `429` headers/details (§4).
   - Authentication, session verification, WebSocket upgrade/auth/426 rules, and raw-body webhook validation (§5).
   - Wire casing, currency units (`i64` paise), UTC vs `Asia/Kolkata` timestamps/dates, transport envelopes, and complete pagination/limit/cursor clamping invariants (§6).
   - Endpoint-by-endpoint transport contract for **all `103` normalized operations `R-001`..`R-103`** cross-referenced against [`docs/RUST_PORT_RESPONSIBILITY_MATRIX.md`](RUST_PORT_RESPONSIBILITY_MATRIX.md) (§7).
   - Realtime WebSocket replay, room isolation, frame format, heartbeat, and Ping/Pong close contract (§8).
   - OpenAPI `3.1.0` specification drift and open contract deltas queued for `M1-03`/`M1-04`/`M1-06`/`M1-09` (§9).
2. **Deferred to Dedicated Sibling `M1` Tasks (Not Expanded Redundantly Here):**
   - **`M1-03`:** Exhaustive field-by-field JSON schema comparison and mismatch remediation (`dto.rs`, `pizzora-db`, `pizzora-auth`, `pizzora-payments` vs `shared/contracts/*.kt`).
   - **`M1-04`:** Exhaustive `ApiError` error-code taxonomy and Ktor `ErrorHandling.kt` parity matrix.
   - **`M1-06`:** Formal authentication and RBAC role/permission enforcement policy matrix (including `profile:manage` / `notifications:read_own` and `BL-14`).
   - **`M1-08`:** Android client integration (`PizzoraApiClient.kt`, `WebSocketEventClient.kt`, `pizzora-uniffi`, Room `v3`–`v4`, update system).
   - **`M1-09`:** Formal closure of unresolved `OWNER_DECISION_REQUIRED` items (`OD-15`, `OD-ARCH-01`, `UD-01`..`UD-07`, `B-09`/`UD-10`/`UD-11`).

---

## 2. Transport, Base Paths, Versioning & Global Fallbacks

### 2.1 Listeners & API Prefixes

| Surface | Default Port (`AppConfig`) | Path Prefix / Mounted Paths | Owning Binary / Crate | Notes |
|---|---:|---|---|---|
| **REST Business API** | `PORT` (`8080`) | `/api/v1/*` | `pizzora-api` (`router.rs`) | Versioned v1 REST JSON endpoints (`101` operations: `R-001`..`R-003`, `R-005`..`R-084`, `R-086`..`R-103`). |
| **Prometheus Scrape (API)** | `PORT` (`8080`) | `/metrics` | `pizzora-api` (`router.rs:58`) | Unversioned Prometheus text v0.0.4 (`R-004`). Public on app port today (`BL-11`). |
| **Realtime WebSocket** | `PORT` (`8080`) | `/ws/v1/events` | `pizzora-api` (`router.rs:160`) | Versioned v1 WebSocket upgrade / `426` fallback (`R-085`). |
| **Worker Internal Probe & Metrics** | `WORKER_HEALTH_PORT` (`8081`) | `/health/worker`, `/metrics` | `pizzora-workers` (`http.rs:92-97`) | Separate listener when running standalone worker (`OD-ARCH-01` open). |

### 2.2 Route Count Reconciliation (`VERIFIED`)

| Category | Count | Source Proof |
|---|---:|---|
| Canonical normalized API operations (`R-001`..`R-103`) | **103** | `102` HTTP `(METHOD, path)` pairs + `1` WebSocket channel (`GET/WS /ws/v1/events`). |
| Ktor Routing DSL blocks | **104** | `RealtimeRoutes.kt` registers `get("/ws/v1/events")` (`426`) and `webSocket("/ws/v1/events")` (`101`) separately. |
| Axum `.route(...)` registrations | **82** | `rust/crates/pizzora-api/src/router.rs:55-303` groups multiple HTTP verbs per path and unifies `/ws/v1/events` into `realtime::ws_events`. |
| Axum global fallback handlers | **2** | `.fallback(json_not_found)` (`router.rs:304`) + `.method_not_allowed_fallback(json_method_not_allowed)` (`router.rs:305`). |
| Worker HTTP routes | **2** | `GET /health/worker`, `GET /metrics` (`pizzora-workers/src/http.rs:94-95`). |

### 2.3 Global Error Fallbacks (`router.rs:20-32, 304-305`)

- **Unmatched Path (`.fallback`):** Returns **`404 Not Found`** with `application/json` `ApiErrorEnvelope` (`error.code = "NOT_FOUND"`, `error.message = "The requested endpoint was not found."`), preserving `X-Request-Id` / `correlation_id`.
- **Unmatched HTTP Method on Registered Path (`.method_not_allowed_fallback`):** Returns **`405 Method Not Allowed`** with `application/json` `ApiErrorEnvelope` (`error.code = "METHOD_NOT_ALLOWED"`, `error.message = "HTTP method is not allowed for this endpoint."`), preserving `X-Request-Id` / `correlation_id`.

---

## 3. Middleware Pipeline, Standard Headers & Body Limits

### 3.1 Axum Middleware Execution Order (`router.rs:306-325`)

Requests pass **outer-to-inner** (opposite of `.layer(...)` registration order in `build_router`), and responses unwind **inner-to-outer**:

1. **`CorsLayer`** (`router.rs:35-51, 324`) — CORS preflight (`OPTIONS`) and `Access-Control-*` headers.
2. **`correlation_id_middleware`** (`middleware.rs:30-53`) — Validates or mints `X-Request-Id`, resolves `ClientIp`, binds task-local `REQUEST_CORRELATION_ID`, injects `CorrelationId` + `ClientIp` extensions, and attaches `X-Request-Id` response header.
3. **`security_headers_middleware`** (`middleware.rs:55-96`) — Appends defensive HTTP security headers to every response.
4. **`body_size_limit_middleware`** (`middleware.rs:98-161`, paired with `DefaultBodyLimit::disable()` at `router.rs:306`) — Enforces `Content-Length` and buffered body limits before JSON/raw deserialization.
5. **`rate_limit_middleware`** (`middleware.rs:163-210`) — Enforces per-route-group 60-second IP rate limits (`rate_limit.rs`).
6. **`metrics_and_logging_middleware`** (`middleware.rs:212-249`) — Tracks in-flight HTTP gauge, records Prometheus request latency/counters, and logs structured completion info (excluding `/api/v1/health/live`).
7. **Route Extractors & Handler Execution** — `AuthPrincipal`, `require_permission`, `ValidatedJson`/`OptionalJson`/`Bytes`, `Path`, `Query`, `HeaderMap`.

*(Ktor reference parity: `Application.kt` + `LoggingPlugin.kt` + `SecurityHardening.kt` install equivalent CallId, DefaultHeaders, BodySizeLimit, and RouteGroupRateLimit plugins; Ktor does not install an application-level CORS plugin.)*

### 3.2 Correlation ID Contract (`X-Request-Id`)

- **Request Header:** `X-Request-Id` (optional; case-insensitive HTTP header lookup `x-request-id`).
- **Validation Rule (`middleware.rs:288-296` == `LoggingPlugin.kt:14`):** Must match `^[A-Za-z0-9._-]{8,64}$`.
- **Normalization:** Valid incoming header is echoed verbatim; absent or invalid `X-Request-Id` triggers generation of a fresh UUID v4.
- **Propagation:** Returned on **every** HTTP response (`2xx`, `4xx`, `429`, `5xx`, fallback `404`/`405`) in the `X-Request-Id` header, echoed in `ApiErrorEnvelope.correlation_id`, and persisted in `audit_logs.correlation_id`.

### 3.3 Security Response Headers (`middleware.rs:55-96` == `SecurityHardening.kt:49-63`)

Every HTTP response from `pizzora-api` includes:

| Response Header | Exact Value | Condition |
|---|---|---|
| `Cache-Control` | `no-store` | Always |
| `Pragma` | `no-cache` | Always |
| `X-Content-Type-Options` | `nosniff` | Always |
| `X-Frame-Options` | `DENY` | Always |
| `Referrer-Policy` | `no-referrer` | Always |
| `Content-Security-Policy` | `default-src 'none'; frame-ancestors 'none'` | Always |
| `Permissions-Policy` | `geolocation=(), microphone=(), camera=()` | Always |
| `Cross-Origin-Resource-Policy` | `same-origin` | Always |
| `Strict-Transport-Security` | `max-age=31536000; includeSubDomains` | Only when `PIZZORA_ENV=production` |

### 3.4 CORS Policy (`router.rs:35-51` — `BL-11` Hardening Pending)

- **Allowed Origin:** Currently `Any` (`*`) in Rust `router.rs:36` (Ktor `Application.kt` installs no CORS plugin, relying on edge reverse proxy). Restricting origins via explicit allowlist env config is tracked in **`BL-11`** (`M8`/`M10`).
- **Allowed Methods:** `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `OPTIONS`.
- **Allowed Headers:** `Authorization`, `Content-Type`, `Accept`, `Idempotency-Key`, `X-Request-Id`.

### 3.5 Special Request Headers (`VERIFIED` vs `PizzoraApiClient.kt`)

| Header | Required On | Optional On | Wire Rules & Error Behavior |
|---|---|---|---|
| `Authorization` | All authenticated HTTP routes (`Bearer <jwt>`); fallback on `WS /ws/v1/events` | `WS /ws/v1/events` (when `?ticket=` supplied) | Prefix `Bearer ` or `bearer ` (case-insensitive per RFC 6750; non-empty token). Missing -> `401 UNAUTHORIZED`; bad format -> `401 UNAUTHORIZED`; expired/invalid JWT -> `401 INVALID_TOKEN`; revoked/inactive session -> `401 SESSION_REVOKED`. |
| `Content-Type` | All `ValidatedJson<T>` routes (`POST`/`PUT`/`PATCH` with required JSON body) | `OptionalJson<T>` routes when body is empty/whitespace | `ValidatedJson`: missing -> `400 UNSUPPORTED_MEDIA_TYPE` (`extractors.rs:114-116`); invalid JSON/field -> `400 MALFORMED_REQUEST`. `OptionalJson`: empty/whitespace body -> `None`; non-empty body requires `application/json` or `*+json`. *(Note `OptionalJson` omits explicit `Content-Type` requirement only when body is empty; Ktor `receiveNullable` relies on `ContentNegotiation`.)* |
| `Idempotency-Key` | `POST /api/v1/checkout` (`R-062`) | `POST /api/v1/orders/{id}/payments/retry` (`R-074`), `POST /api/v1/owner/orders/{id}/refund` (`R-078`) | Trimmed non-empty string (`1..=128` chars on checkout; Android sends UUID strings on `R-062`, `R-074`, `R-078`). Missing on `R-062` -> `400 MISSING_IDEMPOTENCY_KEY`; `>128` chars -> `400 INVALID_IDEMPOTENCY_KEY`; key reuse with different payload hash -> `409 IDEMPOTENCY_CONFLICT`; same payload -> **`200 OK`** (`idempotent_replay: true`) instead of `201 Created`. |
| `X-Razorpay-Signature` | `POST /api/v1/webhooks/razorpay` (`R-077`) | — | Lowercase hex HMAC-SHA256 over raw request body bytes using `RAZORPAY_WEBHOOK_SECRET`. Verified before JSON parse (`401 INVALID_WEBHOOK_SIGNATURE` + `audit_logs` on missing/mismatch). |
| `X-Razorpay-Event-Id` | — | `POST /api/v1/webhooks/razorpay` (`R-077`) | Optional Razorpay delivery event ID used for webhook deduplication alongside payload event key (`payment_events`). |

### 3.6 Request Payload & WebSocket Frame Size Limits (`pizzora-config/src/lib.rs:245-248`, `middleware.rs:98-161`)

- **Default Body Limit Bypass:** Methods `GET`, `HEAD`, `OPTIONS`, and WebSocket upgrades (`Upgrade: websocket`, case-insensitive) skip HTTP body buffering (`middleware.rs:104-112`).
- **Path-Scoped Body Limits (with `DefaultBodyLimit::disable()` overriding Axum's 2 MiB default):**
  - **`/api/v1/webhooks/*`:** `MAX_WEBHOOK_BODY_BYTES` = **`524,288` bytes (512 KiB)**.
  - **All other non-`GET/HEAD/OPTIONS` routes:** `MAX_JSON_BODY_BYTES` = **`262,144` bytes (256 KiB)**.
- **Rejection Contract:**
  - Unparseable or negative `Content-Length` header -> `400 Bad Request` (`INVALID_CONTENT_LENGTH`).
  - `Content-Length > max_bytes` OR streamed body `> max_bytes` -> **`413 Payload Too Large`** (`PAYLOAD_TOO_LARGE`) with `error.details.max_bytes = "<limit>"`.
- **WebSocket Frame Limit:** `MAX_WS_FRAME_BYTES` = **`65,536` bytes (64 KiB)**. Inbound Text/Binary frames exceeding `max_frame_bytes` trigger an immediate WebSocket Close frame and connection termination (`routes/realtime.rs:183-194`).

---

## 4. Rate Limiting Contract (`rate_limit.rs`, `middleware.rs:163-210`, `routes/auth.rs:15-125`)

- **Master Switch:** Controlled by `RATE_LIMIT_ENABLED` (default `true`). Backing store is Redis (`INCR` + `EXPIRE` on 60s window key `rl:...`) with automatic per-process in-memory HashMap fallback when Redis is unavailable (`rate_limit.rs:129-167`, matching Ktor `ResilientRateLimiter`).
- **Response Contract on Exhaustion:**
  - Status: **`429 Too Many Requests`** (`error.code = "RATE_LIMITED"`).
  - Header: **`Retry-After: 60`** (`retry_after_secs`).
  - Body `error.details`: `{ "group": "<group_label>", "retry_after_seconds": "60" }`.

### 4.1 Route-Group & Handler Rate-Limit Table (60-Second Window)

| Group Label | Enforcement Location | Paths Matched | Limit (`req / 60s`) | Rate-Limit Key |
|---|---|---|---:|---|
| *(Exempt — no group limiter)* | `rate_limit.rs:43-56` | Non-`/api/v1/*` paths (`/metrics`, `/ws/v1/events`), `/api/v1/health/live`, `/api/v1/health/ready`, `/api/v1/openapi.json` | Unlimited | N/A |
| `auth_register` | Handler (`routes/auth.rs:42`) | `POST /api/v1/auth/register` | **15** | `rl:auth:register:<client_ip>` |
| `auth_resend` | Handler (`routes/auth.rs:68`) | `POST /api/v1/auth/resend-verification` | **10** | `rl:auth:resend:<client_ip>` |
| `auth_login` | Handler (`routes/auth.rs:86`) | `POST /api/v1/auth/login` | **20** | `rl:auth:login:<client_ip>` |
| `auth_forgot` | Handler (`routes/auth.rs:114`) | `POST /api/v1/auth/forgot-password` | **10** | `rl:auth:forgot:<client_ip>` |
| `webhooks` | Middleware (`rate_limit.rs:58`) | `/api/v1/webhooks/*` | **120** | `rl:group:webhooks:<client_ip>` |
| `auth_verify` | Middleware (`rate_limit.rs:63`) | `/api/v1/auth/verify-email` | **15** | `rl:group:auth_verify:<client_ip>` |
| `auth_reset` | Middleware (`rate_limit.rs:68`) | `/api/v1/auth/reset-password` | **10** | `rl:group:auth_reset:<client_ip>` |
| `auth_refresh` | Middleware (`rate_limit.rs:73`) | `/api/v1/auth/refresh` | **30** | `rl:group:auth_refresh:<client_ip>` |
| `auth_ws_ticket` | Middleware (`rate_limit.rs:78`) | `/api/v1/auth/ws-ticket` | **30** | `rl:group:auth_ws_ticket:<client_ip>` |
| `checkout_payments` | Middleware (`rate_limit.rs:83`) | `/api/v1/checkout`, `/api/v1/payments/*`, `/api/v1/orders/*/payments/*` | **80** | `rl:group:checkout_payments:<client_ip>` |
| `ops` | Middleware (`rate_limit.rs:94`) | `/api/v1/owner/*`, `/api/v1/kds/*` | **240** | `rl:group:ops:<client_ip>` |
| `public` | Middleware (`rate_limit.rs:99`) | `/api/v1/catalog/*`, `/api/v1/delivery-zones/*`, `/api/v1/slots*`, `/api/v1/config/public` | **300** | `rl:group:public:<client_ip>` |
| `api` | Middleware (`rate_limit.rs:109`) | All remaining `/api/v1/*` endpoints (`/me*`, `/cart*`, `/coupons/*`, `/pricing/*`, `/orders*`, `/notifications*`, `/events/replay`) | **240** | `rl:group:api:<client_ip>` |

> **`BL-14` Client-IP Parity Delta (`VERIFIED`):** Ktor `SecurityHardening.kt:132` uses `call.request.origin.remoteAddress`, whereas Rust `middleware.rs:258-286` (`extract_client_ip`) currently prefers untrusted `X-Forwarded-For` / `X-Real-Ip` headers ahead of `ConnectInfo<SocketAddr>`. Hardening `extract_client_ip` with an explicit trusted-proxy check is queued in **`M4-02`**.

---

## 5. Authentication, Session & WebSocket Transport Rules (`AD-02`, `pizzora-auth`)

1. **Access Token Validation (`AuthPrincipal`, `extractors.rs:48-98`):**
   - Verifies HS256 signature (`JWT_SECRET`), `exp`, `iss = JWT_ISSUER` (default `"pizzora-api"`), and extracts `(sub -> user_id, sid -> session_id, role)`.
   - Queries `AuthorizationService::is_session_active(user_id, session_id)` (checking `user_sessions.revoked_at IS NULL AND expires_at > NOW()` and `users.is_active = TRUE`). Inactive/revoked sessions fail with `401 SESSION_REVOKED`.
   - **`BL-14` Open Items (`M4-02`/`M4-03`):** JWT `aud` claim validation is currently omitted (`jwt.rs:97-101`), and `extractors.rs:95` reads `role` from JWT claims rather than live `users.role_id` until token expiry (15m TTL default `JWT_ACCESS_TTL_SECONDS=900`).
2. **RBAC Permission Guard (`require_permission`, `extractors.rs:248-258`):**
   - Resolves `role_permissions` + `permissions` in PostgreSQL (short-TTL cache via `EphemeralCacheStore`). Returns `403 FORBIDDEN` when a permission is absent.
   - **Shared Ktor/Rust Seeded-Permission Parity (`M1-06`):** `GET/PATCH /api/v1/me`, `/api/v1/me/addresses*` (`R-014`..`R-019`) and `/api/v1/notifications*` (`R-079`..`R-083`) rely strictly on `AuthPrincipal` + `WHERE user_id = principal.user_id` scoping in both Ktor and Rust without calling `require_permission("profile:manage")` or `require_permission("notifications:read_own")`.
3. **WebSocket Auth & Non-Upgrade HTTP Behavior (`routes/realtime.rs:41-75`, `extractors.rs:166-246`):**
   - Authenticates **before** HTTP `101 Switching Protocols` upgrade: consumes single-use `?ticket=` (`ws_tickets`, 30s default TTL `WS_TICKET_TTL_SECONDS=30`) or falls back to `Authorization: Bearer <jwt>`, followed by active-session check (`is_session_active`).
   - Invalid/expired/replayed `?ticket=` returns `401 Unauthorized` (`INVALID_WS_TICKET` JSON `ApiErrorEnvelope`). Missing credentials or bad/revoked Bearer token returns `401` JSON `ApiErrorEnvelope` (matching Ktor `auth-ws` challenge `Application.kt:284-296`).
   - Plain HTTP `GET /ws/v1/events` **without** valid WebSocket upgrade headers (after passing authentication) returns **`426 Upgrade Required`** (`text/plain; charset=utf-8` body: `"WebSocket upgrade headers are required."`), matching Ktor `RealtimeRoutes.kt:44`.
4. **Razorpay Webhook Body Integrity (`routes/orders_payments.rs:158-174`):**
   - Extracts raw `axum::body::Bytes` prior to any JSON parsing and enforces constant-time HMAC-SHA256 verification against `X-Razorpay-Signature` before deserializing event payloads.

---

## 6. Wire Format, Timestamps, Money & Pagination Conventions

### 6.1 Serialization, Currency & Timezone Invariants

| Rule | Authoritative Contract | Exceptions / Verified Notes |
|---|---|---|
| **Field Casing** | **`snake_case`** across all HTTP/WS JSON requests, responses, and `ApiErrorEnvelope`. | **Phase 8 Reorder Exception (`AD-07`, `shared/contracts/OrderDto.kt:193-229`):** `ReorderResponseDto`, `ReorderItemDto`, and `ReorderUnavailableDto` on `R-069` serialize **`camelCase`** (`orderId`, `canReorder`, `unavailableItems`, etc.; already implemented at `orders.rs:1407-1461` & `dto.rs:592-645`). |
| **Enum Values** | **`SCREAMING_SNAKE_CASE`** (e.g., `DELIVERY`, `PICKUP`, `ASAP`, `SCHEDULED`, `PLACED`, `OUT_FOR_DELIVERY`, `RAZORPAY`, `COD`, `HEALTHY`, `DEGRADED`, `UNHEALTHY`, `UP`, `DOWN`). | Query parameters parsed case-insensitively (`parse_order_status`, `parse_fulfillment_type`). |
| **Money Representation** | **Signed 64-bit integer paise (`i64`)**; field suffix `*_paise`. Zero floating-point currency in JSON payloads or calculations. | GST rates in basis points (`gst_bps`, e.g., `500` = `5.00%`). |
| **Wire Timestamps** | **UTC ISO-8601 / RFC 3339** string (`SecondsFormat::Millis`, `...Z` via `error.rs:249-255` and `chrono::DateTime<Utc>::to_rfc3339()`). | `created_at` / `server_now` in `audit.rs` use `DateTime::to_rfc3339()` (microsecond precision valid RFC 3339; normalized check queued in `M1-03`). |
| **Store Calendar Dates** | **`YYYY-MM-DD` in `Asia/Kolkata` (`IST`, `+05:30`)** for `?date=` (`R-031`, `R-032`) and `?start_date=` / `?end_date=` (`R-101`, `R-102`). | Default on `R-031`: today in IST. Default on `R-101`/`R-102` when both omitted: last 7 inclusive IST days (`today_ist - 6` .. `today_ist`); max window **366 days**. |

### 6.2 Canonical Transport Envelopes

- **Error Envelope (`ApiErrorEnvelope`, `error.rs:15-28` == `ErrorHandling.kt`):**
  ```json
  {
    "error": {
      "code": "STRING_ERROR_CODE",
      "message": "Human-readable error explanation.",
      "details": { "optional_key": "string_value" }
    },
    "correlation_id": "uuid-or-validated-x-request-id",
    "timestamp": "2026-12-08T02:50:00.000Z"
  }
  ```
- **Readiness / Liveness Envelope (`HealthReadinessResponse`, `health.rs:10-71`):**
  ```json
  {
    "status": "HEALTHY | DEGRADED | UNHEALTHY",
    "dependencies": { "postgres": "UP | DOWN", "redis": "UP | DOWN", "minio": "UP | DOWN" },
    "service": "pizzora-api"
  }
  ```
  *(Verified minor diff on `R-001` / `R-002`: Rust emits `"service": "pizzora-api"`, whereas Ktor `ApiEnvelope.kt` defaults to `"pizzora-backend"`. Liveness emits `dependencies: { "server": "UP" }`. Readiness returns `200 OK` for `HEALTHY` or `DEGRADED`, and `503 Service Unavailable` for `UNHEALTHY`.)*

### 6.3 Pagination, Limit Clamping & Cursor Contracts (`VERIFIED`)

| Endpoint | Query Parameter(s) | Default | Clamping / Bounds | Ordering & Pagination / Window Semantics |
|---|---|---|---|---|
| `GET /api/v1/orders` (`R-067`) | `limit: Option<i64>` | **`50`** | **`1..=100`** (`orders.rs:200`) | `ORDER BY o.created_at DESC, o.id DESC`; non-paginated top-`N` cap. |
| `GET /api/v1/owner/orders` (`R-071`) | `status: Option<String>`, `limit: Option<i64>` | `status`: none; `limit`: **`50`** | **`1..=100`** (`owner.rs:117`) | `ORDER BY o.created_at DESC, o.id DESC` (filtered by `OrderStatus` when supplied; invalid status -> `400 INVALID_STATUS`). |
| `GET /api/v1/notifications` (`R-079`) | `unread: Option<bool>`, `limit: Option<i64>` | `unread`: **`false`**; `limit`: **`50`** | **`1..=100`** (`notifications.rs:112`) | `ORDER BY created_at DESC`; side-effect marks fetched `PENDING` rows `SYNCED`. |
| `GET /api/v1/events/replay` (`R-084`) | `since_seq: Option<i64>`, `limit: Option<i64>` | `since_seq`: **`0`**; `limit`: **`100`** | `since_seq.max(0)`; **`limit` `1..=200`** (`realtime.rs:288-289`); scans max **`1,000` outbox rows/call** in 100-row chunks | `ORDER BY stream_seq ASC`; returns `has_more` (`cursor_seq < global_high_water`) + `server_high_water_seq` for next `?since_seq=` call. |
| `GET /api/v1/kds/tickets` (`R-086`) | `include_completed: Option<bool>`, `status: Option<String>`, `limit: Option<i64>` | `include_completed`: **`false`**; `status`: none; `limit`: **`100`** | **`1..=200`** (`services/kitchen.rs:36`) | Priority DESC, `created_at` ASC, `id` ASC (completed last); when `include_completed=true` & `status` omitted, `COMPLETED` filtered to last **2 hours** (`NOW() - INTERVAL '2 hours'`). |
| `GET /api/v1/owner/inventory/ledger` (`R-098`) | `ingredient_id: Option<UUID>`, `limit: Option<i64>` | `ingredient_id`: none; `limit`: **`50`** | **`1..=200`** (`inventory.rs:518`) | `ORDER BY l.created_at DESC, l.id DESC`; invalid `ingredient_id` -> `400 INVALID_UUID`. |
| `GET /api/v1/owner/reports/{sales,operations}` (`R-101`, `R-102`) | `start_date: Option<String>`, `end_date: Option<String>` | Last **7 IST days** (`today_ist - 6 .. today_ist`); single date supplied -> 1-day range | Format `YYYY-MM-DD` (`400 INVALID_DATE`); `start <= end` (`400 INVALID_DATE_RANGE`); **max `366` inclusive days** (`400 DATE_RANGE_TOO_LARGE`) | Bounded half-open UTC interval derived from `Asia/Kolkata` midnight boundaries. |
| `GET /api/v1/owner/audit-logs` (`R-103`) | `entity_type`, `action`, `entity_id`, `cursor`, `limit: Option<i64>` | Filters: none; `cursor`: none; `limit`: **`50`** | **`1..=100`** (`audit.rs:120`) | Keyset pagination `(a.created_at, a.id) < (cur.ts, cur.id)` (`ORDER BY a.created_at DESC, a.id DESC`). `cursor` is **`URL_SAFE_NO_PAD` Base64** of `"<rfc3339>|<uuid>"`; invalid cursor -> `400 INVALID_CURSOR`. Lookahead `limit + 1` populates `next_cursor`. |

*(Note: Non-integer query values on strongly-typed Rust `Query<T>` parameters such as `limit`, `unread`, `include_completed`, `subtotal_paise`, `since_seq` are rejected at extraction by Axum with `400 Bad Request` via rejection mapping.)*

---

## 7. Canonical Endpoint Contract Catalog (`R-001`..`R-103` + Worker `:8081`)

### 7.1 Operational, Discovery & Metrics (`R-001`..`R-004`)

| ID | Method & Path | Query / Path / Headers | Auth / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-001** | `GET /api/v1/health/live` | None (excluded from `X-Request-Id` logging) | Public / Exempt | None | `200 OK`: `HealthReadinessResponse` | `dependencies: {"server":"UP"}`, `service: "pizzora-api"` (Ktor `"pizzora-backend"`). |
| **R-002** | `GET /api/v1/health/ready` | None | Public / Exempt | None | `200 OK` (`HEALTHY`/`DEGRADED`) or `503 Service Unavailable` (`UNHEALTHY`): `HealthReadinessResponse` | Probes PG (required), Redis (required only if `REDIS_REQUIRED=true`), S3 TCP (optional if `S3_ENABLED=true`). |
| **R-003** | `GET /api/v1/openapi.json` | None | Public / Exempt | None | `200 OK`: OpenAPI `3.1.0` JSON | Sparse spec (`66/82` paths, `16` missing; §9). |
| **R-004** | `GET /metrics` | None (excluded from `Request` info logs) | Public (`BL-11`) / Exempt | None | `200 OK` (`text/plain; version=0.0.4; charset=utf-8`): Prometheus metrics | Includes `realtime_hub` WS counts & PG pool metrics. |

### 7.2 Authentication & WebSocket Ticket Exchange (`R-005`..`R-013`)

| ID | Method & Path | Query / Path / Headers | Auth / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-005** | `POST /api/v1/auth/register` | Standard | Public / `auth_register` (`15/60s`) | `ValidatedJson<RegisterRequest>` | `201 Created`: `MessageResponse` | Queues encrypted `EMAIL_DELIVERY_REQUESTED` outbox row (`OD-15`). |
| **R-006** | `POST /api/v1/auth/verify-email` | Standard | Public / `auth_verify` (`15/60s`) | `ValidatedJson<VerifyEmailRequest>` | `200 OK`: `MessageResponse` | Consumes single-use verification token (`email_verification_tokens`). |
| **R-007** | `POST /api/v1/auth/resend-verification` | Standard | Public / `auth_resend` (`10/60s`) | `ValidatedJson<ResendVerificationRequest>` | `202 Accepted`: `MessageResponse` | Non-enumerating safe response + queues encrypted outbox email (`OD-15`). |
| **R-008** | `POST /api/v1/auth/login` | Standard | Public / `auth_login` (`20/60s`) | `ValidatedJson<LoginRequest>` | `200 OK`: `AuthTokensResponse` | Issues HS256 JWT + SHA-256 refresh token + session (`BL-14` gaps tracked in `M4`). |
| **R-009** | `POST /api/v1/auth/refresh` | Standard | Refresh token in body / `auth_refresh` (`30/60s`) | `ValidatedJson<RefreshTokenRequest>` | `200 OK`: `AuthTokensResponse` | Single-use rotation + family reuse revocation (`401`). |
| **R-010** | `POST /api/v1/auth/forgot-password` | Standard | Public / `auth_forgot` (`10/60s`) | `ValidatedJson<ForgotPasswordRequest>` | `202 Accepted`: `MessageResponse` | Non-enumerating safe response + queues reset email (`OD-15`). |
| **R-011** | `POST /api/v1/auth/reset-password` | Standard | Public (reset token) / `auth_reset` (`10/60s`) | `ValidatedJson<ResetPasswordRequest>` | `200 OK`: `MessageResponse` | Revokes all active sessions & refresh tokens for user. |
| **R-012** | `POST /api/v1/auth/logout` | `Authorization: Bearer` | `AuthPrincipal` / `api` (`240/60s`) | None / empty POST | `200 OK`: `MessageResponse` | Revokes caller's current `session_id` + linked refresh tokens (`BL-14`: no logout-all yet). |
| **R-013** | `POST /api/v1/auth/ws-ticket` | `Authorization: Bearer` | `AuthPrincipal` / `auth_ws_ticket` (`30/60s`) | None / empty POST | `200 OK`: `WsTicketResponse` | Mints 30s single-use WebSocket ticket in Redis + PG fallback. |

### 7.3 Customer Profile, Addresses & Owner Staff (`R-014`..`R-022`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-014** | `GET /api/v1/me` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `UserProfileDto` | `profile:manage` unguarded in both Ktor & Rust (§5.2). |
| **R-015** | `PATCH /api/v1/me` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | `ValidatedJson<UpdateProfileRequest>` | `200 OK`: `UserProfileDto` | Updates own `full_name` / `phone`. |
| **R-016** | `GET /api/v1/me/addresses` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `Vec<AddressDto>` | Default address ordered first. |
| **R-017** | `POST /api/v1/me/addresses` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | `ValidatedJson<UpsertAddressRequest>` | `201 Created`: `AddressDto` | Unsets prior default when `is_default=true`. |
| **R-018** | `PATCH /api/v1/me/addresses/{id}` | Path `id` (`address_id`), Bearer | `AuthPrincipal` + owner (`WHERE id=$1 AND user_id=$2`) / `api` (`240/60s`) | `ValidatedJson<UpsertAddressRequest>` | `200 OK`: `AddressDto` | Foreign/missing ID -> `404`. |
| **R-019** | `DELETE /api/v1/me/addresses/{id}` | Path `id` (`address_id`), Bearer | `AuthPrincipal` + owner / `api` (`240/60s`) | None | `204 No Content` | Promotes next address as default if active default removed. |
| **R-020** | `GET /api/v1/owner/staff` | `Authorization: Bearer` | `AuthPrincipal` + `owner:staff_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<StaffMemberDto>` | Lists non-customer staff accounts. |
| **R-021** | `POST /api/v1/owner/staff` | `Authorization: Bearer` | `AuthPrincipal` + `owner:staff_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateStaffRequest>` | `201 Created`: `StaffMemberDto` | Creates `KITCHEN_STAFF` or `OWNER`; audits `STAFF_CREATED`. |
| **R-022** | `PATCH /api/v1/owner/staff/{userId}` | Path `userId` (`user_id`), Bearer | `AuthPrincipal` + `owner:staff_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateStaffRequest>` | `200 OK`: `StaffMemberDto` | `BL-14`: role change alone does not revoke existing sessions until 15m JWT expiry (`M4-02`). |

### 7.4 Storefront Config, Delivery Zones & Scheduled Slots (`R-023`..`R-035`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-023** | `GET /api/v1/config/public` | None | Public / `public` (`300/60s`) | None | `200 OK`: `PublicConfigResponse` | Redis-cached `config:public:v1` (`15s` TTL). |
| **R-024** | `GET /api/v1/owner/settings` | `Authorization: Bearer` | `AuthPrincipal` + `owner:settings_manage` / `ops` (`240/60s`) | None | `200 OK`: `RestaurantSettingsDto` | Direct DB read (`restaurant_settings.id=1`). |
| **R-025** | `PUT /api/v1/owner/settings` | `Authorization: Bearer` | `AuthPrincipal` + `owner:settings_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateRestaurantSettingsRequest>` | `200 OK`: `RestaurantSettingsDto` | Invalidates public config + catalog caches; writes audit log. |
| **R-026** | `GET /api/v1/delivery-zones/check` | Query `?pincode=` (required 6 digits) | Public / `public` (`300/60s`) | None | `200 OK`: `DeliveryZoneCheckResponse` | Invalid format -> `400`; unserviceable valid pincode -> `200` with `is_serviceable: false`. |
| **R-027** | `GET /api/v1/owner/delivery-zones` | `Authorization: Bearer` | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<DeliveryZoneDto>` | Returns active & inactive zones. |
| **R-028** | `POST /api/v1/owner/delivery-zones` | `Authorization: Bearer` | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateDeliveryZoneRequest>` | `201 Created`: `DeliveryZoneDto` | Validates 6-digit pincode, non-negative paise, ETA > 0. |
| **R-029** | `PATCH /api/v1/owner/delivery-zones/{id}` | Path `id` (`zone_id`), Bearer | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateDeliveryZoneRequest>` | `200 OK`: `DeliveryZoneDto` | Partial update with `FOR UPDATE` + audit log. |
| **R-030** | `DELETE /api/v1/owner/delivery-zones/{id}` | Path `id` (`zone_id`), Bearer | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | None | `204 No Content` | Deletes or deactivates zone; writes audit log. |
| **R-031** | `GET /api/v1/slots` | Query `?type=` (or alias `?fulfillment_type=`, default `DELIVERY`), `?date=` (`YYYY-MM-DD` IST, default today IST) | Public / `public` (`300/60s`) | None | `200 OK`: `AvailableSlotsResponse` | Active slots for target IST date + `server_now` & `timezone: "Asia/Kolkata"`. |
| **R-032** | `GET /api/v1/owner/slots` | Query `?type=`/`?fulfillment_type=`, `?date=` (all optional) | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<ScheduledSlotDto>` | Unfiltered when query params omitted. |
| **R-033** | `POST /api/v1/owner/slots` | `Authorization: Bearer` | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateScheduledSlotRequest>` | `201 Created`: `ScheduledSlotDto` | Parses IST slot window & cutoff; writes audit log. |
| **R-034** | `PATCH /api/v1/owner/slots/{id}` | Path `id` (`slot_id`), Bearer | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateScheduledSlotRequest>` | `200 OK`: `ScheduledSlotDto` | Guards `max_capacity >= reserved_count`. |
| **R-035** | `DELETE /api/v1/owner/slots/{id}` | Path `id` (`slot_id`), Bearer | `AuthPrincipal` + `owner:zones_slots_manage` / `ops` (`240/60s`) | None | `204 No Content` | Deactivates if linked reservations/orders exist; otherwise deletes. |

### 7.5 Catalog, Categories, Modifiers & Product Images (`R-036`..`R-056`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-036** | `GET /api/v1/catalog/categories` | None | Public / `public` (`300/60s`) | None | `200 OK`: `Vec<CategoryDto>` | Active categories sorted by `sort_order`; Redis cached `30s`. |
| **R-037** | `GET /api/v1/catalog/menu` | None | Public / `public` (`300/60s`) | None | `200 OK`: `PublicMenuResponse` | Redis cached `30s`. Phase 8 `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs` gated by `PIZZORA_FEATURE_*` flags (`default=true`; disabled if `"false"` or `"0"`). |
| **R-038** | `GET /api/v1/owner/categories` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<CategoryDto>` | Includes inactive categories. |
| **R-039** | `POST /api/v1/owner/categories` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateCategoryRequest>` | `201 Created`: `CategoryDto` | Invalidates catalog caches; writes audit log. |
| **R-040** | `PATCH /api/v1/owner/categories/{id}` | Path `id` (`category_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateCategoryRequest>` | `200 OK`: `CategoryDto` | Invalidates catalog caches. |
| **R-041** | `DELETE /api/v1/owner/categories/{id}` | Path `id` (`category_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `204 No Content` | Deactivates/deletes category; invalidates catalog caches. |
| **R-042** | `GET /api/v1/owner/products` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<ProductDto>` | Includes inactive products, variants, Phase 8 modifiers, and images. |
| **R-043** | `POST /api/v1/owner/products` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateProductRequest>` | `201 Created`: `ProductDto` | Atomic product + initial variants; invalidates caches. |
| **R-044** | `PATCH /api/v1/owner/products/{id}` | Path `id` (`product_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateProductRequest>` | `200 OK`: `ProductDto` | Invalidates caches. |
| **R-045** | `DELETE /api/v1/owner/products/{id}` | Path `id` (`product_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `204 No Content` | Deactivates/deletes product; invalidates caches. |
| **R-046** | `POST /api/v1/owner/products/{id}/variants` | Path `id` (`product_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateVariantRequest>` | `201 Created`: `ProductVariantDto` | Unique `(product_id, size_code)`. |
| **R-047** | `PATCH /api/v1/owner/variants/{id}` | Path `id` (`variant_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateVariantRequest>` | `200 OK`: `ProductVariantDto` | Invalidates caches. |
| **R-048** | `GET /api/v1/owner/crusts` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<CrustOptionDto>` | Lists all crust options. |
| **R-049** | `POST /api/v1/owner/crusts` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateCrustRequest>` | `201 Created`: `CrustOptionDto` | Invalidates caches. |
| **R-050** | `PATCH /api/v1/owner/crusts/{id}` | Path `id` (`crust_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateCrustRequest>` | `200 OK`: `CrustOptionDto` | Invalidates caches. |
| **R-051** | `GET /api/v1/owner/toppings` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<ToppingDto>` | Lists all toppings. |
| **R-052** | `POST /api/v1/owner/toppings` | `Authorization: Bearer` | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateToppingRequest>` | `201 Created`: `ToppingDto` | Invalidates caches. |
| **R-053** | `PATCH /api/v1/owner/toppings/{id}` | Path `id` (`topping_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateToppingRequest>` | `200 OK`: `ToppingDto` | Invalidates caches. |
| **R-054** | `POST /api/v1/owner/products/{id}/images/presign` | Path `id` (`product_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<PresignProductImageRequest>` | `201 Created`: `PresignProductImageResponse` | Generates S3/R2 presigned PUT URL (`503` if S3 disabled); writes `PENDING` row. |
| **R-055** | `POST /api/v1/owner/products/{id}/images/confirm` | Path `id` (`product_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | `ValidatedJson<ConfirmProductImageRequest>` | `200 OK`: `ProductImageDto` | Validates `body.image_id` UUID (`image_id`), S3 HEAD + magic bytes, sets `ACTIVE`, invalidates cache. |
| **R-056** | `DELETE /api/v1/owner/products/{id}/images/{imgId}` | Path `id` (`product_id`), `imgId` (`image_id`), Bearer | `AuthPrincipal` + `owner:catalog_manage` / `ops` (`240/60s`) | None | `204 No Content` | Marks `DELETED` + best-effort S3 delete + cache invalidation. |

### 7.6 Cart, Coupons, Pricing Quote & Checkout (`R-057`..`R-066`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-057** | `GET /api/v1/cart` | `Authorization: Bearer` | `AuthPrincipal` + `cart:manage` / `api` (`240/60s`) | None | `200 OK`: `CartResponseDto` | Empty active cart structure returned if customer has no cart yet. |
| **R-058** | `PUT /api/v1/cart` | `Authorization: Bearer` | `AuthPrincipal` + `cart:manage` / `api` (`240/60s`) | `ValidatedJson<ReplaceCartRequest>` | `200 OK`: `CartResponseDto` | **`BL-08` parity delta:** Rust adds `ensure_half_and_half_config_matches` + `is_active=TRUE` lookup filter vs Kotlin `CartService` (`M5-02`/`M5-03`). |
| **R-059** | `POST /api/v1/cart/validate` | `Authorization: Bearer` | `AuthPrincipal` + `cart:manage` / `api` (`240/60s`) | `ValidatedJson<ValidateCartRequest>` | `200 OK`: `CartResponseDto` | Stateless validation (does not persist cart). |
| **R-060** | `GET /api/v1/coupons/available` | Query `?subtotal_paise=` (optional non-negative `i64`), Bearer | `AuthPrincipal` + `cart:manage` / `api` (`240/60s`) | None | `200 OK`: `AvailableCouponsResponse` | Negative subtotal -> `400 INVALID_SUBTOTAL`; non-integer -> `400`. |
| **R-061** | `POST /api/v1/pricing/quote` | `Authorization: Bearer` | `AuthPrincipal` + `cart:manage` / `api` (`240/60s`) | `ValidatedJson<PricingQuoteRequest>` | `200 OK`: `PricingQuoteResponse` | Authoritative integer-paise quote (`UD-10` open). |
| **R-062** | `POST /api/v1/checkout` | Header **`Idempotency-Key`** (**required**, `1..=128`), Bearer | `AuthPrincipal` + `checkout:create` / `checkout_payments` (`80/60s`) | `ValidatedJson<CheckoutRequest>` | **`201 Created`** (new) or **`200 OK`** (`idempotent_replay: true`): `CheckoutResponse` | Payload hash mismatch -> `409 IDEMPOTENCY_CONFLICT`; advisory lock `(customer_id, key)`; `B-09` open. |
| **R-063** | `GET /api/v1/owner/coupons` | `Authorization: Bearer` | `AuthPrincipal` + `owner:coupons_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<CouponDto>` | Lists all coupons. |
| **R-064** | `POST /api/v1/owner/coupons` | `Authorization: Bearer` | `AuthPrincipal` + `owner:coupons_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateCouponRequest>` | `201 Created`: `CouponDto` | Normalizes code uppercase; writes audit log. |
| **R-065** | `PATCH /api/v1/owner/coupons/{id}` | Path `id` (`coupon_id`), Bearer | `AuthPrincipal` + `owner:coupons_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateCouponRequest>` | `200 OK`: `CouponDto` | Writes audit log. |
| **R-066** | `DELETE /api/v1/owner/coupons/{id}` | Path `id` (`coupon_id`), Bearer | `AuthPrincipal` + `owner:coupons_manage` / `ops` (`240/60s`) | None | `204 No Content` | Deactivates if referenced by reservations/redemptions; else hard deletes. |

### 7.7 Orders, Reorder & Razorpay Payments (`R-067`..`R-078`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-067** | `GET /api/v1/orders` | Query `?limit=` (default `50`, `1..=100`), Bearer | `AuthPrincipal` + `orders:read_own` / `api` (`240/60s`) | None | `200 OK`: `OrderListResponse` | Scoped to `principal.user_id`. |
| **R-068** | `GET /api/v1/orders/{id}` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `orders:read_own` (`Customer` own order; `KitchenStaff`/`Owner` permitted) / `api` (`240/60s`) | None | `200 OK`: `OrderDetailDto` | Full snapshot, timeline, payments. |
| **R-069** | `POST /api/v1/orders/{id}/reorder` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `orders:read_own` + `PIZZORA_FEATURE_REORDER` / `api` (`240/60s`) | None / empty POST | `200 OK`: `ReorderResponseDto` (**Phase 8 `camelCase`**) | Disabled flag -> `404 FEATURE_DISABLED`. Read-only reconciliation; **`BL-05`** parity gaps open for `M6-04`. |
| **R-070** | `POST /api/v1/orders/{id}/cancel` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `orders:cancel_own` (own order) / `api` (`240/60s`) | `OptionalJson<CancelOrderRequest>` | `200 OK`: `OrderDetailDto` | Empty body valid (`reason: None`); triggers stock/slot release + refund outbox if paid Razorpay. |
| **R-071** | `GET /api/v1/owner/orders` | Query `?status=` (optional `OrderStatus`), `?limit=` (`50`, `1..=100`), Bearer | `AuthPrincipal` + `owner:orders_manage` / `ops` (`240/60s`) | None | `200 OK`: `OrderListResponse` | Cross-customer list; invalid `?status=` -> `400 INVALID_STATUS`. |
| **R-072** | `PATCH /api/v1/owner/orders/{id}/status` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `owner:orders_manage` / `ops` (`240/60s`) | `ValidatedJson<TransitionOrderStatusRequest>` | `200 OK`: `OrderDetailDto` | Validates `OrderStateMachine` transition + `audit_logs` + `outbox_events`. |
| **R-073** | `GET /api/v1/orders/{id}/payment` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `orders:read_own` (own for `Customer`) / `api` (`240/60s`) | None | `200 OK`: `OrderPaymentStatusResponse` | Payment + attempts + refunds summary. |
| **R-074** | `POST /api/v1/orders/{id}/payments/retry` | Path `id` (`order_id`), Optional **`Idempotency-Key`**, Bearer | `AuthPrincipal` + `payments:retry_own` (own order) / `checkout_payments` (`80/60s`) | `OptionalJson<RetryPaymentRequest>` | `200 OK`: `OrderPaymentStatusResponse` | Advisory lock + `PAYMENT_GATEWAY_ORDER_REQUESTED`; `B-09`/`UD-11` open. |
| **R-075** | `POST /api/v1/orders/{id}/payments/fail` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `payments:retry_own` (own order) / `checkout_payments` (`80/60s`) | `OptionalJson<FailPaymentAttemptRequest>` | `200 OK`: `OrderPaymentStatusResponse` | Records failed attempt (`unwrap_or_default()` on empty body). |
| **R-076** | `POST /api/v1/payments/razorpay/verify` | `Authorization: Bearer` | `AuthPrincipal` + `payments:retry_own` + Razorpay HMAC / `checkout_payments` (`80/60s`) | `ValidatedJson<VerifyRazorpayPaymentRequest>` | `200 OK`: `VerifyRazorpayPaymentResponse` | **`BL-07` gap:** `capture.rs` omits `PAYMENT_AMOUNT_MISMATCH` audit row before rejection (`M6-06`). |
| **R-077** | `POST /api/v1/webhooks/razorpay` | Headers: **`X-Razorpay-Signature`** (required HMAC-SHA256), optional `X-Razorpay-Event-Id` | Public + raw-body HMAC-SHA256 / `webhooks` (`120/60s`), `512 KiB` body limit | Raw `Bytes` (JSON parsed *after* HMAC check) | `200 OK`: `MessageResponse` (`"Webhook processed."`) | Replay events -> idempotent `200 OK`; shares **`BL-07`** gap in `capture.rs`. |
| **R-078** | `POST /api/v1/owner/orders/{id}/refund` | Path `id` (`order_id`), Optional **`Idempotency-Key`**, Bearer | `AuthPrincipal` + `owner:refund_execute` / `ops` (`240/60s`) | `ValidatedJson<OwnerRefundRequest>` | **`202 Accepted`**: `RefundDto` | Sets `REFUND_PENDING` + enqueues `EVENT_REFUND_REQUESTED`; `UD-11` durable client key open. |

### 7.8 Notifications & Preferences (`R-079`..`R-083`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-079** | `GET /api/v1/notifications` | Query `?unread=` (`false`), `?limit=` (`50`, `1..=100`), Bearer | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `NotificationInboxResponse` | Auto-transitions fetched `PENDING` rows to `SYNCED`; `notifications:read_own` unguarded in both Ktor & Rust. |
| **R-080** | `POST /api/v1/notifications/{id}/read` | Path `id` (`notification_id`), Bearer | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `MarkNotificationReadResponse` | Ownership scoped (`WHERE id=$1 AND user_id=$2`). |
| **R-081** | `POST /api/v1/notifications/read-all` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `MarkAllNotificationsReadResponse` | Marks all user unread notifications read. |
| **R-082** | `GET /api/v1/notifications/preferences` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | None | `200 OK`: `NotificationPreferencesDto` | Upserts/creates default preference row if absent. |
| **R-083** | `PUT /api/v1/notifications/preferences` | `Authorization: Bearer` | `AuthPrincipal` (own `user_id`) / `api` (`240/60s`) | `ValidatedJson<UpdateNotificationPreferencesRequest>` | `200 OK`: `NotificationPreferencesDto` | Persists channel/event opt-in toggles. |

### 7.9 Realtime Replay & WebSocket (`R-084`..`R-085`)

| ID | Method & Path | Query / Path / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body / Frames | Contract Notes |
|---|---|---|---|---|---|---|
| **R-084** | `GET /api/v1/events/replay` | Query `?since_seq=` (default `0`, `max(0)`), `?limit=` (default `100`, `1..=200`), Bearer | `AuthPrincipal` + room-authorized filter / `api` (`240/60s`) | None | `200 OK`: `EventsReplayResponse` | Excludes internal worker commands; scans up to 1,000 rows/call; sets `has_more` + `server_high_water_seq`. |
| **R-085** | `GET/WS /ws/v1/events` | Query `?ticket=` (30s single-use), `?since_seq=` (optional `i64 >= 0`); Headers `Upgrade: websocket` (or `Authorization: Bearer` fallback) | `?ticket=` or Bearer JWT + `is_session_active` / Exempt from route-group HTTP rate limiter | Bidirectional WS frames (`<= 64 KiB`) | **`101 Switching Protocols`** (`WsEventsFrame` text JSON) or **`426 Upgrade Required`** plain text on non-WS GET | Auth failure pre-upgrade returns `401` JSON `ApiErrorEnvelope` (`INVALID_WS_TICKET` / `UNAUTHORIZED` / `SESSION_REVOKED`). Full protocol in §8. |

### 7.10 Kitchen Display System (`KDS`) (`R-086`..`R-092`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-086** | `GET /api/v1/kds/tickets` | Query `?include_completed=` (`false`), `?status=` (optional `OrderStatus`), `?limit=` (`100`, `1..=200`), Bearer | `AuthPrincipal` + `kds:read` / `ops` (`240/60s`) | None | `200 OK`: `KdsTicketsResponse` | Completed orders filtered to trailing 2h unless explicit `?status=COMPLETED`. |
| **R-087** | `POST /api/v1/kds/orders/{id}/ack` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:update_status` / `ops` (`240/60s`) | `OptionalJson<KdsActionRequest>` | `200 OK`: `KdsTicketActionResponse` | `PLACED` -> `ACCEPTED`; audits `KITCHEN_ACKNOWLEDGED`. |
| **R-088** | `POST /api/v1/kds/orders/{id}/start-prep` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:update_status` / `ops` (`240/60s`) | `OptionalJson<KdsActionRequest>` | `200 OK`: `KdsTicketActionResponse` | -> `PREPARING`; emits causal outbox event. |
| **R-089** | `POST /api/v1/kds/orders/{id}/ready` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:update_status` / `ops` (`240/60s`) | `OptionalJson<KdsActionRequest>` | `200 OK`: `KdsTicketActionResponse` | -> `READY`; emits causal outbox event. |
| **R-090** | `POST /api/v1/kds/orders/{id}/dispatch` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:update_status` / `ops` (`240/60s`) | `OptionalJson<KdsActionRequest>` | `200 OK`: `KdsTicketActionResponse` | -> `OUT_FOR_DELIVERY` (delivery orders). |
| **R-091** | `POST /api/v1/kds/orders/{id}/complete` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:update_status` / `ops` (`240/60s`) | `OptionalJson<KdsActionRequest>` | `200 OK`: `KdsTicketActionResponse` | -> `COMPLETED`; settles `COD_PENDING` -> `COD_COLLECTED`. |
| **R-092** | `PATCH /api/v1/kds/orders/{id}/priority` | Path `id` (`order_id`), Bearer | `AuthPrincipal` + `kds:prioritize` / `ops` (`240/60s`) | `ValidatedJson<UpdateOrderPriorityRequest>` | `200 OK`: `KdsTicketActionResponse` | Toggles `orders.is_priority`; writes outbox/audit. |

### 7.11 Owner Dashboard, Inventory, Recipes, Reports & Audit Logs (`R-093`..`R-103`)

| ID | Method & Path | Query / Path (`parse_uuid_param` field) / Headers | Auth / RBAC / Rate Group | Req Body | Success Status & Resp Body | Contract Notes |
|---|---|---|---|---|---|---|
| **R-093** | `GET /api/v1/owner/dashboard` | `Authorization: Bearer` | `AuthPrincipal` + `owner:dashboard` / `ops` (`240/60s`) | None | `200 OK`: `OwnerDashboardResponse` | Aggregates IST today KPIs, recent orders, low stock, settings. |
| **R-094** | `GET /api/v1/owner/inventory` | `Authorization: Bearer` | `AuthPrincipal` + `owner:inventory_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<InventoryItemDto>` | Live `on_hand`, `reserved`, `available`, `is_low_stock`. |
| **R-095** | `POST /api/v1/owner/inventory` | `Authorization: Bearer` | `AuthPrincipal` + `owner:inventory_manage` / `ops` (`240/60s`) | `ValidatedJson<CreateIngredientRequest>` | `201 Created`: `InventoryItemDto` | Inserts ingredient + initial ledger entry + audit log. |
| **R-096** | `PATCH /api/v1/owner/inventory/{id}` | Path `id` (`ingredient_id`), Bearer | `AuthPrincipal` + `owner:inventory_manage` / `ops` (`240/60s`) | `ValidatedJson<UpdateIngredientRequest>` | `200 OK`: `InventoryItemDto` | Updates name/thresholds/unit/active status. |
| **R-097** | `POST /api/v1/owner/inventory/adjust` | `Authorization: Bearer` | `AuthPrincipal` + `owner:inventory_manage` / `ops` (`240/60s`) | `ValidatedJson<AdjustInventoryRequest>` | `200 OK`: `InventoryItemDto` | Idempotent via `operation_id`. **`BL-06` gap:** `reason` lacks `#[serde(default)]` defaulting omitted reason to `MANUAL_ADJUST`. |
| **R-098** | `GET /api/v1/owner/inventory/ledger` | Query `?ingredient_id=` (optional UUID -> `ingredient_id`), `?limit=` (`50`, `1..=200`), Bearer | `AuthPrincipal` + `owner:inventory_manage` / `ops` (`240/60s`) | None | `200 OK`: `Vec<InventoryLedgerEntryDto>` | Immutable append-only movements descending. |
| **R-099** | `GET /api/v1/owner/recipes` | `Authorization: Bearer` | `AuthPrincipal` + `owner:recipes_manage` / `ops` (`240/60s`) | None | `200 OK`: `RecipesOverviewResponse` | All variant/crust/topping recipe bindings. |
| **R-100** | `PUT /api/v1/owner/recipes` | `Authorization: Bearer` | `AuthPrincipal` + `owner:recipes_manage` / `ops` (`240/60s`) | `ValidatedJson<PutRecipeRequest>` | `200 OK`: `RecipeBindingDto` | Atomically replaces recipe ingredient list + audits `RECIPE_UPDATED`. |
| **R-101** | `GET /api/v1/owner/reports/sales` | Query `?start_date=&end_date=` (`YYYY-MM-DD` IST, default 7d, max 366d), Bearer | `AuthPrincipal` + `owner:reports_read` / `ops` (`240/60s`) | None | `200 OK`: `SalesReportResponse` | Minor `CouponRoiDto` 3 extra fields vs Kotlin (`ignoreUnknownKeys=true` safe; `M1-03`). |
| **R-102** | `GET /api/v1/owner/reports/operations` | Query `?start_date=&end_date=` (`YYYY-MM-DD` IST, default 7d, max 366d), Bearer | `AuthPrincipal` + `owner:reports_read` / `ops` (`240/60s`) | None | `200 OK`: `OperationsReportResponse` | IST window SLA + stock movement metrics. |
| **R-103** | `GET /api/v1/owner/audit-logs` | Query `?entity_type=&action=&entity_id=&cursor=&limit=` (`50`, `1..=100`), Bearer | `AuthPrincipal` + `owner:audit_read` / `ops` (`240/60s`) | None | `200 OK`: `AuditLogsResponse` | Keyset `URL_SAFE_NO_PAD` cursor `<rfc3339>|<uuid>`; invalid cursor -> `400 INVALID_CURSOR`. |

### 7.12 Worker Internal Endpoints (`pizzora-workers/src/http.rs`, Port `8081`)

| Method & Path | Port | Auth | Success / Error Status | Response Shape | Notes |
|---|---:|---|---|---|---|
| `GET /health/worker` | `WORKER_HEALTH_PORT` (`8081`) | Internal network | `200 OK` (`HEALTHY`) or `503 Service Unavailable` (`UNHEALTHY`) | `WorkerHealthResponse` (`status`, `dependencies` per worker loop + `postgres`, `service: "pizzora-worker"`) | Subject to **`OD-ARCH-01`** (standalone worker vs merged service). |
| `GET /metrics` | `WORKER_HEALTH_PORT` (`8081`) | Internal network | `200 OK` (`text/plain; version=0.0.4; charset=utf-8`) | Prometheus worker exposition | Exposes sequencer/dispatcher/expiry/reconciler metrics. |

---

## 8. WebSocket & Realtime Replay Protocol (`R-084`, `R-085`, `realtime.rs`)

### 8.1 Client Connection & Resumption Sequence (`WebSocketEventClient.kt` Parity)

1. Client obtains a short-lived single-use ticket via `POST /api/v1/auth/ws-ticket` (`R-013`, 30s TTL; or falls back to `Authorization: Bearer <jwt>`).
2. Client connects to `GET /ws/v1/events?ticket=<ticket>&since_seq=<last_high_water_seq>` with standard WebSocket Upgrade headers.
3. On upgrade failure for an authenticated request without upgrade headers -> server returns `426 Upgrade Required` (`"WebSocket upgrade headers are required."`).
4. **Initial Frame Exchange (`routes/realtime.rs:84-140`):**
   - If `?since_seq=` is present and `>= 0`: server replays up to **10 pages × 100 events** (stopping earlier if `!has_more`). Page `0` carries `resumed_from_seq: Some(since_seq)`; if zero missed events matched, a single `HEARTBEAT` frame is emitted with `resumed_from_seq: Some(since_seq)`.
   - If `?since_seq=` is absent or `< 0`: server sends one initial `HEARTBEAT` frame with `server_high_water_seq` from `event_stream_cursor.last_seq` and `resumed_from_seq: None`.
   - Note: Clients requiring >1,000 events across long disconnects paginate `GET /api/v1/events/replay?since_seq=&limit=200` (`R-084`) before/during reconnect.

### 8.2 Wire Frame Schema & Keepalive (`WsEventsFrame`)

- **Text JSON Frame Fields (`snake_case`):**
  - `type`: `"EVENTS"` | `"HEARTBEAT"` (`frame_type` serialized as `"type"`).
  - `events`: `Vec<RealtimeEventDto>` (`event_id`, `stream_seq`, `event_type`, `aggregate_type`, `aggregate_id`, `aggregate_version`, `payload`, `sequenced_at`, `created_at`).
  - `server_high_water_seq`: `i64`.
  - `server_now`: UTC ISO-8601 string.
  - `resumed_from_seq`: `Option<i64>` (present on initial reconnect replay frame).
- **Periodic Server Heartbeat:** Emitted every **`20 seconds`** (`state.ws_heartbeat_interval` in `state.rs:202`) as a `HEARTBEAT` frame when no other error closes the socket.
- **Control Frames & Frame Size Guard:** Inbound RFC 6455 `Ping(payload)` receives `Pong(payload)`. Any inbound `Text` or `Binary` frame exceeding `max_ws_frame_bytes` (`65,536` bytes) triggers immediate WebSocket `Close` and session unregistration (`routes/realtime.rs:183-199, 206`).

### 8.3 Room & Role Isolation Matrix (`services/realtime.rs:25-108`)

- **Internal Outbox Exclusion:** `PAYMENT_GATEWAY_ORDER_REQUESTED`, `REFUND_REQUESTED`, and `EMAIL_DELIVERY_REQUESTED` are internal worker commands and are **never** emitted to WebSocket or `/events/replay` clients.
- **Wire Event Type Mapping (`outbox_events.event_type` -> WS `event_type`):**
  - `PAYMENT_GATEWAY_READY` -> `payment.gateway_ready`
  - `ORDER_PLACED` -> `order.created`
  - `ORDER_STATUS_CHANGED` / `ORDER_CANCELLED` / `ORDER_EXPIRED` -> `order.status_changed`
  - `ORDER_PRIORITY_CHANGED` -> `order.priority_changed`
  - `KITCHEN_ACKNOWLEDGED` -> `kitchen.acknowledged`
  - `INVENTORY_LOW_STOCK` -> `inventory.low_stock`
  - `OWNER_DASHBOARD_UPDATED` -> `owner.dashboard_updated`
  - `NOTIFICATION_CREATED` -> `notification.created`
- **Caller Authorized Rooms (`authorized_rooms`):**
  - `CUSTOMER`: `{ "user:<principal.user_id>" }` (strictly own order & user notifications).
  - `KITCHEN_STAFF`: `{ "user:<principal.user_id>", "kds:kitchen" }`.
  - `OWNER`: `{ "user:<principal.user_id>", "kds:kitchen", "owner:dashboard" }`.
- **De-duplication & Monotonic Delivery:** `RealtimeHub::fan_out_local` reads Redis Pub/Sub channel **`pizzora:realtime:events`** and suppresses duplicate or out-of-order frames (`wire_event.stream_seq <= session.last_sent_seq`).

---

## 9. OpenAPI Spec Drift & Open Contract Follow-Ups

1. **`GET /api/v1/openapi.json` (`R-003`, `openapi.rs`):** Currently registers **`66` of `82`** Axum `.route(...)` paths (**`16` missing paths:** `/api/v1/me/addresses/{id}`, `/api/v1/owner/staff/{userId}`, `/api/v1/orders/{id}/reorder`, `/api/v1/owner/categories/{id}`, `/api/v1/owner/products/{id}`, `/api/v1/owner/products/{id}/variants`, `/api/v1/owner/products/{id}/images/{imgId}`, `/api/v1/owner/variants/{id}`, `/api/v1/owner/crusts`, `/api/v1/owner/crusts/{id}`, `/api/v1/owner/toppings`, `/api/v1/owner/toppings/{id}`, `/api/v1/owner/coupons/{id}`, `/api/v1/owner/delivery-zones/{id}`, `/api/v1/owner/slots/{id}`, `/api/v1/owner/inventory/{id}`), and omits request/response/query schema definitions. Expanding `openapi.rs` to cover all `103` locked endpoints without drift belongs in `M8-12` after `M1-03`/`M1-04` closure.
2. **Queued Contract & Parity Items Handed to Subsequent `M1` Tasks:**
   - **`M1-03` (DTOs):** Reconcile `HealthReadinessResponse.service` (`"pizzora-api"` vs `"pizzora-backend"`), `CouponRoiDto` 3 extra fields on `R-101`, `AdjustInventoryRequest.reason` default (`BL-06` on `R-097`), `BL-05` reorder semantics (`R-069`), `audit.rs` RFC 3339 precision, and complete JSON schemas.
   - **`M1-04` (Errors):** Reconcile `ApiError` error codes and status mappings (`capture.rs` `PAYMENT_AMOUNT_MISMATCH` missing audit insert `BL-07`; `PUT /cart` `BL-08` code alignment).
   - **`M1-06` (Auth/RBAC):** Lock `profile:manage` (`R-014`..`R-019`) / `notifications:read_own` (`R-079`..`R-083`) behavior, `BL-14` (`aud`, role-change revocation, trusted-proxy IP check, `logout-all-devices`, login lockout, auth audit logs), and `BL-11` (`/metrics` & CORS allowlist).
   - **`M1-09` (Owner Decisions):** Escalate `OD-15` (sync SMTP vs encrypted outbox for `R-005`/`R-007`/`R-010`), `OD-ARCH-01` (2-service vs merged worker `:8081`), `UD-01`..`UD-04` (Phase 8 builder freeze), and `B-09`/`UD-10`/`UD-11` (`R-061`, `R-062`, `R-074`, `R-078`).
