# M6-OPS-T05 — Deployment provenance and isolated staging rehearsal

| Field | Value |
|---|---|
| Task ID | M6-OPS-T05 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no environment execution |
| Priority | HIGH |
| Complexity | **L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-07 APPROVED 2026-12-20** for Full isolated rehearsal/D-07.1 resource class only, for a future exclusive rehearsal slot; no resource creation/execution now; hard T03/T04/T06/T07 inputs plus separate scoped assignment, exact resources/preflight/cleanup/ownership/exclusive slot, verification, and independent review remain gates |
| Dependencies | Approved T03 config inventory, approved T04 indicators/implementation outputs, completed T06 verification matrix, and migration-strategy input for T07; exact isolated/disposable/private staging resources named in a later scoped assignment; orchestrator-granted exclusive slot and independent review; feeds T08 |

## 1. Problem

`infra/Dockerfile.rust` pins `rust:1.88.0-bookworm` and cargo-chef `0.1.71` and enforces a committed `Cargo.lock` with `--locked`; the publish workflow supports validate/preview/release modes; but there is no recorded end-to-end provenance (image digests, exact commands, environment inventory) and no staging rehearsal evidence.

## 2. Business and technical value

A rehearsal plus provenance package is the strongest non-production evidence that a cutover would work; it is a required input to the T08 gate.

## 3. Requirements

1. Document exact build/publish commands and pinned digests for the verified HEAD.
2. Environment inventory for staging: its own PostgreSQL and Redis, separately injected secrets, Mailpit for email, sandbox payment gateway — no production access of any kind; no real money.
3. Staging smoke: health endpoints, auth flow, catalog→checkout happy path, worker loop activity, metrics scrape.
4. Rollback artifacts: previous image reference, rollback command sequence, data-compat notes.
5. CI evidence at the exact verified HEAD (workflow run identifiers).
6. Cleanup of all current-run staging resources by exact identity, verified to zero.

## 4. Implementation scope (post-gate)

Documentation plus staging-environment operation only. Application code changes only if the rehearsal exposes a defect — then separately scoped with their own review. M6-OD-07 (2026-12-20) approves the Full isolated rehearsal/D-07.1 resource class for a future exclusive rehearsal slot only; no resource creation or execution is authorized now. The later scoped assignment must name exact isolated/disposable/private resources, preflight and cleanup, ownership, and the exclusive slot, after the mandatory T03/T04/T06/T07 inputs are satisfied.

## 5. Dependencies

- M6-OD-07 is approved for the Full isolated rehearsal/D-07.1 resource class, but staging remains gated on a later scoped assignment with an orchestrator-granted exclusive slot.
- Hard predecessors remain mandatory before staging execution or `READY`: approved T03 config inventory, approved T04 indicators/implementation outputs, completed T06 verification matrix, and migration-strategy input for T07.
- The later scoped assignment must name exact isolated/disposable/private resources, preflight and cleanup, ownership, and the exclusive slot; independent review remains required.

## 6. Acceptance criteria (for the future execution scope)

1. Provenance document (digests, commands, environment inventory) complete.
2. Rehearsal report with exact commands, results, and cleanup verification to zero current-run resources.
3. Rollback artifacts exist and reference real, verified values.
4. CI exact-HEAD evidence recorded.
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded).

## 7. Testing strategy

The rehearsal is the test: record every command and result with environment identity; hermetic gates still apply to any incidental code touch; no live work without the authorized slot.

## 8. Security considerations

Staging secrets injected securely, never persisted to disk or docs; loopback/disposable resources where applicable; sandbox payments only; no production credentials, endpoints, or data.

## 9. Documentation requirements

Rehearsal report and provenance record under `docs/reviews/` when assigned; no roadmap status edits by the implementor.

## 10. Explicit exclusions

No resource creation or staging execution now; no production access or deployment; no shared environments; no real money, live payment provider, or real email; no protected-data import; no second worker family; no implicit down migration; no CI workflow edits; no environment execution before the mandatory T03/T04/T06/T07 inputs, scoped assignment, and exclusive slot; no Worker Phase 2 or committed-COD work.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) and approved **M6-OD-07 on 2026-12-20 for the Full isolated rehearsal / D-07.1 resource class only**, comprising separate disposable staging PostgreSQL/Redis/secrets, Mailpit, sandbox payment provider only, fresh migration rehearsal, exact-HEAD provenance, full smoke checks, worker-inclusive matched-generation rollback, exact-identity cleanup, and rehearsal evidence. The resource class is authorized for a future exclusive rehearsal slot only; no resource creation or execution is authorized now. The later scoped assignment must name exact isolated/disposable/private resources, preflight and cleanup, ownership, and the exclusive slot. Hard predecessors remain mandatory before staging execution or `READY`: approved T03 config inventory, approved T04 indicators/implementation outputs, completed T06 verification matrix, and migration-strategy input for T07. T05 execution also requires a separate scoped implementation assignment, an exclusive slot, and independent review. Staging remains distinct from M6-OD-09 production cutover. No environment work has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-07) · [../../../infra/Dockerfile.rust](../../../infra/Dockerfile.rust) · [../../../.github/workflows/publish-rust-backend.yml](../../../.github/workflows/publish-rust-backend.yml)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); execution gated on M6-OD-07; no environment work started |
| 2026-12-20 | Remains **`PLANNED`** — staging authorization approved | M6-OD-07 approved Full isolated rehearsal/D-07.1 for separate disposable staging PostgreSQL/Redis/secrets, Mailpit, sandbox payment provider only, fresh migration rehearsal, exact-HEAD provenance, full smoke checks, worker-inclusive matched-generation rollback, exact-identity cleanup, and rehearsal evidence; authorized for a future exclusive rehearsal slot only with no resource creation/execution now; mandatory T03/T04/T06/T07 inputs, scoped assignment, exclusive slot, and independent review remain gates; staging remains distinct from production cutover |
