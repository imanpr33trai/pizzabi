# Independent Review — RT-01 / API-01 / API-02 Remediation (Session 3 deliverable)

- **Reviewer:** Agent B / Session 2 (w1:pT), sole independent reviewer for this remediation
- **Review date:** 2026-12-07 (Phase 1: source/diff review + hermetic reproduction; Phase 2: live verification on the orchestrator-granted DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; reviewer made no commits)
- **Documents reviewed:** `docs/RUST_BEST_PRACTICES_REMEDIATION.md`, `docs/RUST_BEST_PRACTICES_ISSUES.md` (RT-01/API-01/API-02 findings at lines 55-103)
- **Code reviewed (full current diffs):** `src/routes/realtime.rs`, `src/middleware.rs`, `src/router.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`, `pizzora-config/src/lib.rs`; plus `src/services/realtime.rs` (replay semantics), `src/metrics.rs` (label paths) as related production code.
- **Prior verdict preserved:** M5-T01 review verdict `ACCEPT` stands; this assignment does not reopen T01. No roadmap task started; no implementation or roadmap file modified by this review.

## Verdict

**ACCEPT (final, after live verification on the orchestrator-granted DB slot).** All Phase-1 hermetic checks passed (independently reproduced: RT-01 policy tests 4/0, API-01 regression 1/0, API-02 API tests 5/0 + config tests 4/0, fmt exit 0, clippy exit 0, fresh full workspace **155 passed / 0 failed / 54 ignored across 37 groups** exit 0), and in Phase 2 this reviewer independently executed both full live suites on the authorized loopback disposable PostgreSQL 18.7 cluster: **`pg18_realtime_ws` 10 passed / 0 failed** (including both RT-01 regressions) and **`pg18_http_contracts` 17 passed / 0 failed** (including `pg18_rate_limiting_enforced_on_credential_and_email_routes`) — 27/0 total, reproducing Session 3's reported results. Cleanup verified: the single new leftover from this run (`pizzora_it_26a201565c7e`) was dropped by exact name; final inventory shows 0 `pizzora_it_%` databases, `pizzora_admin` intact, SUPERUSER role `pizzora_it_admin` intact. Findings **REM-F01..F03 remain visible below and are not waived** (P3 hardening/documentation observations, non-blocking); no P0/P1/P2 defect was found. Independent review acceptance ≠ owner acceptance (not separately recorded).

**Phase 1 verdict at the time (superseded):** ACCEPT WITH LIMITATIONS — live tests not yet executed.

## Phase 2 — live verification evidence (executed by this reviewer on the granted slot)

Pre-flight checks confirmed the granted baseline: no active cargo/rustc processes, `pg_stat_activity` showed no other session on `pizzora_admin`/`pizzora_it_%`, zero `pizzora_it_%` databases, `pizzora_admin` present, `pizzora_it_admin` SUPERUSER. Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin`, admin DB `pizzora_admin`; branch `rust-m4-auth`, HEAD `920f9418` unchanged.

| # | Exact command (run from `/workspace/pizzabi/rust`) | Result |
|---|---|---|
| 1 | `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_realtime_ws --all-features --locked -- --ignored --test-threads=1` | **10 passed / 0 failed / 0 ignored**, exit 0, 12.88s — all ten tests individually `ok`, including `pg18_ws_replay_beyond_legacy_ten_page_limit_delivers_entire_backlog` and `pg18_ws_replay_sparse_authorized_backlog_scans_beyond_ten_thousand_rows` (the two RT-01 regressions) |
| 2 | `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_http_contracts --all-features --locked -- --ignored --test-threads=1` | **17 passed / 0 failed / 0 ignored**, exit 0, 67.57s — all seventeen tests individually `ok`, including `pg18_rate_limiting_enforced_on_credential_and_email_routes` |

Cleanup evidence (exact database names, no broad cleanup, no role changes):
- Slot baseline was empty; after both suites the only leftover was `pizzora_it_26a201565c7e` (created by this run).
- This reviewer dropped exactly that one identified leftover: `DROP DATABASE "pizzora_it_26a201565c7e"` (after terminating 0 backends). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = 0; `pg_roles`: `pizzora_it_admin` present, `rolsuper=t`.

Resolution of the Phase-1 not-verified list: **NV-01 VERIFIED** (both RT-01 live regressions passed within the 10/0 suite run), **NV-02 VERIFIED** (pg18_realtime_ws 10/0 and pg18_http_contracts 17/0 reproduced). **NV-03 remains documentary** (Session 3's own earlier cleanup claims — this reviewer performed and recorded its own independent cleanup instead, above).

## Phase-1 commands and results (all executed by this reviewer, hermetic only)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0, no diagnostics |
| `cargo test -p pizzora-api --lib ws_replay_policy --all-features --locked` | **4 passed / 0 failed** (13 filtered) |
| `cargo test -p pizzora-api --lib client_ip --all-features --locked` | **5 passed / 0 failed** (12 filtered) |
| `cargo test -p pizzora-api --lib http_metrics_unmatched --all-features --locked` | **1 passed / 0 failed** (16 filtered), 5.07s |
| `cargo test -p pizzora-config trusted_proxy --all-features --locked` | **4 passed / 0 failed** (6 filtered) |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 54 ignored across 37 groups**, exit 0 (reviewer tallied the raw output: passes sum to 155, ignored to 54, 37 result groups) |
| `git status -- '**/Cargo.toml' '**/Cargo.lock'` | empty — no dependency/manifest change, confirming "no new dependency" |

## RT-01 — WebSocket replay no longer silently truncates (verified at source + hermetic tests)

- **Paging:** `handle_ws_connection` now loops until `has_more == false` instead of `for page_idx in 0..10` (`routes/realtime.rs:125-161`). `MAX_WS_REPLAY_PAGES = 100` (`:20`) bounds a handshake to 100 pages × 1,000 scanned rows = 100,000 rows / 10,000 matched events max; frames are streamed page-by-page (≤100 events per frame), so memory is bounded.
- **Termination guarantee (independently checked in the service):** `replay_events` advances `cursor_seq = stream_seq` for **every scanned row, matched or not** (`services/realtime.rs:352`), returns `has_more = cursor_seq < global_high_water` and `server_high_water_seq = cursor_seq` when more remains (`:412-421`). The handler feeds `page_since = replay.server_high_water_seq`, so the cursor strictly advances even with zero authorized events — no infinite loop, and the sparse-authorization case pages correctly.
- **Budget-exhausted behavior:** `ws_replay_action` (`realtime.rs:41-49`) returns `Truncated` only when `has_more && pages_fetched >= MAX_WS_REPLAY_PAGES`; `CaughtUp` takes precedence at the boundary (`(100, false) == CaughtUp` — pinned by test). On `Truncated` the handler logs a warning, sends a **POLICY (1008) close frame** with the resumable-reconnect reason, and `return`s **before** `register_session` (`:166-187` vs registration at `:206`) — a truncated client can **never** register as caught up. Verified by reading the full control flow.
- **Resumability / no skip-dup-reorder:** the existing `since_seq` contract uses `stream_seq > $1` (strictly greater, `services/realtime.rs:326`), so reconnecting from the highest received `server_high_water_seq` neither repeats nor skips events; each attempt advances up to 100 pages, so reconnects converge. First frame still carries `resumed_from_seq` (`pages_fetched == 1`). The HTTP replay endpoint is unchanged (single-page resumable contract, `routes/realtime.rs:63-72`).
- **Failure behavior:** replay service error → close + return (pre-existing); truncated → warn + 1008 close (fail-closed, no live registration).
- **Four hermetic policy tests** (`unit_tests.rs:1015-1071`) executed by me (4/0): caught-up only when no backlog, continue while budget remains, truncate only when exhausted with backlog, and a 12-page simulation proving paging beyond the legacy ten-page bound ends `CaughtUp`. These test the real production policy function, not a copy.
- **Two live regressions** (`tests/pg18_realtime_ws.rs:1295-1454`) read in full: 1,150 authorized events (12 pages) asserting exact ordered `baseline+1..=final` delivery and live registration only after complete replay; 10,050 rows with exactly 12 authorized events (`i % 900 = 0 OR i = 10050`) including one beyond the legacy 10,000-row scan limit, asserting exactly those 12 arrive before live registration. The collection helper fails fast on the original silent-truncation signature (`connected_session_count() == 0` asserted before each frame), asserts strict high-water progress, and has a 90 s timeout. **Independently executed live in Phase 2 — both passed** (within the full `pg18_realtime_ws` 10/0 run).

## API-01 — Unmatched paths bounded to `{unmatched}` (verified at source + executed regression)

- `metrics_and_logging_middleware` now records `metric_route = matched_route.as_deref().unwrap_or("{unmatched}")` (`middleware.rs:238-242`); logs still carry the concrete request path via `log_route` (`:248-256`), and the health-live log exclusion follows the log route, not the metric label.
- **Every other metric-label path checked:** `metrics.rs` `record_request` feeds `route_counts: BTreeMap<(method, route, status)>` and `route_duration_secs: BTreeMap<(method, route)>` (`metrics.rs:22-23,52`) — both are now bounded (finite route templates plus one `{unmatched}` series; methods and u16 statuses bounded). `record_request` has no other caller (grep), and `render_prometheus` escapes labels (`:213`). No residual unbounded-cardinality label path found; no lossy eviction cap was introduced, per the issue's recommendation.
- **Thirty-distinct-404 regression executed by me** (`unit_tests.rs:1074-1157`): real router + `render_prometheus`; asserts no raw unmatched path leaks, exactly two route-count series (health template + `{unmatched}`), all thirty 404s aggregated under `route="{unmatched}",status="404"` with count 30, and two health requests under `route="/api/v1/health/live",status="200"` with count 2. Result: 1/0.

## API-02 — Forwarding headers require explicit trusted-proxy policy (verified at source + executed tests)

- **Parsing/boundaries** (`pizzora-config/src/lib.rs`): `TrustedProxy::parse` accepts exact IPv4/IPv6 or CIDR; prefix must parse as u8 and be ≤32 (v4) / ≤128 (v6); anything else → `ConfigError::InvalidValue { var: "TRUSTED_PROXY_IPS" }` at config load (startup rejection). `contains` uses std integer masks with strict family isolation (v4 entries never match v6 addresses and vice versa, including `/0`). CSV parsing trims entries and skips empties; **default is empty** — no catch-all range is introduced anywhere; `0.0.0.0/0`/`::/0` only take effect if an operator explicitly configures them (remediation doc §3 warns against). Four config tests executed (4/0): exact/CIDR matching incl. family isolation, zero-prefix, invalid rejection (`10.0.0.0/33`, `fd00::/129`, `10.0.0.0/x`, `10.0.0.0/8/4`, `/8`, `10.0.0.0/-1`, `not-an-ip`), and empty-default/CSV wiring incl. `AppConfig::from_env_map` rejection.
- **Extraction** (`middleware.rs:268-320`): missing `ConnectInfo<SocketAddr>` → `"unknown"` (headers alone never trusted); untrusted immediate peer → socket IP, headers ignored (direct-spoofing closed); trusted peer → **rightmost-untrusted-hop** walk over trimmed, non-empty XFF hops in reverse (leftmost attacker-prepended values are never selected; an unparsable hop is untrusted and terminates the walk); if no untrusted hop → `X-Real-IP` (trimmed, non-empty) behind the trusted peer only; final fallback socket IP. `correlation_id_middleware` now takes `State(AppState)` and the router registers it with `from_fn_with_state` (`router.rs:320-326`); `x-request-id` echo preserved (integration test). Rate-limit identity flows `ClientIp` extension → key `group:{group}:{client_ip}` with `"unknown"` fallback (`middleware.rs:178-187`).
- **Five API tests + real-router integration executed by me (5/0):** default empty config + env wiring; direct-peer XFF/X-Real-IP spoofing ignored; rightmost-untrusted-hop across multi-proxy chains (`198.51.100.9, 203.0.113.7, 10.0.0.5` → `203.0.113.7`); X-Real-IP/socket fallbacks; missing ConnectInfo and unparsable-hop behavior; and `http_client_ip_spoofing_router_integration_and_state_initialization` — 85 distinct forged XFF values from a direct peer produce a shared-IP **429** under default config, while `TRUSTED_PROXY_IPS=127.0.0.1` gives per-hop quotas (no 429, unauthenticated checkout still 4xx).

## Findings

| ID | Severity | Finding (expected vs actual) | Evidence |
|---|---|---|---|
| REM-F01 | P3 | Unparsable XFF hops are returned **verbatim** as the client-identity string (rate-limit key) rather than normalized to a fixed bucket. Expected per remediation: "unparsable hop is untrusted and terminates the walk" — actual behavior matches, but the raw string becomes the key. Only reachable behind a trusted proxy that fails to append the real client IP (misconfiguration); under a correctly configured proxy the rightmost untrusted hop is the real client IP and garbage is never selected. Optional hardening: bucket non-IP hops. Not a defect of the implemented algorithm. | `middleware.rs:300-307`; test `client_ip_missing_connect_info_and_unparsable_hops` pins `"garbage"` |
| REM-F02 | P3 | IPv4-mapped IPv6 peers (e.g. `::ffff:127.0.0.1` on dual-stack listeners) never match IPv4 trusted entries due to strict family isolation — fail-**closed** (headers ignored, socket IP keys the quota), so no spoofing risk, but a deployment on a dual-stack listener could see unexpected shared-proxy quotas until it configures the mapped form. Worth a deployment note alongside the existing `TRUSTED_PROXY_IPS` guidance. | `pizzora-config/src/lib.rs` `TrustedProxy::contains` (`_ => false` cross-family arm) |
| REM-F03 | P3 | The two new live tests' `#[ignore]` text says "Requires live PostgreSQL 18.6" while the provisioned environment is 18.7 — pre-existing convention across all pg18 suites; cosmetic only. | `tests/pg18_realtime_ws.rs:1363,1409` |
| REM-F04 | info | `docs/RUST_BEST_PRACTICES_ISSUES.md` count corrections (135 files; "193 distinct tests passed" = 141 regular + 52 ignored invoked at audit time) are documentation claims about a past tree state; not independently re-derived by this review (the current combined tree now contains 155 hermetic + 54 ignored tests). No finding text was rewritten — spot-checked the RT-01/API-01/API-02 findings remain intact. | `ISSUES.md:11,42,571` |

No P0/P1/P2 findings; no required fixes in this phase.

## Not verified in this phase (require the live-DB slot)

- NV-01: `pg18_ws_replay_beyond_legacy_ten_page_limit_delivers_entire_backlog` and `pg18_ws_replay_sparse_authorized_backlog_scans_beyond_ten_thousand_rows` passing 2/0 live (Session 3 reported 2/0 in 3.71 s) — **not executed here**.
- NV-02: full live `pg18_realtime_ws` suite 10/0 and `pg18_http_contracts` 17/0 (including `pg18_rate_limiting_enforced_on_credential_and_email_routes`) — **not executed here**.
- NV-03: remediation-owned cleanup evidence (`rt01_it_admin` role dropped, `pizzora_it_eaaa72ca1c02` dropped) — historical claims, not re-verifiable now; this reviewer will perform and record its own cleanup after its live runs.

## Live suites — completed in Phase 2

Both required live suites were executed under the orchestrator-granted slot (exact commands and results in the Phase 2 table above): full `pg18_realtime_ws` → 10/0 (covering the two focused RT-01 regressions) and full `pg18_http_contracts` → 17/0 (covering the credential/email rate-limit integration). No live suites remain outstanding for this review.

## Acceptance layers

Implementation completion (Session 3) ≠ independent review acceptance (this document) ≠ owner acceptance (not separately recorded, per the remediation report). This review accepts the Phase-1-verifiable work with the live-evidence limitation above.
