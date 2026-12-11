# Independent Review — B-20.2 Inactive-Modifier Validation Lookup

- **Review date:** 2026-12-11
- **Worktree / branch:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202`, `m5-b202-impl`
- **Reviewed implementation:** `fc4c85dd1799da67ea929852d2433fe4b5ed72b1`
- **Diff range:** `7e538f1..fc4c85dd1799da67ea929852d2433fe4b5ed72b1`
- **Approved contract:** D-04B Option A and D-05 in `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§8, 9, 11; `docs/roadmap/tasks/B-20.2.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file.

## Verdict

**REQUEST CHANGES**

The loader reconciliation is correctly implemented and scoped: inactive rows now reach core, foreign references remain distinguishable, public display stays active-only, and persisted soft views retain inactive rows in canonical order. However, the implementation does **not** yet satisfy the approved canonical `*_UNAVAILABLE` outcomes across all four entry points:

1. Inactive hard failures on cart replace, quote, and checkout expose HTTP 400 `error.code = VALIDATION_ERROR`; the canonical code is only prefixed to the message. Kotlin exposes HTTP 400 with the direct `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, or `HALF_AND_HALF_UNAVAILABLE` code.
2. Direct validation of an inactive half-and-half config returns a hard 400 instead of the canonical soft validation view returned for the other modifier kinds and by Kotlin.
3. The required pre-existing live suite is red: `pg18_m5_cart_validation` finishes **1 passed / 2 failed**. Its stale pre-B-20.2 expectations and comments require coordinated reconciliation; they must not be treated as proof that the loader change itself is wrong.

The focused suite passes because it explicitly pins these divergences rather than the canonical contract. The open acceptance boxes in the task record are therefore justified, and completion cannot be accepted yet.

## Scope and source verification

The reviewed diff contains exactly five files:

- `rust/crates/pizzora-api/src/services/cart.rs`
- `rust/crates/pizzora-api/tests/common/m5/contract.rs`
- `rust/crates/pizzora-api/tests/pg18_m5_b202_inactive_modifiers.rs`
- `docs/roadmap/tasks/B-20.2.md`
- `docs/reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md`

`cart.rs:203-330` is the only production change. It removes the active-only predicate from the cheese, sauce, standard-topping, and half-and-half validation lookup queries while retaining `ORDER BY sort_order ASC, name ASC` for every query. `standard_topping_order` is built from those unfiltered, canonically ordered rows (`cart.rs:263-298`). No public-menu query, core source, migration/schema, B-20.1 rule, Q-3 code, or Android file is in the diff. `git diff --check 7e538f1..fc4c85d` exits 0.

The focused live matrix (`pg18_m5_b202_inactive_modifiers.rs:435-499`) executes all four modifier kinds through replace, validate, quote, and checkout, with inactive-existing and foreign cases. Independently observed behavior is:

| Case | Replace / quote / checkout | Validate |
|---|---|---|
| Inactive cheese, sauce, standard topping, half config | 400 `VALIDATION_ERROR`; canonical code and resolved name only in `error.message` | Cheese/sauce/standard: 200 soft `*_UNAVAILABLE` issue with resolved name. Half config: 400 direct `HALF_AND_HALF_UNAVAILABLE` |
| Foreign / not-in-product reference | 400 direct canonical `*_NOT_IN_PRODUCT` code | 200 soft canonical `*_NOT_IN_PRODUCT` issue with placeholder |

Failed writes leave no cart items and failed checkouts leave no orders. The second focused test (`:501-676`) independently confirms that public menu responses exclude all four inactive kinds before and after deactivation, while GET cart after deactivation resolves inactive cheese/sauce/standard/half rows by name and marks them unavailable. Standard toppings remain in `sort_order ASC, name ASC` order with both inactive and active rows present.

These observations prove that the loader correction works. They also prove that the wire-envelope and validate-path corrections remain incomplete.

## Finding B202-R-F01 — P1: hard paths hide the canonical code inside a generic envelope

Core constructs the four dedicated variants with their canonical code and message (`pizzora-core/src/cart_validation.rs:507-612`; variant declarations in `pizzora-core/src/error.rs:40-51`). But `pizzora-api/src/error.rs:153-163` handles only `DomainError::Validation`, `Unprocessable`, `Conflict`, and `InvalidObjectKey` explicitly; all four inactive variants fall through to:

```rust
other => Self::validation("VALIDATION_ERROR", other.to_string()),
```

Consequently, `error.code` is `VALIDATION_ERROR`, and the `Display` implementation supplies text such as `HALF_AND_HALF_UNAVAILABLE: ...` in `error.message`.

This is not Kotlin parity. `CartService.validateModifierRefs` throws `ValidationException` with direct codes (`backend/.../cart/CartService.kt:360-415`), `ValidationException` is HTTP 400 (`backend/.../core/error/ErrorHandling.kt:25-29`), and the response uses `cause.code` directly (`ErrorHandling.kt:82-108`). The required status is **400**, not 422, but the code must be the direct canonical `*_UNAVAILABLE` value.

The focused helper `expect_inactive_hard_classification` (`pg18_m5_b202_inactive_modifiers.rs:142-159`) entrenches the defect by requiring `VALIDATION_ERROR` and merely checking that the message starts with the canonical code. Its 2/0 result therefore does not prove canonical hard-path envelopes.

### Direct HTTP response-envelope evidence

An additional reviewer probe against the reviewed binary sent `PUT /api/v1/cart` with inactive half config `ProbeSplitOff`. The result was HTTP 400 with this exact error object:

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "HALF_AND_HALF_UNAVAILABLE: Half-and-half config ProbeSplitOff is currently unavailable.",
    "details": {}
  }
}
```

This directly resolves the candidate finding: the canonical classification reaches core, but the public hard-path error code is wrong.

## Finding B202-R-F02 — P1: inactive half-config validate is hard, not soft

`validate_cart` calls `ensure_half_and_half_config_matches` before `evaluate_cart_for_api` (`cart.rs:488-500`). That helper returns direct 400 `HALF_AND_HALF_UNAVAILABLE` when `config.is_active` is false (`cart.rs:519-541`). Thus the inactive half config never reaches soft evaluation on this entry point.

Kotlin `validateCart` goes directly from parsing/feature checks to `evaluateCartItems` (`CartService.kt:162-173`); `validateModifierRefs`, including its inactive-config hard rejection, belongs to the cart-write path (`CartService.kt:67-92`), not validate. The focused test acknowledges the Rust divergence at `pg18_m5_b202_inactive_modifiers.rs:475-484` by specially expecting 400 for half config while requiring soft 200 responses for the other three kinds. D-04B's four-entry-point agreement and the task's soft-view acceptance criterion are therefore not fully met, despite the focused suite passing.

Persisted GET-cart soft views do include inactive half configs correctly; this finding is specifically the direct `/api/v1/cart/validate` path.

## Finding B202-R-F03 — P2: applicable pre-existing live tests remain stale and failing

The reviewer independently ran the unedited `pg18_m5_cart_validation` suite. Result: **1 passed / 2 failed**, exit nonzero, 2.20s:

- `pg18_m5_val01_validate_is_read_only`: **passed**.
- `pg18_m5_val02_replace_hard_write_matrix`: **failed** at `pg18_m5_cart_validation.rs:45`; expected `CHEESE_NOT_IN_PRODUCT`, actual `VALIDATION_ERROR`. The stale inactive hard-write pins begin at `:845-911`. Execution stops at the first cheese assertion, so the later inactive sauce/standard/half pins still need correction and rerun even though this run did not reach them.
- `pg18_m5_val02_validate_soft_issue_matrix`: **failed** at `:650`; the inactive-cheese placeholder expectation did not match the now-resolved message `Smoked-74be32d3 is not available on this pizza.` This is expected loader-driven behavior: the row name is now available. Later cases were not reached and must be reconciled rather than assumed green.

The file header (`:13-18`) and hard-write comments (`:845-846`, `:913-915`) also describe the superseded active-only lookup. Any updated comments must use the Kotlin behavior of record: inactive hard writes are **400 direct `*_UNAVAILABLE`**, not the stale comment's 422 claim.

These stale pins are not evidence against D-04B, but an applicable required live matrix cannot remain red or unrun at acceptance.

## Minimum corrections required from the implementor

1. **`rust/crates/pizzora-api/src/error.rs`:** in `From<DomainError>`, explicitly map `CheeseUnavailable`, `SauceUnavailable`, `StandardToppingUnavailable`, and `HalfAndHalfUnavailable` to HTTP 400 validation errors using each variant's own `code` and `message`. Do not use `VALIDATION_ERROR`, do not change the status to 422, and do not require a core rewrite. Preserve the nested envelope and empty details unless an existing canonical contract says otherwise.
2. **`rust/crates/pizzora-api/src/services/cart.rs`:** make direct validate defer inactive half-config availability to soft evaluation instead of returning the helper's hard 400. Keep foreign behavior, ownership checks, hard replace/quote/checkout behavior, and B-20.1's independent active-config exact-array rule unchanged. No public-menu relaxation is permitted.
3. **`rust/crates/pizzora-api/tests/pg18_m5_b202_inactive_modifiers.rs`:** replace the generic-envelope helper's expectations with exact HTTP 400 direct canonical codes for every inactive hard case; assert the resolved message without relying on a code prefix. Change the inactive half validate case to require the 200 soft `HALF_AND_HALF_UNAVAILABLE` issue. Retain all foreign, public-menu, ordering, and no-residue assertions.
4. **`rust/crates/pizzora-api/tests/pg18_m5_cart_validation.rs`:** reconcile all inactive hard/soft expectations and stale comments with the approved behavior, including resolved row names and direct hard codes. Preserve foreign/not-in-product pins and read-only/no-residue checks. Do not delete or weaken the matrix to make it pass.
5. Update the owned contract/task/evidence notes to remove resolved limitations only after verification. Rerun the same hermetic gates, focused live suite (expected 2/0), and pre-existing live suite (expected 3/0), then provide exact counts and cleanup evidence.

The reviewer did not implement any of these corrections.

## Independently executed checks

All commands ran in `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202/rust` unless stated otherwise.

| Command | Independent result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 92 ignored across 50 test-result groups**, tallied from the complete output |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.51s |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | nonzero; **1 passed / 2 failed**, 2.20s; exact failures above |
| `git diff --check 7e538f1..fc4c85dd1799da67ea929852d2433fe4b5ed72b1` (worktree root) | exit 0 |

The hermetic count exactly reproduces the implementor's claim. Hermetic success does not cover the ignored live tests and does not waive the two live failures.

## Live environment and cleanup evidence

- Live identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`.
- Preflight found zero `pizzora_it_%` databases before this review's live runs. Live tests were serial with `--ignored --test-threads=1`.
- This review explicitly identified two leftovers: `pizzora_it_e4afb24575c1` from the test runs and `pizzora_it_probe_b202` from the direct HTTP probe.
- The probe server child PID 81596 and its wrapper PID 81595 were stopped. Zero matching backends required termination at cleanup.
- Only those two databases were dropped, by exact name: `DROP DATABASE "pizzora_it_e4afb24575c1";` and `DROP DATABASE "pizzora_it_probe_b202";`.
- Final `pg_database` inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Acceptance boundary

This is an independent implementation review, not owner acceptance. The loader-only portion is verified, but B-20.2 as a whole remains incomplete until the P1/P2 findings are corrected and both live suites pass. No branch was pushed and no shared `rust-m4-auth` branch was modified.
