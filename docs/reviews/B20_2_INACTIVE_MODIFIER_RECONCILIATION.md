# B-20.2 — Inactive Modifier Lookup Reconciliation Evidence

- **Date:** 2026-12-11
- **Task:** B-20.2 (Implementor B)
- **Branch:** `m5-b202-impl`
- **Original base / implementation:** `7e538f1da79d28262f0350fafe864b7ee1fd3f43` / `fc4c85dd1799da67ea929852d2433fe4b5ed72b1`
- **Independent review:** `d7cefec5ce8a5881bfc07121734ed8345d0921ee` (`REQUEST CHANGES`)
- **Worktree:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202`
- **Status:** **CORRECTIONS IMPLEMENTED AND VERIFIED; INDEPENDENT RE-REVIEW PENDING.**

## 1. Approved decision and correction scope

Owner decision D-04B approved Option A: the validation lookup retains inactive-but-existing rows so core can distinguish them from foreign references, while public catalog/menu display remains active-only. D-05 approved the containing M5 plan.

The original implementation and independent review commits are preserved. The correction assignment explicitly expanded ownership to `error.rs` and `pg18_m5_cart_validation.rs` for B202-R-F01 through F03. No core behavior, migration/schema, public display query, pricing/checkout/catalog production file, B-20.1 active-config exact-array rule, shared roadmap summary, milestone, blocker register, or Android file was changed.

## 2. Independent findings resolved

### B202-R-F01 — direct canonical hard-path codes

`From<DomainError> for ApiError` now explicitly maps only:

- `CheeseUnavailable`;
- `SauceUnavailable`;
- `StandardToppingUnavailable`;
- `HalfAndHalfUnavailable`.

Each delegates to `ApiError::validation(code, message)`, producing HTTP 400 with the direct canonical `error.code` and core's resolved-row message. The generic fallback, nested envelope, details shape, and every other domain-error mapping remain unchanged.

### B202-R-F02 — inactive half config uses soft validate

`ensure_half_and_half_config_matches` now uses `continue` for an inactive config. This is the smallest source-supported correction:

- replace/quote/checkout still call core FK validation first, so inactive configs fail there with direct 400 `HALF_AND_HALF_UNAVAILABLE` and the resolved name;
- direct validate skips the hard helper rejection and reaches soft evaluation, returning 200 with a `HALF_AND_HALF_UNAVAILABLE` issue;
- the exact-array comparison is skipped for inactive configs and remains unchanged for active configs;
- missing/foreign and wrong-product behavior is unchanged.

### B202-R-F03 — pre-existing live matrix reconciled

`pg18_m5_cart_validation.rs` now asserts:

- inactive hard writes return direct 400 `CHEESE_UNAVAILABLE`, `SAUCE_UNAVAILABLE`, `STANDARD_TOPPING_UNAVAILABLE`, and `HALF_AND_HALF_UNAVAILABLE`;
- each hard error message exactly matches core's resolved-row message;
- inactive soft cases name `Smoked-{tag}`, `Pesto-{tag}`, `Jalapeno-{tag}`, and `SplitOff-{tag}` rather than placeholders;
- inactive half validate returns the soft issue even with the case's non-exact half arrays;
- foreign references, read-only behavior, exact active-config mismatch behavior, and no-residue assertions remain intact.

Stale header and hard/soft comments were updated to the canonical 400 direct-code behavior. The focused suite now applies the same exact assertions and requires soft 200 inactive-half validation.

## 3. Loader and public display

`load_extended_catalog_ref_lookup` does not apply `WHERE is_active = TRUE` to cheeses, sauces, standard toppings, or half-and-half configs. Each query retains `ORDER BY sort_order ASC, name ASC`. `standard_topping_order` is built from those rows in the same order.

Public menu/modifier display continues to use separate active-only queries in `services/catalog.rs`; those queries were not edited.

## 4. Correction files changed

- `rust/crates/pizzora-api/src/error.rs` — four explicit inactive-variant mappings.
- `rust/crates/pizzora-api/src/services/cart.rs` — original loader reconciliation plus inactive-config soft-validate correction.
- `rust/crates/pizzora-api/tests/pg18_m5_b202_inactive_modifiers.rs` — exact direct-code/message and soft-half assertions.
- `rust/crates/pizzora-api/tests/pg18_m5_cart_validation.rs` — reconciled all stale inactive expectations and comments.
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — corrected B-20.2 behavior and verification record.
- `docs/roadmap/tasks/B-20.2.md` — corrected checklist, acceptance evidence, and status history.
- `docs/reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md` — this report.

The reviewer-authored `docs/reviews/B20_2_INDEPENDENT_REVIEW.md` remains unmodified.

## 5. Verified behavior matrix

| Path | Inactive-but-existing row | Foreign row |
|---|---|---|
| Cart replace | 400 direct canonical `*_UNAVAILABLE`; exact resolved-row message | 400 canonical `*_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` |
| Quote | Same direct 400 canonical code/message | Same canonical foreign 400 code |
| Checkout | Same direct 400 canonical code/message | Same canonical foreign 400 code |
| Validate — all four kinds | 200 soft `*_UNAVAILABLE` issue naming the resolved inactive row | 200 soft `*_UNAVAILABLE` issue with canonical placeholder |

Rejected writes/checkouts leave zero cart items and zero orders. Public-menu tests prove active rows remain visible and inactive rows remain excluded before and after deactivation. Persisted soft views resolve all four deactivated modifier kinds by name, and standard toppings remain in `sort_order ASC, name ASC` order with the deactivated `sort_order=0` row before the active `sort_order=2` row.

## 6. Commands and results

Commands ran from `/home/remote/.local/share/opencode/worktree/ea3529/m5-b202/rust` unless noted.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** — no diff, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** — exit 0 |
| `cargo test --workspace --all-features --locked` | **PASS** — **155 passed / 0 failed / 92 ignored across 50 groups** |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | **PASS** — **2 passed / 0 failed**, 1.49s |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | **PASS** — **3 passed / 0 failed**, 2.28s |
| `git diff --check` (worktree root) | **PASS** — exit 0 |

The hermetic run includes `validation_rejects_inactive_and_foreign_modifiers` and all other existing core vectors. The existing live run passes `pg18_m5_val01_validate_is_read_only`, `pg18_m5_val02_replace_hard_write_matrix`, and `pg18_m5_val02_validate_soft_issue_matrix`.

## 7. Live environment and cleanup

- Live identity: PostgreSQL 18.7 at `127.0.0.1:5432`, admin database `pizzora_admin`, role `pizzora_it_admin`.
- The live slot was used only after formatting, Clippy, and the hermetic workspace test passed.
- Both live suites ran serially with `--ignored --test-threads=1`; no other live suite was run.
- Preflight `SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname` returned zero rows.
- After both suites, the only leftover was `pizzora_it_4e10f13e2515`.
- Exact-name cleanup terminated zero remaining backends and successfully executed `DROP DATABASE "pizzora_it_4e10f13e2515"`.
- The final identical query returned zero rows. `pizzora_admin` and the role were not altered or dropped.

## 8. Remaining boundary

- Independent re-review and owner acceptance are still pending; the green implementation evidence is not presented as either approval.
- Only the two explicitly authorized live suites are claimed. No broader live-matrix or shared-roadmap status claim is made.
- The original commits and reviewer findings remain in history for traceability. The correction is committed separately on `m5-b202-impl`, and its exact hash is included in the orchestrator report. No push is performed.
