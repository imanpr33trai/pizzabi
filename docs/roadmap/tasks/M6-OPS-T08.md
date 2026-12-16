# M6-OPS-T08 — Controlled production cutover readiness gate

| Field | Value |
|---|---|
| Task ID | M6-OPS-T08 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **BLOCKED** — on M6-OD-09 |
| Priority | HIGH |
| Complexity | **M** |
| Authorization / gate | Structure approved (M6-OD-02/03); **blocked on M6-OD-09** cutover authorization boundary |
| Dependencies | T01–T07 complete **or** their limitations explicitly owner-accepted; M6-OD-09 |

## 1. Problem

No consolidated go/no-go readiness package exists. Production cutover/deployment **execution** is explicitly out of M6-OPS scope; this task only assembles the decision package.

## 2. Business and technical value

Gives the owner a single, evidence-linked basis to grant or deny cutover, with open limitations visible instead of absorbed.

## 3. Requirements

1. Assemble the readiness package from T01–T07 outputs: contract completeness, supervisor contract, security closure, observability, provenance/rehearsal, verification matrix, UD-06 attestation.
2. Go/no-go checklist with every open limitation listed explicitly, including any ACCEPT WITH LIMITATIONS carry-overs and the broader-M5-acceptance state (M6-OD-01).
3. Present the package for owner decision; record the outcome and any conditions.
4. **No production action is performed by this task.** Execution, if approved, is a separate owner-authorized future milestone under the M6-OD-09 boundary.

## 4. Implementation scope

Documentation/assembly only.

## 5. Dependencies

- M6-OD-09 (cutover authorization boundary) — the gate cannot be finalized without it.
- T01–T07 (or explicitly accepted limitations). If any input is BLOCKED and its limitation is not accepted, the gate is recorded **NO-GO (incomplete inputs)** rather than improvised.

## 6. Acceptance criteria

1. Readiness package complete with citations to each input artifact.
2. Go/no-go recommendation recorded with explicit open limitations.
3. Owner decision recorded (or the gate remains open, visibly).
4. Document validation passes; no secrets in the package.
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded) for the package itself.

## 7. Testing strategy

NOT EXECUTED — documentation/assembly only; document validation applies.

## 8. Security considerations

The package contains no secrets; access boundaries and the execution-exclusion statement are explicit; the approved M6-OPS milestone is not a production deployment authorization.

## 9. Documentation requirements

Readiness package under `docs/reviews/` when assigned; explicit statement that M6-OPS performs no cutover.

## 10. Explicit exclusions

No production deployment, cutover execution, data migration, DNS/traffic change, or any production-side action by this task; those require the M6-OD-09 boundary and a separately authorized future milestone.

## 11. Authorization and gate

**BLOCKED** on M6-OD-09 (cutover authorization boundary). The owner approved the task as structure (M6-OD-02/03, 2026-12-16); the gate itself remains open.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-01, M6-OD-09) · [BLOCKED.md](../BLOCKED.md) · [../../RUST_PORT_ARCHITECTURE.md](../../RUST_PORT_ARCHITECTURE.md) ("Production authorization: None")

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (BLOCKED classification) | Owner-approved planning pass |
| 2026-12-16 | Registered **`BLOCKED`** | Approved as structure (M6-OD-02/03); remains blocked on M6-OD-09 cutover authorization boundary |
