# M6-OPS-T07 — Migration/runbook/UD-06 readiness evidence

| Field | Value |
|---|---|
| Task ID | M6-OPS-T07 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **BLOCKED** — on M6-OD-08 |
| Priority | HIGH |
| Complexity | **S** |
| Authorization / gate | Structure approved (M6-OD-02/03); **blocked on M6-OD-08** UD-06 owner/DBA evidence/declaration |
| Dependencies | M6-OD-08; informs T08 |

## 1. Problem

UD-06 shared-environment migration history remains unattested ([M1-T07](M1-T07.md) BLOCKED; [BLOCKED.md](../BLOCKED.md) UD-06). Agents must never access shared environments, so the attestation can only be produced by the owner/DBA.

## 2. Business and technical value

Closes the last migration-lineage attestation the cutover gate needs.

## 3. Requirements

1. Compile the attestation request package: lineage `0001`–`0012`, the environments in question, and a concrete evidence checklist.
2. Record returned evidence or an explicit owner/DBA accepted declaration with provenance and date.
3. No shared-environment access by any agent; no migration execution anywhere shared.

## 4. Implementation scope

Documentation/evidence only. No code, no environment access, no migration commands.

## 5. Dependencies

- M6-OD-08 (owner/DBA action) — the task cannot proceed without it.
- Output feeds T08.

## 6. Acceptance criteria

1. Attestation package delivered to the owner/DBA.
2. Returned evidence or explicit declaration recorded with provenance and date.
3. Closure evidence for M1-T07 prepared for the orchestrator (status edit remains orchestrator/owner-owned).
4. Document validation passes (structure, links, no secrets).
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded) for the package.

## 7. Testing strategy

NOT EXECUTED — documentation/evidence only; document validation applies.

## 8. Security considerations

No credentials; no environment access; nothing beyond what existing records already publish.

## 9. Documentation requirements

Attestation package and record; historical M1-T07 evidence preserved by citation.

## 10. Explicit exclusions

No shared-environment access or migration by agents; no production work; no code changes.

## 11. Authorization and gate

**BLOCKED** on M6-OD-08 (UD-06 owner/DBA evidence or accepted declaration). The owner approved the task as structure (M6-OD-02/03, 2026-12-16); the gate itself remains open and is not closable by any agent.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [M1-T07](M1-T07.md) · [BLOCKED.md](../BLOCKED.md) (UD-06) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-08)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (BLOCKED classification) | Owner-approved planning pass |
| 2026-12-16 | Registered **`BLOCKED`** | Approved as structure (M6-OD-02/03); remains blocked on M6-OD-08 UD-06 owner/DBA evidence/declaration |
