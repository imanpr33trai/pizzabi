# PIZZORA WebSocket Events Contract

**Contract version:** 1.0.0  
**Status:** Documentation of implemented behavior only; no runtime behavior change.  
**Scope:** `GET /ws/v1/events`, the served OpenAPI operation `paths["/ws/v1/events"].get`, and its `x-pizzora-websocket` extension in `rust/crates/pizzora-api/src/openapi.rs`.  
**Artifacts:** This document is the detailed half of the owner-approved W-C HYBRID (M6-OD-13). The machine-discoverable half is the OpenAPI 3.1 descriptive extension. Ownership and locations are also recorded in `x-pizzora-artifacts`.

## 1. Endpoint and ownership

| Item | Value |
|---|---|
| Axum registration | `GET /ws/v1/events` |
| Handler | `rust/crates/pizzora-api/src/routes/realtime.rs::ws_events` |
| OpenAPI artifact | `rust/crates/pizzora-api/src/openapi.rs` |
| Supplementary contract | `docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md` (this file) |
| Parity test | `rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs` |
| Implementation report | `docs/reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md` |
| Served frame schema | `#/components/schemas/WsEventsFrame` |

This endpoint is a WebSocket upgrade, not a normal JSON `GET`. Generic OpenAPI clients should use the extension as descriptive metadata and this document as the lifecycle authority.

## 2. Connection and handshake

1. The client sends `GET /ws/v1/events` with WebSocket upgrade headers.
2. Authentication is resolved before the upgrade.
3. A successful handshake returns HTTP `101 Switching Protocols`.
4. A request lacking valid WebSocket upgrade headers returns `426` with a plain-text upgrade requirement.
5. Authentication failure returns the standard JSON error envelope with `401` and `X-Request-Id`.

### 2.1 Query parameters

| Parameter | Required | Semantics |
|---|---|---|
| `ticket` | No | Single-use opaque WebSocket ticket from `POST /api/v1/auth/ws-ticket`. When present and nonblank, it takes precedence over Bearer authentication. |
| `since_seq` | No | Optional non-negative sequence cursor. The server replays authorized events after this cursor before registering the live session. |

## 3. Authentication and session authorization

The handler accepts exactly one principal through one of two modes:

- **Single-use ticket:** `?ticket=<opaque>`. The server consumes the hashed ticket, resolves its user/session/role principal, and rejects invalid or expired tickets with `401 INVALID_WS_TICKET`.
- **Bearer access token:** standard `Authorization: Bearer <JWT>`. Invalid or expired access tokens return `401 UNAUTHORIZED` or `401 INVALID_TOKEN`.

Both modes verify that the session is active. A revoked session or deactivated user returns `401 SESSION_REVOKED`. A WebSocket ticket cannot be replayed.

## 4. Envelope and frame direction

The server sends JSON text frames only. Each frame conforms to `WsEventsFrame`:

| Field | Type | Presence | Meaning |
|---|---|---|---|
| `type` | string | Always | `EVENTS` or `HEARTBEAT`. |
| `events` | array | Always | Empty for `HEARTBEAT`; authorized `RealtimeEventDto` objects for `EVENTS`. |
| `server_high_water_seq` | integer | Always | Highest sequence reflected by the frame; also the safe next `since_seq`. |
| `server_now` | string | Always | Server timestamp in RFC3339 UTC format. |
| `resumed_from_seq` | integer \| null | Optional | Present only on the first replay frame when `since_seq` was supplied. |

No client-to-server JSON command is accepted. Inbound text/binary frames are limited to the configured maximum frame size. Oversized frames close the connection.

## 5. Replay, paging, and resume

- With no `since_seq`, the server sends an initial `HEARTBEAT` at the current high-water sequence and registers the session live.
- With `since_seq >= 0`, the server fetches up to **100 authorized events per replay page**.
- Each replay response includes `has_more`.
- While `has_more == true` and fewer than 100 pages have been fetched, the server continues from the returned high-water sequence.
- When `has_more == false`, replay is complete and the session is registered live at the final cursor.
- If 100 pages are exhausted while backlog remains, the server sends close code **1008 POLICY** with the reason `replay backlog exceeds page budget; reconnect with since_seq to resume`. It does **not** register the connection as caught up.
- A reconnecting client uses the highest `server_high_water_seq` it received as the next `since_seq`. Every replay attempt advances the scan cursor, so retries converge without silently dropping backlog.

## 6. Heartbeat and fail-closed revalidation

- A heartbeat interval revalidates PostgreSQL session/user state.
- On each successful revalidation, the server sends a `HEARTBEAT` frame containing the maximum of the last sent sequence and the database high-water sequence.
- Revoked session, deactivated user, or database error closes the connection rather than continuing an unvalidated session.

## 7. Inbound frames and liveness

- `Ping` frames are answered with `Pong`.
- `Pong` frames are accepted as liveness.
- Oversized text or binary frames cause a close.
- Close, EOF, and socket errors unregister the session.

## 8. Error behavior

| Stage | Status / close | Error codes or behavior |
|---|---|---|
| Non-upgrade request | `426` | Plain-text response: WebSocket upgrade headers are required. |
| Missing/invalid Bearer | `401` | `UNAUTHORIZED`, `INVALID_TOKEN`, or `SESSION_REVOKED`. |
| Invalid/expired ticket | `401` | `INVALID_WS_TICKET`. |
| Revoked/deactivated principal | `401` or close | `SESSION_REVOKED`; later heartbeat revalidation closes the socket. |
| Replay database error | close | Close without registering live; client may retry with last cursor. |
| Truncated replay backlog | close `1008 POLICY` | Reconnect with the last received high-water sequence. |
| Oversized inbound frame | close | Prevents unbounded client input. |

## 9. Cross-artifact consistency rules

1. The OpenAPI path remains exactly `/ws/v1/events` with GET registration.
2. `x-pizzora-websocket.contract` names this file.
3. This document names the OpenAPI extension and `WsEventsFrame`.
4. Parity tests must not mistake the descriptive upgrade operation for ordinary JSON 200 success.
5. Runtime route, handler, middleware, frame, and replay behavior remain unchanged.

## 10. Boundaries

This contract documents existing behavior. It does not authorize new WebSocket endpoints, authentication modes, message types, durable resume storage, backpressure changes, or Worker Phase 2 work.
