# M6-OPS-T01 — Global API Contract / OpenAPI Implementation Preparation

**Task ID:** [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md)
**Assignment scope:** documentation-only preparation; **no implementation execution**
**Date:** 2026-12-16
**Preparation status:** PREPARATION HANDOFF — implementation, status edits, and acceptance remain separately owned
**Branch:** `rust-m4-auth`
**HEAD at task start:** `5329bec7fa9baab42f89039465286118cd9e3edb`

This report prepares, but does not perform, the implementation in [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md). It makes no production-readiness claim and does not edit [AGENTS.md](../../AGENTS.md), roadmap status, tests, source, CI, client, or Android files.

## 1. Task-start baseline

### 1.1 Authorization and repository state

- The assigned task is [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md) §11: detailed requirements/specification and implementation preparation only.
- [M6-OPS](../roadmap/milestones/M6-OPS.md) is approved with amendments, but implementation of T01 requires a separate scoped assignment with independent review.
- The only write performed by this assignment is this report.

Read-only Git state at task start:

```bash
git status --short --branch
git rev-parse HEAD
git log -1 --format='%H %s'
git worktree list --porcelain
```

Observed:

- Branch: `rust-m4-auth`, ahead of its upstream by 7.
- HEAD: `5329bec7fa9baab42f89039465286118cd9e3edb`.
- HEAD subject: `docs(roadmap): register approved M6-OPS milestone`.
- Before this report existed, the only untracked path was `app/schemas/com.example.core.database.PizzoraDatabase/4.json`; it was preserved untouched.
- The active worktree is `/workspace/pizzabi` at the recorded branch/HEAD. Other existing worktrees, including one prunable entry, were observed only and were not modified, deleted, or inspected further.

### 1.2 Explicit inventory methods

The inventory was derived from current source only; historical totals were not reused as current evidence.

1. **Actual `.route()` call sites and methods**
   - Located every literal `.route(` token in `rust/crates/pizzora-api/src/router.rs`.
   - For each call, parsed the first string argument and then used balanced-parenthesis scanning to find the complete call. This avoids stopping on multiline route registrations.
   - Parsed explicit Axum routing helpers only: `get`, `post`, `put`, `patch`, and `delete`, either at the start of the method-router expression or after a method-chain dot.
   - Did **not** count Axum's implicit handling of `HEAD` for `GET`, generated `OPTIONS` handling, CORS behavior, fallbacks, middleware, or route-group strings.
2. **Handler functions**
   - Counted `pub async fn` definitions in every file under `rust/crates/pizzora-api/src/routes/`.
   - Cross-checked every routing-helper handler reference against that set.
   - The private realtime loop function is excluded by this explicit handler definition.
3. **Strict OpenAPI path keys**
   - Parsed the complete `"paths"` object from the base `json!` literal as JSON.
   - Separately parsed the 13 documentation-only path tuples inserted later in `openapi.rs`.
   - Counted only path keys of that contract object, not slash-prefixed text in descriptions, tags, comments, or the server value `"/"`.
4. **Method/path parity**
   - Compared each explicit registered method to the exact contract path and lowercased method key.
   - Treated a path as missing when no strict contract path key exists. No method was found on an otherwise-present path with a missing sibling method.

### 1.3 Inventory result

| Measure | Current count |
|---|---:|
| `.route()` call sites | **82** |
| Unique registered paths | **82** |
| Explicit registered method operations | **103** |
| `pub async fn` route handlers in `src/routes/` | **103** |
| Handler references from router | **103** |
| Undefined router handler references | **0** |
| Defined but unrouted handlers | **0** |
| Duplicate handler references | **0** |
| Strict OpenAPI path keys | **79** |
| Strict OpenAPI operations | **99** |

Explicit registered method distribution:

| Method | Router | OpenAPI | Missing operations |
|---|---:|---:|---:|
| GET | 38 | 38 | 0 |
| POST | 40 | 39 | 1 |
| PATCH | 14 | 12 | 2 |
| PUT | 4 | 4 | 0 |
| DELETE | 7 | 6 | 1 |
| **Total** | **103** | **99** | **4** |

The loose count of slash-prefixed quoted strings in `openapi.rs` is **80**. It includes the server value `"/"` and is therefore not the strict path-key count.

### 1.4 Drift from historical 82/103/79

The historical observation was 82 `.route()` registrations, 103 route handlers, and 79 strict OpenAPI path-like entries.

- **82 / 82:** no drift.
- **103 / 103:** no drift.
- **79 / 79:** no drift.
- Current method-level analysis adds precision: the 82 registered call sites contain **103** explicit method operations, while the 79 contract paths contain **99** operations.

## 2. Method/path coverage matrix

Coverage status below is method/path coverage only. `PRESENT—sparse` means the OpenAPI operation currently has only summary/tag metadata. `PRESENT—partial` means it has some additional contract metadata but is still not complete under M6-OPS-T01. `MISSING` means no strict contract path key exists.

Implemented auth/permission facts are included as preparation input; they are current source observations, not a claim that the contract is already marked.

| ID | Registered path | Registered method(s) | OpenAPI coverage | Implemented auth/permission |
|---:|---|---|---|---|
| R01 | `/api/v1/health/live` | GET | PRESENT—sparse | Public |
| R02 | `/api/v1/health/ready` | GET | PRESENT—sparse | Public |
| R03 | `/api/v1/openapi.json` | GET | PRESENT—sparse | Public |
| R04 | `/metrics` | GET | PRESENT—sparse | Public handler; exposure policy remains M6-OPS-T03-gated |
| R05 | `/api/v1/auth/register` | POST | PRESENT—sparse | Public |
| R06 | `/api/v1/auth/verify-email` | POST | PRESENT—sparse | Public |
| R07 | `/api/v1/auth/resend-verification` | POST | PRESENT—sparse | Public |
| R08 | `/api/v1/auth/login` | POST | PRESENT—sparse | Public |
| R09 | `/api/v1/auth/refresh` | POST | PRESENT—sparse | Public refresh-token credential |
| R10 | `/api/v1/auth/forgot-password` | POST | PRESENT—sparse | Public |
| R11 | `/api/v1/auth/reset-password` | POST | PRESENT—sparse | Public |
| R12 | `/api/v1/auth/logout` | POST | PRESENT—sparse | Bearer |
| R13 | `/api/v1/auth/ws-ticket` | POST | PRESENT—sparse | Bearer |
| R14 | `/api/v1/me` | GET, PATCH | PRESENT—sparse | Bearer |
| R15 | `/api/v1/me/addresses` | GET, POST | PRESENT—sparse | Bearer |
| R16 | `/api/v1/me/addresses/{id}` | PATCH, DELETE | **MISSING** | Bearer; owner-scoped address |
| R17 | `/api/v1/owner/staff` | GET, POST | PRESENT—sparse | Bearer + `owner:staff_manage` |
| R18 | `/api/v1/owner/staff/{userId}` | PATCH | **MISSING** | Bearer + `owner:staff_manage` |
| R19 | `/api/v1/config/public` | GET | PRESENT—sparse | Public |
| R20 | `/api/v1/delivery-zones/check` | GET | PRESENT—sparse | Public |
| R21 | `/api/v1/slots` | GET | PRESENT—sparse | Public |
| R22 | `/api/v1/catalog/categories` | GET | PRESENT—sparse | Public |
| R23 | `/api/v1/catalog/menu` | GET | PRESENT—sparse | Public |
| R24 | `/api/v1/cart` | GET, PUT | PRESENT—partial | Bearer + `cart:manage` |
| R25 | `/api/v1/cart/validate` | POST | PRESENT—sparse | Bearer + `cart:manage` |
| R26 | `/api/v1/coupons/available` | GET | PRESENT—sparse | Bearer + `cart:manage` |
| R27 | `/api/v1/pricing/quote` | POST | PRESENT—partial | Bearer + `cart:manage` |
| R28 | `/api/v1/checkout` | POST | PRESENT—partial | Bearer + `checkout:create` |
| R29 | `/api/v1/orders` | GET | PRESENT—sparse | Bearer + `orders:read_own` |
| R30 | `/api/v1/orders/{id}` | GET | PRESENT—sparse | Bearer + `orders:read_own`; service ownership/role check |
| R31 | `/api/v1/orders/{id}/cancel` | POST | PRESENT—sparse | Bearer + `orders:cancel_own` |
| R32 | `/api/v1/orders/{id}/payment` | GET | PRESENT—sparse | Bearer + `orders:read_own` |
| R33 | `/api/v1/orders/{id}/payments/retry` | POST | PRESENT—sparse | Bearer + `payments:retry_own` |
| R34 | `/api/v1/orders/{id}/payments/fail` | POST | PRESENT—sparse | Bearer + `payments:retry_own` |
| R35 | `/api/v1/orders/{id}/reorder` | POST | **MISSING** | Bearer + `orders:read_own`; service ownership/role check |
| R36 | `/api/v1/payments/razorpay/verify` | POST | PRESENT—sparse | Bearer + `payments:retry_own` |
| R37 | `/api/v1/webhooks/razorpay` | POST | PRESENT—sparse | Public; Razorpay signature/event-ID verification |
| R38 | `/api/v1/notifications` | GET | PRESENT—sparse | Bearer; user-scoped |
| R39 | `/api/v1/notifications/{id}/read` | POST | PRESENT—sparse | Bearer; user-scoped |
| R40 | `/api/v1/notifications/read-all` | POST | PRESENT—sparse | Bearer; user-scoped |
| R41 | `/api/v1/notifications/preferences` | GET, PUT | PRESENT—sparse | Bearer; user-scoped |
| R42 | `/api/v1/events/replay` | GET | PRESENT—sparse | Bearer; realtime service room/ownership authorization |
| R43 | `/ws/v1/events` | GET | PRESENT—sparse | Single-use WS ticket or Bearer; realtime service room/ownership authorization |
| R44 | `/api/v1/kds/tickets` | GET | PRESENT—sparse | Bearer + `kds:read` |
| R45 | `/api/v1/kds/orders/{id}/ack` | POST | PRESENT—sparse | Bearer + `kds:update_status` |
| R46 | `/api/v1/kds/orders/{id}/start-prep` | POST | PRESENT—sparse | Bearer + `kds:update_status` |
| R47 | `/api/v1/kds/orders/{id}/ready` | POST | PRESENT—sparse | Bearer + `kds:update_status` |
| R48 | `/api/v1/kds/orders/{id}/dispatch` | POST | PRESENT—sparse | Bearer + `kds:update_status` |
| R49 | `/api/v1/kds/orders/{id}/complete` | POST | PRESENT—sparse | Bearer + `kds:update_status` |
| R50 | `/api/v1/kds/orders/{id}/priority` | PATCH | PRESENT—sparse | Bearer + `kds:prioritize` |
| R51 | `/api/v1/owner/dashboard` | GET | PRESENT—sparse | Bearer + `owner:dashboard` |
| R52 | `/api/v1/owner/settings` | GET, PUT | PRESENT—sparse | Bearer + `owner:settings_manage` |
| R53 | `/api/v1/owner/orders` | GET | PRESENT—sparse | Bearer + `owner:orders_manage` |
| R54 | `/api/v1/owner/orders/{id}/status` | PATCH | PRESENT—sparse | Bearer + `owner:orders_manage` |
| R55 | `/api/v1/owner/orders/{id}/refund` | POST | PRESENT—sparse | Bearer + `owner:refund_execute` |
| R56 | `/api/v1/owner/categories` | GET, POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R57 | `/api/v1/owner/categories/{id}` | PATCH, DELETE | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R58 | `/api/v1/owner/products` | GET, POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R59 | `/api/v1/owner/products/{id}` | PATCH, DELETE | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R60 | `/api/v1/owner/products/{id}/variants` | POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R61 | `/api/v1/owner/products/{id}/images/presign` | POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R62 | `/api/v1/owner/products/{id}/images/confirm` | POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R63 | `/api/v1/owner/products/{id}/images/{imgId}` | DELETE | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R64 | `/api/v1/owner/variants/{id}` | PATCH | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R65 | `/api/v1/owner/crusts` | GET, POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R66 | `/api/v1/owner/crusts/{id}` | PATCH | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R67 | `/api/v1/owner/toppings` | GET, POST | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R68 | `/api/v1/owner/toppings/{id}` | PATCH | PRESENT—sparse | Bearer + `owner:catalog_manage` |
| R69 | `/api/v1/owner/coupons` | GET, POST | PRESENT—sparse | Bearer + `owner:coupons_manage` |
| R70 | `/api/v1/owner/coupons/{id}` | PATCH, DELETE | PRESENT—sparse | Bearer + `owner:coupons_manage` |
| R71 | `/api/v1/owner/delivery-zones` | GET, POST | PRESENT—sparse | Bearer + `owner:zones_slots_manage` |
| R72 | `/api/v1/owner/delivery-zones/{id}` | PATCH, DELETE | PRESENT—sparse | Bearer + `owner:zones_slots_manage` |
| R73 | `/api/v1/owner/slots` | GET, POST | PRESENT—sparse | Bearer + `owner:zones_slots_manage` |
| R74 | `/api/v1/owner/slots/{id}` | PATCH, DELETE | PRESENT—sparse | Bearer + `owner:zones_slots_manage` |
| R75 | `/api/v1/owner/inventory` | GET, POST | PRESENT—sparse | Bearer + `owner:inventory_manage` |
| R76 | `/api/v1/owner/inventory/{id}` | PATCH | PRESENT—sparse | Bearer + `owner:inventory_manage` |
| R77 | `/api/v1/owner/inventory/adjust` | POST | PRESENT—sparse | Bearer + `owner:inventory_manage` |
| R78 | `/api/v1/owner/inventory/ledger` | GET | PRESENT—sparse | Bearer + `owner:inventory_manage` |
| R79 | `/api/v1/owner/recipes` | GET, PUT | PRESENT—sparse | Bearer + `owner:recipes_manage` |
| R80 | `/api/v1/owner/reports/sales` | GET | PRESENT—sparse | Bearer + `owner:reports_read` |
| R81 | `/api/v1/owner/reports/operations` | GET | PRESENT—sparse | Bearer + `owner:reports_read` |
| R82 | `/api/v1/owner/audit-logs` | GET | PRESENT—sparse | Bearer + `owner:audit_read` |

Coverage summary:

- 79 paths are method/path **PRESENT**.
- 3 paths are method/path **MISSING**.
- No contract-only path exists.
- No present path has a missing sibling registered method.
- Method/path delta: 103 registered operations versus 99 documented operations.

## 3. Detailed gap classification

### 3.1 Current OpenAPI detail baseline

The 79 present contract paths contain 99 operations. Every operation has a summary and tag. Beyond that:

| Contract element | Current operation count |
|---|---:|
| Operations with descriptions | 4 |
| Operations with response objects | 4 |
| Operations with parameters | 2 |
| Documented parameters | 2 |
| Operations with `requestBody` | 0 |
| Operations with auth/security marking | 0 |

Only these four operations have any description, response, or parameter detail: R24 `/api/v1/cart` GET and PUT, R27 `/api/v1/pricing/quote` POST, and R28 `/api/v1/checkout` POST. Even those are only partial: they do not yet provide the full request/success/error schema set and auth marking required by M6-OPS-T01.

Therefore, for full-contract purposes all 82 routes are incomplete. The three wholly absent paths are the only method/path gaps; the route-ID groups below cover every present-but-incomplete path.

### 3.2 Missing path gap classification

| Missing path/method | Schemas | Success/error responses and nested envelope | Auth/permission | Parameters / request body |
|---|---|---|---|---|
| R16 `/api/v1/me/addresses/{id}` PATCH + DELETE | PATCH request: `UpsertAddressRequest`; PATCH response: `AddressDto`; DELETE response: none | PATCH 200 `AddressDto`; DELETE 204 no content. Shared auth errors 401 `UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`; 400 `INVALID_UUID`; PATCH validation 400 `INVALID_ADDRESS` / `INVALID_PINCODE`; ownership miss 404 `ADDRESS_NOT_FOUND`; malformed JSON/content type 400 `MALFORMED_REQUEST` / `UNSUPPORTED_MEDIA_TYPE`; 413 and 429 as applicable middleware | Bearer; no RBAC permission; address update/delete is scoped by authenticated user and address ownership | `id` path UUID; PATCH JSON body; DELETE no body |
| R35 `/api/v1/orders/{id}/reorder` POST | Success: `ReorderResponseDto`, including item, unavailable-item, reason enum, and warning structures; no request body | 200 `ReorderResponseDto`; 400 `INVALID_UUID`; 404 `ORDER_NOT_FOUND` or `FEATURE_DISABLED`; 403 `FORBIDDEN` on cross-customer read; shared 401 auth errors; middleware 429/413 as applicable; internal 500 boundary | Bearer + `orders:read_own`; service enforces customer ownership and permits authorized non-customer role behavior | `id` path UUID; no request body |
| R18 `/api/v1/owner/staff/{userId}` PATCH | Request: `UpdateStaffRequest`; response: `StaffMemberDto` | 200 `StaffMemberDto`; 400 `INVALID_UUID`, `INVALID_STAFF_ROLE`, or malformed JSON/content type; 401 `UNAUTHORIZED`, `INVALID_TOKEN`, `SESSION_REVOKED`; permission failure as implemented RBAC error; 404 `STAFF_NOT_FOUND`; 409 `LAST_OWNER_PROTECTED`; middleware 413/429 and internal 500 as applicable | Bearer + `owner:staff_manage`; last-active-owner protection remains behavioral documentation only | `userId` path UUID; JSON body |

### 3.3 Present-route detail-gap register

The route IDs below are exhaustive for the 79 method/path-present routes. A route can belong to one domain group but share the same cross-cutting gaps.

| Route-ID group | Core schemas to document | Success/status and envelope work | Auth/permission marking | Parameters/request-body work |
|---|---|---|---|---|
| R01–R04 operational | `HealthReadinessResponse`; OpenAPI document value; Prometheus text response | R01 200; R02 200 or 503 with `HEALTHY`, `DEGRADED`, or `UNHEALTHY`; R03 200; R04 200 text/plain Prometheus exposition. Define common 429/500 behavior where implemented | Public; keep R04 aligned with the separately gated M6-OPS-T03 exposure policy and do not make that policy here | No JSON request bodies |
| R05–R13 auth | Request/response DTOs for register, verify/resend, login, refresh, forgot/reset, logout, and WS ticket minting | 201 register; 202 resend/forgot; 200 other successes. Enumerate service/auth validation, unauthorized, conflict, rate-limit, and internal errors with nested `ApiErrorEnvelope` | Public through refresh/reset; R12–R13 Bearer | All applicable JSON bodies and security schemes |
| R14–R18 users/staff | `UserProfileDto`, address DTOs, `StaffMemberDto`, profile/address/staff request DTOs | 200/201/204 successes; profile/address/staff validation, not-found, conflict, and auth errors | R14–R16 Bearer without explicit RBAC permission; R17–R18 Bearer + `owner:staff_manage` | Path UUIDs and JSON bodies, including the two missing routes |
| R19–R23 public storefront | `PublicConfigResponse`, zone check response, `AvailableSlotsResponse`, public category/menu responses | 200 successes and service validation/not-found errors; no bearer requirement | Public | Query parameters for pincode, slot type/fulfillment type, and date where implemented |
| R24–R28 cart/coupon/pricing/checkout | Existing UD-11 `CartMutationDto`, cart/version conflict, UD-10 quote identity/stale quote schemas, full cart/pricing/checkout DTOs, coupon availability DTOs | Complete R24 GET/PUT, R27 quote, and R28 checkout detail; add full R25/R26 operations. Document idempotent-replay 200 versus checkout-created 201 and all service/domain errors | Bearer with exact `cart:manage` or `checkout:create` permissions | Headers and parameters: `If-Match`, `X-Quote-Token`, `Idempotency-Key` where implemented; full JSON bodies |
| R29–R37 customer orders/payments/webhooks | `OrderListResponse`, `OrderDetailDto`, payment/refund/reorder DTOs, webhook message response | 200/201/202/204 as implemented; ownership, feature-disabled, payment-state, idempotency, webhook-signature, validation, and not-found errors | Bearer + exact `orders:*`, `payments:retry_own`, or checkout permissions; R37 is public signed webhook | Query, path, and header parameters; optional JSON bodies; webhook raw body/signature/event-ID representation |
| R38–R41 notifications | `NotificationInboxResponse`, read-count responses, `NotificationPreferencesDto`, preference request | 200 successes; malformed UUID/body, authorization, and service errors | Bearer; all four routes are user-scoped | Query `unread`/`limit`, path notification UUID, and preference JSON body |
| R42–R43 realtime | `EventsReplayResponse`, `RealtimeEventDto`, and WS frame schema | Replay 200 plus errors; WS upgrade/auth/close behavior described per §4 | R42 Bearer; R43 single-use ticket or Bearer; room/event authorization is implemented in the realtime service | Replay query `since_seq`/`limit`; WS query `ticket`/`since_seq`; no JSON request body |
| R44–R50 KDS | `KdsTicketsResponse`, ticket DTOs, action request/response, priority request | 200 successes; KDS ownership/status transition, malformed UUID/body, and permission errors | Bearer + `kds:read`, `kds:update_status`, or `kds:prioritize` | Path order UUIDs; action/priority bodies; empty optional body behavior where implemented |
| R51–R55 owner orders/settings/dashboard | Dashboard, settings, order list/status/refund DTOs and requests | 200/201/202/204 as implemented; settings, order-state, refund, idempotency, validation, and auth errors | Bearer + exact owner permissions listed in §2 | Query filters, path UUIDs, JSON bodies, and `Idempotency-Key` where implemented |
| R56–R70 owner catalog/coupons | Category/product/variant/image/crust/topping/coupon DTOs and request schemas | 200/201/204 successes and full catalog/coupon validation, conflict, not-found, image-storage, and auth errors | Bearer + `owner:catalog_manage` or `owner:coupons_manage` | Path UUIDs; JSON bodies; image presign/confirm/delete semantics |
| R71–R79 zones/slots/inventory/recipes | Zone/slot/inventory/ledger/recipe DTOs and requests | 200/201/204 successes; zone/slot window/capacity, inventory, ledger, recipe, malformed UUID, and auth errors | Bearer + exact owner permission per route | Public/owner query fields; path UUIDs; JSON bodies |
| R80–R82 reports/audit | `SalesReportResponse`, `OperationsReportResponse`, `AuditLogsResponse`, and nested entry DTOs | 200 successes; date-range, cursor, malformed filter, permission, and service errors | Bearer + `owner:reports_read` or `owner:audit_read` | Query date ranges and audit filters/cursor/limit |

### 3.4 WebSocket behavior observed for contract preparation

The current `/ws/v1/events` handler provides the following source-observed facts that any selected representation must document:

- The path is registered as GET and performs a WebSocket upgrade.
- Authentication accepts either a single-use `ticket` query parameter or a Bearer access token; both resolve to a principal and require an active session.
- Invalid/expired ticket, missing/invalid token, revoked session, or revalidation failure produces the implemented unauthorized/close behavior rather than bypassing auth.
- A non-upgrade request returns 426 with a plain-text upgrade requirement.
- Optional `since_seq` triggers bounded replay pages of up to 100 authorized events.
- Replay uses `has_more`; when the 100-page budget is exhausted while backlog remains, the connection closes with policy close code 1008 and a resumable reconnect reason rather than registering as caught up.
- The text frame schema is `WsEventsFrame`, serialized with `type` (`EVENTS` or `HEARTBEAT`), `events`, `server_high_water_seq`, `server_now`, and optional `resumed_from_seq`.
- Heartbeats revalidate PostgreSQL session state on the configured interval and fail closed on database errors or revoked/deactivated sessions.
- The socket responds to ping with pong; oversized inbound text/binary frames close the connection.

## 4. Proposed OpenAPI representation

### 4.1 OpenAPI document strategy

| Option | Description | Benefits | Risks / constraints |
|---|---|---|---|
| **A. Extend `openapi.rs` in place** — recommended | Preserve the public `build_openapi_document(&str) -> serde_json::Value` signature and runtime `/api/v1/openapi.json` behavior. Add/refactor internal helpers within the same file to build complete paths, operations, and schemas without changing responses. | Single machine-readable contract; no Cargo manifest or handler annotation changes; direct fit with §9 “contract updated in place”; parity test can compare the emitted document to router facts. | The file is already large. A later refactor into internal helper functions must remain documentation-only and must preserve exact current path/method summaries/tags unless a route-specific correction is evidenced. |
| B. Generator-based OpenAPI | Introduce annotations or a generator dependency and derive the document from handlers/DTOs. | Potentially less repetitive and better schema derivation. | Out of the current implementation scope unless a documented owner decision authorizes it; likely touches source/DTO/manifest and increases review/behavior risk. |
| C. Supplementary-only contract document | Keep the current sparse OpenAPI and add a separate REST/WS contract document. | Can express richer narrative. | Does not satisfy the machine-verifiable OpenAPI path/method parity goal by itself and fragments the served contract. |

**Preparation recommendation:** Option A for the REST/OpenAPI document. It is not an owner authorization to refactor beyond `openapi.rs` or to add a generator dependency. The final owner decision remains with the orchestrator/owner.

### 4.2 WebSocket representation options

OpenAPI 3.1 does not natively model a bidirectional WebSocket session as it models request/response operations. The GET registration can describe the upgrade operation, but frame exchange needs an explicit convention.

| Option | Description | Benefits | Limitations |
|---|---|---|---|
| **W-A. OpenAPI 3.1 descriptive extension** — recommended | Keep GET `/ws/v1/events` as an operation and add a clearly named extension such as `x-pizzora-websocket` containing auth modes, query parameters, upgrade success/errors, frame schemas, heartbeat, replay paging, close codes, and resume semantics. | One served, machine-readable artifact; easy to include in the same parity test; no behavior or new endpoint. | Extensions are descriptive; generic OpenAPI clients will not automatically implement a WebSocket client from them. |
| W-B. Supplementary contract document | Add a versioned Markdown/JSON artifact under `docs/` that fully specifies the WS lifecycle, and reference it from the OpenAPI operation description. | More readable for complex replay/resume semantics; can be independently reviewed. | Requires separate document validation/parity and does not by itself make the served OpenAPI complete. |
| W-C. Hybrid | Put a concise machine-readable extension in `openapi.rs` and a detailed supplementary artifact. | Best narrative/detail separation. | Two artifacts must be kept synchronized; scope grows. |

**Preparation recommendation:** W-A if the owner wants a single machine-verifiable contract; W-C if the owner also wants human-oriented lifecycle documentation. W-B alone is not recommended. This is an **open owner choice** and must be recorded before implementation.

### 4.3 `/metrics` boundary

The implementation currently exposes `/metrics` publicly. Its OpenAPI documentation should describe the existing handler and content type, but any exposure/security policy change belongs to the separately gated M6-OPS-T03 decision. This preparation does not authorize or predict that policy.

## 5. Implementation preparation plan

### 5.1 Proposed file-level changes

Future implementation should be limited to:

1. `rust/crates/pizzora-api/src/openapi.rs`
   - Preserve `build_openapi_document(&str) -> serde_json::Value`.
   - Add the three missing strict paths and four missing operations.
   - Complete all operations with schemas, responses, nested error envelopes/status codes, auth/permission marking, parameters, and request bodies.
   - Refactor internal construction into helpers if necessary to avoid `json!` recursion and review unwieldiness.
2. `rust/crates/pizzora-api/tests/m6_ops_t01_openapi_parity.rs` — proposed new hermetic parity/metadata test.
3. Contract documentation artifacts:
   - Required WS artifact in the owner-selected form.
   - Proposed short implementation evidence report under `docs/reviews/`.
   - Proposed M1-T03 closure-evidence note for orchestrator review. It must not edit M1-T03 status.

No route module, handler, middleware, DTO, behavior, manifest, CI, client, Android, roadmap-status, or governance-file change is proposed.

### 5.2 Hermetic router-vs-contract parity test design

A proposed test should use no live database, Redis, MinIO, socket server, or `AppState`. It can be source-derived and document-derived:

1. **Router inventory extraction**
   - Use `include_str!` for `src/router.rs`.
   - Locate every `.route(` literal.
   - Use balanced-parenthesis scanning (not a simple line regex) to capture multiline registrations.
   - Parse the first quoted path and explicit `get/post/put/patch/delete` helpers.
   - Map each helper to its fully qualified handler.
2. **Handler/auth fact extraction**
   - Use `include_str!` for the route modules and map each qualified handler to its function body.
   - Derive `Bearer` from `AuthPrincipal`, WS ticket-or-bearer from `authenticate_ws_parts`, webhook signing from the Razorpay handler/service, and permission strings from `require_permission`.
   - Treat public handlers as those with no authentication extractor.
3. **OpenAPI extraction**
   - Call `pizzora_api::openapi::build_openapi_document("/")`.
   - Read only strict `paths` objects and `get/post/put/patch/delete` keys.
   - Do not count slash-prefixed strings in prose.
4. **Parity assertions**
   - Registered method/path set minus contract set must be empty.
   - Contract method/path set minus registered set must be empty.
   - Each operation must have explicit security/auth metadata and required permission extension where implemented.
   - Each operation must have non-placeholder success/error response schemas and status codes.
   - Each body-bearing operation must have a request body schema.
   - Each path template must have parameter documentation for every `{...}` segment.
   - Every internal `$ref` must resolve.
5. **Parser canaries**
   - Assert the multiline R14–R18 and R56–R57 groups parse correctly.
   - Assert the known realtime route and three missing-at-baseline paths are handled.
   - This guards against a regex-only regression without freezing future legitimate route additions.

This is documentation/static-contract verification, not a substitute for the final fmt/Clippy/check/hermetic workspace gates.

### 5.3 Proposed parity-test data structures

The test can use only existing test dependencies plus standard collections.

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
enum AuthMode {
    Public,
    Bearer,
    WebhookSignature,
    WsTicketOrBearer,
}

#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
struct RouteKey {
    path: String,
    method: HttpMethod,
}

struct RouteRegistration {
    key: RouteKey,
    handler: String,
}

struct AuthExpectation {
    mode: AuthMode,
    permission: Option<&'static str>,
}

struct ResponseExpectation {
    status: u16,
    content_type: Option<&'static str>,
    schema: Option<&'static str>,
}

struct ErrorExpectation {
    status: u16,
    code: &'static str,
    schema: &'static str,
}

struct ParameterExpectation {
    name: &'static str,
    location: ParameterLocation,
    required: bool,
    schema: &'static str,
}

struct OperationExpectation {
    auth: AuthExpectation,
    parameters: Vec<ParameterExpectation>,
    request_schema: Option<&'static str>,
    success: Vec<ResponseExpectation>,
    errors: Vec<ErrorExpectation>,
}
```

The expected operation table should be source-reviewed and kept separate from parser-derived route facts so parser mechanics and contract semantics remain independently testable.

### 5.4 Proposed test IDs

| Proposed test ID | Purpose |
|---|---|
| `m6_ops_t01_router_inventory_and_openapi_path_method_parity` | Prove bidirectional method/path parity and no contract-only routes. |
| `m6_ops_t01_route_parser_canaries_and_handler_mapping` | Ensure balanced-paren parsing handles multiline/chained registrations and maps all 103 current handlers. |
| `m6_ops_t01_auth_and_permission_marking_matches_source_facts` | Compare contract security metadata with source-derived auth/permission facts. |
| `m6_ops_t01_request_response_and_parameter_completeness` | Reject summary-only or placeholder-only operations and verify bodies, schemas, and path parameters. |
| `m6_ops_t01_error_envelope_status_and_code_completeness` | Verify expected status/code/schema entries and nested envelope references. |
| `m6_ops_t01_openapi_refs_and_3_1_document_shape` | Validate document version, paths object, schema references, and no unresolved `$ref`. |
| `m6_ops_t01_websocket_lifecycle_contract` | Verify the owner-selected WS representation covers connection, ticket auth, envelope, heartbeat, replay, paging, and close/resume. |
| `m6_ops_t01_no_runtime_route_or_handler_drift` | Compare router source-derived facts against the inventory snapshot and fail on unreviewed route drift. |

### 5.5 Incremental work order

1. **Freeze baseline and parser**
   - Re-run inventory at final implementation HEAD.
   - Add the parser canaries before changing the document.
   - Confirm the observed 82/103/99/79 baseline and identify any new drift.
2. **Add missing method/path operations**
   - R16 PATCH/DELETE.
   - R35 POST.
   - R18 PATCH.
   - Use source-derived schemas and errors; do not alter handlers.
3. **Add shared contract building blocks**
   - Common success/error response builders.
   - Reuse and complete existing `ApiErrorEnvelope`, quote/cart conflict, cart mutation, and health schemas.
   - Add domain request/response schemas with unambiguous field types and required fields.
4. **Complete operations by risk/domain**
   - Auth and public routes first because they establish security conventions.
   - Cart/pricing/checkout because they contain accepted UD-10/UD-11 extensions.
   - Orders/payments/webhooks, realtime/WS, KDS, and owner groups.
   - Reports/audit last within REST because they are read-only but filter-heavy.
5. **Add auth/permission metadata**
   - Use a stable extension or OpenAPI `security` plus operation extensions for exact permission strings.
   - Describe service-level ownership where RBAC alone is insufficient.
   - Leave `/metrics` policy text explicitly aligned to the pending T03 gate.
6. **Add WebSocket contract**
   - After the owner selects W-A, W-B, or W-C.
   - Include handshake, auth, upgrade errors, frame schema, heartbeat, replay paging, close codes, and resume cursor.
7. **Run parity and static gates**
   - Run the proposed hermetic parity tests.
   - Run fmt, workspace Clippy, workspace check, and the hermetic workspace suite under a separate implementation assignment.
8. **Prepare evidence**
   - Record inventory at final HEAD, all commands/results, any skipped checks, and review limitations.
   - Prepare, but do not apply, the M1-T03 closure-evidence note.

### 5.6 Risks and mitigations

| Risk | Mitigation |
|---|---|
| Source parsing can become stale or regex-fragile | Use balanced parsing plus parser canaries; fail closed if route calls or handler references cannot be parsed. |
| Contract refactor accidentally changes served behavior | Preserve the function signature and emitted document semantics; no source outside `openapi.rs`; compare before/after JSON where safe; final review checks runtime diff. |
| `json!` recursion/size limits | Build top-level paths/components incrementally with typed helper functions rather than one ever-larger literal. |
| Inventing behavior | Derive every status, code, schema, parameter, auth mode, and WS fact from current handlers/services; mark unresolved behavior `NEEDS VERIFICATION` and stop rather than infer. |
| Error completeness is hard to prove mechanically | Combine source-derived handler facts, curated operation expectations, sampled spot checks, and independent review. |
| Placeholder schemas false-pass | Parity test rejects empty/missing schema objects and unresolved refs; reviewer samples actual DTO fields. |
| WS semantics are not native OpenAPI | Obtain the owner’s W-A/W-B/W-C choice first; do not imply a normal JSON GET response. |
| `/metrics` policy drift | Document current behavior only; defer policy to M6-OPS-T03. |
| Huge one-shot diff | Follow the incremental work order and keep route-domain batches reviewable. |

### 5.7 Compatibility boundaries

- No API route, method, path, handler, middleware, status, error code, DTO, validation, auth, or database behavior may change.
- No compatibility shim, deprecated alias, new endpoint, or client change.
- OpenAPI additions must preserve exact current Axum path-template names, including `{id}`, `{userId}`, and `{imgId}`.
- Existing summaries/tags may be retained; additions should be additive unless a factual route-specific correction is documented.
- The contract must describe implemented behavior; it must not declare desired behavior.
- No production/shared environment, live database, external service, or real payment action is authorized by preparation.

### 5.8 Acceptance-criteria mapping

| M6-OPS-T01 criterion | Preparation disposition |
|---|---|
| §6.1 Inventory re-verified | Completed at HEAD `5329bec7fa9baab42f89039465286118cd9e3edb`; no 82/103/79 headline drift. Future implementation must re-verify at its final HEAD. |
| §6.2 Full method/path coverage | Missing method/path set is known; proposed bidirectional hermetic parity test and test ID are defined. Execution remains future. |
| §6.3 Error/status enumeration | Missing and grouped route gaps identify envelope/status/code work; proposed parity test and curated expectations are defined. Execution remains future. |
| §6.4 Schemas | Existing detail baseline shows no operation request bodies and incomplete response coverage; proposed schema work and rejection of placeholders are defined. Execution remains future. |
| §6.5 Auth/permission marking | Current implemented auth/permission facts are inventoried for all 82 routes; proposed source-derived parity test is defined. Execution remains future. |
| §6.6 WebSocket behavior | Current handshake/auth/frame/replay/close facts are recorded; W-A/W-B/W-C options and recommendation are presented for owner choice. |
| §6.7 No compatibility layer / no behavior change | Proposed file boundaries and compatibility rules prevent runtime/source changes beyond `openapi.rs` and a new test. Final verification remains future. |
| §6.8 Gates | **NOT EXECUTED** in this documentation-only assignment; required for future implementation. |
| §6.9 Independent review | **PENDING** for this preparation report and any future implementation. |
| §6.10 M1-T03 closure evidence | Closure-evidence note is proposed as a future artifact; M1-T03 status remains outside this assignment. |

## 6. Explicit exclusions

This preparation and any plan derived from it do **not** authorize:

- implementation execution or source/test edits;
- behavior changes, new endpoints, or API compatibility layers;
- changes to middleware, DTOs, handlers, database schema, or migrations;
- CI workflow, client, Android, Kotlin/Ktor/Gradle, or generated-binding changes;
- production or shared-environment access or any live database run;
- Worker Phase 2 or committed-COD behavior work;
- M1-T03 status edit, roadmap status edit, or owner-decision edit;
- generator dependency adoption without a separate owner decision;
- marking any scope complete without independent review.

## 7. Evidence and limitations

### 7.1 Files inspected

Read-only inspection was limited to the assignment needs:

- [AGENTS.md](../../AGENTS.md)
- [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md)
- [M6-OPS milestone](../roadmap/milestones/M6-OPS.md)
- [M1-T03](../roadmap/tasks/M1-T03.md)
- [M5/M6 decision register](../roadmap/POST_M5_OWNER_DECISIONS.md)
- `rust/crates/pizzora-api/src/router.rs`
- `rust/crates/pizzora-api/src/openapi.rs`
- `rust/crates/pizzora-api/src/routes/*.rs`, including all route-handler modules
- `rust/crates/pizzora-api/src/extractors.rs`
- `rust/crates/pizzora-api/src/middleware.rs`
- `rust/crates/pizzora-api/src/error.rs`
- `rust/crates/pizzora-api/src/health.rs`
- `rust/crates/pizzora-api/src/dto.rs`
- Relevant existing OpenAPI assertions in `rust/crates/pizzora-api/src/unit_tests.rs` and selected M5 contract tests
- Focused database service/source reads for the three missing paths and shared auth/error behavior

No Android, Kotlin/Ktor/Gradle, client, CI, roadmap-status, or unrelated worktree file was modified.

### 7.2 Commands and observed results

Read-only commands included, with results:

```bash
git status --short --branch
# rust-m4-auth...origin/rust-m4-auth [ahead 7]; before report: only Android Room schema untracked

git rev-parse HEAD
# 5329bec7fa9baab42f89039465286118cd9e3edb

git worktree list --porcelain
# Active worktree at /workspace/pizzabi on rust-m4-auth; other worktrees observed only
```

Inventory/inspection commands were read-only:

```bash
find rust/crates/pizzora-api/src -maxdepth 2 -type f -printf '%p\n' | sort
grep -nE '\.route\(' rust/crates/pizzora-api/src/router.rs
grep -RInE '^pub async fn ' rust/crates/pizzora-api/src/routes | sort
grep -nE '^\s*"(/|/ws)' rust/crates/pizzora-api/src/openapi.rs
```

A read-only Python parser produced the decisive inventory:

- balanced `.route()` scan: **82** call sites, **103** explicit method registrations;
- `^pub async fn` scan across `src/routes/*.rs`: **103** handlers, with a separate router-reference cross-check returning **103/103 unique**, **0 undefined**, **0 unrouted**, **0 duplicates**;
- strict JSON extraction of the base `"paths"` object plus 13 insertion tuples: **79** unique path keys and **99** method operations;
- loose slash-prefixed quoted-string scan: **80**, explicitly distinguished from strict path keys;
- bidirectional parity: **99 of 103** registered methods covered, 4 missing method operations, 3 missing paths, 0 contract-only paths, 0 partially covered existing path.

### 7.3 Validation of this report

To be completed after the final reread and Markdown/path/secret checks; see §9.

### 7.4 Items not executed

| Check | Disposition | Reason |
|---|---|---|
| `cargo fmt --all -- --check` | **NOT EXECUTED** | Documentation-only assignment; no Rust source changed. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **NOT EXECUTED** | Documentation-only assignment; not applicable and no implementation authorized. |
| `cargo check --workspace --all-features --locked` | **NOT EXECUTED** | Documentation-only assignment; no implementation to compile. |
| Hermetic workspace suite | **NOT EXECUTED** | Documentation-only assignment; required only for future implementation. |
| Live API/database/WS verification | **NOT EXECUTED** | No live-service scope or exclusive slot was authorized. |
| OpenAPI implementation | **NOT EXECUTED** | Explicitly outside this assignment. |
| Git staging/commit/push | **NOT EXECUTED** | Assignment prohibits Git mutations. |
| Roadmap/status updates | **NOT EXECUTED** | Orchestrator/owner-owned. |

### 7.5 Limitations

- The inventory is a static source-derived baseline. It does not exercise a running router and does not count implicit `HEAD`/`OPTIONS` behavior.
- Current auth/permission observations describe implemented extractors/handlers; they are not a policy recommendation.
- Detailed status/error lists for all 79 present routes are preparation-level gap registers, not the final completed contract.
- Existing M5 tests prove only their own scoped contracts and are not treated as global parity proof.
- No production-readiness or implementation-complete claim is made.
- Independent review remains required.

## 8. Open owner choices

1. Confirm REST representation: extend `openapi.rs` in place (recommended) versus a generator-based approach.
2. Select WebSocket representation: W-A machine-readable extension (recommended), W-B supplementary document, or W-C hybrid.
3. Confirm whether the future implementation may refactor `openapi.rs` internals while preserving its public signature and emitted contract semantics.
4. Confirm the preferred location/name of the future WS artifact and implementation evidence report.
5. Confirm how `/metrics` should be documented while M6-OPS-T03 remains gated.

## 9. Report validation

A final reread covered all sections from §1 through §10. A read-only Python document validator checked Markdown structure, code-fence balance, section headings 1–10, relative-link targets, concrete referenced paths, credential/connection-string patterns, forbidden completion/production-readiness claim patterns, the complete R01–R82 matrix sequence, and live re-derivation of the router/openapi counts. It also compared every matrix row's path and methods against the balanced router parser.

Validation results:

- **PASS** — 604 lines after recording validation results; 4 balanced fenced blocks; 82 matrix rows matching all 82 parsed routes; 79 strict contract paths; 99 contract operations; parity 99/103.
- **PASS** — relative links and concrete referenced paths exist; the proposed future test path is clearly labeled as proposed and is not claimed to exist.
- **PASS** — no credential, connection-string, JWT-secret, API-key, or password-assignment pattern.
- **PASS** — no implementation-complete, implementation-passed, production-ready, or PASSED claim.
- **PASS** — no trailing whitespace; exactly one final newline; all ten major sections present.
- **PASS** — `git diff --check` for tracked changes; because this report is untracked, `git diff --check --no-index /dev/null docs/reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md` also passed with no whitespace errors.

Current Git status still shows concurrent roadmap modifications and unrelated untracked files; they were preserved untouched. HEAD remained `5329bec7fa9baab42f89039465286118cd9e3edb`.

## 10. Related documents

- [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md)
- [M6-OPS milestone](../roadmap/milestones/M6-OPS.md)
- [M1-T03](../roadmap/tasks/M1-T03.md)
- [M5/M6 decision register](../roadmap/POST_M5_OWNER_DECISIONS.md)
- [Repository governance](../../AGENTS.md)
