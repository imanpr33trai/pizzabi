# Independent Re-review — B-20.2 Corrections

- **Review date:** 2026-12-11
- **Worktree / branch:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202`, `m5-b202-impl`
- **Implementation / original review / correction:** `fc4c85dd1799da67ea929852d2433fe4b5ed72b1` / `d7cefec5ce8a5881bfc07121734ed8345d0921ee` / `91d11a15e60484811d4ad6dbad8cb26e7b57474b`
- **Complete reviewed range:** `7e538f1..91d11a15e60484811d4ad6dbad8cb26e7b57474b`
- **Findings re-reviewed:** B202-R-F01 through F03 against `d7cefec5ce8a5881bfc07121734ed8345d0921ee..91d11a15e60484811d4ad6dbad8cb26e7b57474b`
- **Approved contract:** D-04B Option A and D-05; corrected evidence in `docs/reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md`
- **Reviewer changes:** no production or test code changed. This new re-review is the only reviewer-authored artifact; `B20_2_INDEPENDENT_REVIEW.md` is unchanged.

## Verdict

**ACCEPT**

All three findings from the original REQUEST CHANGES review are resolved. Source inspection and independent execution confirm direct HTTP 400 canonical inactive-modifier errors on hard paths, soft HTTP 200 inactive-half validation, preserved foreign/ownership/active-mismatch behavior, active-only public display, and a fully green reconciled existing live matrix. Formatting, Clippy, hermetic workspace tests, both authorized live suites, and diff checks all pass. No corrections remain required in the assigned scope.

## Scope and history verification

The complete range contains eight files: the two authorized production files (`pizzora-api/src/error.rs` and `services/cart.rs`), three owned test files, the B-20.2 task record, the implementor evidence, and the preserved original review. The correction-only range contains seven files and does not touch the original review.

`git diff --exit-code d7cefec..91d11a -- docs/reviews/B20_2_INDEPENDENT_REVIEW.md` exits 0, proving the original review is unchanged. No `pricing.rs`, `checkout.rs`, `catalog.rs`, core source, migration/schema, Android, or shared-roadmap file appears in the complete diff. B-20.1's active-config exact-array rule remains present and tested.

## B202-R-F01 — RESOLVED: direct canonical hard-path envelopes

`pizzora-api/src/error.rs:153-169` now explicitly maps exactly these four variants:

- `DomainError::CheeseUnavailable`
- `DomainError::SauceUnavailable`
- `DomainError::StandardToppingUnavailable`
- `DomainError::HalfAndHalfUnavailable`

The grouped arm delegates each variant's own `code` and `message` to `ApiError::validation(code, message)`. No other DomainError variant was added to the arm, and the generic fallback remains unchanged for unrelated variants.

The focused helper is now `expect_inactive_hard_error` (`pg18_m5_b202_inactive_modifiers.rs:151-158`). It requires HTTP 400 with `kind.inactive_code()` and an exact resolved-row message. The four-kind loop applies it independently to replace, quote, and checkout, covering all 12 inactive hard-path combinations. It no longer accepts `VALIDATION_ERROR` or a canonical code embedded in a message prefix. Foreign cases still require direct 400 `CHEESE_NOT_IN_PRODUCT`, `SAUCE_NOT_IN_PRODUCT`, `STANDARD_TOPPING_NOT_IN_PRODUCT`, and `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` as applicable.

The reconciled pre-existing hard-write matrix independently requires the four direct codes and exact messages such as `Cheese Smoked-{tag} is currently unavailable.` and `Half-and-half config SplitOff-{tag} is currently unavailable.` Both suites passed live, confirming the nested wire responses rather than merely inspecting the mapping. No inactive case returned 422 or `VALIDATION_ERROR`.

## B202-R-F02 — RESOLVED: inactive-half validate reaches soft evaluation

`ensure_half_and_half_config_matches` (`services/cart.rs:519-554`) retains the required order and boundaries:

1. Missing configs continue to soft evaluation.
2. Wrong-product configs still return direct `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` before any activity check.
3. Present inactive configs now `continue`, bypassing the helper's hard rejection and exact-array comparison.
4. Active configs still undergo the unchanged exact left/right array comparison and return `HALF_AND_HALF_TOPPING_MISMATCH` on mismatch.

Replace still runs core FK validation before this helper (`cart.rs:408-412`), so hard writes reject inactive configs in core with the direct canonical error. Direct validate calls the helper and then `evaluate_cart_for_api` (`cart.rs:488-500`), allowing an inactive config to produce a soft issue. The focused matrix now calls `expect_soft_unavailable` for **all four** inactive kinds, including half config, and its independent live run passed 2/0.

The pre-existing soft matrix also proves the inactive half case returns `HALF_AND_HALF_UNAVAILABLE` naming `SplitOff-{tag}` without raising the active-config mismatch error. Its active-config mismatch pin remains at `pg18_m5_cart_validation.rs:951-971`. The focused public-menu/soft-view test still passes, proving inactive public rows remain excluded while persisted soft views resolve them and standard toppings retain canonical ordering.

## B202-R-F03 — RESOLVED: existing matrix reconciled without lost coverage

`pg18_m5_cart_validation.rs` now asserts direct 400 inactive codes and exact resolved-row hard messages, plus inactive soft messages naming `Smoked-{tag}`, `Pesto-{tag}`, `Jalapeno-{tag}`, and `SplitOff-{tag}`. The superseded active-only/422/generic-divergence comments were corrected.

Coverage was strengthened rather than waived:

- `pg18_m5_val01_validate_is_read_only` still proves `cart_id=null` and byte-for-byte persisted-cart preservation.
- Foreign references remain distinct from inactive-existing rows.
- Rejected writes still leave no additional cart rows; the focused matrix also proves failed writes/checkouts leave zero cart items/orders.
- Active-config exact-array mismatch still returns `HALF_AND_HALF_TOPPING_MISMATCH`.
- Soft validation still checks unavailable counts, zero unavailable-line subtotals, quantity, issue codes/messages, read-only behavior, and a valid priced control.

Independent execution of the complete existing suite now gives **3 passed / 0 failed**: read-only, soft issue matrix, and hard write matrix all pass individually.

## Independently executed commands and results

Cargo commands ran from `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202/rust`; Git commands ran from the worktree root.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 92 ignored across 50 test-result groups**, independently tallied |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.50s |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | exit 0; **3 passed / 0 failed**, 2.29s |
| `git diff --check` | exit 0 |
| `git diff --check 7e538f1..91d11a15e60484811d4ad6dbad8cb26e7b57474b` | exit 0 |
| `git diff --check d7cefec5ce8a5881bfc07121734ed8345d0921ee..91d11a15e60484811d4ad6dbad8cb26e7b57474b` | exit 0 |
| `git diff --exit-code d7cefec5ce8a5881bfc07121734ed8345d0921ee..91d11a15e60484811d4ad6dbad8cb26e7b57474b -- docs/reviews/B20_2_INDEPENDENT_REVIEW.md` | exit 0; original review unchanged |

## Live environment and cleanup evidence

- Environment: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`.
- Initial preflight and the immediate pre-live check both found zero `pizzora_it_%` databases. The two suites ran separately and serially with `--ignored --test-threads=1`.
- The only leftover from this re-review was **`pizzora_it_81b5c8983932`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_81b5c8983932";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` remains present and no role was altered or dropped.

## Remaining findings and acceptance boundary

**No remaining P0, P1, P2, or P3 findings in the assigned scope. No implementor corrections are required.**

Only the two explicitly authorized live suites are claimed; this verdict makes no broader live-matrix or owner-acceptance claim. Independent re-review acceptance is separate from owner acceptance. No branch was pushed and shared `rust-m4-auth` was not modified.
