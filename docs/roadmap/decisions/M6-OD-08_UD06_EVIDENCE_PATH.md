# M6-OD-08 — UD-06 Shared-Environment Evidence Path Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-08** |
| Status | **APPROVED — OWNER/DBA REVIEW PATH (owner, 2026-12-21): option (a) selected.** T07 is authorized to become `READY` only for documentation/evidence-package preparation; it **cannot complete** until the owner/DBA returns evidence or an explicit accepted declaration. **M1-T07 remains `BLOCKED`**, and **no shared-environment migration is authorized or executed by any agent** |
| Owner disposition | Recorded 2026-12-21: **M6-OD-08 APPROVED for the Owner/DBA review path (option a)**. The out-of-scope declaration (option b) and leave-open (option c) alternatives remain **unselected** |
| Related tasks | [M6-OPS-T07](../tasks/M6-OPS-T07.md) — Migration/runbook/UD-06 readiness evidence · [M1-T07](../tasks/M1-T07.md) — Resolve database ownership and migration decisions (`BLOCKED`) · informs [M6-OPS-T08](../tasks/M6-OPS-T08.md) (still gated) |
| Baseline | Branch `rust-m4-auth`, HEAD `f5431f1e3a29c7e2082cec81611871d3c844d7b5` |
| Grounding | [BLOCKED.md](../BLOCKED.md) UD-06 (OPEN — shared environments off limits); [M1-T07](../tasks/M1-T07.md); current [M6-OPS-T07](../tasks/M6-OPS-T07.md) requirements; architecture migration rules (single SQLx migrator, advisory lock `884210001`, boundary rules B-1/B-2, §9.3/§13 rollback boundaries); M2's owner-authorized disposable evidence (`RUST_PORT_M2_REPORT.md`, disposable PG 18.6) which **did not collect or settle shared-environment history** |
| Status-sync note | This package records the owner authorization only. **The T07 status transition and any M1-T07/registry synchronization are separate orchestrator actions** — no task status was edited by this package |

> This package records an approved evidence-path decision. It grants **no shared-environment access, no migration execution, no production work, no code change, and no credential handling**, and it confers **no production-readiness or production-cutover authority**. **T08 remains gated and M6-OD-09 remains separate.**

## 1. Problem statement

**UD-06 shared-environment migration history remains unattested** ([BLOCKED.md](../BLOCKED.md) UD-06, status OPEN — shared environments off limits). [M1-T07](../tasks/M1-T07.md) has been `BLOCKED` on exactly this remainder since its lineage/ownership portion was resolved: the accepted SQLx lineage and sole-migrator ownership are settled for disposable environments, but the **history of migrations previously applied to shared environments** (Ktor-era and any other) was never collected or attested. M2's owner-authorized disposable test round **explicitly did not collect or settle this factual question** — its evidence proves the disposable path, not the shared environments. Because agents must **never** access shared environments, only the **owner/DBA** can produce this attestation. [M6-OPS-T07](../tasks/M6-OPS-T07.md) was structured to compile the attestation request package but remained **`BLOCKED` on M6-OD-08**, which is the decision this package now records.

## 2. Options and trade-offs

### D-08.1 Owner/DBA review path — **SELECTED (option a)**

| Aspect | Content |
|---|---|
| **Mechanism** | The owner/DBA reviews a compiled attestation request package and, for every relevant shared environment, **returns migration-history evidence or records an explicit accepted declaration** with provenance and date. Agents compile the package and record the returns; they **never access the environments**. |
| **Trade-offs** | Directly settles the UD-06 factual question with authoritative evidence; keeps agents entirely outside shared environments; requires owner/DBA availability and depends on what records the environments' operators retained. |

### D-08.2 Out-of-scope declaration — **unselected**

The owner could declare shared environments **out of scope for the cutover decision** entirely (a recorded declaration that their migration history is irrelevant), removing the UD-06 question without evidence.

- **Trade-offs:** no owner/DBA evidence effort; but the cutover gate would rest on an assertion rather than attested history, and any later discovery of relevant shared-environment state would reopen the question. **Not selected on 2026-12-21.**

### D-08.3 Leave open — **unselected**

Leave UD-06 unattested and M1-T07 blocked indefinitely.

- **Trade-offs:** zero effort; the T08 cutover gate would carry a permanent **NO-GO input**, blocking any future cutover decision on an unattested dimension. **Not selected on 2026-12-21.**

## 3. Selected option — recorded effect (owner, 2026-12-21)

1. **M6-OD-08 is APPROVED for the Owner/DBA review path (option a).** The UD-06 question will be settled by **owner/DBA-returned evidence or an explicit owner/DBA accepted declaration** per relevant shared environment, with provenance and date — not by agent access, not by inference, and not by the disposable M2/M5 evidence.
2. **[M6-OPS-T07](../tasks/M6-OPS-T07.md) is authorized to become `READY` only for its documentation/evidence-package preparation scope** (compiling the attestation request package per §4). The status transition itself is a separate orchestrator action synchronized in the roadmap documents.
3. **T07 cannot complete** until the owner/DBA returns evidence or an explicit accepted declaration for every relevant shared environment; until then its deliverable is the package, not a settled UD-06 answer.
4. **[M1-T07](../tasks/M1-T07.md) remains `BLOCKED`** until the returned evidence/declaration is recorded; its closure evidence is then prepared for the orchestrator (status edit orchestrator/owner-owned).
5. **No shared-environment migration is authorized or executed by any agent** — before, during, or after the attestation. Returning evidence is an **owner/DBA action, not agent work**.

## 4. T07 attestation package — required contents

The package [M6-OPS-T07](../tasks/M6-OPS-T07.md) compiles for owner/DBA review must contain:

1. **Lineage of record:** migrations **`0001`–`0012`** — immutable, sole SQLx migrator, advisory lock `884210001` — with the current-source migration inventory as the reference set, plus any later separately authorized migration if one exists at package time.
2. **Relevant shared environments:** every shared environment the owner/DBA identifies as having received migrations (Ktor-era and any other), enumerated by the owner/DBA — **agents identify none by access**; they list the environments named in existing records and mark the set as owner/DBA-completable.
3. **Concrete evidence checklist, per environment:** migration tool and version used; the applied migration set with versions/checksums as recorded; outbox/worker-family history (which worker family consumed the environment, per boundary rules B-1/B-2); dates of application; operator/administrator identity (named by the owner/DBA, not inferred); backup/restore records touching the schema; and any schema drift observed.
4. **Provenance and date fields:** every returned evidence item or accepted declaration must carry **who produced it, against which environment, on what date, and from what source record** — or it is not accepted as UD-06 attestation.
5. **Explicit per-environment disposition:** for each environment, either returned evidence, an **explicit owner/DBA accepted declaration** (accepted-as-recorded), or an explicitly recorded unknown — an accepted declaration is a **owner/DBA statement, not agent work**.

## 5. Scope and exclusions

- **In scope:** the evidence-path decision; the T07 attestation request package (documentation only); recording returned evidence/declarations with provenance and dates; closure-evidence preparation for M1-T07 for the orchestrator.
- **Explicit exclusions:** **no shared-environment access by any agent**; **no shared-environment migration authorized or executed**; **no production access or work**; **no code change** (the attestation package is documentation; no source/test/CI edits); **no credential handling** (credentials stay with the owner/DBA; agents never receive shared-environment credentials); **no production-readiness or production-cutover authority**; no status edits by this package; no Worker Phase 2, committed-COD, or Ktor-retirement work.
- **Distinct authorizations:** the M6-OD-07 staging **resource class** (new disposable resources) is separate and does not touch shared environments; **M6-OD-09 production cutover remains separate and ungated-by-this-decision**; **T08 remains gated** on its full input set.

## 6. Implementation consequences (of the approved path)

1. **T07 READY scope:** documentation/evidence-package preparation only, under a separate orchestrator scoped assignment with independent review — the package compiles the §4 contents from **existing records** (lineage, migration inventory, published environment references) without accessing anything.
2. **Owner/DBA action:** returning per-environment evidence or accepted declarations, with the provenance/date fields of §4 completed — **never an agent task**.
3. **Recording:** returned evidence/declarations are recorded with provenance and dates in the T07 deliverable; closure evidence for M1-T07 is then prepared for the orchestrator, whose status synchronization (M1-T07, T07, registry counts) happens in a separate documented pass.
4. **Non-completion:** T07 **cannot complete** until every relevant environment has returned evidence or an accepted declaration; a partially returned package is recorded as incomplete, not closed.

## 7. Acceptance criteria

1. The attestation package contains the complete §4 contents (lineage `0001`–`0012`, the owner/DBA-identified shared-environment set, the concrete per-environment evidence checklist, and provenance/date fields) and passes document validation (structure, links, no secrets).
2. **Every relevant shared environment** has returned evidence or an explicit owner/DBA accepted declaration with provenance and date before UD-06 is treated as attested; partial returns are recorded as incomplete.
3. **No agent accessed a shared environment, executed a migration there, or handled shared-environment credentials** at any point.
4. **M1-T07 closure evidence** is prepared for the orchestrator only after (2), with M1-T07's own status edit remaining orchestrator/owner-owned.
5. Independent review **ACCEPT** (or ACCEPT WITH LIMITATIONS recorded) covers the package and any recorded returns; the full verification lifecycle remains mandatory.
6. **No task becomes `READY` beyond the authorized T07 preparation scope, and no task completes, from this package alone.**

## 8. Boundaries

- **No shared-environment access or migration by any agent, ever, under this decision**; shared environments remain **off limits** to agents ([BLOCKED.md](../BLOCKED.md) UD-06).
- **No production work, no code change, no credential handling, no production-readiness claim, and no production-cutover authority** arise from this decision.
- **T08 remains gated**: this evidence path supplies one T08 input; T08 still requires all other inputs (thresholds/SLOs as approved, staging rehearsal per M6-OD-07 when executed, T05 outputs, and the M6-OD-09 boundary decision).
- **M6-OD-09 remains separate and is not satisfied or advanced by this decision.**

## 9. Current decision state

**APPROVED — OWNER/DBA REVIEW PATH (owner, 2026-12-21; option a).** [M6-OPS-T07](../tasks/M6-OPS-T07.md) is authorized to become `READY` **only for documentation/evidence-package preparation** (the §4 package), under a separate orchestrator scoped assignment; it **cannot complete until the owner/DBA returns evidence or an explicit accepted declaration** for every relevant shared environment. **[M1-T07](../tasks/M1-T07.md) remains `BLOCKED`.** **No shared-environment migration is authorized or executed by any agent**; shared environments remain off limits to agents. **No production-readiness or production-cutover authority is granted; T08 remains gated and M6-OD-09 remains separate.** No task status was edited by this package.
