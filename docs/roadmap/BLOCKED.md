# Blocker Register

This register preserves unresolved decisions, divergences, missing authorization, and legacy constraints. An entry is resolved only with evidence. `PLANNED` parent tasks may contain blocked substeps; the table makes those limits explicit.

Last reviewed: **2026-12-08** (M5-T05 live coupon verification completed on the provisioned disposable environment after an orchestrator-restored reset; independent review pending).

## Active M5 blockers and open divergences

| Blocker ID | Related task IDs | Description and why progress is limited | Decision or authorization required | Work that can proceed independently | Current status |
|---|---|---|---|---|---|
| **M5-PLAN-REVIEW** | B-20.1, B-20.2, Q-1, Q-2, Q-3; downstream M5-T02/T03/T04/T07 | [M5 plan](../RUST_PORT_M5_COMMERCE_PLAN.md) says planning is complete and awaiting owner review. Proposed behavior changes are not applied and must not be represented as accepted merely because they are written. | Owner review/disposition of the M5 plan and proposed parity changes. B-20 does **not** require a separate owner policy decision; it does require the recorded plan-review gate. | Completed: the T08.1 contract baseline, hermetic fixtures, DTO/OpenAPI checks, and read-only inspection (2026-12-07) | **OPEN** |
| **B-20.1** | M5-T02, M5-T03, M5-T04, M5-T07, M5-T08 | Rust rejects submitted half arrays that differ from selected configuration arrays with `HALF_AND_HALF_TOPPING_MISMATCH`; the accepted commerce contract has no exact-array-equality rule. Four entry points are affected. | Review the proposed Rust-only reconciliation under M5-PLAN-REVIEW; then verify cart/validate/quote/checkout consistently. | Done: canonical fixture/gap registration exists in the completed T08.1 baseline (`KNOWN_CONTRACT_GAPS`) | **OPEN — RECONCILE IN M5** |
| **B-20.2** | M5-T01, M5-T02, M5-T03, M5-T04, M5-T07, M5-T08 | Active-only modifier lookup hides inactive-but-existing rows, causing `*_NOT_IN_PRODUCT` instead of canonical `*_UNAVAILABLE`. | Review the proposed loader reconciliation under M5-PLAN-REVIEW; prove all four modifier kinds without changing public active-only display. | Done: baseline fixtures and contract cases exist in the completed T08.1 baseline; existing core semantics remain intact | **OPEN — RECONCILE IN M5** |
| **Q-1** | M5-T04, M5-T06, M5-T08 | Pricing quote resolves a delivery zone but does not reject below-minimum delivery with `DELIVERY_MIN_ORDER_NOT_MET`; checkout can later reject the displayed quote. | Plan-review disposition; after implementation authorization, live quote/checkout evidence. | Done: canonical fixture and error-contract definition recorded in the completed T08.1 baseline | **OPEN — PROPOSED FIX NOT APPLIED** |
| **Q-2** | M5-T04, M5-T08 | Quote accepts an empty item list instead of the expected `400 EMPTY_CART`; cart validation's empty behavior is a separate canonical case. | Plan-review disposition and focused quote verification. | Done: canonical fixture (`empty_pricing_quote_request`) and error-contract definition recorded in the completed T08.1 baseline | **OPEN — PROPOSED FIX NOT APPLIED** |
| **Q-3** | M5-T04, M5-T07, M5-T08 | Quote/checkout use singular `CART_ITEM_UNAVAILABLE`; accepted behavior uses plural `CART_ITEMS_UNAVAILABLE`. Quote also lacks the recorded issue details. | Plan-review disposition; verify quote and checkout code/message/details independently. | Done: canonical fixtures distinguishing current and accepted outcomes recorded in the completed T08.1 baseline | **OPEN — PROPOSED FIX NOT APPLIED** |
| **UD-10** | M5-T04, M5-T07, M5-T08, M5-T08.2 | Quotes have no server identity, hash, TTL, generation, or session/cart binding; checkout independently reprices. The stale-quote acceptance criterion cannot pass without an approved policy. | Explicit owner decision on route authority, identity, TTL, binding, stale response, compatibility, and persistence. **Option D is a proposal, not approval.** | Done: T08.1 baseline records the stateless current contract and the unresolved gap; quote fixtures explicitly assert no identity fields | **BLOCKED — OWNER DECISION REQUIRED** |
| **UD-11** | M5-T02, M5-T08, M5-T08.2 | Cart has no version/`If-Match` or mutation-action response; row locking serializes writes but last writer wins, and item IDs regenerate. “Cart contracts agreed” cannot be claimed. | Explicit owner decision on ID authority, signatures, versions/preconditions, stale response, mutation fields, legacy behavior, and local versus durable undo. **Option B is a proposal, not approval.** | Done: T08.1 baseline records the current replace/clear shape and the unresolved gap; cart fixtures explicitly assert no version fields | **BLOCKED — OWNER DECISION REQUIRED** |
| **M5-LIVE-PG** | M5-T02–T04, T07, T08.2, B/Q verification; T05 lifecycle (T07) | M5 requires exact-SHA live HTTP/DB evidence for transactions, locks, idempotency, reservations, and concurrency. **Authorization granted:** on 2026-12-07 the owner instructed "proceed to next task", authorizing the disposable live phase; a loopback-only disposable PostgreSQL **18.7** cluster (PGDG, `18/main`, 127.0.0.1:5432, role `pizzora_it_admin`, admin DB `pizzora_admin`) is provisioned in the sandbox with the full bootstrap recipe in [NEXT_TASK.md](NEXT_TASK.md). Version delta vs the historical 18.6 M2/M4 environment is recorded. Boundary stays strict: loopback-only disposable, `pizzora_it_%` create/drop only, fresh fixtures, serial `--test-threads=1`, environment identity captured per run, never production or a production clone. A sandbox reset on 2026-12-08 wiped the instance once; the orchestrator restored it using the same recipe. | Environment must remain loopback-only and disposable; re-provision with the documented recipe if the sandbox resets. Remaining live work: M5-T02/T03 cart suites, then T04/T07, then T08.2; M5-T05's reservation lifecycle is T07-dependent and independent review (w1:p2) is pending. | Done: all hermetic work (T08.1 + T01/T05/T06 slices), M5-T01 live catalog (5/5), M5-T06 live zone/slot (5/5), and M5-T05 live coupons (4/4 on 2026-12-08). **No hermetic M5 authoring remains.** | **PARTIALLY RESOLVED — T01, T05, and T06 live done (T05/T06 lifecycle T07-gated); T02/T03+ live remains to be executed on the provisioned environment** |

## Preserved legacy constraints

| Blocker ID | Related task IDs | Description | Required resolution | Independent work | Current status |
|---|---|---|---|---|---|
| **UD-06** | M1-T07; any future shared-environment migration | Shared-environment migration history remains unattested. M2's owner-authorized disposable test round explicitly did not collect or settle this factual question. | Owner/DBA evidence or an explicit accepted declaration for every relevant shared environment, plus separate execution authorization. | Local/hermetic Rust work and authorized disposable tests; no shared-environment migration | **OPEN — SHARED ENVIRONMENTS OFF LIMITS** |
| **M1-OWNER-GATES** | M1-T08 | Legacy umbrella task for owner decisions remains open; current M5 examples are UD-10/UD-11. It is not a single implementation task and cannot be completed by code alone. | Explicit decision records for each remaining applicable owner gate. | Independently authorized hermetic work, of which the T08.1 baseline and T01 catalog slice are complete | **BLOCKED — UMBRELLA RECORD** |

## Accepted M4 follow-ups — not current M5 blockers

These do not reopen M4 and must not be silently implemented:

- **Q-M4.3-a / G-7:** expired-token retention remains an owner-decision-gated follow-up.
- **Bounded WS revocation:** live-connection detection within the heartbeat interval is an accepted design bound, not a defect.
- **WS graceful-shutdown drain:** recorded operations follow-up, not an M4 security-acceptance failure.
- Optional rehash-on-login and other closed-phase follow-ups remain deferred exactly as recorded in [RUST_PORT_M4_AUTH_PLAN.md](../RUST_PORT_M4_AUTH_PLAN.md).

## Resolution procedure

1. Cite the owner decision, authorization, implementation, or verification evidence.
2. Update the linked task documents and index without deleting historical evidence.
3. Move a resolved entry to the relevant completion/decision record rather than erasing its history.
4. Recompute status counts and select the next eligible task.
