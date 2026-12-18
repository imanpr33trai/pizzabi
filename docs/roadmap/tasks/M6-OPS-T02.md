# M6-OPS-T02 — Worker runtime reliability and supervisor contract

| Field | Value |
|---|---|
| Task ID | M6-OPS-T02 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — M6-OD-04 architecture approved; no implementation assignment |
| Priority | HIGH |
| Complexity | **L/XL** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-04 bounded supervisor architecture APPROVED 2026-12-18**; implementation still requires a separate scoped assignment; no fencing or migration authorized |
| Dependencies | M6-OD-04 design gate satisfied; separate implementation assignment and exact file ownership required; T04 may consume the resulting health contract with serialized shared-file ownership |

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

The approved [M6-OD-04 design](../decisions/M6-OD-04_WORKER_RELIABILITY.md) names `rust/crates/pizzora-config/src/lib.rs` and bounded `rust/crates/pizzora-workers` source/test areas. No implementation is authorized until a separate scoped assignment establishes exact exclusive ownership, including serialized T02/T04 ownership of shared worker `metrics.rs` and `http.rs`. No other crate, schema, migration, fencing, or environment scope is authorized.

## 5. Dependencies

- M6-OD-04 bounded supervisor design approved 2026-12-18; a separate scoped implementation assignment remains mandatory, and migration/fencing authorization remains separate.
- Parallel-safe with T01/T03/T06 only for genuinely disjoint work; T04 aligns to the health contract when available and shares worker `metrics.rs`/`http.rs` only through exclusive serialized assignments.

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

No implementation without a separate scoped assignment following the approved M6-OD-04 design; no schema migration or lease-fencing change without separate authorization; no second consumer authority; no Worker Phase 2; no shared-environment or production access; no unrelated runtime redesign.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) and approved the M6-OD-04 bounded supervisor architecture on 2026-12-18. That decision approves design policy only; implementation cannot start until a separate scoped assignment establishes exact files, exclusive ownership, verification, and independent review. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-04) · [BLOCKED.md](../BLOCKED.md) (D-02 boundary)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); implementation gated on M6-OD-04; no implementation started |
| 2026-12-18 | **`PLANNED` — unchanged** | [M6-OD-04 bounded supervisor architecture approved](../decisions/M6-OD-04_WORKER_RELIABILITY.md); design gate satisfied, but no implementation begins without a separate scoped assignment; no fencing, migration, or environment access authorized |
