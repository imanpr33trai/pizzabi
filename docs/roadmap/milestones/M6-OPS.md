# M6-OPS — Rust Production Readiness and Controlled Cutover Preparation

**Status: APPROVED WITH AMENDMENTS as the active development milestone on 2026-12-16 (owner decisions M6-OD-02/M6-OD-03). T01 implementation is complete; T02 implementation has not started. This milestone is distinct from any production deployment or cutover authorization.**

> M6-OPS is a new Rust-roadmap milestone registered in [TASK_INDEX.md](../TASK_INDEX.md). It is **not** the legacy HTML "M6" record visible in [PROJECT_STATUS.md](../PROJECT_STATUS.md); that legacy record is preserved untouched.

## Objective

Prepare the Rust backend for an **owner-controlled production cutover decision** by closing verifiable readiness gaps — with **no production execution**: global API contract/OpenAPI completion, worker supervisor-contract design and (after architecture approval) implementation, security/configuration policy closure, observability readiness, deployment provenance with an isolated staging rehearsal, a residual payment/order/worker operational evidence matrix, UD-06 migration attestation evidence support, and an assembled cutover readiness gate.

## Approval and amendments (2026-12-16)

Recorded in [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-02, M6-OD-03):

- The owner approved M6-OPS **with amendments** as the next development milestone and authorized milestone registration and roadmap updates. M5 completion and history are preserved untouched.
- All eight tasks are approved **as structure**; the orchestrator retains individual authorization/dependency gates per task.
- At registration, T01 and T06 were `READY` for their authorized task scopes only (detailed requirements/specification and implementation preparation for T01; residual evidence matrix and implementation preparation for T06). T01's authorized preparation scope has since completed and independently accepted as-is; T06 completed its authorized evidence-matrix scope. Implementation itself has not started for either.
- T02–T05 remain `PLANNED`. **M6-OD-04 was approved on 2026-12-18 for the bounded supervisor architecture only**; T02 still requires a separate scoped implementation assignment and remains unchanged. T03 remains `PLANNED` after the **M6-OD-05 PARTIAL OWNER DECISION on 2026-12-18**: CORS-A is direction only with exact origins deferred, METRICS-A/BOOT-A/SEC-A are design policies only, and MATRIX is direction only; exact origins, explicit matrix approval, a separate scoped implementation assignment, and required scope/ownership amendments remain gates. T04 remains `PLANNED` after the **M6-OD-06 PARTIAL OWNER DECISION on 2026-12-19 with a same-date threshold-catalog amendment**: Expanded observability/D-06.2 direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved, while proposed SLO values remain OPEN; scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review remain gates. T05 remains behind M6-OD-07. **T01's implementation gates M6-OD-13 and M6-OD-14 were approved by the owner on 2026-12-17**, so T01 was made `READY` for implementation execution at that historical gate; its full authorized scope is now completed in the task table. T07 remains `BLOCKED` on M6-OD-08 (UD-06 owner/DBA evidence). T08 remains `BLOCKED` on M6-OD-09 (cutover authorization boundary).
- Scope restrictions in force: no production deployment/cutover, no production DB, no unauthorized shared environment, no schema migration, no supervisor/lease-fencing change, no committed-COD behavior change, no Worker Phase 2, no unrelated feature work.
- No task is currently `READY`. T01's earlier implementation-ready state is historical and its full authorized scope is completed; M6-OD-04 approval does not make T02 ready, the M6-OD-05 partial decision does not make T03 ready, and the M6-OD-06 partial decision and threshold-catalog amendment do not make T04 ready. A task becomes `READY` only through the orchestrator after the owner decision and prerequisites specific to its next scope are satisfied.

## Source documents (proposal history preserved)

| Document | Role |
|---|---|
| [NEXT_MILESTONE_PROPOSAL.md](../NEXT_MILESTONE_PROPOSAL.md) | Direction comparison and recommendation; now approved-with-amendments |
| [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) | Original task proposals; superseded as authoritative by the per-task documents below |
| [NEXT_MILESTONE_DEPENDENCIES.md](../NEXT_MILESTONE_DEPENDENCIES.md) | Dependency/environment/gate planning; now approved-with-amendments |
| [POST_M5_TECHNICAL_ASSESSMENT.md](../POST_M5_TECHNICAL_ASSESSMENT.md) | Post-M5 capability classification evidence base |
| [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) | Decision register (M6-OD-01…14) |

The individual task documents under [tasks/](../tasks/) are the **authoritative specifications**; the breakdown document remains the preserved proposal source.

## Task list

| Task | Status | Complexity | Objective / gate summary |
|---|---|---|---|
| [M6-OPS-T01](../tasks/M6-OPS-T01.md) | **COMPLETED** (2026-12-17, full authorized scope) | L | Global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension; integrated at `8540b5d`: OpenAPI coverage 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [WebSocket contract](../../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic workspace 168/0/135 (ignored tests not passing, not executed); fmt/Clippy/check PASS; independent review **ACCEPT** ([review](../../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)) after the ignored-count correction (121 → 135) |
| [M6-OPS-T02](../tasks/M6-OPS-T02.md) | PLANNED | L/XL | Worker runtime reliability/supervisor contract; [M6-OD-04 bounded supervisor architecture approved 2026-12-18](../decisions/M6-OD-04_WORKER_RELIABILITY.md); no implementation without a separate scoped assignment |
| [M6-OPS-T03](../tasks/M6-OPS-T03.md) | PLANNED | M/L | Security and configuration hardening closure; M6-OD-05 **PARTIAL OWNER DECISION 2026-12-18**: CORS-A direction only with origins deferred, METRICS-A private/loopback binding for both API and worker listeners as design policy only, BOOT-A/SEC-A design policies, MATRIX direction only; exact origins and matrix approval plus a scoped assignment and required scope/ownership amendments remain gates; no implementation |
| [M6-OPS-T04](../tasks/M6-OPS-T04.md) | PLANNED | M/L | Observability and health readiness; M6-OD-06 **PARTIAL OWNER DECISION 2026-12-19 with same-date threshold-catalog amendment**: Expanded direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed approved; proposed SLO values remain OPEN; scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review remain gates; no implementation |
| [M6-OPS-T05](../tasks/M6-OPS-T05.md) | PLANNED | L | Deployment provenance and isolated staging rehearsal; gated on M6-OD-07 staging authorization; no environment execution |
| [M6-OPS-T06](../tasks/M6-OPS-T06.md) | **COMPLETED** (authorized scope: evidence matrix and implementation preparation only, 2026-12-16) | L | [Matrix](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) (32 rows: 20 PRESENT / 9 GAP / 3 EXCLUDED) accepted by independent re-review ([review](../../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md)) after initial REJECT → documentation-only correction → re-review ACCEPT; no new tests or runtime work; remaining gaps open |
| [M6-OPS-T07](../tasks/M6-OPS-T07.md) | **BLOCKED** | S | Migration/runbook/UD-06 readiness evidence; blocked on M6-OD-08 owner/DBA evidence/declaration |
| [M6-OPS-T08](../tasks/M6-OPS-T08.md) | **BLOCKED** | M | Controlled production cutover readiness gate; blocked on M6-OD-09 cutover authorization boundary |

Milestone progress after the T01 implementation-ready sync (2026-12-17): **1/8 completed; 1 ready; 4 planned; 2 blocked; 0 cancelled.** T06 is completed for its authorized scope only. T01 is `READY` for implementation execution under the approved W-C HYBRID / in-place strategy, which still requires the orchestrator's separate scoped assignment, independent review, and the full lifecycle; no M6-OPS implementation has started.

## Dependencies and gates

- Milestone approval: **satisfied 2026-12-16 (approved with amendments)**; per-task gates retained by the orchestrator.
- T01: implementation gates **M6-OD-13 (W-C HYBRID)** and **M6-OD-14 (in-place extension)** are **approved 2026-12-17**; implementation execution requires a separate scoped assignment with independent review and the full verification lifecycle.
- T06: no further owner gate for its authorized preparation scope; any gap-closing execution requires a separate scoped assignment with its own review.
- T02 → M6-OD-04 bounded supervisor architecture **approved 2026-12-18**; implementation still requires a separate scoped assignment, and fencing/migration remains unauthorized. T04 may consume the T02 health contract only with exclusive serialized ownership of shared worker `metrics.rs`/`http.rs`.
- T03 → M6-OD-05 **PARTIAL OWNER DECISION 2026-12-18**. CORS-A exact origins remain deferred and MATRIX still needs explicit row/value approval; METRICS-A private/loopback binding for both API and worker listeners, BOOT-A, and SEC-A are design policies only. Exact metrics deployment/listener topology is later scoped with M6-OD-07; any implementation or `READY` transition also requires a separate scoped assignment, the necessary owner-approved T03/T04 scope amendment, and exclusive serialized ownership of worker `http.rs`/`main.rs`.
- T04 → M6-OD-06 **PARTIAL OWNER DECISION 2026-12-19 with same-date threshold-catalog amendment**. Expanded observability/D-06.2 direction, Health Option A/current behavior, `client_ip` hashing/raw-path replacement, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved; proposed SLO values remain OPEN, no SLO is approved, and that unresolved status is an explicit T08 limitation plus a later optional decision. Health Option A preserves current worker behavior and the existing `HEALTHY`/`UNHEALTHY` mapping without response-shape change, preserving proposed Option B and the no-T02 fallback as request-time history without implying M6-OD-04 implementation. The API request-to-outbox-to-worker linkage remains a recorded gap, and optional end-to-end design/persisted columns remain unselected and separately gated. Any implementation or `READY` transition still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, verification, and independent review. T05 → M6-OD-07 (isolated staging authorization) plus T03/T04/T06 outputs and migration-strategy input.
- T07 → M6-OD-08 (UD-06 owner/DBA evidence/declaration; agents never access shared environments). T08 → T01–T07 complete or explicitly accepted limitations, plus M6-OD-09 (cutover authorization boundary).

## Explicit exclusions

No production deployment or cutover execution, production or production-clone database access, unauthorized shared-environment access, schema migration (including lease-fencing changes without separate authorization), committed-COD behavior change, Worker Expiry Phase 2, Ktor retirement, live money movement, or unrelated feature work. M6-OPS grants none of these; each requires its own explicit owner authorization. The approved milestone is **not** a production deployment authorization.

## Verification strategy

- T01: router/handler inventory re-verification at task start; automated router-vs-contract parity checks; fmt/Clippy/check/hermetic workspace gates; independent review; document validation.
- T06: evidence matrix citing existing M4/M5 records with explicit evidence-present/gap/excluded rows; document validation; independent review; **no new test implementation in this registration**.
- T02–T05: design/policy records first; any later implementation or environment work only under its own authorization with hermetic gates first and authorized disposable live runs only with an exclusive slot.
- T07/T08: documentation/evidence assembly only; document validation; independent review of the package.
- No production-readiness claim may be made from any M6-OPS artifact; the T08 gate records open limitations rather than absorbing them.

## Current state (after the T01 implementation-ready sync, 2026-12-17)

- Registered at branch `rust-m4-auth`, registration baseline `80c20d50ab467e55a7fea70b2a06f1e7cb74ed15`.
- **No M6-OPS implementation has started.** T06 is `COMPLETED` for its authorized scope only (residual evidence matrix + implementation preparation), with the matrix and independent re-review linked in the task table. T01 is `READY` for implementation execution: its preparation report ([preparation](../../reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md), [independent review](../../reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md)) is accepted as-is; the reviewer's original trailing-whitespace P3 was withdrawn as a tooling false positive, no correction was made, and no-op re-review was **ACCEPT**; both implementation gates (M6-OD-13 W-C HYBRID, M6-OD-14 in-place extension) were approved by the owner on 2026-12-17. `READY` does not start work — the orchestrator's separate scoped assignment, independent review, and the full lifecycle are still required. T02–T05 are `PLANNED` behind gates; T07/T08 are `BLOCKED`.
- T01 preparation verified **82** `.route()` call sites and unique paths, **103** explicit method registrations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7), **103** route handlers with **0** undefined/unrouted/duplicate references, **79** strict OpenAPI paths, and **99** strict operations (GET 38, POST 39, PATCH 12, PUT 4, DELETE 6). Method/path parity is **99/103**, with four missing operations across R16 `PATCH`+`DELETE /api/v1/me/addresses/{id}`, R35 `POST /api/v1/orders/{id}/reorder`, and R18 `PATCH /api/v1/owner/staff/{userId}`. The R01–R82 method/path/auth matrix and detail-gap baseline are in the linked preparation report.
- The T01 implementation choices are resolved: **M6-OD-13 approved (W-C HYBRID)** — OpenAPI 3.1 descriptive extensions plus a supplementary WebSocket contract document with consistent references between them; **M6-OD-14 approved (IN-PLACE EXTENSION)** — extend `rust/crates/pizzora-api/src/openapi.rs` with bounded internal refactoring only when necessary, no generator without concrete technical evidence, documented artifact locations/ownership, preserved route/operation behavior, and parity verification against the accepted 82-route / 103-operation baseline.
- The T06 matrix's GAP rows (M6OPS-EV-011, EV-014, EV-016, EV-024–029) remain open and unexecuted; its EXCLUDED rows (EV-030–032) remain owner-gated; all execution figures in it are historical citations; no new tests or runtime work occurred.
- M5 remains 17/17 completed and accepted at its 2026-12-14 current scope; broader M5 owner acceptance, committed-COD treatment, and Worker Phase 2 remain separate decisions. No production-readiness claim is made by this milestone.

## M6-OD-05 partial-decision synchronization (2026-12-18)

- Current milestone progress remains **2/8 completed; 0 ready; 4 planned; 2 blocked; 0 cancelled**. T01/T06 completion evidence and all historical T01/T02 records are unchanged. T03 remains `PLANNED`; no task becomes `READY` from this partial decision.
- The owner selected CORS-A as direction only with exact origins deferred; METRICS-A private/loopback binding for both API and worker `/metrics` listeners as design policy only; BOOT-A guarded one-shot CLI design policy with production `BOOTSTRAP_OWNER_*` fail-fast behavior, fresh-database or explicit recovery, existing-email refusal outside recovery, credential cleanup, and repeat tests; SEC-A fail-fast validation/redaction across all production-required families; and MATRIX as direction only with no row or value approved.
- T03 still requires exact CORS origins, explicit matrix approval, a separate scoped implementation assignment, and the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` before implementation or `READY`. Exact metrics deployment/listener topology is later scoped with M6-OD-07. No implementation or environment access is authorized by this synchronization.

## M6-OD-06 partial-decision synchronization (2026-12-19; historical before the later same-date threshold amendment)

- Current milestone progress remains **2/8 completed; 0 ready; 4 planned; 2 blocked; 0 cancelled**. T01/T06 completion evidence and historical T01/T02/T03 records are unchanged. T04 remains `PLANNED`; no task becomes `READY` from this partial/direction-only decision.
- The owner selected Expanded observability/D-06.2 as direction only, with no implementation, deployed dashboard, alert deployment, or external platform adoption. The T-01–T-10 catalog and proposed SLOs remain direction only, with no numeric threshold, window, grace, hold-down, escalation, or SLO approved.
- Health / Option A keeps current worker behavior and the existing `HEALTHY`/`UNHEALTHY` mapping with no response-shape compatibility change; the package's proposed Option B and no-T02 fallback remain request-time history and do not imply M6-OD-04 implementation. Sensitive-log policy selects `client_ip` hashing and raw-path replacement by route template or unmatched as design policy only, with redaction tests required at implementation. Correlation selects the worker/event/cycle default as design policy only; API request-to-outbox-to-worker linkage remains a recorded gap, and optional end-to-end design/persisted columns remain unselected and separately gated.
- T04 still requires the later full selected catalog/SLO approval, a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02, and required review before implementation or `READY`. No implementation or environment access is authorized by this synchronization.

## M6-OD-06 threshold-catalog amendment synchronization (2026-12-19)

- Current milestone progress remains **2/8 completed; 0 ready; 4 planned; 2 blocked; 0 cancelled**. T01/T06 completion evidence and historical T01/T02/T03 records are unchanged. T04 remains `PLANNED`; no task becomes `READY` from this amendment.
- The owner amended the same-date partial/direction-only decision to approve **T-01 through T-10 exactly as in the reviewed package**, including the proposed indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation, as threshold policy. Proposed SLO values remain OPEN, no SLO is approved, and that unresolved status is recorded as an explicit T08 limitation and a later optional decision.
- The amended overall decision remains **PARTIAL OWNER DECISION**: Expanded observability/D-06.2 direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and the T-01–T-10 threshold catalog are approved; SLOs remain unresolved.
- No implementation, deployed dashboard, alert deployment, external platform adoption, schema change, or environment access is authorized by this amendment. Any T04 implementation still requires a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, verification, and independent review.

## Authorization boundary

Nothing in this milestone authorizes production access, deployment, cutover, shared-environment operations, or real-money activity. A future cutover, if any, requires the M6-OD-09 boundary decision and its own separately authorized milestone. Recommendations and approved structure do not substitute for per-task authorization.
