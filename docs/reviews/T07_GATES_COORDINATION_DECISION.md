# M5-T07 Remaining Gates — Coordination and Owner-Decision Package

**Date:** 2026-12-10
**Branch / HEAD:** `rust-m4-auth` at `2b98443403f747a6a2e69cbb0a60e99efdb41c5b`
**Status:** T07 remains **IN_PROGRESS**. No production behavior or contract has been changed.

This package consolidates three read-only investigations and their independent reviews. It does not mark T07 complete and does not authorize implementation.

## 1. Worker-driven expiry evidence-path proposal

### Accepted evidence path

Use the existing production seam and existing workers live suite:

```text
WorkerRuntime::run_all_once
  -> ExpirySweepWorker::run_once
  -> expire_single_order (FOR UPDATE SKIP LOCKED re-check)
```

The in-process path is the production path used by the periodic worker loop. No worker binary, API harness change, or new dependency is required.

### Independent review and execution evidence

- Proposal review: **ACCEPT** — `docs/reviews/T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md`.
- Execution: all 4 workers tests passed twice by Session 1 — `docs/reviews/T07_EXPIRY_WORKER_PHASE1_EXECUTION.md`.
- Independent reproduction review: **ACCEPT** — `docs/reviews/T07_EXPIRY_WORKER_PHASE1_REVIEW.md`; full workers suite **4/0**, isolated expiry lifecycle **1/0**.

Executed assertions include: order `EXPIRED`, `reserved_qty=0`, slot decrement, gateway outbox `DISPATCHED`, notification `SENT_WS`, Redis fallback, reconciler capture, health/metrics, and graceful shutdown.

**Gate disposition:** `T07-EXPIRY-WORKER` is **RESOLVED AT CURRENT-CONTRACT SCOPE**. Phase 2 assertion-depth items are open and not covered:

- coupon reservation status `ACTIVE → EXPIRED`
- `EXPIRE_RELEASE` ledger rows
- order version bump
- `order_status_history` row
- `audit_log` `ORDER_EXPIRED` row
- coupon `usage_count` unchanged
- multi-worker `SKIP LOCKED` contention and `batch_size` paging

These require a separate bounded assertions-only correction scope if the owner wants them closed. Multi-worker contention and `batch_size` paging are optional new scope, not part of the accepted Phase 1 evidence.

## 2. Zero-total contract decision document

### Verified current behavior

Rust and Kotlin both apply `ZERO_ORDER_TOTAL` to `breakdown.total_paise` **after delivery fee and tax**. Coupon discount is capped at item subtotal; tax is computed on net taxable items before the fee. Therefore:

- Full-discount delivery: subtotal 80,000 − discount 80,000 + fee 4,000 + tax 0 = **4,000 accepted**.
- Full-discount pickup: subtotal − discount + fee 0 + tax 0 = **0 rejected**.

Payment/outbox/capture paths are coherent only for positive payable amounts. No accepted pre-/post-fee contract rule was found in the reviewed documentation.

### Options

- **Option A — final payable total > 0.** Preserve current cross-runtime behavior and explicitly document that fee-only delivery is valid when the total after fee/tax is positive. This is the recommended low-risk contract if fee-only delivery is intended.
- **Option B — net item amount > 0.** Reject fee-only orders. This changes behavior across runtimes and requires a cross-runtime migration plan plus exact code/message/details and quote behavior.
- **Option C — first-class fee-only semantics.** Keep Option A but formally define visibility, provider handling, replay/cancellation, and reporting for fee-only orders.

### Review result

**ACCEPT** — `docs/reviews/T07_ZERO_TOTAL_CONTRACT_REVIEW.md`. No corrections required. The review verified the source, cross-runtime behavior, coverage gap, and absence of an accepted pre-/post-fee rule.

**Owner decision required:** choose A/B/C; whether fee-only delivery is valid; whether quote enforces the same guard; and, if changing behavior, exact code/message/details and cross-runtime rollout.

## 3. Q-3 / B-20 gap analysis

### Confirmed gaps

- **Q-3:** quote and checkout return singular `422 CART_ITEM_UNAVAILABLE` with generic message and empty details. Accepted contract requires plural `CART_ITEMS_UNAVAILABLE` with operation-specific details: quote first-issue message + `issue_code`/`product_id`; checkout issue message only, without invented fields.
- **B-20.1:** `ensure_half_and_half_config_matches` imposes an API-only exact-array-equality restriction across cart replace, validate, quote, and checkout. It rejects config-owned custom half selections that canonical ownership/activity/membership/overlap/limit checks would allow.
- **B-20.2:** the API extended loader filters all modifier kinds with `is_active = TRUE`, preventing core from classifying present-but-inactive rows as `*_UNAVAILABLE`. The public menu's separate active-only display must remain.

### Review result

**ACCEPT** — `docs/reviews/Q3_B20_GAP_REVIEW.md`. No corrections required. The review independently confirmed all three gaps and found the plan-review framing sound: proposals are not approvals.

## 4. Independent review results

| Deliverable | Independent review | Verdict |
|---|---|---|
| Worker expiry evidence-path proposal | `T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md` | ACCEPT |
| Worker expiry Phase 1 execution | `T07_EXPIRY_WORKER_PHASE1_REVIEW.md` | ACCEPT |
| Zero-total contract decision | `T07_ZERO_TOTAL_CONTRACT_REVIEW.md` | ACCEPT |
| Q-3/B-20 parity gap analysis | `Q3_B20_GAP_REVIEW.md` | ACCEPT |

No P0/P1/P2 findings and no required implementation corrections were returned by these reviews.

## 5. Updated dependency graph

```text
T07-EXPIRY-WORKER (RESOLVED at current-contract scope)
  -> optional Phase 2 assertions-only correction scope (owner decision)

T07-ZERO-TOTAL (OPEN)
  -> owner selects A/B/C + fee-only validity + quote parity + error details + rollout
  -> M5 plan review if behavior changes
  -> focused COD/Razorpay/replay/cancellation/capture tests
  -> independent review
  -> commit/push

Q-3-A (proposed)
  -> M5 plan review
  -> quote first-issue + plural code + details; checkout plural code + message only
  -> independent review and commit/push

B-20.1-A (proposed)
  -> M5 plan review
  -> remove API-only exact-array restriction; preserve canonical core checks
  -> four-entry-point matrix
  -> independent review and commit/push

B-20.2-A (proposed)
  -> M5 plan review
  -> validation lookup sees inactive-existing rows; public display stays active-only
  -> inactive-vs-foreign matrix + soft-view ordering
  -> independent review and commit/push
```

T07 remains open for zero-total and Q-3/B-20 gates; do not treat current-contract acceptance as those decisions.

## 6. Proposed next implementation tasks

1. **T07-ZERO-TOTAL-DECISION implementation (conditional on owner choice).**
   - Option A: document and test fee-only delivery semantics without changing current behavior.
   - Option B: implement net-item-amount guard with exact code/message/details and quote alignment.
   - Option C: define first-class fee-only semantics and provider handling, then implement focused lifecycle tests.

2. **T07-EXPIRY-WORKER-PHASE2 (optional).**
   - Add assertions-only coverage for the six Phase 2 dimensions listed above.
   - Keep multi-worker contention and `batch_size` paging out unless separately authorized.

3. **Q-3-A error-contract reconciliation.**
   - Implement plural code with operation-specific details after plan review.

4. **B-20.1-A exact-config reconciliation.**
   - Remove the API-only exact-array restriction while preserving canonical core checks.

5. **B-20.2-A validation/display separation.**
   - Retain inactive-existing rows for validation classification without exposing them publicly.

Each task must follow implementation → tests → independent review → final verification → roadmap update → commit → push. No task is authorized merely by this document.

## 7. Decisions requiring owner approval

1. **Zero-total:** Option A, B, or C; whether fee-only delivery is valid; whether quote enforces the same guard; exact error code/message/details and cross-runtime rollout if behavior changes.
2. **Worker Phase 2:** whether the six assertion-depth items should be implemented now, and whether multi-worker contention/`batch_size` paging should be included.
3. **Q-3:** exact first-issue details contract; no invented checkout fields.
4. **B-20.1:** whether config-owned custom half subsets are accepted when canonical checks pass.
5. **B-20.2:** whether inactive-existing rows become visible to validation lookup without entering public display.
6. **M5 plan review:** whether the three scoped reconciliations are approved or current divergences are accepted.
7. **Rollback scope:** any production change rolls back as a source revert; no data migration is implied.

Until those decisions are explicit, no production behavior should change.
