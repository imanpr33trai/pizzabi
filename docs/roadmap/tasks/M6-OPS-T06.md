# M6-OPS-T06 — Residual payment/order/worker operational evidence matrix

| Field | Value |
|---|---|
| Task ID | M6-OPS-T06 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **COMPLETED** — authorized task scope only (residual evidence matrix + implementation preparation); no implementation and no new tests occurred |
| Priority | HIGH |
| Complexity | **L** |
| Authorization / gate | Approved-with-amendments structure (M6-OD-02/03, 2026-12-16); completed for the authorized scope in §11 on 2026-12-16; any new tests or gap-closing work require a separate scoped assignment |
| Dependencies | Milestone approval; no other owner gate for the authorized scope; explicit exclusions in §10 |

## 1. Problem

Extensive payment/order/worker evidence already exists, but it is scattered across many records, and the six assertion-depth dimensions (order version bump, `order_status_history`, `audit_log`, multi-worker contention, paging, and related) were explicitly left uncovered, while committed-COD behavior is excluded pending the owner contract decision. There is no single evidence matrix a cutover gate can consume.

## 2. Business and technical value

Converts scattered evidence into one cutover-input matrix with explicit evidence-present/gap/excluded rows, so remaining risk is visible instead of implied, without rerunning or duplicating completed work.

## 3. Requirements

1. Build a matrix mapping each operational claim → **existing** M4/M5 evidence (cited by record and HEAD) → remaining gap.
2. Every row is explicitly one of: **evidence-present** (cited), **gap** (described, not filled by this registration), or **excluded** (with the reason, e.g., committed-COD contract decision, Worker Phase 2/D-02).
3. Cite prior records rather than restating or rerunning them; preserve all historical evidence by reference.
4. No behavior, schema, API, or test-file change of any kind in this registration.

## 4. Implementation scope

- One evidence-matrix document (location per §9).
- Read-only inspection of existing records and source as needed.
- Nothing else.

## 5. Dependencies

- Milestone approval (satisfied 2026-12-16).
- Parallel-safe with M6-OPS-T01–T05; outputs feed T05 smoke planning and the T08 gate.
- Explicitly **not** a dependency: committed-COD decision, Worker Phase 2, broader M5 exit acceptance.

## 6. Exact acceptance criteria

1. **Matrix complete:** every operational claim row has a status of evidence-present, gap, or excluded, with citations to specific existing M4/M5 records and HEADs (e.g., hermetic 160/0/135 and serial live 118/0 at `891748b`; T08.2 48-route matrix 97/0 at `4e29d7f2`; UD-10 10/0 at `127ca1b`; UD-11 11/0 at `47633642`; workers 4/0; bounded CPN-05/SLOT-04 at `57431b4`).
2. **Exclusions explicit:** committed-COD behavior and Worker Phase 2 rows are present and marked excluded with their gating decisions; completed M5 evidence is not reopened or re-adjudicated. Status note (2026-12-24): the committed-COD excluded row's gating decision now exists — **M6-OD-10 APPROVED to accept current behavior as the final contract** (an already-committed coupon remains redeemed after committed-COD cancellation; documentation/status only, no code/test/migration/environment/production action; any future change requires a new explicit owner decision and a separate scoped assignment) — recorded without changing this matrix's historical evidence or this task's status and counts; the Worker Phase 2 excluded rows remain gated — **M6-OD-11 APPROVED (2026-12-26) to keep Worker Expiry Phase 2 unauthorized**: D-02's Phase 1 closure is preserved, the Phase 2 dimensions (order version bump, `order_status_history`, audit-log assertions, multi-worker contention, paging, and others) remain unauthorized, folding into T06 was not selected (this task remains `COMPLETED` for its authorized evidence-matrix scope), and any future Phase 2 requires a new explicit owner decision and a separate scoped assignment.
3. **No new test implementation in this registration:** the scoped diff contains no test files, no source files, no schema or API changes; document files only.
4. **No rerun claims:** no executed test is claimed; every execution reference is cited as historical from the named record.
5. **Document validation:** Markdown structure, relative links, uniqueness of IDs, and absence of credentials/secret patterns all pass the standard documentation checks.
6. **Independent review:** independent reviewer returns ACCEPT (or ACCEPT WITH LIMITATIONS with recorded limitations) on the matrix and its citations.

## 7. Testing strategy

- NOT EXECUTED for this registration — documentation only; document validation applies.
- Any future gap-closing tests are out of scope here and require a separate scoped assignment (hermetic first; live only with a current exclusive slot, loopback disposable PostgreSQL, serial execution, exact preflight and cleanup).

## 8. Security considerations

- No production or shared database access; no real payments; no credentials or secret values in the matrix.
- Citations reference only values already published in existing reviewed records; nothing new is exposed.

## 9. Documentation requirements

- Matrix document under `docs/reviews/` when the orchestrator assigns the execution scope, or linked from the task document; preserve historical evidence by citation; no roadmap status edits by the implementor.

## 10. Explicit exclusions

- No new test implementation in this registration; no behavior, schema, or API change.
- Committed-COD cancellation coupon treatment is excluded (open business contract, M6-OD-10).
- Worker Expiry Phase 2 is excluded (D-02 remains in force; M6-OD-11).
- Completed M5 evidence is not reopened, re-adjudicated, or rerun.
- No production, production-clone, or shared-environment access; no CI workflow edits.

## 11. Authorization and gate

**COMPLETED for the authorized scope (2026-12-16):** the residual operational evidence matrix and implementation preparation are complete. The deliverable is [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md), accepted by independent re-review ([M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md](../../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md), verdict **ACCEPT**). No new test implementation occurred in this registration and no implementation is authorized or started; any new tests or gap-closing work require a separate scoped assignment from the orchestrator with its own review. This task did not reopen any completed M5 record. All execution figures in the matrix are historical citations; the matrix's GAP rows (M6OPS-EV-011, EV-014, EV-016, EV-024–029) remain **open and not completed**, and its EXCLUDED rows (EV-030–032) remain owner-gated.

**Review history (preserved):** the initial independent review returned **REJECT** on one citation-accuracy P2 (the EV-016 amount-mismatch row classification error: it incorrectly treated the executed `PAYMENT_AMOUNT_MISMATCH` detection/rejection as unproven; only audit-trail depth remained) and one precision P3 (the EV-009 signature code-name/audit phrasing: the suite asserts `INVALID_PAYMENT_SIGNATURE`, not `PAYMENT_SIGNATURE_INVALID`, and asserts no `audit_log` row). A documentation-only correction followed: EV-009 now cites `INVALID_PAYMENT_SIGNATURE` with no `audit_log` row assertion; EV-016 was narrowed to amount-mismatch **audit-trail assertion depth**, citing the executed `PAYMENT_AMOUNT_MISMATCH` rejection at `pg18_capture_webhook_reconciliation.rs:121-155`; EV-026's cross-reference was corrected consistently without changing its classification; §3/§4 wording was aligned. The independent re-review then returned **ACCEPT**. Both the rejection and the correction/re-review are preserved as history.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [TASK_INDEX.md](../TASK_INDEX.md) (M5 evidence index) · [BLOCKED.md](../BLOCKED.md) (D-02, committed-COD) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md)
- Deliverable: [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) · Acceptance: [M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md](../../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` (M6-OPS-T06) | Owner-approved planning pass; proposal document registered |
| 2026-12-16 | Registered **`READY`** (authorized scope) | Owner approved M6-OPS with amendments (M6-OD-02/03); exact acceptance criteria established in §6; scope is the evidence matrix and implementation preparation only; no implementation started |
| 2026-12-16 | **`COMPLETED`** (authorized scope only) | Evidence matrix delivered: 32 unique rows (20 EVIDENCE PRESENT / 9 GAP / 3 EXCLUDED) citing existing M4/M5 records with no new tests and no runtime claims. Initial independent review **REJECT** (citation-accuracy P2, precision P3) → documentation-only correction → independent re-review **ACCEPT**. Evidence: [matrix](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) and [independent review](../../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md). Remaining gaps open; exclusions and all other gates unchanged; no production-readiness claim |
