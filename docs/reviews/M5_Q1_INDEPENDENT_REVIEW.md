# Independent Review — Q-1 Delivery-Minimum Quote Parity

- **Review date:** 2026-12-12
- **Worktree / branch:** `/workspace/worktree/pizzabi-m5-q1`, `m5-q1-impl`
- **Reviewed implementation:** `d83f2e6c1e09f2a8272eaeb5ab5d1a54c3670713`
- **Diff range:** `6e32d5e..d83f2e6c1e09f2a8272eaeb5ab5d1a54c3670713`
- **Approved contract:** D-05 in `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§9 and 11; task spec `docs/roadmap/tasks/Q-1.md`; implementor evidence `docs/reviews/M5_Q1_IMPLEMENTATION_REPORT.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for Q-1.

## Verdict

**ACCEPT**

Q-1 implements the approved delivery-minimum quote parity at exactly the established zone-resolution boundary. The production change compares the pre-discount `evaluated.subtotal_paise` against the zone minimum for delivery only, after the zone fetch and before fee assignment/coupon validation, and returns checkout's exact 422 `DELIVERY_MIN_ORDER_NOT_MET` message and `min_order_paise` detail. Pickup, unserviceable-zone behavior, fee/zone semantics, integer-paise arithmetic, and checkout are unchanged. The focused boundary matrix and both existing quote suites pass live, the B-20.2 regression passes, and all offline gates pass. No implementation corrections are required.

## Scope and behavior-of-record verification

The complete diff contains exactly seven authorized files:

- `rust/crates/pizzora-api/src/services/pricing.rs`
- `rust/crates/pizzora-api/tests/common/m5/contract.rs`
- `rust/crates/pizzora-api/tests/pg18_m5_q1_delivery_minimum.rs` (new)
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs`
- `rust/crates/pizzora-api/tests/pg18_m5_quote_checkout_consistency.rs`
- `docs/roadmap/tasks/Q-1.md`
- `docs/reviews/M5_Q1_IMPLEMENTATION_REPORT.md`

There is no `checkout.rs`, `catalog.rs`, core, migration, Android, or shared-roadmap change. `error.rs` is untouched. The Q-3 unavailable-contract assertions and D-01 zero-total tests are not altered.

The production change is only the new delivery-minimum block in `services/pricing.rs`. It:

1. executes only for delivery after a zone has resolved;
2. leaves `ZONE_UNSERVICEABLE` ahead of minimum evaluation;
3. compares the pre-discount evaluated subtotal with `min_order_paise` using integer paise;
4. returns 422 `DELIVERY_MIN_ORDER_NOT_MET` with message `Minimum order amount for delivery to {pincode} is Rs {min_order_paise / 100}.` and decimal-string detail `min_order_paise`;
5. assigns delivery fee and resolves the response zone only after the minimum is met.

That matches the existing accepted Rust checkout block at `checkout.rs:201-214` in status, code, message form, detail, comparison basis, and fee-assignment order. Kotlin `PricingService.kt:106-135` independently confirms the same behavior-of-record placement and pre-discount basis; the assignment explicitly uses the accepted Rust checkout message form rather than Kotlin's area-name formatting.

## Boundary and parity evidence

The focused suite and reconciled existing suites prove:

- **Below minimum:** 19_999 versus 20_000 returns 422 `DELIVERY_MIN_ORDER_NOT_MET` with message `Minimum order amount for delivery to 560001 is Rs 200.` and detail `min_order_paise=20000`. Checkout with identical inputs returns the identical code, message, and details, and `SELECT count(*) FROM orders` remains zero. Additional below-minimum cases are covered at subtotal 80_000 versus minimum 100_000 in quote core and subtotal 10_000 versus minimum 20_000 in the consistency suite.
- **Exact minimum:** 20_000 succeeds 200 with the zone attached, fee 4_000, tax 1_000, and total 25_000.
- **Above minimum:** 20_001 succeeds 200 with fee 4_000, tax 1_000, and total 25_001, preserving the existing integer rounding behavior.
- **Pre-discount basis:** subtotal 35_000 with a flat 20_000 coupon still succeeds even though payable items fall to 15_000; the exact breakdown is discount 20_000, fee 4_000, tax 750, total 19_750. This proves comparison is against pre-discount subtotal rather than post-discount payable amount.
- **Pickup unchanged:** the same 19_999 item succeeds for pickup with no zone, fee 0, tax 1_000, total 20_999.
- **Unserviceable unchanged:** delivery to unzoned 560009 returns 422 `ZONE_UNSERVICEABLE` with `pincode=560009` before minimum evaluation.
- **Fulfillment-specific control:** the below-minimum item that succeeds for pickup is still rejected for delivery.

The Q-2 empty-items observation is preserved on the zone-free path: an empty delivery quote with no address and no pincode still returns 200, subtotal 0, fee 0, total 0, and no `EMPTY_CART` guard. A zone-resolving empty quote now encounters Q-1 minimum enforcement first, as expected; Q-2 itself remains separately open and was not changed or deleted. Q-3's canonical plural unavailable-item assertions remain intact and passed within the consistency suite. D-01 zero-total tests are untouched, and the new quote check does not affect their fee-only quote (subtotal 40_000 above the default minimum) or their checkout-only minimum case.

## Findings

| ID | Severity | Finding | Required for acceptance |
|---|---|---|---|
| Q1-R-F01 | P3 | The pre-discount coupon case proves quote behavior directly and confirms checkout's unchanged basis by source inspection; it is not a second live quote/checkout coupon-parity assertion. The required below-minimum parity assertion is present and passed. | No |
| Q1-R-F02 | P3 | Q-2's empty-items behavior remains an accepted open observation rather than being fixed: zone-free empty delivery quote still returns 200. This is explicitly preserved and is outside Q-1. | No |
| Q1-R-F03 | P3 | D-01's zero-total live suite was not rerun in this assignment; its file is unchanged and the new quote guard does not affect its fixtures. Only the four authorized live suites are claimed. | No |

No P0, P1, or P2 findings were found. No corrections are required for Q-1 acceptance.

## Independently executed commands and results

Cargo commands ran from `/workspace/worktree/pizzabi-m5-q1/rust`; Git commands from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 108 ignored across 54 groups**, independently tallied |
| `cargo test -p pizzora-api --test pg18_m5_q1_delivery_minimum --all-features --locked --no-run` | exit 0; focused suite compiled successfully |
| `git diff --check` | exit 0 |
| `git diff --check 6e32d5e..d83f2e6c1e09f2a8272eaeb5ab5d1a54c3670713` | exit 0 |

### Authorized live suites

All ran separately and serially from `/workspace/worktree/pizzabi-m5-q1/rust` with `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'` and `--ignored --test-threads=1`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_q1_delivery_minimum --all-features --locked -- --ignored --test-threads=1` | exit 0; **3 passed / 0 failed**, 2.24s |
| `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.72s |
| `cargo test -p pizzora-api --test pg18_m5_quote_checkout_consistency --all-features --locked -- --ignored --test-threads=1` | exit 0; **3 passed / 0 failed**, 2.29s |
| `cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.73s |

Required live total: **10 passed / 0 failed**. No other live suite was run.

## Live environment and cleanup evidence

- Environment identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`, `rolcanlogin=t`.
- Initial and immediate pre-live checks found zero `pizzora_it_%` databases and no other active session on `pizzora_admin` or `pizzora_it_%`.
- After the four suites, the sole leftover was **`pizzora_it_8dc6d48dacdb`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_8dc6d48dacdb";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Remaining limitations and acceptance boundary

Only the four authorized live suites are claimed. The three P3 observations above remain documented and non-blocking. Independent review acceptance is not owner acceptance. No branch was pushed and no production/test code was modified by the reviewer.
