# M6-OD-12 — M1-T03 Closure Options Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-12** |
| Status | **APPROVED — CLOSE BY REFERENCE (owner, 2026-12-20)**: Option A / D-12.1 selected. It authorizes **orchestrator/owner documentation/status synchronization only** — M1-T03 closed by reference to the integrated, independently accepted T01 evidence. No implementation, routes, schemas, tests, migration, or environment execution is authorized |
| Owner disposition | Recorded 2026-12-20: **"Close by reference (Recommended)" / Option A (D-12.1) APPROVED**. D-12.2 (standalone prioritization) and D-12.3 (leave open) remain **unselected alternatives**. The closure creates **no implementation, routes, schemas, tests, migration, environment execution, M6-OPS completion, production-readiness, or production-cutover authority**, and does **not satisfy M6-OD-08/09/10/11** |
| Related task | [M1-T03](../tasks/M1-T03.md) — Define error response and HTTP status contracts / OpenAPI expansion (`PLANNED`; closure by reference authorized, status synchronization is an orchestrator/owner action) |
| Related completed task | [M6-OPS-T01](../tasks/M6-OPS-T01.md) — Global API contract and OpenAPI completion (integrated and independently accepted) |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115`; remote ref `refs/heads/rust-m4-auth` matched |
| Evidence anchor | T01 integration commit `8540b5ddca7054eb3968d2197871821687489a38` — `feat(api): complete global OpenAPI contract` |

> This package presented closure options and a recommendation; the owner has now selected **"Close by reference (Recommended)" / Option A (D-12.1)** on **2026-12-20** — recorded in §10. The selection authorizes **orchestrator/owner documentation/status synchronization only**: M1-T03 is closed by reference to the integrated, independently accepted T01 evidence. It grants no implementation scope, no behavior change, and no environment access, creates no routes/schemas/tests/migration, implies no M6-OPS completion or production-readiness/cutover authority, and does not satisfy M6-OD-08/09/10/11. The options and recommendation below are preserved as request-time history.

## 1. Problem statement

M1-T03 preserved a legacy requirement to complete global OpenAPI error/status expansion beyond the recorded nested envelope. It remained `PLANNED` because the global route surface was not covered. T01 has now completed that evidence scope and been integrated with independent review **ACCEPT**, but M6-OD-12 remains unapproved. The owner must decide whether to close M1-T03 by reference to the accepted T01 implementation, prioritize it as a separate task, or leave it open.

## 2. Original M1-T03 acceptance criteria

The task document records the following, preserved without expanding them:

1. **Objective:** complete the remaining full OpenAPI error/status expansion beyond the recorded envelope.
2. **Gap:** the nested error envelope is established, but the full expansion is not done; M5 route-specific completeness does not close this global task.
3. **Checklist:**
   - Complete the remaining full OpenAPI error/status expansion beyond the recorded envelope.
   - Preserve evidence, limitations, and roadmap status without expanding scope.
4. **Current acceptance state:** the recorded criterion says full required OpenAPI error/status coverage is not evidenced and the task remains planned.

These are the criteria to evaluate, not a license to infer new behavior, status, or production-readiness claims.

## 3. Exact T01 evidence satisfying the technical requirements

T01 supplies evidence for the global technical scope. The linked preparation and closure records do not themselves change M1-T03's status.

| M1-T03 requirement | Exact T01 evidence |
|---|---|
| Global route surface | Accepted preparation baseline: **79 paths / 99 operations**. Four missing operations were added: R16 `PATCH` and `DELETE /api/v1/me/addresses/{id}`, R35 `POST /api/v1/orders/{id}/reorder`, and R18 `PATCH /api/v1/owner/staff/{userId}`. Final strict OpenAPI has **82 paths / 103 operations** and parity **103/103**. The router independently defines **103** explicit method registrations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7) and **103** route handlers with **0** undefined, unrouted, or duplicate references. |
| Error/status expansion beyond envelope | Every operation has success responses, but not every operation uses the nested error envelope. Explicit success-only exceptions are `/api/v1/health/live`, `/api/v1/openapi.json`, and `/metrics`, each with a 200 success. `/api/v1/health/ready` has 200 and 503 responses using `HealthReadinessResponse`. The P05 test deliberately excludes these four operational paths. All remaining checked 4xx/5xx responses carry error codes and resolvable schemas, including the UD-10 quote-stale and UD-11 cart-version conflict envelopes. |
| Request/response schemas | Every operation has concrete success response schemas except naturally body-less `204` and WebSocket `101`; body-bearing routes have request-body schemas. Test `m6ops_t01_p04_request_response_and_parameter_completeness` rejects placeholder-only bodies. |
| Auth and permission marking | Bearer, public, signed-webhook, and WebSocket ticket/bearer modes are distinguished. RBAC permissions are recorded per route through `x-pizzora-auth` and `x-pizzora-permission`; test `m6ops_t01_p03_auth_and_permission_marking_matches_source_facts` verifies the marking. |
| WebSocket contract | W-C HYBRID approved under M6-OD-13: `x-pizzora-websocket` on `/ws/v1/events` plus [M6_OPS_T01_WEBSOCKET_CONTRACT.md](../../M6_OPS_T01_WEBSOCKET_CONTRACT.md), covering connection, ticket/bearer behavior, `WsEventsFrame`, `since_seq` replay, bounded paging, heartbeat/revalidation, close/resume, and error behavior. Test `m6ops_t01_p07_websocket_lifecycle_contract` verifies consistency. |
| Automated parity | `m6ops_t01_p01_router_inventory_and_openapi_path_method_parity` proves bidirectional method/path coverage with no missing or contract-only operations. M6OPS-T01-P01..P08 total **8 passed / 0 failed**. |
| No behavior/compatibility change | Test `m6ops_t01_p08_no_runtime_route_or_handler_drift`; runtime route/handler scope remains unchanged. M6-OD-14 in-place extension preserves `build_openapi_document`'s public signature and emitted route/operation behavior. |
| Verification and acceptance | At integration commit `8540b5d`: rustfmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **168 passed / 0 failed / 135 ignored**. Independent review **ACCEPT**, including the non-blocking ignored-count correction from 121 to 135. |
| Closure evidence | [M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md](../../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md) maps T01's acceptance criteria to this evidence and explicitly leaves M1-T03 `PLANNED`. |

The 135 ignored tests were **not passing** and were **not executed** because no live environment was authorized. They remain limitations, not green evidence.

## 4. Options and trade-offs

### D-12.1 Close by reference to T01 after owner acceptance (recommended)

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | **Close M1-T03 by reference** to the integrated, independently accepted T01 implementation and its closure evidence. Record that the historical scope is satisfied by reference, without reimplementing OpenAPI or inventing new endpoints. | Avoids duplicate implementation and preserves the integrated evidence lineage. It does not make M1-T03's status change automatic; owner acceptance and orchestrator status synchronization are still required. M6-OPS-T08 remains a separate gate. |

**Why recommended:** T01 already covers the full global route surface and the nested error/status expansion, so a second implementation would create no new technical value and could introduce divergence. Closure by reference makes the evidence traceable without weakening M1-T03's historical record.

### D-12.2 Prioritize M1-T03 as a separate implementation task

| Option | Description | Trade-offs |
|---|---|---|
| **B** | Keep M1-T03 separate and prioritize a standalone closure task. | Useful only if the owner wants an independently executed acceptance pass on M1-T03 rather than reference-based closure. It duplicates work already accepted under T01, risks contract drift, and must not be presented as necessary to satisfy the technical scope. |

### D-12.3 Leave M1-T03 `PLANNED` / do not close now

| Option | Description | Trade-offs |
|---|---|---|
| **C** | Leave M1-T03 open with a pointer to T01 evidence, but do not mark it completed. | Preserves the distinction between completed evidence and owner-accepted closure. The roadmap continues to carry an open item even though the technical gap is evidenced, which may confuse later prioritization. |

## 5. Recommended option

**Option A: close by reference after owner acceptance.** The recommendation is not approval. The owner must explicitly record this choice before the orchestrator updates M1-T03 or the registry.

This option accepts the T01 evidence as the M1-T03 deliverable and avoids duplicate implementation. It does not claim M6-OPS completion, production readiness, deployment authorization, or closure of any other legacy decision.

## 6. Scope and exclusions

- **In scope for this decision:** M1-T03 disposition, evidence mapping, owner acceptance, and orchestrator status handling.
- **Out of scope:** any implementation, new endpoints, new DTOs, route/handler/middleware changes, new tests, database or environment access, production/shared-environment operations, Worker Phase 2, committed-COD changes, and automatic roadmap closure.
- **No production-readiness claim:** T01 completion and this package do not authorize deployment, cutover, or production use.
- **No automatic closure:** preparation, independent review, or passing tests never substitutes for an explicit owner decision.

## 7. Implementation consequences (if closure by reference is approved)

1. **No new implementation work.** The orchestrator records M1-T03's disposition using the existing T01 artifacts, implementation report, independent review, and closure evidence note.
2. M1-T03's task document and related milestone/index/status records may be updated **only by the orchestrator/owner** with evidence links and an explicit no-duplicate rationale.
3. Registry and milestone counts, if changed, must be recomputed from actual rows by the orchestrator rather than inferred from this package.
4. M6-OPS-T01 and M6-OPS-T06 remain completed for their respective authorized scopes; T02–T05 remain planned/gated; T07/T08 remain blocked. M6-OD-13/14 approvals do not alter any other decision.
5. M6-OD-09 (cutover boundary), M6-OD-08 (UD-06), M6-OD-10 (committed-COD), and M6-OD-11 (Worker Phase 2) remain independent decisions and are not satisfied by closure.

## 8. Acceptance criteria (for the owner decision and any resulting status sync)

1. The owner explicitly selects an option; M1-T03 remains `PLANNED` until that record exists.
2. If closing by reference, the status record links the T01 implementation commit `8540b5d`, the preparation report, the independent **ACCEPT** review, and the closure evidence note, and states that the 82-route / 103-operation scope is satisfied by reference.
3. No new implementation, route, schema, endpoint, migration, or environment execution is created for closure.
4. No unsupported production-readiness, deployment, or acceptance claim is added. M6-OPS-T08 and the M1 owner gates remain separate.
5. The orchestrator performs any status synchronization and validates registry arithmetic, links, scope, and independent review. M1-T03's status is not edited by this package or inferred from T01 alone.
6. If the owner chooses to leave M1-T03 open, its status remains `PLANNED` with the same evidence pointer and no duplicate work.

## 9. Dependencies and interactions

- **M6-OD-09 (cutover authorization):** remains separate; M1-T03 closure does not grant it.
- **M6-OD-08 (UD-06):** remains an independent shared-environment evidence decision; closure performs no database access.
- **M6-OD-10 (committed-COD):** remains an open business decision; no committed-COD behavior is changed.
- **M6-OD-11 (Worker Phase 2):** remains unauthorized; no worker reliability behavior is changed.
- **M6-OPS-T02:** supervisor lifecycle decisions remain separately gated and are not implied by T01 evidence.
- **M6-OPS-T08:** T01 supplies one contract-completeness input, but T08 still needs its own readiness gate and all other required inputs.

## 10. Recorded owner disposition (2026-12-20)

**Owner selection (2026-12-20): "Close by reference (Recommended)" — Option A / D-12.1 — APPROVED.** Recorded exactly:

1. **What was selected:** the owner chose **Close by reference (Recommended)** — closing M1-T03 **by reference to the integrated, independently accepted T01 implementation and its closure evidence**, without reimplementing OpenAPI or inventing new endpoints.
2. **What it authorizes:** **orchestrator/owner documentation/status synchronization only.** The orchestrator/owner records M1-T03's disposition using the existing T01 artifacts — the implementation commit `8540b5d`, the preparation report, the independent **ACCEPT** review, and the closure evidence note — and states that the **82-route / 103-operation** scope is satisfied by reference, per §8 criterion 2. M1-T03's task document and related milestone/index/status records are updated **only by the orchestrator/owner** with evidence links and the no-duplicate rationale; registry counts, if changed, are recomputed from actual rows.
3. **What it does not authorize or create:** **no implementation, no routes, no schemas, no tests, no migration, and no environment execution**; **no M6-OPS completion claim** (M6-OPS remains 2/8 with T02–T05 planned/gated and T07/T08 blocked); **no production-readiness or production-cutover authority**; and it **does not satisfy M6-OD-08 (UD-06), M6-OD-09 (cutover boundary), M6-OD-10 (committed-COD), or M6-OD-11 (Worker Phase 2)** — each remains an independent decision.
4. **Unselected alternatives:** **D-12.2 (prioritize M1-T03 as a separate standalone implementation task)** and **D-12.3 (leave M1-T03 `PLANNED`/open)** remain recorded as **unselected**.
5. **M1-T03 itself was not edited by this record.** Its task document, the register, and all roadmap/status files remain outside this package; the closure-by-reference disposition recorded here is what the orchestrator/owner synchronizes from.

**T01 evidence relied on (as recorded in §3, unchanged):** the **79/99 preparation baseline** (four named additions closing the gap: R16 `PATCH`+`DELETE /api/v1/me/addresses/{id}`, R35 `POST /api/v1/orders/{id}/reorder`, R18 `PATCH /api/v1/owner/staff/{userId}`); final **82 paths / 103 operations / parity 103/103**; operational **error-envelope exceptions** (health/live, openapi.json, metrics success-only; health/ready 200/503) deliberately excluded by P05; **auth/permission marking** via `x-pizzora-auth`/`x-pizzora-permission`; the **W-C HYBRID WebSocket contract** under M6-OD-13; parity tests **M6OPS-T01-P01..P08, 8 passed / 0 failed**; hermetic workspace **168 passed / 0 failed / 135 ignored** at `8540b5d` with **the 135 ignored tests not passing and not executed**; independent review **ACCEPT**; and the [M1-T03 closure evidence note](../../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md). **No new behavior is inferred and no ignored test is claimed passing.**

## 11. Current decision state

**APPROVED — CLOSE BY REFERENCE (owner, 2026-12-20): Option A / D-12.1 selected.** M1-T03 is **closed by reference to the integrated, independently accepted T01 evidence**, with the disposition authorizing **orchestrator/owner documentation/status synchronization only**. **No implementation, routes, schemas, tests, migration, or environment execution is created or authorized; no M6-OPS completion, production-readiness, or production-cutover authority is granted; and M6-OD-08/09/10/11 remain unsatisfied.** D-12.2 and D-12.3 remain recorded as unselected alternatives, and M1-T03's own status synchronization is an orchestrator/owner action performed in the roadmap documents, not by this package.
