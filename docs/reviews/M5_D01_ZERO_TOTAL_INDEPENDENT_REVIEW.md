# Independent Review — D-01 / T07-ZERO-TOTAL Option A

- **Review date:** 2026-12-12
- **Worktree / branch:** `/workspace/worktree/pizzabi-m5-d01-review`, `m5-d01-impl`
- **Reviewed implementation:** `b4a6a1a8c022ec305edf174086cc336b25032e2f`
- **Diff range:** `47b6968..b4a6a1a8c022ec305edf174086cc336b25032e2f`
- **Approved contract:** D-01 Option A and D-05 in `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§4, 9, 11; `docs/reviews/T07_ZERO_TOTAL_OPTION_A_CONTRACT.md`; implementation evidence `docs/reviews/T07_ZERO_TOTAL_OPTION_A_TEST_EVIDENCE.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for D-01.

## Verdict

**ACCEPT**

The implementation is exactly the approved documentation-plus-focused-tests scope. The accepted contract record matches D-01 Option A, the six focused tests genuinely cover ZT-A-01 through ZT-A-12, all payment activity uses the in-memory Razorpay gateway, and assertions prove database, payment, attempt, outbox, inventory, coupon, slot, and lifecycle state rather than HTTP status alone. No production behavior was changed and no invented contract was introduced. Offline gates, focused compilation, and the authorized focused live suite all pass independently.

## Scope and contract verification

The complete diff contains exactly three new files:

- `rust/crates/pizzora-api/tests/pg18_m5_zero_total.rs`
- `docs/reviews/T07_ZERO_TOTAL_OPTION_A_CONTRACT.md`
- `docs/reviews/T07_ZERO_TOTAL_OPTION_A_TEST_EVIDENCE.md`

There are no production, existing-test, migration, Android, core, or shared-roadmap changes. `git diff --check` is clean for both the worktree and the full range.

The contract record matches D-01 Option A exactly:

- Checkout rejects iff `(subtotal_paise - discount_paise) + delivery_fee_paise + tax_paise <= 0`.
- Fee-only delivery with a positive serviceable fee is valid.
- Zero-final-total pickup/delivery is rejected with 422 `ZERO_ORDER_TOTAL`.
- Pricing quote remains stateless and has no zero-total guard.
- Delivery minimum is distinct, uses pre-discount subtotal, and returns `DELIVERY_MIN_ORDER_NOT_MET`.

Source confirmation is consistent: `checkout.rs:352-357` retains the final-payable-total guard after fee/tax assembly; `pricing.rs` returns the breakdown without a zero guard; `checkout.rs:201-210` checks `evaluated.subtotal_paise < min_order_paise` before coupon pricing and zero-total evaluation; `pricing.rs:223-227` computes the final total from net items, fee, and tax.

## ZT-A coverage verification

The focused suite contains six ignored tests and maps to the twelve approved matrix elements as follows:

| Matrix | Independent evidence |
|---|---|
| ZT-A-01 | Full-discount delivery COD creates `PLACED`; exact DB order money is subtotal 40000, discount 40000, fee 4000, tax 0, total 4000; payment and attempt are exactly 4000; two inventory reservations are `COMMITTED`; on-hand/reserved inventory, committed coupon redemption, and committed slot state are asserted. |
| ZT-A-02 | Full-discount delivery Razorpay creates `PENDING_PAYMENT`; order money, payment, and attempt are exactly 4000; `PAYMENT_GATEWAY_ORDER_REQUESTED` outbox amount is 4000; `srv.gateway.created_orders()` is empty before dispatch; active inventory/coupon/slot reservations are asserted. |
| ZT-A-03 | Delivery fee is set to zero by test fixture; full-discount delivery is rejected 422 `ZERO_ORDER_TOTAL` for COD and Razorpay with the exact message; complete no-residue checks cover orders, payments, attempts, inventory reservations, coupon reservations/redemptions, slot reservations, order-linked inventory ledger, and gateway outbox. |
| ZT-A-04 | Full-discount pickup is rejected 422 `ZERO_ORDER_TOTAL` for COD and Razorpay with the same complete no-residue and gateway-empty assertions. |
| ZT-A-05 | Partial-discount delivery creates exact order money 40000 − 10000 + 4000 + 1500 = 35500 and payment amount 35500. |
| ZT-A-06 | Partial-discount pickup creates exact order money 40000 − 10000 + 0 + 1500 = 31500 and payment amount 31500. |
| ZT-A-07 | COD cancellation yields cancelled order/payment/attempt, `RESTORED` reservations, restored inventory quantities, `CANCEL_RESTORE` ledger evidence, and `RELEASED` slot with reserved count zero. The test records, rather than reinvents, the current COD behavior of keeping the already-committed coupon redeemed. |
| ZT-A-08 | Razorpay pending cancellation yields cancelled order/payment/attempt, released inventory/coupon/slot state, restored inventory, `RELEASE` ledger evidence, and unchanged zero coupon usage. |
| ZT-A-09 | After in-memory outbox dispatch, the gateway has exactly one order for 4000. A supplied 3999 capture returns `PAYMENT_AMOUNT_MISMATCH` and leaves pending state/captured amount unchanged. Exact 4000 capture transitions to `PLACED`, records payment/attempt captured state, commits inventory/coupon/slot, and leaves exactly one gateway order. |
| ZT-A-10 | Both lifecycle tests prove accepted same-key replay returns the same order without duplicates. COD also proves terminal replay after cancellation plus changed-payload `IDEMPOTENCY_CONFLICT`; Razorpay proves terminal replay after cancellation. |
| ZT-A-11 | Full-discount delivery quote returns 200 with subtotal 40000, discount 40000, fee 4000, tax 0, total 4000; no checkout/coupon residue is created. |
| ZT-A-12 | The zone minimum is raised to 50000 above the 40000 pre-discount subtotal. Checkout returns 422 `DELIVERY_MIN_ORDER_NOT_MET` with detail `min_order_paise=50000`, before coupon reservation or zero-total evaluation, and leaves no residue. |

The `InMemoryRazorpayGateway` is confirmed in `tests/common/mod.rs`; no real provider is used. The capture seam uses the production `CLIENT_VERIFY` source and the existing payment-service capture path.

## Findings

| ID | Severity | Finding | Required for acceptance |
|---|---|---|---|
| D01-R-F01 | P3 | ZT-A-10's changed-payload `IDEMPOTENCY_CONFLICT` case is asserted on the COD lifecycle only; Razorpay asserts accepted and terminal replays but not changed-payload conflict. This matches the approved matrix wording, which calls out COD for the changed-payload case. | No |
| D01-R-F02 | P3 | Rejected-checkout residue assertions cover all commerce/payment/outbox/lifecycle tables relevant to the matrix but count rows globally. This is safe under the harness's fresh per-test disposable database model and follows the inherited M5 test pattern. | No |
| D01-R-F03 | P3 | The evidence record's branch-status wording says “three owned uncommitted files,” written before the implementation commit was created. The committed range itself is correct and contains exactly those three files. | No |

No P0, P1, or P2 findings were found.

## Independently executed commands and results

Cargo commands ran from `/workspace/worktree/pizzabi-m5-d01-review/rust`; Git commands from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 101 ignored across 52 groups**, independently tallied |
| `cargo test -p pizzora-api --test pg18_m5_zero_total --all-features --locked --no-run` | exit 0; focused suite compiled successfully |
| `git diff --check` | exit 0 |
| `git diff --check 47b6968..b4a6a1a8c022ec305edf174086cc336b25032e2f` | exit 0 |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_zero_total --all-features --locked -- --ignored --test-threads=1` | exit 0; **6 passed / 0 failed**, 3.04s |

All six focused tests passed individually. No other live suite was run.

## Live environment and cleanup evidence

- Environment identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`, `rolcanlogin=t`.
- Preflight before the focused live run found zero `pizzora_it_%` databases, no other active session on `pizzora_admin` or `pizzora_it_%`, and no running test process.
- After the focused run, the sole leftover was **`pizzora_it_a5eb79781f9e`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_a5eb79781f9e";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Remaining limitations and acceptance boundary

The P3 observations above remain documented but do not block acceptance. This is independent review acceptance, not owner acceptance. No branch was pushed and no other worktree or production/test code was modified.
