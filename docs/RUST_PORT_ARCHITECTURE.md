# PIZZORA — Rust Port Target Architecture (Authoritative, M1-Reconciled)

| Field | Value |
|---|---|
| Document state | **M1 reconciliation output — single authoritative target architecture** |
| Date | 2026-12-02 |
| Baseline of record | `docs/RUST_PORT_BASELINE.md` (M0 audit at HEAD `9e440ec02dc206a03d21154c471b345547cc6f3a`, branch `ui-ux-changes`) |
| Accepted-contract inputs | `docs/PHASE8_BACKEND_CONTRACT.md` (tracked), `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` (tracked), `docs/PHASE9_SCOPE_DECISION.md` / `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` (tracked, plan-level), `docs/design/custom-pizza-builder-ui-ux-plan.md` (tracked, UI/UX) |
| Superseded proposals | Nightly `0004_custom_pizza_builder.sql` lineage; `V12–V19` reissue; `0020`–`0027` redesign (all **not adopted**; owner-amendable only) |
| Superseding rule | Existing implemented behavior and accepted contracts (priority order in §1) always outrank newer Rust port proposals. |
| M1 report | `docs/RUST_PORT_M1_REPORT.md` (conflict register, decisions, M2 readiness) |
| Production authorization | **None.** This document authorizes no migration execution, deployment, auth replacement, payment change, or API breaking change. |

> This document defines **one** coherent Rust target architecture that integrates with the existing PIZZORA application. It does not create a parallel system, a second auth authority, a second database lineage, or a competing API surface. Where the Rust port currently diverges from an accepted contract, the accepted contract wins and the divergence is recorded as a required implementation change — never silently.

---

## 1. Authority, precedence and reconciliation rules

Decisions in this repository are ranked exactly as mandated for M1:

1. **Existing implemented and verified project behavior** (e.g., Ktor API behavior, Android integration, Room v3, deployed contracts).
2. **Previously accepted architecture decisions and plans** (Phase 4–8 signed contracts and resolutions; the tracked `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` is the binding Phase 8 record).
3. **Existing API, database, Android, payment, authentication, and deployment contracts.**
4. **New Rust port architecture and proposals** (including anything proposed by the M0/M1 port documents).

Rules applied in M1 and binding on later phases:

- The Rust port must **integrate**, not compete: one API surface, one auth authority, one migration lineage, one worker family active per environment at any moment.
- Newer documentation is never automatically authoritative.
- Ambiguity is escalated to the owner, never invented away.
- No documented proposal may rename, reorder, renumber, or re-execute the accepted migration sequence without an explicit, written owner amendment (see §6.4).

---

## 2. System boundaries

```
┌──────────────────────────────┐
│ Android app (Kotlin/Compose) │  preserved scope; owns UI/UX, local Room cache,
│  Room v3 · UniFFI (optional) │  Keystore token storage; navigation is NOT an auth authority
└───────┬───────────┬──────────┘
        │ HTTPS/WS  │ native bridge (optional, provenance-gated)
        ▼           ▼
┌──────────────────────────┐   ┌─────────────────────────────┐
│ API process (one of)     │   │ pizzora-core (shared domain) │
│  · Ktor (current prod)   │   │ integer money, pricing,      │
│  · Axum/Rust (target)    │◄──┤ state machines, signatures   │
│  never both on one DB    │   └─────────────────────────────┘
└───────┬──────────────────┘
        │ SQLx / JDBC
        ▼
┌──────────────────────────┐     ┌──────────────────────────────┐
│ PostgreSQL (single owner)│◄────│ Worker process (one of)      │
│ schema: SQLx 0001–0011   │     │  · Ktor WorkerMain (current) │
│ advisory lock 884210001  │     │  · pizzora-workers (target)  │
└──────────────────────────┘     │ never both on one DB         │
        ▲                        └───────────────┬──────────────┘
        │ Redis (cache/rate/Pub/Sub; optional)   │ Razorpay API (sandbox→live, gated)
        └────────────────────────────────────────┘
```

Boundary rules:

- **B-1** Exactly one API implementation serves a database at any time (Ktor *or* Axum). Both may exist in the repository; never co-own traffic.
- **B-2** Exactly one worker family consumes a database's outbox/queues at any time (Ktor `WorkerMain` *or* `pizzora-workers`). Mixed consumption is prohibited (§9.3).
- **B-3** PostgreSQL is the sole durable authority: orders, payments, outbox, replay sequences, audit. Redis is ephemeral (cache, rate limits, Pub/Sub fan-out); its loss must never lose durable state.
- **B-4** The Android app owns UI/UX and local cache only. Server repricing and server-side authorization are always authoritative (`PUT /api/v1/cart`, `/api/v1/pricing/quote` semantics preserved per `docs/design/custom-pizza-builder-ui-ux-plan.md:358-378`).
- **B-5** The unified `runnerctl` project is a separate application. **Verified:** zero `runnerctl` references exist in this repository (`grep -RIl 'runnerctl'` excluding VCS = none). Its architecture must not be imported here.

---

## 3. Existing application responsibilities (preserved)

| Area | Established behavior that MUST be preserved | Evidence |
|---|---|---|
| API surface | 103 HTTP method handlers + 1 WS upgrade (`/api/v1/**`, `/ws/v1/events`) with nested error envelope `{error:{code,message,details},correlation_id,timestamp}` | M0 baseline §7 (103-row matrix); Ktor `Application.kt:306-330`, 22 `*Routes.kt` files |
| Order/payment lifecycle | Order state machine, COD settlement, cancellation with inventory/coupon/slot restore, refund/requeue, Razorpay receipts, idempotency keys, reconciliation | Ktor `OrderService.kt`, `PaymentService.kt`; accepted Phase 8 contract |
| Reorder contract | `POST /api/v1/orders/{id}/reorder`, flag-gated, camelCase response, **name-matching fallback for historical orders with warnings; never silently substituted; no cart mutation** | `docs/PHASE8_BACKEND_CONTRACT.md:99`; `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.3; Ktor `OrderService.kt:848-960` |
| Feature flags | `PIZZORA_FEATURE_{CHEESE,SAUCE,STANDARD_TOPPINGS,HALF_AND_HALF,REORDER}`, default enabled, `false`/`0` disables | `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.4; Ktor `Phase8FeatureFlags.kt:17-21`; Rust `services/catalog.rs:52-70` |
| Inventory adjust | `AdjustInventoryRequest.reason` **defaults to `MANUAL_ADJUST`** on the wire | `shared/contracts/.../InventoryDto.kt:42` |
| Payment capture audit | Amount-mismatch capture attempts record a `PAYMENT_AMOUNT_MISMATCH` audit row **before** rejection | Ktor `PaymentService.kt:479-485` |
| Email transport | Verification/resend/reset email sent synchronously via injected `EmailDeliveryProvider` inside the auth request | Ktor `core/email/EmailDeliveryProvider.kt:15-79`, `AuthService.kt:97,178,502` |
| Auth | Custom HS256 JWT (`iss`,`sub`,`sid`,`role`,`jti`,`iat`,`exp`) + Argon2id; refresh rotation & reuse revocation; WS one-time tickets; 3-role RBAC | Ktor `JwtTokenProvider.kt`/`AuthService.kt`; Rust `pizzora-auth` |
| Android | Room **v3** committed schema; Keystore-encrypted tokens; single-flight refresh; 77 API paths | `PizzoraDatabase.kt:18`; `TokenManager.kt`; `PizzoraApiClient.kt` |
| UI/UX plan | `docs/design/custom-pizza-builder-ui-ux-plan.md` is design-only and depends on existing contracts (`PUT /api/v1/cart`, `/api/v1/pricing/quote` authoritative; no fabricated pricing) | `:4,358-378` |
| Deployment | Live Railway production project `bubbly-peace` remains untouched by port work | `.railway/railway.ts:1-17` (`partial = "pizzabi"`) |

## 4. Rust backend responsibilities (one target architecture, eight crates)

The existing eight-crate workspace is retained — no crate proliferation, no duplicate services, no competing sources of truth.

| Crate | Owns (target state) | Must NOT own |
|---|---|---|
| `pizzora-core` | Deterministic domain: integer-paise money, extended-modifier pricing (accepted U8-01…U8-06 rules), coupon math, cart validation, order/payment/KDS state machines, causal replay, storage keys. Shared with Android via UniFFI. | I/O, HTTP, DB, env config. |
| `pizzora-uniffi` | FFI surface per the **accepted UniFFI contract** (`PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §7): modifier refs, extended line input, half-and-half breakdown, standard-topping pricing, availability checks, reorder validation. Fixes required before Android consumption: ID-keyed (not price-keyed) half-and-half validation; human-readable issue codes (no `format!("{:?}")`). | Any network/DB access; silent behavior differences vs `pizzora-core`. |
| `pizzora-config` | Fail-fast env parsing for all crates; secret redaction/zeroization. Single source of runtime configuration. | Business logic. |
| `pizzora-db` | Sole SQLx data layer + **the only migrator** (advisory lock `884210001`, accepted lineage `0001`–`0011`, 51-table/25-index invariants, Flyway V1–V3 adoption profile). Repositories for users/orders/coupons/inventory/outbox/notifications/WS tickets. | HTTP concerns; a second migration mechanism. |
| `pizzora-auth` | Identity, sessions, refresh rotation/reuse revocation, RBAC, WS tickets, **email delivery (compatibility mode: synchronous; queued mode only after owner approval, §7.4)**. | A second identity authority; Better Auth substitution without UD-09 approval. |
| `pizzora-payments` | Razorpay receipts, retry/idempotency, capture (with **audit-parity fix**, §8.3), client verify, webhooks, refunds, reconciliation, outbox dispatch. | Order business rules outside payment scope. |
| `pizzora-workers` | The four loops: sequencer, dispatcher (payment/email/broadcast lanes), expiry sweep, reconciler; health/metrics endpoint; graceful drain. Single consumer per DB (B-2). | Serving the public API. |
| `pizzora-api` | Axum HTTP+WS server mirroring the 103-handler Ktor surface, Tower middleware, OpenAPI, DTOs (wire-compatible), health/ready, metrics. Entry modes `--migrate-only` / `--preflight-only` / `--bootstrap-owner` remain. | Worker loops (deliberately zero coupling). |

---

## 5. API and compatibility contracts

### 5.1 Surface parity

- Target: Rust `pizzora-api` serves the **same 103 method handlers + WS upgrade** with identical normalized paths (verified at M0; baseline §7).
- No route may be added, removed, or re-purposed without a contract amendment. The nightly-lineage builder routes (`POST /api/v1/pizza-builder/quote`, `GET/PATCH /api/v1/owner/size-rules`, cheeses/sauces admin) are **out of scope** for this lineage unless the owner adopts that lineage.

### 5.2 Wire-name policy

- Compatibility rule: **preserve existing externally observable JSON names.** Reorder responses are **camelCase** per accepted contract §6.3 (`orderId`, `canReorder`, `halfAndHalfConfigId`, …). Enum values are `SCREAMING_SNAKE_CASE`. This resolves the former UD-12 ambiguity **by prior accepted decision** (register C-13); the owner may still override explicitly.

### 5.3 Error envelope

- Both stacks must keep the nested envelope `{error:{code,message,details},correlation_id,timestamp}` with `429 RATE_LIMITED`, `401/403` semantics, and `502 GATEWAY_ERROR` for payment-gateway failures (Rust `error.rs:202-232`).
- OpenAPI expansion remains an M1-T03 deliverable (**not yet done** — still `NOT_STARTED`); route-level code families are recorded in baseline §7.

### 5.4 The seven confirmed divergences — disposition (preserve-behavior-first)

| # | Divergence | Accepted behavior (preserved) | Required Rust change (recorded, NOT authorized in M1) |
|---|---|---|---|
| 1–3 | Email transport on `register` / `resend-verification` / `forgot-password` | Synchronous `EmailDeliveryProvider` send within the request; failure surfaces as request failure | Compatibility mode: Rust must keep identical response codes/timing semantics, or owner approves queued email (§7.4) as an intentional change |
| 4 | `POST /api/v1/owner/inventory/adjust` | Omitted `reason` ⇒ `MANUAL_ADJUST` | Rust must default omitted `reason` to `MANUAL_ADJUST` instead of rejecting |
| 5 | `POST /api/v1/orders/{id}/reorder` fallback | Name-matching fallback (variant by `(productId,size)`, crust by name, toppings by name) with `warnings[]`; never silently substituted; no cart mutation; malformed IDs must not become nil-UUID "unavailable" | Rust `pizzora-db/src/orders.rs:316-318` must implement the accepted fallback contract |
| 6–7 | Razorpay capture amount-mismatch (webhook + client verify) | `PAYMENT_AMOUNT_MISMATCH` audit row written before rejection | Rust `capture.rs:115-128` must write the same audit row |

These seven rows keep `CONTRACT_MISMATCH` status until the Rust changes land **and** are verified; they are implementation requirements, not new designs.

---

## 6. Database ownership and migration strategy

### 6.1 Single authority

- `pizzora-db/src/migrator.rs` is the **only** migration mechanism. Flyway `V1`–`V3` remain byte-identical and immutable (SHA-256-verified at M0).
- Exactly one migration invocation per deploy: pre-deploy `--migrate-only`; runtime `RUN_MIGRATIONS_ON_STARTUP=false` with read-only verify (runbook `infra/RUNBOOK.md:1-8`).

### 6.2 Accepted lineage (resolved at repository-evidence level)

- **Authoritative lineage: SQLx `0001`–`0011` as present on `ui-ux-changes`** — pinned by the accepted, tracked Phase 8 record `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §4.1–§4.2 (`EXPECTED_TABLES = 51`; exact file list `0004_product_toppings` → `0011_modifier_indexes`) and enforced by `migrator.rs:918-926` (51 tables, 13+12 indexes).
- **M2 update (2026-12-02): the owner has explicitly confirmed lineage `0001`–`0011` (UD-05 closed at owner level).** The static integrity audit passed in full (versions, additive strategy, 51-table set equality, exact index reconciliation 13+12, FK resolution, no NOT-NULL-without-DEFAULT hazard, stable checksums, Flyway byte-identity).
- **M2 verification executed (owner-authorized disposable local Docker PostgreSQL 18.6):** fresh bootstrap, Flyway adoption (synthetic fixture), rollback/reapply, and concurrency/failure profiles all **PASS**; all 11 SQLx SHA-384 checksums verified live; the **exact Phase 8 constraint inventory** (19 constraints derived from `0004`–`0008`) is now implemented in `migrator.rs` (`EXPECTED_PHASE8_CONSTRAINTS`, enforced on every handoff path + preflight) and verified live including a tamper negative test; all 21 previously-ignored PostgreSQL integration suites pass when run CI-style (serial, fresh disposable DB). Hermetic suite 67/0/21. UD-06 shared-environment history remains **deliberately uncollected by owner instruction** (test-only scope; roadmap B-04) — local verification does not authorize any future staging/production migration. See `docs/RUST_PORT_M2_REPORT.md` §12.
- **Competing, NOT adopted:** the nightly-branch `0004_custom_pizza_builder.sql` (version-4 collision; different schema family), the untracked `V12–V19` reissue, and the untracked `0020`–`0027` redesign. Adopting any of them **renames or renumbers the accepted sequence** and therefore requires an explicit written owner amendment of the accepted contract (UD-05). Until then they must not be merged, created, or executed.
- Register entries: C-01, C-02 (see `docs/RUST_PORT_M1_REPORT.md`).
- **Competing, NOT adopted:** the nightly-branch `0004_custom_pizza_builder.sql` (version-4 collision; different schema family), the untracked `V12–V19` reissue, and the untracked `0020`–`0027` redesign. Adopting any of them **renames or renumbers the accepted sequence** and therefore requires an explicit written owner amendment of the accepted contract (UD-05). Until then they must not be merged, created, or executed.
- Register entries: C-01, C-02 (see `docs/RUST_PORT_M1_REPORT.md`).

### 6.3 Verification profiles (unchanged requirements)

Both profiles must hold, per accepted §4.5: (1) fresh bootstrap → 51 tables + invariants; (2) Flyway V1–V3 adoption → same invariants; plus `--preflight-only`/`--migrate-only` on both, and rollback/reapply of V4+ objects. These remain **unproven without an authorized isolated PostgreSQL** (M2 work).

### 6.4 Hard rules for M2+

1. No rename/delete/reorder/renumber of `0001`–`0011`.
2. No execution against any shared environment before UD-06 owner/DBA attestation of applied history.
3. Fresh staging databases are Rust-owned from bootstrap; historical application rows are **never** migrated into them without separate authorization.
4. Any lineage change = explicit owner amendment recorded against the accepted contract, not a quiet file swap.

---

## 7. Authentication and authorization boundaries

### 7.1 Current authority (preserved)

- Custom HS256 JWT + Argon2id identity (Ktor and Rust both implement the same claim family and token semantics; Android matches). This is the **only** authority until the owner decides otherwise.

### 7.2 Better Auth = decision-gated option, not an automatic replacement

- D9-11/P9-AR-11 keep Better Auth *path-neutral and blocking*; UD-09 is `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`. M1 therefore records: **the custom authority remains the authority; Better Auth (Path A) or an approved amendment (Path B) happens only after explicit owner decision.** No silent relabeling, no parallel authority (register C-03). Roadmap task M4-T01 is updated to decision-gated wording.

### 7.3 Authorization model

- Roles `CUSTOMER`/`KITCHEN_STAFF`/`OWNER` with DB-backed permission checks per route (e.g., `orders:read_own`, `owner:catalog_manage`), WS one-time tickets, IP-trust/rate-limit review remains a security TODO before any exposure.

### 7.4 Email delivery modes

- **Compatibility mode (default):** synchronous send, matching Ktor's externally observable behavior.
- **Queued mode (intentional future change):** sealed-outbox + `pizzora-workers` email lane, **only after** the owner approves at-least-once semantics, retention, and DLQ disposition (OD-15). Mixed-worker consumption stays prohibited regardless of mode.

---

## 8. Payment lifecycle and idempotency (preserved)

- Receipts, gateway order/payment IDs, event IDs, refund idempotency keys, retry fingerprints, and conflict checks keep their existing semantics (accepted contract; Rust `retry_and_verify.rs`, `receipts.rs`).
- Capture/commit side effects (inventory/coupon/slot, order placement, outbox events) are preserved.
- **Required parity fix (recorded):** write the `PAYMENT_AMOUNT_MISMATCH` audit row before rejecting, on both the webhook and client-verify paths (register C-06).
- Gateway-order crash recovery, durable Android intent keys, and sandbox lifecycle evidence remain M6 gates (UD/OD decisions; no live money in any phase before M11 sandbox approval).

## 9. Worker responsibilities and coexistence

### 9.1 Responsibility set (all transferred eventually, one family at a time)

Event sequencing (advisory `748291041`), outbox dispatch (payment/refund/email/broadcast lanes), expiry sweeps, Razorpay reconciliation, retention/cleanup (owner-approved policy), health/metrics reporting, retry/backoff/dead-letter handling.

### 9.2 Lifecycle requirements for the target worker

- Per-loop panic-restart supervision (currently missing: `runtime.rs:134-180` spawns with no supervisor).
- Graceful drain that **joins** loops within `SHUTDOWN_TIMEOUT_SECS` and fails loudly on timeout.
- Health semantics agreed with ops before exposure (`/health/worker` includes PostgreSQL + loop states).

### 9.3 Coexistence rules (binding)

- **Never** connect a Ktor worker to a database whose outbox contains Rust-written commands, and vice versa. Ktor's filter set contains only `PAYMENT_GATEWAY_ORDER_REQUESTED` and `REFUND_REQUESTED` (`RealtimeEventMapper.kt:21-24`); a Rust `EMAIL_DELIVERY_REQUESTED` row would be claimed, broadcast, and marked dispatched **without SMTP** (register C-07/C-08).
- Rollback to Ktor after Rust has written email rows requires an owner-approved compatibility/quarantine procedure **and** a worker-inclusive rollback topology (Railway Ktor rollback currently restores the API only — register C-11/Rollback §13).
- Exactly one migration invocation; exactly one worker family; exactly one API family per environment.

---

## 10. Android and UniFFI integration

- **Room:** committed source **v3** is the schema of record. The untracked `app/schemas/…/4.json` (v4) is working-tree evidence requiring UD-07 (version policy, `MIGRATION_3_4` design, export/commit policy). No schema change is authorized in M1 (register C-09).
- **UniFFI:** the six Phase 8 exports exist and are required by the accepted UniFFI contract; they must be **fixed first** (ID-keyed half-and-half validation, readable issue codes), regenerated with provenance, and consumed by `UniffiRustDomainBridge` before Android may claim native behavior. Until then Android keeps the Kotlin fallback (`KotlinContractsDomainBridge`) — preserved, not a defect of the app (register C-10).
- **Durable intent keys:** retry/refund idempotency keys must become durable across process death (M6/M9 design; owner policy).
- **Transport/base URL:** `TransportSecurityPolicy` + network security config stay as-is; release endpoint policy is a release-management decision.

---

## 11. Deployment topology and environments

| Environment | Rule |
|---|---|
| **Production (Railway `bubbly-peace`)** | Untouched by port work. No apply, no deploy, no secret access, no migration. The existing `pizzabi`/`pizzabi-worker` IaC remains *desired-state documentation only* until M10–M12 gates pass (register C-11). |
| **Staging (isolated)** | Rust-first verification ground: fresh Rust-owned PostgreSQL + Redis (+ Mailpit), separate secrets, `--migrate-only` pre-deploy, sandbox Razorpay keys. Authorization required before provisioning (M2/M10). |
| **Local** | Compose files exist for developers; only disposable local databases have applied UI-lineage history (per UD-06 audit). |

- Image provenance: locked builds (`Dockerfile.rust`), digest pinning and a worker-inclusive rollback topology are M10 exit criteria.
- CI: nightly full-tier (`security-and-ci.yml` cron `17 2 * * *`) is the evidence tier; feature-branch green runs are never full-tier evidence.

---

## 12. Observability and operational requirements

- `/metrics` must never be publicly exposed on Railway (Compose edge blocks exist; Railway edge block is an M10 task). CORS `Any` must be constrained before public exposure.
- Structured logs with correlation IDs; secrets redacted (`pizzora-config` fail-fast verified by test).
- Health: API `live`/`ready`; worker health includes PostgreSQL + loop states; alert thresholds to be agreed in M7/M10.
- Backup/restore: existing scripts retained; a V4+-capable restore drill is an M12 prerequisite (current scripts verify only coarse V1–V3 state).

---

## 13. Migration and rollback boundaries

1. **Schema:** single migrator; advisory lock `884210001`; accepted lineage `0001`–`0011`; no live execution without authorization (§6).
2. **API rollback:** Ktor remains frozen parity; rollback must include the Ktor worker; email-row compatibility plan required before any rollback drill.
3. **Worker rollback:** only to the matching backend generation; quarantine procedure for cross-generation outbox rows.
4. **Data:** identity/payment/outbox rows are protected; fresh-staging bootstrap never imports them without explicit approval (UD-13).
5. **Cutover/retirement:** M12-only, separate written approvals; staging success never authorizes production.

---

## 14. Explicit unresolved decisions and M2 entry

Unresolved owner decisions (UD-01…UD-13) and blockers (B-01…B-14) remain exactly as recorded in baseline §18/§20, with two M1 refinements:

- **UD-05:** repository evidence now identifies the accepted lineage (`0001`–`0011`, per `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §4.2). Owner action is **confirmation or explicit amendment** — not an open-ended choice between proposals. Any proposal other than the accepted lineage requires a written contract amendment.
- **UD-12:** resolved **by prior accepted contract** (camelCase wire names + name-matching fallback + warnings, §6.3 of the accepted record). Owner may override; silence = accepted contract stands.

**M2 entry criteria (all required):**

1. Owner confirms the accepted migration lineage (UD-05) in writing (or amends it explicitly).
2. UD-06 applied-history attestation supplied for every non-local environment (or explicit "no shared history" statement).
3. An authorized, isolated PostgreSQL 18.6 instance is provided for migration verification (never staging/production credentials).
4. The seven API divergences have an owner-confirmed disposition plan (fix order + verification method) — planning only, no code in M2 entry.
5. No unresolved P0 regression from M0 evidence review.

> **M2 remains BLOCKED until 1–3 are satisfied.** M1 does not authorize any implementation.

<!-- APPEND -->

---

## 15. M3 addendum (2026-12-02) — core business rules implemented and parity-verified

| Field | Value |
|---|---|
| Branch | `rust-m3-core` (from `ui-ux-changes` @ `9e440ec…`) |
| Report | `docs/RUST_PORT_M3_REPORT.md` |
| Verdict | COMPLETE — ready for owner review; UD-01/02/04 untouched; accepted UI-lineage behavior preserved and test-pinned |

M3 implemented the accepted-architecture §4 responsibilities of `pizzora-core` (deterministic
domain: integer-paise money, extended-modifier pricing per U8-01…U8-06, coupon math, cart
validation, order/payment state machines) and closed the §10 UniFFI preconditions:

- **Canonical-rule fixes (behavior of record = Kotlin backend):** availability-gated modifier
  pricing, linear fallback for unavailable half-and-half, canonical hard-validation order and
  codes for half-and-half (config requirement, `TOPPING_UNAVAILABLE` for half toppings),
  product-scoped soft-path `*_UNAVAILABLE` codes, full-product standard-topping views with
  `is_removed = is_default && !selected`, and parse normalization (dedupe + sort of every
  modifier ID array) making configuration identity order-insensitive — matching
  `CartService.parse`/`mergeDuplicateConfigurations`.
- **UniFFI contract §7 fixes:** SCREAMING_SNAKE_CASE issue codes (`CartValidationIssueCode::as_str`),
  contract size codes, and ID-keyed (never price-keyed) half-and-half validation via new
  `half_and_half_left/right_topping_ids` fields on `FfiPricedLineInputExtended`; Kotlin binding
  regeneration proven.
- **Parity corpus:** `tools/golden-vectors/pizzora_m3_core_parity.json` executed by both stacks
  through their production engines (Rust `m3_core_parity_tests.rs`; Kotlin
  `M3CartParityVectorTest` on embedded PostgreSQL; `M3IssueCodeSerialNameParityTest` hermetic).
  The canonical 33-vector fixture is unchanged and re-verified. Raw evidence:
  `qa-artifacts/phase8/parity/m3_kotlin_rust_parity_evidence.txt`.
- **Suite state:** Rust hermetic 84/0/21 (was 67/0/21), clippy clean, fmt clean; Kotlin shared
  contracts 41/0; backend M3 + 33-vector parity 4/0.
- **Recorded for M5 (B-20, unchanged in M3):** Rust API `ensure_half_and_half_config_matches`
  exact-config rule (no Kotlin counterpart) and the `is_active = TRUE` loader filter that
  alters hard-write rejection codes. Both are `pizzora-api` (M5) surface decisions.

`pizzora-core` continues to own no I/O, HTTP, DB, or env access; the crate map in §4 is unchanged.

---

## 16. Owner Decision Closure & Rust-Only Correction Addendum (2026-12-08)

| Field | Value |
|---|---|
| Correction scope | Rust-Only Backend Boundary, TypeScript Cleanup Audit, & Custom Authentication (`UD-09` Resolution) |
| Audit record | `docs/RUST_PORT_AUTH_AND_CLEANUP_AUDIT.md` |
| Decisions finalized | `UD-09` (`M1-05`) **RESOLVED — Path B (Custom Rust Auth)**; Better Auth **NOT USED**; Rust-only backend boundary (**zero** TypeScript backend services) |

The owner has explicitly resolved `UD-09` (reconciling §7.2 and §14 above):

1. **Rust-only backend boundary:** All backend HTTP/WS routes, middleware, auth, payments, DB repositories, and background workers live exclusively in the existing 8 Rust crates (`rust/crates/*`, with Ktor `backend/` retained read-only until M12 cutover approval). TypeScript/Node.js backend code is prohibited. Only pre-existing Railway IaC files (`/.railway/*.ts` and `/.railway/package.json`) exist on disk as `.ts` files and are retained as `PRE_EXISTING_INFRASTRUCTURE`.
2. **Custom Rust authentication (`pizzora-auth`) is the sole target identity authority:** Better Auth (`D9-11`) is formally **rejected / not used**. `pizzora-auth` (HS256 JWT `iss = "pizzora-api"`, Argon2id PHC hashing, 32-byte SHA-256 opaque refresh tokens with single-use rotation and reuse family revocation, 30s single-use WS tickets, 3-role DB RBAC, AES-256-GCM outbox email sealing) preserves wire compatibility with Ktor and Android (`TokenManager.kt`, `SessionTransitionCoordinator.kt`, `AuthRepository.kt`, `PizzoraApiClient.kt`, `shared/contracts/AuthDto.kt`).
3. **Auth hardening items tracked for `M4` (`BL-14`, `BL-11`):** While Better Auth is closed, M4 verification must add explicit `aud` validation, per-account failed-login lockout/cooldown, user-initiated logout-all-devices (`POST /api/v1/auth/logout-all`), `audit_logs` instrumentation for auth events, trusted-proxy guards around `extract_client_ip` (`X-Forwarded-For`), immediate session revocation or DB role re-check on staff role updates, constant-time Argon2id handling on unknown emails, and removal of startup `BOOTSTRAP_OWNER_*` auto-execution.
4. **Formal ADR Synchronization (`ADR-0001` / `/PROGRESS.md`):** Owner decisions `AD-01` through `AD-07` are formally registered in [`/docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) and synchronized in [`/PROGRESS.md`](/PROGRESS.md) (`UD-09 / B-01` -> `RESOLVED`, `AD-02` Custom Rust Auth `APPROVED`, Better Auth `REJECTED`, Android Kotlin boundary `AD-04`, Ktor transition `AD-05`, DB integrity `AD-06`). Note that `§6.2` above cites an absent `docs/RUST_PORT_M2_REPORT.md` claiming `UD-05` closure and `EXPECTED_PHASE8_CONSTRAINTS` presence; per verified repository evidence (`BL-02`, `BL-03`), `UD-05` and `UD-06` remain `OWNER_DECISION_REQUIRED` in `/PROGRESS.md`, alongside `OD-ARCH-01`, `OD-15`, `UD-01`..`UD-04`, `UD-07`, `B-09`/`UD-10`/`UD-11`, and `B-17`/`UD-13`. Seven legacy client-side React/Vite rewrite `.ts`/`.tsx` files currently on disk (`/vite.config.ts` and `/src/*`) are audited individually under `BL-15` in `/PROGRESS.md` (zero TypeScript backend services; `/.railway/*.ts` retained).
