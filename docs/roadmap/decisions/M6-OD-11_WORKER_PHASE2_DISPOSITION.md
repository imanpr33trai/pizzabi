# M6-OD-11 — Worker Expiry Phase 2 Disposition Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-11** |
| Status | **APPROVED — WORKER EXPIRY PHASE 2 REMAINS UNAUTHORIZED (owner, 2026-12-26).** The disposition preserves **D-02's Phase 1 closure**: order version bump, `order_status_history`, `audit_log` assertions, multi-worker contention, paging, and **any other Phase 2 dimensions remain unauthorized**. The bounded CPN-05/SLOT-04 expiry-release work **does not reopen Phase 2**. Documentation-only: **no implementation, schema change, test change, environment work, production action, production-readiness, or cutover authority follows** |
| Owner disposition | Recorded 2026-12-26: **M6-OD-11 APPROVED — keep Worker Expiry Phase 2 unauthorized.** Unselected alternatives: **authorize a separate bounded future Phase 2 task** (D-11.2), **fold dimensions into T06** (D-11.3), and **leave open** (D-11.4) — all preserved in §3 |
| Related records | [BLOCKED.md](../BLOCKED.md) row T07-EXPIRY-WORKER (**D-02**: Phase 2 not authorized) · [T07_EXPIRY_WORKER_EVIDENCE_PATH.md](../../reviews/T07_EXPIRY_WORKER_EVIDENCE_PATH.md) §7 dimension inventory · [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) rows M6OPS-EV-021, EV-024–029 · [M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md) · bounded CPN-05/SLOT-04 record at `57431b4` · [M6-OD-04](M6-OD-04_WORKER_RELIABILITY.md) supervisor approval (separate) |
| Baseline | Branch `rust-m4-auth`, HEAD `df9ecbe3d5b0210fd8833498ba623d27aafa0f8b` |
| Grounding | [BLOCKED.md](../BLOCKED.md) T07-EXPIRY-WORKER ("D-02 approved closure at Phase 1 scope. Phase 2 and contention/paging are not authorized"); [NEXT_TASK.md](../NEXT_TASK.md) ("Worker Phase 2: **not authorized (D-02)**... The bounded CPN-05/SLOT-04 work does not reopen Phase 2"); the bounded CPN-05/SLOT-04 acceptance record at `57431b4` |

> **Read this first.** This decision records a **disposition only**: Worker Expiry Phase 2 **remains unauthorized**, exactly as D-02 left it. It is **documentation-only** — it authorizes **no implementation, no schema change, no test change, no environment work, no production action, no production-readiness claim, and no cutover authority**, and none occurs. **Any future Phase 2 authorization requires a new explicit owner decision and a separate scoped assignment.**

## 1. Problem statement

Worker-driven order expiry was accepted at **Phase 1 scope** under **D-02** (worker-driven expiry lifecycle executed and independently accepted; workers live suite 4/0 within the final M5 matrix at `891748b`). D-02 explicitly left six assertion-depth dimensions and optional contention/paging **uncovered and unauthorized**: `orders.version` increment, `order_status_history` and `audit_log` rows on the expiry path, multi-worker `SKIP LOCKED` contention, `batch_size` paging, and related fault/timing hardening ([T07_EXPIRY_WORKER_EVIDENCE_PATH.md](../../reviews/T07_EXPIRY_WORKER_EVIDENCE_PATH.md) §7; [BLOCKED.md](../BLOCKED.md) T07-EXPIRY-WORKER). The separately authorized bounded CPN-05/SLOT-04 expiry-release scope at `57431b4` covered **only its authorized subset** and **did not reopen Phase 2**. The owner has now recorded the standing disposition explicitly: **Phase 2 remains unauthorized** (M6-OD-11), so the question is settled as a recorded decision rather than an open implication.

## 2. Current record (grounded, unchanged)

| Source | Recorded state |
|---|---|
| [BLOCKED.md](../BLOCKED.md) T07-EXPIRY-WORKER | "**D-02 approved closure at Phase 1 scope. Phase 2 and contention/paging are not authorized.**" The six items are known open assertion-depth gaps, **not defects**; the bounded CPN-05/SLOT-04 scope at `57431b4` "covers only its authorized subset and does not reopen Phase 2." |
| [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) | EV-021: Phase 1 expiry **EVIDENCE PRESENT**; EV-024–029: order version/status-history/audit depth, contention, paging, and fault/timing hardening — all **GAP** rows with "next gate = M6-OD-11 / D-02". |
| [M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md) / bounded CPN-05/SLOT-04 record at `57431b4` | Worker-driven expiry accepted at Phase 1 scope; the bounded assertions did **not** change committed-COD behavior, worker scheduling, or authorize Phase 2. |
| [M6-OD-04_WORKER_RELIABILITY.md](M6-OD-04_WORKER_RELIABILITY.md) | Bounded supervisor architecture approved 2026-12-18 as design policy **only** — it neither authorizes Phase 2 assertions nor changes this disposition. |

## 3. Options and trade-offs

### D-11.1 Keep Worker Expiry Phase 2 unauthorized — **SELECTED (owner, 2026-12-26)**

| Aspect | Content |
|---|---|
| **Decision** | Phase 2 remains **unauthorized**, preserving D-02's Phase 1 closure exactly: the six assertion-depth dimensions, multi-worker contention, paging, and any other Phase 2 dimensions **stay uncovered and unauthorized**. |
| **Trade-offs** | Zero cost and no risk of scope creep into a completed M5 record; the dimensions remain **recorded gaps, not defects**, and stay visible in the T06 matrix and the T08 gate. The expiry path's deeper state assertions remain unproven until a future decision changes that. |

### D-11.2 Authorize a separate bounded future Phase 2 task — **unselected**

A new bounded, assertions-only Phase 2 task (order version/status-history/audit assertions, contention, paging) would be created as a separate roadmap task.

- **Trade-offs:** would close the recorded gaps, but it is **new test/verification work on a completed M5 record**: it requires a **new explicit owner decision, a scoped assignment, implementation/tests, compatibility/rollback analysis, and independent review** — and it must not be presented as necessary to satisfy any completed M5 criterion. **Not selected on 2026-12-26**; it remains available **only** through that future path.

### D-11.3 Fold the dimensions into T06 — **unselected**

Extend [M6-OPS-T06](../tasks/M6-OPS-T06.md) to close the dimension gaps within its scope.

- **Trade-offs:** would reuse the existing T06 vehicle, but **T06 is `COMPLETED` for its authorized evidence-matrix scope** — folding new assertion work in would require an **explicit T06 scope amendment** and a new owner decision, and it would convert a documentation-only completed task into test work. **Not selected on 2026-12-26.**

### D-11.4 Leave the question open — **unselected**

Record no disposition and leave Phase 2's status implied by D-02 alone.

- **Trade-offs:** zero effort, but leaves the standing boundary implicit rather than explicitly recorded, which weakens the T08 gate's input clarity. **Not selected on 2026-12-26** — the owner recorded the disposition explicitly instead.

## 4. Selected option — recorded effect (owner, 2026-12-26)

1. **Phase 2 remains unauthorized**, preserving D-02's Phase 1 closure: **order version bump, `order_status_history`, `audit_log` assertions, multi-worker contention, paging, and any other Phase 2 dimensions remain unauthorized and uncovered.**
2. **The bounded CPN-05/SLOT-04 expiry-release work does not reopen Phase 2** — its authorized subset at `57431b4` stands alone, exactly as recorded.
3. **The unselected alternatives remain recorded:** D-11.2 (separate bounded future Phase 2 task — requires a **new explicit owner decision, scoped assignment, implementation/tests, compatibility/rollback analysis, and independent review**), D-11.3 (T06 fold — requires an **explicit T06 scope amendment** and is not selected because T06 is `COMPLETED` for its authorized evidence-matrix scope), and D-11.4 (leave open).
4. **Documentation-only:** this disposition authorizes **no implementation, no schema change, no test change, no environment work, no production action, no production-readiness claim, and no cutover authority** — and none occurs.
5. **Recording scope:** the T06 matrix GAP rows (M6OPS-EV-024–029), the register, and roadmap synchronization reflecting this disposition are **orchestrator actions outside this assignment**; this package records the disposition itself.

## 5. Scope and exclusions

- **In scope:** the Phase 2 disposition (documentation only), grounded in the D-02/T06/M5 records of §2.
- **Out of scope / not authorized:** any implementation (including assertion-only test work); any schema change (including any new migration); any test change; any environment, staging, shared-environment, or production operation; any production-readiness or production-cutover authority; any Worker Phase 2 work; any committed-COD change; any edit to M1-T07/M1-T08, the T06 matrix, the register, or other decisions; any M6-OD-09 advancement.
- **No other boundary is affected:** M6-OD-04 (bounded supervisor design policy), M6-OD-05/06/07/08 (their approved policies/paths), M6-OD-09 (cutover boundary), and M6-OD-10 (committed-COD contract) are unaffected by this disposition.

## 6. Implementation consequences

1. **None now.** The disposition is documentation-only; **no code, test, schema, or environment work follows**.
2. **T08 gate input:** the T08 gate records Phase 2 as **explicitly unauthorized by recorded owner disposition (M6-OD-11, 2026-12-26)** — an explicit recorded boundary rather than an open question. Any Phase 2 dimension remains a listed limitation until the D-11.2 path is taken.
3. **Future Phase 2 path (if ever desired):** new explicit owner decision → separate scoped assignment → implementation/tests → compatibility/rollback analysis → independent review. **None of that is authorized or scheduled by this decision.**

## 7. Acceptance criteria

1. The disposition is recorded exactly as in §4 (this package) and is **citable by the T08 gate** as the Worker Phase 2 boundary.
2. **No implementation, schema change, test change, or environment work occurs** from this decision — verified by the absence of any such change in the repository record.
3. D-02's Phase 1 closure and the bounded CPN-05/SLOT-04 boundary are **preserved unchanged**; no completed M5 record is reopened.
4. The unselected alternatives (D-11.2, D-11.3, D-11.4) remain recorded, and **any future Phase 2 work requires the D-11.2 path**: a new explicit owner decision and separate scoped assignment.
5. Independent review **ACCEPT** (or ACCEPT WITH LIMITATIONS recorded) covers this disposition record; the full verification lifecycle remains mandatory.
6. **No task becomes `READY` or completes from this package alone.**

## 8. Boundaries

- **No production-readiness or production-cutover authority** arises from this decision; **the M6-OD-09 boundary is unaffected**.
- **M6-OD-10 (committed-COD contract) and the T06 excluded-row boundaries are unaffected**; the T06 GAP rows (M6OPS-EV-024–029) remain recorded gaps with M6-OD-11/D-02 as their gate.
- **M6-OD-04 (supervisor design policy), M6-OD-05/06/07/08 are unaffected** and remain separate decisions/inputs.
- **No environment access, no credential handling, and no production operation** occur or are authorized.

## 9. Current decision state

**APPROVED — WORKER EXPIRY PHASE 2 REMAINS UNAUTHORIZED (owner, 2026-12-26), preserving D-02's Phase 1 closure.** Order version bump, `order_status_history`, `audit_log` assertions, multi-worker contention, paging, and any other Phase 2 dimensions **remain unauthorized and uncovered**; the bounded CPN-05/SLOT-04 expiry-release work **does not reopen Phase 2**. The decision is **documentation-only**: no implementation, schema change, test change, environment work, production action, production-readiness claim, or cutover authority follows, and none occurs. **Any future Phase 2 work requires a new explicit owner decision and a separate scoped assignment** with implementation, tests, compatibility/rollback analysis, and independent review (the D-11.2 path). **The M6-OD-09 boundary, M6-OD-10 contract, and T06 excluded-row boundaries are unaffected**, and T06 matrix/register/roadmap synchronization reflecting this disposition is an orchestrator action outside this assignment.
