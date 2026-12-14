# M5 Exit Review — Commerce APIs Evidence Bundle

| Field | Value |
|---|---|
| Date | 2026-12-14 |
| Review HEAD | `8ba3ec67f870a8d89d7f27ab475c578f8272052a` (`rust-m4-auth`, synchronized with `origin/rust-m4-auth`) |
| Final matrix SHA | `4e29d7f2c332a0c49e9e04a9dc911859c7563424` |
| Status | **READY FOR OWNER EXIT REVIEW — M5 EXIT NOT CLAIMED** |
| Purpose | Present the evidence required for M5 exit review and owner acceptance, including every remaining gate and limitation. |

## 1. Executive status

- Active registered project tasks: **56** (64 registered minus 8 cancelled).
- Completed and accepted registered tasks: **46** (**82.1%**).
- Active remaining tasks: **13** (4 in progress, 3 planned, 4 blocked, 2 ready before Q-2 was completed; no ready tasks now).
- M5 completed tasks: **10 of 17** (**58.8%**).
- Final exact-SHA commerce matrix: **97 passed / 0 failed**, independently reproduced and reviewed **ACCEPT**.
- Static/hermetic verification at final matrix: **155 passed / 0 failed / 114 ignored across 56 groups**.
- OpenAPI documentation now covers all **48** commerce routes.
- Final disposable database inventory: **zero `pizzora_it_%` databases** after exact-name cleanup.

M5 exit is **not** claimed by this bundle. UD-10/UD-11 and CPN-05/SLOT-04 expiry-release limitations remain explicit.

## 2. Completed M5 work and evidence

| Task / scope | Evidence and acceptance |
|---|---|
| M5-T08.1 commerce contract baseline | Completed; independent verification and deterministic fixture/harness. |
| M5-T01 catalog/product APIs | Completed with hermetic + live evidence and independent review. |
| M5-T02 cart create/update/read/replace-clear | Completed for current contract only; independent **ACCEPT**. UD-11 remains open. |
| M5-T03 cart validation and persistence | VAL-01–05 completed after B-20.2/B-20.1; final merged live 37/0. |
| Q-3 unavailable-item contract | Implemented `4eadf47`; independent **ACCEPT** `03865ff`; plural `CART_ITEMS_UNAVAILABLE`, operation-specific details. |
| B-20.2 inactive-row validation lookup | Implementation `fc4c85d`, correction `91d11a`; independent re-review **ACCEPT** `a119fcdc`; merged live 33/0. |
| B-20.1 exact-config half-and-half | Implementation `f14f97b`; independent **ACCEPT WITH LIMITATIONS** `4595c1a`; merged live 37/0. |
| D-01 zero-total Option A | Documentation/tests `b4a6a1a`; independent **ACCEPT** `6cae44d`; live 6/0 and merged 43/0. |
| Q-1 delivery-minimum quote | Implementation `d83f2e6`; independent **ACCEPT** `3d2dcaa`; live 3/0 plus regression suites and merged 46/0. |
| Q-2 empty quote | Implementation `fb8e6b2`; independent **ACCEPT** `d1d1917`; live 1/0 plus regression suites and merged 47/0. |
| T08.2 inventory/recipe prerequisite | Implementation `412be16`; independent **ACCEPT** `8d6a71c`; live 5/0 plus checkout regressions 16/0. |
| T08.2 OpenAPI expansion | Implementation `a924c8c`; independent **ACCEPT** `9ed6fdd`; 48/48 routes documented and hermetic 17/0. |
| T08.2 final exact-SHA matrix | Execution at `4e29d7f`: live **97/0** and independent **ACCEPT**; no P0/P1/P2 findings; four P3 records retained. |

## 3. Final exact-SHA matrix evidence

- Static gates: `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` both passed.
- Hermetic workspace: **155 passed / 0 failed / 114 ignored across 56 groups**.
- Focused contracts: catalog **6/0**, coupons **3/0**, delivery **4/0**, commerce **17/0**.
- Live matrix: **97 passed / 0 failed** across catalog, cart, validation, coupons, delivery, quote, checkout, Phase 8, Q-1/Q-2/Q-3, B-20.1/B-20.2, D-01, owner inventory/recipes, HTTP contracts, VAL-03/VAL-04, workers, capture, and retry.
- All 48 `COMMERCE_ROUTES` have executed evidence or an explicit blocked limitation.
- Independent review reproduced the complete matrix and found no P0/P1/P2 findings. Four P3 records are retained in `M5_T08_2_FINAL_INDEPENDENT_REVIEW.md`.
- Exact-name database cleanup completed with zero `pizzora_it_%` databases and zero active non-idle sessions.

Primary evidence: `docs/reviews/M5_T08_2_FINAL_MATRIX_REPORT.md`, `docs/reviews/M5_T08_2_FINAL_INDEPENDENT_REVIEW.md`, and `docs/reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md`.

## 4. OpenAPI/DTO completeness

`src/openapi.rs` now documents all 48 commerce routes, including the exact 20 previously missing entries:

- categories/products/variants/images item routes;
- crusts and toppings list/create/update routes;
- coupons item update/delete routes;
- delivery-zone and scheduled-slot item update/delete routes;
- inventory item update route.

Independent proof confirmed all 48 path/method pairs and all 20 additions. Existing document content and production behavior were not changed. Focused hermetic contracts passed: commerce **17/0**, catalog **6/0**, delivery **4/0**.

## 5. Remaining registered M5 tasks

| Task | Status | Exact remaining criterion |
|---|---|---|
| M5-T04 pricing quote APIs | `IN_PROGRESS` | QUOTE-04 identity/TTL/binding/stale behavior is blocked by UD-10. Q-1/Q-2/Q-3 and QUOTE-01–03 are complete. |
| M5-T05 coupons and discounts | `IN_PROGRESS` | CPN-05 reservation lifecycle is PARTIALLY SATISFIED; expiry-release assertion is missing. Owner acceptance is not separately recorded. |
| M5-T06 delivery zones and slots | `IN_PROGRESS` | SLOT-04 reservation lifecycle is PARTIALLY SATISFIED; expiry-release assertion is missing. Owner acceptance is not separately recorded. |
| M5-T07 checkout and order creation | `IN_PROGRESS` | Only UD-10 quote verification remains. CHK-01–06 and Q-3/B-20/D-01 are accepted. |
| M5-T08 parent contract/integration evidence | `PLANNED` | T08.1/T08.2 are complete, but the parent requires remaining T04/T05/T06/T07 and UD-10/UD-11 resolution. |
| UD-10 | `BLOCKED` | Owner must decide quote identity, TTL, binding, stale response, route authority, compatibility, and persistence. Option D is only a proposal. |
| UD-11 | `BLOCKED` | Owner must decide cart identity/versioning, preconditions, mutation responses, undo, and migration behavior. Option B is only a proposal. |

## 6. Lifecycle and business-contract limitations

### CPN-05 — PARTIALLY SATISFIED

- Satisfied: pending reservation, commit on success, failure-then-cancel release, and usage-on-commit behavior.
- Missing: expiry-release assertion and `EXPIRE_RELEASE` ledger evidence.
- Business-contract question: committed-COD cancellation keeps the already-committed coupon redeemed (`COMMITTED` and `usage_count=1` after cancellation). This behavior is recorded, not altered, and must not be treated as a settled release policy.

### SLOT-04 — PARTIALLY SATISFIED

- Satisfied: COD commit, Razorpay-pending active reservation, failure/cancel release, and in-use delete guard.
- Missing: expiry-release lifecycle evidence for scheduled-slot reservations.

Worker Expiry Phase 2 and contention/paging remain **not authorized** under D-02.

## 7. UD-10 and UD-11 owner decisions required

- **UD-10:** no quote identity/hash/generation/TTL/binding/stale policy is implemented. QUOTE-04 and full M5 exit cannot be claimed until an explicit owner decision is recorded.
- **UD-11:** no cart version/`If-Match`/mutation-response/undo policy is implemented. Current-cart contracts were accepted only at current-contract scope; cart versioning remains open.
- Neither proposal is an approval. No UD implementation was started.

## 8. M5 exit criteria checklist

| Criterion | State |
|---|---|
| Q-1/Q-2/Q-3 fixed and proven | **SATISFIED** with independent reviews and integrated evidence. |
| B-20.1/B-20.2 fixed and proven | **SATISFIED** with independent reviews and integrated evidence. |
| D-01 zero-total disposition | **SATISFIED** under approved Option A with ZT-A tests. |
| T08.1 deterministic contract baseline | **SATISFIED**. |
| T08.2 exact-SHA live matrix | **SATISFIED** with **97/0** and independent **ACCEPT**. |
| All 48 OpenAPI commerce routes documented | **SATISFIED** with independent route-pair proof. |
| CPN-05 reservation lifecycle | **PARTIALLY SATISFIED**; expiry-release missing. |
| SLOT-04 reservation lifecycle | **PARTIALLY SATISFIED**; expiry-release missing. |
| UD-10 quote identity/stale policy | **BLOCKED — OWNER DECISION REQUIRED**. |
| UD-11 cart version/mutation/undo policy | **BLOCKED — OWNER DECISION REQUIRED**. |
| Worker Expiry Phase 2 | **NOT AUTHORIZED** under D-02. |
| M5 exit and owner acceptance | **PENDING — separate owner decision required.** |

## 9. Owner exit decision requested

Please choose one:

1. **Accept M5 for exit at current scope**, explicitly recording UD-10/UD-11 and CPN-05/SLOT-04 as open limitations rather than completed criteria.
2. **Keep M5 open** until UD-10 and UD-11 are decided and the CPN-05/SLOT-04 expiry-release assertions are separately authorized and executed.

This bundle does not infer or manufacture acceptance. If M5 exit is accepted at current scope, record the decision explicitly and do not relabel the blocked criteria as completed.
