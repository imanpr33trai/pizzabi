# M6-OPS-T01 — Global API Contract / OpenAPI Implementation Report

**Status:** IMPLEMENTATION HANDOFF — implementation complete; independent review and orchestrator integration remain pending.

**Date:** 2026-12-17

**Task:** [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md)

**Branch:** `rust-m4-auth`

**HEAD at task start and completion:** `b7fb8bb6aa7d2f5021a7c8fdee255c122e7b1ef9`

**Toolchain used:** Rust/Cargo 1.100.1

**Live database:** NOT USED — no live environment was authorized or required.

This report does not claim production readiness or self-approval. It is a handoff for independent review and orchestrator verification.

## 1. Scope and decisions implemented

- **M6-OD-13 (W-C HYBRID):** implemented OpenAPI 3.1 descriptive WebSocket extensions and a supplementary WebSocket contract document with consistent cross-references.
- **M6-OD-14 (IN-PLACE EXTENSION):** extended `rust/crates/pizzora-api/src/openapi.rs` in place. No generator dependency was introduced.
- `build_openapi_document(&str) -> serde_json::Value` remains the public API.
- Documented all 82 registered route paths and 103 explicit method operations using actual route/handler/DTO behavior.
- Added the four missing baseline operations:
  - `PATCH /api/v1/me/addresses/{id}`
  - `DELETE /api/v1/me/addresses/{id}`
  - `POST /api/v1/orders/{id}/reorder`
  - `PATCH /api/v1/owner/staff/{userId}`
- Added explicit auth mode and RBAC permission metadata; public, signed-webhook, bearer, and WebSocket ticket/bearer modes are distinguished.
- Added request-body, parameter, success/error response, nested error envelope, status-code, and operation-specific error-code documentation.
- Preserved existing runtime routes, handlers, middleware, DTOs, validation, database behavior, and error behavior. No endpoint was added or removed.

## 2. Changed files and artifact ownership

| File | Disposition | Ownership / role |
|---|---|---|
| `rust/crates/pizzora-api/src/openapi.rs` | Modified | OpenAPI 3.1 contract, components, WebSocket extension, and artifact metadata |
| `rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs` | New | Hermetic router/OpenAPI parity and contract-shape tests |
| `docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md` | New | W-C detailed WebSocket lifecycle contract |
| `docs/reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md` | New | This implementation report |

No router, handler, DTO, middleware, test helper, Cargo manifest, lockfile, CI, roadmap, client, Android, or Android Room schema file was modified. `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remained untracked and untouched.

Artifact locations are also recorded in the emitted document under `x-pizzora-artifacts` and in the WebSocket contract.

## 3. Task-start inventory re-verification

The inventory was re-derived at task start using balanced-parenthesis parsing of every `.route()` call, explicit Axum method-helper extraction, `pub async fn` extraction across `src/routes/*.rs`, router-reference cross-checking, and strict JSON extraction of the OpenAPI paths object plus later insertion tuples.

| Measure | Task start | After implementation |
|---|---:|---:|
| `.route()` call sites | 82 | 82 |
| Unique route paths | 82 | 82 |
| Explicit method registrations | 103 | 103 |
| GET / POST / PATCH / PUT / DELETE | 38 / 40 / 14 / 4 / 7 | 38 / 40 / 14 / 4 / 7 |
| `pub async fn` route handlers | 103 | 103 |
| Undefined / unrouted / duplicate handler references | 0 / 0 / 0 | 0 / 0 / 0 |
| Strict OpenAPI path keys | 79 | 82 |
| Strict OpenAPI operations | 99 | 103 |
| Method/path parity | 99 / 103 | 103 / 103 |

The accepted baseline showed no drift. The implementation adds exactly the three missing strict paths and four missing operations; no contract-only operation exists.

## 4. Contract implementation summary

The in-place implementation uses an internal operation table and typed builder helpers. This bounded refactoring was necessary to avoid an unwieldy recursive `json!` literal and to make operation metadata directly reviewable. The public function signature and runtime endpoint surface are unchanged.

### 4.1 Coverage and metadata

- Every operation has `summary`, `description`, tags, auth metadata, success responses, error responses, and operation-specific error codes.
- Bearer operations use `BearerAuth` security. Public operations have empty security.
- `x-pizzora-auth` records `PUBLIC`, `BEARER`, `WEBHOOK_SIGNATURE`, or `WS_TICKET_OR_BEARER`.
- `x-pizzora-permission` records exact implemented RBAC permissions, for example `cart:manage`, `checkout:create`, `orders:read_own`, `payments:retry_own`, `kds:*`, and `owner:*`.
- Path parameters are documented for every `{...}` route segment.
- Request bodies use concrete request schemas; operations without a body have none.
- Success responses use concrete response schemas except naturally body-less `204` and the WebSocket `101`.
- Error responses use the nested `ApiErrorEnvelope` or the documented UD-10/UD-11 conflict envelopes.
- Operation-specific error codes are attached through `x-pizzora-error-codes`.

### 4.2 Accepted behavior preserved

- Cart GET/PUT retain UD-11 version/signature and strong quoted ETag documentation.
- Cart PUT documents optional `If-Match`, `CART_VERSION_INVALID`, `CART_VERSION_CONFLICT`, and the fresh-cart conflict envelope.
- Pricing quote retains UD-10 `QuoteIdentityDto`.
- Checkout retains optional `X-Quote-Token`, `Idempotency-Key`, idempotent-replay 200 versus first-create 201, `QUOTE_INVALID`, and `QUOTE_STALE` with fresh quote.
- Razorpay webhook is public but documents signature/event-id verification and raw-body semantics.
- `/metrics` documents current public exposure and explicitly leaves exposure policy to the separately gated M6-OPS-T03.

## 5. W-C HYBRID WebSocket artifacts

The OpenAPI operation for `GET /ws/v1/events` includes `x-pizzora-websocket` with:

- contract path `docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md`;
- protocol, auth modes, handshake query fields, upgrade success/failure statuses;
- `WsEventsFrame` reference;
- replay page limit 100;
- close code `POLICY = 1008`.

`docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md` documents:

- endpoint and artifact ownership;
- HTTP/101 handshake and 426 failure behavior;
- single-use ticket or Bearer access token authentication;
- active-session authorization and revocation;
- `WsEventsFrame` fields and `EVENTS`/`HEARTBEAT` semantics;
- `since_seq` replay, page limit, `has_more`, high-water cursor, truncation, close `1008`, and resume convergence;
- heartbeat revalidation and fail-closed database behavior;
- ping/pong, oversized-frame close, and connection unregister;
- error behavior and cross-artifact consistency rules.

The two artifacts consistently reference one another and use the same path and frame schema.

## 6. Hermetic parity test design

New test file: `rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs`.

The tests are hermetic: no database, Redis, MinIO, socket server, live API, or `AppState` is required. The router source is parsed with balanced-parenthesis scanning; the OpenAPI document is generated through the public function.

Stable test IDs:

| Test ID | Verification |
|---|---|
| `M6OPS-T01-P01` | Bidirectional method/path parity; 82 paths and 103 operations; no missing or contract-only operation |
| `M6OPS-T01-P02` | Multiline/chained route-parser canaries and handler mapping |
| `M6OPS-T01-P03` | Auth mode, security, and RBAC permission metadata against source-derived facts |
| `M6OPS-T01-P04` | Request/response completeness, no placeholder bodies, and path parameters |
| `M6OPS-T01-P05` | Nested error envelope, error schemas, statuses, and operation-specific codes |
| `M6OPS-T01-P06` | OpenAPI 3.1 shape, security scheme, artifact metadata, and local `$ref` resolution |
| `M6OPS-T01-P07` | WebSocket OpenAPI extension and supplementary lifecycle contract consistency |
| `M6OPS-T01-P08` | Runtime router/handler drift protection and final 82/103 inventory |

## 7. Commands and results

All Rust commands ran from `/workspace/pizzabi` with the workspace manifest explicitly specified; toolchain was stable 1.100.1.

| Command / check | Result |
|---|---|
| `cargo fmt --manifest-path /workspace/pizzabi/rust/Cargo.toml --all -- --check` | **PASSED**, exit 0 |
| `cargo clippy --manifest-path /workspace/pizzabi/rust/Cargo.toml --workspace --all-targets --all-features --locked -- -D warnings` | **PASSED**, exit 0 |
| `cargo check --manifest-path /workspace/pizzabi/rust/Cargo.toml --workspace --all-features --locked` | **PASSED**, exit 0 |
| `cargo test --manifest-path /workspace/pizzabi/rust/Cargo.toml -p pizzora-api --test m6_ops_t01_openapi_contract --all-features --locked` | **PASSED**: 8 passed / 0 failed / 0 ignored |
| `cargo test --manifest-path /workspace/pizzabi/rust/Cargo.toml --workspace --all-features --locked` | **PASSED**: 168 passed / 0 failed / 135 ignored |
| `git diff --check` | **PASSED** |
| `git diff --numstat` / `git diff --name-only` | Final tracked diff contains only `rust/crates/pizzora-api/src/openapi.rs` (6435 added / 404 deleted); new owned files are untracked |
| Runtime router/handler scope recheck | 82 route call sites / 82 paths / 103 methods / 103 handlers / 0 undefined / 0 unrouted / 0 duplicates |

The 135 ignored tests were **not passing**; they are live-PostgreSQL or dedicated-process tests discovered by the harness and were not executed because no live environment was authorized.

## 8. Operational/scope-control event: concurrent TASK_INDEX drift

At task start, `git status --short --branch` showed only the preserved untracked Android Room schema. After implementation and during the required full-diff scope check, an unowned tracked modification appeared at `docs/roadmap/TASK_INDEX.md` (9 added / 9 deleted). This implementor did not edit that file.

The diff appeared to revert the committed implementation-ready T01 status (with approved M6-OD-13/M6-OD-14) back to the earlier preparation-complete/`PLANNED`/`AWAITING OWNER` state. Implementation work was paused and the event was reported directly to the orchestrator.

Orchestrator disposition: the working-tree content matched the pre-approval preparation-complete state at commit `fa50968`; it was stale-tree drift, not implementor work. The orchestrator preserved the stale content outside the repository at `/tmp/opencode/TASK_INDEX.stale-drift-20261217T0000Z.md` (SHA-256 `be60ac5f3238fc93e7caf7ea53a0d9b7d9d4452583d3c24d47538624f8b4818e`) and restored the committed implementation-ready content (SHA-256 `cc7cab7078f3946888da7796ea96efa2ab91eae4972dc6c6cc58da4c391ab26b`). After restoration, this report was the only remaining write, and the tracked scope again contained only `rust/crates/pizzora-api/src/openapi.rs`.

No roadmap file was edited by this implementation.

## 9. Not executed

| Item | Disposition | Reason |
|---|---|---|
| Live API/database/Redis/MinIO verification | **NOT EXECUTED** | No live environment was authorized and none is required for OpenAPI documentation |
| Worker Phase 2 / committed-COD work | **NOT EXECUTED** | Explicitly excluded |
| M1-T03 status edit | **NOT EXECUTED** | Orchestrator/owner-owned |
| Roadmap status synchronization | **NOT EXECUTED** | Outside implementation file ownership |
| Commit / push | **NOT EXECUTED** | Assignment prohibits Git mutations |
| Generator-based OpenAPI | **NOT EXECUTED** | M6-OD-14 approved in-place extension; no technical evidence justified a generator |

## 10. Limitations for review

- The implementation is a documentation contract, not a runtime behavior test suite. It proves router/OpenAPI parity and contract shape hermetically, but does not execute each endpoint.
- Error/status metadata is source-derived and curated from current handler, service, middleware, DTO, and accepted M5 evidence. It is intended for review and sampled spot-checking, not as a claim that every possible internal panic path has been enumerated.
- `/metrics` is documented as currently public. Any exposure or security-policy change remains with M6-OPS-T03.
- The WebSocket contract documents existing behavior only. It authorizes no new WebSocket endpoint, authentication mode, frame type, or replay policy.
- OpenAPI request/response schemas are hand-built from current DTO serialization and cannot prove serde drift without the existing DTO round-trip tests; those existing tests remain in the hermetic workspace suite.
- Independent review is required before integration. This report is not completion approval.

## 11. Related documents

- [M6-OPS-T01 task](../roadmap/tasks/M6-OPS-T01.md)
- [M6-OPS-T01 preparation report](M6_OPS_T01_IMPLEMENTATION_PREPARATION.md)
- [M6-OPS-T01 preparation independent review](M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md)
- [WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md)
- [M5/M6 decision register](../roadmap/POST_M5_OWNER_DECISIONS.md)
- [Repository governance](../../AGENTS.md)
