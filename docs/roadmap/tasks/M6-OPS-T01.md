# M6-OPS-T01 — Global API contract and OpenAPI completion (closes the M1-T03 scope)

| Field | Value |
|---|---|
| Task ID | M6-OPS-T01 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **READY** — both implementation gates satisfied (M6-OD-13/14 approved 2026-12-17); `READY` does not start work: implementation requires the orchestrator's separate explicit scoped assignment, independent review, and the full lifecycle |
| Priority | HIGH |
| Complexity | **L** |
| Authorization / gate | Preparation authorized under approved-with-amendments structure (M6-OD-02/03, 2026-12-16) and complete; independently accepted as-is 2026-12-17. Implementation gates **M6-OD-13 (W-C HYBRID)** and **M6-OD-14 (IN-PLACE EXTENSION)** are **APPROVED (2026-12-17)**; implementation execution still requires a separate scoped assignment with independent review and the full verification lifecycle |
| Dependencies | Milestone approval; router/handler inventory re-verified at task start (satisfied in the preparation report); M6-OD-13 and M6-OD-14 satisfied 2026-12-17; separate scoped implementation assignment |

## 1. Problem

The API exposes **82** `.route()` registrations, **82** unique paths, and **103** explicit method registrations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7), while the route modules define **103** `pub async fn` handlers with **0** undefined, unrouted, or duplicate references. The hand-built OpenAPI document contains **79** strict path keys and **99** strict operations (GET 38, POST 39, PATCH 12, PUT 4, DELETE 6), for parity of **99/103**. The four missing operations are the three wholly missing paths: `PATCH`+`DELETE /api/v1/me/addresses/{id}`, `POST /api/v1/orders/{id}/reorder`, and `PATCH /api/v1/owner/staff/{userId}`. The nested error envelope is established, but legacy [M1-T03](M1-T03.md) records that global OpenAPI error/status expansion beyond the envelope was never completed, and M5 route-specific evidence does not close that global task. WebSocket behavior (`/ws/v1/events`, ticket issuance, replay) has no verified contract documentation. The verified detail-gap baseline and R01–R82 method/path/auth matrix are in the preparation report linked below.

## 2. Business and technical value

A complete machine-readable contract is a cutover-review artifact, lets clients integrate without reading source, removes the oldest open roadmap item's ambiguity, and gives the M6-OPS-T08 gate a verifiable contract-completeness input.

## 3. Requirements

1. Re-verify the current router/handler inventory at task start (route paths, methods, handler functions) and record it as the work baseline.
2. Document every registered route with: HTTP method(s), full path, auth requirement, permission marking, request schema, response schema (success and error), and every applicable status code.
3. Enumerate the nested error envelope per route: error code, HTTP status, message shape, and any operation-specific detail fields.
4. Mark authentication and authorization requirements per route (public vs bearer; required permission where applicable), consistent with implemented middleware/RBAC — documentation of existing behavior only.
5. Document WebSocket behavior: connection, ticket authentication, message envelope, and replay semantics — as an OpenAPI 3.1 descriptive extension or a supplementary contract document (owner selects the form; record the choice).
6. Provide an automated router-vs-contract parity check so coverage is machine-verified, not asserted.

## 4. Implementation scope

- `rust/crates/pizzora-api/src/openapi.rs` (generator-based approach only after a documented owner decision).
- New hermetic parity test under `rust/crates/pizzora-api/tests/`.
- Contract documentation artifacts as required by §9.
- No route, handler, middleware, DTO, or behavior changes.

## 5. Dependencies

- Milestone approval (satisfied 2026-12-16).
- Task-start re-verification of the router/handler inventory: satisfied and independently verified in the preparation report.
- M6-OD-13 (WebSocket contract representation) before implementation — **satisfied 2026-12-17**: W-C HYBRID approved (OpenAPI 3.1 descriptive extensions plus a supplementary WebSocket contract document with consistent references between them).
- M6-OD-14 (OpenAPI implementation strategy/artifact scope) before implementation — **satisfied 2026-12-17**: in-place extension of `openapi.rs` approved, with bounded internal refactoring only when necessary for correctness/maintainability, no generator unless concrete technical evidence is presented, documented artifact locations/ownership, preserved route/operation behavior, and parity verification against the accepted 82-route / 103-operation baseline.
- A separate scoped implementation assignment and independent review.
- Parallel-safe with M6-OPS-T02–T06; no dependency on M6-OD-12 for the authorized preparation scope.

## 6. Exact acceptance criteria

1. **Inventory re-verified:** task-start record of actual `.route()` registrations (paths × methods) and handler-function count at the working HEAD; any drift from the 82/103/79 baseline is documented before work proceeds.
2. **Full method/path coverage:** an automated parity check proves every registered route path+method appears in the contract document; the check runs hermetically and passes.
3. **Error/status enumeration:** every documented route lists its nested error envelope (codes + statuses) and response schemas; sampled spot-checks against handler implementations match.
4. **Schemas:** request and response schemas exist for every documented route; no placeholder-only entries.
5. **Auth/permission marking:** every route is marked public vs authenticated, with required permissions where the implementation enforces them.
6. **WebSocket behavior documented:** connection, ticket auth, envelope, and replay are documented in the owner-selected form; the choice is recorded.
7. **No compatibility layer and no behavior change:** `git diff` of the implementation shows no runtime behavior change; no new endpoints; no client compatibility shim.
8. **Gates:** `cargo fmt --all -- --check`, workspace Clippy with `-D warnings`, `cargo check --workspace --all-features --locked`, and the hermetic workspace suite all pass at the final HEAD.
9. **Independent review:** independent reviewer returns ACCEPT (or ACCEPT WITH LIMITATIONS with recorded limitations) on the scoped diff and evidence.
10. **M1-T03 closure evidence:** closure-evidence note prepared for the orchestrator; M1-T03 status change remains an orchestrator/owner action, not performed by this task.

## 7. Testing strategy

- New hermetic router-vs-document parity test (no live services).
- Standard hermetic gates per §6.8; no live database required for the authorized scope; any live run is out of this scope without a separate exclusive slot.

## 8. Security considerations

- Document auth schemes and public-vs-authenticated routes only; no secrets, tokens, connection strings, or internal addresses in any artifact.
- Keep `/metrics` documentation aligned with the M6-OPS-T03 policy decision (which remains gated).
- Documentation must not weaken or bypass authentication/authorization boundaries; it describes them.

## 9. Documentation requirements

- Contract updated in place — confirmed by M6-OD-14 (2026-12-17); WS-behavior contract artifacts in the W-C HYBRID form selected by M6-OD-13 (2026-12-17): OpenAPI 3.1 descriptive extensions plus a supplementary WebSocket contract document with consistent references between them; short evidence note for M1-T03 closure (orchestrator-owned status edit).
- Record the inventory baseline and any drift in the task evidence.
- Completed preparation evidence: [M6_OPS_T01_IMPLEMENTATION_PREPARATION.md](../../reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md), independently accepted as-is in [M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md](../../reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md). The reviewer's initial trailing-whitespace P3 was withdrawn as a tooling false positive; no correction was made and no-op re-review was **ACCEPT**.

## 10. Explicit exclusions

No API behavior change, no compatibility layer, no new endpoints, no migration, no CI workflow edit, no client/Android work, no production or shared-environment access, no committed-COD or Worker Phase 2 work, and no M1-T03 status edit by the implementor.

## 11. Authorization and gate

Preparation authorization (2026-12-16) covered detailed requirements/specification, implementation preparation, and the acceptance criteria in §6; that scope is complete. The resulting preparation report was independently accepted as-is on 2026-12-17, including no-op re-review after withdrawal of the reviewer's trailing-whitespace false positive.

Current status is `READY` (2026-12-17): both implementation gates are satisfied — **M6-OD-13 APPROVED (W-C HYBRID)** and **M6-OD-14 APPROVED (IN-PLACE EXTENSION)**, both recorded in [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) with their scope restrictions (T01 implementation strategy only; no unrelated API behavior changes, unauthorized route changes, production/shared-environment operations, schema changes, unrelated refactoring, or implementation without a separate explicit task assignment; independent review and the full verification lifecycle mandatory). `READY` still does not start work: implementation requires the orchestrator's separate explicit scoped assignment, independent review, and the full lifecycle. This task did not and does not require M6-OD-12; M1-T03 closure/status remains a separate orchestrator/owner action after implementation evidence. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [M1-T03](M1-T03.md) · [TASK_INDEX.md](../TASK_INDEX.md) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) · [Preparation report](../../reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md) · [Preparation independent review](../../reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (M6-OPS-T01) | Owner-approved planning pass; proposal document registered |
| 2026-12-16 | Registered **`READY`** (authorized scope) | Owner approved M6-OPS with amendments (M6-OD-02/03); exact acceptance criteria established in §6; scope is detailed requirements/specification and implementation preparation; implementation not started |
| 2026-12-17 | Preparation scope completed; transitioned **`READY` → `PLANNED`** | The preparation report (82/82 route call sites and unique paths; 103 method registrations; 103 handlers; 79 strict OpenAPI paths; 99 operations; parity 99/103; R01–R82 matrix) was independently accepted as-is at [M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md](../../reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md). The original trailing-whitespace P3 was withdrawn as a tooling false positive, no correction was made, and no-op re-review was **ACCEPT**. Implementation remains gated on M6-OD-13/M6-OD-14 and a separate scoped assignment |
| 2026-12-17 | Transitioned **`PLANNED` → `READY`** (implementation execution) | Owner approved **M6-OD-13 (W-C HYBRID)** and **M6-OD-14 (IN-PLACE EXTENSION)** on 2026-12-17, satisfying both T01 implementation gates; both decisions are recorded in [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) with their T01-only scope restrictions. `READY` does not start work: implementation requires the orchestrator's separate explicit scoped assignment, independent review, and the full lifecycle. Preparation evidence and all inventory facts unchanged; no implementation started |
