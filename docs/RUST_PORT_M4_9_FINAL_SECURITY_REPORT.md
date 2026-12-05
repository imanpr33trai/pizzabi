# PIZZORA — M4.9 Final Report: Rust Backend Security Verification and Test Infrastructure Hardening

| Field | Value |
|---|---|
| Milestone | **M4.9 — Final Rust Backend Security Verification and Test Infrastructure Hardening** |
| Branch | `rust-m4-auth` (Rust backend only; no Ktor/Kotlin/Android/client files inspected, modified, migrated, or tested) |
| Status | **COMPLETE — AWAITING OWNER ACCEPTANCE** |
| Rust | 1.88 (`RUSTUP_TOOLCHAIN=1.88.0`) |
| PostgreSQL | 18.6, disposable isolated containers/databases only |
| Starting commit | `6ecedba` |
| Scope source | Owner task brief (M4.9, Phases 0–9) + `docs/RUST_PORT_M4_AUTH_PLAN.md` §10, interpreted as Rust-backend-only |
| Database changes | **None** — no migration, schema change, reset, or production-data modification |

---

## A. Executive summary

**Overall verdict: COMPLETE — AWAITING OWNER ACCEPTANCE.**

M4.9 closed the Rust backend security programme by (1) executing the complete security regression matrix against live PostgreSQL, (2) reproducing and root-causing the payments suite's shared-database flake and replacing shared state with deterministic per-test databases, (3) adding the missing cross-cutting tests for database-outage fail-closed behaviour and revocation across HTTP, refresh, and live WebSocket channels, and (4) auditing the remaining reliability boundaries.

Key outcomes:

- **All 47 live PostgreSQL integration tests pass (47/0)** in one serial full-workspace matrix, including the 3 new M4.9 tests, all 8 WebSocket tests, all 17 auth/RBAC/API contract tests, both payments suites, all 3 M4.8 database-integrity tests, and all 4 worker tests.
- **Payments flake is fixed at the root cause**: the retry test left two PENDING gateway outbox events in the shared database; the capture test's global claim then observed `3` gateway orders instead of `1`. The earlier cross-suite attribution was wrong. Each payments test now runs in its own disposable database; **10/10 repeated full payments-suite runs passed (20/20 test executions)**.
- **Database outage behaviour is now execution-proven**: bearer authentication, refresh rotation, and RBAC permission lookup all fail closed with a generic `500 INTERNAL_ERROR` (no SQL/schema disclosure), and all paths recover; a failed refresh rotation does not consume the token.
- **Cross-channel revocation is execution-proven**: logout and password reset simultaneously invalidate protected HTTP access, refresh tokens, and live WebSocket connections (within the M4.7 bounded heartbeat interval, not immediate).
- No production source change was required for M4.9. No migration or schema change was made.
- No genuine unresolved Rust security defect was found. Remaining items are accepted design bounds or owner-decision/ops follow-ups (§H).

**Important limitations:** live-connection revocation remains bounded by the heartbeat interval (20 s default; explicitly not immediate); the expired-token retention job remains an owner decision; WebSocket graceful-shutdown drain remains an explicit ops follow-up rather than a security blocker; Ktor/Android/cross-runtime verification is out of the strict Rust-only M4.9 scope.

---

## B. Security matrix (M4.1–M4.8 areas)

Legend: **PASS** = execution-proven; **FAIL** = reproducible defect; **NOT VERIFIED** = insufficient execution evidence; **DEFERRED** = accepted follow-up/out-of-scope record.

| # | Area / invariant | Existing implementation | Verification method (actual execution) | Result | Deferred notes |
|---|---|---|---|---|---|
| 1 | JWT: HS256 only; issuer required; claims `iss/sub/sid/jti/role/iat/exp`; UUID/role/jti validation; zero leeway; expiry boundary | Custom HS256 provider, issuer `pizzora-api`, `leeway = 0`, `validate_exp` | `pizzora-auth` unit tests: valid round-trip, wrong secret, algorithm substitution, malformed/missing claims, invalid UUID/role types, expired tokens, wrong issuer, Ktor claim shape; config tests | **PASS** | Audience claim remains intentionally absent (Q-M4.1-b); Ktor fixture coverage is historical, not new M4.9 work |
| 2 | Session: existence + ownership + active user checked on every protected request; revocation enforced | `AuthorizationService::is_session_active` joins `user_sessions` and `users` | `pg18_auth_rbac_profile_and_addresses_matrix` (logout → `401 SESSION_REVOKED`), refresh lifecycle, role-staleness matrix, new M4.9 logout/reset chains | **PASS** | Access-token role staleness ≤900 s is accepted M4.5 policy |
| 3 | JWT/session secret handling: production validation, Debug redaction, no token/secret leakage | `JwtTokenProvider`; `AppConfig` zeroizing secrets and `[REDACTED]` Debug | `pizzora-config` tests (missing/short/placeholder JWT rejected; Debug redaction); JWT error/Debug tests | **PASS** | — |
| 4 | Passwords: Argon2id, random salt, PHC parsing, hostile parameter bounds, malformed hashes, dummy verification, raw UTF-8, reset semantics | Argon2id PHC; resource guard; dummy verify for unknown accounts | `pizzora-auth` password unit matrix + Ktor-generated PHC fixtures; password-reset live matrix; M4.9 reset chain | **PASS** | Optional rehash-on-login remains deferred (accepted) |
| 5 | Refresh: CSPRNG entropy, hash-only persistence, rotation, reuse detection, family/session revocation, concurrency, rollback, expiry | DB-authoritative refresh tokens (`token_hash` unique, family id, revoked/rotated timestamps) | 6 live refresh matrices: lifecycle, invalid/expired, same-token concurrent single winner, independent-family isolation, lock-timeout rollback; M4.9 outage refresh | **PASS** | Expired-row retention deferred (Q-M4.3-a) |
| 6 | Recovery: verification/reset one-time use, replay/concurrency, expiry, enumeration parity, rate limits, outbox, unverified account | Sealed email outbox; hashed single-use tokens; session revocation on reset | `pg18_email_verification_consume_once_lifecycle_and_enumeration_parity`, `pg18_password_reset_one_time_concurrent_and_revokes_sessions_without_verifying`, rate-limit matrix, workers outbox crash/rotation tests; M4.9 reset chain | **PASS** | Rust sealed outbox remains authoritative per OD-15; Ktor delivery not implemented |
| 7 | RBAC: privilege escalation, staff lifecycle, last active owner, IDOR, staleness, refresh-time DB role reread, cache, ownership, `/metrics`, fail closed | JWT role + DB RBAC; advisory-lock last-owner guard; 300 s permission cache; DB is authority | `pg18_m45_privilege_escalation...`, `pg18_m45_idor...`, `pg18_m45_role_change...`, `pg18_m46_last_owner...`, API boundary matrix; M4.9 RBAC-outage test | **PASS** | Q-M4.5-a–d retained policies; cache TTL 300 s |
| 8 | API boundary: invalid UUID/JSON/fields, anonymous/unauthenticated, missing permissions, ownership, internal routes, error disclosure, parameterized SQL, secret redaction | `ValidatedJson`, `ApiError` stable codes, UUID extractors, router boundaries | `pg18_m46_request_validation_anonymous_and_internal_boundaries`, middleware/body-limit unit tests, M4.9 generic-500 assertions | **PASS** | Query-string error-shape inconsistency remains low-risk deferred (M4.6 note) |
| 9 | WebSocket: ticket entropy/hash-only, expiry, atomic consumption, replay, concurrency, cross-instance, session revocation, deactivation, DB fail-closed, RBAC isolation, reconnection, cleanup | PG-authoritative `ws_tickets`; atomic conditional update; heartbeat revalidation | All 8 `pg18_realtime_ws` tests; M4.9 logout/reset live-socket chains | **PASS** | Revocation detection bounded by heartbeat (20 s default), not immediate — accepted M4.7 design |
| 10 | Database integrity: FK integrity, token hash format, family invariants, RBAC seed, single-use consumption, migration history, indexes, CHECK constraints | SQLx migrations `0001`–`0011`; FKs/CHECKs/indexes | M4.8 `pg18_m48_*` 3 tests (V1–V8, EXPLAIN index coverage, migration shape) | **PASS** | No unnecessary index/migration added (M4.8 decision preserved) |
| 11 | Payments security/idempotency: webhook replay, capture mismatch, late capture, refund retry, receipt idempotency, state transitions | Payment/outbox transactional services; per-test isolated DBs (M4.9) | `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation`, `pg18_concurrent_retry_receipt_idempotency_and_conflicts` ×10 full-suite runs | **PASS** | Shared-DB flake eliminated; live suite requires DB-creation privilege |
| 12 | Cross-cutting database outage: authentication/authz fail closed and recover; no partial refresh consumption | `AuthError`/`Sqlx` → generic `500 INTERNAL_ERROR`; refresh transaction rollback | New M4.9 `pg18_m49_database_failure_fails_closed_and_recovers` | **PASS** | Requires superuser/owner for `ALTER DATABASE ALLOW_CONNECTIONS` in the disposable test DB |

No area is classified **FAIL** or **NOT VERIFIED** within the Rust backend scope. Android/Ktor/cross-runtime rows from the historical §10 plan are **DEFERRED/out of M4.9 scope** by the owner's strict Rust-only instruction; no such work was performed.

---

## C. Payments test isolation

### C.1 Original symptom

Full live-workspace runs intermittently failed:

```
pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation ... FAILED
  left: 3
 right: 1
```

at `assert_eq!(gateway.created_orders().len(), 1)`. The test passed in isolation and in later reruns, which had been attributed to unrelated API-suite outbox rows in the shared `TEST_POSTGRES_URL` database.

### C.2 Reproduction (root cause demonstrated)

Against a freshly migrated disposable database:

1. First full payments suite run: **2 passed / 0 failed** (capture binary ran before the retry binary).
2. Second full payments suite run, no cleanup: capture test failed with **`left: 3, right: 1`**.

This reproduces the exact historical symptom deterministically without any other crate running.

### C.3 Root cause

- `seed_pending_razorpay_order` inserts a PENDING `PAYMENT_GATEWAY_ORDER_REQUESTED` outbox row.
- `pg18_concurrent_retry_receipt_idempotency_and_conflicts` seeds **two** such orders and never dispatches their outbox events.
- `pg18_verify_concurrent_webhook_mismatch_late_capture_and_reconciliation` calls `dispatch_all_pending_payment_outbox`, which uses `claim_payment_events(20, 30)` and claims **all** pending payment events in the shared database.
- On the next run it therefore dispatches the two leftovers plus its own event, creating 3 gateway orders and tripping `3 != 1`.

The earlier "API suite pollution" hypothesis was **incorrect**: the API and worker suites already use isolated databases. The pollution is intra-payments and persists across runs in the shared configured database. Distinct row IDs cannot help because claims and reconciliation are intentionally global.

### C.4 Fix

`rust/crates/pizzora-payments/tests/common/mod.rs::setup_pool` now creates a disposable `pizzora_pay_it_<12 hex>` database per live test, mirroring the proven API/worker pattern:

- terminate/drop leftover `pizzora_pay_it_%` databases from prior runs;
- create a fresh uniquely named database;
- run the locked Flyway→SQLx handoff migrations;
- return a pool bound only to that database.

No production payment behavior changed; no test was disabled, ignored, weakened, or delayed; no sleeps or error suppression were added.

### C.5 Repeated execution evidence

| Run | Capture test | Retry test | Result |
|---|---|---|---|
| 1–5 (pre-report verification) | pass | pass | 5/5 runs, 10/10 tests |
| 6–10 (post-full-matrix verification) | pass | pass | 5/5 runs, 10/10 tests |

**Total: 10 consecutive full payments-suite runs, 20/20 test executions passed, 0 failed.** The full workspace live matrix also passed 47/47 with both payments tests included.

### C.6 Remaining limitations

- The live payments suite requires the configured PostgreSQL role to have `CREATEDB` (same as the API/worker suites).
- Live integration suites run serially (`--test-threads=1`; cargo executes test binaries sequentially); per-database isolation removes cross-suite state dependencies, not the serial execution convention.
- Leftover `pizzora_pay_it_%` databases are cleaned at the start of the next run (same lifecycle as `pizzora_it_%`).

---

## D. Cross-cutting regression evidence (M4.9 additions)

### D.1 New tests (`pg18_m49_cross_cutting.rs`, 3 passed / 0 failed)

1. **`pg18_m49_database_failure_fails_closed_and_recovers`**
   - Disables connections to the isolated database and terminates pooled backends.
   - Protected bearer request and refresh rotation both return `500 INTERNAL_ERROR` with the generic message; no SQL/schema/table names leak.
   - Re-enables connections: `/me` recovers; the same refresh token still rotates successfully (failed rotation did not consume state).
   - Makes `role_permissions` unavailable while session state remains reachable; KDS request returns generic `500` (RBAC fails closed); restoring the table recovers to `200`.
2. **`pg18_m49_logout_revocation_enforced_across_http_refresh_and_ws`**
   - Login → WS ticket → live connection → logout.
   - Protected HTTP becomes `401 SESSION_REVOKED`; refresh becomes `401`; live WebSocket closes within the bounded heartbeat window; hub count returns to baseline.
3. **`pg18_m49_password_reset_revokes_http_refresh_and_live_ws`**
   - Login + live WS → forgot/reset password.
   - Old access token `401 SESSION_REVOKED`; old refresh `401`; live WS closes; old password login rejected; new password login succeeds.

### D.2 Existing cross-cutting coverage executed in the full matrix

| Chain | Existing evidence | Result |
|---|---|---|
| Login → session revocation → protected API | `pg18_auth_rbac_profile_and_addresses_matrix` (logout → `SESSION_REVOKED`), new logout chain | PASS |
| Refresh reuse → family/session revocation → protected API | `pg18_refresh_rotation_reuse_and_family_revocation_lifecycle` (all family tokens + access tokens rejected) | PASS |
| Password reset → old session/refresh rejection | `pg18_password_reset_one_time_concurrent...`, new reset chain | PASS |
| Account deactivation → API/WS rejection | `pg18_m45_role_change...` (API `SESSION_REVOKED`), `pg18_ws_m47_active_connection...` (WS close, login `ACCOUNT_DISABLED`, mint `401`) | PASS |
| Role downgrade → refresh reread + WS reconnect heal | `pg18_m45_role_change...`, `pg18_ws_m47_rbac_room_isolation_role_heal...` | PASS |
| Concurrent token consumption | refresh single-winner, WS ticket single-winner, reset single-winner, verification single-use | PASS |
| Database outage during auth/authz | new M4.9 outage test | PASS |
| WS revocation detection / cleanup | `pg18_ws_m47_active_connection...`, M4.9 logout/reset chains | PASS |
| Payments webhook replay/idempotency | `pg18_http_contracts` duplicate webhook replay; payments retry/reconciliation suites ×10 | PASS |
| Last-owner protection under concurrency | `pg18_m46_last_owner_deactivation_demotion_concurrency_and_recovery` | PASS |

---

## E. Files changed

| File | Change | Reason |
|---|---|---|
| `rust/crates/pizzora-payments/tests/common/mod.rs` | Per-test disposable `pizzora_pay_it_*` database setup | Root-cause fix for the reproduced shared-database outbox pollution |
| `rust/crates/pizzora-api/tests/pg18_m49_cross_cutting.rs` | **New** 3-test live matrix | Database-outage fail-closed/recovery; logout and password-reset revocation across HTTP/refresh/WS |
| `docs/RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md` | **New** | This report |
| `docs/RUST_PORT_M4_AUTH_PLAN.md` | M4.9 execution record and final status | Phase 7 requirement |

**No production source file changed.** No Ktor/Kotlin/Android file changed. No migration file changed.

---

## F. Database changes

**None.**

- No migration was created, modified, or executed.
- No schema, index, constraint, seed, or production database was changed.
- All live tests ran against disposable, per-test isolated PostgreSQL 18.6 databases created from the ratified migrations.
- The outage test's `ALTER DATABASE ... ALLOW_CONNECTIONS` and table-rename injections were performed only inside its disposable isolated database and were restored; they are test mechanics, not schema changes.

---

## G. Verification

Environment: `RUSTUP_TOOLCHAIN=1.88.0`; PostgreSQL 18.6 container `pizzabi-m49-pg` on `127.0.0.1:15436`, database `pizzabi_m2_verify`, disposable test data. Credentials were supplied via `DATABASE_URL`/`TEST_POSTGRES_URL` from a `0600` file outside the repository.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0) |
| `cargo clippy --workspace --all-targets` | **0 warnings / 0 errors** |
| `cargo test --workspace` (hermetic) | **111 passed / 0 failed / 47 ignored** |
| `cargo test --workspace --no-fail-fast -- --ignored --test-threads=1` (full live matrix) | **47 passed / 0 failed / 0 ignored** |
| `cargo test -p pizzora-api --test pg18_http_contracts -- --ignored --test-threads=1` | **17 passed / 0 failed** |
| `cargo test -p pizzora-api --test pg18_realtime_ws -- --ignored --test-threads=1` | **8 passed / 0 failed** |
| `cargo test -p pizzora-api --test pg18_m48_database_integrity -- --ignored --test-threads=1` | **3 passed / 0 failed** |
| `cargo test -p pizzora-api --test pg18_m49_cross_cutting -- --ignored --test-threads=1` | **3 passed / 0 failed** |
| `cargo test -p pizzora-auth --lib -- --ignored` | **1 passed / 0 failed** (live integration; unit suite also green) |
| `cargo test -p pizzora-payments -- --ignored --test-threads=1` (repeated 10×) | **20/20 test executions passed, 0 failed** |
| `cargo test -p pizzora-workers --test pg18_workers -- --ignored --test-threads=1` (in full matrix) | **4 passed / 0 failed** |

### G.1 Full live matrix breakdown

| Suite / binary | Passed | Failed |
|---|---|---|
| `pg18_http_contracts` (auth, refresh, recovery, RBAC, API boundary) | 17 | 0 |
| `pg18_realtime_ws` (WebSocket regression + M4.7) | 8 | 0 |
| `pg18_m48_database_integrity` | 3 | 0 |
| `pg18_m49_cross_cutting` | 3 | 0 |
| `pg18_phase8_reorder` | 6 | 0 |
| `pizzora-auth` live integration | 1 | 0 |
| `pizzora-db` ignored unit tests | 3 | 0 |
| `pizzora-payments` capture + retry | 2 | 0 |
| `pizzora-workers` | 4 | 0 |
| **Total** | **47** | **0** |

### G.2 Failure history

- Pre-fix payments flake was reproduced exactly (run 1 pass; run 2 `left: 3, right: 1`). After the isolation fix, 10 consecutive full payments-suite runs passed.
- No failures occurred in the final full live matrix, hermetic suite, WebSocket suite, auth/RBAC suites, or M4.9 suite.
- No test was rerun selectively to hide a failure in the final evidence set; all 47 live tests were executed in one matrix run.

---

## H. Deferred work

### Accepted follow-up items

- **Expired-token retention job (Q-M4.3-a / G-7)** — still owner-decision-gated; no schema change required if approved. Not implemented in M4.9.
- **Bounded WebSocket revocation** — detection is ≤ heartbeat interval (20 s default), not immediate; accepted M4.7 design and explicitly preserved.
- **WebSocket graceful-shutdown drain** — axum graceful shutdown stops accepting and drains HTTP, but live sockets have no explicit shutdown broadcast; process teardown remains the effective bound. This is an availability/ops follow-up, not a security or correctness blocker (DB state remains authoritative; sockets die with the process).
- **Ktor/Android/cross-runtime compatibility** — outside the strict Rust-only M4.9 scope; historical records and the frozen Ktor path are preserved without new implementation or testing.

### Non-blocking limitations

- Live integration tests require a disposable PostgreSQL with `CREATEDB` and run serially; this is the established harness convention.
- Revocation-of-live-connection latency is bounded, not zero (documented above).
- Payments isolation depends on the test role's database-creation privilege; production payment code is unchanged.

### Genuine unresolved defects

**None identified in the Rust backend within M4.9 scope.**

---

## I. Git evidence

| Item | Value |
|---|---|
| Branch | `rust-m4-auth` |
| Starting commit | `6ecedba` (`docs(m4): add M4.7 and M4.8 milestone reports and update master plan`) |
| Payments isolation fix | `84d8c30` — `test(m4.9): isolate payments suites in disposable databases` |
| M4.9 cross-cutting tests | `1e9355b` — `test(m4.9): add cross-cutting database outage and revocation regressions` |
| Report + plan commit | The commit containing this report (`docs(m4.9): add final security report and update master plan`); exact hash recorded in the final execution report and push output |
| Push command | `git push origin rust-m4-auth` |
| Push result | Fast-forward push of `rust-m4-auth`; Git-confirmed output and post-push synchronization are recorded in the final execution report |
| Working tree | Clean tracked tree; all 19 pre-existing untracked paths preserved |

No force-push, history rewrite, `git reset --hard`, `git clean`, unrelated file deletion, deployment, production-data change, or other-branch push was performed.

---

## J. Final verdict

**COMPLETE — AWAITING OWNER ACCEPTANCE.**

The Rust backend security matrix is execution-proven, the payments test-isolation defect is root-caused and fixed with repeated evidence, the missing cross-cutting outage/revocation tests are added and green, the final report and master plan are updated, and the verified branch is ready for owner review. M4.9 is **not** self-declared owner-accepted.

Historical acceptance note: M4.1–M4.5 are recorded **OWNER ACCEPTED** in the master plan. M4.6–M4.8 implementation/reporting is complete; the M4.9 task brief refers to M4.1–M4.8 as previously accepted, but this report does not rewrite their historical acceptance records (M4.7 and M4.8 reports remain explicitly "AWAITING OWNER ACCEPTANCE"). M4.9 alone is the milestone awaiting acceptance here.
