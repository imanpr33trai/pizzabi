# Independent Review — Q-3 (plural CART_ITEMS_UNAVAILABLE contract, owner decision D-03)

- **Reviewer:** Session 2 (w1:p2), sole independent reviewer
- **Review date:** 2026-12-11 (source/diff review + hermetic reproduction + live verification on the exclusive reviewer DB slot)
- **Worktree:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-q3`, branch `m5-q3-impl`, HEAD `4eadf47` (`feat(q3): adopt plural CART_ITEMS_UNAVAILABLE contract (D-03)`), diff range `7e538f1..4eadf47`. Reviewer made no production or test-code changes; this review file is the only artifact authored by the reviewer.
- **Approved contract (verified):** `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §6 (D-03 — APPROVED, Option A: reconcile both paths) and §11 (D-05 — M5 plan approved as written); `docs/roadmap/tasks/Q-3.md` as updated; Kotlin contract of record `backend/src/main/kotlin/com/pizzora/backend/pricing/PricingService.kt:86-94` and `backend/src/main/kotlin/com/pizzora/backend/checkout/CheckoutService.kt:630-691`.

## Verdict

**ACCEPT.** The implementation implements exactly the approved D-03 contract on both paths, with no scope creep and no behavior change outside the unavailable-item error mapping. All claims were independently reproduced: the new focused live suite 3/0, the three updated suites 2/0 + 3/0 + 4/0, hermetic workspace **155 passed / 0 failed / 93 ignored across 50 groups**, `cargo fmt --all -- --check` exit 0, `cargo clippy --workspace --all-targets -- -D warnings` exit 0, `git diff --check` exit 0. No defects found; no corrections required.

## Scope of what was verified

1. **Quote path** (`rust/crates/pizzora-api/src/services/pricing.rs:68-84`): now `if let Some(first_unavailable) = evaluated.items.iter().find(|item| !item.is_available)` → `first_unavailable.issues.first()` → `ApiError::unprocessable("CART_ITEMS_UNAVAILABLE", issue.message.as_str()).with_detail("issue_code", issue.code.as_str()).with_detail("product_id", first_unavailable.product_id.as_str())`. Exactly the Kotlin `PricingService.kt:86-94` parity: plural code + first unavailable item's first issue message + `issue_code` (canonical `CartValidationIssueCode` wire name) + `product_id` details.
2. **Checkout path** (`rust/crates/pizzora-api/src/services/checkout.rs:129-144`): same first-unavailable-item / first-issue selection → `ApiError::unprocessable("CART_ITEMS_UNAVAILABLE", issue.message.as_str())` with **no `.with_detail` calls** — plural code + first issue message and an **empty details map**, exactly the Kotlin `CheckoutService.kt:630-691` message-only parity. `error.rs` is unchanged; the nested error envelope is unchanged.
3. **Scope discipline (full `git diff --stat 7e538f1..4eadf47`):** 9 files — the two production call sites, `tests/common/m5/contract.rs`, three existing suites, one new live suite, and two documentation files. `cart.rs`, `catalog.rs`, `pizzora-core`, migrations, and Android files are **absent from the diff** (untouched). No other error path, route, or production behavior changed.
4. **Contract-register hygiene:** the Q-3 entry in `tests/common/m5/contract.rs` now records `RESOLVED — D-03 APPROVED (owner, 2026-12-11)` **while preserving the historical singular baseline in the comment** ("Historical T08.1 baseline (2026-12-06): quote and checkout emitted 422 CART_ITEM_UNAVAILABLE (singular) with an empty details map." + "historical singular behavior preserved in this comment."), so the T08.1 baseline does not entrench the old defect as accepted. The B-20.1/B-20.2 divergence notes are untouched (not in the diff). The M5-QUOTE-001 and M5-CHK-001 route error-code inventories were updated to the plural code, consistent with production.
5. **First-issue selection semantics match Kotlin:** the new suite proves (a) within an item carrying an inactive product AND an inactive crust, `PRODUCT_UNAVAILABLE` wins (product precedes crust in evaluation) with the exact message `Hidden-{tag} is currently unavailable.` and `issue_code=PRODUCT_UNAVAILABLE`, `product_id` = the inactive product; (b) across two unavailable items in submission order, the **first submitted** item's product/message/details win (not the second); (c) checkout yields the same first-issue message with an empty details map. The three updated suites consistently assert the plural code plus the operation-specific details (quote: `TOPPING_UNAVAILABLE`/`PRODUCT_UNAVAILABLE` + product id; checkout: empty details).
6. **No unrelated error regression:** the new suite asserts `ZONE_UNSERVICEABLE` with its `pincode` detail, `ADDRESS_NOT_FOUND`, `COUPON_EXPIRED`, and `FORBIDDEN` are unchanged — and the full hermetic suite still passes with the same 155 passes, so no other error path changed behavior.

## Independently executed commands and results (in the worktree, stable toolchain 1.100.1, no override)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` (hermetic) | **155 passed / 0 failed / 93 ignored across 50 groups**, exit 0 (tallied by the reviewer; exactly the claimed +3 ignored live tests, 90 → 93; 49 → 50 groups) |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_q3_unavailable_contract --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed / 0 ignored**, exit 0, 1.63s — all three tests individually `ok` |
| Same URL + `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed**, exit 0, 1.10s |
| Same URL + `cargo test -p pizzora-api --test pg18_m5_quote_checkout_consistency --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed**, exit 0, 1.44s |
| Same URL + `cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1` | **4 passed / 0 failed**, exit 0, 2.03s |
| `git diff --check` | exit 0 |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: zero `pizzora_it_%` databases, no other session on `pizzora_admin`/`pizzora_it_%`, no other test process. HEAD `4eadf47` unchanged.

## Findings

| ID | Severity | Finding |
|---|---|---|
| Q3-R-01 | P3 (observation) | Inherited harness observations (pre-existing `tests/common/mod.rs`, unchanged by this package): no in-code loopback/disposable guard on `DATABASE_URL` (procedural boundary + `pizzora_it_%` pattern only), serial `--test-threads=1` not code-enforced, and lazy teardown leaves the final test's DB until the next run or explicit cleanup. Not introduced or worsened by this package. |
| Q3-R-02 | info | The T08.1 Q-3 register entry is now `RESOLVED — D-03 APPROVED` with the historical singular baseline preserved in the comment, and the B-20 divergence notes are untouched. The route inventories were updated to the plural code consistently with production. |
| Q3-R-03 | info | Scope discipline is exact: the diff contains only the two production call sites, the owned contract.rs note, the owned test files, one new live suite, and the Q-3 documentation. No other error path, route, DTO, migration, or client file changed. |

No P0/P1/P2 findings; **no corrections required for the implementor.**

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After the live runs, the only leftover `pizzora_it_%` database was **`pizzora_it_9677ac292f89`** (created by this review's runs; the slot baseline was empty).
- Dropped by exact name: `DROP DATABASE "pizzora_it_9677ac292f89"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present, `rolsuper=t`.

## Acceptance layers

Implementation completion (Session 1, `docs/reviews/M5_Q3_IMPLEMENTATION_REPORT.md`) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). The D-03 contract is fully implemented and verified as scoped; other gated work (Q-1/Q-2 dispositions, VAL-05/B-20, UD-10) is outside this assignment and untouched.
