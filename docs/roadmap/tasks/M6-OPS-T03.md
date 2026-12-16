# M6-OPS-T03 — Security and configuration hardening closure

| Field | Value |
|---|---|
| Task ID | M6-OPS-T03 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no implementation |
| Priority | HIGH |
| Complexity | **M/L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **behavior changes gated on M6-OD-05** security/config policy decision |
| Dependencies | M6-OD-05 for policy-driven behavior changes; parallel with T02/T04; feeds T05 config inventory |

## 1. Problem

Strong pieces already exist — fail-fast config errors, zeroized secrets, a disallowed production JWT secret list, security headers, rate limiting, body-size limits, correlation IDs — but the router also uses `CorsLayer::allow_origin(Any)`, the `/metrics` exposure policy is not documented as verified, bootstrap-owner behavior and SMTP/config fail-fast coverage are not evidenced at policy level, and there is no consolidated configuration inventory.

## 2. Business and technical value

Closes known policy-level exposure questions before any production decision and produces the configuration inventory the T08 cutover gate needs.

## 3. Requirements

1. Owner-approved CORS origin policy replacing `allow_origin(Any)` per environment (production profile explicit; development posture may differ).
2. `/metrics` access/exposure policy decision and implementation (binding, auth or network restriction).
3. Bootstrap-owner behavior verified and documented (idempotency, production gating, secret handling).
4. SMTP and remaining configuration fail-fast verification with redaction tests.
5. Consolidated configuration inventory: variable, purpose, required-in-production, redaction status — without printing values.

## 4. Implementation scope (post-gate)

`rust/crates/pizzora-api/src/router.rs`, `middleware.rs`, `state.rs`, `rust/crates/pizzora-config/src/*`, plus the inventory document. Behavior changes only within the owner-approved policy. Until M6-OD-05 lands: review/inventory work only.

## 5. Dependencies

- M6-OD-05 (hard gate for behavior changes).
- Parallel-safe with T02/T04/T06; T05 consumes the inventory.

## 6. Acceptance criteria (for the future implementation scope)

1. Approved policy recorded; CORS no longer `Any` in the production profile per that policy.
2. `/metrics` policy implemented and tested.
3. Redaction and fail-fast tests pass; inventory complete with no secret values.
4. Hermetic gates pass (fmt/Clippy/check/workspace hermetic).
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded), including client-compatibility impact analysis for any behavior change.

## 7. Testing strategy

Hermetic unit tests for CORS behavior, redaction, and fail-fast parsing; workspace gates.

## 8. Security considerations

No weakening of authentication/authorization or validation; compatibility impact for permissive-CORS clients is part of the owner decision; no secret values in code, tests, or documents.

## 9. Documentation requirements

Policy record and configuration inventory; API-compatibility note if any client-visible behavior changes.

## 10. Explicit exclusions

No behavior change before M6-OD-05; no auth-model change; no new migration; no production or shared-environment access; no committed-COD or Worker Phase 2 work.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) but retained the individual gate: behavior changes cannot start until M6-OD-05 (security/config policy) is recorded. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-05)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); gated on M6-OD-05; no implementation started |
