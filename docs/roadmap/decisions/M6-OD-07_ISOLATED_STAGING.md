# M6-OD-07 — Isolated Staging Environment Authorization Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-07** |
| Status | **APPROVED — FULL STAGING AUTHORIZATION (owner, 2026-12-20)** — D-07.1 full isolated rehearsal approved as design/authorization policy, and the isolated/disposable/private/loopback-where-applicable staging **resource class** authorized for a future exclusive rehearsal slot only. **No resource creation, deployment, migration, payment, email, or execution occurs now**; T05 remains `PLANNED` pending the §4 hard predecessors |
| Owner dispositions | Recorded 2026-12-20: **Scope — Full isolated rehearsal / D-07.1 APPROVED** (requirements become approved design/authorization policy); **Resources — "Authorize resource class now"** (future exclusive rehearsal slot only; a later scoped assignment names exact resources, ownership, preflight, cleanup, and slot); **Hard predecessors mandatory** (T03 config inventory, T04 approved indicators/outputs, T06 evidence matrix, migration-strategy input for T07 — currently T03/T04 are not complete, so T05 remains `PLANNED`); **Distinct from M6-OD-09** production cutover |
| Related task | [M6-OPS-T05](../tasks/M6-OPS-T05.md) — Deployment provenance and isolated staging rehearsal (`PLANNED`, gated on this decision) |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Correction state | Corrected after independent review findings R-10, R-11, R-12 ([review](../../reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md)); rejection preserved as history |
| Source of problem | [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) M6-OD-07; `infra/Dockerfile.rust` (both binaries, ports 8080/8081), `docs/RUST_PORT_ARCHITECTURE.md` §9.3 and §13 (worker-inclusive, matched-generation rollback and protected-data boundaries), migration inventory `0001`–`0012` |

> This package presents options and a recommendation, now supplemented by the **recorded owner dispositions in §8**. The owner **approved D-07.1 (full isolated rehearsal) as design/authorization policy** and **authorized the isolated/disposable/private/loopback-where-applicable staging resource class for a future exclusive rehearsal slot only**. **No resource creation, deployment, migration, payment, email, or execution occurs now.** This authorization is **distinct from production cutover authorization** (M6-OD-09) and grants no environment access, deployment, migration, or payment activity. The D-07.2 reduced and D-07.3 decline options remain recorded as unselected alternatives.

## 1. Problem statement

Deployment provenance and rehearsal evidence are missing: the Dockerfile pins the toolchain and enforces locked builds, but there is no recorded end-to-end provenance package (image digests, exact commands, environment inventory) and no isolated staging rehearsal. A cutover gate (T08) needs this evidence, produced without touching production, shared environments, or real money — and any rollback drill must respect the accepted worker-inclusive, matched-generation, forward-only schema and outbox/email compatibility boundaries, not just image rollback plus health checks.

## 2. Options and trade-offs

### D-07.1 Full isolated staging rehearsal (recommended)

| Aspect | Requirement |
|---|---|
| **Isolation and data protection** | Separate disposable staging stack: its own **PostgreSQL and Redis**, its own **secrets injected securely** (never persisted to disk or documents), loopback or private-network-only access, and a **resource ledger** for exact-identity cleanup. No production data, no production clone, no shared environment. Per architecture §13/UD-13, **identity, payment, and outbox rows are protected and are never imported into staging** without explicit owner approval. |
| **Migration rehearsal** | Apply the immutable lineage `0001`–`0012` (and any later separately authorized migration) to a **fresh staging database** with the sole migrator and the advisory-lock handoff, and verify the outcome. Shared-environment migration history remains UD-06 owner/DBA territory and is **not** rehearsed here. |
| **Deployment provenance** | Record **exact-HEAD image digests** (API and worker), exact build/publish commands, environment inventory (services, versions, variable names only — no values), and CI workflow-run identifiers for the verified HEAD. |
| **Smoke checks** | Health endpoints, auth flow, catalog→checkout happy path with **sandbox payment provider only**, worker loop activity, and metrics scrape on both listeners (subject to the M6-OD-05 exposure policy), with **Mailpit** for email capture. |
| **Rollback rehearsal (worker-inclusive)** | See §2.1. |
| **Cleanup** | Verify cleanup of all current-run staging resources by exact identity, to zero. |
| **Trade-offs** | Strongest non-production evidence; requires owner-authorized staging resources, an exclusive execution slot, and the hard predecessors in §4. |

#### 2.1 Rollback rehearsal contract (R-11 correction)

1. **Matched generation:** roll back to a **matched API/worker image-digest pair from the same backend generation** (the image carries both binaries). Record both digests and the generation mapping in the rehearsal report.
2. **Exactly one worker family:** no second worker family may run against the same database at any point in the drill (architecture §9.3); stop workers before the API rollback and restart only after the schema-compatibility check passes.
3. **Forward-only schema handling:** **no implicit down-migration**. Verify schema-version compatibility between the prior image and the current migrated schema; existing migration files stay immutable, and any incompatible prior image is an explicit **NO-GO**, not a forced rollback.
4. **Outbox/email compatibility:** verify or **quarantine** cross-generation outbox and email rows before workers resume (architecture §9.3: a worker family must never claim rows it does not understand; email-row compatibility is required before any rollback drill). Quarantine procedure or compatibility proof is recorded as an artifact.
5. **Protected data:** identity/payment/outbox rows are protected; no import, reset, or mutation outside the rehearsal's own fixtures.
6. **Post-rollback verification:** in addition to health checks, verify **worker activity and queue safety** (no incompatible dispatch, no dead-letter creation from mismatched rows, no duplicate email sends).
7. **NO-GO criteria (explicit):** an unmatched image pair, an incompatible schema version, unresolved outbox/email rows, a second worker family detected, or any protected-data violation each aborts the rollback and is recorded as a rehearsal failure, not a pass.

### D-07.2 Reduced rehearsal — **build + smoke only, no payment sandbox, no Mailpit** (identical to the register's reduced option)

Same isolation requirements, limited to: build the image at exact HEAD, start the stack, run these smoke checks — **health endpoints, auth flow (non-payment), catalog read paths, worker loop activity, metrics scrape** — and capture provenance.

- **Explicitly excluded:** checkout/payment simulation and Mailpit. **Payment and email behavior is therefore untested in this option**, and that limitation is recorded explicitly.
- **Also excluded:** migration rehearsal and rollback rehearsal; both are recorded as open limitations for the T08 gate.
- **Trade-offs:** fewer resources and less time; the T08 gate records payment/email, migration-rehearsal, and rollback-rehearsal as unproven inputs rather than silently omitting them.

### D-07.3 Decline staging

Record that no staging rehearsal will happen and carry the gap as a **permanent NO-GO input** at the T08 gate.

- **Trade-offs:** zero resource cost; the cutover decision then rests on hermetic and disposable live evidence only, with provenance/rehearsal explicitly unproven.

## 3. Recommended option

**D-07.1**, with D-07.2 as an acceptable reduced scope if staging resources are constrained — provided the missing payment/email, migration, and rollback rehearsals are recorded as open limitations rather than silently omitted.

## 4. Dependencies (hard predecessors, restored — R-10 correction)

**No staging execution or `READY` transition occurs until these predecessors are satisfied.** They are evidence inputs, not approvals, and none is waived by this package:

- **T03 / M6-OD-05 configuration inventory** — the staging environment inventory (variable names, required-in-production flags) comes from the approved config inventory. **This is a hard prerequisite**; there is no fallback to rehearsing on the current configuration surface with a gap note.
- **T04 / M6-OD-06 indicators** — staging smoke checks use the observability indicators for worker loop health and outbox/refund queues. **This is a hard prerequisite**; missing indicators are not replaced by a recorded gap.
- **T06 evidence matrix** — [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) supplies the covered lifecycles the smoke checks should expect and the GAP rows that must remain known-unasserted.
- **Migration strategy input for T07** — the migration rehearsal consumes the accepted lineage and sole-migrator rules; UD-06 shared-environment attestation stays owner/DBA-gated (M6-OD-08) and is not performed here.

**Reduced-dependency alternative (only if explicitly selected):** if the owner wants staging before those predecessors complete, that is an **explicit T05 scope/dependency amendment** requiring separate owner approval with exact missing inputs, risks, T08 limitations, and orchestrator synchronization of [M6-OPS-T05](../tasks/M6-OPS-T05.md) and [NEXT_MILESTONE_DEPENDENCIES.md](../NEXT_MILESTONE_DEPENDENCIES.md) — **not an automatic fallback** and not implied by this package.

## 5. Scope and exclusions

- **In scope:** staging environment requirements, isolation and data protection, migration rehearsal on the staging stack, deployment provenance capture, worker-inclusive rollback rehearsal per §2.1, test-credential and payment-provider boundaries, cleanup verification, and the rehearsal report.
- **Explicit exclusions:** **no production access or deployment**, no production or production-clone database, no shared environment, no real money movement, no live payment provider, no real email delivery, no import of protected identity/payment/outbox data, no schema migration outside the staging stack, no implicit down-migration, no second worker family, no CI workflow changes as part of this decision, and no Worker Phase 2 or committed-COD behavior changes.
- **Separate authorization:** staging authorization (this decision) is **not** production cutover authorization (M6-OD-09); a successful rehearsal does not imply any production approval.

## 6. Implementation consequences (if approved)

1. A scoped assignment with an **exclusive staging execution slot** and a resource ledger; application code changes only if the rehearsal exposes a defect, and then separately scoped with their own review.
2. Evidence required: provenance document (digests, commands, environment inventory), rehearsal report with exact commands and results, rollback artifacts (matched API/worker digest pair, schema-compatibility evidence, quarantine/compatibility proof, NO-GO evaluation), CI exact-HEAD evidence, cleanup verification to zero, and independent review.
3. Boundaries enforced in evidence: **payment simulation and Mailpit are full-option-only** — the full option uses the sandbox payment provider and Mailpit for email capture; **the reduced option uses neither** and records both gaps; secrets injected securely and never persisted; loopback/private-only access; exactly one worker family; forward-only migrations; exact-identity cleanup.

## 7. Acceptance criteria (for the decision and any future rehearsal)

1. The owner selects an option and, for D-07.1/D-07.2, authorizes the specific staging resources with an exclusive slot. **The §4 hard predecessors must be satisfied first**, unless the owner separately approves the explicit T05 dependency amendment.
2. Any rehearsal satisfies: separate disposable staging PostgreSQL/Redis/secrets; **the full option uses Mailpit and the sandbox payment provider, while the reduced option uses neither and records both gaps**; exact-HEAD digests and command/evidence capture; cleanup verified to zero current-run resources.
3. **Rollback acceptance (full option):** matched API/worker digest pair with documented start/stop order; exactly one worker family; schema-version compatibility verified with forward-only/no-implicit-down-migration behavior; outbox/email quarantine or compatibility proof; protected-data checks; post-rollback worker activity and queue safety verified; every §2.1 NO-GO criterion evaluated and recorded.
4. **Reduced option acceptance:** the exact D-07.2 smoke list passes, and the untested payment/email limitations plus missing migration and rollback rehearsals are recorded as T08 limitations.
5. The rehearsal report records every dependency input used and any that were missing (per the amendment path only), without implying those inputs were approved.
6. Independent review and the full verification lifecycle remain mandatory; no task becomes `READY` from this package.

## 8. Recorded owner dispositions (2026-12-20)

The owner made the following explicit selections on **2026-12-20**. They are recorded here exactly. The D-07.2 reduced and D-07.3 decline options in §2 remain recorded as **unselected alternatives**, and the reviewed sections in §§1–7 are preserved unchanged as request-time design/history and remain the design baseline for the future rehearsal.

| Area | Owner selection (2026-12-20) | Recorded effect | Remaining gate |
|---|---|---|---|
| **Scope** | "Full isolated rehearsal / **D-07.1**" — **APPROVED** | **Approved design/authorization policy:** separate disposable staging PostgreSQL/Redis/secrets; **Mailpit**; **sandbox payment provider only**; **fresh staging migration rehearsal over the immutable lineage**; **exact-HEAD API/worker provenance**; **full smoke checks**; **worker-inclusive matched-generation rollback per §2.1**; **exact-identity cleanup to zero**; and **rehearsal evidence/report**. | Execution requires a later scoped assignment with an exclusive slot after the §4 hard predecessors are satisfied. |
| **Resources** | **"Authorize resource class now"** | The selected **isolated/disposable/private/loopback-where-applicable staging resource class is authorized for a future exclusive rehearsal slot only**. **No resource creation, deployment, migration, payment, email, or execution occurs now.** | A **later scoped assignment must name exact resources, ownership, preflight, cleanup, and the exclusive slot** before anything is provisioned. |
| **Hard predecessors** | **Mandatory — unchanged** | **T03 approved config inventory, T04 approved indicators/implementation outputs, the T06 evidence matrix, and migration-strategy input for T07 must be satisfied before any staging execution or T05 `READY`.** | **T03/T04 are currently not complete, so T05 remains `PLANNED` and no execution is authorized.** |
| **Production boundary** | **Distinct from M6-OD-09** | This authorization is **not production cutover authorization**. **No production access, production clone, shared environment, real money, live payment provider, real email delivery, protected-data import, schema migration outside the staging stack, implicit down migration, second worker family, CI workflow change, Worker Phase 2, or committed-COD change is authorized.** | Production cutover remains gated on M6-OD-09 and a separately authorized future milestone. |

**Distinction to preserve:** the D-07.1 approval and the resource-class authorization are **design/authorization policy only** — they authorize **no resource creation, no deployment, no migration, no payment, no email, and no execution now**. Everything operational waits for the §4 hard predecessors and a later scoped assignment with an exclusive slot. **T05 remains `PLANNED`.**

## 9. Current decision state

**APPROVED — FULL STAGING AUTHORIZATION (owner, 2026-12-20); no execution authorized yet.** D-07.1 (full isolated rehearsal) is approved as design/authorization policy — separate disposable staging PostgreSQL/Redis/secrets, Mailpit, sandbox payment provider only, fresh staging migration rehearsal over the immutable lineage, exact-HEAD API/worker provenance, full smoke checks, worker-inclusive matched-generation rollback per §2.1, exact-identity cleanup to zero, and rehearsal evidence/report. The **isolated/disposable/private/loopback-where-applicable staging resource class is authorized for a future exclusive rehearsal slot only** — no resource creation, deployment, migration, payment, email, or execution occurs now. **Hard predecessors remain mandatory:** T03 approved config inventory, T04 approved indicators/implementation outputs, the T06 evidence matrix, and migration-strategy input for T07 must be satisfied first; **T03/T04 are currently not complete, so M6-OPS-T05 remains `PLANNED` and no execution is authorized.** This authorization is **distinct from M6-OD-09 production cutover**: no production access, production clone, shared environment, real money, live payment provider, real email delivery, protected-data import, schema migration outside the staging stack, implicit down migration, second worker family, CI workflow change, Worker Phase 2, or committed-COD change is authorized. The D-07.2 reduced and D-07.3 decline options remain recorded as unselected alternatives.
