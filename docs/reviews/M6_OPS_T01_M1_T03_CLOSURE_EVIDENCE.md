# M6-OPS-T01 — M1-T03 Closure Evidence Note

| Field | Value |
|---|---|
| Date | 2026-12-17 |
| Purpose | Required closure-evidence note for [M6-OPS-T01](../roadmap/tasks/M6-OPS-T01.md) acceptance criterion §6.10, linking completed implementation evidence to legacy [M1-T03](../roadmap/tasks/M1-T03.md) |
| Integration commit | `8540b5ddca7054eb3968d2197871821687489a38` — `feat(api): complete global OpenAPI contract` |
| Status of M1-T03 | **PLANNED — unchanged.** This note records evidence only; it does not close M1-T03 and does not edit it |

## 1. Statement

M6-OPS-T01 implementation evidence is **complete and independently accepted**. The contract now covers the **global 82-route / 103-operation surface** with method/path parity **103/103** — the four previously missing operations were added. M1-T03's historical scope — *full OpenAPI error/status expansion beyond the recorded nested envelope across the global route surface* — is **satisfied by this evidence**. **M1-T03's status remains `PLANNED` because M6-OD-12 (absorption/closure disposition) remains AWAITING OWNER**; no closure of M1-T03 is claimed or recorded here, and M1-T03 was not edited.

## 2. Evidence mapping

| T01 acceptance criterion (§6) | Evidence |
|---|---|
| 1. Inventory re-verified | [Preparation report](M6_OPS_T01_IMPLEMENTATION_PREPARATION.md): 82 route call sites / unique paths, 103 method registrations, 103 handlers; independently accepted as-is |
| 2. Full method/path coverage | Parity 103/103 at `8540b5d` (82 paths / 103 operations); test `m6ops_t01_p01_router_inventory_and_openapi_path_method_parity` |
| 3. Error/status enumeration | Test `m6ops_t01_p05_error_envelope_status_and_code_completeness` |
| 4. Schemas | Test `m6ops_t01_p04_request_response_and_parameter_completeness` |
| 5. Auth/permission marking | Test `m6ops_t01_p03_auth_and_permission_marking_matches_source_facts`; R01–R82 matrix in the preparation report |
| 6. WebSocket behavior documented | W-C HYBRID per M6-OD-13: `x-pizzora-websocket` extensions in `openapi.rs` plus [M6_OPS_T01_WEBSOCKET_CONTRACT.md](../M6_OPS_T01_WEBSOCKET_CONTRACT.md) with consistent references; test `m6ops_t01_p07_websocket_lifecycle_contract` |
| 7. No compatibility layer / no behavior change | Test `m6ops_t01_p08_no_runtime_route_or_handler_drift`; route/operation behavior preserved per M6-OD-14 |
| 8. Gates | fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **168 passed / 0 failed / 135 ignored** at `8540b5d` — the 135 ignored tests were not passing and were not executed |
| 9. Independent review | **ACCEPT** ([M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md](M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)); re-review **ACCEPT** after the non-blocking ignored-count correction (implementation report corrected from 121 to 135) |
| Parity suite | M6OPS-T01-P01..P08, 8 passed / 0 failed (`rust/crates/pizzora-api/tests/m6_ops_t01_openapi_contract.rs`) |

## 3. M1-T03 disposition

- M1-T03's recorded gap — *global OpenAPI error/status expansion beyond the envelope not done* — is resolved **as evidence** by the completed T01 implementation: every registered route now carries method/path/auth/schema/error-status documentation in the contract, verified by the P01–P08 parity suite and independently reviewed **ACCEPT**.
- M1-T03 remains `PLANNED` in [TASK_INDEX.md](../roadmap/TASK_INDEX.md) and [M1-T03](../roadmap/tasks/M1-T03.md) because **M6-OD-12** (absorption/closure disposition) remains **AWAITING OWNER**. Per M6-OD-12's recorded options, closure by reference to T01 is owner option (a); it has not been granted.
- The status change for M1-T03 (if the owner grants absorption/closure) remains an **orchestrator/owner action**; this note neither performs nor requests it implicitly.

## 4. Boundaries

- No production-readiness claim is made by this note or by T01's completion.
- All execution figures are historical citations from the implementation evidence and its independent review; no test was executed to write this note.
- M6-OD-14 restrictions held: in-place `openapi.rs` extension, no generator, preserved route/operation behavior; M6-OD-13 W-C HYBRID artifacts are as approved.
