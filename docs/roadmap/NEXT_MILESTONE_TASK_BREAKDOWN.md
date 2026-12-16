# Proposed M6-OPS Task Breakdown (PROPOSED, awaiting owner approval)

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` |
| Status | **APPROVED WITH AMENDMENTS 2026-12-16** (owner decisions M6-OD-02/M6-OD-03). The eight tasks were approved as structure with the orchestrator retaining individual gates; **the authoritative task specifications are now [tasks/M6-OPS-T01.md](tasks/M6-OPS-T01.md)–[tasks/M6-OPS-T08.md](tasks/M6-OPS-T08.md)**. This document is preserved as the original proposal source; the classifications below are the proposal-time classifications and are superseded by the registered state (T01/T06 `READY` for authorized scopes; T02–T05 `PLANNED` gated; T07/T08 `BLOCKED`). |
| Classification rule (proposal-time) | Proposed tasks were `PLANNED` except owner/environment-gated tasks `BLOCKED`; **no proposed task was `READY`** at proposal time. The registered state after the 2026-12-16 approval is recorded in [TASK_INDEX.md](TASK_INDEX.md) and the task documents. |

> **Recommendations are not authorization.** Each task starts only after the owner records the decisions listed in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md). Task scope may be narrowed or declined by the owner without prejudice to the other tasks.

## 0. Dependency graph (summary)

```
M6-OPS approval (owner)
│
├── T01 (OpenAPI completion) ──────────────────┐
├── T06 (verification matrix) ─────────────────┤
├── T02 (supervisor contract) ─┐               │
├── T03 (security/config) ─────┼──► T05 (provenance + staging rehearsal)
└── T04 (observability) ───────┘               │
        ▲ (T04 may consume T02 health contract)│
T07 (UD-06 evidence; BLOCKED, owner/DBA) ──────┤
                                               ▼
                            T08 (cutover readiness gate; BLOCKED,
                            depends on T01–T07 + owner boundary)
```

- T01 and T06 can run in parallel immediately after milestone approval.
- T02, T03, T04 can run in parallel; T04 may start on API indicators and align worker indicators once the T02 health contract lands.
- T05 depends on T03 (config inventory/policy), T04 (indicators for smoke checks), T06 (verification matrix), and the migration-strategy input for T07, plus staging authorization.
- T07 is owner/DBA-gated and BLOCKED; T08 depends on T01–T07 (or explicitly accepted limitations) plus the owner cutover-boundary decision.

---

## M6-OPS-T01 — Global API contract and OpenAPI completion (closes M1-T03 scope)

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** |
| Complexity | **L** |
| Proposed dependencies | M6-OPS milestone approval; M1-T03 closure accepted by owner afterward |

**Problem.** The API exposes **82** `.route()` registrations and **103** `pub async fn` route-handler functions (static count at HEAD `ada8dd3`), while the hand-built OpenAPI document contains **79** path-like entries; the exact coverage delta is NEEDS VERIFICATION. Legacy [M1-T03](tasks/M1-T03.md) records that global OpenAPI error/status expansion beyond the accepted envelope was never completed, and M5 route-specific evidence does not close that global task. WebSocket behavior (`/ws/v1/events`, ticket issuance, replay) has no verified contract documentation.

**Value.** A complete machine-readable contract is a cutover-review artifact, lets clients integrate without reading source, and closes the oldest open roadmap item.

**Requirements.**
- Enumerate every registered route: health, openapi.json, metrics, auth, users/me, owner staff, config/public, delivery zones, slots, catalog, cart, coupons, pricing quote, checkout, orders, payments, webhooks, notifications, events replay, KDS, ops — with method, path, auth requirement, request/response schemas, and every error envelope with its status code.
- Document WebSocket behavior: connection, ticket authentication, message envelope, replay semantics (as an OpenAPI 3.1 descriptive extension or a supplementary contract document — the owner picks the form).
- No compatibility layer, no runtime behavior change, no new endpoints: documentation of existing behavior only.
- Automated parity check between the router and the contract document.

**Implementation scope.** `rust/crates/pizzora-api/src/openapi.rs` (plus a generator-based approach only after a documented owner decision); a new hermetic contract test under `rust/crates/pizzora-api/tests/`. No route, handler, middleware, or DTO changes.

**Dependencies.** Milestone approval only. Parallel with T06.

**Acceptance criteria.**
1. Automated check proves every router path+method appears in the contract document with status/error enumeration.
2. WS behavior documented in the owner-selected form.
3. Hermetic gates pass: fmt, Clippy, `cargo check --workspace --all-features --locked`, workspace hermetic suite.
4. Independent review **ACCEPT**; orchestrator records M1-T03 closure evidence (status edit remains orchestrator-owned).

**Testing strategy.** New hermetic router-vs-document parity test; standard workspace gates; no live services required.

**Security considerations.** Document auth schemes and public-vs-authenticated routes only; no secrets, tokens, internal addresses, or credentials in the document; keep `/metrics` documentation aligned with the T03 policy decision.

**Documentation requirements.** Contract updated in place; a short evidence note for M1-T03 closure; no roadmap status edits by the implementor.

---

## M6-OPS-T02 — Worker runtime reliability and supervisor contract

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** (implementation gated on owner architecture approval, M6-OD-04; any migration additionally gated) |
| Complexity | **L/XL** |
| Proposed dependencies | Milestone approval; owner architecture decision before implementation; T04 consumes the resulting health contract |

**Problem.** `pizzora-workers` spawns four loops (sequencer, dispatcher, expiry sweep, reconciler) as `JoinHandle`s with a `shutdown_and_drain`, and per-loop metrics track a healthy flag, cycle/error counters, and last-beat time. Static inspection found **no** panic-detection/restart logic, no backoff policy, no required-vs-optional loop policy, no lease fencing, and fixed dispatcher concurrency. Readiness semantics under a degraded required loop are unverified.

**Value.** Bounded self-recovery and explicit degraded states prevent silent stalls before any production exposure, without changing the accepted single-consumer topology or introducing a second consumer authority.

**Requirements.**
- Explicit loop lifecycle states (e.g., STARTING / RUNNING / DEGRADED / STOPPED) with a documented state machine.
- Heartbeat contract with explicit staleness thresholds feeding readiness.
- Panic capture with restart and capped exponential backoff; restart storm protection.
- Required-vs-optional loop policy: a failed required loop degrades readiness; a failed optional loop does not.
- Graceful shutdown/drain guarantees made explicit and tested.
- Dispatcher concurrency made configurable with the current behavior as default.
- Optional lease fencing: a **separate owner-gated item**; if approved it requires an additive migration under §Database impact of [POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md).

**Implementation scope.** `rust/crates/pizzora-workers/src/*` only, after owner approval of the design. Design record first; implementation second. No other crates unless the design decision names them.

**Dependencies.** M6-OD-04 (architecture and, if applicable, migration authorization). Parallel with T03; T04 aligns to its health contract.

**Acceptance criteria.**
1. Owner-approved design record exists before implementation.
2. State machine, backoff, restart, drain, and required/optional policy implemented per the approved design.
3. Readiness reflects the required/optional policy.
4. No second consumer, migrator, or source of truth introduced; single-consumer topology preserved.
5. Hermetic gates pass; independent review **ACCEPT**.

**Testing strategy.** Hermetic unit tests for the state machine, backoff/restart, drain, and readiness mapping. Optional authorized disposable live tests (exclusive slot, loopback PostgreSQL) for restart/drain behavior. No shared environments.

**Security considerations.** No new secrets; any fencing migration is additive-only with forward-compatible rollback documented; readiness must not leak internals; preserve idempotency and locking invariants in all loops.

**Documentation requirements.** Design decision record (when assigned), worker runtime notes, and readiness-semantics text consumable by T04/T08.

---

## M6-OPS-T03 — Security and configuration hardening closure

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** |
| Complexity | **M/L** |
| Proposed dependencies | Milestone approval; owner security/config policy decision (M6-OD-05); parallel with T02/T04; feeds T05 |

**Problem.** Strong pieces already exist — fail-fast config errors, zeroized secrets, a disallowed production JWT secret list, security headers, rate limiting, body-size limits, correlation IDs — but the router also uses `CorsLayer::allow_origin(Any)`, the `/metrics` exposure policy is not documented as verified, bootstrap-owner behavior and SMTP/config fail-fast coverage are not evidenced at policy level, and there is no consolidated configuration inventory.

**Value.** Closes known policy-level exposure questions before any production decision and produces the config inventory the cutover gate needs.

**Requirements.**
- Owner-approved CORS origin policy replacing `allow_origin(Any)` per environment (development posture may differ; production profile must be explicit).
- `/metrics` access/exposure policy decision and implementation (binding, auth or network restriction).
- Verify and document bootstrap-owner behavior (idempotency, gating in production, secret handling).
- SMTP and remaining configuration fail-fast verification with redaction tests.
- Consolidated configuration inventory: variable, purpose, required-in-production, redaction status — **without printing values**.

**Implementation scope.** `rust/crates/pizzora-api/src/router.rs`, `middleware.rs`, `state.rs`, `rust/crates/pizzora-config/src/*`, plus the inventory document. Behavior changes only within the owner-approved policy.

**Dependencies.** M6-OD-05. Parallel with T02/T04; T05 consumes the inventory.

**Acceptance criteria.**
1. Approved policy recorded; CORS no longer `Any` in the production profile per that policy.
2. `/metrics` policy implemented and tested.
3. Redaction and fail-fast tests pass; inventory complete with no secret values.
4. Hermetic gates pass; independent review **ACCEPT**.

**Testing strategy.** Hermetic unit tests for CORS behavior, redaction, and fail-fast parsing; workspace gates.

**Security considerations.** Changes must not weaken authentication/authorization or validation; the compatibility impact for any client relying on permissive CORS is part of the owner decision; no secret values in code, tests, or documents.

**Documentation requirements.** Policy record and configuration inventory; API-compatibility note if any client-visible behavior changes.

---

## M6-OPS-T04 — Observability and health readiness

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** |
| Complexity | **M/L** |
| Proposed dependencies | Milestone approval; optionally T02 health contract; feeds T05 smoke checks and T08 gate |

**Problem.** The API exposes `/health/live`, `/health/ready` (postgres/redis/storage probes) and Prometheus metrics (requests, 5xx, per-route counts/durations, WS session counts); workers expose `/health/worker` and `/metrics` with per-loop counters. Missing or NEEDS VERIFICATION: alert thresholds, dashboards, worker depth indicators (outbox backlog, dead-letter presence, refund queue), heartbeat-staleness alerting, documented live/ready semantics, and log/correlation consistency across services.

**Value.** Makes degradation visible instead of silent; a go/no-go gate without observability is not credible.

**Requirements.**
- Indicator/threshold catalog (owner-approved): API saturation/error indicators plus worker heartbeat staleness, outbox depth, dead-letter presence, refund/reconciliation queue depth.
- Implement missing indicators from existing tables via read-only queries; no schema change.
- Document live vs ready semantics, including behavior under a degraded required worker loop (aligned with T02 when it lands).
- Dashboard specification consumable by the owner's monitoring stack.
- Correlation-ID consistency across API and worker logs.

**Implementation scope.** `rust/crates/pizzora-api/src/metrics.rs`, health modules; `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`; documentation. Read-only DB access only.

**Dependencies.** M6-OD-06 (thresholds/alert policy). Can start with API-side indicators; worker indicators align to T02's contract or to the existing last-beat metrics if T02 is deferred.

**Acceptance criteria.**
1. Indicator and threshold catalog recorded and owner-approved.
2. New indicators implemented and rendered in Prometheus output; tested.
3. Live/ready semantics documented; dashboard spec reviewed.
4. Hermetic gates pass; independent review **ACCEPT**.

**Testing strategy.** Hermetic unit tests for metric rendering and readiness mapping; optional authorized disposable live run for indicator queries.

**Security considerations.** Metrics must not expose PII or secrets; label cardinality bounded; `/metrics` exposure follows the T03 policy; read-only queries only.

**Documentation requirements.** Runbook-style indicator catalog with thresholds and escalation notes; readiness-semantics text for T08.

---

## M6-OPS-T05 — Deployment provenance and isolated staging rehearsal

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** (becomes BLOCKED only if the owner declines staging authorization) |
| Complexity | **L** |
| Proposed dependencies | T03 (config inventory/policy), T04 (indicators for smoke checks), T06 (verification matrix), migration-strategy input for T07, staging authorization (M6-OD-07) with an exclusive execution slot |

**Problem.** `infra/Dockerfile.rust` pins `rust:1.88.0-bookworm` and cargo-chef `0.1.71` and enforces a committed `Cargo.lock` with `--locked`; the publish workflow supports validate/preview/release modes; but there is no recorded end-to-end provenance (image digests, exact commands, environment inventory) and no staging rehearsal evidence.

**Value.** A rehearsal plus provenance package is the strongest non-production evidence that a cutover would work; it is a required input to the T08 gate.

**Requirements.**
- Document exact build/publish commands and pinned digests for the verified HEAD.
- Environment inventory for staging: its own PostgreSQL and Redis, separately injected secrets, Mailpit for email, sandbox payment gateway. **No production access of any kind; no real money.**
- Run a staging smoke: health endpoints, auth flow, catalog→checkout happy path, worker loop activity, metrics scrape.
- Produce rollback artifacts (previous image reference, rollback command sequence, data-compat notes).
- Capture CI evidence at the exact verified HEAD (workflow run identifiers).
- Verify cleanup of all current-run staging resources by exact identity.

**Implementation scope.** Documentation plus staging-environment operation only. Application code changes only if the rehearsal exposes a defect — then separately scoped with their own review.

**Dependencies.** As listed above. Environment-gated: if staging authorization is not granted, record the task BLOCKED with the precise blocker instead of proceeding.

**Acceptance criteria.**
1. Provenance document (digests, commands, environment inventory) complete.
2. Rehearsal report with exact commands, results, and cleanup verification.
3. Rollback artifacts exist and reference real, verified values.
4. CI exact-HEAD evidence recorded.
5. Independent review **ACCEPT**.

**Testing strategy.** The rehearsal is the test: record every command and result with the environment identity; hermetic gates still apply to any incidental code touch.

**Security considerations.** Staging secrets injected securely, never persisted to disk or docs; loopback/disposable resources where applicable; sandbox payments only; no production credentials, endpoints, or data.

**Documentation requirements.** Rehearsal report and provenance record under `docs/reviews/` when assigned; no roadmap status edits by the implementor.

---

## M6-OPS-T06 — Residual payment/order/worker operational verification matrix

| Field | Value |
|---|---|
| Proposed classification | **PLANNED** |
| Complexity | **L** |
| Proposed dependencies | Milestone approval; parallel with T01; owner scoping of residual dimensions (M6-OD-03) |

**Problem.** Extensive evidence already exists: final serial live matrix **118/0** at `891748b`; the T08.2 48-route matrix **97/0** at `4e29d7f2`; UD-10 **10/0** at `127ca1b`; UD-11 **11/0** at `47633642`; workers **4/0**; bounded CPN-05/SLOT-04 expiry-release assertions at `57431b4`. However, the six assertion-depth dimensions (order version bump, `order_status_history`, `audit_log`, multi-worker contention, paging, and related) were explicitly not covered, and committed-COD behavior is excluded pending the owner contract decision.

**Value.** Converts scattered evidence into one cutover-input matrix and closes only genuine remaining gaps, without restating or re-running what is already proven.

**Requirements.**
- Build a matrix mapping each operational claim → existing evidence (cited, with HEADs) → remaining gap.
- Close **only** the residual gaps the owner authorizes for this task; cite prior records rather than duplicating them.
- Explicitly exclude committed-COD behavior change and Worker Phase 2 unless separately authorized; record them as excluded rows.
- Any new tests target only the authorized gap dimensions.

**Implementation scope.** New focused tests in authorized test files under `rust/crates/*/tests/` plus the matrix document. No contract, schema, or behavior change.

**Dependencies.** M6-OD-03 for scope; parallel with T01; outputs feed T05 smoke and T08.

**Acceptance criteria.**
1. Matrix complete with citations for every row (evidence present, gap closed, or explicitly excluded).
2. Any new tests pass in authorized runs; no prior assertion weakened.
3. Independent review **ACCEPT**.

**Testing strategy.** Hermetic first; live tests only with a current exclusive slot, loopback disposable PostgreSQL, serial execution (`--test-threads=1`), exact preflight, and exact-name cleanup verified to zero current-run resources.

**Security considerations.** No production or shared databases; no real payments; credentials injected securely and redacted in all reports; test boundaries never bypass auth/validation unless the bypass is authorized test mechanics inside disposable resources.

**Documentation requirements.** Matrix under `docs/reviews/` when assigned; preserve all historical evidence by citation.

---

## M6-OPS-T07 — Migration/runbook/UD-06 readiness evidence

| Field | Value |
|---|---|
| Proposed classification | **BLOCKED** (owner/DBA gate) |
| Complexity | **S** |
| Proposed dependencies | Owner/DBA action (M6-OD-08); informs T08 |

**Problem.** UD-06 shared-environment migration history remains unattested ([BLOCKED.md](BLOCKED.md) UD-06; [M1-T07](tasks/M1-T07.md) BLOCKED). Agents must never access shared environments, so the attestation can only be produced by the owner/DBA.

**Value.** Closes the last migration-lineage attestation the cutover gate needs.

**Requirements.**
- Compile the attestation request package: lineage `0001`–`0012`, the environments in question, and a concrete evidence checklist.
- Record returned evidence or an explicit owner/DBA accepted declaration with provenance.
- No shared-environment access by any agent; no migration execution anywhere shared.

**Implementation scope.** Documentation/evidence only. No code, no environment access, no migration commands.

**Dependencies.** M6-OD-08. Output feeds T08.

**Acceptance criteria.**
1. Attestation package delivered to the owner/DBA.
2. Returned evidence or explicit declaration recorded with provenance and date.
3. Closure evidence for M1-T07 prepared for the orchestrator (status edit remains orchestrator-owned).

**Testing strategy.** NOT EXECUTED — documentation/evidence only; document validation applies (links, structure, no secrets).

**Security considerations.** No credentials or environment identifiers beyond what existing records already publish; nothing that increases shared-environment exposure.

**Documentation requirements.** Attestation package and record; preserve historical M1-T07 evidence by citation.

---

## M6-OPS-T08 — Controlled production cutover readiness gate

| Field | Value |
|---|---|
| Proposed classification | **BLOCKED** (owner cutover gate) |
| Complexity | **M** |
| Proposed dependencies | T01–T07 complete **or** their limitations explicitly owner-accepted; owner cutover-boundary decision (M6-OD-09) |

**Problem.** No consolidated go/no-go readiness package exists. Production cutover/deployment **execution** is explicitly out of M6-OPS scope; this task only assembles the decision package.

**Value.** Gives the owner a single, evidence-linked basis to grant or deny cutover, with open limitations visible instead of absorbed.

**Requirements.**
- Assemble the readiness package from T01–T07 outputs: contract completeness, supervisor contract, security closure, observability, provenance/rehearsal, verification matrix, UD-06 attestation.
- Go/no-go checklist with every open limitation listed explicitly (including any ACCEPT WITH LIMITATIONS carry-overs).
- Present the package for owner decision; record the outcome and any conditions.
- **No production action is performed by this task.** Execution, if approved, is a separate owner-authorized future milestone.

**Implementation scope.** Documentation/assembly only.

**Dependencies.** As listed above. If any input task is BLOCKED and its limitation is not accepted, T08 records the gate as **NO-GO (incomplete inputs)** rather than improvising.

**Acceptance criteria.**
1. Readiness package complete with citations to each input artifact.
2. Go/no-go recommendation recorded with explicit open limitations.
3. Owner decision recorded (or the gate remains open, visibly).
4. Independent review **ACCEPT** for the package itself.

**Testing strategy.** NOT EXECUTED — documentation/assembly only; document validation applies.

**Security considerations.** The package contains no secrets; access boundaries and the execution-exclusion statement are explicit.

**Documentation requirements.** Readiness package under `docs/reviews/` when assigned; explicit statement that M6-OPS performs no cutover.

---

## Classification summary

| Task | Title | Complexity | Proposed classification | Primary gate |
|---|---|---|---|---|
| M6-OPS-T01 | Global API contract/OpenAPI completion | L | PLANNED | Milestone approval |
| M6-OPS-T02 | Worker runtime reliability/supervisor contract | L/XL | PLANNED | Owner architecture approval (M6-OD-04); migration separately gated |
| M6-OPS-T03 | Security and configuration hardening closure | M/L | PLANNED | Owner policy decision (M6-OD-05) |
| M6-OPS-T04 | Observability and health readiness | M/L | PLANNED | Owner threshold policy (M6-OD-06) |
| M6-OPS-T05 | Deployment provenance and isolated staging rehearsal | L | PLANNED (BLOCKED if staging declined) | Staging authorization (M6-OD-07) |
| M6-OPS-T06 | Residual payment/order/worker verification matrix | L | PLANNED | Owner residual scoping (M6-OD-03) |
| M6-OPS-T07 | Migration/runbook/UD-06 readiness evidence | S | **BLOCKED** | Owner/DBA attestation (M6-OD-08) |
| M6-OPS-T08 | Controlled production cutover readiness gate | M | **BLOCKED** | Owner cutover boundary (M6-OD-09) |

No task is `READY`, and none may become `READY` without a separate owner decision recorded through the roadmap lifecycle.
