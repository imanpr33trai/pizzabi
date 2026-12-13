# Independent Review — Q-2 Empty-Cart Quote Behavior

- **Review date:** 2026-12-13
- **Worktree / branch:** `/workspace/worktree/pizzabi-m5-q2`, `m5-q2-impl`
- **Reviewed implementation:** `fb8e6b2184e00e0e930159aa2e9c48b842fd0330`
- **Diff range:** `7107a4d..fb8e6b2184e00e0e930159aa2e9c48b842fd0330`
- **Approved contract:** D-05 in `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§9 and 11; task spec `docs/roadmap/tasks/Q-2.md`; implementor evidence `docs/reviews/Q2_EMPTY_CART_IMPLEMENTATION.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for Q-2.

## Verdict

**ACCEPT**

The implementation adds exactly the approved quote-only empty-item guard: direct HTTP 400 `EMPTY_CART` with the exact accepted message and empty details. It is the first statement in `PricingService::quote_price`, before modifier-feature checks, parsing, DB acquisition, address lookup, and zone resolution. Nonempty quote behavior and accepted Q-1 delivery-minimum enforcement remain unchanged. Empty cart validation remains a separate canonical 200 response with no persisted cart/order. All offline gates and the three authorized live suites pass independently. No corrections are required.

## Scope and contract verification

The complete diff contains exactly six authorized files:

- `rust/crates/pizzora-api/src/services/pricing.rs`
- `rust/crates/pizzora-api/tests/common/m5/contract.rs`
- `rust/crates/pizzora-api/tests/pg18_m5_q2_empty_cart.rs` (new)
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs`
- `docs/roadmap/tasks/Q-2.md`
- `docs/reviews/Q2_EMPTY_CART_IMPLEMENTATION.md`

There are no checkout, core, `error.rs`, catalog, migration, Android, or shared-roadmap changes. `git diff --check` is clean for the worktree and full range.

The production change is only the early guard in `quote_price` at `services/pricing.rs:59-64`:

```rust
if request.items.is_empty() {
    return Err(ApiError::validation(
        "EMPTY_CART",
        "At least one cart item is required for a pricing quote.",
    ));
}
```

`ApiError::validation` maps to `StatusCode::BAD_REQUEST` (`error.rs:72-73`), producing direct HTTP 400 with nested code `EMPTY_CART`, exact message `At least one cart item is required for a pricing quote.`, and an empty details map. The guard precedes `ensure_modifier_features_enabled`, core parsing/merging, `pool.acquire()`, catalog lookup, address resolution, and zone resolution. Kotlin `PricingService.kt:39-45` confirms the behavior of record has the same quote-entry empty-items guard and exact message.

Q-1's delivery-minimum block remains unchanged at `pricing.rs:169-186`, after zone resolution and before fee assignment. Q-3's plural unavailable-quote contract remains unchanged at `pricing.rs:77-89`. Cart validation is not routed through the new quote guard.

## Focused-test and regression verification

The focused live test proves all requested properties through the real HTTP router:

1. **Guard ordering:** an empty delivery quote with a nonexistent random address UUID still returns 400 `EMPTY_CART`; address lookup/ownership/zone behavior cannot mask the boundary response.
2. **Exact envelope:** HTTP 400, code `EMPTY_CART`, exact message, empty details, nonempty correlation ID, and nonempty timestamp.
3. **Nonempty behavior preserved:** one ordinary delivery item returns 200 with one item, subtotal 40000, discount 0, tax 2000, fee 4000, total 46000, and a resolved delivery zone, preserving nonempty and Q-1 behavior.
4. **Separate cart-validation contract:** empty cart validation returns 200 with `cart_id=null`, no items, zero subtotal/count, `all_available=true`, zero unavailable count, and zero carts/orders in the database.

The existing quote-core error matrix now expects canonical 400 `EMPTY_CART` on its zone-free empty path, while all other Q-1/Q-3 pricing and error coverage remains. Existing cart-validation VAL-01/VAL-02 coverage passes unchanged.

The Q-2 contract note preserves the historical zero-value quote baseline in its comment, records implementation at the Q-2 HEAD under D-05, and does not claim independent review acceptance; the task and implementation records explicitly leave independent review and shared-roadmap consolidation pending.

## Findings

| ID | Severity | Finding | Required for acceptance |
|---|---|---|---|
| Q2-R-F01 | P3 | Guard ordering is proven behaviorally with a nonexistent address rather than by tracing database calls. This is sufficient and avoids test instrumentation, but the proof is route-outcome based. | No |
| Q2-R-F02 | P3 | The contract note records implementor live results and now has independent reproduction; its wording records resolution under D-05 without claiming independent acceptance. No change is required. | No |

No P0, P1, or P2 findings were found. No implementor corrections are required.

## Independently executed commands and results

Cargo commands ran from `/workspace/worktree/pizzabi-m5-q2/rust`; Git commands from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 109 ignored across 55 groups**, independently tallied |
| `cargo test -p pizzora-api --test pg18_m5_q2_empty_cart --all-features --locked --no-run` | exit 0; focused suite compiled successfully |
| `git diff --check` | exit 0 |
| `git diff --check 7107a4d..fb8e6b2184e00e0e930159aa2e9c48b842fd0330` | exit 0 |

### Authorized live suites

All ran separately and serially from `/workspace/worktree/pizzabi-m5-q2/rust` with `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'` and `--ignored --test-threads=1`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_q2_empty_cart --all-features --locked -- --ignored --test-threads=1` | exit 0; **1 passed / 0 failed**, 0.43s |
| `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.09s |
| `cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | exit 0; **3 passed / 0 failed**, 1.73s |

Required live total: **6 passed / 0 failed**. No other live suite was run.

## Live environment and cleanup evidence

- Environment identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`, `rolcanlogin=t`.
- Initial and immediate pre-live checks found zero `pizzora_it_%` databases and no other active session on `pizzora_admin` or `pizzora_it_%`.
- After the three suites, the sole leftover was **`pizzora_it_e97fd59dfac9`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_e97fd59dfac9";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Remaining limitations and acceptance boundary

Only the three authorized live suites are claimed. The P3 observations above remain documented and non-blocking. Independent review acceptance is not owner acceptance. No branch was pushed and no production/test code was modified by the reviewer.
