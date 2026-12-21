# M6-OPS-T07 — Migration/runbook/UD-06 readiness evidence

| Field | Value |
|---|---|
| Task ID | M6-OPS-T07 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **READY** — strictly for documentation/evidence-package preparation (M6-OD-08 option a, 2026-12-21); cannot complete until owner/DBA evidence or an explicit accepted declaration is returned and the package passes independent review |
| Priority | HIGH |
| Complexity | **S** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-08 APPROVED 2026-12-21 for the Owner/DBA review path (option a)** — `READY` strictly for documentation/evidence-package preparation; completion requires returned owner/DBA evidence or an explicit accepted declaration plus independent review; no shared-environment access, migration, code, or environment work |
| Dependencies | M6-OD-08 approved (option a, 2026-12-21): owner/DBA evidence or an explicit accepted declaration remains required before completion; informs T08 |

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

- M6-OD-08 is **APPROVED (2026-12-21) for the Owner/DBA review path (option a)**: attestation-package preparation may proceed as documentation/evidence only; the task cannot complete until the owner/DBA evidence or an explicit accepted declaration is returned.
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

**READY** (2026-12-21) strictly for documentation/evidence-package preparation after **M6-OD-08 was APPROVED for the Owner/DBA review path (option a)**. The owner approved the task as structure (M6-OD-02/03, 2026-12-16); the owner's 2026-12-21 M6-OD-08 decision authorizes compiling the attestation request package (lineage `0001`–`0012`, the environments in question, and a concrete evidence checklist) and delivering it to the owner/DBA, who will return evidence or an explicit accepted declaration. **The task cannot complete until that evidence or declaration is returned and the package passes independent review.** No shared-environment access, migration, code, or environment work is authorized: agents never access shared environments, and the attestation itself remains producible only by the owner/DBA. [M1-T07](M1-T07.md) remains `BLOCKED`; no closure, shared access, migration, or production work is authorized for it.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [M1-T07](M1-T07.md) · [BLOCKED.md](../BLOCKED.md) (UD-06) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-08)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (BLOCKED classification) | Owner-approved planning pass |
| 2026-12-16 | Registered **`BLOCKED`** | Approved as structure (M6-OD-02/03); remains blocked on M6-OD-08 UD-06 owner/DBA evidence/declaration |
| 2026-12-21 | `BLOCKED` → **`READY`** (limited scope) | M6-OD-08 APPROVED for the Owner/DBA review path (option a): attestation-package preparation authorized strictly as documentation/evidence only; completion still requires returned owner/DBA evidence or an explicit accepted declaration plus independent review; no shared-environment access, migration, code, or environment work; M1-T07 remains `BLOCKED` |
