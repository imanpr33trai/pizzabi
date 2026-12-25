# M6-OD-10 — Committed-COD Coupon Contract Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-10** |
| Status | **APPROVED — CURRENT BEHAVIOR ACCEPTED AS THE FINAL CONTRACT (owner, 2026-12-24).** Documentation-only contract decision: **no code change, no test change, no migration, no environment work, and no production action is authorized or performed** |
| Owner disposition | Recorded 2026-12-24: **M6-OD-10 APPROVED — accept current behavior as the final contract.** Unselected alternatives: **require a behavior change via separate owner-scoped amendment** (D-10.2) and **leave open** (D-10.3) — both preserved in §3 |
| Related records | [M6-OPS-T06](../tasks/M6-OPS-T06.md) evidence matrix row **M6OPS-EV-030** (EXCLUDED, gated on this decision) · [M1-T08](../tasks/M1-T08.md) umbrella (committed-COD treatment listed) · [M5-T05](../tasks/M5-T05.md) / [M5-T07](../tasks/M5-T07.md) coupon lifecycle records · `RUST_PORT_M2_REPORT.md` §B (UD-06 attestation PARTIAL, documented) |
| Baseline | Branch `rust-m4-auth`, HEAD `9da78fa58a95de6713d18c306693fac03ebced2d` |
| Grounding | [BLOCKED.md](../BLOCKED.md) row COMMITTED-COD-COUPON-TREATMENT (OPEN — business-contract decision required); [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) M6OPS-EV-017/EV-030; [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md) boundary note; [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md) ZT-A evidence |

> **Read this first.** This decision records a **business-contract choice only**. It is **documentation-only**: it authorizes **no code change, no test change, no migration, no environment work, and no production action**, and none occurs. **Any future change to this behavior requires a new explicit owner decision and a separate scoped assignment** with implementation, tests, compatibility/rollback analysis, and independent review. **No production-readiness or production-cutover authority arises from it; the M6-OD-09 boundary is unaffected; Worker Phase 2 is unaffected.**

## 1. Problem statement

When an order paid by **cash on delivery (COD)** is **committed** and subsequently **cancelled**, the coupon that was applied and already **committed (redeemed)** at checkout has, per current implemented behavior, **remained redeemed** — it is not restored or re-credited. [BLOCKED.md](../BLOCKED.md) row COMMITTED-COD-COUPON-TREATMENT records that this behavior exists, that **no code behavior was claimed correct or changed**, and that whether it is the final business contract was unresolved. The T06 evidence matrix carries the same question as **excluded row M6OPS-EV-030**, gated on exactly this decision. The owner has now resolved the business question.

**Distinction preserved (grounded in ZT-A evidence):** cancellation **does** release coupon reservations that are still **active/reserved** (D-01 zero-total evidence ZT-A-02/08/10: "cancellation releases active inventory/coupon/slot"). The decided contract concerns only a coupon that has already passed the **committed/redeemed** boundary before the committed-COD cancellation. These are two different lifecycle states and must not be conflated.

## 2. Current contract record (grounded, unchanged)

| Source | Recorded behavior |
|---|---|
| [BLOCKED.md](../BLOCKED.md) COMMITTED-COD-COUPON-TREATMENT | "Current behavior keeps an already-committed coupon redeemed after committed-COD cancellation. Whether that is the final business contract is unresolved; no code behavior is claimed correct or changed." Any behavior change would require a separately scoped contract amendment, tests, review, and compatibility/rollback analysis. |
| [M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md](../../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) M6OPS-EV-030 | Current behavior **recorded** (already-committed coupon kept after committed-COD cancellation); **no correctness claim**; classification **EXCLUDED** pending this decision. |
| [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md) | The bounded CPN-05/SLOT-04 expiry-release scope **did not change committed-COD behavior**. |
| [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md) | Cancellation releases **active/reserved** inventory/coupon/slot — the distinct lifecycle state, not the committed-redeemed state. |

## 3. Options and trade-offs

### D-10.1 Accept current behavior as the final contract — **SELECTED (owner, 2026-12-24)**

| Aspect | Content |
|---|---|
| **Decision** | The current behavior — **an already-committed coupon remains redeemed after a committed-COD cancellation** — is accepted as the **final contract**. |
| **Trade-offs** | Zero implementation/test/migration cost and no behavior risk; the redemption already reflected a discount actually applied to a committed order. Customers who cancel a committed-COD order do not recover the coupon. The contract is now explicit rather than incidental. |

### D-10.2 Require a behavior change via separate owner-scoped amendment — **unselected**

Change the behavior (e.g., restore/re-credit or reinstate the coupon when a committed-COD order is cancelled).

- **Trade-offs:** arguably more customer-favorable, but it is a **behavior change to a money-adjacent business rule**: it would require a **new explicit owner decision, a separate scoped assignment, implementation, tests, compatibility/rollback analysis, and independent review**, plus client-contract impact assessment. **Not selected on 2026-12-24**; it remains available **only** through that future path.

### D-10.3 Leave open — **unselected**

Keep the question unresolved and the BLOCKED row open.

- **Trade-offs:** zero cost, but leaves a money-adjacent business rule permanently ambiguous for the T08 gate and future operations. **Not selected on 2026-12-24.**

## 4. Selected option — recorded effect (owner, 2026-12-24)

1. **The current behavior is the final contract:** an already-committed coupon **remains redeemed** after a committed-COD cancellation. This is now an **explicit, recorded business decision**, not an incidental behavior.
2. **Documentation-only:** this decision authorizes **no code change, no test change, no migration, no environment work, and no production action** — and none occurs. Current implemented behavior is exactly what this decision accepts.
3. **Future change path:** any future change to this contract requires a **new explicit owner decision** and a **separate scoped assignment** with implementation, tests, compatibility/rollback analysis, and independent review — the D-10.2 path, which remains recorded as unselected.
4. **Recording scope:** the T06 matrix row (M6OPS-EV-030) and register/roadmap synchronization reflecting this disposition are **orchestrator actions outside this assignment**; this package records the contract decision itself.

## 5. Scope and exclusions

- **In scope:** the committed-COD coupon contract disposition (documentation only), grounded in the records of §2.
- **Out of scope / not authorized:** any code or test change; any migration; any environment, staging, shared-environment, or production operation; any production-readiness or production-cutover authority; any Worker Phase 2 work; any Ktor-retirement work; any edit to M1-T03/M1-T07/M1-T08, the T06 matrix, the register, or other decisions.
- **No other lifecycle state is affected:** active/reserved coupon reservations continue to be released on cancellation per the existing D-01/CPN evidence; this decision changes nothing about reservation, expiry-release, or any other coupon behavior.

## 6. Implementation consequences

1. **None now.** The contract decision is documentation-only; implemented behavior already matches the accepted contract, so **no code, test, migration, or environment work follows**.
2. **T08 gate input:** the T08 gate records this contract as **decided** (final contract accepted 2026-12-24), removing the committed-COD row from the open-limitation list — while every other T08 input keeps its own state.
3. **Future change path (if ever desired):** new explicit owner decision → separate scoped assignment → implementation → tests → compatibility/rollback analysis → independent review. **None of that is authorized or scheduled by this decision.**

## 7. Acceptance criteria

1. The contract decision is recorded exactly as in §4 (this package) and is **citable by the T08 gate** as the committed-COD coupon contract.
2. **No code, test, migration, or environment change occurs** from this decision — verified by the absence of any such change in the repository record.
3. Implemented behavior is **unchanged** and now matches the accepted contract by construction (the decision accepts existing behavior; it does not direct any change).
4. The unselected alternatives (D-10.2, D-10.3) remain recorded, and **any future change requires the D-10.2 path**: a new explicit owner decision and separate scoped assignment.
5. Independent review **ACCEPT** (or ACCEPT WITH LIMITATIONS recorded) covers this contract record; the full verification lifecycle remains mandatory.
6. **No task becomes `READY` or completes from this package alone.**

## 8. Boundaries

- **No production-readiness or production-cutover authority** arises from this decision; **the M6-OD-09 boundary is unaffected**.
- **Worker Phase 2 remains unaffected and unauthorized.**
- **M6-OD-08 (UD-06 evidence path) and M6-OD-07 (staging) are unaffected** and remain separate decisions/inputs.
- **No environment access, no credential handling, and no production operation** occur or are authorized.

## 9. Current decision state

**APPROVED — CURRENT BEHAVIOR ACCEPTED AS THE FINAL CONTRACT (owner, 2026-12-24).** An already-committed coupon **remains redeemed after a committed-COD cancellation**, and this behavior is now the **explicit final business contract**. The decision is **documentation-only**: no code change, no test change, no migration, no environment work, and no production action is authorized or performed, and implemented behavior already matches the accepted contract. **Any future change requires a new explicit owner decision and a separate scoped assignment** with implementation, tests, compatibility/rollback analysis, and independent review (the D-10.2 path). **No production-readiness or production-cutover authority arises; the M6-OD-09 boundary and Worker Phase 2 are unaffected.** T06 matrix and register/roadmap synchronization reflecting this disposition are orchestrator actions outside this assignment.
