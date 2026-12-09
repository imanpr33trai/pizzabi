# Rust Best Practices Remediation — RT-01, API-01, API-02

**Date:** 2026-12-07
**Branch:** `rust-m4-auth`
**HEAD:** `920f9418af5453ace2178dab0d1dd2b742071b71`
**Scope:** Only RT-01, API-01, and API-02 from `RUST_BEST_PRACTICES_ISSUES.md` §10.1, plus the two stale count corrections in that audit document.
**Change state:** Working-tree changes only. No commit, push, merge, deployment, migration, roadmap-task start, or production/shared-environment access.

## 1. RT-01 — WebSocket replay no longer silently truncates

### Finding

The WebSocket handshake fetched at most ten replay pages. Each service page returns at most 100 authorized events after scanning at most 1,000 outbox rows. If backlog remained after page ten, the connection registered as live at the last returned cursor and permanently skipped the remaining historical events.

### Remediation

Changed `rust/crates/pizzora-api/src/routes/realtime.rs`:

- Replay now pages until `has_more == false` rather than stopping after ten pages.
- `MAX_WS_REPLAY_PAGES` bounds a handshake to 100 pages. At the existing service limits this is at most 10,000 matched events or 100,000 scanned rows per handshake; frames are streamed page by page rather than accumulated in memory.
- `ws_replay_action` makes the three outcomes explicit: `Continue`, `CaughtUp`, and `Truncated`.
- A budget-exhausted replay is **never registered as live**. The server logs a warning and sends a policy close frame (`1008`) with a resumable-reconnect reason.
- The client resumes through the existing `since_seq` contract from the highest `server_high_water_seq` it received. Every attempt advances the cursor, so reconnecting converges without adding a `REPLAY_TRUNCATED` wire contract.
- The first replay frame still carries `resumed_from_seq`; subsequent paging does not alter the HTTP replay endpoint.

### Regression coverage

Added four hermetic policy tests in `src/unit_tests.rs`:

- `ws_replay_policy_reports_caught_up_only_when_no_backlog_remains`
- `ws_replay_policy_continues_while_page_budget_remains`
- `ws_replay_policy_truncates_only_when_budget_exhausted_with_backlog`
- `ws_replay_policy_pages_beyond_legacy_ten_page_limit_until_caught_up`

Added two live tests in `tests/pg18_realtime_ws.rs`:

- `pg18_ws_replay_beyond_legacy_ten_page_limit_delivers_entire_backlog`
  - Seeds 1,150 authorized notifications, requiring twelve 100-event pages.
  - Asserts every sequence from `baseline + 1` through the final high-water mark arrives exactly once and in order.
  - Asserts the session registers as live only after complete replay.
- `pg18_ws_replay_sparse_authorized_backlog_scans_beyond_ten_thousand_rows`
  - Seeds 10,050 rows with only twelve events authorized for the connecting customer.
  - Places one authorized event in the final 50 rows, beyond the legacy ten-page/10,000-row scan limit.
  - Asserts exactly the twelve authorized events arrive, including the final event, before live registration.

The collection helper fails immediately if a session registers as live while backlog remains, which is the original silent-truncation signature.

## 2. API-01 — Unmatched paths cannot grow metric keys without bound

### Finding

When Axum had no `MatchedPath`, metrics used the raw request path. Distinct nonexistent paths therefore created distinct method/path/status entries in two process-lifetime `BTreeMap`s.

### Remediation

Changed `rust/crates/pizzora-api/src/middleware.rs`:

- Requests with a matched route retain their route-template metric label.
- Requests without a matched route now use the single fixed metric label **`{unmatched}`**.
- Request logs still contain the concrete request path; only metric cardinality is bounded.
- No eviction cap or lossy map cleanup was introduced.

### Regression coverage

Added `http_metrics_unmatched_paths_collapse_to_one_bounded_label`:

- Sends thirty distinct unmatched GET paths and receives thirty 404 responses.
- Sends two matched `/api/v1/health/live` requests.
- Renders the real Prometheus output through the router-backed application state.
- Asserts no raw unmatched path appears in metric labels.
- Asserts exactly two route-count series exist: the health series and the fixed unmatched series.
- Asserts all thirty 404s aggregate under `route="{unmatched}",status="404"`, while the two health requests retain `route="/api/v1/health/live",status="200"`.

**Observability note:** Prometheus queries or dashboards that relied on raw 404 paths must now query `route="{unmatched}"`. Structured logs remain available for concrete-path investigation.

## 3. API-02 — Forwarding headers require an explicit trusted-proxy policy

### Finding

`extract_client_ip` accepted the first `X-Forwarded-For` value, then `X-Real-IP`, before the socket address. A directly connected client could rotate forged forwarding headers and evade per-IP route-group quotas.

### Configuration remediation

Changed `rust/crates/pizzora-config/src/lib.rs`:

- Added `SecurityConfig.trusted_proxies`.
- Added comma-separated **`TRUSTED_PROXY_IPS`** parsing.
- Each entry accepts an exact IPv4/IPv6 address or a CIDR range, for example:
  - `10.0.0.4`
  - `10.0.0.0/8`
  - `fd00::1`
  - `fd00::/8`
- The default is an empty list: no peer is trusted.
- Invalid addresses, invalid prefixes, prefixes greater than 32/128, and malformed entries fail configuration loading with `ConfigError::InvalidValue` for `TRUSTED_PROXY_IPS`.
- CIDR matching is implemented with standard-library integer masks; no new dependency was added.

### Extraction remediation

Changed `rust/crates/pizzora-api/src/middleware.rs` and `src/router.rs`:

- `correlation_id_middleware` now receives `AppState` and reads the configured policy; the router registers it with `from_fn_with_state`.
- Without `ConnectInfo<SocketAddr>`, forwarding headers alone are never trusted and the result is `unknown`.
- If the immediate peer is not trusted, forwarding headers are ignored and the socket IP identifies the client.
- If the immediate peer is trusted, `X-Forwarded-For` is evaluated using the **rightmost-untrusted-hop** algorithm:
  - Walk from the immediate peer outward, skipping trusted hops.
  - Return the first untrusted hop, not the spoofable leftmost value.
  - An unparsable hop is untrusted and terminates the walk.
- If XFF produces no untrusted hop, `X-Real-IP` is used only behind the trusted peer; otherwise the socket address is the final fallback.

### Regression coverage

Added four `pizzora-config` tests:

- Exact IPv4/IPv6 and CIDR parsing/matching, including address-family isolation.
- Zero-prefix behavior and family boundaries.
- Invalid-entry rejection.
- Empty-default/CSV parsing and invalid `AppConfig::from_env_map` rejection.

Added five `pizzora-api` tests:

- Default empty configuration and environment-to-`SecurityConfig` wiring.
- Direct-client XFF/X-Real-IP spoofing ignored in favor of the socket address.
- Trusted single-proxy and multi-proxy chains using the rightmost untrusted hop.
- X-Real-IP and socket-address fallbacks.
- Missing `ConnectInfo` and unparsable-hop behavior.
- Real-router integration proving:
  - Stateful correlation middleware initializes and preserves `x-request-id` behavior.
  - Eighty-five distinct forged XFF values from a direct peer still reach a shared-IP `429` under the default configuration.
  - With `TRUSTED_PROXY_IPS=127.0.0.1`, those eighty-five distinct client hops do not share one quota and do not produce a `429`; normal unauthenticated checkout rejection still applies.

### Deployment implications — required before rollout

- **Directly exposed service:** Leave `TRUSTED_PROXY_IPS` unset/empty. Forwarding headers are ignored, which is the secure default.
- **Service behind a reverse proxy:** Configure the immediate trusted proxy addresses or CIDRs explicitly, for example:
  ```text
  TRUSTED_PROXY_IPS=10.0.0.4,10.0.0.0/8,fd00::/8
  ```
- An existing deployment that relied on XFF/X-Real-IP but does not set this variable will rate-limit clients by the proxy's socket IP. That can create a shared proxy quota and unexpected `429 RATE_LIMITED` responses.
- Configure only the proxies whose forwarding headers are authoritative. Do **not** use `0.0.0.0/0` or `::/0` in normal deployments: trusting every peer would re-enable direct-client spoofing.
- Invalid configuration fails at startup rather than silently selecting an unsafe policy.
- **Dual-stack listeners / IPv4-mapped IPv6:** strict address-family isolation is intentional and fails closed. A peer such as `::ffff:127.0.0.1` does not match the IPv4 entry `127.0.0.1`; forwarding headers are ignored and the socket address keys the quota. If a deployment presents proxies in mapped form, configure that mapped form explicitly (or normalize it at the deployment boundary) rather than adding a catch-all range.

## 4. Verification evidence

All commands ran from `rust/` with the pinned Rust 1.88.0 toolchain. The pre-API-02 results are retained for chronology only; **the final combined-tree evidence is the post-API-02 section**, not the earlier 145/0/54 run.

### 4.1 Pre-API-02 verification (RT-01 and API-01 stages)

| Stage | Command | Result |
|---|---|---|
| RT-01 formatting | `cargo fmt --all -- --check` | PASS, exit 0 |
| RT-01 focused unit tests | `cargo test -p pizzora-api --lib ws_replay_policy` | **4 passed / 0 failed** |
| RT-01 lint gate | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS, no diagnostics |
| RT-01 hermetic workspace | `cargo test --workspace --all-features --locked` | **145 passed / 0 failed / 54 ignored across 37 groups** |
| RT-01 focused live tests | `cargo test -p pizzora-api --test pg18_realtime_ws --all-features --locked -- --ignored --test-threads=1 pg18_ws_replay` | **2 passed / 0 failed**, 3.71s |
| RT-01 full live WS suite | `cargo test -p pizzora-api --test pg18_realtime_ws --all-features --locked -- --ignored --test-threads=1` | **10 passed / 0 failed**, 10.74s |
| API-01 focused test | `cargo test -p pizzora-api --lib http_metrics_unmatched` | **1 passed / 0 failed** |

### 4.2 Post-API-02 final combined-tree verification

| Check | Command | Result |
|---|---|---|
| Focused config tests | `cargo test -p pizzora-config trusted_proxy` | **4 passed / 0 failed** |
| Focused API-02 tests | `cargo test -p pizzora-api --lib client_ip` | **5 passed / 0 failed** |
| Formatting | `cargo fmt --all -- --check` | PASS, exit 0 |
| Full lint gate | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS, exit 0, no diagnostics |
| Full hermetic workspace | `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 54 ignored across 37 groups** |
| Live HTTP regressions | `cargo test -p pizzora-api --test pg18_http_contracts --all-features --locked -- --ignored --test-threads=1` | **17 passed / 0 failed**, 65.63s |
| Live WebSocket regressions | `cargo test -p pizzora-api --test pg18_realtime_ws --all-features --locked -- --ignored --test-threads=1` | **10 passed / 0 failed**, 11.15s |
| Whitespace validation | `git diff --check` | PASS |

The post-API-02 live HTTP run includes `pg18_rate_limiting_enforced_on_credential_and_email_routes`, providing additional integration evidence that the new client-IP policy preserves credential/email rate limiting.

The 155 hermetic passes consist of the previous 145 plus one API-01 test, four API-02 config tests, and five API-02 API tests. The ignored count remains 54: the 52 prior live tests plus the two RT-01 live tests.

### 4.3 Live environment identity and isolation

- Disposable loopback-only **PostgreSQL 18.7** (`18/main`, `127.0.0.1:5432`, PGDG `18.7-1.pgdg24.04+5`).
- Admin connection database: `pizzora_admin`.
- Temporary remediation role: `rt01_it_admin`, used only for these runs.
- Live commands used `DATABASE_URL=<redacted temporary local role URL>` and serial `--test-threads=1`.
- Before the post-API-02 live runs:
  - No other Cargo/Rust/Pizzora test process was active.
  - `pg_stat_activity` showed no session connected to `pizzora_admin` or any `pizzora_it_%` database.
  - The only pre-existing leftover test DB was explicitly identified as `pizzora_it_4a45f7b6e5cf`, owned by `rt01_it_admin`.
- No Redis service was used. No Razorpay or other external service was accessed. No production or production-clone data was accessed.

### 4.4 Cleanup evidence

After all live tests completed, another activity check showed no other session and one remaining remediation-owned database:

```text
pizzora_it_eaaa72ca1c02 | owner rt01_it_admin
```

Cleanup terminated only connections belonging to `rt01_it_admin` for that exact database (none existed), then executed:

```sql
DROP DATABASE "pizzora_it_eaaa72ca1c02";
DROP ROLE rt01_it_admin;
```

Post-cleanup verification:

- Remaining `pizzora_it_%` databases: **0**.
- `rt01_it_admin`: absent.
- Other-session role `pizzora_it_admin`: still present.
- Other-session admin DB `pizzora_admin`: still present.
- No database or role outside the explicitly identified remediation-owned scope was removed.

## 5. Files changed by this remediation

### Modified

- `docs/RUST_BEST_PRACTICES_ISSUES.md`
  - Corrected scope to 135 files and total passed tests to 193; no finding text was rewritten.
- `rust/crates/pizzora-api/src/middleware.rs`
  - API-01 fixed unmatched metric label; API-02 trusted-proxy-aware client-IP extraction and stateful correlation middleware.
- `rust/crates/pizzora-api/src/router.rs`
  - Stateful correlation-middleware registration.
- `rust/crates/pizzora-api/src/routes/realtime.rs`
  - RT-01 bounded complete replay and fail-closed truncation behavior.
- `rust/crates/pizzora-api/src/unit_tests.rs`
  - RT-01 policy tests, API-01 metric regression, API-02 policy and router-integration tests.
- `rust/crates/pizzora-api/tests/pg18_realtime_ws.rs`
  - Two RT-01 live regressions and their seed/collection helpers.
- `rust/crates/pizzora-config/src/lib.rs`
  - `TrustedProxy`, `TRUSTED_PROXY_IPS` parsing, security-config wiring, and parsing tests.

### Created

- `docs/RUST_BEST_PRACTICES_REMEDIATION.md` — this evidence report.

### Pre-existing changes not authored by this remediation

- `rust/crates/pizzora-api/tests/common/mod.rs` (`pub mod m5;`).
- M5 test suites/fixtures, roadmap documents, and other pre-existing untracked project files.

No file was deleted. No dependency, schema/migration, Android/Gradle, client, or deployment file was changed.

## 6. Other sessions and roadmap boundaries

Another session completed M5-T01 and propagated its evidence through the roadmap documents. Those changes were preserved. This remediation did not modify `NEXT_TASK.md`, `TASK_INDEX.md`, or any other roadmap task document.

At the final check:

- `NEXT_TASK.md` and `TASK_INDEX.md` identify **M5-T06** as the next roadmap task.
- M5-T06 was **not started** by this remediation.
- No other session's file was reverted, staged, overwritten, or discarded.
- HEAD remains `920f9418af5453ace2178dab0d1dd2b742071b71`; nothing was committed or pushed.

## 7. Scope limits and review notes

- CORE-01 and every other audit finding outside RT-01/API-01/API-02 remain untouched, including all owner-decision-gated Q/B-20 items.
- The final live evidence comprises the selected HTTP and WebSocket suites (**27 passed total**), not a fresh execution of every ignored workspace test.
- No release-mode benchmark, code-coverage run, Android build, or deployment validation was performed.
- Independent review should focus on:
  1. RT-01 reconnect behavior when the 100-page budget is exhausted.
  2. Prometheus consumers that may need the `{unmatched}` label.
  3. Production/staging `TRUSTED_PROXY_IPS` values before rollout, to avoid shared-proxy rate-limit quotas.

**Remediation status:** RT-01, API-01, and API-02 implemented and independently reviewed with verdict **ACCEPT** on 2026-12-07. Session 2 reproduced the hermetic evidence and all 27 selected live HTTP/WebSocket tests, with exact-name database cleanup verified. P3 findings REM-F01–F03 and informational REM-F04 remain documented in `docs/reviews/REMEDIATION_INDEPENDENT_REVIEW.md`; no P0/P1/P2 or required correction was found. Consolidated final combined-tree evidence: `docs/reviews/CONSOLIDATED_ACCEPTANCE_REPORT.md`. Owner acceptance is not separately recorded.
