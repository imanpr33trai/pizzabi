# M6-OPS-T05 — Deployment provenance and isolated staging rehearsal

| Field | Value |
|---|---|
| Task ID | M6-OPS-T05 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no environment execution |
| Priority | HIGH |
| Complexity | **L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **execution gated on M6-OD-07** isolated staging authorization |
| Dependencies | M6-OD-07 plus T03 (config inventory/policy), T04 (indicators for smoke checks), T06 (verification matrix), and migration-strategy input for T07 |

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

Documentation plus staging-environment operation only. Application code changes only if the rehearsal exposes a defect — then separately scoped with their own review. Until M6-OD-07 lands: provenance documentation only.

## 5. Dependencies

- M6-OD-07 (hard gate for environment execution) with an orchestrator-granted exclusive slot.
- T03/T04/T06 outputs; migration-strategy input for T07.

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

No production access or deployment; no shared environments; no real money; no environment execution before M6-OD-07; no CI workflow edits as part of this task.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) but retained the individual gate: no staging environment execution until M6-OD-07 is recorded. If staging authorization is later declined, the task is recorded BLOCKED with the precise blocker. No environment work has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-07) · [../../../infra/Dockerfile.rust](../../../infra/Dockerfile.rust) · [../../../.github/workflows/publish-rust-backend.yml](../../../.github/workflows/publish-rust-backend.yml)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); execution gated on M6-OD-07; no environment work started |
