# M6-OPS-T01 Implementation — Independent Review

**Verdict: ACCEPT**  
**Date:** 2026-12-17  
**Branch:** `rust-m4-auth`  
**HEAD:** `b7fb8bb6aa7d2f5021a7c8fdee255c122e7b1ef9` (ahead 10)  
**Scope:** Complete independent review of the M6-OPS-T01 Global API contract/OpenAPI implementation: modified `rust/crates/pizzora-api/src/openapi.rs` (6435/404), new `rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs` (684 lines, 8 tests), new `docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md` (105 lines), new `docs/reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md` (187 lines).

No P0/P1/P2 findings. One P3 report-accuracy observation recorded in §6 with a recommended correction at integration.

## 1. Independent inventory and parity verification

I re-derived the router inventory with my own balanced-paren scan and — critically — **executed the public `build_openapi_document("/")` function** via a temporary scratch test (created, run, captured 372 KB of emitted JSON to `/tmp/opencode/`, then deleted; `git status` verified clean of residue afterward) to analyze the **actual emitted document** rather than trusting source parsing or the implementor's test alone.

| Measure | Report claim | My independent count | Result |
|---|---|---|---|
| `.route()` call sites | 82 | 82 | PASS |
| Unique registered paths | 82 | 82, duplicates none | PASS |
| Explicit method registrations | 103 | 103 | PASS |
| GET / POST / PATCH / PUT / DELETE | 38/40/14/4/7 | 38/40/14/4/7 | PASS |
| `pub async fn` handlers | 103 | 103 | PASS |
| Undefined / unrouted / duplicate | 0/0/0 | 0/0/0 | PASS |
| Strict OpenAPI path keys (after) | 82 | 82 (emitted document) | PASS |
| Strict OpenAPI operations (after) | 103 | 103 (emitted document) | PASS |
| Method distribution (after) | 40/38/14/4/7 | 40/38/14/4/7 | PASS |
| Parity | 103/103 | 103/103; 0 missing; 0 contract-only | PASS |
| 4 previously missing operations present | yes | PATCH+DELETE `/api/v1/me/addresses/{id}`, POST `/api/v1/orders/{id}/reorder`, PATCH `/api/v1/owner/staff/{userId}` — all present | PASS |

The accepted 82-path/103-operation baseline is preserved with no drift; the implementation adds exactly the 3 missing paths and 4 missing operations.

## 2. Operation quality — deep sample across all route families

I inspected the emitted JSON for operations spanning every route family. Every sampled operation has:

- `summary` (non-empty), `description` (meaningful, behavior-accurate), and `tags` (correct domain family);
- `x-pizzora-auth` (PUBLIC / BEARER / WEBHOOK_SIGNATURE / WS_TICKET_OR_BEARER — distribution: 16 PUBLIC, 85 BEARER, 1 WEBHOOK_SIGNATURE, 1 WS_TICKET_OR_BEARER);
- `security` marking (empty array for public/webhook; `[{BearerAuth: []}]` for bearer/WS — matching the auth mode);
- `x-pizzora-permission` (exact RBAC permission string for gated routes; `null` for user-scoped bearer routes without RBAC — consistent with implemented behavior);
- `requestBody` with concrete `$ref` schemas where the handler accepts a body (53 operations), absent where not, and correct `required` semantics;
- `parameters` for every `{...}` path segment (required, in=path), plus query/header parameters where implemented (e.g., `If-Match` on cart PUT, `Idempotency-Key`/`X-Quote-Token` on checkout, `X-Razorpay-Signature`/`X-Razorpay-Event-ID` on webhook);
- success responses with concrete schemas (except naturally body-less 204/101);
- 4xx/5xx error responses with nested `ApiErrorEnvelope` or UD-10/UD-11 conflict envelopes (`QuoteStaleConflict`, `CartVersionConflict`) and `x-pizzora-error-codes` with operation-specific error codes.

Samples verified across: auth (register with 400 INVALID_EMAIL/INVALID_NAME/INVALID_PHONE/WEAK_PASSWORD + 409 EMAIL_ALREADY_EXISTS + 429 RATE_LIMITED), me/addresses PATCH+DELETE (ownership-scoped, `UpsertAddressRequest`/`AddressDto`), reorder POST (`ReorderResponseDto`, no body, 403 FORBIDDEN), staff PATCH (`UpdateStaffRequest`, `LAST_OWNER_PROTECTED` 409), cart PUT (UD-11 `If-Match` header, `CART_VERSION_CONFLICT` with `CartVersionConflict` envelope, all 8 unavailability codes on 422), quote POST (UD-10 description), checkout POST (`Idempotency-Key` required, `X-Quote-Token` optional, 200 replay vs 201 created, `QUOTE_STALE` with `QuoteStaleConflict`, 12 validation codes on 422), webhook POST (signature/event-ID header params, `GATEWAY_ORDER_MISMATCH` 409), KDS PATCH priority (`kds:prioritize`), owner recipes PUT (`owner:recipes_manage`), metrics GET (public, T03 deferral in description), WS GET (ticket/since_seq query, 101/401/426).

**PASS.**

## 3. No runtime behavior change

- `git diff --name-only` = only `rust/crates/pizzora-api/src/openapi.rs` (tracked); the 3 new files are untracked additions.
- `build_openapi_document(&str) -> Value` signature unchanged (line 3 of the new file).
- No router/handler/DTO/middleware/extractor/error/health/CI/manifest/lockfile change (`git diff -- Cargo.toml Cargo.lock` empty; no non-openapi.rs tracked change).
- Parity 103/103 in both directions proves no endpoint was added or removed.
- No compatibility shim, deprecated alias, or client change.
- **PASS.**

## 4. W-C HYBRID WebSocket artifacts

- **OpenAPI extension:** `GET /ws/v1/events` includes `x-pizzora-websocket` with contract path `docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md`, `protocol: websocket`, auth modes, query fields (`ticket`, `since_seq`), upgrade success 101 / failure 401+426, `server_to_client_frames` → `#/components/schemas/WsEventsFrame`, `replay_page_limit: 100`, `close_codes: {POLICY: 1008}`. Responses 101/401/426 documented.
- **Supplementary document** (`docs/M6_OPS_T01_WEBSOCKET_CONTRACT.md`, 105 lines): covers endpoint/ownership table, HTTP/101 handshake, 426 non-upgrade failure, ticket-or-bearer auth with `INVALID_WS_TICKET`/`UNAUTHORIZED`/`INVALID_TOKEN`/`SESSION_REVOKED`, `WsEventsFrame` field table (`type` EVENTS/HEARTBEAT, `events`, `server_high_water_seq`, `server_now`, `resumed_from_seq`), `since_seq` replay with 100-page bound / `has_more` / 1008 POLICY close / resume convergence, heartbeat fail-closed revalidation, ping/pong, oversized-frame close, error table, cross-artifact consistency rules, and explicit boundaries (no new WS endpoint/auth mode/frame type/replay policy).
- **Cross-references:** OpenAPI extension names the supplementary contract path; the contract names the OpenAPI artifact, extension key, and `WsEventsFrame` schema. Consistent. PASS.

## 5. Parity test review (P01–P08)

The 8 tests (all passing) are well-designed and hermetic (no DB/Redis/MinIO/socket/live API/AppState):

- **P01:** bidirectional method/path parity; registered and documented sets must be equal; asserted 103/103. PASS.
- **P02:** multiline/chained parser canaries (R14/R15/R16/R56/R57 groups) + the three baseline-missing paths + 82 handled-path canary. PASS.
- **P03:** auth mode, security array shape, and permission consistency against source-derived rules (public→empty security, bearer→BearerAuth, owner:*→owner: prefix, kds:*→kds: prefix, cart:manage on cart/quote, checkout:create on checkout, payments:retry_own on payment routes). PASS.
- **P04:** every operation has non-empty summary, non-empty responses with at least one success, correct request-body presence/requiredness against a curated 53-entry table, path parameters for every `{...}` segment; total operation count = 103. PASS.
- **P05:** nested `ApiErrorEnvelope` shape (error/correlation_id/timestamp with `ApiErrorDetail` code/message); every non-health/docs/metrics operation has at least one 4xx/5xx error response; every error response has non-empty `x-pizzora-error-codes` and a resolvable `#/components/schemas/` reference. PASS.
- **P06:** OpenAPI 3.1.0 version, paths object, BearerAuth security scheme, `x-pizzora-artifacts` object, recursive local `$ref` resolution across the entire document. PASS.
- **P07:** WS extension assertions (contract path, protocol, replay_page_limit 100, close 1008, WsEventsFrame ref, 101/401/426 responses) + 8 marker checks against the supplementary contract + explicit no-credential assertions (`postgres://`, `postgresql://` absent). PASS.
- **P08:** runtime drift protection: 82 `.route(` matches, 82 unique paths, 103 methods, 82 handled paths, 103 emitted operations. PASS.

No false-pass mechanism identified; assertions are specific and would fail on placeholder content, missing metadata, unresolved refs, or route drift. PASS.

## 6. Findings

### P3 — Implementation report's hermetic-workspace ignored-test count is inaccurate (121 vs. reproducible 135)

**Reference:** `docs/reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md:143` ("168 passed / 0 failed / 121 ignored").

My independent run of the same command at the same HEAD reproduces **168 passed / 0 failed / 135 ignored**. The passed/failed totals are correct; the prior consolidated baseline was 160/0/135 and the T01 test adds 8 non-ignored tests, so 135 is the arithmetically consistent count. The 121 figure is 14 short and does not match.

**Impact:** non-blocking. No ignored test is claimed as passing (the report explicitly states "The 121 ignored tests were not passing"); the passed/failed evidence is correct; no acceptance criterion depends on the ignored count. **Recommended correction at integration:** update the ignored count from 121 to 135 (or restate without a specific count). The same figure appears once in the report.

No P0/P1/P2 findings.

## 7. Authorized gate results (independently run)

| Command | My result |
|---|---|
| `cargo fmt --manifest-path …/rust/Cargo.toml --all -- --check` | PASSED, exit 0 |
| `cargo clippy --manifest-path …/rust/Cargo.toml --workspace --all-targets --all-features --locked -- -D warnings` | PASSED, exit 0 |
| `cargo check --manifest-path …/rust/Cargo.toml --workspace --all-features --locked` | PASSED, exit 0 |
| `cargo test … -p pizzora-api --test m6_ops_t01_openapi_contract --all-features --locked` | PASSED: **8 passed / 0 failed / 0 ignored** |
| `cargo test … --workspace --all-features --locked` | PASSED: **168 passed / 0 failed / 135 ignored** (135 = prior 135 baseline; the 8 new T01 tests are non-ignored) |

All gates green, matching the implementor's claims except the ignored count (P3 above). The 135 ignored tests are live-PostgreSQL or dedicated-process tests and were NOT EXECUTED (no live environment authorized).

## 8. Validation commands and results summary

- Git scope: `git status` (4 expected files + Android schema), `git diff --numstat` (6435/404 openapi.rs only), `git diff --name-only` (no non-openapi.rs tracked change), `git diff -- Cargo.toml Cargo.lock` (empty), `git diff --check` (exit 0).
- Router inventory: Python balanced-paren scan (82/82/103 with distribution; 103 handlers; 0/0/0).
- OpenAPI emission: temporary scratch test executing `build_openapi_document("/")` (created, run, deleted; tree clean of residue); Python analysis of the 372 KB emitted JSON (82 paths, 103 ops, 0 missing, 0 contract-only, 0 partial; detail/extension audit with security/auth/permission/error-code distributions; request-body presence audit; WS extension assertions).
- Deep sampling: 13 operations across all route families (auth, me/addresses new ops, reorder new op, staff new op, cart/UD-11, quote/UD-10, checkout, webhook, KDS, owner recipes, metrics, WS).
- Auth/WS source spot-checks: `orders:read_own`, `owner:staff_manage`, `WsEventsFrame`, `since_seq` confirmed in source.
- WS contract hygiene: 105 lines, covers all required items, no credentials.

## 9. Checks not run and rationale

No live database, Redis, MinIO, socket server, or external service was accessed (not authorized; not required for OpenAPI documentation). Worker Phase 2, committed-COD, M1-T03 status edit, roadmap synchronization, and generator-based OpenAPI were not performed (explicitly excluded). The temporary scratch test file used for document extraction was created and deleted within the review; the permanent tree contains no residue (`git status` verified after cleanup). Full `AGENTS.md`/CI corpus not re-read beyond assignment needs. The implementor's curation of error codes was spot-checked, not exhaustively verified against every handler branch (the report's §10 honestly notes this limitation).

## 10. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md` only.
- **Temporary files created and deleted:** `rust/crates/pizzora-api/tests/zzz_review_dump.rs` (scratch document-dump test; deleted after use; `git status` verified clean of residue).
- **Files not modified:** the implementation files, all roadmap records, and the untracked Android schema.
- **Git:** no commits, pushes, staging, worktree, or other Git mutations; the implementation remains uncommitted working-tree state.
- **Remaining limitations:** this review validates the implementation by static source analysis, hermetic test execution, and independent document-emission verification. It does not exercise each endpoint against a live server (not authorized or required for OpenAPI documentation), does not prove serde drift (existing DTO round-trip tests remain in the hermetic suite), and does not adjudicate the TASK_INDEX drift event (orchestrator-resolved operational history per the assignment).

## 11. Integration recommendation

**ACCEPT.** Proceed with orchestrator-owned commit and integration of the four-file implementation package. Non-blocking correction at integration: update the implementation report's hermetic-workspace ignored count from 121 to 135 (or restate without a specific count) so the test accounting is precise. The implementation correctly completes the global OpenAPI contract within the approved in-place strategy, implements the W-C HYBRID WebSocket artifacts with consistent cross-references, preserves all runtime behavior, passes all authorized gates, and makes no production-readiness or implementation-scope-exceeding claim.

## 12. Re-review — ignored-count correction applied

**Re-review verdict: ACCEPT**  
**Date:** 2026-12-17  
**Branch/HEAD:** `rust-m4-auth` at `b7fb8bb6aa7d2f5021a7c8fdee255c122e7b1ef9` (unchanged)

The original P3 (inaccurate ignored-test count) is resolved. No new finding was identified. The original ACCEPT verdict and P3 history in §1–§11 are retained; this section is the current verdict.

### Correction verification

- **Workspace result row (`:143`) — RESOLVED.** Now reads "168 passed / 0 failed / **135 ignored**" — matching my independently reproduced result exactly.
- **Dependent sentence (`:148`) — RESOLVED.** Now reads "The **135** ignored tests were **not passing**; they are live-PostgreSQL or dedicated-process tests discovered by the harness and were not executed because no live environment was authorized."
- **Zero occurrences of 121 — PASS.** `grep -c '121'` returns 0.
- **Exactly 2 occurrences of "135 ignored" — PASS.** As stated by the orchestrator.
- **No other content changed — PASS.** The correction descriptions, all other report sections (§1–§6, §8–§11), and the overall structure are unchanged from the originally reviewed text.
- **Arithmetic consistency — PASS.** Prior consolidated baseline 160/0/135 + 8 new non-ignored T01 tests = 168/0/135. ✓

### Checks not run and why

No builds, tests, database access, or Git mutations were run: documentation-only re-review of a numeric correction, application verification not applicable, assignment prohibits them. The implementation and all other evidence stand on the original review's verification, which is unchanged.

### Files changed, remaining limitations, and integration recommendation

- **Files changed by this re-review:** only `docs/reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md` (this section appended). The corrected implementation report was edited by Implementor A; nothing else was changed by this reviewer.
- **Remaining limitations:** unchanged from the original review.
- **Integration recommendation:** **ACCEPT.** Proceed with orchestrator-owned commit and integration of the four-file implementation package with the corrected report. The original P3 is fully resolved; no further correction or re-review is required.
