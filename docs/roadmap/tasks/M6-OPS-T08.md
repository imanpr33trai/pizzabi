# M6-OPS-T08 — Controlled production cutover readiness gate

| Field | Value |
|---|---|
| Task ID | M6-OPS-T08 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **BLOCKED** — on M6-OD-09 |
| Priority | HIGH |
| Complexity | **M** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-09 APPROVED 2026-12-22 ("Define boundary now")** defines the future cutover boundary (fresh Rust-owned production DB ENV-12/D9-04, fresh empty schema via the sole migrator, no protected-data import without a separate authorized plan, future owner-approved DNS/traffic switch with rollback path, owner-approved rollback plan and maintenance/freeze window); **remains `BLOCKED`** — the boundary is one defined input and T08 still requires the full input set plus separate future cutover authorization/go-no-go |
| Dependencies | T01–T07 complete **or** their limitations explicitly owner-accepted; M6-OD-09 boundary defined (2026-12-22) as one input; T05 staging rehearsal when executed; T07 UD-06 owner/DBA returns; separate future cutover authorization/go-no-go |

## 1. Problem

No consolidated go/no-go readiness package exists. Production cutover/deployment **execution** is explicitly out of M6-OPS scope; this task only assembles the decision package.

## 2. Business and technical value

Gives the owner a single, evidence-linked basis to grant or deny cutover, with open limitations visible instead of absorbed.

## 3. Requirements

1. Assemble the readiness package from T01–T07 outputs: contract completeness, supervisor contract, security closure, observability, provenance/rehearsal, verification matrix, UD-06 attestation.
2. Go/no-go checklist with every open limitation listed explicitly, including any ACCEPT WITH LIMITATIONS carry-overs and the broader-M5-acceptance state (M6-OD-01).
3. Present the package for owner decision; record the outcome and any conditions.
4. **No production action is performed by this task.** Execution, if approved, is a separate owner-authorized future milestone under the M6-OD-09 boundary.

## 4. Implementation scope

Documentation/assembly only.

## 5. Dependencies

- M6-OD-09 is **APPROVED (2026-12-22) for "Define boundary now"**: the future cutover boundary is defined (fresh Rust-owned production DB ENV-12/D9-04 subject to separate provisioning authorization; fresh empty schema via the sole migrator; no protected-data import without a separate authorized plan; future explicit owner-approved DNS/traffic switch with rollback path; owner-approved rollback plan and explicit maintenance/freeze window) and is one defined input for this gate; the gate cannot be finalized without the full input set.
- T01–T07 (or explicitly accepted limitations), the T05 staging rehearsal when executed, and the T07 UD-06 owner/DBA returns. If any input is BLOCKED and its limitation is not accepted, the gate is recorded **NO-GO (incomplete inputs)** rather than improvised. Separate future cutover authorization/go-no-go remains required.

## 6. Acceptance criteria

1. Readiness package complete with citations to each input artifact.
2. Go/no-go recommendation recorded with explicit open limitations.
3. Owner decision recorded (or the gate remains open, visibly).
4. Document validation passes; no secrets in the package.
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded) for the package itself.

## 7. Testing strategy

NOT EXECUTED — documentation/assembly only; document validation applies.

## 8. Security considerations

The package contains no secrets; access boundaries and the execution-exclusion statement are explicit; the approved M6-OPS milestone is not a production deployment authorization.

## 9. Documentation requirements

Readiness package under `docs/reviews/` when assigned; explicit statement that M6-OPS performs no cutover.

## 10. Explicit exclusions

No production deployment, cutover execution, data migration, DNS/traffic change, or any production-side action by this task; those require the M6-OD-09 boundary and a separately authorized future milestone.

## 11. Authorization and gate

**BLOCKED** on M6-OD-09 completion inputs. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) and, on 2026-12-22, approved **M6-OD-09 "Define boundary now"**: the future cutover boundary is defined (fresh Rust-owned production DB ENV-12/D9-04 subject to separate provisioning authorization; fresh empty schema via the sole migrator with no protected-data import without a separate authorized plan; future explicit owner-approved DNS/traffic switch with rollback path; owner-approved rollback plan plus explicit maintenance/freeze window) and is now one defined input. **T08 remains `BLOCKED`**: it still requires the full input set — T01–T07 outputs/evidence, the T05 staging rehearsal when executed, the T07 UD-06 owner/DBA returns, and separate future cutover authorization/go-no-go. The M6-OD-09 decision authorizes no production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment now; the gate itself remains open.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-01, M6-OD-09) · [BLOCKED.md](../BLOCKED.md) · [../../RUST_PORT_ARCHITECTURE.md](../../RUST_PORT_ARCHITECTURE.md) ("Production authorization: None")

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (BLOCKED classification) | Owner-approved planning pass |
| 2026-12-16 | Registered **`BLOCKED`** | Approved as structure (M6-OD-02/03); remains blocked on M6-OD-09 cutover authorization boundary |
| 2026-12-22 | Remains **`BLOCKED`** — cutover boundary defined as one input | M6-OD-09 APPROVED for "Define boundary now": future cutover boundary defined (fresh Rust-owned production DB ENV-12/D9-04 subject to separate provisioning authorization; fresh empty schema via the sole migrator; no protected-data import without a separate authorized plan; future explicit owner-approved DNS/traffic switch with rollback path; owner-approved rollback plan and explicit maintenance/freeze window); T08 still requires the full input set (T01–T07 outputs/evidence, T05 staging rehearsal when executed, T07 UD-06 owner/DBA returns, separate future cutover authorization/go-no-go); no production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment authorized now |
