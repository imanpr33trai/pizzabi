# Independent Review — B-20.1 Exact-Config Half-and-Half Reconciliation

- **Review date:** 2026-12-12
- **Worktree / branch:** `/home/remote/.local/share/opencode/worktree/ea3529/m5-b201`, `m5-b201-impl`
- **Reviewed implementation:** `f14f97b1342be2fcd7595a22bfdd64d136c20136`
- **Diff range:** `47b6968..f14f97b1342be2fcd7595a22bfdd64d136c20136`
- **Approved contract:** D-04A Option A and D-05 in `docs/roadmap/M5_OWNER_DECISION_REGISTER.md` §§7, 9, 11; task spec `docs/roadmap/tasks/B-20.1.md`; implementor evidence `docs/reviews/M5_B201_IMPLEMENTATION_REPORT.md`
- **Reviewer changes:** no production or test code changed. This review is the only reviewer-authored file for B-20.1.

## Verdict

**ACCEPT WITH LIMITATIONS**

The reviewed change implements exactly the approved D-04A scope: the Rust-only active-config exact-array rejection was removed, wrong-product ownership and present-inactive continuation remain, all canonical half validation is retained, and B-20.2 behavior is preserved. The focused matrix, existing cart-validation regression, and B-20.2 regression all passed independently on the authorized disposable PostgreSQL 18.7 slot. Formatting, Clippy, the hermetic workspace suite, focused-suite compilation, and diff checks also pass.

Acceptance is qualified by the three P3 limitations below. None blocks B-20.1 acceptance and none requires a B-20.1 production/test correction, but they must remain visible and tracked rather than being waived.

## Scope and source verification

The complete diff contains exactly six files: `rust/crates/pizzora-api/src/services/cart.rs`, `tests/common/m5/contract.rs`, new `tests/pg18_m5_b201_half_and_half.rs`, existing `tests/pg18_m5_cart_validation.rs`, `docs/roadmap/tasks/B-20.1.md`, and `docs/reviews/M5_B201_IMPLEMENTATION_REPORT.md`.

The production diff is confined to `ensure_half_and_half_config_matches` and its doc comment. It removes only the active-config comparison of submitted left/right arrays against config arrays and the `HALF_AND_HALF_TOPPING_MISMATCH` rejection. It retains, in order:

1. missing-config continuation;
2. wrong-product rejection as `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`;
3. present-inactive continuation for B-20.2 soft validation;
4. all core checks for config requirement, ownership, activity, per-half limits, left/right overlap, distinct-count limit, and topping membership.

There is no compatibility flag, migration, schema/data change, public-menu change, or client change. `error.rs`, `pricing.rs`, `checkout.rs`, `pizzora-core`, migrations, Android files, and shared roadmap files are absent from the diff. Kotlin `CartService.validateModifierRefs` confirms the behavior of record has no submitted-array/config-array comparison, while retaining the canonical checks.

The existing `pg18_m5_cart_validation.rs` change replaces the obsolete active-mismatch rejection with a canonical acceptance assertion: HTTP 200, one available line, zero unavailable count, and priced subtotal. Its B-20.2 inactive behavior, foreign distinction, read-only validation, and no-additional-row/no-residue checks remain intact.

## Four-entry-point live behavior verified

The new focused suite independently exercised, with fresh disposable databases:

- **Custom config-owned selection:** an outside-the-preset active topping on the left and a differing right side was accepted on cart replace, direct validate, pricing quote, and checkout. Replace/validate preserved both submitted half arrays; pricing was `46,000` subtotal, `4,000` delivery fee, `2,300` tax, and `52,300` total; checkout created the order with the same total. Direct validate stayed read-only with no issues.
- **Wrong product:** an active config owned by the seeded product used on another product returned 400 `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` on all four paths.
- **Inactive config:** direct validate returned 200 with soft `HALF_AND_HALF_UNAVAILABLE`, while replace, quote, and checkout returned direct 400 `HALF_AND_HALF_UNAVAILABLE`, preserving accepted B-20.2 behavior.
- **Canonical limit rules:** per-half limit returned `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED` on validate; overlap returned `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`; the shared distinct/per-half wire-code case returned `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`; unattached membership returned `TOPPING_UNAVAILABLE`. Hard replace rejected the limit/overlap cases with 400 (the mapping limitation below records their generic envelope) and membership with direct `TOPPING_UNAVAILABLE`.
- **Exact preset control:** the unmodified preset succeeded with the same canonical pricing on replace, quote, and checkout.

## Findings and limitations

### B201-OFF-R-01 — P3: custom-selection wording/label accuracy

The focused custom-selection comment and implementation report §5 describe the custom right side as a subset of the preset's right side, but the fixture uses right `[A]` while the preset right is `[B]`; `[A]` is the preset's left topping, not a subset of its right. The tested behavior is still canonical-valid and differs from both preset sides. Separately, `pg18_m5_cart_validation.rs` proves side-swapped/reordered `[B]/[A]` acceptance. Therefore, the D-04A acceptance behavior is proven, but the specific “subset/reordered right” label in the focused comment/report is inaccurate.

**Correction required for acceptance:** no B-20.1 production/test correction is required. A small non-blocking documentation/comment correction is recommended so the evidence wording exactly matches the fixture.

### B201-OFF-R-02 — P3: pre-existing hard-path limit/overlap envelope divergence

Hard-path `HalfAndHalfToppingLimitExceeded` and `HalfAndHalfLeftRightOverlap` fall through the unchanged `From<DomainError>` catch-all and surface as 400 `VALIDATION_ERROR`, while direct validate returns the specific soft issue codes. The reviewer verified at base `47b6968` that the same variants and the same catch-all already existed, and `error.rs` has no diff in this range. This predates B-20.1 and is outside D-04A.

**Correction required for acceptance:** no, and unrelated error-mapping expansion was correctly not bundled into B-20.1. This must be retained as a separate recorded future error-mapping item; it is not silently waived and is not a B-20.1 regression.

### B201-OFF-R-03 — P3: limit/overlap/distinct/membership path coverage

The focused canonical-rule cases directly cover validate and hard replace, but not quote/checkout. Custom, wrong-product, and inactive cases do cover all four paths, and source inspection shows the canonical checks and helper invocation paths are unchanged for quote/checkout.

**Correction required for acceptance:** no. This is a coverage observation, not an implemented-behavior defect. Future broader live-matrix work may add those cases if desired.

No P0, P1, or P2 findings were found.

## Independently executed commands and results

Cargo commands ran from `/home/remote/.local/share/opencode/worktree/ea3529/m5-b201/rust`; Git commands from the worktree root. The worktree was restored once after a sandbox reset, from the same branch and commit, with a clean tree and no reviewer code change.

### Offline/source phase (pre-reset)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; 155 passed / 0 failed / 99 ignored across 52 groups |
| `cargo test -p pizzora-api --test pg18_m5_b201_half_and_half --all-features --locked --no-run` | exit 0; compiled successfully |
| `git diff --check` and range check | exit 0 |

### Current restored-environment verification

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | exit 0; **155 passed / 0 failed / 99 ignored across 52 groups**, independently tallied |
| `cargo test -p pizzora-api --test pg18_m5_b201_half_and_half --all-features --locked --no-run` | exit 0 |
| `git diff --check` | exit 0 |
| `git diff --check 47b6968..f14f97b1342be2fcd7595a22bfdd64d136c20136` | exit 0 |

### Authorized live suites

All ran separately and serially with `--ignored --test-threads=1` and `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_b201_half_and_half --all-features --locked -- --ignored --test-threads=1` | exit 0; **4 passed / 0 failed**, 1.95s |
| `cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | exit 0; **3 passed / 0 failed**, 1.66s |
| `cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | exit 0; **2 passed / 0 failed**, 1.31s |

No other live suite was run.

## Live environment and cleanup evidence

- Environment identity: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)** at `127.0.0.1:5432`; admin database `pizzora_admin`; role `pizzora_it_admin`, `rolsuper=t`, `rolcanlogin=t`.
- Preflight before live runs found zero `pizzora_it_%` databases, no other active session on `pizzora_admin` or `pizzora_it_%`, and no running test process.
- After the three suites, the sole leftover was **`pizzora_it_2457572d51e2`**.
- Zero matching backends required termination. Only that database was dropped, by exact name: `DROP DATABASE "pizzora_it_2457572d51e2";`.
- Final inventory: `pizzora_admin`, `postgres`, `template0`, `template1`; `pizzora_it_%` count **0**. `pizzora_admin` was not dropped or altered, and no role was altered or dropped.

## Acceptance boundary

This is independent review acceptance for the reviewed D-04A scope, not owner acceptance. The pre-existing hard-path mapping divergence remains a separately tracked limitation. No branch was pushed and shared `rust-m4-auth` was not modified.
