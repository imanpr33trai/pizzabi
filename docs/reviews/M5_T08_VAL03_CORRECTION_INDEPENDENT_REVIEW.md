# M5-T08 VAL-03 Correction — Independent Review

**Verdict: ACCEPT**  
**Date:** 2026-12-16  
**Branch:** `rust-m4-auth`  
**HEAD:** `7146e507175da80303a976b7b68e78dc51186abf` (working-tree change, uncommitted)  
**Scope:** Test-only correction to `rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs` — diff exactly **21 additions / 2 deletions**; no other file modified.

No P0/P1/P2 findings. One P3 informational observation, no action required (§5).

## 1. Helper correctness against the clarified contract

`assert_ud11_mutation_stripped_cart_equality` (`pg18_m5_validation_persistence_flags.rs:476-492`) verified step by step:

1. **PUT must contain the literal `"mutation"` key** — `put.raw.get("mutation").cloned().expect("UD-11 additive mutation object")` (`:477-480`) fails the test if the key is absent.
2. **It must be an object** — `assert!(mutation.is_object(), "UD-11 mutation must be an object")` (`:481`) requires a JSON object, matching `CartMutationDto` which always serializes as an object (`dto.rs:498-503`: `action`, `cart_version`, `resulting_lines`).
3. **Only that key is removed from a clone** — `put.raw.clone()` then `.as_object_mut().expect("PUT cart JSON object").remove("mutation")` (`:482-489`) mutates only the clone, removes exactly the one key, and the `.expect` additionally asserts PUT raw is a JSON object. The removed value is compared to `Some(mutation)`, binding the read and the removal to the same key/value.
4. **GET must have no `"mutation"` key** — `assert!(get.raw.get("mutation").is_none())` (`:491`).
5. **Mutation-removed PUT equals GET raw** — `assert_eq!(get.raw, put_without_mutation)` (`:492`) is a full deep `serde_json::Value` equality of the entire PUT body minus exactly the one `mutation` key against the entire GET body. Any other difference — extra, missing, or diverging key on either side — fails. Nothing unrelated is hidden.

## 2. Matches the accepted UD-11 contract

- `dto.rs:497-512`: `ReplaceCartResponse` is `#[serde(flatten)] cart: CartResponseDto` plus additive `mutation: CartMutationDto` — the PUT body is the fresh cart flattened with a top-level `mutation` object.
- `services/cart.rs:525-549`: the replace service returns `ReplaceCartResponse { mutation: CartMutationDto { action: "REPLACED", … }, cart }`.
- `routes/commerce.rs:23-26`: `get_cart` returns plain `Json<CartResponseDto>` — no `mutation` key on GET.
- Accepted evidence `docs/reviews/M5_UD11_ACCEPTANCE_AND_VERIFICATION.md:19`: "`PUT /api/v1/cart` returns the fresh cart plus an additive `mutation` object — action `REPLACED`, `cart_version`, and correlation→line mapping entries… PUT status stays 200."

The old `assert_eq!(get.raw, put.raw)` is therefore no longer valid under the accepted contract: UD-11 (integrated at `47633642`, after VAL-03's 2026-12-08 acceptance) adds `mutation` to PUT only while cart contents remain equal. The helper encodes exactly that accepted shape and hides no unrelated difference.

## 3. Occurrences, scope, and no collateral changes

- Exactly two stale occurrences replaced, verified by the complete diff: `:824` in `pg18_m5_val03_phase8_modifiers_persist_and_resolve_through_put_get` and `:885` in `pg18_m5_val03_legacy_omitted_fields_keep_defaults_without_modifiers`. Helper definition is the third and only other occurrence of the name (`:476`).
- `git diff --numstat` = `21 2` for that file only; `git status` shows no other tracked modification (the untracked Android schema remains untouched and outside this work). Diff composition: 18 helper lines + 1 blank separator + 2 call lines added; the two stale `assert_eq!(get.raw, put.raw);` lines deleted.
- No other assertions, comments, or semantics changed: the adjacent `assert_eq!(get.dto, put.dto)` (phase-8 test) and `assert_cart_totals`/item assertions (legacy test) are unchanged diff context.
- No other `get.raw` usage exists in the file outside the helper (`grep -n 'get\.raw'` returns only `:491-492`), and a repo-wide scan of `rust/crates/pizzora-api/tests/` found **zero** remaining `get.raw, put.raw` stale-equality sites — the corrected tests are the only ones affected by the UD-11 additive response shape.

## 4. Strengthens rather than weakens coverage

The prior assertion asserted full JSON equality — correct before UD-11, false under the accepted contract, so the tests could no longer pass a final parent verification. The correction does not delete or loosen the equality; it restates it as the accepted invariant: PUT = GET + exactly one additive `mutation` object, and nothing else may differ. The helper cannot pass vacuously: a missing/mis-typed PUT mutation fails at `.expect`/`is_object`; a GET-side mutation fails `is_none`; any other divergence fails the final deep equality. Coverage is strictly reconciled to, and pins, the accepted UD-11 additive PUT-only mutation response.

## 5. Non-blocking observation (P3, no action required)

- `pg18_m5_validation_persistence_flags.rs:484-490`: the `assert_eq!(… .remove("mutation"), Some(mutation))` comparison is tautological (the value removed from the same key is by definition the value previously read). It is harmless, makes the single-key removal explicit, and does not weaken anything. No correction required.

## 6. Validation commands and results (read-only)

Run from `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `7146e507…`:

- `git status --short --branch` / `git rev-parse HEAD` — only the assigned test file modified plus the preserved untracked Android schema; HEAD `7146e507175da80303a976b7b68e78dc51186abf` (branch `rust-m4-auth...origin/rust-m4-auth [ahead 3]`; `7146e50` is the prior orchestrator documentation integration, outside this assignment).
- `git diff --numstat` — `21 2` for `rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs` only.
- `git diff --check` — exit 0 (no whitespace errors).
- Complete `git diff` read — matches the composition described in §3; no collateral changes.
- `grep -n 'get\.raw'` on the test file — only helper-internal `:491-492`; no stale raw comparisons remain.
- `grep -rn 'get\.raw, put\.raw' rust/crates/pizzora-api/tests/` — no matches anywhere in the API test suite.
- Production contract reads: `dto.rs:470-529`, `services/cart.rs:500-559`, `routes/commerce.rs:23-26`; accepted-evidence read: `M5_UD11_ACCEPTANCE_AND_VERIFICATION.md:19`.

## 7. Checks not run and rationale

No builds, `cargo fmt`/Clippy, tests, or database access were run: the assignment states none are required because the orchestrator will run the full final matrix after this verdict, and restricts this review to read-only document/diff validation. Static inspection found no rustfmt-style deviation in the added code (standard method-chain layout and indentation). No DB or credentials were accessed. The runtime behavior of the corrected assertions will be exercised by the orchestrator's final matrix.

## 8. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md` only.
- **Files not modified:** the test file under review, all production files, roadmap documents, and the untracked Android schema.
- **Git:** no commits, pushes, staging, or other Git mutations; the reviewed change remains an uncommitted working-tree modification.
- **Remaining limitations:** this review validates the correction's logic, scope, and contract fidelity by source/evidence inspection; it does not execute the tests. Final runtime confirmation belongs to the orchestrator's full final matrix.

## 9. Integration recommendation

**ACCEPT.** Proceed with orchestrator-owned final verification (full final matrix) and integration of this test-only correction. No corrections or re-review are required. The correction is the minimal, contract-faithful reconciliation of the two VAL-03 raw-JSON assertions to the accepted UD-11 additive PUT mutation response.
