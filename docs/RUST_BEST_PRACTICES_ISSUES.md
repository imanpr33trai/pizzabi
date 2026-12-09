# Rust Best Practices Issues

**Audit date:** 2026-12-07
**Repository:** PIZZORA Rust workspace
**Base commit:** `920f941` plus the working-tree changes present during the audit
**Standard:** Apollo GraphQL Rust Best Practices Handbook, chapters 1–9
**Report status:** Read-only source audit; no production or test code was changed by this review

## 1. Scope and interpretation

This audit covers **all 135 Rust source files** under `rust/crates`, totaling **57,857 lines**, across eight crates. It includes source, unit tests, integration tests, the M5 working-tree tests, `m5_coupons_contracts.rs`, and the subsequently added `pg18_m5_catalog.rs`. Cargo manifests, the pinned toolchain, CI workflows, migrations needed to verify findings, and crate/file organization were also reviewed. `rust/target/` and other generated build output were excluded.

The review separates:

- **Verified findings:** concrete correctness, security, reliability, performance, testing, or best-practice issues supported by source inspection.
- **Recorded contract debt:** discrepancies already explicitly registered in the Rust tests.
- **Optional improvements:** maintainability or style recommendations, not asserted defects.
- **Opt-in lint diagnostics:** results from pedantic/nursery/documentation lints, which are not failures under the repository's current CI gate.

Line references describe the audited working-tree snapshot. Passing tests demonstrate the behavior currently asserted by the suite; they do not negate uncovered or explicitly recorded gaps. No performance improvement should be assumed without a release-mode benchmark.

## 2. Build, lint, documentation, and test verification

Commands were run from `rust/` with the repository-pinned **Rust 1.88.0** toolchain unless noted otherwise.

| Check | Result | Evidence / notes |
|---|---|---|
| `cargo fmt --all -- --check` | **PASS** | No formatting diff. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS** | Matches the CI quality gate. |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D clippy::perf` | **PASS** | No performance-lint failures in the default lint set. |
| `cargo check --workspace --all-features --locked` | **PASS** | Full eight-crate workspace checks successfully. |
| `cargo build --workspace --all-targets --all-features --locked` | **PASS** | All targets build successfully. |
| `cargo test --workspace --all-features --locked --no-run` plus the new catalog test target | **PASS** | 29 test executables compiled across the workspace and targeted new-file invocations. |
| `cargo test --workspace --all-features --locked` | **PASS** | **141 passed, 0 failed, 52 ignored** in the final source scope; zero doc-tests. The five new catalog tests are all ignored. |
| Workspace ignored tests plus `cargo test -p pizzora-api --test pg18_m5_catalog --all-features --locked -- --ignored --test-threads=1` | **PASS** | **52 passed, 0 failed** in total: 47 workspace-wide tests plus five new catalog tests. Temporary PostgreSQL 18.7 and Redis 7 containers were removed afterward. |
| `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --locked --no-deps` | **PASS** | Rustdoc builds with ordinary warnings denied; this does not enable `missing_docs`. |
| `cargo metadata --locked --no-deps --format-version 1` | **PASS** | Lockfile is consistent and unchanged by metadata generation. |
| `cargo tree -p pizzora-core -e no-dev` | **PASS** | No prohibited runtime, I/O, crypto, or FFI dependency in `pizzora-core`. |
| Additional pedantic/nursery Clippy pass | **COMPLETED** | 1,235 unique opt-in diagnostics; summarized in section 8. These are not current CI failures. |
| Additional `missing_docs` rustdoc pass | **COMPLETED** | 2,952 workspace diagnostics across 107 files; summarized in section 7. One external Tokio diagnostic was excluded. |

**Combined test result:** 193 distinct tests passed and none failed: 141 regular tests plus all 52 separately invoked ignored integration tests. All eight crates also ran doc-test targets, but there are currently **zero doc-tests**.

No Android/Gradle build, release benchmark, flamegraph, or code-coverage run was part of this Rust best-practices audit.

## 3. Severity guide

- **High:** likely event/data loss, security exposure, or a similarly serious production correctness problem.
- **Medium:** meaningful production risk, contract drift, avoidable hot-path cost, or a test gap that can conceal important regressions.
- **Low:** bounded impact, defensive hardening, observability, documentation, or localized maintainability work.
- **Recommendation:** optional design improvement requiring an explicit product/performance trade-off.

## 4. High-priority verified finding

### RT-01 — WebSocket replay silently truncates after ten pages and then goes live

**Severity:** High
**Practice:** Chapters 1.3, 4, and 5 — explicit `Result` handling, no silent loss, and boundary tests
**Locations:**

- `rust/crates/pizzora-api/src/routes/realtime.rs:85-143`
- `rust/crates/pizzora-api/src/services/realtime.rs:282-430`

`handle_ws_connection` limits replay to `for page_idx in 0..10`, requesting at most 100 matching events per page. If page ten still returns `has_more == true`, the handler neither reports truncation nor closes/resumes later. It registers the connection as live at the last returned cursor. `replay_events` can also stop after scanning 1,000 rows with fewer than 100 authorized events, so sparse authorization can trigger truncation even without 1,000 matching events.

**Impact:** A reconnecting client can permanently skip an unbounded older backlog while appearing caught up. Live fan-out does not replay the skipped historical rows.

**Recommended fix:**

1. Continue paging until `has_more == false`, with a documented resource bound; or deliberately close with a resumable cursor/explicit truncation response instead of registering as caught up.
2. Add a `REPLAY_TRUNCATED` contract only if bounded handshakes are a product requirement; do not silently treat truncation as success.
3. Add tests for more than ten replay pages and for sparse authorized events across many unauthorized rows.

## 5. Medium-priority verified findings

### API-01 — Attacker-controlled unmatched paths create unbounded metric keys

**Severity:** Medium
**Practice:** Chapters 3 and 9 — bounded memory and safe shared state
**Locations:** `rust/crates/pizzora-api/src/middleware.rs:212-235`, `rust/crates/pizzora-api/src/metrics.rs:9-23,52-69`

When Axum has no `MatchedPath`, metrics use the raw request path. Every distinct method/path/status combination is inserted into two unbounded `BTreeMap`s and never evicted.

**Impact:** Repeated requests to distinct nonexistent paths can grow process memory indefinitely and create high-cardinality Prometheus output.

**Recommended fix:** Use a fixed `{unmatched}` label for requests without `MatchedPath`, or omit route-specific recording for them. Do not attempt to fix this only by capping without defining eviction semantics.

### API-02 — Forwarded IP headers are trusted without a trusted-proxy policy

**Severity:** Medium
**Practice:** Chapters 4 and 9 — robust boundary validation
**Locations:** `rust/crates/pizzora-api/src/middleware.rs:163-186,258-285`

`extract_client_ip` accepts the first `X-Forwarded-For` value, then `X-Real-IP`, before the socket address. Rate-limit keys use that string. The service can listen directly on `0.0.0.0`, so deployment behind a trusted proxy is not guaranteed by the type or configuration.

**Impact:** A directly connected client can rotate forged forwarding headers to evade per-IP route-group quotas.

**Recommended fix:** Trust forwarding headers only for configured proxy addresses/CIDRs, or use the rightmost-untrusted-hop algorithm. Otherwise use `ConnectInfo<SocketAddr>` exclusively. Add direct-client spoofing tests.

### CORE-01 — Regular topping validation disagrees with the documented product-membership contract

**Severity:** Medium
**Practice:** Chapters 5 and 7 — encode and test business invariants consistently
**Locations:**

- `rust/crates/pizzora-core/src/cart_validation.rs:468-505,663-686,692-764`
- `rust/crates/pizzora-uniffi/src/lib.rs:1454,1749-1758`
- `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md:230-235`

Regular `topping_ids` are checked only for global existence, while half-and-half toppings and the reorder FFI path enforce `product_toppings` membership. The reviewed contract states that **all** topping IDs must belong to the product.

**Impact:** A globally valid topping associated with another product can pass regular cart validation/pricing unless another layer rejects it, producing inconsistent behavior across paths.

**Recommended fix:** Enforce product membership for regular toppings in both hard and soft evaluation, or amend the accepted contract and every path explicitly if legacy extra-topping behavior is intentional. Add a foreign-product regular-topping parity test before changing behavior.

### DB-01 — Customer order listing performs an N+1 preview query

**Severity:** Medium
**Practice:** Chapters 3.2 and 3.4 — avoid repeated work in loops; measure hot paths
**Locations:** `rust/crates/pizzora-db/src/orders.rs:195-249,1135-1168`

`list_customer_orders` fetches up to 100 order rows, then awaits `build_item_preview_summary` once per order.

**Impact:** One list request can issue 101 database round trips and acquire repeated pool connections on a customer-facing hot path.

**Recommended fix:** Batch previews with `WHERE order_id = ANY($1)` and group them in Rust, or aggregate previews in SQL with a lateral/grouped query. Benchmark before/after in release mode with 1, 20, and 100 orders.

### DB-02 — Redis rate-limit `INCR` and `EXPIRE` are not atomic

**Severity:** Medium
**Practice:** Chapters 4 and 9 — robust shared-state transitions
**Location:** `rust/crates/pizzora-db/src/redis.rs:169-199`

The key is incremented first and expired in a second command when the count is one. Process failure between the commands leaves a permanent key. The returned Boolean from `EXPIRE` is also discarded, although command errors are logged through the outer error path.

**Impact:** A key without TTL can keep a client rate-limited beyond the intended window.

**Recommended fix:** Use a Lua script/`redis::Script` that performs `INCR` and conditional `EXPIRE` atomically, and validate the script result. Add a regression test proving every newly created window key has a TTL.

### RT-02 — Database failures for realtime high-water marks are converted to sequence zero

**Severity:** Medium
**Practice:** Chapters 4.2 and 4.5 — preserve errors rather than silently defaulting
**Locations:** `rust/crates/pizzora-api/src/routes/realtime.rs:123-140,194-205`

Initial connections and heartbeats call `current_high_water_seq().await.unwrap_or(0)`. Nearby session-revocation checks deliberately fail closed on database errors, making this fallback inconsistent with the realtime reliability policy.

**Impact:** A transient database outage can advertise a false sequence and make a client believe it is caught up.

**Recommended fix:** Log and close/retry on lookup failure, or retain the last successfully observed high-water value. Add a failure-injection test for cursor reads.

### AUTH-01 — User outbox versions can be duplicated by concurrent requests

**Severity:** Medium
**Practice:** Chapters 4 and 9 — make concurrent state transitions atomic
**Locations:**

- `rust/crates/pizzora-auth/src/service.rs:343-367,747-771,905-920`
- `rust/crates/pizzora-db/migrations/0001_core_schema.sql:505-530`

`MAX(aggregate_version) + 1` is evaluated without a user-row lock. The outbox schema has no uniqueness constraint on `(aggregate_type, aggregate_id, aggregate_version)`. Concurrent resend-verification or password-reset requests for one user can therefore select the same next version.

**Impact:** Duplicate aggregate versions can undermine causal ordering and event deduplication assumptions.

**Recommended fix:** Lock the aggregate/user row in the same transaction, or add the appropriate uniqueness constraint and retry conflicts. Add a concurrent same-user outbox test.

### CFG-01 — `AppConfig::from_env` can panic on non-Unicode environment entries

**Severity:** Medium
**Practice:** Chapters 4.1 and 4.2 — return `Result` for fallible production input
**Location:** `rust/crates/pizzora-config/src/lib.rs:52-56`

`std::env::vars()` panics when an environment key or value is not valid Unicode, despite configuration loading otherwise returning `ConfigError`.

**Impact:** An unusual process environment can terminate service startup by panic instead of producing a sanitized configuration error.

**Recommended fix:** Iterate `vars_os()`, explicitly convert relevant entries, and return `ConfigError::InvalidValue` or a new non-UTF-8 variant without exposing secret values. Add a Unix-only non-UTF-8 test.

### TEST-01 — M5 money fixtures encode an impossible Phase 8 pricing chain

**Severity:** Medium
**Practice:** Chapter 5 — tests are living documentation and must validate meaningful behavior
**Locations:**

- `rust/crates/pizzora-api/tests/common/m5/fixtures.rs:308-420,465-480,569-640`
- Authoritative comparison: `rust/crates/pizzora-api/tests/pg18_phase8_reorder.rs:627-629`

The fixture has the same modifier shape that the live Phase 8 test prices at **47,400 paise per unit**, but records **40,000**. Quantity-two subtotal is recorded as 80,000 instead of 94,800, and dependent discount/tax/total values are correspondingly inconsistent.

For the fixture's stated 10,000 discount, 4,000 delivery fee, and 500 bps GST, the coherent quantity-two values are: unit 47,400; line/subtotal 94,800; taxable amount 84,800; tax 4,240; CGST/SGST 2,120 each; total/payment 93,040.

**Impact:** Fixtures advertised as deterministic wire contracts bless impossible values. Serde round trips pass because they do not evaluate the pricing invariant.

**Recommended fix:** Correct all dependent fields and assert the fixture against `PricingEngine` or a shared golden pricing vector. Avoid independently duplicating derived money values where they can be calculated safely in test setup.

### PAY-01 — Dead-letter behavior is duplicated and has drifted

**Severity:** Medium
**Practice:** Chapter 1.8 — one business decision should have one representation
**Locations:**

- `rust/crates/pizzora-db/src/outbox.rs:181-286`
- `rust/crates/pizzora-payments/src/outbox_dispatch.rs:400-428,444-467`
- `rust/crates/pizzora-workers/src/email_dispatch.rs:205-249`

The repository provides `mark_dead_letter`, but payment and email lanes hand-roll transactional variants. The payment SQL does not clear `published_at`, unlike the repository/email implementations. Error truncation and payload-scrubbing branches also have to be maintained separately.

**Impact:** Changes to a core outbox state transition can produce lane-specific behavior.

**Recommended fix:** Add an in-transaction `mark_dead_letter_in_tx` beside `mark_dispatched_in_tx`, including payload scrubbing and consistent status fields, and use it from all lanes. Preserve each lane's surrounding transaction and audit logic.

### PAY-02 — Retry-backoff policy diverges between payment and email lanes

**Severity:** Medium
**Practice:** Chapter 1.8 — shared retry policy should not drift
**Locations:** `rust/crates/pizzora-payments/src/outbox_dispatch.rs:110-111,322-323`, `rust/crates/pizzora-workers/src/email_dispatch.rs:282-285`

Payments clamp the shift to six; email clamps to eight. At attempt eight the computed delays are 128 seconds and 256 seconds respectively, before the 300-second cap.

**Impact:** Equivalent outbox lanes retry at different rates without a documented policy reason.

**Recommended fix:** Define one tested helper/policy in a shared appropriate module and make any lane-specific difference explicit in configuration rather than accidental formula duplication.

## 6. Additional verified findings and recommendations by crate

### 6.1 `pizzora-api` production code

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| API-03 | Medium | `src/error.rs:153-163`; `pizzora-core/src/error.rs:40-70` | The `From<DomainError>` catch-all maps ten Phase 8 variants to generic `VALIDATION_ERROR`, losing their machine-readable code and mapping availability failures to 400 rather than the explicit unprocessable path. Add explicit mappings for every variant and a compile-time-exhaustive test. |
| API-04 | Medium | `src/services/catalog.rs:145-230,1036-1179,1298-1373`; related caution in `src/services/cart.rs:359-375` | Modifier-loading SQL and ordering knowledge is repeated across three loaders with four near-identical branches. Consolidate only the genuinely shared decision into a typed/table-driven loader; preserve the documented differences rather than introducing a flag-heavy abstraction. |
| API-05 | Low | `src/storage.rs:400-409`; `src/services/images.rs:195-198,229-233,252-255` | Object deletion discards transport errors and HTTP status, and rejection cleanup discards the returned result without logging. Keep best-effort semantics if required, but log sanitized warnings and non-success statuses to expose orphaned-object cleanup failures. |
| API-06 | Low | `src/services/images.rs:195-214` | Both undersized and oversized uploads return `IMAGE_TOO_LARGE`. Use a size-neutral code or distinct too-small/too-large codes, with a contract test. |
| API-07 | Low | `src/services/recipes.rs:116-181` | Ingredient existence is queried once per ID, and three DELETE+INSERT branches repeat the same decision for different recipe tables. Batch existence with `ANY($1)` and consolidate only through a safe typed table descriptor. |
| API-08 | Low | `src/services/recipes.rs:235-254` | Inventory demand uses unchecked multiplication and addition for `i64`, unlike checked pricing/inventory paths. Quantities are bounded upstream, so this is defensive hardening; use `checked_mul`/`checked_add` and a domain error. |
| API-09 | Low | `src/services/checkout.rs:758-770`; `src/services/kitchen.rs:482-494` | `OrderStatus` string serialization is duplicated. Move the canonical mapping beside the enum in `pizzora-core` and reuse it to prevent future variant drift. |
| API-10 | Low | `src/services/realtime.rs:163-200`; related fail-open behavior in `src/rate_limit.rs:155-157` | Poisoned realtime mutexes silently turn registration/counts into no-ops and fan-out into `false`. Recover with `PoisonError::into_inner` where invariants permit, or log and fail explicitly; document the separate intentional rate-limit fail-open policy. |
| API-11 | Low | `src/services/cart.rs:44-59`; compare `src/services/catalog.rs:96-101` | Phase 8 feature flags are reread from process environment on each cart operation. Load once into application state if flags are startup configuration, which also removes mid-process semantic changes. |
| API-12 | Recommendation | `src/services/pricing.rs:78-86`; `src/services/checkout.rs:112-120`; `src/services/catalog.rs:1456-1469`; contrast `src/services/config.rs:46-61` | Missing restaurant settings silently become store-open with 500 bps GST on public paths, while owner paths return `RESTAURANT_SETTINGS_MISSING`. Confirm this is intentional resilience; otherwise fail consistently. At minimum document and log the fallback because it affects tax and order acceptance. |
| API-13 | Low | `src/metrics.rs:72-210`, especially database-gauge collection around line 181 | Database failures can omit outbox/refund gauges without telemetry. Log a sanitized warning or export an explicit scrape/error health signal. |
| API-14 | Low | `src/middleware.rs:212-235` | In-flight decrement occurs only after the handler returns; a panic/abort can leave the gauge inflated. Use a drop guard for counter cleanup. |
| API-15 | Low | `src/services/categories.rs:77` and analogous catalog name checks; `pizzora-db/src/inventory.rs:178` | `.len()` counts UTF-8 bytes while messages describe characters. Either document byte limits or use `.chars().count()` consistently for user-facing names. |
| API-16 | Low | `src/routes/orders_payments.rs:37,179`; `src/routes/kitchen.rs:27`; `src/routes/owner_ops.rs:79,149,177,312,364,442,455,468`; `src/routes/commerce.rs:58`; `src/routes/realtime.rs:31,44` | Built-in Axum `Query` rejection bypasses the shared JSON error envelope. Add a `ValidatedQuery`/`QueryRejection` mapping. Current plain 400 behavior is pinned at `tests/pg18_http_contracts.rs:4025-4034`, so treat this as an intentional contract change. |
| API-17 | Low | `src/routes/orders_payments.rs:248-250`; actual registration in `src/router.rs:130-134` | Reorder documentation says `/v1/orders/{id}/reorder`; the public route is `/api/v1/orders/{id}/reorder`. Correct the comment and document error behavior. |
| API-18 | Low | `src/services/checkout.rs:782-846` | Pedantic Clippy identifies `compute_request_hash` as `unnecessary_wraps`: it returns `Result` without a fallible operation. Return `String` directly unless a future validation error is part of the intended API. |

Additional API design reviews, not asserted defects:

- `src/services/owner.rs:31-96`: dashboard sections do not share one database snapshot; document acceptable read consistency or use one transaction if a point-in-time report is required.
- `src/services/slots.rs:405`: cutoff values are silently clamped to 1,440 minutes; decide whether validation should reject instead.
- `src/services/zones.rs:264-305`: zone deletion lacks the usage guard used for slots; current references appear textual, so add a guard only if relational references require it.
- `src/listener.rs:239-242`: repeated header scanning is bounded by the 64 KiB inspection window; optimize only if profiling justifies it.
- `src/main.rs:157`: `SocketAddr::from(([0, 0, 0, 0], port))` would simplify address construction but is not a correctness issue.

### 6.2 `pizzora-core`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| CORE-02 | Low | `src/causal_tracker.rs:99-150`; `src/pricing.rs:680-685` | `local + 1` can overflow at `i64::MAX`, and `max_uses_per_user - user_used_count` can overflow on unvalidated boundary input. Use checked/saturating arithmetic with explicit domain semantics and boundary tests. |
| CORE-03 | Low | `src/cart_validation.rs:509-525,532-546,552-570,590-608` | Four `Option::unwrap()` calls rely on prior `is_some_and` checks. They are safe in the current control flow but fragile under refactoring; bind values with `if let`/`let-else` instead. |
| CORE-04 | Low | `src/cart_validation.rs:357-368,1155-1161` | Topping UUIDs are parsed, converted to strings for a `BTreeSet`, then parsed again. Collect `BTreeSet<Uuid>` directly or reuse `parse_uuid_set`, preserving the public error code. |
| CORE-05 | Low | `src/storage_key.rs:8,24` | The comment says “No leading `//`, `..`”, while the implementation rejects those substrings anywhere. Make documentation match the actual validator and test the clarified rule. |
| CORE-06 | Recommendation | `src/cart_validation.rs:468-1088`; `src/pricing.rs:304-402,424-467`; `src/cart_validation.rs:1014-1045` | Long validation functions and repeated half-and-half arithmetic deserve named, unit-testable helpers where the name clarifies a shared invariant. Do not extract merely to reduce line count or unify subtly different behavior. |

### 6.3 `pizzora-config`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| CFG-02 | Recommendation | `src/lib.rs:62-275`; `src/database_url.rs:32-151` | Environment parsing and database URL normalization exceed 100 lines and combine several independent decisions. Extract named parsers/normalizers with focused error tests, preserving the current configuration order. |
| CFG-03 | Low | `src/storage.rs:45-63`; `src/lib.rs:693-706`; `src/outbox_crypto.rs:63` | Boolean parsing is duplicated, and the development outbox key is decoded even when production-default rejection is disabled. Reuse the parser and lazily decode only when needed. |
| CFG-04 | Recommendation | `src/lib.rs:321` and Redis URL validation | Review whether Redis URL port zero should be rejected like other ports. Add a boundary test if port zero is not intentionally supported. |

### 6.4 `pizzora-uniffi`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| UNI-01 | Recommendation | `src/lib.rs:21-33` | FFI errors collapse domain failures into `Domain { detail: String }`, losing a structured machine-readable code. Add a stable `code` field if Kotlin needs programmatic error handling; this is an FFI contract change. |
| UNI-02 | Recommendation | `src/lib.rs`, especially `reorder_validate_items` at `1522-1968` | The 3,162-line adapter file and 423-line function obscure boundary mapping. Split by domain adapter modules and extract pure mapping helpers, while keeping UniFFI annotations at the boundary. |

### 6.5 `pizzora-db`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| DB-03 | Low | `src/coupons.rs:675-707`; `migrations/0001_core_schema.sql:251` | `WHERE UPPER(code) = $1` cannot use the plain unique index on `code`. Codes are normalized before the query, so prefer `code = $1`, or add a functional unique index if mixed-case storage must remain supported. The table is expected to be small, so benchmark before treating this as a major bottleneck. |
| DB-04 | Low | `src/redis.rs:240-314` | The production in-memory fallback cache uses five `.expect("in-memory cache mutex poisoned")` calls. A prior panic can therefore cause repeated request-task panics. Recover with `PoisonError::into_inner` after reviewing invariants, use a non-poisoning mutex, or return the existing failure type. |
| DB-05 | Low | `src/orders.rs:411-433` | `if active == Some(true)` contains only commented-out code, and the unavailable modifier name is an unowned `"Unknown"` placeholder. Invert the condition, remove the dead branch/comment, and either fetch the name or link a tracked follow-up. |
| DB-06 | Low | `src/migrator.rs:838-890`; dependency at `Cargo.toml:22` | Tests contain a hand-written base64 decoder even though `base64` is already a dependency and is used elsewhere in the crate. Replace it with the vetted crate decoder to reduce untested test-helper logic. |
| DB-07 | Low | `src/error.rs:70-72`; re-export at `src/lib.rs:24` | `new_uuid_v4` is an ID factory located in and publicly re-exported from the error module. Move it to an `ids`/utility module to keep the public module structure coherent. |
| DB-08 | Low | `src/users.rs:413-474,584-588` | Staff creation performs existence checks before insertion without mapping concurrent unique violations, unlike sibling modules; role update uses `fetch_one`, exposing raw `RowNotFound`. Map database unique violations to stable conflict errors and use `fetch_optional` plus an invariant error for missing roles. |
| DB-09 | Low | `src/orders.rs:1156-1164` | Preview row decoding uses `unwrap_or_default`/`unwrap_or(1)`, concealing row corruption or decode regressions. Preserve best-effort previews if desired, but add `inspect_err`/debug telemetry or propagate the decode error. |
| DB-10 | Recommendation | `src/audit.rs:233-254` | The same `INVALID_CURSOR` construction appears five times. This exceeds the Rule of Three and represents one error contract; use a small local helper without abstracting unrelated validation errors. |
| DB-11 | Recommendation | `src/redis.rs:56-62` | `let _ = self.get_or_connect().await.ok_or_else(...)?;` is unnecessary binding noise; evaluate the fallible expression without `let _ =`. |

### 6.6 `pizzora-auth`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| AUTH-02 | Low | `src/lib.rs:34-37`; analogous calls in `pizzora-payments/src/lib.rs:48-51` and `pizzora-workers/src/lib.rs:39-43` | `crate_name` calls other crates' `crate_name` and discards the result, creating artificial linkage with no documented purpose. Remove the no-op calls or add a concise context comment if an intentional dependency-edge check exists. |
| AUTH-03 | Low | `src/email.rs:150` | SMTP timeout is hard-coded to five seconds while neighboring behavior is configurable. Make it explicit SMTP configuration if deployments need different network tolerances. |
| AUTH-04 | Low | `src/email.rs:208-217,283-291` | Public `SentEmailRecord` retains plaintext tokens and recipient data for the in-memory test provider. Document that the type/provider is test-only and retains secret material, or move/gate it to test support to prevent production misuse. |
| AUTH-05 | Recommendation | `src/lib.rs:908,918` | `let mut full` followed by `let _ = &mut full` only suppresses an unused-mutability signal. Remove unnecessary `mut`/workaround statements rather than keeping artificial references. |

The fixed dummy-hash `.expect` in `src/service.rs:23-30` was reviewed and is **not** flagged: its input is constant, the invariant is documented, and failure is not externally controlled.

### 6.7 `pizzora-payments`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| PAY-03 | Low | `src/webhook.rs:253-275`; idempotent insert in `src/repo.rs:215-236` | If header ID, body ID, and `created_at` are all absent, fallback event IDs collapse to the same entity/type/zero timestamp. Distinct non-conforming events can then be deduplicated as one. Include a hash of the exact raw body in the fallback and add two-distinct-missing-ID tests. |
| PAY-04 | Low | `src/http_gateway.rs:75-113` | `response.text().await.unwrap_or_default()` converts body-read failures into empty content and misclassifies them as HTTP/JSON errors. Map the read failure to transient `RAZORPAY_NETWORK_ERROR` without a URL/secret leak. |
| PAY-05 | Low | `src/in_memory_gateway.rs:71-108,141,188,244,258` | The publicly exported in-memory gateway has eight lock `.expect` sites. It is primarily a test double, so impact is bounded, but recover from poisoning or explicitly gate/document the type as test-only. |
| PAY-06 | Recommendation | `src/http_gateway.rs:127-131` | Manual `Drop` zeroes `Zeroizing<String>`, which already zeroes on drop. This is harmless defense in depth; remove the redundant implementation or document why double zeroing is intentional. |
| PAY-07 | Recommendation | `src/lib.rs:37-45`; `src/repo.rs:14,205,313,370,425` | Several functions/status parsers have two public paths through both the crate root and public repository module. Choose one canonical export path to simplify API ownership. |
| PAY-08 | Recommendation | `src/in_memory_gateway.rs:55,84` | `set_fail_next_orders` and `insert_mock_refund_for_payment` are unused in the workspace. Keep them only if they intentionally mirror the Kotlin fake's parity surface; otherwise remove them. |

### 6.8 `pizzora-workers`

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| WORK-01 | Low | `src/metrics.rs:40-52,119-121,213-217`; payment dispatch accounting in `src/dispatcher.rs:281-283` | `inc_refund_dispatched` is never called, so the exported `lane="refund"` counter remains permanently zero even though refunds are dispatched in the payment lane. Wire the outcome correctly or remove the misleading metric and dead method. |
| WORK-02 | Low | `src/email_dispatch.rs:322-324` | Public `parse_uuid_opt` has no workspace callers. Remove this unused API or document its external contract if deliberately exported. |
| WORK-03 | Low | `src/dispatcher.rs:143-163,196-220` | A single `JoinError` returns early and drops the `JoinSet`, aborting other in-flight tasks. Leases make the work recoverable, but peer work and the batch summary are lost. Log the join failure and continue draining the set before returning a summarized error. |
| WORK-04 | Recommendation | `src/runtime.rs:93` | Dispatcher concurrency is hard-coded to four while related worker knobs are configurable. Make it explicit configuration if tuning is expected. |
| WORK-05 | Recommendation | `src/broadcast.rs:322,341`; compare `src/email_dispatch.rs:282-285` | Broadcast retries use a fixed two-second delay while email uses exponential backoff. Document the intentional policy or unify it through an explicit retry policy. |

### 6.9 Test design and test-double findings

| ID | Severity | Location | Finding and recommended action |
|---|---|---|---|
| TEST-02 | Medium | `tests/m5_catalog_contracts.rs:27-35`; `tests/m5_commerce_contracts.rs:34-42` | M5 `round_trip` serializes and deserializes the same Rust type. This proves serde symmetry but can miss field renames/casing changes not separately asserted. Add small golden JSON/snapshot expectations for critical DTOs, with exact field sets and values. |
| TEST-03 | Medium | `tests/common/m5/contract.rs:86-93`; `tests/m5_catalog_contracts.rs:112-118`; `tests/m5_coupons_contracts.rs:77-90`; `tests/m5_delivery_contracts.rs:91-100`; `tests/m5_commerce_contracts.rs:144-166` | Permission tests validate metadata and missing-token rejection, not the actual permission enforced by each handler. The new `tests/pg18_m5_catalog.rs:807-1036` RBAC matrix now covers owner catalog write classes, but equivalent role-specific allowed/forbidden coverage is still needed for other distinct permission surfaces, or metadata should be derived from the real router/handler policy. |
| TEST-04 | Medium | `tests/pg18_m49_cross_cutting.rs:46-59`; `tests/pg18_realtime_ws.rs:640-653,996-1007,1039-1050,1099-1110` | Close assertions accept `Err(_)`, so EOF, TCP reset, and local protocol errors satisfy a “clean close” test. Require `WsFrame::Close` and assert the close code where meaningful; name transport-abort tests separately if abort is acceptable. |
| TEST-05 | Medium | `tests/pg18_http_contracts.rs:50-324,584-1276`; `tests/pg18_realtime_ws.rs:127-228,957-1111`; `tests/m5_commerce_contracts.rs:413-605`; `tests/pg18_m5_catalog.rs:413-805,809-1036,1040-1168`; similar large tests in other crates | Many unrelated behaviors share one test, so the first failure masks all later scenarios and the name cannot identify the failed behavior. Split by behavior while sharing setup/fixtures. Long live-DB flows are an understandable setup trade-off, but they should not be exempt from diagnosability. |
| TEST-06 | Low | `tests/m5_commerce_contracts.rs:56-79,121-141` | Route inventory checks unique `(method, path)` pairs but not global `route.id`; known-gap IDs are collected without asserting uniqueness. Assert both ID set lengths and uniqueness across surfaces. |
| TEST-07 | Low | `tests/common/m5/harness.rs:75-106`; custom client in `tests/common/mod.rs` | The offline HTTP client has no request timeout, and custom WebSocket reads depend on call-site timeouts. Add client/helper-level deadlines so a regression fails quickly instead of hanging the suite. |
| TEST-08 | Low | `tests/common/mod.rs:775-830` | The custom WebSocket client accepts any `HTTP/1.1 101` response without validating `Upgrade`, `Connection`, or `Sec-WebSocket-Accept`. Validate the RFC 6455 handshake or use an established client. |
| TEST-09 | Low | `tests/pg18_realtime_ws.rs:816-831` | The role CHECK-constraint test accepts any database error, including connection failure or SQL mistakes. Assert SQLSTATE `23514` and ideally the constraint name. |
| TEST-10 | Recommendation | `tests/common/mod.rs:141-185` | Live-test cleanup drops all `pizzora_it_%` databases. Serial CI is safe, but another run sharing PostgreSQL can be disrupted. Use a run-scoped prefix and only drop databases created by that run. |
| TEST-11 | Recommendation | `tests/pg18_m48_database_integrity.rs:416-468` | Several invariant queries run against fresh/sparse data and can be vacuously true. Add populated valid data and intentional negative detection cases where the schema permits a safe test. |
| TEST-12 | Low | `pizzora-core/tests/m3_business_rule_tests.rs:537`; `pizzora-workers/tests/pg18_workers.rs:1,14,989-993`; `pizzora-payments/tests/pg18_capture_webhook_reconciliation.rs:6,394` | Artificial statements such as “keep import honest” silence unused-import signals. Remove the unused imports and no-op references instead. |
| TEST-13 | Recommendation | `pizzora-core/tests/phase8_golden_parity_tests.rs:596-604`; fixture loading in `pizzora-core/tests/golden_parity_tests.rs:12-16`, `phase8_golden_parity_tests.rs:93-105`, and `pizzora-uniffi/src/lib.rs:2158-2167` | Group imports conventionally and centralize workspace fixture discovery. Current `CARGO_MANIFEST_DIR/../../..` paths work in this private workspace but are fragile if crates/tests are packaged independently. |
| TEST-14 | Low | `tests/pg18_m5_catalog.rs:47-54` | `find_by_id` accepts either a keyed object or a bare array, so catalog response-shape drift can pass tests intended to verify a stable wire contract. Require the documented shape in each helper, or test alternative shapes in separately named contract tests. |

### 6.10 Recorded open contract debt

These items are explicitly present in `rust/crates/pizzora-api/tests/common/m5/contract.rs:876-926`. They are not newly alleged regressions, but they remain open issues and must not be lost behind the green build result.

| Recorded ID | Status | Current recorded behavior / required follow-up |
|---|---|---|
| `UD-10` | Owner decision required | `PricingQuoteResponse` has no quote identity, hash, TTL, generation, or cart/session binding. Decide quote identity and stale-quote policy before implementation. |
| `UD-11` | Owner decision required | Cart has no version/ETag or `If-Match`; replacement regenerates item IDs and uses last-writer-wins semantics. Decide cart versioning and mutation-response policy. |
| `B-20.1` | Open — recorded | `ensure_half_and_half_config_matches` can return `HALF_AND_HALF_TOPPING_MISMATCH` for arrays differing from the config. Reconcile in the planned B-20 work. |
| `B-20.2` | Open — recorded | Filtering inactive modifier rows during lookup changes hard-write errors to `*_NOT_IN_PRODUCT`; reconcile inactive-row error semantics in B-20. |
| `Q-1` | Open — recorded | Quote resolves a delivery zone but does not reject subtotal below `min_order_paise`, while checkout does. Align with `DELIVERY_MIN_ORDER_NOT_MET` policy. |
| `Q-2` | Open — recorded | `PricingQuoteRequest` accepts `items=[]` and the service has no empty-cart guard; recorded expected contract is 400 `EMPTY_CART`. |
| `Q-3` | Open — recorded | Quote/checkout emit `CART_ITEM_UNAVAILABLE`; the recorded canonical code is plural `CART_ITEMS_UNAVAILABLE`. Resolve through a versioned contract decision. |

#### OPENAPI-ITEM-ROUTES — OpenAPI intentionally remains incomplete

**Severity:** Medium documentation/contract issue
**Locations:** `rust/crates/pizzora-api/src/openapi.rs:3-192`; gap register at `tests/common/m5/contract.rs:920-924`; absence assertions in the M5 catalog/coupon/delivery tests

The hand-written document omits item-level owner routes and CRUD methods for categories, products, variants, crusts, toppings, images, coupons, zones, slots, inventory operations, and reorder, among others. It also provides very few request/response schemas.

**Recommended fix:** Add the missing operations and schemas, preferably generated from one router/contract source. Replace absence assertions with positive path/method coverage and link the gap to an owned issue until closed. The current negative assertions are useful change detectors, but they also prove the gap is still shipped.

## 7. Cross-cutting best-practice findings

### 7.1 Lint suppressions use `allow` instead of expiring `expect`

**Severity:** Low
**Practice:** Chapter 2.4 — fix warnings; narrowly justify unavoidable exceptions

There are **34 `allow` suppressions** (33 item-level plus one module-level) and only **one `expect`** in the Rust workspace. Most lack a justification comment. Replace unnecessary suppressions with fixes; use `#[expect(...)]` plus a reason where the exception is intentional so a stale exception becomes visible.

- `clippy::too_many_arguments`: `pizzora-core/src/pricing.rs:270,518`; `pizzora-db/src/coupons.rs:563`, `orders.rs:734`, `notifications.rs:313`, `inventory.rs:950`, `users.rs:390`; `pizzora-auth/src/outbox_crypto.rs:92`; `pizzora-payments/src/capture.rs:20,176`, `repo.rs:204,239`, `failed_webhook.rs:13`; `pizzora-workers/src/dispatcher.rs:51`, `email_dispatch.rs:205`; `pizzora-api/src/services/kitchen.rs:132`.
- `dead_code`: `pizzora-payments/src/repo.rs:36,46`; `pizzora-payments/tests/common/mod.rs:100,128,299`; `pizzora-core/tests/m3_core_parity_tests.rs:42,54,56,121,136,143,145,158,171,184,186,201`; module-wide `pizzora-api/tests/common/mod.rs:1`.
- Positive example: `pizzora-api/tests/common/m5/contract.rs:57` already uses `#[expect(clippy::too_many_arguments)]`.

The workspace has no `[workspace.lints]` table. Adding one with `[lints] workspace = true` in members would improve local defaults, but this is **optional**, not a missing CI gate: `.github/workflows/security-and-ci.yml:165-175` already runs formatting, all-target/all-feature Clippy with warnings denied, and workspace check.

### 7.2 Dependency hygiene

**Severity:** Low

- `pizzora-api/Cargo.toml:39-40`: `metrics` and `metrics-exporter-prometheus` are declared, but source uses the internal hand-rendered `crate::metrics` module instead. Remove the external dependencies or adopt them deliberately.
- `pizzora-config/Cargo.toml:9-10`: `pizzora-core` and `serde` have no source use in the crate; remove them after confirming no intentional linkage requirement.
- `pizzora-uniffi/Cargo.toml:21-22`: `serde`/`serde_json` are used only by tests and belong in `[dev-dependencies]`.
- `pizzora-uniffi/Cargo.toml:20`: the UUID `v4` feature is not used by current source; remove it unless planned API work needs generation.

### 7.3 Concrete ownership/allocation cleanup

**Severity:** Low
**Practice:** Chapters 1.1 and 3.2 — remove redundant clones; Chapter 3.4 — avoid intermediate collections

The opt-in lint pass found eight `redundant_clone` diagnostics, two `needless_collect` diagnostics, and two `assigning_clones` diagnostics:

- Redundant clones: `pizzora-api/src/unit_tests.rs:633`; `pizzora-api/tests/common/m5/fixtures.rs:233`; `pizzora-core/tests/phase8_golden_parity_tests.rs:749,755,761`; `pizzora-core/tests/unit_and_edge_tests.rs:515`; `pizzora-db/src/ws_tickets.rs:151`; `pizzora-uniffi/src/lib.rs:2281`.
- Needless collections: `pizzora-api/tests/m5_catalog_contracts.rs:106`; `pizzora-uniffi/src/lib.rs:1959`.
- Assigning clones: `pizzora-payments/src/webhook.rs:55,96`; use `clone_from` where ownership semantics permit or restructure the assignment.

These are localized cleanups, not evidence of a workspace-wide cloning problem. Many other owned DTO conversions and `Arc` clones are justified and should remain.

### 7.4 Public documentation and executable examples

**Severity:** Low, systemic
**Practice:** Chapters 5.2 and 8 — document public behavior, errors, panics, and usage

An opt-in `missing_docs` rustdoc pass produced **2,952 workspace diagnostics across 107 files**. Counts include public fields and enum variants, so they should not be treated as 2,952 independent defects; they demonstrate that documentation coverage is not mechanically enforced.

| Crate | `missing_docs` diagnostics |
|---|---:|
| `pizzora-api` | 1,056 |
| `pizzora-auth` | 181 |
| `pizzora-config` | 118 |
| `pizzora-core` | 409 |
| `pizzora-db` | 564 |
| `pizzora-payments` | 151 |
| `pizzora-uniffi` | 312 |
| `pizzora-workers` | 161 |
| **Total** | **2,952** |

The pedantic/nursery pass additionally reported:

- **327 `missing_errors_doc`** diagnostics for public functions returning `Result` without `# Errors` documentation.
- **11 `missing_panics_doc`** diagnostics: `pizzora-api/src/services/slots.rs:13`; `pizzora-auth/src/email.rs:247,257,266`; `pizzora-config/src/outbox_crypto.rs:115`; `pizzora-core/src/cart_validation.rs:468`; `pizzora-payments/src/in_memory_gateway.rs:71,84,97,105`; `pizzora-payments/src/signatures.rs:7`.
- **Zero doc-tests** across all eight crates, so no public API example is executable documentation.

`pizzora-core/src/lib.rs` and `pizzora-uniffi/src/lib.rs` also lack crate-level `//!` documentation. Other crates often have useful crate/module documentation, but many public services, DTOs, traits, and error contracts remain undocumented.

**Recommended fix:** Prioritize public traits, service entry points, security-sensitive code, machine-readable error codes, and FFI types. Add `# Errors`, genuine panic conditions, and small runnable examples where they help consumers. Enable `missing_docs`, `missing_errors_doc`, and `missing_panics_doc` incrementally rather than inserting empty comments to satisfy lints.

### 7.5 Function/file complexity requires targeted, not mechanical, refactoring

**Severity:** Recommendation
**Practice:** Chapters 1.6 and 8.5 — extract named helpers when they clarify behavior, not merely to reduce lines

The opt-in pass reported **92 `too_many_lines`** and **21 `cognitive_complexity`** diagnostics across production and test code. Highest-value production review points include:

- `pizzora-api/src/services/checkout.rs:42` — 662 lines, complexity 51/25.
- `pizzora-uniffi/src/lib.rs:1522` — 423 lines, complexity 27/25.
- `pizzora-core/src/cart_validation.rs:692` — 396 lines, complexity 36/25.
- `pizzora-api/src/main.rs:27` — complexity 55/25.
- `pizzora-api/src/routes/realtime.rs:78` — complexity 53/25.
- `pizzora-db/src/migrator.rs:317` — complexity 41/25.
- `pizzora-payments/src/reconciliation.rs:67` — complexity 43/25.
- `pizzora-workers/src/email_dispatch.rs:48` — complexity 44/25.
- `pizzora-auth/src/service.rs:389` — complexity 34/25.

Extract pure validation, mapping, payload/audit construction, and independently testable decisions. Keep one transactional boundary where atomicity requires it, and do not introduce boolean-flag helpers solely to deduplicate similar SQL or branches. Large integration tests are addressed separately in TEST-05.

### 7.6 Numeric casts need case-by-case boundary review

**Severity:** Recommendation; localized issues are listed separately
**Practice:** Chapters 1.2 and 3 — preserve numeric invariants and avoid silent truncation

Pedantic Clippy emitted **37** cast diagnostics: 13 `cast_possible_truncation`, 13 `cast_possible_wrap`, and 11 `cast_sign_loss`. Not every cast is wrong—some are bounded by prior validation or test protocol widths—but each should have an explicit invariant or checked conversion.

Production locations to review first include:

- API: `src/middleware.rs:148,243`; `src/services/cart.rs:506,670`; `src/services/owner.rs:104`; `src/services/realtime.rs:289`.
- Core: `src/pricing.rs:684`.
- DB: `src/audit.rs:200,202`; `src/migrator.rs:232,1099`; `src/notifications.rs:234`; `src/outbox.rs:330`; `src/redis.rs:179`.
- Payments: `src/outbox_dispatch.rs:110,322`.
- UniFFI: `src/lib.rs:2530,2538,2591`.
- Workers: `src/email_dispatch.rs:283`; `src/metrics.rs:327`.

Use `TryFrom`/`try_into`, `checked_*`, or a documented clamp at trust boundaries. Do not replace a correct protocol conversion blindly; add a boundary test proving the intended behavior.

## 8. Complete opt-in lint census

The following command was run in addition to the project's required Clippy gate:

```bash
cargo clippy --workspace --all-targets --all-features --locked \
  --message-format=json -- -W clippy::pedantic -W clippy::nursery
```

Counts below are **1,235 unique diagnostics**, deduplicated across Cargo targets by file, line, lint, and message. They are leads for review, not 1,235 mandatory changes.

### 8.1 Diagnostics per crate

| Crate | Opt-in Clippy diagnostics |
|---|---:|
| `pizzora-api` | 522 |
| `pizzora-auth` | 79 |
| `pizzora-config` | 43 |
| `pizzora-core` | 65 |
| `pizzora-db` | 264 |
| `pizzora-payments` | 134 |
| `pizzora-uniffi` | 49 |
| `pizzora-workers` | 70 |
| **Total** | **1,235** |

### 8.2 Every lint category observed

| Lint | Count | Primary disposition |
|---|---:|---|
| `missing_errors_doc` | 327 | Documentation |
| `needless_raw_string_hashes` | 303 | Optional style cleanup |
| `must_use_candidate` | 148 | Public API annotation review |
| `too_many_lines` | 89 | Targeted structure review |
| `missing_const_for_fn` | 56 | Optional API/optimization review |
| `doc_markdown` | 32 | Documentation formatting |
| `map_unwrap_or` | 30 | Idiomatic `Option`/`Result` cleanup |
| `cognitive_complexity` | 21 | Targeted structure review |
| `similar_names` | 20 | Readability |
| `redundant_closure_for_method_calls` | 19 | Idiomatic iterators |
| `cast_possible_truncation` | 13 | Correctness review |
| `cast_possible_wrap` | 13 | Correctness review |
| `match_same_arms` | 13 | Readability/exhaustiveness review |
| `needless_pass_by_value` | 12 | Ownership/API constraint review |
| `cast_sign_loss` | 11 | Correctness review |
| `missing_panics_doc` | 11 | Documentation |
| `option_if_let_else` | 10 | Idiomatic `Option` handling |
| `ignored_unit_patterns` | 10 | Explicit unit matching |
| `redundant_clone` | 8 | Fix; see section 7.3 |
| `redundant_pub_crate` | 8 | Visibility cleanup |
| `struct_excessive_bools` | 5 | Domain-type design review |
| `return_self_not_must_use` | 5 | Builder API annotation |
| `unnested_or_patterns` | 5 | Pattern readability |
| `significant_drop_tightening` | 5 | Lock/drop timing review |
| `items_after_statements` | 5 | Source organization |
| `missing_fields_in_debug` | 5 | Review without exposing redacted secrets |
| `single_match_else` | 4 | Idiomatic control flow |
| `useless_let_if_seq` | 4 | Control-flow simplification |
| `cast_lossless` | 4 | Use infallible `From` conversions |
| `match_wildcard_for_single_variants` | 3 | Future-exhaustiveness review |
| `elidable_lifetime_names` | 3 | Lifetime readability |
| `needless_continue` | 2 | Control-flow simplification |
| `if_not_else` | 2 | Readability |
| `needless_collect` | 2 | Fix; see section 7.3 |
| `cast_precision_loss` | 2 | Numeric semantics review |
| `assigning_clones` | 2 | Fix; see section 7.3 |
| `range_plus_one` | 2 | Inclusive-range idiom |
| `unnecessary_struct_initialization` | 1 | Initialization cleanup |
| `manual_let_else` | 1 | Use `let-else` |
| `unnecessary_wraps` | 1 | API-18 |
| `format_push_string` | 1 | Use `write!` where appropriate |
| `checked_conversions` | 1 | Checked conversion idiom |
| `semicolon_if_nothing_returned` | 1 | Return-style cleanup |
| `too_long_first_doc_paragraph` | 1 | Documentation readability |
| `many_single_char_names` | 1 | Readability |
| `manual_string_new` | 1 | Idiomatic string construction |
| `derive_partial_eq_without_eq` | 1 | Trait semantics review |
| `unnecessary_literal_bound` | 1 | Bound simplification |
| `struct_field_names` | 1 | Naming review |

To reproduce the documentation count:

```bash
RUSTDOCFLAGS='-Wmissing_docs' cargo doc --workspace --all-features \
  --locked --no-deps --message-format=json
```

## 9. Verified good practices and reviewed non-issues

The following areas were checked and should be preserved:

- **Toolchain/CI discipline:** Rust 1.88.0 is pinned; CI runs formatting, locked all-target/all-feature Clippy with warnings denied, workspace check, regular tests, and serial ignored integration tests.
- **Formatting/default lints:** The complete workspace passes `rustfmt`, standard Clippy with warnings denied, and `clippy::perf` with warnings denied.
- **No unsafe Rust:** No `unsafe` block, function, or implementation was found in the 135-file scope. Raw-pointer/type-state changes are not needed to address the findings.
- **No lingering explicit markers:** No `TODO`, `FIXME`, `HACK`, or `XXX` marker was found. Known M5 discrepancies are represented in a typed gap register rather than unowned TODO comments.
- **Library error design:** Crates consistently use `thiserror`, typed variants, `?`, `map_err`, and `let-else`; `anyhow` is not propagated through library APIs.
- **Core architecture:** `pizzora-core` remains free of runtime, database, HTTP, crypto, and FFI dependencies. Its order/payment transitions are exhaustive pure enum logic; adding type-state generics would be unnecessary complexity for these simple states.
- **Dynamic dispatch is justified:** `Arc<dyn ...>` and `BoxFuture` occur at storage, gateway, cache, email, and probe boundaries where object safety/runtime substitution is required. No case for replacing these boundaries with generics was established.
- **Async pointer choices:** Shared providers use `Arc` with `Send + Sync`; `tokio::sync::Mutex` is used where guards cross `.await`, while synchronous locks reviewed in test mocks do not span `.await`.
- **Secret handling:** Configuration and gateway credentials use `Zeroizing`, redacted `Debug`, sanitized errors, and production-default rejection. HMAC verification uses raw bytes and constant-time comparison.
- **FFI defensiveness:** UniFFI UUID/size parsing returns errors, mutex poisoning is recovered, and the core crate remains independent of UniFFI.
- **Database concurrency:** Several sensitive flows correctly use transaction-scoped locks, advisory locks, deterministic lock ordering, idempotency constraints, and post-commit side effects.
- **Test coverage:** The suite includes parity vectors, business rules, arithmetic boundaries, malformed input, security/RBAC/IDOR cases, concurrency, idempotency, replay, and live PostgreSQL/Redis integration. All 193 discovered tests passed in this audit (141 regular plus 52 separately invoked ignored integration tests, including the five `pg18_m5_catalog` tests).
- **Test-only panics:** Most `unwrap`/`expect` usage is confined to tests and fixtures, where the handbook permits it. Specific production/fallback panics are reported individually instead of applying a blanket ban.
- **Request limits:** A potential DELETE body-limit concern was checked and rejected: the custom middleware covers DELETE even though Axum's default body limit is disabled.
- **Redaction-aware `Debug`:** `missing_fields_in_debug` suggestions must not be “fixed” by exposing deliberately omitted secrets.

## 10. Recommended remediation order

1. **Stop possible event loss and abuse first:** RT-01, API-01, API-02, and CORE-01. Add regression tests before/alongside behavior changes.
2. **Make state transitions reliable:** DB-02, RT-02, AUTH-01, PAY-01, PAY-02, and CFG-01.
3. **Correct misleading contracts and fixtures:** TEST-01, API-03, OPENAPI-ITEM-ROUTES, and the Q/B-20 discrepancies after the required owner decisions.
4. **Remove hot-path avoidable work:** DB-01, API-04, API-07, and DB-03; benchmark database changes in release mode.
5. **Strengthen tests that can false-pass:** TEST-02 through TEST-09, prioritizing WebSocket close/replay and permission enforcement.
6. **Handle bounded reliability/observability findings:** API-05 through API-18, DB-04 through DB-09, PAY-03 through PAY-05, and WORK-01 through WORK-03.
7. **Reduce maintenance friction incrementally:** documentation, `allow`-to-`expect`, dependency cleanup, redundant clones/collections, and targeted complexity extraction. Do not enable all pedantic lints as denied warnings in one change.

## 11. Complete Rust file coverage

“Reviewed” means included in source/static analysis and relevant build/test targets; it does not mean every file has an issue or that statement/branch coverage was measured.

| Crate | Rust files | Lines | Review result |
|---|---:|---:|---|
| `pizzora-api` | 55 | 25,695 | Findings in production routes/services/middleware/metrics/OpenAPI and tests; remaining files reviewed with no additional discrete finding. |
| `pizzora-auth` | 10 | 3,551 | Outbox concurrency, dependency-linkage, email/test/documentation findings. |
| `pizzora-config` | 4 | 1,647 | Environment panic, dependency, parsing-structure, and documentation findings. |
| `pizzora-core` | 15 | 5,657 | Contract, arithmetic, ownership, test, and documentation findings. |
| `pizzora-db` | 13 | 7,474 | Query, Redis, concurrency, error-mapping, module, test, and documentation findings. |
| `pizzora-payments` | 22 | 5,737 | Outbox, webhook, HTTP, test-double, metric, duplication, and documentation findings. |
| `pizzora-uniffi` | 2 | 3,165 | Adapter structure, dependency, FFI error, ownership, and documentation findings. |
| `pizzora-workers` | 13 | 3,763 | Retry, dead-letter, metrics, task-join, helper, test, and documentation findings. |
| **Total** | **134** | **56,689** | **100% of discovered Rust source files included** |

The appendix below lists every audited file. Paths are relative to `rust/crates/`; issue IDs are documented above, while “no discrete finding” means only systemic lint/documentation observations may still apply.

### 11.1 `pizzora-api` — 55 files

| File | Audit outcome |
|---|---|
| `pizzora-api/src/dto.rs` | Reviewed; systemic public-documentation diagnostics. |
| `pizzora-api/src/error.rs` | API-03; systemic documentation diagnostics. |
| `pizzora-api/src/extractors.rs` | Reviewed; no discrete finding beyond documentation. |
| `pizzora-api/src/health.rs` | Reviewed; no discrete finding. |
| `pizzora-api/src/lib.rs` | Reviewed; public-item documentation findings. |
| `pizzora-api/src/listener.rs` | Complexity review in section 7.5; no correctness finding. |
| `pizzora-api/src/main.rs` | Complexity review in section 7.5. |
| `pizzora-api/src/metrics.rs` | API-01, API-13; unused-exporter dependency note. |
| `pizzora-api/src/middleware.rs` | API-01, API-02, API-14; numeric-cast review. |
| `pizzora-api/src/openapi.rs` | OPENAPI-ITEM-ROUTES; complexity review. |
| `pizzora-api/src/rate_limit.rs` | API-02 call path; poison-policy note in API-10. |
| `pizzora-api/src/router.rs` | OPENAPI-ITEM-ROUTES comparison; complexity review. |
| `pizzora-api/src/routes/auth.rs` | Reviewed; typed errors and no production panic found. |
| `pizzora-api/src/routes/catalog.rs` | TEST-03 enforcement coverage; public documentation. |
| `pizzora-api/src/routes/commerce.rs` | API-16; TEST-03 enforcement coverage. |
| `pizzora-api/src/routes/kitchen.rs` | API-16. |
| `pizzora-api/src/routes/mod.rs` | Reviewed; module/public documentation. |
| `pizzora-api/src/routes/ops.rs` | Reviewed; no discrete finding. |
| `pizzora-api/src/routes/orders_payments.rs` | API-16, API-17. |
| `pizzora-api/src/routes/owner_ops.rs` | API-16; TEST-03 enforcement coverage. |
| `pizzora-api/src/routes/realtime.rs` | RT-01, RT-02, API-16; complexity review. |
| `pizzora-api/src/routes/users.rs` | Reviewed; no discrete finding. |
| `pizzora-api/src/services/cart.rs` | API-04 context, API-11; numeric-cast and allocation review. |
| `pizzora-api/src/services/catalog.rs` | API-04, API-12; complexity review. |
| `pizzora-api/src/services/catalog_cache.rs` | Reviewed; no discrete finding. |
| `pizzora-api/src/services/categories.rs` | API-15. |
| `pizzora-api/src/services/checkout.rs` | API-09, API-12, API-18; complexity review. |
| `pizzora-api/src/services/config.rs` | API-12 consistency comparison; no separate defect asserted. |
| `pizzora-api/src/services/images.rs` | API-05, API-06. |
| `pizzora-api/src/services/kitchen.rs` | API-09; lint suppression in section 7.1. |
| `pizzora-api/src/services/mod.rs` | Reviewed; public-module documentation. |
| `pizzora-api/src/services/owner.rs` | Snapshot recommendation and numeric-cast review. |
| `pizzora-api/src/services/pricing.rs` | API-12; Q-1/Q-2/Q-3 recorded-gap call path. |
| `pizzora-api/src/services/realtime.rs` | RT-01 service behavior, API-10; numeric-cast/complexity review. |
| `pizzora-api/src/services/recipes.rs` | API-07, API-08. |
| `pizzora-api/src/services/reporting.rs` | Complexity review; no discrete correctness finding. |
| `pizzora-api/src/services/slots.rs` | Clamp recommendation; panic/complexity documentation review. |
| `pizzora-api/src/services/zones.rs` | Delete-guard recommendation; systemic documentation. |
| `pizzora-api/src/state.rs` | Reviewed; public documentation and optional style diagnostics. |
| `pizzora-api/src/storage.rs` | API-05; object-safe dynamic dispatch reviewed as justified. |
| `pizzora-api/src/unit_tests.rs` | Redundant clone and long-test diagnostics. |
| `pizzora-api/tests/common/mod.rs` | TEST-07, TEST-08, TEST-10; module-wide `allow(dead_code)`; numeric/style review. |
| `pizzora-api/tests/common/m5/contract.rs` | TEST-03, TEST-06, recorded contract debt; positive `expect` example. |
| `pizzora-api/tests/common/m5/fixtures.rs` | TEST-01; redundant clone. |
| `pizzora-api/tests/common/m5/harness.rs` | TEST-07. |
| `pizzora-api/tests/common/m5/mod.rs` | Reviewed; hermetic boundary is clearly documented. |
| `pizzora-api/tests/m5_catalog_contracts.rs` | TEST-02, TEST-03, OPENAPI-ITEM-ROUTES; needless collection. |
| `pizzora-api/tests/m5_commerce_contracts.rs` | TEST-02, TEST-03, TEST-05, TEST-06. |
| `pizzora-api/tests/m5_coupons_contracts.rs` | TEST-03, OPENAPI-ITEM-ROUTES. |
| `pizzora-api/tests/m5_delivery_contracts.rs` | TEST-03, OPENAPI-ITEM-ROUTES. |
| `pizzora-api/tests/pg18_http_contracts.rs` | TEST-05; API-16 stability evidence; extensive live coverage passed. |
| `pizzora-api/tests/pg18_m48_database_integrity.rs` | TEST-11; all three live tests passed. |
| `pizzora-api/tests/pg18_m49_cross_cutting.rs` | TEST-04; all three live tests passed. |
| `pizzora-api/tests/pg18_phase8_reorder.rs` | TEST-01 authoritative price comparison; all six live tests passed. |
| `pizzora-api/tests/pg18_realtime_ws.rs` | TEST-04, TEST-05, TEST-09; RT-01 coverage gap; all eight current live tests passed. |

### 11.2 `pizzora-auth` — 10 files

| File | Audit outcome |
|---|---|
| `pizzora-auth/src/bootstrap.rs` | Reviewed; public documentation findings only. |
| `pizzora-auth/src/email.rs` | AUTH-03, AUTH-04; panic-documentation review. |
| `pizzora-auth/src/error.rs` | Reviewed; layered error design is sound, documentation incomplete. |
| `pizzora-auth/src/jwt.rs` | Reviewed; strict verification is sound, public documentation incomplete. |
| `pizzora-auth/src/lib.rs` | AUTH-02, AUTH-05; long live integration test in TEST-05 class. |
| `pizzora-auth/src/outbox_crypto.rs` | Lint suppression and public documentation; crypto/error handling otherwise reviewed positively. |
| `pizzora-auth/src/password.rs` | Reviewed; resource guards and parameter documentation are good. |
| `pizzora-auth/src/rbac.rs` | Reviewed; dynamic dispatch is justified, public documentation incomplete. |
| `pizzora-auth/src/service.rs` | AUTH-01; complexity review; fixed dummy-hash `expect` explicitly accepted. |
| `pizzora-auth/src/ws_ticket.rs` | Reviewed; public documentation only. |

### 11.3 `pizzora-config` — 4 files

| File | Audit outcome |
|---|---|
| `pizzora-config/src/lib.rs` | CFG-01, CFG-02, CFG-04; unused dependency and public documentation findings. |
| `pizzora-config/src/database_url.rs` | CFG-02; documentation/style review. |
| `pizzora-config/src/outbox_crypto.rs` | CFG-03; panic/public documentation review. |
| `pizzora-config/src/storage.rs` | CFG-03; idiomatic `Option` and public documentation review. |

### 11.4 `pizzora-core` — 15 files

| File | Audit outcome |
|---|---|
| `pizzora-core/src/cart_sync.rs` | Reviewed; optional API annotations/documentation only. |
| `pizzora-core/src/cart_validation.rs` | CORE-01, CORE-03, CORE-04, CORE-06; panic/error documentation and complexity. |
| `pizzora-core/src/causal_tracker.rs` | CORE-02; public API annotations/documentation. |
| `pizzora-core/src/error.rs` | API-03 variant comparison; public documentation. |
| `pizzora-core/src/lib.rs` | Missing crate/public documentation; dependency purity verified. |
| `pizzora-core/src/money.rs` | Reviewed; error/example documentation only. |
| `pizzora-core/src/order_state.rs` | Reviewed; exhaustive pure transitions are good, optional annotations/docs remain. |
| `pizzora-core/src/payment_state.rs` | Reviewed; exhaustive pure transitions are good, optional annotations/docs remain. |
| `pizzora-core/src/pricing.rs` | CORE-02, CORE-06; lint suppressions, numeric cast, and error documentation. |
| `pizzora-core/src/storage_key.rs` | CORE-05. |
| `pizzora-core/tests/golden_parity_tests.rs` | TEST-13; long/complex test review. |
| `pizzora-core/tests/m3_business_rule_tests.rs` | TEST-12 artificial import reference. |
| `pizzora-core/tests/m3_core_parity_tests.rs` | Repeated `allow(dead_code)` suppressions. |
| `pizzora-core/tests/phase8_golden_parity_tests.rs` | TEST-13; redundant clones and pass-by-value review. |
| `pizzora-core/tests/unit_and_edge_tests.rs` | Redundant clone and long-test review. |

### 11.5 `pizzora-db` — 13 files

| File | Audit outcome |
|---|---|
| `pizzora-db/src/audit.rs` | DB-10; numeric-cast review. |
| `pizzora-db/src/coupons.rs` | DB-03; lint suppression and raw-string/style diagnostics. |
| `pizzora-db/src/error.rs` | DB-07; public documentation. |
| `pizzora-db/src/inventory.rs` | API-15 consistency note; lint suppression and style diagnostics. |
| `pizzora-db/src/lib.rs` | DB-07 re-export; inline tests reviewed and all regular/live tests passed. |
| `pizzora-db/src/migrator.rs` | DB-06; complexity, numeric-cast, and style review. |
| `pizzora-db/src/notifications.rs` | Lint suppression, numeric-cast and style review. |
| `pizzora-db/src/orders.rs` | DB-01, DB-05, DB-09; complexity and lint suppression. |
| `pizzora-db/src/outbox.rs` | PAY-01 authoritative implementation; numeric-cast/style review. |
| `pizzora-db/src/pool.rs` | Reviewed; bounded probe and pool behavior are sound. |
| `pizzora-db/src/redis.rs` | DB-02, DB-04, DB-11; numeric-cast review. |
| `pizzora-db/src/users.rs` | DB-08; lint suppression and public documentation. |
| `pizzora-db/src/ws_tickets.rs` | Redundant clone in tests; production ticket handling reviewed positively. |

### 11.6 `pizzora-payments` — 22 files

| File | Audit outcome |
|---|---|
| `pizzora-payments/src/capture.rs` | Lint suppressions and complexity review. |
| `pizzora-payments/src/dto.rs` | Reviewed; public documentation and redaction practices noted. |
| `pizzora-payments/src/error.rs` | Reviewed; typed error hierarchy is sound, public documentation incomplete. |
| `pizzora-payments/src/failed_webhook.rs` | Lint suppression; no additional discrete finding. |
| `pizzora-payments/src/gateway.rs` | Reviewed; object-safe gateway boundary is appropriate, docs incomplete. |
| `pizzora-payments/src/http_gateway.rs` | PAY-04, PAY-06. |
| `pizzora-payments/src/in_memory_gateway.rs` | PAY-05, PAY-08; panic documentation. |
| `pizzora-payments/src/lib.rs` | AUTH-02 analogous no-op linkage, PAY-07; multi-behavior unit test review. |
| `pizzora-payments/src/outbox_dispatch.rs` | PAY-01, PAY-02; numeric-cast/complexity review. |
| `pizzora-payments/src/receipts.rs` | Reviewed; good module documentation and validation tests. |
| `pizzora-payments/src/reconciliation.rs` | Complexity review; no separate correctness finding asserted. |
| `pizzora-payments/src/refund_ops.rs` | Complexity and audit-payload extraction review. |
| `pizzora-payments/src/repo.rs` | PAY-03 idempotency call path, PAY-07 exports, lint suppressions/dead fields. |
| `pizzora-payments/src/retry_and_verify.rs` | Complexity review; transaction/idempotency behavior reviewed positively. |
| `pizzora-payments/src/service.rs` | Reviewed; public documentation and optional iterator style only. |
| `pizzora-payments/src/signatures.rs` | Panic documentation; HMAC invariant and constant-time comparison accepted. |
| `pizzora-payments/src/status_map.rs` | `redundant_pub_crate` visibility cleanup; no behavior defect. |
| `pizzora-payments/src/verify_client.rs` | Reviewed; sanitized/network error behavior is otherwise sound. |
| `pizzora-payments/src/webhook.rs` | PAY-03; assigning-clone and complexity review. |
| `pizzora-payments/tests/common/mod.rs` | Lint suppressions and long helper/test review; shared setup is appropriate. |
| `pizzora-payments/tests/pg18_capture_webhook_reconciliation.rs` | TEST-12 artificial import reference; long multi-behavior test. |
| `pizzora-payments/tests/pg18_retry_idempotency.rs` | Reviewed; live idempotency/conflict test passed. |

### 11.7 `pizzora-uniffi` — 2 files

| File | Audit outcome |
|---|---|
| `pizzora-uniffi/src/bin/uniffi_bindgen.rs` | Reviewed; no discrete finding beyond documentation. |
| `pizzora-uniffi/src/lib.rs` | CORE-01 path comparison, UNI-01, UNI-02, TEST-13; dependency/clone/collection/numeric-cast findings. |

### 11.8 `pizzora-workers` — 13 files

| File | Audit outcome |
|---|---|
| `pizzora-workers/src/broadcast.rs` | WORK-05; public documentation review. |
| `pizzora-workers/src/dispatcher.rs` | WORK-01 accounting path, WORK-03; lint suppression/complexity review. |
| `pizzora-workers/src/email_dispatch.rs` | PAY-01, PAY-02, WORK-02; numeric-cast/lint/complexity review. |
| `pizzora-workers/src/error.rs` | Reviewed; typed error hierarchy is sound, docs incomplete. |
| `pizzora-workers/src/expiry_sweep.rs` | Complexity review; no separate correctness finding. |
| `pizzora-workers/src/http.rs` | Reviewed; object-safe health probe is appropriate, docs incomplete. |
| `pizzora-workers/src/lib.rs` | AUTH-02 analogous no-op linkage; multi-behavior unit test review. |
| `pizzora-workers/src/main.rs` | Complexity review; binary error type is appropriate. |
| `pizzora-workers/src/metrics.rs` | WORK-01; numeric-cast and long-function review. |
| `pizzora-workers/src/reconciler.rs` | Complexity review; no separate correctness finding. |
| `pizzora-workers/src/runtime.rs` | WORK-04; public documentation review. |
| `pizzora-workers/src/sequencer.rs` | Reviewed; advisory-lock sequencing behavior and tests are sound. |
| `pizzora-workers/tests/pg18_workers.rs` | TEST-12; long multi-behavior live tests, all four passed. |

---

**Audit complete.** All discovered Rust files were included, all regular and ignored tests were executed successfully with the required services, and no Rust source file was edited by this review.
