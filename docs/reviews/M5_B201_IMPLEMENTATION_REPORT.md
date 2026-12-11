# B-20.1 Implementation Report — Exact-Config Half-and-Half Validation Reconciliation (D-04A)

| Field | Value |
|---|---|
| Task | **B-20.1 — Exact-Config Half-and-Half Validation Reconciliation** (owner decision D-04A, M5 owner decision register §7.6, APPROVED — Option A: remove the exact-array rule; no compatibility flag, no migration) |
| Session | Session 1 / implementation agent (w1:p1) — owner of B-20.1 in the designated worktree |
| Date | 2026-12-11 |
| Worktree / branch | `/home/remote/.local/share/opencode/worktree/ea3529/m5-b201`, branch `m5-b201-impl` |
| HEAD (start and end) | `47b6968` (base includes Q-3 and B-20.2); implementation committed on `m5-b201-impl` after all gates passed |
| Status | Implementation and live verification complete for the four-entry-point matrix. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. |
| Scope discipline | Exactly the scoped production block in `services/cart.rs`, the owned B-20.1 contract.rs note, the owned existing `pg18_m5_cart_validation.rs` reconciliation, one new focused suite, the task document, and this report. No other file touched. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned by the orchestrator.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, fixed paise values, a second and third real topping plus distinct bulk toppings attached to the seeded product).

## 2. Implemented behavior change (D-04A, register §7.6)

`ensure_half_and_half_config_matches` in `rust/crates/pizzora-api/src/services/cart.rs` **no longer enforces exact left/right array equality for active half-and-half configs.** Removed only the Rust-only rejection that returned `400 HALF_AND_HALF_TOPPING_MISMATCH` whenever submitted left/right topping arrays differed from the selected configuration's arrays. Retained:

- Wrong-product ownership check: `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` (400) when the config belongs to another product.
- Inactive-config continuation to core: `continue` for inactive/absent configs, preserving the soft-evaluation path.
- `error.rs` untouched; no compatibility flag; no migration or data transformation.

Canonical checks preserved (Kotlin `CartService.validateModifierRefs` parity): config required when half toppings are present, ownership and activity, per-half limits, left/right overlap, distinct-count limit, and topping membership.

## 3. Changed files

**Production (one scoped block):**
- `rust/crates/pizzora-api/src/services/cart.rs` — the exact-array-equality block removed; the doc comment now records D-04A (custom config-owned selections accepted when canonical rules allow them, including reordered/subset arrays and product-allowed toppings outside the preset).

**Tests (owned files):**
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — the B-20.1 divergence note updated to RESOLVED with the historical singular baseline preserved (wrong-product and inactive behavior unchanged).
- `rust/crates/pizzora-api/tests/pg18_m5_cart_validation.rs` — the active-mismatch case now asserts canonical acceptance (200, priced subtotal, available item) instead of the removed `HALF_AND_HALF_TOPPING_MISMATCH` error; B-20.2/foreign/no-residue coverage preserved. The companion comment about the exact-config pre-check is updated to record the rule's removal under D-04A.
- `rust/crates/pizzora-api/tests/pg18_m5_b201_half_and_half.rs` — **new focused live suite (4 ignored tests)**, the four-entry-point matrix (cart replace, direct validate, pricing quote, checkout).

**Documentation:**
- `docs/roadmap/tasks/B-20.1.md` — checklist and status transition.
- `docs/reviews/M5_B201_IMPLEMENTATION_REPORT.md` (this report).

## 4. Exact commands and results

Run from `rust/` in the worktree with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override), `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs, serial `--test-threads=1`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_b201_half_and_half --all-features --locked -- --ignored --test-threads=1` (focused live suite) | **4 passed / 0 failed / 0 ignored**, exit 0 (expected 4/0) |
| `cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed / 0 ignored**, exit 0 (expected 3/0) |
| `cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed / 0 ignored**, exit 0 (expected 2/0) |
| `cargo test -p pizzora-api --test pg18_m5_b201_half_and_half --no-run` | Compiles clean, zero warnings |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0 — the gate passes** |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 99 ignored across 52 groups**, exit 0 — baseline was 155 passed / 0 failed / 95 ignored across 51 groups; the delta is exactly the 4 new ignored live tests and one new binary (permitted counts) |
| `git diff --check` | exit 0 |

## 5. Four-entry-point matrix evidence

- **Accepted custom selections (A):** the custom config-owned half selection (left = an outside-the-preset attached topping, right = a subset of the preset's right) is accepted on all four paths with priced controls: `unit_price_paise = 46000`, `subtotal_paise = 46000`, quote `total_paise = 52300` (delivery fee 4000 + tax 2300 with gst_bps 500), order created with the same total. Direct validate returns `all_available=true` with no issues; `cart_id` stays null.
- **Wrong-product (B):** the active config owned by the seeded product, used on a different product, returns `400 HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` on all four paths.
- **Inactive (C):** the inactive config returns a soft 200 issue `HALF_AND_HALF_UNAVAILABLE` on direct validate, and direct `400 HALF_AND_HALF_UNAVAILABLE` on hard replace/quote/checkout (B-20.2 behavior preserved).
- **Limits (D):** per-half limit (11 distinct toppings on the left > 10) returns the soft issue `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`; overlap (a topping on both halves) returns `HALF_AND_HALF_LEFT_RIGHT_OVERLAP`; distinct-count (>15 distinct toppings across halves) returns `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED`; membership violation (unattached topping) returns `400 TOPPING_UNAVAILABLE`.
- **Control (E):** the exact preset config succeeds on all four paths with the same pricing as the accepted custom selection.

**Recorded pre-existing hard-path mapping gap (out of scope):** on the hard replace path, `HalfAndHalfToppingLimitExceeded` and `HalfAndHalfLeftRightOverlap` currently fall through `From<DomainError> for ApiError`'s catch-all arm and surface as **400 VALIDATION_ERROR**, while direct validate returns the specific canonical issue codes. This divergence predates B-20.1, is outside the approved scope, and was deliberately not fixed (no unrelated DomainError-mapping changes were made).

## 6. Limitations

- Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending; this report is implementation evidence, not acceptance.
- The per-half and distinct-count rules share the `HALF_AND_HALF_TOPPING_LIMIT_EXCEEDED` wire code, so the distinct-count boundary case necessarily exercises both rules at once; that is documented, not a defect.
- Android-side consumers are outside this repository; the Kotlin contract of record already accepts custom half selections.

## 7. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_efde753f12a0` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases, zero active non-idle sessions. `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
