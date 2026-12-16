# Post-M5 Technical Assessment — Planning Input for a Proposed M6-OPS

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline inspected | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` (live HTTPS remote previously verified at this HEAD) |
| Document type | Read-only technical assessment; **planning input only — not authorization** |
| Milestone proposed | M6-OPS — Rust Production Readiness and Controlled Cutover Preparation (**PROPOSED, awaiting owner approval**) |
| Companion documents | [NEXT_MILESTONE_PROPOSAL.md](NEXT_MILESTONE_PROPOSAL.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) · [NEXT_MILESTONE_DEPENDENCIES.md](NEXT_MILESTONE_DEPENDENCIES.md) · [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md) |

> **Authorization boundary.** This document records observed technical state and classifies capability areas. It authorizes no implementation, no migration, no environment access, and no roadmap status change. M6-OPS does not exist in [TASK_INDEX.md](TASK_INDEX.md) until the owner approves its creation. Recommendations here are not authorization.

## 1. Purpose and method

This assessment summarizes the verified post-M5 technical state as planning input for the proposed M6-OPS milestone. It is documentation only:

- No source, test, CI, Android, or migration files were changed.
- No builds, tests, or live services were executed for this document; all runtime evidence is cited from existing reviewed records.
- Static counts were taken by inspecting source at the recorded baseline HEAD; they are reproducible observations, not claims about behavior.

Evidence base: the M5-T08 final parent consolidation and its independent review, the current [PROJECT_STATUS.md](PROJECT_STATUS.md) and [NEXT_TASK.md](NEXT_TASK.md) snapshots, the [BLOCKED.md](BLOCKED.md) register, the persistent [TASK_INDEX.md](TASK_INDEX.md) registry, and direct read-only inspection of the API, worker, and configuration sources listed in §8.

## 2. Baseline summary (verified)

- M5 is complete at its task level: **17/17 tasks COMPLETED** per [TASK_INDEX.md](TASK_INDEX.md), with the final M5-T08 parent consolidation at `891748b3025d051cb154b2da64c67c4885cc099c` ([M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md), independent review **ACCEPT** in [M5_T08_CONSOLIDATION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_CONSOLIDATION_INDEPENDENT_REVIEW.md)).
- Exact-HEAD verification at `891748b`: fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **160 passed / 0 failed / 135 ignored**, final serial live matrix **118 passed / 0 failed** on loopback disposable PostgreSQL 18.7 with no `JWT_SECRET`, current-run cleanup verified to zero. Ignored tests are not passing.
- `891748b` contains only the reviewed test-only VAL-03 correction (`rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs`, 21 added / 2 deleted) plus its independent review.
- The owner accepted M5 for exit at its 2026-12-14 **current scope**; broader M5 exit/owner acceptance remains a separate open decision ([NEXT_TASK.md](NEXT_TASK.md), [BLOCKED.md](BLOCKED.md)).
- Working tree at inspection: clean except the unrelated untracked Android schema file `app/schemas/com.example.core.database.PizzoraDatabase/4.json`, which is preserved and out of scope.

## 3. Capability classification

Legend — exactly five classifications are used:

| Classification | Meaning |
|---|---|
| **Implemented and verified** | Implemented and backed by executed, independently reviewed evidence at the recorded HEAD. |
| **Implemented with limitations** | Implemented, but with recorded gaps, unverified policy aspects, or open limitations. |
| **Not implemented** | No implementation exists. |
| **Not verified** | May exist in part, but no executed evidence covers the claim. |
| **Blocked by owner decision** | Progress requires an explicit owner decision that has not been granted. |

### 3.1 Classification table

| # | Capability area | Classification | Basis |
|---|---|---|---|
| 1 | Commerce lifecycle: catalog, cart, quote, checkout, orders, payments core | Implemented and verified | M5-T01–T08, UD-10 (`127ca1b`), UD-11 (`47633642`), bounded CPN-05/SLOT-04 (`57431b4`); hermetic 160/0/135 and serial live 118/0 at `891748b`. |
| 2 | API error envelope and route-level HTTP contracts (48 commerce routes) | Implemented and verified | T08.1/T08.2 matrices with executed evidence or explicit blocked limitations per route ([NEXT_TASK.md](NEXT_TASK.md) §State at this handoff). |
| 3 | Global OpenAPI/contract completeness | Implemented with limitations | Hand-built OpenAPI document exists; static count at HEAD: **82** `.route()` registrations and **103** `pub async fn` route-handler functions vs **79** path-like entries in `openapi.rs` — exact coverage delta NEEDS VERIFICATION. Legacy [M1-T03](tasks/M1-T03.md) is PLANNED; M5 route-specific completeness does not close it. |
| 4 | WebSocket behavior contract (`/ws/v1/events`, ticket auth, replay) | Not verified | Route and Redis pub/sub subscriber exist in source; no executed evidence or contract documentation for WS behavior was found in cited records. |
| 5 | Worker loops and Phase 1 expiry (sequencer, dispatcher, expiry sweep, reconciler) | Implemented and verified at Phase 1 scope | Workers live 4/0 and bounded expiry-release assertions; D-02 closed worker expiry at Phase 1 scope. |
| 6 | Worker supervisor contract: panic detection, restart/backoff, required-vs-optional loops, degraded readiness, drain | Implemented with limitations | `spawn_background_loops` returns `JoinHandle`s and `shutdown_and_drain` exists; per-loop healthy flag, cycle/error counters, and last-beat metrics exist; **no restart/backoff/fencing logic found** in static inspection; degraded-readiness semantics unverified. |
| 7 | Multi-worker contention and paging | Not verified | Explicitly out of Phase 1 scope (D-02); no executed evidence. |
| 8 | Order version / `order_status_history` / `audit_log` assertion depth | Not verified | Six known assertion-depth gaps recorded as open, not defects ([BLOCKED.md](BLOCKED.md) T07-EXPIRY-WORKER). |
| 9 | Security middleware: security headers, rate limiting, body-size limits, correlation IDs | Implemented with limitations | Present in `router.rs`/`middleware.rs`; HTTP contract evidence exists, but policy-level posture is unverified (see #10). |
| 10 | CORS and `/metrics` exposure policy | Implemented with limitations | `CorsLayer::allow_origin(Any)` observed in `router.rs` at HEAD; `/metrics` is a public route in the router; no documented exposure/access policy found. Hardening requires an owner policy decision. |
| 11 | Configuration fail-fast, secret zeroization, production secret rejection | Implemented with limitations | `AppConfig` fail-fast errors, `Zeroizing` secret handling, disallowed production JWT secret list, storage secret zeroization observed; full config inventory and SMTP fail-fast coverage NEEDS VERIFICATION. |
| 12 | API health and metrics endpoints (`/health/live`, `/health/ready`, `/metrics`) | Implemented and verified (existence and probes); **Implemented with limitations** (coverage) | Liveness plus postgres/redis/storage readiness probes and Prometheus rendering observed in source; no executed evidence for these specific endpoints in cited records; alerting absent. |
| 13 | Observability: alert thresholds, dashboards, worker depth indicators | Not implemented | No alert definitions, dashboards, outbox/dead-letter/refund-queue indicators, or heartbeat-staleness alerting found. |
| 14 | Deployment provenance: pinned image, locked builds, publish workflow | Implemented with limitations | `infra/Dockerfile.rust` pins `rust:1.88.0-bookworm` and cargo-chef `0.1.71`, enforces committed `Cargo.lock` with `--locked`; publish workflow supports validate/preview/release modes; no recorded end-to-end provenance package. |
| 15 | Isolated staging rehearsal | Not implemented | No rehearsal evidence exists. Requires owner staging authorization; no production access. |
| 16 | Migration lineage `0001`–`0012` on disposable environments | Implemented and verified | Disposable runs migrated fresh `pizzora_it_%` databases through 12 migrations; lineage and sole-migrator ownership accepted. |
| 17 | UD-06 shared-environment migration attestation | Blocked by owner decision | [M1-T07](tasks/M1-T07.md) BLOCKED; shared environments remain off limits ([BLOCKED.md](BLOCKED.md) UD-06). |
| 18 | Committed-COD cancellation coupon treatment | Blocked by owner decision | Open business-contract decision ([BLOCKED.md](BLOCKED.md) COMMITTED-COD-COUPON-TREATMENT); no behavior is claimed correct or changed. |
| 19 | Worker Expiry Phase 2 | Blocked by owner decision | D-02 explicitly not authorized; bounded CPN-05/SLOT-04 scope does not reopen it. |
| 20 | Broader M5 exit/owner acceptance | Blocked by owner decision | [BLOCKED.md](BLOCKED.md) BROADER-M5-EXIT-ACCEPTANCE; parent completion does not broaden acceptance. |
| 21 | Production cutover readiness package and gate | Not implemented; execution **blocked by owner decision** | No go/no-go package exists; production execution is out of scope for any proposed M6-OPS task. |
| 22 | M1-T08 owner-decision umbrella | Blocked by owner decision | [M1-T08](tasks/M1-T08.md) BLOCKED; umbrella closes only via explicit decision records. |

## 4. Remaining roadmap items and how the proposal treats them

| Remaining item | Current state | Treatment in proposed M6-OPS |
|---|---|---|
| [M1-T03](tasks/M1-T03.md) — global OpenAPI/error/status expansion | PLANNED | Absorbed as proposed [M6-OPS-T01](NEXT_MILESTONE_TASK_BREAKDOWN.md); closure of M1-T03 itself remains an owner-accepted status change. |
| [M1-T07](tasks/M1-T07.md) — UD-06 shared-environment attestation | BLOCKED | Evidence-package support proposed as M6-OPS-T07 (**BLOCKED**); no shared-environment access by agents. |
| [M1-T08](tasks/M1-T08.md) — owner-decision umbrella | BLOCKED | Decision topics enumerated in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md); closure stays owner-owned. |
| Committed-COD contract | Open business decision | Listed as owner decision M6-OD-10; explicitly excluded from all proposed task scope. |
| Worker Expiry Phase 2 | Not authorized (D-02) | Explicitly excluded; requires its own future authorization. |
| Order version / status-history / audit assertion depth | Six open gaps | M6-OPS-T06 may close only owner-authorized residual gaps; nothing reopened by default. |
| Multi-worker contention / paging | Not verified, not authorized | Optional lease fencing in M6-OPS-T02 is separately owner-gated and would require a new additive migration; contention/paging verification only if the owner scopes it into T06. |

## 5. Architecture impact (observations only — no change approved)

| Area | Observed state | Where proposed tasks would touch it (owner approval required) |
|---|---|---|
| `pizzora-api` | 82 route registrations, 103 route handlers, hand-built OpenAPI, health/metrics endpoints, middleware stack. | M6-OPS-T01 (OpenAPI only), T03 (CORS/`/metrics` policy), T04 (metrics additions). |
| `pizzora-workers` | Four loops spawned as `JoinHandle`s with `shutdown_and_drain`; `/health/worker` and `/metrics`; per-loop counters. | M6-OPS-T02 (supervisor contract), T04 (worker indicators). |
| `pizzora-config` | Fail-fast parsing, zeroization, production secret rejection, storage/outbox crypto config. | M6-OPS-T03 (inventory, fail-fast coverage, redaction tests). |
| `pizzora-db` | SQLx repositories, PostgreSQL authority, migrations `0001`–`0012`, locked-handoff and readiness verification helpers used by both binaries. | No proposed task changes the database unless the owner separately authorizes lease fencing (see §6). |
| Docker / Railway / CI | Pinned Dockerfile with `--locked`; publish workflow (validate/preview/release); CI with unit/parity and live-service stages. | M6-OPS-T05 (provenance, rehearsal, exact-HEAD CI evidence); no workflow edits proposed in M6-OPS scope. |
| Observability | In-process metrics with Prometheus rendering on both services. | M6-OPS-T04 (indicators, thresholds, dashboards, correlation consistency). |

## 6. Database impact

- Current lineage: `0001`–`0012` verified on disposable environments; `0012_cart_version_column.sql` is the latest accepted additive migration.
- Existing migration files and checksums are **immutable**; no renumbering, reordering, renaming, or rewriting of accepted history.
- Any new migration — including one supporting optional lease fencing in M6-OPS-T02 — requires a **separate explicit owner authorization**, a migration-strategy decision, additive expand-and-contract design only, and its own review/verification lifecycle.
- No proposed M6-OPS task performs shared-environment or production database work. All live verification remains loopback-only, disposable, serial, and exclusively slot-granted.

## 7. API and security compatibility boundaries

- No API behavior change is proposed by M6-OPS-T01; it is documentation of existing behavior, with no compatibility layer and no new endpoints.
- Any CORS, `/metrics`, rate-limit, header, or bootstrap behavior change (M6-OPS-T03) is a security-policy and API-compatibility decision requiring owner approval and client-impact analysis.
- Authentication, authorization, principal/ownership derivation, validation, generic error boundaries, redaction, transaction atomicity, idempotency, and locking invariants must be preserved by every proposed task.
- OpenAPI expansion must not leak secrets, internal addresses, or tokens; it documents schemes and public-vs-authenticated routes only.

## 8. Primary sources inspected (read-only)

- `rust/crates/pizzora-api/src/router.rs`, `openapi.rs`, `health.rs`, `metrics.rs`, `middleware.rs`, `routes/ops.rs`, `main.rs`
- `rust/crates/pizzora-workers/src/runtime.rs`, `metrics.rs`, `http.rs`, `main.rs`
- `rust/crates/pizzora-config/src/lib.rs`, `storage.rs`
- `rust/crates/pizzora-db/migrations/` (file listing only)
- `infra/Dockerfile.rust`, `.github/workflows/security-and-ci.yml`, `.github/workflows/publish-rust-backend.yml`
- [TASK_INDEX.md](TASK_INDEX.md), [PROJECT_STATUS.md](PROJECT_STATUS.md), [NEXT_TASK.md](NEXT_TASK.md), [BLOCKED.md](BLOCKED.md), [M1-T03](tasks/M1-T03.md), [M1-T07](tasks/M1-T07.md), [M1-T08](tasks/M1-T08.md), [M5-T08](tasks/M5-T08.md), [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md), [M5_T08_CONSOLIDATION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_CONSOLIDATION_INDEPENDENT_REVIEW.md), [../RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md)

## 9. Limitations and UNKNOWN items

- Exact OpenAPI coverage delta (82 routes vs 79 path-like strings, plus per-method completeness): **NEEDS VERIFICATION** at M6-OPS-T01 start.
- Whether any alerting, dashboard, or external monitoring exists outside this repository: **UNKNOWN**; nothing found in cited records.
- Railway-specific environment behavior: **UNKNOWN**; no staging evidence exists in cited records.
- SMTP fail-fast coverage and full redaction surface: **NEEDS VERIFICATION** at M6-OPS-T03 start.
- Static counts in §3 were taken at HEAD `ada8dd3` and must be re-verified at any task start; they are not frozen facts.
- This assessment runs no tests; all execution evidence is historical from reviewed records and is cited, not restated as newly performed.
