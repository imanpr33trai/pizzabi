# Proposed M6-OPS Dependencies (PROPOSED, awaiting owner approval)

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` |
| Status | **APPROVED WITH AMENDMENTS 2026-12-16** (owner decisions M6-OD-02/M6-OD-03). Dependency planning was accepted with the milestone; the orchestrator retains individual gates. This document is preserved as the original planning record; registered task states live in [TASK_INDEX.md](TASK_INDEX.md) and [tasks/M6-OPS-T01.md](tasks/M6-OPS-T01.md)–[tasks/M6-OPS-T08.md](tasks/M6-OPS-T08.md). |
| Companion documents | [NEXT_MILESTONE_PROPOSAL.md](NEXT_MILESTONE_PROPOSAL.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) · [POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) · [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md) |

> **Recommendations are not authorization.** A dependency being *satisfied* does not make any task executable; the owner decision gates in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md) must also be recorded. A recommendation in [NEXT_TASK.md](NEXT_TASK.md) is never a dependency waiver.

## 1. Milestone-level prerequisites

| Prerequisite | State | Notes |
|---|---|---|
| M5 task-level completion | **Satisfied** | 17/17 COMPLETED; parent consolidation at `891748b` with hermetic 160/0/135 and serial live 118/0. |
| Broader M5 exit/owner acceptance | **NOT required** for M6-OPS tasks | It is a separate owner decision (M6-OD-01); M6-OPS readiness work can proceed under milestone approval even while that decision stays open, and the T08 gate records its state rather than assuming it. |
| M6-OPS milestone approval | **Missing — required** | Owner decision M6-OD-02; creates roadmap entries (orchestrator-owned status edits). |
| Per-task scope approval | **Missing — required** | Owner decision M6-OD-03. |
| Baseline re-verification at task start | Required each time | Re-check repository root, branch, HEAD, status, worktrees, and concurrent ownership before any work. |
| No open blocker blocks planning | **Satisfied** | [BLOCKED.md](BLOCKED.md) gates concern execution (live slots, shared environments, Phase 2), not the creation of this proposal. |

## 2. Task dependency graph

```
                    M6-OD-02 (milestone approval)
                     ┌────────────┴─────────────┐
              T01 OpenAPI                  T06 verification matrix
                     │                            │
   M6-OD-04 ── T02 supervisor ┐                    │
   M6-OD-05 ── T03 security ──┼──► T05 provenance + staging ◄── M6-OD-07
   M6-OD-06 ── T04 observab. ─┘        │                (exclusive slot)
        ▲         (T04 ▻ T02 contract) │                    │
        └──────────────────────────────┘                    │
   M6-OD-08 ── T07 UD-06 evidence (BLOCKED) ────────────────┤
                                                            ▼
                          T01+T02+T03+T04+T05+T06+T07 (or accepted limits)
                                                            │
                                     M6-OD-09 (cutover boundary) ──► T08 gate (BLOCKED)
```

### 2.1 Dependency table

| Task | Depends on (hard) | Depends on (soft/alignment) | Parallel-safe with |
|---|---|---|---|
| T01 | Milestone approval; **M6-OD-13 (W-C HYBRID) and M6-OD-14 (in-place extension) approved 2026-12-17**; implementation execution requires the orchestrator's separate scoped assignment, independent review, and the full lifecycle | — | T02, T03, T04, T06 |
| T02 | Milestone approval; **M6-OD-04 owner architecture approval before implementation** | T04 aligns to its health contract | T01, T03, T04, T06 |
| T03 | Milestone approval; M6-OD-05 policy decision | Feeds T05 inventory | T01, T02, T04, T06 |
| T04 | Milestone approval; M6-OD-06 thresholds | T02 health contract (worker indicators) | T01, T02, T03, T06 |
| T05 | T03, T04, T06 complete; migration-strategy input; **M6-OD-07 staging authorization + exclusive slot** | T01/T02 outputs improve smoke coverage | T07 (and T08 only after) |
| T06 | Milestone approval; M6-OD-03 residual scoping | Feeds T05/T08 | T01, T02, T03, T04 |
| T07 | **M6-OD-08 owner/DBA attestation action (BLOCKED)** | Migration strategy from T02 fencing decision if any | T01–T06 (read-only) |
| T08 | T01–T07 complete **or** limitations explicitly owner-accepted; **M6-OD-09 cutover boundary (BLOCKED)** | — | Nothing (final) |

## 3. Environment dependencies

| Need | Applies to | Requirements |
|---|---|---|
| Loopback-only disposable PostgreSQL + Redis | T02 (optional live), T06 (authorized gaps), T05 (staging stack is separate) | Current owner authorization **and** an orchestrator-granted exclusive slot per run; fresh `pizzora_it_%` fixtures; serial `--test-threads=1`; preflight identity/ownership checks; exact-name cleanup verified to zero current-run resources; never production or a production clone. Historical M5 environment identity (PG 18.7 loopback) is a recipe, **not** standing authorization. |
| Isolated staging environment | T05 | Own PostgreSQL/Redis/secrets, Mailpit, sandbox payment gateway; no production access; no real money; cleanup verified. |
| CI at exact HEAD | T05 | Workflow run evidence for the verified HEAD; no workflow edits proposed in M6-OPS scope. |
| Cargo build serialization | All Rust work | Serialize commands contending for `rust/target`; no concurrent conflicting builds. |
| Shared Git state | All | Verify branch/HEAD/status/worktrees before each task; implementors do not commit or push shared branches. |

## 4. Authorization dependencies (owner gates)

| Gate | Decision ID | Blocks |
|---|---|---|
| Milestone approval + roadmap registration | M6-OD-02 | All tasks |
| Task-scope approval (including residual verification dimensions) | M6-OD-03 | T02–T06 specifics |
| Worker supervisor architecture (+ any fencing migration) | M6-OD-04 | T02 implementation; any new migration |
| Security/config policy (CORS, `/metrics`, limits, bootstrap) | M6-OD-05 | T03 behavior changes |
| Observability thresholds/alert policy | M6-OD-06 | T04 thresholds |
| Staging environment authorization | M6-OD-07 | T05 execution |
| UD-06 owner/DBA attestation | M6-OD-08 | T07 (task is BLOCKED until action) |
| Cutover authorization boundary | M6-OD-09 | T08 (task is BLOCKED until boundary set) |
| Committed-COD contract | M6-OD-10 | Excluded from all tasks; only shapes T06 excluded rows |
| Worker Expiry Phase 2 | M6-OD-11 | Excluded; separate future authorization (D-02 stands) |
| M1-T03 prioritization/absorption | M6-OD-12 | How T01 closure maps back to M1-T03 |
| T01 WebSocket contract representation | M6-OD-13 | **APPROVED 2026-12-17 (W-C HYBRID)** — was the T01 implementation gate; T01 still requires a separate scoped assignment with independent review and the full lifecycle |
| T01 OpenAPI implementation strategy/artifact scope | M6-OD-14 | **APPROVED 2026-12-17 (in-place extension)** — was the T01 implementation gate; bounded internal refactoring only when necessary, no generator without concrete technical evidence, parity verification against the accepted 82-route / 103-operation baseline |

## 5. What is explicitly NOT a dependency

- **Broader M5 exit acceptance (M6-OD-01)** does not gate T01–T06; T08 records its state.
- **Ktor retirement** — not a dependency and not in scope.
- **Committed-COD decision** — does not block any proposed task; it only determines excluded matrix rows in T06.
- **Worker Phase 2** — remains unauthorized and is not a dependency of anything here.
- **A quote table, quote-required checkout, durable server undo, or new mutation routes** — recorded as unauthorized gates in [NEXT_TASK.md](NEXT_TASK.md); nothing here depends on or proposes them.

## 6. Blocking conditions and fallbacks

| Condition | Action |
|---|---|
| Owner declines milestone approval | All tasks remain PROPOSED; no roadmap change beyond preserving these planning documents. |
| Staging authorization declined | T05 recorded BLOCKED with the precise blocker; T08 marks provenance/rehearsal as an open limitation. |
| Owner/DBA does not act on UD-06 | T07 stays BLOCKED; T08 records attestation as an open limitation (NO-GO input). |
| T02 architecture not approved | T02 stays design-only or BLOCKED; T04 falls back to existing last-beat metrics; T08 records the gap. |
| Live slot unavailable | Live portions are BLOCKED BY ENVIRONMENT; hermetic work continues; no slot improvisation. |
| Conflicting concurrent assignment | Stop, preserve evidence, report the conflict to the orchestrator; never resolve by inference. |
