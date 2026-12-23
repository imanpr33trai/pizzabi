# M6-OD-09 — Production Cutover Authorization Boundary Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-09** |
| Status | **APPROVED — "DEFINE BOUNDARY NOW" (owner, 2026-12-22): the cutover boundary is defined across four categories as design/authorization policy. This boundary definition authorizes NO production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production-readiness claim, or deployment now.** [M6-OPS-T08](../tasks/M6-OPS-T08.md) remains `BLOCKED` until its full input set exists; **owner go/no-go remains required for any future cutover**; **M6-OPS performs no production action** |
| Owner disposition | Recorded 2026-12-22: **"Define boundary now" APPROVED** with the four boundary categories below. Unselected alternatives: existing-Railway target, protected-data-import, staged-rollout, DBA-assisted rollback, define-later, and decline — each preserved in §3 |
| Related tasks | [M6-OPS-T08](../tasks/M6-OPS-T08.md) — Controlled production cutover readiness gate (`BLOCKED`; gate assembly target) · [M6-OD-08_UD06_EVIDENCE_PATH.md](M6-OD-08_UD06_EVIDENCE_PATH.md) and [M6-OD-07_ISOLATED_STAGING.md](M6-OD-07_ISOLATED_STAGING.md) — preserved as **separate inputs**, not satisfied by this boundary |
| Baseline | Branch `rust-m4-auth`, HEAD `2721d18c72bcd9d6c585a0cec5416a052efb9062` |
| Grounding | [M6-OPS-T08](../tasks/M6-OPS-T08.md) gate requirements; [RUST_PORT_ARCHITECTURE.md](../../RUST_PORT_ARCHITECTURE.md) — Railway production `bubbly-peace` (ENV-11) untouched, fresh Rust production database target (ENV-12 / `D9-04`), boundary rules B-1/B-2, §9.3/§13 rollback and protected-data boundaries, "Production authorization: None"; [UD06_OWNER_EVIDENCE_PACKAGE.md](../../UD06_OWNER_EVIDENCE_PACKAGE.md) ENV-12 |

> **Read this first.** This decision **defines the boundary** a future cutover must fit. It **authorizes nothing operational now**: no production execution, no provisioning, no DNS/traffic action, no data migration, no rollback action, no freeze window, no production-readiness claim, and no deployment. **Any future cutover still requires an explicit owner go/no-go and a separately authorized execution milestone meeting every category below.**

## 1. Problem statement

[M6-OPS-T08](../tasks/M6-OPS-T08.md) assembles the cutover readiness gate but **cannot be finalized without the M6-OD-09 boundary** (`BLOCKED` on M6-OD-09). Without a defined boundary, "cutover" is ambiguous in four decisive dimensions: which **target environment** the Rust production database is, whether **data migration** from the legacy production database occurs, how **DNS/traffic** switches, and what **rollback/freeze** discipline applies. The owner has now defined the boundary across all four categories, so the T08 gate can be assembled against a concrete target — while explicitly authorizing **no production action now**.

## 2. Approved boundary categories (owner selections, 2026-12-22)

| # | Category | Owner selection | Recorded boundary | Authorized now? |
|---|---|---|---|---|
| **C-1** | **Target environment** | Proposed **fresh Rust-owned production PostgreSQL database identified as ENV-12 / `D9-04`** | The cutover target is a **fresh, Rust-owned production PostgreSQL database** (the ENV-12 register entry, `D9-04`), not the existing Railway production environment (ENV-11, `bubbly-peace`). | **No.** ENV-12 / `D9-04` is **subject to separate provisioning authorization**; nothing is provisioned now. |
| **C-2** | **Data migration** | **Fresh empty schema initialized by the sole migrator, with no import of production identity/payment/outbox data without a separate explicitly owner-authorized and reviewed migration plan** | The target database starts **empty** and is initialized only by the sole migrator (sole SQLx migrator, lineage as of cutover, advisory lock `884210001`). **No import of production identity/payment/outbox data** occurs unless a **separate, explicitly owner-authorized and reviewed migration plan** is approved for that specific purpose. | **No.** No data migration, export, import, or copy occurs now. |
| **C-3** | **DNS/traffic** | **Explicit owner-approved DNS/traffic switch with a documented rollback path** (part of any future cutover) | Any future cutover includes an **explicit owner-approved DNS/traffic switch** and a **documented rollback path** for that switch. | **No.** No DNS or traffic action occurs now. |
| **C-4** | **Rollback/freeze** | **Owner-approved rollback plan and an explicit maintenance/freeze window** (required for any future cutover) | Any future cutover requires an **owner-approved rollback plan** and an **explicit maintenance/freeze window** as precondition elements of the execution milestone. | **No.** No rollback action or freeze window occurs or is scheduled now. |

## 3. Options considered and trade-offs (unselected alternatives preserved)

| Option | Description | Trade-offs and disposition |
|---|---|---|
| **B-A Define boundary now (target ENV-12/`D9-04`) — SELECTED** | The four categories above, defined before the T08 gate assembles. | Gives T08 a concrete target and unambiguous data/DNS/rollback policy; costs nothing operationally now. **Selected 2026-12-22.** |
| **B-B Existing-Railway target** | Cut over **within** the existing Railway production environment (ENV-11, `bubbly-peace`) — re-deploy Rust against the legacy database. | Reuses the current environment, but entangles the Rust schema/outbox with legacy Ktor state, risks mixed-family coexistence contrary to boundary rules **B-1/B-2**, and contradicts the fresh-empty-schema data policy. **Not selected.** |
| **B-C Protected-data-import** | Import or copy production identity/payment/outbox data into the new database as part of cutover. | Preserves historical orders/payments, but requires a **separately owner-authorized and reviewed migration plan**, imposes data-protection obligations on copied live data, and materially expands cutover risk. **Not selected**; it remains possible **only** through the separate plan C-2 already allows, if the owner ever chooses it. |
| **B-D Staged-rollout** | Phased traffic shifting (canary/blue-green) instead of a single explicit switch. | Lower blast radius per step, but substantially more complex rollback/freeze orchestration and observability demands, and it would redefine C-3/C-4. **Not selected**; the defined boundary is a single explicit owner-approved DNS/traffic switch with a documented rollback path. Revisit only at execution-milestone design. |
| **B-E DBA-assisted rollback** | Rollback performed by a DBA with ad-hoc manual intervention rather than a pre-approved, rehearsed rollback plan. | Flexible in unforeseen situations, but not pre-approved or rehearsed, and weaker as a gate precondition. **Not selected**; C-4 requires an owner-approved rollback plan and explicit freeze window. |
| **B-F Define-later** | Defer the boundary definition until T08 assembles the gate. | Avoids deciding now, but **T08 cannot finalize without the boundary**, so the gate would remain permanently open. **Not selected** — the owner chose "define boundary now." |
| **B-G Decline the cutover path** | Decline any cutover path entirely. | Zero cutover risk, but forecloses the decision this roadmap has been building evidence toward. **Not selected** — the boundary is defined so a future owner go/no-go remains possible. |

## 4. Scope and exclusions

- **In scope for this decision:** the four boundary categories (C-1–C-4) as recorded policy for the T08 gate and any future execution milestone.
- **Out of scope / not authorized now:** production execution of any kind; **provisioning** of ENV-12/`D9-04` or any resource; **DNS/traffic action**; **data migration** (export, import, copy); **rollback action** or freeze-window scheduling; any **deployment**; any **production-readiness claim**; any change to production or shared environments; any code, test, or CI change; Worker Phase 2; committed-COD behavior; Ktor retirement.
- **Not satisfied by this decision:** M6-OD-08 (UD-06 evidence returns — owner/DBA action pending), M6-OD-07 (staging rehearsal — resource class authorized, execution gated on hard predecessors), M6-OD-01 (broader M5 acceptance), M6-OD-10 (committed-COD), M6-OD-11 (Worker Phase 2). Each remains a **separate input** to the T08 gate.

## 5. Implementation consequences for T08 gate assembly

1. **Concrete gate target:** [M6-OPS-T08](../tasks/M6-OPS-T08.md) can now assemble the readiness package **against this boundary** — target ENV-12/`D9-04` fresh empty schema, no protected-data import (unless a separate plan is later approved), owner-approved DNS/traffic switch with documented rollback path, and owner-approved rollback plan plus explicit freeze window as required execution elements.
2. **T08 remains `BLOCKED`** until its full input set exists: T01–T07 complete **or** their limitations explicitly owner-accepted (current states: T01 and T06 completed; T07 `READY` for package preparation with owner/DBA returns pending; T02–T05 `PLANNED`/gated), plus the M6-OD-01 broader-acceptance state recorded as a gate input.
3. **Any future execution milestone** (if the owner grants go/no-go) must be **separately authorized**, must meet **all four boundary categories**, and must include **provisioning authorization for ENV-12/`D9-04`**, the **owner-approved DNS/traffic switch and rollback plan**, and the **explicit maintenance/freeze window**.
4. **Separate inputs preserved:** the M6-OD-08 UD-06 evidence path (owner/DBA returns pending) and the M6-OD-07 staging authorization (resource class approved, execution gated) remain **separate inputs** — this boundary neither satisfies nor replaces them.
5. **No task transition** results from this decision: T08 stays `BLOCKED`; no task becomes `READY` from this package.

## 6. Acceptance criteria

1. The boundary is recorded exactly as in §2 (this package) and is **cited by the T08 gate** when assembled; the gate lists any boundary element not yet satisfied as an open limitation.
2. **No production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, deployment, or production-readiness claim occurs** from this decision — verified by the absence of any such action in the roadmap record.
3. **Any future cutover** demonstrates, before execution: separate provisioning authorization for ENV-12/`D9-04`; fresh-empty-schema initialization by the sole migrator (or a separately approved reviewed data-migration plan, if the owner ever grants one); an **owner go/no-go decision**; an **owner-approved DNS/traffic switch with documented rollback path**; an **owner-approved rollback plan**; and an **explicit maintenance/freeze window**.
4. Independent review **ACCEPT** (or ACCEPT WITH LIMITATIONS recorded) covers this boundary record; the full verification lifecycle remains mandatory.
5. **No task becomes `READY` or completes from this package alone.**

## 7. Explicit boundaries

- **This boundary definition authorizes NO production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment now.**
- **M6-OPS performs no production action.** [M6-OPS-T08](../tasks/M6-OPS-T08.md) assembles and presents the gate; it executes nothing.
- **T08 remains `BLOCKED` until its full input set exists**; **owner go/no-go remains required for any future cutover**, under a separately authorized execution milestone.
- **RUST_PORT_ARCHITECTURE.md's "Production authorization: None" remains in force**; this decision defines the boundary for a possible future authorization and does not itself grant one.

## 8. Current decision state

**APPROVED — "DEFINE BOUNDARY NOW" (owner, 2026-12-22).** The four boundary categories (C-1 target ENV-12/`D9-04` fresh Rust-owned production PostgreSQL subject to separate provisioning authorization; C-2 fresh empty schema via the sole migrator with no protected-data import absent a separate approved plan; C-3 future explicit owner-approved DNS/traffic switch with documented rollback path; C-4 future owner-approved rollback plan and explicit maintenance/freeze window) are **recorded as design/authorization policy for the T08 gate and any future execution milestone**. **Nothing operational is authorized now**; T08 remains `BLOCKED` until its full input set exists; owner go/no-go remains required for any future cutover; M6-OPS performs no production action; and the M6-OD-08 evidence path and M6-OD-07 staging authorization remain separate inputs.
