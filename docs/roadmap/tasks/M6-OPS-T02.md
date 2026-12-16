# M6-OPS-T02 — Worker runtime reliability and supervisor contract

| Field | Value |
|---|---|
| Task ID | M6-OPS-T02 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no implementation |
| Priority | HIGH |
| Complexity | **L/XL** |
| Authorization / gate | Structure approved (M6-OD-02/03); **implementation gated on M6-OD-04** worker supervisor architecture decision; any lease-fencing migration separately gated |
| Dependencies | M6-OD-04 before implementation; T04 may consume the resulting health contract |

## 1. Problem

`pizzora-workers` spawns four loops (sequencer, dispatcher, expiry sweep, reconciler) as `JoinHandle`s with `shutdown_and_drain`, and per-loop metrics track a healthy flag, cycle/error counters, and last-beat time. Static inspection found **no** panic-detection/restart logic, no backoff policy, no required-vs-optional loop policy, no lease fencing, and fixed dispatcher concurrency. Readiness semantics under a degraded required loop are unverified.

## 2. Business and technical value

Bounded self-recovery and explicit degraded states prevent silent stalls before any production exposure, without changing the accepted single-consumer topology or introducing a second consumer authority.

## 3. Requirements

1. Explicit loop lifecycle states (e.g., STARTING / RUNNING / DEGRADED / STOPPED) with a documented state machine.
2. Heartbeat contract with explicit staleness thresholds feeding readiness.
3. Panic capture with restart and capped exponential backoff; restart-storm protection.
4. Required-vs-optional loop policy: a failed required loop degrades readiness; a failed optional loop does not.
5. Graceful shutdown/drain guarantees made explicit and tested.
6. Dispatcher concurrency made configurable with current behavior as the default.
7. Optional lease fencing only as a separate owner-gated item; if approved it requires an additive migration under the M6-OPS database-impact rules (lineage `0001`–`0012` immutable; expand-and-contract only).
8. Owner-approved design record before any implementation.

## 4. Implementation scope (post-gate)

`rust/crates/pizzora-workers/src/*` only, per the approved design; no other crates unless the design decision names them. Until M6-OD-04 lands: design/policy work only.

## 5. Dependencies

- M6-OD-04 (hard gate for implementation; migration authorization separate).
- Parallel-safe with T01/T03/T06; T04 aligns to its health contract when available.

## 6. Acceptance criteria (for the future implementation scope)

1. Owner-approved design record exists and predates implementation.
2. State machine, backoff/restart, drain, and required/optional policy implemented per the approved design; readiness reflects the policy.
3. No second consumer, migrator, or source of truth introduced; single-consumer topology preserved.
4. Hermetic gates pass (fmt/Clippy/check/workspace hermetic); optional authorized disposable live tests only with an exclusive slot.
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded).

## 7. Testing strategy

Hermetic unit tests for the state machine, backoff/restart, drain, and readiness mapping; optional authorized disposable live tests for restart/drain behavior; no shared environments.

## 8. Security considerations

No new secrets; any fencing migration additive-only with documented rollback; readiness must not leak internals; idempotency and locking invariants preserved in all loops.

## 9. Documentation requirements

Design decision record (when assigned); worker runtime notes; readiness-semantics text consumable by T04/T08.

## 10. Explicit exclusions

No implementation before M6-OD-04; no schema migration or lease-fencing change without separate authorization; no second consumer authority; no Worker Phase 2; no shared-environment or production access; no unrelated runtime redesign.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) but retained the individual gate: implementation cannot start until M6-OD-04 (worker supervisor architecture) is recorded. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-04) · [BLOCKED.md](../BLOCKED.md) (D-02 boundary)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); implementation gated on M6-OD-04; no implementation started |
