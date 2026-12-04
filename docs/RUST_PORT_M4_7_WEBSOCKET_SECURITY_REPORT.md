# PIZZORA — M4.7 Report: WebSocket Security and Lifecycle Hardening

| Field | Value |
|---|---|
| Milestone | **M4.7 — WebSocket Security and Lifecycle Hardening** |
| Branch | `rust-m4-auth` (Rust backend only; no Ktor/Kotlin/Android files touched) |
| Status | **COMPLETE — AWAITING OWNER ACCEPTANCE** |
| Rust | 1.88 (`RUSTUP_TOOLCHAIN=1.88.0`) |
| Authoritative plan section | `docs/RUST_PORT_M4_AUTH_PLAN.md` §7b |
| Database changes | **None** (existing `ws_tickets` schema was sufficient; no migration created or executed) |

---

## 1. Executive summary

M4.7 hardened the Pizzora Rust WebSocket path end-to-end. Two production changes were made:

1. **PostgreSQL became the sole authoritative ticket store.** The previous implementation stored tickets in Redis first (`SET`+`EX`/`GETDEL`) and only fell back to PostgreSQL during Redis outages. A Redis snapshot restore or failover could resurrect consumed tickets (replay) and tests never exercised the real PostgreSQL path. Ticket state now lives exclusively in `ws_tickets` in PostgreSQL; consumption is a single atomic conditional `UPDATE` guarded by session-ownership, session-revocation, and user-active joins.
2. **Bounded, fail-closed revocation revalidation for live connections.** Previously, once upgraded, a connection was never re-authenticated: a logged-out or deactivated user kept receiving events until TCP close. The connection loop now re-checks `is_session_active(user_id, session_id)` against PostgreSQL on every heartbeat tick (bounded by the 20 s default interval), closing the connection when the session is revoked, the user is deactivated, or the database cannot be reached (fail closed).

Everything else (ticket format, entropy, RBAC room model, WS protocol handling, rate limits, error codes) was audited, found sound, preserved, and pinned with execution-based tests. Eight live-PG WebSocket tests (3 pre-existing + 5 new) plus 7 new hermetic unit tests prove the guarantees.

## 2. Original implementation audit (Phase 0)

Files audited (read-only): `pizzora-auth/src/ws_ticket.rs`, `pizzora-db/src/ws_tickets.rs`, `pizzora-api/src/extractors.rs`, `pizzora-api/src/routes/realtime.rs`, `pizzora-api/src/services/realtime.rs`, `pizzora-api/src/routes/auth.rs`, `pizzora-api/src/router.rs`, `pizzora-api/src/rate_limit.rs`, `pizzora-api/src/state.rs`, `pizzora-db/migrations/0001_core_schema.sql`, `pizzora-auth/src/rbac.rs`, `tests/pg18_realtime_ws.rs`, `tests/common/mod.rs`.

| Area | Found behavior | Concern | Action |
|---|---|---|---|
| Ticket generation | 32-byte OsRng base64url (~256-bit), SHA-256-hashed, raw never persisted, bound to user+session+role | None | Preserved; properties unit-tested |
| Ticket storage | **Redis-first; PG only on Redis failure** | PG not authoritative; cache restore could resurrect consumed tickets; tests exercised only an in-memory stand-in | **Fixed: PG sole store** |
| Ticket consumption | Redis `GETDEL` or atomic PG `UPDATE` (dual paths) | Split-brain between stores | **Fixed: single atomic PG statement** |
| Replay prevention | consumed_at / GETDEL | Resurrection risk | **Fixed** + replay/concurrent/cross-instance tests |
| Expiration | TTL 30 s; `expires_at > NOW()` | Boundary untested | Boundary tests (strict `>`) |
| Session validation | Ownership + revocation + user-active checked at consumption and bearer upgrade | Sound at connect | Preserved |
| User deactivation / live revocation | **No revalidation after upgrade** | Unbounded post-auth exposure | **Fixed: bounded fail-closed revalidation** |
| Permission checks | Server-side `authorized_rooms` from JWT role; client IDs/roles never trusted | Bounded staleness per M4.5 policy | Preserved; reconnect-heals proven |
| Concurrent connections | Per-connection task; bounded `mpsc(128)` `try_send`; hub cleanup on disconnect | None | Preserved; cleanup proven |
| Reconnection | New ticket required | None | Proven |
| Multi-instance | Worked via shared store | Redis-first violated the PG-authoritative constraint | **Fixed** + two-instance tests |
| Error handling | 401 stable codes; no credential material in logs/errors | None found | Preserved |

## 3. Architecture preserved

Rust 1.88 / Axum / Tokio / Tower / SQLx; existing custom authentication, HS256 JWT, Argon2id, session + refresh lifecycle, RBAC, one-time-ticket WS design, configuration and error conventions. No new dependencies, no second authentication system, no new roles or permissions, no ticket-format change, no Redis removal from the stack (Redis remains for RBAC/catalog caches and pub/sub fan-out — its documented non-security responsibilities).

## 4. Ticket generation and storage (verified)

- Raw ticket: 32 bytes from `OsRng` (CSPRNG), base64url-no-pad → 43 chars, ~256-bit entropy; helper clamps to ≥16 bytes. Unit-proven: shape, 1 000-generation uniqueness, no timestamp/id-derived determinism.
- Issuance: `POST /api/v1/auth/ws-ticket` requires a fully authenticated principal (`AuthPrincipal`: JWT verify + DB session-active check) and is rate-limited to 30/min/IP (`auth_ws_ticket` group).
- Storage: only `SHA-256(ticket)` is persisted, in PostgreSQL `ws_tickets` with FK bindings to `users`/`user_sessions`, `role_code` CHECK, and the partial unconsumed index. The raw ticket is returned once in the mint response and never stored or logged.

## 5. One-time consumption, replay prevention, expiration

- Consumption is one atomic statement (`UPDATE ws_tickets t SET consumed_at = NOW() ... WHERE t.ticket_hash = $1 AND t.consumed_at IS NULL AND t.expires_at > NOW() AND <session-ownership/revocation/user-active joins> RETURNING ...`). It is the single serialization point: exactly one concurrent consumer wins on any instance; losers get `401 INVALID_WS_TICKET`; rejected attempts never mutate the row; database errors fail closed (5xx, no connection).
- Replay rejected after: success, disconnect, from another client, from another instance, after concurrent races (all execution-proven).
- Expiration is backend-enforced; boundary-proven (`expires_at = NOW()` is already expired). Rejected rows are never consumed.
- Forgery resistance (DB-level): cross-user session binding (ownership join), nonexistent sessions (FK), unknown roles (CHECK), revoked sessions, and deactivated users all fail — proven by forging rows directly in the test database.

## 6. Session and account revocation

| Event | Behavior (execution-proven) |
|---|---|
| Logout / session revoked | Live connection closed by the server within one heartbeat interval; hub state unregistered |
| Account deactivated | Live connection closed; new logins → `403 ACCOUNT_DISABLED`; ticket mint → `401` |
| Refresh-family reuse revocation | Session revocation visible to revalidation (same DB check as HTTP) |
| Database failure during revalidation | **Fail closed** — connection closed, never silently continued |
| Role change | Old connection keeps its connect-time role (accepted M4.5 bounded staleness); reconnection after refresh carries the new DB role (proven) |

**Documented bound:** live-connection revocation detection is **not immediate**; it is bounded by the heartbeat interval (20 s default; configurable) plus one indexed query (measured 0.024 ms at 40 000 sessions). PostgreSQL is the sole authority; Redis is not consulted for ticket or session security state.

## 7. RBAC and ownership enforcement

- Authentication (ticket/bearer) and authorization (rooms) remain separate; identity always derives from server-side state.
- Rooms: own user room + `kds:kitchen` (KDS, OWNER) + `owner:dashboard` (OWNER); fan-out and replay filter by server-computed intersection only.
- Proven: KDS/owner-room events never reach customer sockets; private notifications reach only the target user's socket; cross-user access attempts fail at the room level; anonymous/invalid-ticket/deactivated connections are rejected before any subscription.
- Accepted M4.5 policies preserved: JWT role staleness ≤900 s (refresh re-reads DB role), 300 s RBAC cache, public `/metrics`, ownership scoping. No new roles/permissions.

## 8. Connection lifecycle, reconnection, multi-instance

- HTTP upgrade requires valid WS headers (`426` otherwise); authentication precedes upgrade; oversized frames trigger clean server close; ping/pong handled; heartbeats every 20 s; disconnects (clean, abnormal, oversized, server close) always unregister hub state — proven with `connected_session_count` assertions (no leaked tasks/state).
- Reconnection requires a freshly minted one-time ticket; reconnection revalidates session/account state and re-derives RBAC rooms (proven); consumed tickets are never reusable.
- Multi-instance (two `TestServer` instances over one PostgreSQL): mint on A consumed on B and vice versa; cross-instance replay rejected; cross-instance concurrent consumption yields exactly one winner; `consumed_at` persistence asserted in the database. No process-local memory is security-relevant.

## 9. Database changes

**None required.** The `0001_core_schema.sql` `ws_tickets` table (PK `ticket_hash`, FK bindings, role CHECK, `consumed_at`, `expires_at`, partial unconsumed index) already provided every guarantee. No migration was created or executed; no destructive change.

## 10. Exact files changed

| File | Change |
|---|---|
| `rust/crates/pizzora-db/src/ws_tickets.rs` | PostgreSQL sole authoritative store; atomic single-statement consumption; Redis path + cache dependency removed; 3 unit tests |
| `rust/crates/pizzora-api/src/state.rs` | Repository constructor updated (no cache) |
| `rust/crates/pizzora-api/src/routes/realtime.rs` | Bounded fail-closed session revalidation in the heartbeat tick |
| `rust/crates/pizzora-auth/src/lib.rs` | Live test updated to PG-authoritative repo; 4 new `ws_ticket_security` unit tests |
| `rust/crates/pizzora-api/tests/pg18_realtime_ws.rs` | 5 new live-PG WS security tests |
| `docs/RUST_PORT_M4_AUTH_PLAN.md` | §7b M4.7 record; G-10 closed |

## 11. Test commands and results (Rust 1.88)

| Command | Environment | Result |
|---|---|---|
| `cargo fmt --all -- --check` | — | exit 0 |
| `cargo clippy --workspace --all-targets` | — | 0 warnings |
| `cargo test --workspace` (hermetic) | — | 111 passed / 0 failed / 41 ignored (at M4.7 completion; 111/0/44 including M4.8) |
| `cargo test -p pizzora-api --test pg18_realtime_ws -- --ignored --test-threads=1` | disposable PG 18.6 (`DATABASE_URL`/`TEST_POSTGRES_URL`) | 8 passed / 0 failed |
| `cargo test -p pizzora-auth --lib -- --ignored` | disposable PG 18.6 | 1 passed / 0 failed |
| `cargo test --workspace --no-fail-fast -- --ignored --test-threads=1` (full matrix, M4.7-era run) | disposable PG 18.6 | 40 passed / 1 failed — the single failure was the pre-existing `pizzora-payments` shared-DB pollution flake (isolated rerun 1/0 pass; see §13) |
| Full live matrix (combined M4.7+M4.8 rerun) | disposable PG 18.6 | **44 passed / 0 failed** (clean run) |

## 12. Known limitations and deferred follow-ups

- Revocation detection on live connections is bounded (≤ heartbeat interval), not immediate — inherent to the selected design (no unbounded polling, no Redis dependency).
- Expired/consumed `ws_tickets` rows are retained (same rationale as refresh tokens; G-7/Q-M4.3-a owner decision).
- One revalidation query per connection per heartbeat — bounded and indexed; no batching needed at current scale.
- Graceful-shutdown socket drain relies on runtime teardown (connections die with the process; PostgreSQL state remains authoritative) — no security impact.
- Payments-suite shared-DB test isolation remains an M4.9 item (see §13).

## 13. Transient failure note (pre-existing, not M4.7)

The `pizzora-payments` test `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation` asserts `gateway.created_orders().len() == 1` after claiming **all** pending payment-outbox events from the **shared** `TEST_POSTGRES_URL` database. Earlier suites in the workspace run order leave `PAYMENT_GATEWAY_ORDER_REQUESTED` rows in `PENDING`, so full-matrix runs can observe leftovers + 1 (`left: 3, right: 1`) and fail; isolated reruns pass. The identical failure was recorded in the M4.6 full-matrix run as an M4.9 test-isolation observation. M4.7's diff touches no payments/outbox code, and the pizzora-api suites (including all M4.7 tests) use per-test isolated databases, so M4.7 cannot pollute the payments suite.

## 14. Relevant commits

| Commit | Subject |
|---|---|
| `4cc6c54` | fix(m4.7): make PostgreSQL authoritative for ws tickets and add bounded connection revocation |
| `a1f110a` | test(m4.7): add websocket ticket, revocation, RBAC and multi-instance live matrix |
| `a6d7739` | docs(m4.7): record websocket security audit and verification evidence |

## 15. Final milestone verdict

**COMPLETE — AWAITING OWNER ACCEPTANCE.** Implementation and execution-based verification are finished; explicit owner acceptance has not been given and is not self-declared.
