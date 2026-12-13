# M5 CPN-05 / SLOT-04 Lifecycle Acceptance Reconciliation

| Field | Value |
|---|---|
| Date | 2026-12-12 |
| Baseline HEAD | `6e32d5ecf406c2d5365fb31f91221b4af939e332` (`rust-m4-auth`) |
| Scope | **Read-only acceptance-evidence reconciliation.** No task-status change, no implementation, no new tests, no database access. |
| Related tasks | [M5-T05](../roadmap/tasks/M5-T05.md) / CPN-05; [M5-T06](../roadmap/tasks/M5-T06.md) / SLOT-04; [M5-T07](../roadmap/tasks/M5-T07.md) / worker expiry Phase 1 |
| Decision boundary | Worker-expiry Phase 2 and contention/paging remain **not authorized** under D-02. |
| Status effect | **None.** CPN-05 and SLOT-04 remain open criteria inside their `IN_PROGRESS` parent tasks. This record does not approve or complete them. |

## 1. Purpose

This record preserves the evidence-based classification of existing independently accepted lifecycle evidence against the CPN-05 and SLOT-04 acceptance criteria. It distinguishes accepted Phase 1/current-contract behavior from missing Phase 2 assertions and from a separate business-contract question.

## 2. CPN-05 — coupon reservation lifecycle

**Classification: `PARTIALLY SATISFIED`.**

| Criterion | Classification | Exact evidence |
|---|---|---|
| Pending Razorpay reservation is `ACTIVE`; redemption and `usage_count` are zero | **SATISFIED** | `rust/crates/pizzora-api/tests/pg18_m5_checkout_lifecycle.rs:429-435`; `rust/crates/pizzora-api/tests/pg18_m5_zero_total.rs:624-627` |
| Successful checkout commits the reservation and increments `usage_count` only at commit | **SATISFIED for observed paths** | COD: `pg18_m5_zero_total.rs:511-514`; Razorpay success: `:572-575`; captured Razorpay: `:790-793` |
| Payment failure leaves the pending reservation intact before cancellation | **SATISFIED** | `pg18_m5_checkout_lifecycle.rs:438-460` |
| Pending Razorpay cancellation releases the reservation without usage increment | **SATISFIED** | `pg18_m5_checkout_lifecycle.rs:503-506`; `pg18_m5_zero_total.rs:664-667` |
| Expiry releases the reservation | **NOT SATISFIED** | Worker-expiry Phase 1 did not assert coupon reservation status or `EXPIRE_RELEASE` ledger rows. This is one of the six open Phase 2 assertion-depth gaps under D-02. |
| Cancellation of a **committed COD** reservation releases the coupon | **PARTIALLY SATISFIED / BUSINESS-CONTRACT QUESTION** | Current accepted COD behavior keeps the already-committed coupon redeemed after cancellation: `pg18_m5_zero_total.rs:578-591` asserts reservation `COMMITTED` and usage `(1,1)` after cancellation. This may be intended committed-COD economics, but it does not literally prove “release on cancel” for a committed reservation. |

### CPN-05 exact gaps

1. Missing Phase 2 assertion: coupon reservation status transition on expiry and `EXPIRE_RELEASE` ledger evidence.
2. Missing contract clarification: whether committed-COD cancellation must release the committed coupon reservation and decrement usage, or whether retaining the redeemed coupon is the accepted committed-COD behavior.

## 3. SLOT-04 — scheduled-slot reservation lifecycle

**Classification: `PARTIALLY SATISFIED`.**

| Criterion | Classification | Exact evidence |
|---|---|---|
| COD success commits the slot reservation and increments `reserved_count` | **SATISFIED** | `pg18_m5_zero_total.rs:517-522`; `pg18_m5_checkout_lifecycle.rs:567-568` |
| Razorpay pending checkout creates an `ACTIVE` reservation and increments `reserved_count` | **SATISFIED** | `pg18_m5_checkout_lifecycle.rs:429-433`; `pg18_m5_zero_total.rs:629-633` |
| Payment failure leaves the active reservation and `reserved_count` intact before cancellation | **SATISFIED** | `pg18_m5_checkout_lifecycle.rs:438-460` |
| Razorpay cancellation releases the active reservation | **SATISFIED** | `pg18_m5_checkout_lifecycle.rs:508-509`; `pg18_m5_zero_total.rs:668-675` |
| COD cancellation releases the committed slot | **SATISFIED** | `pg18_m5_zero_total.rs:582-590`; `pg18_m5_checkout_lifecycle.rs:611-612` |
| Expiry releases the reservation | **NOT SATISFIED** | Worker-expiry Phase 1 asserted order expiry and slot decrement but not the full slot-reservation release lifecycle. This is among the six open Phase 2 assertion-depth gaps under D-02. |
| In-use slot deletion guard | **SATISFIED** | Accepted M5-T06 evidence: `pg18_m5_slot04_boundary_in_use_delete_guard` proves in-use deletion returns `409 SLOT_IN_USE` and unused deletion succeeds. |

### SLOT-04 exact gap

Missing Phase 2 assertion: expiry-release lifecycle evidence for scheduled-slot reservations. No implementation or test is authorized under D-02.

## 4. Worker-expiry Phase 2 boundary

Under owner decision D-02, worker-driven expiry is closed at Phase 1/current-contract scope. The following remain **unauthorized**:

- coupon reservation status transition on expiry;
- `EXPIRE_RELEASE` ledger assertions;
- order version/status-history/audit assertions;
- coupon `usage_count` unchanged assertion;
- multi-worker `SKIP LOCKED` contention;
- `batch_size` paging coverage.

No Phase 2 implementation or test may be started without new explicit owner authorization.

## 5. T08.2 planning input

Final planning must separately state:

1. **Accepted Phase 1/current-contract behavior:** the SATISFIED rows above.
2. **Missing Phase 2 assertions:** expiry-release evidence for coupon and slot reservations.
3. **Business-contract question:** committed-COD cancellation coupon treatment.

These must not be collapsed into a claim that CPN-05 or SLOT-04 is complete.

## 6. Status boundary

- CPN-05 remains an open criterion in `M5-T05`.
- SLOT-04 remains an open criterion in `M5-T06`.
- Neither parent task status is changed by this record.
- This record is not an approval, acceptance decision, or authorization for Phase 2 work.
