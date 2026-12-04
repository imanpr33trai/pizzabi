# PIZZORA — M4.8 Report: Database Integrity and Future Readiness

| Field | Value |
|---|---|
| Milestone | **M4.8 — Database integrity and future readiness** |
| Branch | `rust-m4-auth` (Rust backend only; no Ktor/Kotlin/Android files touched) |
| Status | **COMPLETE — AWAITING OWNER ACCEPTANCE** |
| Rust | 1.88 (`RUSTUP_TOOLCHAIN=1.88.0`) |
| Authoritative scope source | `docs/RUST_PORT_M4_AUTH_PLAN.md` §9 (M4.8 workstream) + `docs/RUST_PORT_M4_AUTH_SCHEMA.md` §10–§11 |
| Database changes | **None** — no migration created, executed, or modified; no database reset, recreation, or modification |

---

## 1. Executive summary

M4.8 converted the previously *documented-but-unexecuted* database integrity and index-coverage claims into execution-based evidence, without changing the database:

1. **Index audit executed against live PostgreSQL 18.6 at production-like data volumes** (400 users / 40 000 sessions / 40 000 refresh tokens in 2 000 families / 400 WS tickets / 600 single-use tokens): every authentication hot-path query is planner-proven to be index-driven. **No measured gap was found; no new index was needed.**
2. **The schema document's V1–V8 integrity invariants (§11, previously "expected invariants — none executed") were executed for the first time** and all pass on a freshly migrated database.
3. **Schema/migration shape is pinned by a regression test**: applied migrations are exactly `0001`–`0011`, all auth tables and their security-critical indexes exist, the `ws_tickets.role_code` CHECK exists, and the realtime high-water cursor is seeded.
4. The optional expired-token retention job (G-7 / Q-M4.3-a) remains **deferred to an explicit owner decision**, exactly as the plan §9.2 states; it was **not** implemented.

## 2. Authoritative M4.8 scope and source

From `docs/RUST_PORT_M4_AUTH_PLAN.md` §9 (verbatim intent):

1. *Index audit*: confirm the existing indexes cover the auth query paths (verified for sessions/refresh/WS; add only if a measured gap appears).
2. *Optional retention job for expired tokens (G-7)* — owner decision; no schema change required (expiry columns/indexes exist).
3. *Migration risks documented without execution* (schema doc §9/§12): any future auth DDL would be `0012_*` via the existing SQLx migrator.
4. *No database reset, recreation, or modification* in M4 hardening.

Supporting source: `docs/RUST_PORT_M4_AUTH_SCHEMA.md` §10 (migration ownership: advisory lock `884210001`, `_sqlx_migrations`, Flyway V1–V3 adoption, versions `0001`–`0011`) and §11 (V1–V8 invariant query templates, marked "none executed"). Scope items 2 and 3 are documentation/decision items; item 2 explicitly requires an owner decision that has not been given, so it is recorded as deferred rather than guessed or implemented.

## 3. Original implementation audit (what existed before M4.8)

- Migrations `0001`–`0011` define the full schema; the auth subset is `users`, `staff`, `roles`, `permissions`, `role_permissions`, `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, `ws_tickets` (+ `addresses`).
- Security-critical uniqueness/indexes (from `0001`): `users.email UNIQUE`, `user_sessions` PK + `idx_user_sessions_user_revoked (user_id, revoked_at)`, `refresh_tokens.token_hash UNIQUE` + `idx_refresh_tokens_family` + `idx_refresh_tokens_expires`, `email_verification_tokens.token_hash UNIQUE`, `password_reset_tokens.token_hash UNIQUE`, `ws_tickets` PK (`ticket_hash`) + `idx_ws_tickets_unconsumed_expires` (partial), `roles.code UNIQUE`, `permissions.code UNIQUE`, `role_permissions` PK `(role_id, permission_id)`.
- Seed (`0002`): 3 roles, 22 permissions, 33 role-grants (7 CUSTOMER + 4 KITCHEN_STAFF + 22 OWNER via `CROSS JOIN`).
- The migrator (`pizzora-db/src/migrator.rs`) applies versions under advisory lock `884210001` with Flyway V1–V3 byte-identity adoption.
- Prior tests proved behavior (M4.1–M4.7 suites) but no test pinned **index coverage** or executed the **integrity invariants**; the schema doc's invariants were documented as "none executed".

## 4. Requirements and implementation decisions

| Requirement (§9) | Decision |
|---|---|
| Index audit with measured evidence | A live-PG test seeds production-like volumes, runs `ANALYZE`, then asserts via `EXPLAIN` that each auth hot path uses its intended index (and never a Seq Scan on the auth tables). RBAC tables (3 roles / 33 grants) are asserted for index *presence* only — at that size a Seq Scan is cost-correct, so the contract is the index, not the plan shape. |
| Add an index only if a measured gap appears | At toy scale (1 200 rows) the planner seq-scans `refresh_tokens` for family revocation — measured, but **cost-correct** (a 10-page table), not a gap. At production-like scale (40 000 rows) every hot path is index-driven. **No gap → no index added, no migration created.** |
| Retention job (G-7) | Not implemented — plan §9.2 gates it on an owner decision (Q-M4.3-a). Recorded as deferred with the schema doc's candidate policy reference. |
| Migration risk documentation | Re-verified schema doc §10 (runner, advisory lock, adoption, protected legacy files); future auth DDL path documented as `0012_*` through the same runner. No migration executed anywhere (test databases are disposable clones created by the test harness). |
| Integrity invariants | Executed as the new live test's second case (V1–V8 below). |
| No DB reset/modification | The suite only ever touches disposable isolated test databases created from the ratified migrations; production data untouched; no DDL. |

## 5. Execution evidence — index coverage (EXPLAIN, live PG 18.6)

Measured at 40 000 `user_sessions` / 40 000 `refresh_tokens` (2 000 families × 20 generations) / 400 users:

| Hot path | Plan (measured) |
|---|---|
| `is_session_active` (every authenticated request) | `Index Scan using user_sessions_pkey` + `Index Scan using users_pkey` — **0.024 ms** |
| Refresh lookup (`FOR UPDATE OF rt, us`) | `Index Scan using refresh_tokens_token_hash_key` + `user_sessions_pkey` |
| WS-ticket consumption (M4.7 atomic UPDATE) | `Index Scan using ws_tickets_pkey` |
| Verification/reset token consumption | `email_verification_tokens_token_hash_key` index scan |
| Family revocation (reuse detection) | `Index Scan using idx_refresh_tokens_family` |
| User-session revocation (deactivation/reset) | `Bitmap Index Scan on idx_user_sessions_user_revoked` |
| Login/refresh role resolution | users PK/email-unique driven; no Seq Scan on `users` |

**Result: index coverage is complete; no index was added, removed, or modified.** The new test now pins these plans as a regression guard against future accidental index drops.

## 6. Execution evidence — integrity invariants (V-series, first execution)

All executed against a freshly migrated disposable database:

| Invariant | Result |
|---|---|
| V1 sessions→users anti-join | 0 orphans |
| V2 refresh→session anti-join | 0 orphans |
| V3 single active token per family | 0 violations |
| V4 token hashes are 64-char lowercase hex at rest | 0 violations |
| V5 ws_tickets→session anti-join | 0 orphans |
| V6 RBAC seed | 3 roles / 22 permissions / 33 grants; exact role codes; OWNER holds all 22 |
| V7 single-use consumption | atomic conditional UPDATE: first consume returns 1 row, replay returns 0 |
| V8 user FK inventory | exactly 19 FK constraints reference `users`; deletion cascades auth artifacts (no orphans possible) |

## 7. Schema/migration shape (pinned by test)

- `_sqlx_migrations` versions are exactly `[1..=11]` — the ratified set; nothing extra applied.
- All 11 auth tables exist; all security-critical indexes exist (names asserted).
- `ws_tickets.role_code` CHECK exists (unknown roles impossible at the storage layer).
- `event_stream_cursor` seeded with `last_seq = 0` on a fresh database.

## 8. Exact files changed

| File | Change |
|---|---|
| `rust/crates/pizzora-api/tests/pg18_m48_database_integrity.rs` | **New** — 3 live-PG tests: `pg18_m48_auth_index_coverage_and_hot_path_plans` (index existence + EXPLAIN plan assertions at seeded volume, with cascade cleanup), `pg18_m48_auth_integrity_invariants_v_series` (V1–V8), `pg18_m48_schema_shape_and_migration_history` (migration set, tables, indexes, CHECK, cursor). |
| `docs/RUST_PORT_M4_AUTH_PLAN.md` | §9 updated to executed status with report reference. |
| `docs/RUST_PORT_M4_8_REPORT.md` | **New** — this report. |

**No production source file changed in M4.8** (the audit found no defect requiring one). No migration files touched. No Ktor/Kotlin/Android files touched.

## 9. Database changes

**None.** No migration created, executed, or modified; no schema drift introduced; no database reset or recreation; production data untouched. Test databases are disposable isolated clones.

## 10. Security and correctness guarantees (now execution-pinned)

- Auth query performance paths cannot silently regress: index coverage for session checks, refresh rotation/reuse detection, WS-ticket consumption, verification/reset consumption, and revocation updates is test-enforced.
- Referential integrity of the auth graph (sessions→users, refresh→sessions, ws_tickets→sessions) is enforced by FKs and continuously re-provable in one query (0 orphans).
- The RBAC seed cannot drift silently (3/22/33 asserted, with exact role codes).
- Token-at-rest hashing (`sha256_hex`, 64-hex) has a drift tripwire; the application-level guarantee was already execution-proven in M4.3/M4.7.
- Single-use consumption semantics are proven at the database-contract level (first-consume-wins, replay-no-op).
- Migration history is pinned to the ratified `0001`–`0011` set.

## 11. Test commands and results (Rust 1.88)

| Command | Environment | Result |
|---|---|---|
| `cargo fmt --all -- --check` | — | exit 0 |
| `cargo clippy --workspace --all-targets` | — | 0 warnings |
| `cargo test --workspace` (hermetic) | — | **111 passed / 0 failed / 44 ignored** |
| `cargo test -p pizzora-api --test pg18_m48_database_integrity -- --ignored --test-threads=1` | disposable PG 18.6 (`DATABASE_URL`/`TEST_POSTGRES_URL`) | **3 passed / 0 failed** (`pg18_m48_auth_index_coverage_and_hot_path_plans`, `pg18_m48_auth_integrity_invariants_v_series`, `pg18_m48_schema_shape_and_migration_history`) |
| `cargo test --workspace --no-fail-fast -- --ignored --test-threads=1` (combined M4.7+M4.8 full live matrix) | disposable PG 18.6 | **44 passed / 0 failed** (includes all 5 M4.7 WS tests, 3 M4.8 tests, and the full auth/RBAC/session/payments/realtime regression) |

## 12. Known limitations and deferred follow-ups

- **Expired-token retention job (G-7 / Q-M4.3-a)** — deferred to the owner decision already recorded in §14 of the master plan. No schema change is needed if approved (expiry columns/indexes exist); candidate policy documented in the schema doc.
- Index-coverage assertions use planner output; a future PostgreSQL major upgrade could change plan shapes (e.g., index-only scans naming different nodes). The test asserts the load-bearing properties (index used / no Seq Scan on the auth tables) rather than exact plan text, minimizing false alarms.
- The RBAC plan-shape check is intentionally limited to index presence (3-row tables; Seq Scan is optimal there).
- M4.9 remains future work (full verification matrix, cross-runtime compatibility closeout, and the payments-suite shared-DB isolation fix).

## 13. Relevant commits

| Commit | Subject |
|---|---|
| `test(m4.8)` | test(m4.8): add auth index coverage, integrity invariants and schema shape live matrix (hash in final combined report) |
| `docs(m4)` | docs(m4): add M4.7 and M4.8 milestone reports and update master plan (hash in final combined report) |

## 14. Final milestone verdict

**COMPLETE — AWAITING OWNER ACCEPTANCE.** The authoritative §9 scope is fully executed (index audit with measured evidence, integrity invariants executed, migration-risk documentation verified, retention job correctly deferred to the owner, zero database modification). Explicit owner acceptance has not been given and is not self-declared.
