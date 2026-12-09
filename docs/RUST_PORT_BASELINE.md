# PIZZORA — Rust Backend Port M0 Baseline

| Field | Value |
|---|---|
| Audit phase | **M0 — repository and baseline verification only** |
| Audit date | 2026-12-02 |
| Audited repository | `/workspace/pizzabi` |
| Audited branch | `ui-ux-changes` |
| Exact audited HEAD | **`9e440ec02dc206a03d21154c471b345547cc6f3a`** |
| Audited tree | `4cf827e894fdebea2ef9be9bfa7b604679ca7419` |
| Report state | **AUDIT COMPLETE — READY FOR OWNER REVIEW** (M0 is *not* marked complete; completion requires explicit owner acceptance) |
| M1 verdict | **READY WITH BLOCKERS** |
| Production state | **NO-GO / NOT ASSESSED AS DEPLOYED. No cutover or Ktor retirement is approved.** |

> This is an evidence baseline, not an implementation authorization. No backend, migration, Android, authentication, payment, CI, Railway, or deployment source was changed. No database was contacted, no migration was executed, no live payment was made, no secrets were read, and no deployment operation was performed. The only new project files are this report and `docs/RUST_BACKEND_PORT_ROADMAP.html`.

> **M1 update (2026-12-02):** §1–§22 remain the frozen M0 evidence record. M1 reconciliation appended **§23 (conflict register and resolutions)**, updated the roadmap in place, and created `docs/RUST_PORT_ARCHITECTURE.md` (authoritative target architecture) and `docs/RUST_PORT_M1_REPORT.md`. Key reconciliation: the tracked accepted Phase 8 record (`docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`) pins the migration lineage `0001`–`0011` and the reorder wire contract, resolving C-01/C-02/C-04/C-13 at the evidence level; all owner-gated decisions remain open. See §23 and `docs/RUST_PORT_M1_REPORT.md`.

## Evidence discipline

All source statements below are evaluated at exact HEAD `9e440ec02dc206a03d21154c471b345547cc6f3a`, not at the older SHAs quoted in historical documents.

| Label | Meaning in this report |
|---|---|
| **VERIFIED** | Directly inspected source/configuration/Git state, or an operation actually executed during this M0 audit. |
| **PRIOR_EVIDENCE** | A historical report or test artifact was inspected, but its operation was not re-executed at this HEAD. These documents do not establish current runtime state. |
| **INFERRED** | A source-based interpretation requiring confirmation. |
| **UNVERIFIED** | Insufficient executed or external evidence. |
| **BLOCKED** | Required evidence or authorization is missing. |
| **OWNER_DECISION_REQUIRED** | An explicit owner decision is required; a recommendation is not approval. |

Route statuses have their specified meanings: `IMPLEMENTED_AND_VERIFIED`, `IMPLEMENTED_UNVERIFIED`, `PARTIALLY_IMPLEMENTED`, `NOT_IMPLEMENTED`, `CONTRACT_MISMATCH`, `BLOCKED`, and `NOT_APPLICABLE`. A handler's existence is never treated as route verification.

---

## 1. Executive summary

1. **The Rust port is substantial and its HTTP surface is path-complete.** All eight required crates exist. The Axum router registers **82 `.route()` calls comprising 103 method handlers** at `rust/crates/pizzora-api/src/router.rs:53-303`. Ktor exposes **103 HTTP method handlers plus one WebSocket upgrade** in the API process (104 entries including the four ops handlers), plus two worker-process endpoints (`/health/worker`, `/metrics` at `WorkerMain.kt:178,192`). After normalizing `{id}`-style parameters, **the Ktor HTTP path/method set and the Rust method-handler set are identical: 0 paths missing in Rust, 0 Rust-only paths** (`/ws/v1/events` has one Axum handler that serves both Ktor's plain GET and WebSocket registrations). **VERIFIED**
2. **Source coverage is not behavioral parity.** The audit classifies 96 shared method handlers `IMPLEMENTED_UNVERIFIED` and 7 `CONTRACT_MISMATCH` (email transport ×3, inventory adjust reason, reorder fallback/flagging, and Razorpay capture amount-mismatch audit ×2). No route is promoted to `IMPLEMENTED_AND_VERIFIED`: exact DTO/status/error/side-effect parity was **not** executed against a live system, and a matching path count alone proves nothing about wire behavior. **VERIFIED**
3. **Better Auth is absent, not integrated.** Both backends currently issue custom HS256 JWTs and own custom users, sessions, and refresh tokens. A search over `app`, `backend`, `rust`, `shared`, `infra`, `.github`, `.railway`, and `docs` found no Better Auth SDK, provider adapter, JWKS/introspection client, external identity schema, or Android Better Auth flow. Mandatory Better Auth remains an owner/architecture blocker. **VERIFIED**
4. **Mixed Rust-auth/Ktor-worker operation is unsafe.** Ktor's internal command set contains only `PAYMENT_GATEWAY_ORDER_REQUESTED` and `REFUND_REQUESTED` (`RealtimeEventMapper.kt:21-24`); it does **not** filter `EMAIL_DELIVERY_REQUESTED`. A Ktor worker can claim a Rust-created email command, broadcast its metadata, and mark it dispatched without sending SMTP. Rust filters all three internal commands (`pizzora-workers/src/lib.rs:84-85`, `broadcast.rs:74-75`). **VERIFIED**
5. **The current branch owns a UI-lineage migration set, not the nightly builder lineage.** Flyway `V1`–`V3` and SQLx `0001`–`0003` are byte-identical (SHA-256-confirmed). This branch's SQLx migrations are `0004_product_toppings` through `0011_modifier_indexes` (UI lineage; 51 tables, 25 indexes expected by `migrator.rs:918-921`). The `origin/nightly` branch carries a *different* `0004_custom_pizza_builder.sql` with colliding version numbering; merging the branches is not clean (`git merge-tree` reports conflicts including `migrator.rs`, `dto.rs`, and `CartDto.kt`). `0012`+ do not exist; the proposed `V12–V19` reissue and `0020`–`0027` redesign are documents only. **VERIFIED; sequence approval OWNER_DECISION_REQUIRED**
6. **Hermetic Rust tests pass; live integration remains unproven.** During this M0 audit, `cargo test --workspace` (pinned toolchain 1.88.0) completed successfully at exact HEAD: **67 passed, 0 failed, 21 ignored**. Every ignored test requires a live PostgreSQL 18.6 instance. No database-backed route, worker, migration, or payment test was run. **VERIFIED**
7. **Railway/rollback evidence is partial.** IaC defines Rust API+worker with a pre-deploy `--migrate-only` step, but no live deployment evidence exists at this HEAD. Railway's Ktor rollback definition restores only the API, not the worker. The production smoke script tests only invalid-webhook rejection and can print PASS while skipping authenticated checks. **VERIFIED assets; deployment UNVERIFIED**
8. **Phase 8 native-bridge defects are still present in source.** UniFFI's half-and-half validation compares topping **prices** (`i64` extras) rather than topping IDs (`lib.rs:432-434,883-901`); validation issue codes are emitted as Rust debug names via `format!("{:?}")` (`lib.rs:1045`); and `UniffiRustDomainBridge.kt` does not consume the six Phase 8 exports (`pricing_validate_half_and_half`, `cart_validate_with_modifiers`, `reorder_validate_items`, `catalog_check_modifier_availability`, and pricing helpers), so Android silently uses the Kotlin fallback (`PlatformRustDomainBridgeProvider.kt` returns `null`). **VERIFIED source**

**M1 interpretation:** M1 may begin as an architecture/owner-decision phase, but database implementation and later phases are blocked. Better Auth, the post-V4/V11 migration sequence decision, the 7 contract mismatches, mixed-worker ownership, and exact-HEAD live evidence must be dispositioned explicitly. Staging success, whenever later obtained, will not authorize production cutover.

---

## 2. Verified repository baseline

| Item | Result | Evidence |
|---|---|---|
| Repository root | `/workspace/pizzabi` | `git rev-parse --show-toplevel` — **VERIFIED** |
| Branch | `ui-ux-changes` | `git status --porcelain=v2 --branch` — **VERIFIED** |
| HEAD | `9e440ec02dc206a03d21154c471b345547cc6f3a` | `branch.oid` / `git rev-parse HEAD` — **VERIFIED** |
| HEAD tree | `4cf827e894fdebea2ef9be9bfa7b604679ca7419` | `git rev-parse HEAD^{tree}` — **VERIFIED** |
| Upstream | `origin/ui-ux-changes` | porcelain branch header — **VERIFIED** |
| Relationship | `+0 -0`; local HEAD and local remote-tracking ref both equal the audited SHA | `git rev-list --left-right --count HEAD...origin/ui-ux-changes` returned `0 0` — **VERIFIED** |
| Remote | `origin git@github.com:imanpr33trai/pizzabi.git` for fetch and push | `git remote -v` — **VERIFIED** |
| Network freshness | No `fetch` or remote mutation was performed; `0/0` describes the local remote-tracking ref, not a fresh server attestation | operation boundary — **VERIFIED** |
| Main/nightly refs at audit | `origin/main=415c17bbb38d80abfbf4ed1e22e5d17b2ca44191`; `origin/nightly=29c79167b571959180b0a3becc9ba99c0aea55f0`; `origin/ui-ux-nightly-integration=1b6f6b4c4bc0a7740fc52076f87320825aaeaeec` | local refs — **VERIFIED** |
| Branch divergence | Merge-base with both `origin/main` and `origin/nightly` is `f0da67a8f3d986b96867e789afbe5f9b8117c70b`; HEAD is 18–19 ahead / 43 behind each. The common-ancestor migration tree contains only `0001`–`0003`; `origin/nightly` adds `0004_custom_pizza_builder.sql`, colliding with this branch's UI `0004` | `git merge-base`, `git rev-list --left-right --count`, `git ls-tree` — **VERIFIED** |
| Integration risk | `git merge-tree --write-tree HEAD origin/nightly` reports content conflicts in `app/src/main/java/com/example/cart/*`, `CustomerMenuScreen.kt`, `rust/crates/pizzora-api/src/dto.rs`, `rust/crates/pizzora-db/src/migrator.rs`, and `shared/contracts/.../CartDto.kt` | `git merge-tree` (dry-run only, nothing written to the working tree) — **VERIFIED** |

### Recent relevant commits

| SHA | Subject | M0 relevance |
|---|---|---|
| `9e440ec02dc206a03d21154c471b345547cc6f3a` | `chore(opencode): add cc-switch provider and remove committed proxy key` | Exact audited HEAD; differs from the Phase 8 integration commit `9a9cf38` only in `.opencode` provider configuration. |
| `31f24b0` | `chore(infra): add production, staging, and Railway env templates` | Environment template inventory (`infra/.env.*.example`). |
| `2c0f0c6` | `docs(phase9): add readiness, scope, architecture, and retirement plans` | Tracked Phase 9 planning documents (PRIOR_EVIDENCE inputs). |
| `17c66ee` | `chore: remove superseded Phase 8 workflow and stale Gradle metadata` | CI workflow set reduced to `security-and-ci.yml` and publishers. |
| `46d697f` / `b595f75` / `7fe817c` / `fe45f56` | Android desugaring and dependency pinning fixes | Android build reproducibility surface. |
| `5c21fa4` | `feat(phase8): complete modifiers, reorder, runtime QA and review` | Phase 8 feature set (modifiers, reorder, UniFFI exports) present at HEAD. |
| `897b8f9` | `feat(phase8): SQLx V4-V11 schema for extended pizza` | UI-lineage migrations `0004`–`0011` provenance. |
| `a332540` / `2d4a682` / `c9f10ab` | Phase 8 shared DTOs, Rust pricing, UniFFI exports | Extended-modifier contract surface. |

### Existing project documentation

- **Tracked** at HEAD: Phase 4–9 reports/assessments (`docs/PHASE4_*`–`docs/PHASE9_*`, 17 files), `docs/IN_APP_UPDATES.md`, and design notes. `docs/PHASE9_READINESS_ASSESSMENT.md:404` records the final Phase 9 verdict **`BLOCKED`**. These are **PRIOR_EVIDENCE**: they describe older SHAs and do not establish current state. **VERIFIED as existing documents; contents are historical.**
- **Untracked, preserved untouched** (14 files + 1 directory): `docs/BRANCH_INTEGRATION_AUDIT.md`, `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, `docs/INTEGRATION_PHASE0_BASELINE.md`, `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md`, `docs/OWNER_ARCHITECTURE_DECISIONS.md`, `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, `docs/UD05_OWNER_APPROVAL_REVIEW.md`, `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md`, `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, `docs/UI_INTEGRATION_FEATURE_MATRIX.md`, `docs/UI_INTEGRATION_FILE_OWNERSHIP.md`, `docs/interactive/ui-architecture-review.html`, and `app/schemas/com.example.core.database.PizzoraDatabase/4.json`. Their hashes are not commit-backed; preserve them and do not mistake their older HEADs for current state. **VERIFIED**
- `docs/OWNER_ARCHITECTURE_DECISIONS.md:26-40` records UD-01–UD-13 with **no full approvals**; UD-08, UD-09, and UD-13 carry `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` tags, and UD-06 is `UNRESOLVED — MORE EVIDENCE REQUIRED` (audit `PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`). **PRIOR_EVIDENCE**, reconciled with current source in this report.

---

## 3. Current Git state

### 3.1 State before M0 deliverables

`git diff --stat` and `git diff --cached --stat` were empty. There were **no staged or unstaged tracked modifications**. **VERIFIED**

The following 15 untracked paths existed before this audit and were preserved:

1. `app/schemas/com.example.core.database.PizzoraDatabase/4.json`
2. `docs/BRANCH_INTEGRATION_AUDIT.md`
3. `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`
4. `docs/INTEGRATION_PHASE0_BASELINE.md`
5. `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md`
6. `docs/OWNER_ARCHITECTURE_DECISIONS.md`
7. `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`
8. `docs/UD05_OWNER_APPROVAL_REVIEW.md`
9. `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md`
10. `docs/UD06_MIGRATION_HISTORY_AUDIT.md`
11. `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`
12. `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`
13. `docs/UI_INTEGRATION_FEATURE_MATRIX.md`
14. `docs/UI_INTEGRATION_FILE_OWNERSHIP.md`
15. `docs/interactive/ui-architecture-review.html`

Relevant artifact qualification:

- `app/schemas/com.example.core.database.PizzoraDatabase/4.json` records Room **version 4**, identity hash `cf5f9e2f74be149e61d12bc1a46ba118`, and a `cart_items` table carrying 27 columns including the Phase 8 modifier columns. It is **untracked** working-tree evidence, not a committed schema baseline. The committed `app/src/main/java/com/example/core/database/PizzoraDatabase.kt:18` still declares **`version = 3`** — a source/schema mismatch that must be dispositioned (UD-07). **VERIFIED**
- Ignored entries reported by `git status --short --ignored=matching`: `.gradle/`, `.kotlin/`, `app/build/`, `backend/build/`, `build/`, `debug.keystore`, `rust/target/`, `shared/contracts/build/`. No ignored file was cleaned or changed intentionally; the hermetic Cargo run wrote only normal build outputs under already-ignored `rust/target/`. **VERIFIED**

### 3.2 Worktrees observed, not touched

`git worktree list --porcelain` reported:

| Worktree | HEAD / state |
|---|---|
| `/workspace/pizzabi` | Current branch `ui-ux-changes` at audited HEAD. |
| `/home/remote/.local/share/opencode/worktree/ea3529/mattpocock` | Detached `4752c67e…`; **prunable**, gitdir target missing. |
| `/tmp/opencode/nightly-wt` | Detached `29c79167…`; **prunable**, gitdir target missing. |
| `/workspace/worktrees/pizzabi/glad-trout/pizzabi` | Detached `46d697f384ce2c9e2e2d993b18b39afc63cdf8f3`. |
| `/workspace/worktrees/pizzabi/steel-bell/pizzabi` | `main` at `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191`. |
| `/workspace/worktrees/pizzabi/vivid-gate/pizzabi` | `mattpocock` at `654444096e4e4287d4970197933b9ad9ee0488dd`. |

No worktree was pruned, repaired, switched, or inspected beyond Git metadata. **VERIFIED**

### 3.3 State after M0 deliverables

The final status is recorded in §22 after both documents and static QA are complete. No pre-existing untracked file was edited, moved, or removed.

## 4. Rust workspace inventory

Workspace evidence: `rust/Cargo.toml:15-57` declares workspace version 0.1.0 / edition 2021 and pins serde 1.0.219, uuid 1.11.0, **uniffi =0.29.3**, **sqlx =0.8.6** (runtime-tokio, tls-rustls-ring, postgres, uuid, chrono, json, migrate), redis 0.29.5, chrono 0.4.41, tokio 1.45.1, tracing-subscriber 0.3.19, zeroize 1.8.1, lettre 0.11.15, reqwest 0.12.15, **axum 0.8.4** (ws, macros), tower-http 0.6.4. `rust/Cargo.lock:1-4` is lockfile format v4; `rust/rust-toolchain.toml` pins Rust **1.88.0**. Axum, Tokio, Tower, SQLx, Redis, and UniFFI remain in use; no replacement framework was introduced. **VERIFIED**

| Crate | Responsibility, important modules and public interfaces | Dependencies / integration | Tests and completeness assessment |
|---|---|---|---|
| `pizzora-core` | Deterministic domain core: money/pricing, coupons, cart sync/validation, order/payment state machines, causal replay, storage keys, extended-modifier (Phase 8) pricing. Public exports at `src/lib.rs`; `PricingEngine` pricing helpers; half-and-half and standard-topping extra arithmetic. | Only serde/thiserror/uuid at runtime. Consumed by all domain-facing crates and UniFFI. | 21 tests passed (2 golden + 11 Phase 8 golden/validation + 8 unit/edge) in this M0 run. Live DB checkout is unverified. **Substantial core implementation; not full commerce verification.** |
| `pizzora-uniffi` | `lib` + `cdylib` and `uniffi-bindgen` binary. **24 `#[uniffi::export]` blocks** (`grep -c`) expose money/pricing/coupon helpers, order/payment transitions, cart sync, storage keys, causal tracker, and the Phase 8 extended-modifier exports (`pricing_calculate_standard_toppings_extra_paise:837`, `pricing_validate_half_and_half:850`, `cart_validate_with_modifiers:927`, `catalog_check_modifier_availability:1346`, `reorder_validate_items:1467`). | Depends only on core/uniffi/thiserror; not on auth or payments. | 11 tests passed. Known source defects: half-and-half validation keys toppings by **price** not ID (`:432-434,883-901`); issue codes emitted as debug names (`:1045`). Generated Kotlin exists only locally (`app/build/`, ignored); Android does not consume the Phase 8 exports (`UniffiRustDomainBridge.kt` contains none of them). **Bindings implemented; runtime unverified; defects open.** |
| `pizzora-config` | Environment parsing and fail-fast validation for DB/Redis/storage/SMTP/auth/outbox/workers/Razorpay/security (`src/lib.rs:36-275`), URL and outbox crypto/storage submodules; redaction/zeroization. `REDIS_REQUIRED` optional (`:112-114`). | Depends on core, serde, URL, base64, zeroize. Used by DB/auth/payments/API/workers. | 5 tests passed, including `production_fails_fast_without_leaking_secrets_in_errors_or_debug`. Production checks reject missing critical Razorpay/JWT/outbox values. **Good configuration baseline; external evidence still required.** |
| `pizzora-db` | SQLx pool, **migrator**, Redis, users, orders (incl. Phase 8 reorder with nil-UUID fallback `src/orders.rs:316-318`), coupons, inventory, audit, notifications, outbox, WS tickets. `src/pool.rs:16-76`; outbox claims `src/outbox.rs:90-179`. | Depends on core/config, SQLx, Redis, Tokio, chrono. Used by auth/payments/API/workers. | 7 tests passed, 3 live-PG tests ignored. Migration runner and schema services are implemented; live behavior unverified. **Incomplete live migration evidence.** |
| `pizzora-auth` | Custom Argon2id identity, HS256 JWT, DB sessions/refresh rotation, RBAC, WS tickets, sealed outbox email and SMTP. Public interfaces at `src/lib.rs:1-37`; `AuthService` methods at `src/service.rs:121-883` (`AuthTokensResponse` snake_case at `:75-80`); strict JWT at `src/jwt.rs:47-136`; RBAC at `src/rbac.rs:20-130`. | Depends on core/config/db plus Argon2/JWT/AES-GCM/Lettre/SQLx. Integrated into API and worker email dispatch. | 6 tests passed, 1 live-PG ignored. **Not Better Auth.** Ktor/Rust cross-issued session continuity is unexecuted; email architecture differs from Ktor. |
| `pizzora-payments` | Razorpay receipts, retry/idempotency, capture, client verify, webhooks, refunds, gateway clients, reconciliation, outbox dispatch (19 modules in `src/`). HMAC at `src/signatures.rs:7-58`; retry at `src/retry_and_verify.rs:24-285`; webhook at `src/webhook.rs:25-275`; capture guard at `src/capture.rs:100-160`. | Depends on core/config/db, reqwest/HMAC/SQLx. Used by API and workers. | 6 tests passed, 2 live-PG ignored. Creation/signature/refund/reconciliation source is broad; the capture amount-mismatch audit divergence is confirmed (§12). **No live transaction or sandbox test performed.** |
| `pizzora-workers` | Standalone Tokio worker binary and library: sequencer, payment/email/broadcast dispatcher, expiry, reconciler, metrics/health. Composition at `src/runtime.rs:44-213` (`spawn_background_loops:134-180` spawns 4 loops; `shutdown_and_drain:191-212`); entry point `src/main.rs:21-94`. Internal command filter includes all three commands (`src/lib.rs:84-85`). | Depends on core/config/db/auth/payments, Axum/Tokio. Separate process from API; Redis Pub/Sub subscriber remains in API. | 4 tests passed, 4 live-PG ignored. Loops use `tokio::spawn` without a per-loop panic-restart supervisor; drain timeout only logs. **Transfer is implemented in source, not operationally verified.** |
| `pizzora-api` | Axum API+WebSocket server, middleware, routing, OpenAPI, DTOs, state, health, metrics and service orchestration. **82 `.route()` calls / 103 method handlers** at `src/router.rs:53-303`. | Depends on all server crates except UniFFI/workers; deliberately has zero worker-loop coupling. Tower middleware at `src/middleware.rs:30-296`. | 7 hermetic tests passed; 11 live-PG API integration tests ignored (3 HTTP-contract + 5 Phase 8 reorder + 3 realtime/WS). OpenAPI is incomplete; `/metrics` is publicly registered (`router.rs:58`), CORS allows `Any` (`:35-36`), and `--bootstrap-owner` auto-provisioning remains (`main.rs:33,87-108`). **Implemented but not production-ready.** |

### Configuration, error handling, logging, middleware and lifecycle

- `ApiError` uses a nested envelope `{error:{code,message,details},correlation_id,timestamp}` (`rust/crates/pizzora-api/src/error.rs:24,113-114`), shape-compatible with Ktor's error handling, but individual code/detail parity is not assumed.
- Correlation IDs, security headers, body limits, route-group rate limits, metrics and structured request logs are installed at `router.rs:305-342`; implementations are in `middleware.rs`. The IP extractor trusts `X-Forwarded-For`/`X-Real-IP`, so trusted-edge behavior must be part of the security review.
- API starts a Redis subscriber, not the four worker loops (`pizzora-api/src/main.rs:165-206`). The standalone worker starts those loops and a separate health server. Both implement signal-driven shutdown; worker loop panic supervision/drain proof is missing.
- API entry modes at `pizzora-api/src/main.rs:28-33`: `--preflight-only`, `--require-zero-workers`, `--require-zero-dead-letters`, `--migrate-only`, `--bootstrap-owner`. No mode was executed against a database during M0.

## 5. Ktor route inventory

The Ktor API process registers **103 HTTP method handlers plus one WebSocket upgrade** (104 entries, including the 4 ops handlers in `Application.kt:306-325`). The complete inventory is embedded as the `Ktor source` column of the parity matrix in §7 (all 22 `*Routes.kt` files under `backend/src/main/kotlin/com/pizzora/backend/`, plus `Application.kt`), preserving exact method/path and source line. The standalone Ktor worker additionally exposes process-health endpoints `GET /health/worker` (`WorkerMain.kt:178`) and `GET /metrics` (`WorkerMain.kt:192`); these are process routes, not application API routes, and are tracked in §8. No separate duplicate table is maintained because that would risk divergence.

## 6. Rust route inventory

The complete Rust route inventory is likewise embedded as the Rust column of §7. `rust/crates/pizzora-api/src/router.rs:53-303` registers **82 `.route()` calls totaling 103 method handlers**. The audited registration surface by family:

| Family | Method handlers | Evidence |
|---|---|---|
| Ops/discovery | 4: health live/ready, OpenAPI, metrics | `router.rs:55-58`, `routes/ops.rs` |
| Auth/session | 9: register, verify-email, resend, login, refresh, forgot, reset, logout, ws-ticket | `router.rs:60-71`, `routes/auth.rs` |
| Users/staff | 9: me get/patch; addresses list/create/update/delete; staff list/create/update | `router.rs:73-86`, `routes/users.rs` |
| Public storefront | 5: public config, zone check, slots, categories, menu | `router.rs:88-98` |
| Commerce | 7: cart get/replace/validate, coupons available, pricing quote, checkout, **pizza-builder quote is not present on this branch** (builder quote exists only in the nightly lineage) | `router.rs:100-110`, `routes/commerce.rs` |
| Customer orders/payments | 10: list/detail/cancel, payment status/retry/fail, **reorder**, Razorpay verify, webhook | `router.rs:112-141`, `routes/orders_payments.rs:33-269` |
| Notifications | 5: list/read/read-all/preferences get/update | `router.rs:144-153` |
| Realtime | 2 registrations: replay and WS (one handler serves plain-GET and upgrade) | `router.rs:159-160` |
| KDS | 7: tickets and ack/start-prep/ready/dispatch/complete/priority | `router.rs:162-177` |
| Owner dashboard/settings/orders | 6: dashboard, settings get/put, owner orders, status, refund | `router.rs:182-198` |
| Catalog/categories/products/images | 15: categories CRUD; products CRUD; variants create/update; images presign/confirm/delete | `router.rs:202-234` |
| Owner crusts/toppings | 6 | `router.rs:238-247` |
| Coupons | 4: list/create, update/delete | `router.rs:251-255` |
| Zones/slots | 8 | `router.rs:259-271` |
| Inventory/recipes | 7 | `router.rs:275-291` |
| Reports/audit | 3 | `router.rs:295-303` |

One Axum WS registration (`/ws/v1/events`, `router.rs:160`) serves both Ktor's plain GET and WebSocket upgrade. Reorder **is present** on this branch but is flag-gated: `Phase8FeatureFlags::from_env().reorder` (`routes/orders_payments.rs:257`; default `true` unless `PIZZORA_FEATURE_REORDER=false/0`, `services/catalog.rs:52-70`). No additional route family is hidden behind a macro; the `.route(...)` chain was inspected directly.

## 7. Route parity matrix

Sections 5–7 use one auditable matrix so a Ktor route, its Rust handler, and the remaining gap cannot drift into separate contradictory lists. It covers every Ktor API-process HTTP handler; the separate WebSocket upgrade is tracked below the matrix.

**Counting rule:** Ktor has 103 HTTP method handlers (including 4 ops handlers) plus one WebSocket upgrade handler. Rust has 103 method handlers: 102 corresponding HTTP handlers plus one `GET /ws/v1/events` handler (`router.rs:160`) that maps both Ktor's plain-GET and WebSocket registrations. After normalizing `{id}`-style path parameters, **the method/path sets are identical: 0 Ktor HTTP handlers without a Rust handler, 0 Rust-only handlers.**

### Evidence abbreviations and conventions

| Abbreviation | Meaning |
|---|---|
| `K:<file>:<line>` | Ktor file below `backend/src/main/kotlin/com/pizzora/backend/`. |
| `R:router.rs:<line>` | Registration in `rust/crates/pizzora-api/src/router.rs`; handler bodies live under `rust/crates/pizzora-api/src/routes/`. |
| `P` / `J` / `J:<permission>` | Public; JWT session; JWT plus DB-backed permission. `H` = Razorpay raw-body HMAC rather than JWT. |
| `U` | A related hermetic test was executed during M0; this is not route/DB parity evidence. |
| `T-AUTH` / `T-CAT` / `T-COM` / `T-WS` / `T-REORDER` / `T-PAY` | Ignored live-PG integration suites: `pg18_http_contracts.rs` (3), `pg18_phase8_reorder.rs` (5), `pg18_realtime_ws.rs` (3), `pizzora-payments/tests/pg18_*` (2). Inspected, **not executed**. |

- **Common error surface `G`** (not a claim that every route emits every code): `400 MALFORMED_REQUEST/INVALID_UUID/…`, `401 UNAUTHORIZED/INVALID_TOKEN/SESSION_REVOKED`, `403 FORBIDDEN/MISSING_PERMISSION`, `404 NOT_FOUND`, `405 METHOD_NOT_ALLOWED`, `409 CONFLICT`, `413 PAYLOAD_TOO_LARGE`, `422`, `429 RATE_LIMITED`, `500 INTERNAL_ERROR`. Ktor global mapping: `core/error/ErrorHandling.kt`; Rust: `pizzora-api/src/error.rs:15-247`. Payment gateway failures can additionally produce `502 GATEWAY_ERROR` in Rust.
- `IMPLEMENTED_UNVERIFIED` means the Rust handler exists at the audited HEAD and no source-level divergence was found by inspection; it is **not** a parity claim. Exact DTO field names, status codes, error codes, and side effects were not exercised against a live system in M0.
- Rust enums serialize `SCREAMING_SNAKE_CASE` for status enums and `camelCase` for structs (`dto.rs:25,58,592,624,650`); shared Kotlin contracts use `@SerialName` snake_case for selected KDS fields (`KdsDto.kt:9`) — wire-name reconciliation is an M1 task (UD-12-adjacent).

### 7.1 Full parity matrix (103 shared method handlers)

| # | Method | Path | Ktor source | Rust handler | Parity status |
|---|---|---|---|---|---|
| 1 | POST | `/api/v1/auth/forgot-password` | `auth/AuthRoutes.kt:67` | auth::forgot_password @ router.rs:68 | CONTRACT_MISMATCH — same email transport/outbox divergence |
| 2 | POST | `/api/v1/auth/login` | `auth/AuthRoutes.kt:53` | auth::login @ router.rs:66 | IMPLEMENTED_UNVERIFIED |
| 3 | POST | `/api/v1/auth/logout` | `auth/AuthRoutes.kt:82` | auth::logout @ router.rs:70 | IMPLEMENTED_UNVERIFIED |
| 4 | POST | `/api/v1/auth/refresh` | `auth/AuthRoutes.kt:62` | auth::refresh @ router.rs:67 | IMPLEMENTED_UNVERIFIED |
| 5 | POST | `/api/v1/auth/register` | `auth/AuthRoutes.kt:30` | auth::register @ router.rs:60 | CONTRACT_MISMATCH — Ktor sends verification email via injected `EmailDeliveryProvider` (`core/email/EmailDeliveryProvider.kt:15-18`, `SmtpEmailDeliveryProvider:20+`); Rust writes a sealed outbox command (`pizzora-auth/src/service.rs`) |
| 6 | POST | `/api/v1/auth/resend-verification` | `auth/AuthRoutes.kt:44` | auth::resend_verification @ router.rs:62 | CONTRACT_MISMATCH — same email transport/outbox divergence |
| 7 | POST | `/api/v1/auth/reset-password` | `auth/AuthRoutes.kt:76` | auth::reset_password @ router.rs:69 | IMPLEMENTED_UNVERIFIED |
| 8 | POST | `/api/v1/auth/verify-email` | `auth/AuthRoutes.kt:39` | auth::verify_email @ router.rs:61 | IMPLEMENTED_UNVERIFIED |
| 9 | POST | `/api/v1/auth/ws-ticket` | `auth/AuthRoutes.kt:88` | auth::mint_ws_ticket @ router.rs:71 | IMPLEMENTED_UNVERIFIED |
| 10 | GET | `/api/v1/cart` | `cart/CartRoutes.kt:26` | commerce::get_cart @ router.rs:100 | IMPLEMENTED_UNVERIFIED |
| 11 | PUT | `/api/v1/cart` | `cart/CartRoutes.kt:31` | commerce::replace_cart @ router.rs:100 | IMPLEMENTED_UNVERIFIED |
| 12 | POST | `/api/v1/cart/validate` | `cart/CartRoutes.kt:37` | commerce::validate_cart @ router.rs:104 | IMPLEMENTED_UNVERIFIED |
| 13 | GET | `/api/v1/catalog/categories` | `categories/CategoriesRoutes.kt:31` | catalog::list_public_categories @ router.rs:94 | IMPLEMENTED_UNVERIFIED |
| 14 | GET | `/api/v1/catalog/menu` | `catalog/CatalogRoutes.kt:37` | catalog::get_public_menu @ router.rs:98 | IMPLEMENTED_UNVERIFIED |
| 15 | POST | `/api/v1/checkout` | `checkout/CheckoutRoutes.kt:26` | commerce::checkout @ router.rs:110 | IMPLEMENTED_UNVERIFIED |
| 16 | GET | `/api/v1/config/public` | `config/RestaurantConfigRoutes.kt:27` | owner_ops::get_public_config @ router.rs:88 | IMPLEMENTED_UNVERIFIED |
| 17 | GET | `/api/v1/coupons/available` | `coupons/CouponRoutes.kt:34` | commerce::list_available_coupons @ router.rs:105 | IMPLEMENTED_UNVERIFIED |
| 18 | GET | `/api/v1/delivery-zones/check` | `zones/DeliveryZoneRoutes.kt:31` | owner_ops::check_delivery_zone @ router.rs:89 | IMPLEMENTED_UNVERIFIED |
| 19 | GET | `/api/v1/events/replay` | `realtime/RealtimeRoutes.kt:34` | realtime::replay_events @ router.rs:159 | IMPLEMENTED_UNVERIFIED |
| 20 | GET | `/api/v1/health/live` | `Application.kt:306` | ops::health_live @ router.rs:55 | IMPLEMENTED_UNVERIFIED |
| 21 | GET | `/api/v1/health/ready` | `Application.kt:316` | ops::health_ready @ router.rs:56 | IMPLEMENTED_UNVERIFIED |
| 22 | POST | `/api/v1/kds/orders/{id}/ack` | `kitchen/KitchenRoutes.kt:59` | kitchen::ack_order @ router.rs:163 | IMPLEMENTED_UNVERIFIED |
| 23 | POST | `/api/v1/kds/orders/{id}/complete` | `kitchen/KitchenRoutes.kt:92` | kitchen::complete_order @ router.rs:173 | IMPLEMENTED_UNVERIFIED |
| 24 | POST | `/api/v1/kds/orders/{id}/dispatch` | `kitchen/KitchenRoutes.kt:84` | kitchen::dispatch_order @ router.rs:169 | IMPLEMENTED_UNVERIFIED |
| 25 | PATCH | `/api/v1/kds/orders/{id}/priority` | `kitchen/KitchenRoutes.kt:102` | kitchen::update_priority @ router.rs:177 | IMPLEMENTED_UNVERIFIED |
| 26 | POST | `/api/v1/kds/orders/{id}/ready` | `kitchen/KitchenRoutes.kt:76` | kitchen::mark_ready @ router.rs:168 | IMPLEMENTED_UNVERIFIED |
| 27 | POST | `/api/v1/kds/orders/{id}/start-prep` | `kitchen/KitchenRoutes.kt:68` | kitchen::start_prep @ router.rs:164 | IMPLEMENTED_UNVERIFIED |
| 28 | GET | `/api/v1/kds/tickets` | `kitchen/KitchenRoutes.kt:36` | kitchen::list_tickets @ router.rs:162 | IMPLEMENTED_UNVERIFIED |
| 29 | GET | `/api/v1/me` | `users/UsersRoutes.kt:35` | users::get_me @ router.rs:73 | IMPLEMENTED_UNVERIFIED |
| 30 | PATCH | `/api/v1/me` | `users/UsersRoutes.kt:40` | users::update_me @ router.rs:73 | IMPLEMENTED_UNVERIFIED |
| 31 | GET | `/api/v1/me/addresses` | `users/UsersRoutes.kt:47` | users::list_my_addresses @ router.rs:74 | IMPLEMENTED_UNVERIFIED |
| 32 | POST | `/api/v1/me/addresses` | `users/UsersRoutes.kt:52` | users::create_my_address @ router.rs:74 | IMPLEMENTED_UNVERIFIED |
| 33 | DELETE | `/api/v1/me/addresses/{id}` | `users/UsersRoutes.kt:65` | users::delete_my_address @ router.rs:78 | IMPLEMENTED_UNVERIFIED |
| 34 | PATCH | `/api/v1/me/addresses/{id}` | `users/UsersRoutes.kt:58` | users::update_my_address @ router.rs:78 | IMPLEMENTED_UNVERIFIED |
| 35 | GET | `/api/v1/notifications` | `notifications/NotificationsRoutes.kt:24` | owner_ops::list_notifications @ router.rs:144 | IMPLEMENTED_UNVERIFIED |
| 36 | GET | `/api/v1/notifications/preferences` | `notifications/NotificationsRoutes.kt:58` | owner_ops::get_notification_preferences @ router.rs:153 | IMPLEMENTED_UNVERIFIED |
| 37 | PUT | `/api/v1/notifications/preferences` | `notifications/NotificationsRoutes.kt:66` | owner_ops::update_notification_preferences @ router.rs:153 | IMPLEMENTED_UNVERIFIED |
| 38 | POST | `/api/v1/notifications/read-all` | `notifications/NotificationsRoutes.kt:50` | owner_ops::mark_all_notifications_read @ router.rs:149 | IMPLEMENTED_UNVERIFIED |
| 39 | POST | `/api/v1/notifications/{id}/read` | `notifications/NotificationsRoutes.kt:38` | owner_ops::mark_notification_read @ router.rs:145 | IMPLEMENTED_UNVERIFIED |
| 40 | GET | `/api/v1/openapi.json` | `Application.kt:321` | ops::openapi_json @ router.rs:57 | IMPLEMENTED_UNVERIFIED |
| 41 | GET | `/api/v1/orders` | `orders/OrdersRoutes.kt:34` | orders_payments::list_my_orders @ router.rs:112 | IMPLEMENTED_UNVERIFIED |
| 42 | GET | `/api/v1/orders/{id}` | `orders/OrdersRoutes.kt:40` | orders_payments::get_my_order @ router.rs:113 | IMPLEMENTED_UNVERIFIED |
| 43 | POST | `/api/v1/orders/{id}/cancel` | `orders/OrdersRoutes.kt:54` | orders_payments::cancel_my_order @ router.rs:114 | IMPLEMENTED_UNVERIFIED |
| 44 | GET | `/api/v1/orders/{id}/payment` | `payments/PaymentsRoutes.kt:59` | orders_payments::get_order_payment @ router.rs:118 | IMPLEMENTED_UNVERIFIED |
| 45 | POST | `/api/v1/orders/{id}/payments/fail` | `payments/PaymentsRoutes.kt:103` | orders_payments::fail_order_payment @ router.rs:126 | IMPLEMENTED_UNVERIFIED |
| 46 | POST | `/api/v1/orders/{id}/payments/retry` | `payments/PaymentsRoutes.kt:74` | orders_payments::retry_order_payment @ router.rs:122 | IMPLEMENTED_UNVERIFIED |
| 47 | POST | `/api/v1/orders/{id}/reorder` | `orders/OrdersRoutes.kt:46` | orders_payments::reorder_order @ router.rs:131 | CONTRACT_MISMATCH — Rust maps malformed legacy IDs to nil UUID and reports them unavailable (`pizzora-db/src/orders.rs:316-318`); flag-gated via `PIZZORA_FEATURE_REORDER` (`routes/orders_payments.rs:257`); Ktor fallback/availability logic differs (`OrderService.kt:848-960`) |
| 48 | GET | `/api/v1/owner/audit-logs` | `audit/AuditRoutes.kt:17` | owner_ops::list_audit_logs @ router.rs:303 | IMPLEMENTED_UNVERIFIED |
| 49 | GET | `/api/v1/owner/categories` | `categories/CategoriesRoutes.kt:38` | catalog::list_owner_categories @ router.rs:202 | IMPLEMENTED_UNVERIFIED |
| 50 | POST | `/api/v1/owner/categories` | `categories/CategoriesRoutes.kt:42` | catalog::create_category @ router.rs:202 | IMPLEMENTED_UNVERIFIED |
| 51 | DELETE | `/api/v1/owner/categories/{id}` | `categories/CategoriesRoutes.kt:55` | catalog::delete_category @ router.rs:206 | IMPLEMENTED_UNVERIFIED |
| 52 | PATCH | `/api/v1/owner/categories/{id}` | `categories/CategoriesRoutes.kt:48` | catalog::update_category @ router.rs:206 | IMPLEMENTED_UNVERIFIED |
| 53 | GET | `/api/v1/owner/coupons` | `coupons/CouponRoutes.kt:50` | commerce::list_owner_coupons @ router.rs:251 | IMPLEMENTED_UNVERIFIED |
| 54 | POST | `/api/v1/owner/coupons` | `coupons/CouponRoutes.kt:54` | commerce::create_coupon @ router.rs:251 | IMPLEMENTED_UNVERIFIED |
| 55 | DELETE | `/api/v1/owner/coupons/{id}` | `coupons/CouponRoutes.kt:67` | commerce::delete_coupon @ router.rs:255 | IMPLEMENTED_UNVERIFIED |
| 56 | PATCH | `/api/v1/owner/coupons/{id}` | `coupons/CouponRoutes.kt:60` | commerce::update_coupon @ router.rs:255 | IMPLEMENTED_UNVERIFIED |
| 57 | GET | `/api/v1/owner/crusts` | `catalog/CatalogRoutes.kt:84` | catalog::list_owner_crusts @ router.rs:238 | IMPLEMENTED_UNVERIFIED |
| 58 | POST | `/api/v1/owner/crusts` | `catalog/CatalogRoutes.kt:88` | catalog::create_crust @ router.rs:238 | IMPLEMENTED_UNVERIFIED |
| 59 | PATCH | `/api/v1/owner/crusts/{id}` | `catalog/CatalogRoutes.kt:94` | catalog::update_crust @ router.rs:242 | IMPLEMENTED_UNVERIFIED |
| 60 | GET | `/api/v1/owner/dashboard` | `owner/OwnerRoutes.kt:19` | owner_ops::get_owner_dashboard @ router.rs:182 | IMPLEMENTED_UNVERIFIED |
| 61 | GET | `/api/v1/owner/delivery-zones` | `zones/DeliveryZoneRoutes.kt:39` | owner_ops::list_owner_zones @ router.rs:259 | IMPLEMENTED_UNVERIFIED |
| 62 | POST | `/api/v1/owner/delivery-zones` | `zones/DeliveryZoneRoutes.kt:43` | owner_ops::create_zone @ router.rs:259 | IMPLEMENTED_UNVERIFIED |
| 63 | DELETE | `/api/v1/owner/delivery-zones/{id}` | `zones/DeliveryZoneRoutes.kt:65` | owner_ops::delete_zone @ router.rs:263 | IMPLEMENTED_UNVERIFIED |
| 64 | PATCH | `/api/v1/owner/delivery-zones/{id}` | `zones/DeliveryZoneRoutes.kt:53` | owner_ops::update_zone @ router.rs:263 | IMPLEMENTED_UNVERIFIED |
| 65 | GET | `/api/v1/owner/inventory` | `inventory/InventoryRoutes.kt:34` | owner_ops::list_inventory @ router.rs:275 | IMPLEMENTED_UNVERIFIED |
| 66 | POST | `/api/v1/owner/inventory` | `inventory/InventoryRoutes.kt:38` | owner_ops::create_ingredient @ router.rs:275 | IMPLEMENTED_UNVERIFIED |
| 67 | POST | `/api/v1/owner/inventory/adjust` | `inventory/InventoryRoutes.kt:51` | owner_ops::adjust_inventory @ router.rs:283 | CONTRACT_MISMATCH — Kotlin `AdjustInventoryRequest.reason` defaults to `MANUAL_ADJUST` (`shared/contracts/.../InventoryDto.kt:42`); Rust requires an explicit reason (`pizzora-db/src/inventory.rs:106,378-386`) |
| 68 | GET | `/api/v1/owner/inventory/ledger` | `inventory/InventoryRoutes.kt:57` | owner_ops::list_inventory_ledger @ router.rs:287 | IMPLEMENTED_UNVERIFIED |
| 69 | PATCH | `/api/v1/owner/inventory/{id}` | `inventory/InventoryRoutes.kt:44` | owner_ops::update_ingredient @ router.rs:279 | IMPLEMENTED_UNVERIFIED |
| 70 | GET | `/api/v1/owner/orders` | `owner/OwnerRoutes.kt:25` | orders_payments::list_owner_orders @ router.rs:190 | IMPLEMENTED_UNVERIFIED |
| 71 | POST | `/api/v1/owner/orders/{id}/refund` | `payments/PaymentsRoutes.kt:154` | orders_payments::initiate_owner_refund @ router.rs:198 | IMPLEMENTED_UNVERIFIED |
| 72 | PATCH | `/api/v1/owner/orders/{id}/status` | `orders/OrdersRoutes.kt:84` | orders_payments::transition_owner_order_status @ router.rs:194 | IMPLEMENTED_UNVERIFIED |
| 73 | GET | `/api/v1/owner/products` | `catalog/CatalogRoutes.kt:44` | catalog::list_owner_products @ router.rs:210 | IMPLEMENTED_UNVERIFIED |
| 74 | POST | `/api/v1/owner/products` | `catalog/CatalogRoutes.kt:48` | catalog::create_product @ router.rs:210 | IMPLEMENTED_UNVERIFIED |
| 75 | DELETE | `/api/v1/owner/products/{id}` | `catalog/CatalogRoutes.kt:61` | catalog::delete_product @ router.rs:214 | IMPLEMENTED_UNVERIFIED |
| 76 | PATCH | `/api/v1/owner/products/{id}` | `catalog/CatalogRoutes.kt:54` | catalog::update_product @ router.rs:214 | IMPLEMENTED_UNVERIFIED |
| 77 | POST | `/api/v1/owner/products/{id}/images/confirm` | `images/ProductImagesRoutes.kt:47` | catalog::confirm_product_image @ router.rs:226 | IMPLEMENTED_UNVERIFIED |
| 78 | POST | `/api/v1/owner/products/{id}/images/presign` | `images/ProductImagesRoutes.kt:32` | catalog::presign_product_image @ router.rs:222 | IMPLEMENTED_UNVERIFIED |
| 79 | DELETE | `/api/v1/owner/products/{id}/images/{imgId}` | `images/ProductImagesRoutes.kt:62` | catalog::delete_product_image @ router.rs:230 | IMPLEMENTED_UNVERIFIED |
| 80 | POST | `/api/v1/owner/products/{id}/variants` | `catalog/CatalogRoutes.kt:68` | catalog::add_variant @ router.rs:218 | IMPLEMENTED_UNVERIFIED |
| 81 | GET | `/api/v1/owner/recipes` | `recipes/RecipeRoutes.kt:30` | owner_ops::list_recipes @ router.rs:291 | IMPLEMENTED_UNVERIFIED |
| 82 | PUT | `/api/v1/owner/recipes` | `recipes/RecipeRoutes.kt:34` | owner_ops::put_recipe @ router.rs:291 | IMPLEMENTED_UNVERIFIED |
| 83 | GET | `/api/v1/owner/reports/operations` | `reporting/ReportingRoutes.kt:23` | owner_ops::get_operations_report @ router.rs:299 | IMPLEMENTED_UNVERIFIED |
| 84 | GET | `/api/v1/owner/reports/sales` | `reporting/ReportingRoutes.kt:17` | owner_ops::get_sales_report @ router.rs:295 | IMPLEMENTED_UNVERIFIED |
| 85 | GET | `/api/v1/owner/settings` | `config/RestaurantConfigRoutes.kt:34` | owner_ops::get_owner_settings @ router.rs:186 | IMPLEMENTED_UNVERIFIED |
| 86 | PUT | `/api/v1/owner/settings` | `config/RestaurantConfigRoutes.kt:38` | owner_ops::update_owner_settings @ router.rs:186 | IMPLEMENTED_UNVERIFIED |
| 87 | GET | `/api/v1/owner/slots` | `slots/ScheduledSlotRoutes.kt:40` | owner_ops::list_owner_slots @ router.rs:267 | IMPLEMENTED_UNVERIFIED |
| 88 | POST | `/api/v1/owner/slots` | `slots/ScheduledSlotRoutes.kt:46` | owner_ops::create_slot @ router.rs:267 | IMPLEMENTED_UNVERIFIED |
| 89 | DELETE | `/api/v1/owner/slots/{id}` | `slots/ScheduledSlotRoutes.kt:68` | owner_ops::delete_slot @ router.rs:271 | IMPLEMENTED_UNVERIFIED |
| 90 | PATCH | `/api/v1/owner/slots/{id}` | `slots/ScheduledSlotRoutes.kt:56` | owner_ops::update_slot @ router.rs:271 | IMPLEMENTED_UNVERIFIED |
| 91 | GET | `/api/v1/owner/staff` | `users/UsersRoutes.kt:76` | users::list_staff @ router.rs:82 | IMPLEMENTED_UNVERIFIED |
| 92 | POST | `/api/v1/owner/staff` | `users/UsersRoutes.kt:80` | users::create_staff @ router.rs:82 | IMPLEMENTED_UNVERIFIED |
| 93 | PATCH | `/api/v1/owner/staff/{userId}` | `users/UsersRoutes.kt:87` | users::update_staff @ router.rs:86 | IMPLEMENTED_UNVERIFIED |
| 94 | GET | `/api/v1/owner/toppings` | `catalog/CatalogRoutes.kt:103` | catalog::list_owner_toppings @ router.rs:243 | IMPLEMENTED_UNVERIFIED |
| 95 | POST | `/api/v1/owner/toppings` | `catalog/CatalogRoutes.kt:107` | catalog::create_topping @ router.rs:243 | IMPLEMENTED_UNVERIFIED |
| 96 | PATCH | `/api/v1/owner/toppings/{id}` | `catalog/CatalogRoutes.kt:113` | catalog::update_topping @ router.rs:247 | IMPLEMENTED_UNVERIFIED |
| 97 | PATCH | `/api/v1/owner/variants/{id}` | `catalog/CatalogRoutes.kt:76` | catalog::update_variant @ router.rs:234 | IMPLEMENTED_UNVERIFIED |
| 98 | POST | `/api/v1/payments/razorpay/verify` | `payments/PaymentsRoutes.kt:133` | orders_payments::verify_razorpay_payment @ router.rs:135 | CONTRACT_MISMATCH — same capture amount-mismatch audit divergence (Rust `capture.rs:115-128` warns and rejects without an audit row) |
| 99 | POST | `/api/v1/pricing/quote` | `pricing/PricingRoutes.kt:24` | commerce::quote_pricing @ router.rs:109 | IMPLEMENTED_UNVERIFIED |
| 100 | GET | `/api/v1/slots` | `slots/ScheduledSlotRoutes.kt:31` | owner_ops::list_public_slots @ router.rs:93 | IMPLEMENTED_UNVERIFIED |
| 101 | POST | `/api/v1/webhooks/razorpay` | `payments/PaymentsRoutes.kt:37` | orders_payments::razorpay_webhook @ router.rs:139 | CONTRACT_MISMATCH — Ktor records a `PAYMENT_AMOUNT_MISMATCH` audit (`PaymentService.kt:479-485`); Rust rejects with warn only, no audit row (`pizzora-payments/src/capture.rs:115-128`) |
| 102 | GET | `/metrics` | `Application.kt:325` | ops::metrics_scrape @ router.rs:58 | IMPLEMENTED_UNVERIFIED — public exposure protection differs between stacks (§14) |
| 103 | GET | `/ws/v1/events` | `realtime/RealtimeRoutes.kt:43` | realtime::ws_events @ router.rs:160 | IMPLEMENTED_UNVERIFIED — the same Axum handler also serves Ktor's WebSocket upgrade (`RealtimeRoutes.kt:47`); live fanout/resume/frame behavior not executed |

### 7.2 Parity totals and interpretation

- Shared method-handler rows: **96 `IMPLEMENTED_UNVERIFIED`, 7 `CONTRACT_MISMATCH`** (rows 1, 5, 6, 47, 67, 98, 101).
- No route is classified `IMPLEMENTED_AND_VERIFIED`. Hermetic tests validate specific Rust behavior, not cross-backend runtime parity.
- The 7 confirmed mismatches are all source-verified; the remaining 96 rows may still contain undiscovered semantic differences — `IMPLEMENTED_UNVERIFIED` is explicitly not a parity claim.
- **Routes not present on this branch:** the nightly-lineage builder routes (`POST /api/v1/pizza-builder/quote`, `GET/PATCH /api/v1/owner/size-rules`, `GET/POST/PATCH /api/v1/owner/cheeses`, `GET/POST/PATCH /api/v1/owner/sauces`) are absent from **both** Ktor and Rust at this HEAD. They exist only on `origin/nightly`/`ui-ux-nightly-integration` lineage and are out of current scope.

## 8. Ktor worker inventory

Ktor has a separate worker entry point. `backend/src/main/kotlin/com/pizzora/backend/worker/WorkerMain.kt:42` starts four `supervisorScope.launch` loops (`:96-105`), a health snapshot loop (`:116`), `GET /health/worker` (`:178`), and `GET /metrics` (`:192`). `Application.kt` does not run those loops. `WorkerMain.kt:146-153` cancels jobs and closes Redis/DB without joining them first. The worker's own HTTP endpoints are process-health routes, not application API routes, and are therefore not in the §7 parity matrix.

### 8.1 Worker parity matrix

| Responsibility | Ktor source and behavior | Rust equivalent | Executed / ignored evidence | Transfer status and remaining gap |
|---|---|---|---|---|
| Event sequencing | `EventSequencerWorker.kt:17` uses `pg_advisory_xact_lock` (`:40`) with lock key `748291041` (`:109`), locks the cursor, orders unsequenced rows, assigns monotonic sequences. | `pizzora-workers/src/sequencer.rs:31` uses the same lock key; run loop at `:100`. | Hermetic routing only; live sequencer test is ignored (`tests/pg18_workers.rs`, 4 ignored in crate). | IMPLEMENTED_UNVERIFIED — gap-free concurrency proof requires live PostgreSQL. |
| Outbox payment dispatch | `OutboxDispatcherWorker.kt:39` claims with `FOR UPDATE SKIP LOCKED` (`:91`), validates the attempt, calls Razorpay outside the DB transaction, persists gateway order and `PAYMENT_GATEWAY_READY`. | `dispatcher.rs:106` payment lane with `Semaphore` concurrency (clamped 1–16, `:66,85`); `pizzora-payments/src/outbox_dispatch.rs` performs the equivalent flow. | Hermetic outbox mapping only; live dispatch test ignored. | IMPLEMENTED_UNVERIFIED — gateway crash-window and orphan-order recovery require live evidence. |
| Refund dispatch | Same worker class locks the refund, creates the refund outside DB, updates payment totals, event and audit. | `pizzora-payments/src/outbox_dispatch.rs` refund path. | Payment unit tests passed; live refund test ignored. | IMPLEMENTED_UNVERIFIED — no sandbox or live reconciliation executed. |
| Auth email dispatch | **No worker lane.** `AuthService` sends email synchronously via the injected `EmailDeliveryProvider` (`core/email/EmailDeliveryProvider.kt:15-79`; `SmtpEmailDeliveryProvider:20+`; `InMemoryEmailDeliveryProvider:79+`). | Dedicated email lane at `dispatcher.rs:168`; `email_dispatch.rs` unseals (AES-GCM), sends, retries, dead-letters with audit and scrubs payloads (`:56-148`). | AEAD/mask and SMTP unit tests passed; live crash-window/security tests ignored. | **CONTRACT_MISMATCH** — synchronous vs queued email; worker ownership differs. |
| Notification delivery | `OutboxDispatcherWorker` broadcast claim with `FOR UPDATE SKIP LOCKED` (`:645`); maps events, filters preferences, inserts idempotent inbox rows. | `broadcast.rs` mapping/insert transaction; Redis delivery status. | Mapping/health unit tests passed; live notification test ignored. | IMPLEMENTED_UNVERIFIED — no FCM/APNS exists on either side; Redis publish is not client-delivery proof. |
| Redis event broadcasting | Ktor API starts a Redis listener in `Application.kt`; worker publishes mapped events. | API subscriber in `pizzora-api/src/services/realtime.rs`; worker publishes in `broadcast.rs`. | Hermetic hub tests passed; live fanout ignored. | IMPLEMENTED_UNVERIFIED — Pub/Sub loss/restart and API/worker split topology need live test. |
| Expiry sweeps | `ExpirySweepWorker.kt:17` expires pending orders, releases inventory/coupon/slot/payment commands (`FOR UPDATE SKIP LOCKED`, `:69`). | `expiry_sweep.rs:239` run loop mirrors it and scrubs/purges terminal email rows. | Live sweep test ignored. | IMPLEMENTED_UNVERIFIED — duplicate-order/slot-release behavior under mixed workers needs live proof. |
| Email cleanup / retention | Not part of the Ktor worker; Ktor emails are sent immediately. | Rust adds expired-envelope scrub and retention purge (`pizzora-db/src/outbox.rs`). | Unit scrub/purge only in ignored live tests. | PARTIALLY_IMPLEMENTED — retention/disposition and audit-retention policy require owner approval. |
| Razorpay reconciliation | `RazorpayReconciliationWorker.kt:18` reconciles refunds and open attempts. | `reconciler.rs:25` delegates to `pizzora-payments/src/reconciliation.rs`. | Live reconciler test ignored; in-memory gateway unit test passed. | IMPLEMENTED_UNVERIFIED — no gateway or sandbox reconciliation executed. |
| Retry / dead-letter | Exponential backoff, bounded attempts, dead-letter and owner alerts in `OutboxDispatcherWorker`. | DB leases, retries and dead-letter states; email dead-letter audit/scrub (`email_dispatch.rs:56-148`). | Hermetic backoff and command-filter tests passed. | IMPLEMENTED_UNVERIFIED — no generic DLQ requeue route exists; dead-letter disposition is an owner decision. |
| Worker health reporting | `/health/worker` reports coroutine jobs only (`WorkerMain.kt:116-205`). | `/health/worker` includes PostgreSQL plus four loop states; persistent-loop failures mark DOWN (`pizzora-workers/src/http.rs`). | Hermetic health/metrics tests passed (`pizzora-workers` unit suite). | IMPLEMENTED_UNVERIFIED — semantics differ; alert thresholds must be reconciled. |
| Graceful cancellation / shutdown | `WorkerMain.kt:146-153` cancels jobs and closes resources, but does not join them first. | `runtime.rs:191-212` cancels and drains within `SHUTDOWN_TIMEOUT_SECS`; timeout only logs. | Live graceful-shutdown assertion ignored. | PARTIALLY_IMPLEMENTED — no per-loop panic-restart supervisor; drained-resource proof is missing. |

### 8.2 Critical mixed-runtime defect

Ktor's internal command set contains only two commands (`RealtimeEventMapper.kt:21-24`):

```kotlin
val INTERNAL_WORKER_EVENT_TYPES: Set<String> = setOf(
  "PAYMENT_GATEWAY_ORDER_REQUESTED",
  "REFUND_REQUESTED",
)
```

It does **not** contain `EMAIL_DELIVERY_REQUESTED`. Its broadcast claim therefore excludes only the payment/refund commands. If a Rust auth transaction writes an email command, a Ktor worker can:

1. claim it,
2. map it through `RealtimeEventMapper` as a lowercased realtime event,
3. publish it to a room selected from its masked metadata,
4. insert notification/inbox effects where applicable, and
5. mark it `DISPATCHED` without sending SMTP.

Rust explicitly filters all three internal commands (`pizzora-workers/src/lib.rs:84-85`, `broadcast.rs:74-75`). No raw token is exposed because Rust seals envelopes, but delivery can be suppressed and metadata can be broadcast. **Operational rule: no Ktor worker may be connected to a Rust-written outbox.** Ktor rollback after Rust writes also requires an owner-approved compatibility/quarantine procedure. **VERIFIED**

---

## 9. Rust worker parity matrix

The Rust side is not a copy of Ktor's loops. It has additional email-lane behavior, configurable concurrency, stronger health probes, and no generic dead-letter management API.

| Transfer criterion | Rust evidence | Assessment |
|---|---|---|
| Event sequencing | `sequencer.rs:31` assigns sequences in one transaction under lock `748291041`; run loop `:100`. | Implemented in source; live concurrency ignored. |
| Outbox dispatch | `dispatcher.rs:89-224` lanes with `Semaphore` concurrency clamped 1–16 (`:66,85`). | Implemented; the effective limit is a constructor value, not environment-configurable without code change. |
| Payment dispatch | Same payment lane; gateway call outside DB transaction (`outbox_dispatch.rs`). | Implemented; crash-window risk remains. |
| Refund dispatch | `outbox_dispatch.rs` refund path. | Implemented; reconciliation and duplicate refunds need live proof. |
| Email dispatch | `email_dispatch.rs` with AES-GCM AAD unsealing, deterministic Message-ID, redaction, retry, dead-letter with audit and payload scrub (`:56-148`). | Stronger than Ktor but semantically different; owner must approve queued email and retention. |
| Notification delivery | `broadcast.rs` inbox writes idempotent by `(user_id,event_id)`. | Implemented source; no external push provider. |
| Redis event broadcasting | `broadcast.rs`; API subscriber in `services/realtime.rs`. | Implemented; delivery means publish success, not client consumption. |
| Expiry sweeps | `expiry_sweep.rs:239`; plus retention. | Implemented; no execution proof. |
| Razorpay reconciliation | `reconciler.rs:25` → `reconciliation.rs`. | Implemented; no gateway execution proof. |
| Cancellation/shutdown | CancellationToken and drain at `runtime.rs:191-212`; signal handler in `main.rs`. | Implemented source; no per-loop restart supervisor. |
| Worker health reporting | `http.rs`; PostgreSQL and loop health. | Implemented; executed hermetically. |
| Retry/dead-letter | DB leases and retry; dead-letter state; no generic requeue. | Implemented; operational disposition missing. |

## 10. Database and migration inventory

### 10.1 File inventory and byte identity at this HEAD

All files were inspected at HEAD. Flyway and SQLx baseline pairs were byte-compared with `cmp`; SHA-256 was computed read-only. No migration was run or modified.

| Version | Flyway path | SQLx path | SHA-256 | Status |
|---|---|---|---|---|
| V1 | `backend/src/main/resources/db/migration/V1__core_schema.sql` | `rust/crates/pizzora-db/migrations/0001_core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | **VERIFIED byte-identical; historical and immutable.** 46 `CREATE TABLE` statements. |
| V2 | `V2__seed_rbac_and_settings.sql` | `0002_seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | **VERIFIED byte-identical; historical and immutable.** |
| V3 | `V3__hot_path_indexes.sql` | `0003_hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | **VERIFIED byte-identical; historical and immutable.** 13 indexes. |
| 0004 | none | `0004_product_toppings.sql` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | **UI lineage (Phase 8).** 1 table. **Collides with nightly's `0004_custom_pizza_builder.sql`** (different bytes, different schema family). |
| 0005 | none | `0005_cheeses.sql` | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | UI lineage; 1 table. |
| 0006 | none | `0006_sauces.sql` | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | UI lineage; 1 table. |
| 0007 | none | `0007_standard_toppings.sql` | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | UI lineage; 1 table. |
| 0008 | none | `0008_half_and_half.sql` | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | UI lineage; 1 table. |
| 0009 | none | `0009_cart_modifier_columns.sql` | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | UI lineage; additive columns (including FK columns against UI `cheeses`/`sauces`). |
| 0010 | none | `0010_order_modifier_columns.sql` | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | UI lineage; additive order columns. |
| 0011 | none | `0011_modifier_indexes.sql` | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | UI lineage; 12 Phase 8 indexes. |
| 0012+ | none | absent at HEAD | n/a | **NOT_IMPLEMENTED in current tree.** The proposed `V12–V19` reissue and `0020`–`0027` redesign exist only as untracked documents. |

`git ls-tree HEAD rust/crates/pizzora-db/migrations/` returns exactly `0001`–`0011`. **VERIFIED**

### 10.2 Branch-lineage collision (critical)

- The merge-base of `ui-ux-changes` with `origin/nightly` is `f0da67a8`; at that point only `0001`–`0003` existed. `origin/nightly` later added `0004_custom_pizza_builder.sql` (pizza-builder schema, seeded global cheeses/sauces); this branch added `0004_product_toppings.sql` (UI extended-modifier schema). **Version 4 is claimed by two incompatible schemas.** **VERIFIED**
- `git merge-tree --write-tree HEAD origin/nightly` reports content conflicts in `rust/crates/pizzora-db/src/migrator.rs`, `rust/crates/pizzora-api/src/dto.rs`, `shared/contracts/.../CartDto.kt`, and multiple Android files. No merge was attempted or performed. **VERIFIED (dry-run)**
- Consequence: no migration sequence can be approved until the owner selects one lineage and quarantines the other. UD-05's `V12–V19` reissue design exists precisely to resolve this; it is unapproved. **OWNER_DECISION_REQUIRED**

### 10.3 SQLx migration runner

`rust/crates/pizzora-db/src/migrator.rs` implements:

- embedded SQLx migrations via `sqlx::migrate!("./migrations")` at line 14 and a session advisory lock key `884210001` at line 12 (`pub const MIGRATION_ADVISORY_LOCK_KEY`);
- canonical V1–V3 bytes embedded via `include_bytes!` (`:16-20`) and an exact Flyway 11.3.4-compatible CRC-32 oracle at `:193` (unit-tested with pinned vectors at `:893-900`);
- three handoff modes: `AdoptedExistingFlyway`, `ResumedSqlx`, `FreshBootstrap` (`:160-163,347,362,388`);
- refusal to migrate a non-empty database that has neither history table;
- Flyway acceptance only for V1–V3 with pinned script names/CRCs, no failed rows, no duplicates;
- SQLx checksum verification and rejection of unknown versions;
- catalog invariants: `verify_existing_flyway_invariants` checks baseline 46 tables + 13 V3 indexes (`:727`); the post-SQLx check verifies all **51 tables** + 25 indexes (13 V3 + 12 Phase 8) (`:733-738`).
- Hermetic test asserts `EXPECTED_TABLES.len() == 51`, baseline `46`, `EXPECTED_V3_INDEXES.len() == 13`, `EXPECTED_PHASE8_INDEXES.len() == 12` (`:918-926`), and the ignored live test expects a fresh DB to apply exactly `[1..=11]` (`:843`). **VERIFIED source, live behavior UNVERIFIED/BLOCKED**

### 10.4 Fresh initialization, locking and recovery expectations

- A fresh database with no history table and zero application tables is expected to take `FreshBootstrap`; an existing-table/no-history database fails closed.
- Flyway V1–V3 adoption baselines `_sqlx_migrations` 1–3 with execution time zero, then runs `0004`–`0011`. The ignored live-test source covers fresh, adoption, partial baseline recovery, checksum tamper, rogue rows and missing-index failure; it was **not executed** (no authorized database).
- The API can execute `--migrate-only`, read-only `--preflight-only`, and `--bootstrap-owner` (`pizzora-api/src/main.rs:28-33,87-108`); the worker has its own `--migrate-only`. Deployment must choose exactly one migration invocation.
- No database was contacted, so applied-history evidence is **BLOCKED**, not merely missing.

### 10.5 Proposed-but-unapproved sequences

Two untracked design documents propose different resolutions; **neither is approved, implemented, or validated against a database**:

1. `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` — reissue UI `0004`–`0011` as `V12`–`V19` (product toppings/cheeses/sauces/standard toppings, half-and-half, cart/order modifier columns, modifier indexes) with corrected overlay DDL, targeting 57 tables / 25 indexes; keeps nightly V4 immutable; `RECOMMENDED — OWNER APPROVAL REQUIRED`.
2. `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` — a clean `0020`–`0027` sequence; states explicitly that no design is approved or implemented.

Both conflict in numbering and schema approach and must be treated as proposals until the owner selects one and supplies UD-06 environment history. **OWNER_DECISION_REQUIRED**

### 10.6 Conflicting assumptions and unresolved owner points

| Issue | Current evidence | Required disposition |
|---|---|---|
| Version-4 lineage collision | Two incompatible `0004` files across branches (§10.2). | Owner selects lineage; quarantine the other; never reassign versions. |
| UI `0009` FK targets | `0009_cart_modifier_columns.sql` adds `cart_items.cheese_id`/`sauce_id` FKs against UI `cheeses`/`sauces` tables — a different identity model from nightly's global `cheese_options`/`sauce_options`. | UD-03/UD-05 decision and DBA review before any sequence approval. |
| Shared environment history | No `_sqlx_migrations`/Flyway rows were accessed; prior documents identify only local disposable QA applications. | UD-06 evidence required from owner/DBA for every non-local environment. |
| Fresh staging ownership | Compose staging assets exist, but no provisioned staging evidence exists. | Owner must authorize an isolated fresh Rust-owned staging DB and prohibit historical row migration. |
| Railway runtime expectation | Runbook expects a V4+ SQLx profile and API/worker split, but config apply/execution is unattested. | UD-06/Railway provenance must be collected read-only. |
| Historical compatibility | Flyway adoption path exists but `0004`–`0011` application on a production copy is unproven. | Backup, approval and expansion/contract plan required; no execution without owner authorization. |

## 11. Authentication findings

### 11.1 Better Auth is not integrated

A tracked search over `app`, `backend`, `rust`, `shared`, `infra`, `.github`, `.railway`, and `docs` found **no Better Auth reference**. There is no Better Auth SDK, external identity deployment contract, OIDC/JWKS/introspection adapter, account/provider-linking schema, Better Auth endpoint route, or Android Better Auth flow. Names such as Ktor's `Auth` plugin or Rust's `pizzora-auth` crate do not establish Better Auth. **VERIFIED**

The mandatory architecture rule therefore cannot currently be satisfied. Production cutover must remain blocked until the owner selects and documents one of:

- **Path A:** an actual external Better Auth deployment as the sole identity/session authority, including issuer, endpoints, JWKS/introspection, claim/role mapping, account linking, data ownership and Android flow; or
- **Path B:** an explicit owner-approved amendment/replacement project, with a separate identity migration and data disposition.

Silently relabeling the existing custom auth as Better Auth is not acceptable. **OWNER_DECISION_REQUIRED** (UD-09)

### 11.2 Current custom identity and session authority

| Topic | Current evidence | Finding |
|---|---|---|
| Identity/schema ownership | Flyway V1 and SQLx `0001` define users, staff, sessions, refresh/verification/reset tokens and tickets; no external provider/account-link tables. | Both systems own identity in the same custom PostgreSQL model. |
| Token creation | Ktor `JwtTokenProvider.kt`; Rust `jwt.rs:47-70` builds HS256 tokens from `AuthConfig` with issuer, subject (user), `sid` (session), role, `jti`, `iat`, `exp`. | Same claim family on both sides; cross-runtime token continuity is untested. |
| Sessions/refresh | Ktor login/refresh/logout/reset in `AuthService.kt`; Rust at `service.rs:375-836` (`AuthTokensResponse` snake_case, `:75-80`). | Refresh hashes, rotation, reuse/family revocation and reset revocation are implemented in both. |
| Roles/permissions | V2/`0002` seed three roles and permissions; Ktor `AuthorizationService.kt`; Rust `rbac.rs:20-130`. Route-level permission checks exist (e.g. `orders:read_own`, `orders_payments.rs:256`). | Customer/staff/owner model is present. Android navigation is not an authorization authority. |
| Competing custom paths | Ktor and Rust both route the same nine auth responsibilities (§7 rows 1–9). | Yes; this is a migration hazard, not proof of Better Auth. |
| Password/token storage | Ktor/Rust Argon2id and SHA-256 opaque token hashes. | At-rest design is aligned; preservation or forced re-auth remains an owner/data decision. |
| Android auth | Bearer tokens encrypted via Android Keystore into DataStore (`TokenManager.kt:120-210`), single-flight refresh mutex (`PizzoraApiClient.kt:168-216`), user-scope transitions via `SessionTransitionCoordinator`. | Contract matches custom API, not Better Auth. |
| WS tickets | One-time hashed ticket in Redis with PostgreSQL fallback on both sides. | Source implemented; live revocation tests ignored. |

### 11.3 Data that must be preserved or explicitly reset

If any current identity data remains relevant, do not assume disposable status without approval: users and stable UUIDs, password hashes, verification state, staff/roles/permissions mappings, sessions, refresh-token hashes/families, verification/reset token records, audit actor references, and ownership links in addresses/carts/orders/preferences. A fresh staging DB must not be populated with historical application rows unless separately authorized.

If Path A later introduces external identity, an explicit old-user ↔ external-subject mapping is required. Changing issuer, secret, user IDs or session IDs implies deliberate reauthentication, not accidental compatibility. **OWNER_DECISION_REQUIRED**

---

## 12. Razorpay findings

Razorpay remains intact and mandatory. No live keys or transaction were accessed. The following is source/config evidence only.

| Payment concern | Current implementation | Verification status |
|---|---|---|
| Payment creation / retry | Ktor canonical receipt and outbox command (`PaymentService.kt`); Rust `retry_and_verify.rs:24-285`; worker gateway call outside DB transaction. | Source implemented; concurrent retry/live test ignored. |
| Client signature verification | HMAC checkout formula and secret trimming in both; Rust raw webhook HMAC at `signatures.rs:7-58`; client verify outside DB transaction (`verify_client.rs`). | Hermetic HMAC tests passed; live signature/amount behavior not executed. |
| Webhook verification | Raw-body HMAC before JSON parsing/DB changes; capture/failure/refund event handling in both. | Hermetic HMAC tests passed; live webhook replay not executed. |
| Idempotency | Globally unique receipts, gateway order/payment IDs, payment event IDs, refund idempotency keys; amount/fingerprint conflict checks. | Design strong; ignored `pg18_retry_idempotency` and capture tests were not run. |
| Capture side effects | Lock order/payment/attempt, commit inventory/coupon/slot, place order, write outbox; late/duplicate capture queues refund (`capture.rs`). | Source parity in behavior; **one audit-side mismatch is confirmed below.** |
| Failure handling | Payment failure and amount mismatch reject/track state; dead-letter/outbox errors alert owner. | Amount-mismatch audit divergence is a known mismatch (§7 rows 98/101). |
| Refunds | Owner initiation/requeue/over-refund guard (`refund_ops.rs`), refund webhooks, worker refund dispatch, cancellation full refund. | Source implemented; no refund transaction executed. |
| Reconciliation | Both scan failed/processing refunds and open attempts, match gateway IDs/notes, and recreate only absent failed refunds (`reconciliation.rs`). | Live gateway test not executed. |
| Persistence | Payments/attempt/events/refunds/outbox have strict invariants and unique keys; outbox rows participate in retry fingerprint lookup and must not be treated as disposable. | Schema source verified; runtime preservation not exercised. |
| Android integration | Official SDK pinned (`app/build.gradle.kts:352` `libs.razorpay.checkout`); retry disabled inside SDK; pending launch restored; server verify and owner refund integrated. | Robolectric/mock tests exist but were not run; no physical Razorpay SDK or gateway transaction. |

### 12.1 Known payment gaps

1. **Amount-mismatch audit divergence (confirmed).** Ktor writes an `action = "PAYMENT_AMOUNT_MISMATCH"` audit row before rejecting (`backend/.../payments/PaymentService.kt:479-485`). Rust warns and returns `PaymentError::Conflict { code: "PAYMENT_AMOUNT_MISMATCH" }` **without** an audit row (`rust/crates/pizzora-payments/src/capture.rs:115-128`). This is the basis for the §7 rows 98/101 `CONTRACT_MISMATCH` status. **VERIFIED**
2. **Gateway-order crash recovery is unproven.** Gateway order creation is outside the DB transaction. If it succeeds but response/DB persistence fails, the row can retry; there is no fetch-by-receipt recovery method in the inspected gateway abstraction. Orphan/duplicate gateway orders require explicit Razorpay recovery semantics/tests. **UNVERIFIED / design gap**
3. **Android durable intent keys are missing (confirmed at this HEAD).** Customer retry generates a fresh key per invocation (`app/src/main/java/com/example/orders/OrdersViewModel.kt:339` — `UUID.randomUUID().toString()`); owner refund likewise (`OwnerViewModel.kt:655` — `"owner-refund-${UUID.randomUUID()}"`; `:523` for owner ops). Saved-instance state protects the later SDK launch, not replay of the original HTTP intent after process death or ambiguous response. A durable key policy must be defined. **VERIFIED source / OWNER_DECISION_REQUIRED**
4. **No production credential or sandbox evidence.** Config production fail-fast and staging test-key requirements exist, but no actual Razorpay sandbox lifecycle was executed. **BLOCKED**

## 13. Android and UniFFI findings

No Android implementation was changed.

| Area | Evidence and current state | Finding / mismatch |
|---|---|---|
| API clients | `app/src/main/java/com/example/core/network/PizzoraApiClient.kt` contains **77 distinct API/WS path literals**, all under `/api/v1/**` or `/ws/**`, matching the shared route surface (§7). Bearer auth, single-flight refresh (`:168-216`), nested error envelope, WS ticket and presigned upload are wired. | All 103 shared responsibilities have a client caller; no orphan Android routes were found. |
| Transport security | `TransportSecurityPolicy.requireValidEndpointUrl(baseUrl)` (`:150`); `app/src/main/res/xml/network_security_config.xml` denies cleartext; the debug overlay permits cleartext only for `10.0.2.2`/`localhost`/`127.0.0.1`. Base URL via `BuildConfig.API_BASE_URL` (`AppContainer.kt:105,112`; `app/build.gradle.kts:30-34` debug override, `:60-62` release default `https://api.pizzora.app`). | Source-hardened; staging endpoint policy is a release-management task. |
| DTO/serialization | `shared/contracts` mirrors wire fields; Rust structs use `camelCase`/`SCREAMING_SNAKE_CASE` renames (`dto.rs:25,58,592,624,650`); some shared DTOs use explicit `@SerialName` snake_case (e.g. `KdsDto.kt:9`). | Wire-name reconciliation across the 103 handlers is an M1 contract-matrix task (UD-12-adjacent). |
| Authentication integration | Keystore AES-GCM token encryption (`TokenManager.kt:120-210`), user-scoped cache clearing, WS ticket flow. | Matches custom auth; Better Auth unresolved (UD-09). Robolectric tests were not run. |
| Room database | Committed source declares **version 3** (`PizzoraDatabase.kt:18`, entities incl. modifier columns, `MIGRATION_2_3`). The untracked `app/schemas/.../4.json` describes **version 4** (identity `cf5f9e2f…`, 27-column `cart_items`). | **Source/schema mismatch**: the working tree's only v4 evidence is an untracked export; no committed `MIGRATION_3_4`. UD-07 must disposition version, migration and export policy. **VERIFIED** |
| UniFFI exports | **24 `#[uniffi::export]` blocks** in `rust/crates/pizzora-uniffi/src/lib.rs`, including Phase 8 exports at `:837,850,927,1346,1467`. | Core adapter tests passed (11). |
| Native bindings | `UniffiRustDomainBridge.kt:57-58` reports `isNativeRustActive = true` / `"uniffi-pizzora-core"`; but it contains **none** of the six Phase 8 exports (no `pricing_validate_half_and_half`, `cart_validate_with_modifiers`, `reorder_validate_items`, `catalog_check_modifier_availability`). `PlatformRustDomainBridgeProvider.createOrNull()` returns `null` in the fallback source set. | **Bridge gap**: Phase 8 native pricing/validation/reorder exports are generated but unconsumed; Android silently uses `KotlinContractsDomainBridge` (`bridgeImplementationName = "kotlin-shared-contracts"`) in the fallback source set. |
| UniFFI source defects | Half-and-half validation keys toppings by **price** (`left/right_topping_extras: Vec<i64>`) not ID, so price collisions defeat distinctness/overlap checks (`lib.rs:432-434,883-901`); validation issue codes are emitted as Rust debug enum names via `format!("{:?}", i.code)` (`:1045`). | **VERIFIED source defects** (open Phase 8 FFI findings; also recorded as PRIOR_EVIDENCE in `docs/PHASE9_READINESS_ASSESSMENT.md:384`). |
| Reorder | Android client calls `POST /api/v1/orders/{orderId}/reorder` (`PizzoraApiClient.kt`); both backends implement it flag-gated with differing fallback behavior (§7 row 47). | Reorder exists but its fallback/wire contract needs the M1 matrix decision (UD-12). |
| Local backup | `backup_rules.xml` / `data_extraction_rules.xml` exclude secure prefs and Room files. | Do not rely on device backup for session/data continuity. |
| Test inventory | **355 `@Test` annotations across 79 Kotlin test files** under `app/src/test`, `app/src/androidTest`, `backend/src/test`, `shared` (counted at HEAD). | Only the Rust hermetic suite was executed; Kotlin/Android tests are inspected evidence. |

### 13.1 Missing native/owner-admin integrations

- No runtime assertion proves native Rust is active before claiming native pricing behavior; the `uniffiBridge` source set is selected by build flags and can be absent.
- No generated binding is committed; hand-editing or assuming local generated output is not acceptable.
- Room v4 has no committed entity/migration source at this HEAD.

---

## 14. Railway and CI/CD findings

No Railway apply, deploy, secret read, workflow dispatch, or production configuration change was performed.

| Asset | Current evidence | Finding |
|---|---|---|
| Active Railway IaC | `.railway/railway.ts:1-17` declares `partial = "pizzabi"` targeting live production project `bubbly-peace`, with the Rust API and a standalone worker; pre-deploy runs `--migrate-only`; required secrets are documented as dashboard-only. | Desired state is clear; no apply output or deploy evidence. **Never applied by this audit.** |
| Isolated template | `.railway/railway.template.ts` provisions PostgreSQL/Redis/Mailpit/API/worker for a new stack and warns never to apply against `bubbly-peace`. | Good safety guard; it pins a source branch, not an immutable candidate digest. |
| Ktor rollback | `.railway/railway.ktor-rollback.ts` restores only the Ktor API service; no Ktor worker resource. | **Incomplete rollback topology** and no handling for Rust-created email rows (§8.2). |
| Rust image | `infra/Dockerfile.rust` builds both binaries with locked dependencies, non-root user, and health probes. | Reproducible build source; no digest or built-image evidence. |
| Ktor image / rollback compose | `infra/Dockerfile.backend`; `infra/docker-compose.ktor-rollback.yml` includes API and Ktor worker. | Better than Railway rollback but not a complete Railway rollback plan. |
| Staging/production compose | `infra/docker-compose.rust-staging.yml` and `infra/docker-compose.prod.yml` separate migrate/API/worker and readiness. | Desired topology only; no execution evidence. |
| Health endpoints | API live/ready and worker health are routed in both stacks. | Compose healthchecks exist; Railway runtime health not demonstrated. |
| Environment variables | `infra/.env.production.example`, `infra/.env.railway.example`, `infra/.env.rust-staging.example`, `.env.example` (added at `31f24b0`) document names with placeholder values; `pizzora-config` fail-fast validates critical production values. | Templates only; no secret was read or created. |
| Migration execution | Runbook (`infra/RUNBOOK.md:1-8`): pre-deploy `--migrate-only` acquires advisory lock `884210001`, verifies Flyway V1–V3, baselines `_sqlx_migrations` 1..=3, then applies additive V4+; runtime uses `RUN_MIGRATIONS_ON_STARTUP=false` with read-only verify. | Strategy is documented; actual execution, lock behavior and applied versions unverified. |
| Rollback assets | Ktor Docker/compose and Railway partial definitions exist; `infra/scripts/backup-postgres.sh`, `restore-postgres.sh`, `verify-backup-restore.sh`, `verify-production-cutover.sh`, `verify-staging-tls-and-recovery.sh` exist. | No image digests, drill output, or worker restoration proof. |
| Security controls | Caddy/Nginx configs block `/metrics` in Compose; the Rust router registers `/metrics` publicly (`router.rs:58`) and CORS allows `Any` (`:35-36`); Railway IaC has no edge block. | Public metrics exposure is unresolved for Railway. |

### 14.1 CI workflow findings

`.github/workflows/` contains exactly four workflows at HEAD: `security-and-ci.yml`, `publish-rust-backend.yml`, `publish-backend.yml`, `phase4-android-emulator-qa.yml`. **VERIFIED**

`security-and-ci.yml`:

- Triggers: push to all branches, tags `v*.*.*`, pull requests, `workflow_dispatch`, and a nightly `schedule: cron '17 2 * * *'` running the complete validation suite (Rust unit + PostgreSQL/Redis integration with `--ignored`, Android unit + API 36 instrumentation, Docker validation, security policy audit) **without publishing artifacts** (`:3-15`).
- `permissions: contents: read` and per-event concurrency groups (`:17-32`).
- Stage 0 preflight: Phase 18 security/policy check, Gradle wrapper mode `100755` verification, Rust toolchain pinned 1.88.0, Cargo.lock presence/tracking plus `cargo metadata --locked` mutation check, workflow YAML validation (`:34-90+`).
- Later stages cover Rust fmt/clippy/check, Kotlin contracts/backend, Android bindgen, Rust/Kotlin parity, workspace unit, PostgreSQL 18/Redis integration with `--ignored`, Android unit/Robolectric, API 36 instrumentation, Docker validation/publish, release APK, and fail-closed nightly/main gates. **VERIFIED as source; no run was fetched or dispatched during M0.**

### 14.2 Smoke and rollback script caveats

- `infra/scripts/verify-production-cutover.sh` exists at HEAD but was not executed; its PASS conditions (including optional authenticated checks and invalid-webhook-only coverage) must be reviewed and corrected before any cutover evidence is produced. Inspected source shows the same shape of risk reported by prior phases; the exact line-level findings below are **PRIOR_EVIDENCE** pending re-inspection during a later phase:
  - camelCase `accessToken`/`refreshToken` reads versus the actual snake_case DTO,
  - top-level `code`/`message` expectations versus the nested error envelope,
  - permitted skips that still print PASS,
  - only invalid-webhook-signature rejection tested.
- `restore-postgres.sh` / `verify-backup-restore.sh` provide coarse Flyway/SQLx/table-count verification only; no drill output exists, and no restore was performed during M0. **UNVERIFIED**
- The active Railway Ktor rollback definition lacks a worker resource. A rollback without the worker strands sequencing/payment/refund/notification processing and cannot safely consume Rust email rows (§8.2). **VERIFIED asset inventory**

## 15. Existing test coverage

### 15.1 Executed hermetic Rust evidence

At exact HEAD, during this audit on **2026-12-02 (UTC)**, the following command was executed from `rust/` and completed successfully (exit 0):

```bash
RUSTUP_TOOLCHAIN=1.88.0 cargo test --workspace
```

Result: **67 passed; 0 failed; 21 ignored.** It generated only ignored `rust/target/` artifacts; no tracked file changed.

| Crate / target | Passed | Ignored | Notable passed evidence |
|---|---:|---:|---|
| `pizzora-api` unit | 7 | 0 | DTO wire names, OpenAPI contract paths, rate limiter/fallback, realtime hub, storage/SigV4, middleware/security headers, body/rate limits. |
| `pizzora-api` integration (`pg18_http_contracts`, `pg18_phase8_reorder`, `pg18_realtime_ws`) | 0 | 11 | Ignored live-PG suites (3 + 5 + 3). |
| `pizzora-auth` unit | 6 | 1 | Ktor Argon2id fixtures, JWT/token checks, AEAD rotation/tamper/scrub, deterministic SMTP message ID, redaction/fault. |
| `pizzora-config` unit | 5 | 0 | Dev defaults, URL normalization, credential overrides, `production_fails_fast_without_leaking_secrets_in_errors_or_debug`, S3 contract. |
| `pizzora-core` (unit/edge + golden + Phase 8 golden) | 21 | 0 | 8 unit/edge, 2 Kotlin golden vectors + storage keys, 11 Phase 8 golden/validation-error-code vectors. |
| `pizzora-db` unit | 7 | 3 | Flyway CRC oracle, embedded V1–V3, audit cursor, in-memory cache, expected 51 tables / 13+12 indexes (`migrator.rs:918-926`). |
| `pizzora-payments` unit | 6 | 0 | Razorpay receipt golden vectors, blank rejection, retry fingerprint, HMAC checkout/webhook, gateway idempotency/fault, secret redaction. |
| `pizzora-payments` integration (`pg18_capture_webhook_reconciliation`, `pg18_retry_idempotency`) | 0 | 2 | Ignored live-PG suites. |
| `pizzora-uniffi` unit | 11 | 0 | Thin adapter delegation, error mapping for Phase 8 variants, malformed-UUID safety. |
| `pizzora-workers` unit | 4 | 0 | Backoff bounds, internal command filtering, event/inbox mapping, health/metrics state. |
| `pizzora-workers` integration (`pg18_workers`) | 0 | 4 | Ignored live-PG suite. |
| **Total** | **67** | **21** | Ignored tests require a live PostgreSQL 18.6 instance at `DATABASE_URL`. |

The 21 ignored live tests are not failures and were not claimed as passes. Their `#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]` markers were read at HEAD; no database was contacted. **VERIFIED as source; execution BLOCKED**

### 15.2 Inspected but not executed suites

- Kotlin shared contracts, Ktor backend (`backend/src/test`), Android unit/Robolectric and instrumentation: together **355 `@Test` annotations across 79 files** at HEAD. Inspected inventory only; nothing was executed in M0.
- CI history and prior phase reports (`docs/PHASE4_*`–`docs/PHASE9_*`) provide **PRIOR_EVIDENCE** only. No CI run was fetched during M0 and no workflow was dispatched.

### 15.3 Verification conclusion

Hermetic evidence establishes that the Rust workspace compiles and key deterministic invariants pass at this HEAD. It does **not** establish:

- live PostgreSQL migration/fresh/recovery behavior,
- live HTTP route parity (DTO/status/error/side effects),
- worker crash/shutdown/duplicate-consumer behavior,
- Razorpay sandbox lifecycle,
- Android native/runtime/staging verification,
- Railway deployment/rollback behavior.

---

## 16. Verified completed work

The following may be called complete at this HEAD in the narrow sense stated:

1. Exact Git baseline, branch/upstream relationship, worktree inventory and working-tree preservation. **VERIFIED**
2. Eight-crate workspace/toolchain/lockfile inventory and responsibility map. **VERIFIED**
3. Full 103-row route/method parity matrix with identical normalized path sets, including 7 source-verified contract mismatches. **VERIFIED source inventory; runtime parity UNVERIFIED**
4. Fourteen-criterion Ktor/Rust worker matrix, including the mixed-email-row defect. **VERIFIED source inventory**
5. Immutable V1–V3 byte identity, UI-lineage `0004`–`0011` inventory/hashes, runner design, and the nightly `0004` version collision. **VERIFIED**
6. Better Auth absence, custom auth implementation, and data-preservation surface. **VERIFIED**
7. Razorpay implementation/idempotency/refund/reconciliation design and one audit-side mismatch. **VERIFIED source; no transaction**
8. Android API/DTO/Room/UniFFI inspection and the v3-source/v4-schema mismatch. **VERIFIED source**
9. Docker/Railway/Compose/CI/backup assets and their evidence gaps. **VERIFIED assets; no deployment**
10. Hermetic Rust execution: 67 passed, 0 failed, 21 ignored, at exact HEAD. **VERIFIED**
11. `docs/RUST_PORT_BASELINE.md` and the interactive roadmap deliverables, with static QA. **VERIFIED after completion in §22**

## 17. Incomplete work

1. **Live PostgreSQL verification** of migration, routes, workers, payments and realtime. All 21 live tests remain ignored at HEAD.
2. **Ktor↔Rust parity closure** for the 7 confirmed mismatches and field-level review of all 96 unverified rows.
3. **Migration reconciliation**: owner selection between the UI `0004`–`0011` lineage, the nightly `0004` lineage, the proposed `V12–V19` reissue, and the proposed `0020`–`0027` redesign; UD-03/UD-05/UD-06 closure.
4. **Better Auth architecture** and identity data disposition (UD-09).
5. **Worker ownership/consolidation** decision, per-loop supervision/restart policy, mixed-runtime email quarantine, and worker drain proof.
6. **Razorpay crash recovery, durable Android intent keys, sandbox lifecycle and reconciliation evidence.**
7. **Railway deployment evidence**, digest pinning, metrics protection, complete Ktor rollback API+worker, and smoke-script correction.
8. **Android Room committed schema/migration resolution** (source v3 vs untracked v4 export), migration execution, UniFFI runtime activation and Phase 8 export consumption, and staging Android verification.
9. **UniFFI source defects**: price-keyed half-and-half validation, debug-name issue codes.
10. **Reorder contract closure**: flag gating, fallback semantics and wire names (UD-12).

## 18. Critical blockers

| ID | Blocker | Evidence basis | Resolution path |
|---|---|---|---|
| B-01 | Better Auth authority absent while mandatory. | §11.1. | Owner selects Path A/B and supplies contract or amendment (UD-09). |
| B-02 | Migration version-4 lineage collision and no approved post-`0003` sequence. | §10.2, §10.5. | UD-03/UD-05 plus one approved lineage; quarantine the other. |
| B-03 | No shared/shared-environment applied migration history. | §10.6. | UD-06 owner/DBA evidence. |
| B-04 | Ktor worker mishandles Rust email commands. | §8.2. | Prohibit mixed workers; explicit rollback procedure. |
| B-05 | Worker loop supervision/drain and duplicate-consumer protection unproven. | §8/§9. | M7 design and live tests. |
| B-06 | 7 confirmed API contract mismatches and sparse per-route contract evidence. | §7. | M1 contract matrix and test fixtures. |
| B-07 | Razorpay capture amount-mismatch audit divergence and crash recovery unresolved. | §12.1. | M6 owner/test design. |
| B-08 | No exact-HEAD live-PG/integration evidence (21 ignored suites). | §15.1. | Authorized isolated test run, not production. |
| B-09 | No Railway deployment, digest, metrics, rollback drill or complete Ktor worker rollback. | §14. | M10/M11/M12 evidence gates. |
| B-10 | UniFFI Phase 8 exports unconsumed by Android; runtime activation can silently fall back. | §13. | M9 binding provenance/activation proof. |
| B-11 | UniFFI source defects: price-keyed half-and-half validation, debug-name issue codes. | §13. | M9/M3 fixes with golden coverage. |
| B-12 | Android Room schema conflict: source v3 vs untracked v4 export, no committed `MIGRATION_3_4`. | §13. | UD-07 and M9. |
| B-13 | Branch divergence makes future integration non-trivial (43 commits behind nightly; merge conflicts in migrator/DTO/Android). | §2. | Owner-directed integration strategy; dry-run conflict list already captured. |
| B-14 | Production cutover and Ktor retirement require separate approvals. | §14/§20. | Hard manual gates only (UD-08, UD-13). |

## 19. Risks and dependencies

| ID | Risk / dependency | Severity | Current control |
|---|---|---|---|
| R-01 | Owner decisions are treated as approval without written evidence. | Critical | This report labels every UD unapproved. |
| R-02 | Historical UI/nightly/reorder artifacts from other branches are assumed to exist at current HEAD. | Critical | Current tree inspected; cross-branch differences marked VERIFIED/PRIOR_EVIDENCE. |
| R-03 | Mixed Ktor/Rust workers or APIs run against one DB. | Critical | Deployment prohibition recommended; no runtime enforcement yet. |
| R-04 | Staging success is interpreted as production authorization. | Critical | Separate M12 approvals required. |
| R-05 | Fresh DB assumed safe for protected identity/payment data. | Critical | Data disposition and no-row-migration rules required. |
| R-06 | Public `/metrics` leaks operational data on Railway. | High | Compose edge blocks exist; Railway block missing. |
| R-07 | CORS `Any` with Authorization increases browser-origin trust. | High | Must be constrained or explicitly accepted. |
| R-08 | IP trust/rate limits depend on unverified edge header handling. | Medium | Security review and trusted-proxy configuration. |
| R-09 | Outbox retention deletes terminal email rows before audit retention is agreed. | Medium | Owner approval/retention policy. |
| R-10 | Android users lose sessions/state if identity or local policy changes (Room v3→v4 unresolved). | Medium | Preserve or deliberately reset with user-visible policy. |
| R-11 | Native Rust is assumed active because bindings build. | Medium | Runtime activation assertion required. |
| R-12 | CI feature-push green result is mistaken for full-tier green. | High | Require exact-HEAD full-tier (nightly) run. |
| R-13 | Smoke-script false PASS masks auth/worker/payment gaps. | High | Correct before any cutover evidence. |
| R-14 | Rollback lacks worker and email-command compatibility. | Critical | Complete/dry-run rollback plan before cutover. |
| R-15 | Reorder flag default differences (`PIZZORA_FEATURE_REORDER`) cause environment-dependent behavior. | Medium | Explicit environment contract in M1/M8. |

## 20. Unresolved owner decisions

| ID | Decision | Current recommendation / open question | Status tag (from `docs/OWNER_ARCHITECTURE_DECISIONS.md:26-40`, untracked; reconciled with this HEAD) |
|---|---|---|---|
| UD-01 | Approve layered unified builder as canonical. | Rust core/API should own pricing/validation/signature; Ktor remains parity only. Note: this branch lacks the nightly builder routes; UD-01 is entangled with the lineage decision (B-02). | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-02 | Half-and-half pricing precedence and whether preset surcharge stacks with size multiplier. | Preserve recorded arithmetic unless approved otherwise; UniFFI price-keyed defect must be fixed first (B-11). | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-03 | Global cheese/sauce mapping, overlay pricing/availability, recipe preservation. | Scope direction owner-decided; mapping/overlay evidence incomplete; UI `0009` FK targets conflict with the global model. | `UNRESOLVED — MORE EVIDENCE REQUIRED` (scope direction `DECIDED — EVIDENCE SUPPORTED`) |
| UD-04 | Included vs standard vs removed vs half topping precedence. | Separate entitlements with explicit no-double-count/no-negative-credit rules. | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-05 | Approve one post-`0003` sequence: UI `0004`–`0011` as-is, `V12–V19` reissue, `0020`–`0027` redesign, or reject. | Two competing untracked designs exist; nightly `0004` collides with UI `0004`. | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-06 | Provide read-only migration history for every shared environment. | No DB was contacted; owner/DBA must supply attestation (audit verdict: `PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`). | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-07 | Room v4 schema/data policy. | Committed source is v3; the v4 export is untracked; no `MIGRATION_3_4` exists. Approve preservation or reset and commit/export policy. | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-08 | Ktor frozen parity and retirement timing. | Freeze Ktor; retirement only after separate stability-window approval. | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| UD-09 | Better Auth Path A/B and identity migration. | Do not relabel custom auth; production remains blocked. | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| UD-10 | Server quote identity, TTL, stale rejection and authoritative route. | Define fields/status and one route; server repricing already prevents client prices. | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-11 | Cart identity/versioning, durable undo and canonical mutation responses. | Server IDs, correlation/version keys, documented undo limitation or durable undo. | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-12 | Reorder scope, wire names and fallback semantics. | Reorder exists flag-gated on both backends with differing fallback behavior (§7 row 47); decide contract, not existence. | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-13 | Protected data disposition, rollback policy, cutover and retirement. | Staging-only now; separate written approvals later. | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |

Historical records in `docs/OWNER_ARCHITECTURE_DECISIONS.md`, `docs/PHASE9_READINESS_ASSESSMENT.md:404` (final verdict **`BLOCKED`**), and `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` are untracked or prior-SHA documents; they inform dependencies but do not constitute current approvals. **PRIOR_EVIDENCE**

## 21. Recommended M1 entry criteria

M1 may start only as an architecture/contract/decision phase, not database implementation.

1. Owner reviews this report and records accepted M0 findings without editing historical evidence.
2. Owner names decision owners and supplies Better Auth Path A/B evidence or an explicit amendment.
3. UD-03/UD-05/UD-06 are answered enough to select and quarantine exactly one migration lineage (UI `0004`–`0011`, nightly `0004` lineage, `V12–V19`, or `0020`–`0027`).
4. A signed route/contract matrix is created from §7, resolving all 7 mismatches and confirming the 96 unverified rows field-by-field.
5. OpenAPI/request/response/error schemas are expanded before any implementation change.
6. Worker ownership rules are written: exactly one active worker family at every step; no Ktor consumption of Rust email commands; rollback requires API+worker and an email-row plan.
7. Razorpay recovery and Android durable intent-key policy are accepted for M6 design.
8. Exact-HEAD live test environment is separately approved and isolated; staging/production credentials remain forbidden.
9. Reorder (UD-12), quote identity (UD-10) and cart mutation (UD-11) contracts are decided before M5.
10. M0 is marked complete only after owner review; this report's `READY FOR OWNER REVIEW` state must not be edited into completion automatically.

**M1 exit should not be claimed until the signed contract matrix, owner decisions, worker topology and auth evidence exist.** M2 remains blocked by UD-03/UD-05/UD-06.

## 22. Evidence index and final state

### 22.1 Primary M0 evidence index

| Evidence | Exact path / command | Status |
|---|---|---|
| Git state | `git rev-parse --show-toplevel`, `git status --porcelain=v2 --branch`, `git rev-parse HEAD^{tree}`, `git remote -v`, `git worktree list --porcelain`, `git merge-base`, `git merge-tree --write-tree` (dry-run) | **VERIFIED** |
| Rust workspace | `rust/Cargo.toml:15-57`, `rust/Cargo.lock:1-4`, `rust/rust-toolchain.toml`, all eight `crates/*/Cargo.toml` and source modules | **VERIFIED** |
| Router count/surface | `rust/crates/pizzora-api/src/router.rs:53-303`; direct `.route` chain inspection (82 calls / 103 handlers) | **VERIFIED** |
| Ktor route files | 22 `backend/src/main/kotlin/com/pizzora/backend/**/*Routes.kt` files plus `Application.kt:305-330` and `WorkerMain.kt:178,192` | **VERIFIED** |
| Hermetic Rust run | `RUSTUP_TOOLCHAIN=1.88.0 cargo test --workspace` from `rust/`, executed 2026-12-02 at exact HEAD; 67 passed/0 failed/21 ignored | **VERIFIED** |
| Ignored live tests | Exact suites listed in §15.1; `#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]` markers read at HEAD | **VERIFIED as source; execution BLOCKED** |
| Migration identity | `cmp` and `sha256sum` of V1–V3 Flyway/SQLx pairs; SHA-256 of `0004`–`0011`; `git ls-tree` of the migration directory | **VERIFIED** |
| Migration runner | `rust/crates/pizzora-db/src/migrator.rs:12-20,160-163,193,347-388,727-738,843,893-926` | **VERIFIED** |
| Proposed migrations | `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` (untracked); no `0012+` files | **VERIFIED absence / PRIOR_EVIDENCE design** |
| Better Auth absence | Tracked search over application/deployment code; custom JWT/session/auth source paths in §11 | **VERIFIED** |
| Worker email hazard | `RealtimeEventMapper.kt:21-24`, `WorkerMain.kt:96-153`, Rust filters `pizzora-workers/src/lib.rs:84-85`, `broadcast.rs:74-75` | **VERIFIED** |
| Razorpay source | `signatures.rs:7-58`, `retry_and_verify.rs:24-285`, `webhook.rs:25-275`, `capture.rs:115-128`, `reconciliation.rs`, refund/outbox modules; Android `app/build.gradle.kts:352` | **VERIFIED source; transaction BLOCKED** |
| Android/UniFFI | `PizzoraApiClient.kt` (77 path literals), `PizzoraDatabase.kt:18` vs untracked `4.json`, `UniffiRustDomainBridge.kt:57-58`, `PlatformRustDomainBridgeProvider.kt`, `rust/crates/pizzora-uniffi/src/lib.rs:432-434,883-901,1045` | **VERIFIED source/generated; runtime UNVERIFIED** |
| Railway/CI | `.railway/*.ts`, `infra/Dockerfile.rust`, compose files, 4 workflows in `.github/workflows/`, `infra/RUNBOOK.md:1-8`, `infra/scripts/*` | **VERIFIED assets; deployment UNVERIFIED** |
| Historical audits | Tracked `docs/PHASE4_*`–`docs/PHASE9_*` and the untracked docs listed in §3.1; prior line numbers and older HEADs | **PRIOR_EVIDENCE** |
| No DB/deploy/secret action | M0 operation boundary | **VERIFIED** |

### 22.2 Created and preserved files

| Path | State |
|---|---|
| `docs/RUST_PORT_BASELINE.md` | **Created by M0.** This report. Self-hash is not embedded because a file cannot contain its own digest; record it with `sha256sum docs/RUST_PORT_BASELINE.md`. |
| `docs/RUST_BACKEND_PORT_ROADMAP.html` | **Created by M0.** Standalone interactive roadmap (see §22.3). |
| All 15 paths listed in §3.1 | Preserved untracked, unmodified. |
| `rust/target/**` ignored artifacts | Only normal Cargo test build output; not project source. |

### 22.3 HTML roadmap static QA

The HTML roadmap was inspected after creation for:

1. no external resource reference: no `<link>`, `<img>`, `<iframe>`, `<object>`, `<embed>`, `@import`, `fetch`, or `XMLHttpRequest`; the only `http://` occurrences are required SVG namespace constants;
2. exactly one inline `<style>` and one inline `<script>`, with no external font/image/library dependency;
3. all 13 milestones M0–M12 with unique stable task IDs, including M0 (10 tasks), M1 (8), M2 (8), M3 (9), M4 (7), M5 (8), M6 (8), M7 (10), M8 (8), M9 (10), M10 (9), M11 (10), M12 (8) — 113 tasks total;
4. **M0 contains no `COMPLETE` tasks**: audit tasks are `READY_FOR_REVIEW` pending owner acceptance, and both deliverables are `READY_FOR_REVIEW`; future milestones are `NOT_STARTED` or `BLOCKED`, and no future milestone is marked `COMPLETE`;
5. derived overall, per-milestone, status, blocked and current-stage calculations;
6. export/import/reset/settings, schema-version 1 validation and no-definitions reset logic;
7. task search plus milestone/status/completion filters, risk search plus severity/milestone/decision filters, and explicit reset-filter actions;
8. semantic landmarks, tab/tabpanel roles, keyboard handlers, visible focus, skip link, dialog-based reset confirmation, ARIA labels, and `prefers-reduced-motion`;
9. HTML parser balance, no unclosed tags and no duplicate element IDs.

Runtime browser automation was unavailable in the audit environment (no browser or Node.js installed). Therefore DOM interaction, localStorage refresh persistence, import flow, keyboard behavior, and browser console cleanliness remain **UNVERIFIED** until opened in a modern browser. The roadmap uses defensive storage handling and works without localStorage in memory, but this fallback itself was not browser-executed.

### 22.4 Final owner-review gate

- **Do not begin backend implementation, migration execution, deployment, or production cutover from this report.**
- M0 remains `READY FOR OWNER REVIEW` until the owner explicitly accepts it.
- M1 may proceed only under §21 entry criteria.
- Production cutover and Ktor retirement remain separate hard gates requiring explicit written approval.
- No test result in this report may be used to claim staging or production readiness.

**M0 final baseline verdict: READY WITH BLOCKERS for M1; NOT READY for implementation closure or any deployment.**

---

## 23. M1 reconciliation — conflict register and resolutions (2026-12-02)

M1 re-inspected the repository at the same HEAD (no commits occurred) and reconciled the Rust port documentation against **existing implemented behavior** and **previously accepted decisions**, in that priority order. The decisive new input was the tracked, signed Phase 8 record `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`, which M1 treats as binding accepted architecture:

- §4.1–§4.2 pin the accepted migration lineage: **SQLx `0001`–`0011`, 51 tables**, V1–V3 byte-identical and immutable — matching `migrator.rs:918-926` exactly.
- §6.3 pins the reorder contract: camelCase wire names, **name-matching fallback with warnings** for historical orders, never silently substituted, no cart mutation.
- §6.4 pins the feature-flag contract (`PIZZORA_FEATURE_*`, default enabled).
- §7 pins the required UniFFI export contract.

### 23.1 Conflict register

| ID | Class | Preserved decision / behavior | Conflicting Rust-port proposal | Evidence | Resolution |
|---|---|---|---|---|---|
| C-01 | Direct contradiction / DB divergence | Accepted lineage `0001`–`0011` (51 tables) | Nightly `0004_custom_pizza_builder.sql` (version-4 collision; merge-tree conflicts in `migrator.rs`, `dto.rs`, Android) | Accepted record §4.1–§4.2; `migrator.rs:918-926`; `git ls-tree origin/nightly` | **Preserve** accepted lineage; nightly = unapproved competing proposal; no merge/rename/execution |
| C-02 | DB divergence / documentation | Immutable accepted sequence `0001`–`0011` | Untracked `V12–V19` reissue and `0020`–`0027` redesign (renumber the accepted sequence) | Untracked docs; accepted §4.2 | **Preserve** accepted sequence; proposals **not adopted**; adoption requires written owner amendment of the accepted contract |
| C-03 | Authentication divergence | Implemented custom HS256-JWT/Argon2id authority | Plan-level D9-11 "Better Auth mandatory" read as automatic replacement | `PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md:54,85,339-364`; zero Better Auth references repo-wide; UD-09 `BLOCKED` | **Preserve** custom authority; Better Auth strictly owner-gated (UD-09); no parallel authority |
| C-04 | API contract divergence | Reorder: name-matching fallback + warnings, camelCase, no cart mutation | Rust nil-UUID fallback ⇒ unavailable; diverges from accepted contract | `PHASE8_BACKEND_CONTRACT.md:99`; accepted §6.3; Ktor `OrderService.kt:885-935` vs Rust `orders.rs:316-318` | **Preserve** accepted contract; Rust fix recorded (unauthorized in M1) |
| C-05 | API contract divergence | `reason` defaults to `MANUAL_ADJUST` | Rust rejects omitted `reason` | `InventoryDto.kt:42` vs `pizzora-db/src/inventory.rs:106,378-386` | **Preserve** Kotlin wire behavior; Rust default recorded |
| C-06 | Payment divergence | `PAYMENT_AMOUNT_MISMATCH` audit written before reject | Rust capture path writes no audit row | `PaymentService.kt:479-485` vs `capture.rs:115-128` | **Preserve** Ktor reference; Rust parity fix recorded (M6) |
| C-07 | API/worker divergence | Synchronous email via `EmailDeliveryProvider` | Rust sealed-outbox async email lane | `EmailDeliveryProvider.kt:15-79`; `AuthService.kt:97,178,502` | **Preserve** sync semantics as compatibility reference; queued mode = owner-approved intentional change only |
| C-08 | Worker divergence | Rust filters all 3 internal commands | Ktor filters only 2 (missing `EMAIL_DELIVERY_REQUESTED`) | `RealtimeEventMapper.kt:21-24` vs `pizzora-workers/src/lib.rs:84-85` | **Preserve** Rust filter; binding rule: one worker family per DB; Ktor never consumes Rust outbox |
| C-09 | Android divergence | Committed Room **v3** schema of record | Untracked v4 export implies v4 current | `PizzoraDatabase.kt:18` vs `app/schemas/…/4.json` | **Preserve** v3; UD-07 required; no schema change |
| C-10 | Android divergence | Accepted UniFFI contract; Kotlin fallback active | Price-keyed half-and-half validation + debug-name codes; Phase 8 exports unconsumed | Accepted §7/§5.3; `lib.rs:432-434,883-901,1045`; bridge source | **Preserve** Android behavior; FFI fixes + provenance + bridge consumption are preconditions (M3/M9) |
| C-11 | Deployment/operational divergence | Production `bubbly-peace` protected; history unattested | Rust IaC declares production pre-deploy migrate as if appliable | `.railway/railway.ts:1-17`; UD-06 | **Preserve** production as-is; IaC = desired-state documentation; staging-first; rollback must include worker |
| C-12 | Documentation-only | Current scope = `ui-ux-changes` lineage (no builder routes at HEAD) | Roadmap text implied nightly builder routes present | Nightly-only tree; router inspection | **Revise** wording to lineage-conditional (done) |
| C-13 | Documentation-only | Accepted §6.3 fixes reorder wire names/fallback | Former UD-12 ambiguity implied open choice | Accepted §6.3 | **Preserve** accepted contract; UD-12 = confirmation of accepted contract (owner may override) |

### 23.2 Non-conflicts verified

- `runnerctl` separation: zero references in the repository — satisfied; nothing changed.
- Feature flags: Ktor and Rust both match accepted §6.4 — not a divergence.
- UI/UX plan (`docs/design/custom-pizza-builder-ui-ux-plan.md`): design-only, depends on preserved contracts — preserved verbatim.
- Tracked `PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`: consistent with UD-08 gate — untouched.

### 23.3 Outcome

- Conflicts **resolved/escalated**: 13 registered; 0 remaining unresolved at the architecture level (all either preserved-by-decision or escalated to a named owner gate).
- Decisions **resolved by prior accepted evidence** (no owner approval invented): repository-level migration lineage (UD-05 evidence prepared; owner confirmation still required), UD-12 reorder contract, feature-flag contract.
- Decisions **still required from the owner**: UD-01–UD-04, UD-05 confirmation, UD-06, UD-07, UD-08, UD-09, UD-10, UD-11, UD-13, OD-15 — unchanged in status; see baseline §20 and `docs/RUST_PORT_M1_REPORT.md` §4.2.
- Authoritative target architecture: `docs/RUST_PORT_ARCHITECTURE.md`. M1 verdict and M2 conditions: `docs/RUST_PORT_M1_REPORT.md` (**M1 COMPLETE WITH BLOCKERS; M2 BLOCKED** pending UD-05 confirmation, UD-06 attestation, and an authorized isolated PostgreSQL).
- Roadmap task count changed 113 → 116 (added `M1-T09…T11`); all other task identifiers unchanged; no task or milestone is `COMPLETE`.

---

## 24. M2 record — database foundation verification (2026-12-02)

Owner accepted M0/M1 and confirmed the lineage; M2 verified it end-to-end in an **isolated** PostgreSQL 18.6 instance (Docker `postgres:18.6`, container `pizzora-m2-pg`, `127.0.0.1:15432`-only, generated credentials — never a shared environment; **UD-06 attestation for shared environments is still missing and remains the sole blocker**). Full detail: `docs/RUST_PORT_M2_REPORT.md`.

| Verification | Result |
|---|---|
| Migration integrity (static) | 11 files, versions unique/ordered, 51 tables, 0 dangling FK targets, checksums (SHA-256 ≡ M0 records; SHA-384 basis live-validated) — **PASS** |
| Profile A fresh bootstrap | `--migrate-only`: `mode=FreshBootstrap`, `[1..=11]`, exit 0; 51/51 tables exact-match `EXPECTED_TABLES`; 25/25 expected indexes; V2 seeds 3 roles/22 permissions — **PASS** |
| Profile B Flyway adoption | Fixture V1–V3 + pinned CRCs → `mode=AdoptedExistingFlyway`, `[1..=11]`; `flyway_schema_history` untouched (3 rows) — **PASS** |
| Profile C rollback/reapply | Documented §4.5 drop-V4+ → `mode=ResumedSqlx`, `[1..=11]`; schema identical after restore; data-bearing rollback recorded as irreversible-without-plan — **PASS** |
| Profile D concurrency/failure | Two concurrent `--migrate-only` both exit 0 (`FreshBootstrap` + `ResumedSqlx`, advisory-lock serialized); unreachable-DB and bad-credential preflights fail fast (exit 1); healthy preflight exit 0 — **PASS** |
| Tests | `fmt` ✓, `check` ✓, hermetic **67/0/21**, live-PG ignored suite **21/21 passed** (migrator fresh/adopt/tamper/concurrency + rollback/reapply + full api/auth/payments/workers integration) — **combined 88 passed / 0 failed** |

M2 source-code changes: **none** (foundation already matched the accepted architecture; documentation only). M3: **READY (conditional)** — see the M2 report §10. Shared-environment migration execution remains **BLOCKED** pending UD-06.

### 24.1 Owner-authorized local Docker re-verification (2026-12-02)

The owner authorized a dedicated disposable Docker PostgreSQL 18.6 instance (container `pizzabi-m2-pg`, volume `pizzabi-m2-verify-pgdata`, database `pizzabi_m2_verify`, user `m2_verifier`, loopback-only port 15434) and restricted collection: **"Do not collect migration-history evidence from shared databases. The database used for this M2 verification is disposable test data and will be deleted."** — recorded as an owner-approved test-only scope restriction, explicitly **not** the factual declaration "No shared applied migration history exists".

All four profiles re-executed and **PASSED** on this instance, including a true mid-sequence SIGKILL interruption test (killed at 6/11 versions; zero failed rows; clean `ResumedSqlx` resume) and **live SHA-384 checksum verification (11/11 MATCH)** plus **all 15 Phase 8 FK/CHECK/UNIQUE invariants verified live**. Tests: fmt/check exit 0; hermetic 67/0/21; live-PG ignored suite **21/21 passed** → round total **88 passed / 0 failed**. Full record: `docs/RUST_PORT_M2_REPORT.md` §12. UD-06's factual question remains open (collection was prohibited this round, not performed).
