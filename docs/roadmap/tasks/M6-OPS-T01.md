# M6-OPS-T01 — Global API contract and OpenAPI completion (closes the M1-T03 scope)

| Field | Value |
|---|---|
| Task ID | M6-OPS-T01 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **READY** — authorized task scope only; implementation has not started |
| Priority | HIGH |
| Complexity | **L** |
| Authorization / gate | Approved-with-amendments structure (M6-OD-02/03, 2026-12-16); `READY` for the authorized scope in §11; implementation beyond that scope requires a separate scoped assignment |
| Dependencies | Milestone approval; router/handler inventory re-verified at task start; no other owner gate for the authorized scope |

## 1. Problem

The API exposes **82** `.route()` registrations and **103** `pub async fn` route-handler functions (static count at HEAD `ada8dd3…`, re-verification required at task start), while the hand-built OpenAPI document contains **79** path-like entries; the exact coverage delta is NEEDS VERIFICATION. The nested error envelope is established, but legacy [M1-T03](M1-T03.md) records that global OpenAPI error/status expansion beyond the envelope was never completed, and M5 route-specific evidence does not close that global task. WebSocket behavior (`/ws/v1/events`, ticket issuance, replay) has no verified contract documentation.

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
- Task-start re-verification of the router/handler inventory.
- Parallel-safe with M6-OPS-T02–T06; no dependency on M6-OD-12 for the authorized scope.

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

- Contract updated in place; WS-behavior contract artifact; short evidence note for M1-T03 closure (orchestrator-owned status edit).
- Record the inventory baseline and any drift in the task evidence.

## 10. Explicit exclusions

No API behavior change, no compatibility layer, no new endpoints, no migration, no CI workflow edit, no client/Android work, no production or shared-environment access, no committed-COD or Worker Phase 2 work, and no M1-T03 status edit by the implementor.

## 11. Authorization and gate

`READY` (2026-12-16) for: detailed requirements/specification, implementation preparation, and the acceptance criteria in §6. Implementation execution requires a separate scoped assignment from the orchestrator with independent review. This task does not require M6-OD-12 to proceed; M1-T03 closure/status remains a separate orchestrator/owner action after evidence.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [M1-T03](M1-T03.md) · [TASK_INDEX.md](../TASK_INDEX.md) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (M6-OPS-T01) | Owner-approved planning pass; proposal document registered |
| 2026-12-16 | Registered **`READY`** (authorized scope) | Owner approved M6-OPS with amendments (M6-OD-02/03); exact acceptance criteria established in §6; scope is detailed requirements/specification and implementation preparation; implementation not started |
