# M5-T03 Packages M5-VAL-01 / M5-VAL-02 Implementation Report

| Field | Value |
|---|---|
| Package | **M5-T03 — Cart validation and persistence**, packages **M5-VAL-01** and **M5-VAL-02** only |
| Session | Session 1 / implementation agent (w1:p1) — owner of VAL-01/02. Session 4 (w1:p5) owns VAL-03/04 in a separate file; Session 2 (w1:p2) reviews after both packages. T02 is COMPLETED for the current contract with independent ACCEPT. |
| Date | 2026-12-08 |
| Branch | `rust-m4-auth` |
| HEAD (start and end) | `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; no commits/pushes) |
| Status | Implementation and live verification complete for VAL-01/02. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. M5-T03 stays `IN_PROGRESS` while VAL-03/04 and the VAL-05 (B-20 parity) gate remain. |
| Production changes | **None.** Test suite and this report only. No schema/migration change (migrations `0001`–`0011` untouched). No roadmap documents were edited — the orchestrator consolidates roadmap evidence after both packages. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, fixed paise values, fixed modifier names, fixed half-and-half config sides).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_cart_validation.rs` — 3 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_VAL_01_02_IMPLEMENTATION_REPORT.md` (this report).

**Preserved untouched:** all prior M5 artifacts (`tests/common/m5/`, `m5_*_contracts.rs`, `pg18_m5_catalog.rs`, `pg18_m5_delivery.rs`, `pg18_m5_coupons.rs`, `pg18_m5_cart_core.rs`), Session 3 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`), the pre-existing `tests/common/mod.rs` +2 edit, Session 4's file, and all review reports and roadmap documents.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| M5-VAL-01 | `pg18_m5_val01_validate_is_read_only` | Non-empty submission (quantity 3 + second line) returns **`cart_id=null`**, response describes the submission (2 evaluated lines, `all_available=true`, `unavailable_count=0`, `total_item_count=4`, `subtotal_paise=191000`, RFC3339 `updated_at`) — not the persisted cart. After validation, the persisted GET response is **byte-for-byte identical** (`serde_json::Value` equality), the same cart row UUID, **unchanged `updated_at`**, identical item IDs, `cart_items` count 1. Empty submission returns `cart_id=null`, empty items, subtotal 0, `all_available=true`, and leaves the persisted cart unchanged. A second customer validating non-empty items **never gets a cart row created** for their account | **PASS** |
| M5-VAL-02 (soft path) | `pg18_m5_val02_validate_soft_issue_matrix` | Seventeen-case validate matrix: **inactive base references** — product (`PRODUCT_UNAVAILABLE` naming the product), variant (`VARIANT_UNAVAILABLE` with `LARGE`), variant/product mismatch (`VARIANT_PRODUCT_MISMATCH`), crust (`CRUST_UNAVAILABLE` naming it), topping (`TOPPING_UNAVAILABLE` naming it); **foreign base references** — product (`PRODUCT_UNAVAILABLE` with placeholder `Pizza`), variant (`VARIANT_UNAVAILABLE` with `Selected size`), crust (`CRUST_UNAVAILABLE` with `Selected crust`), topping (`TOPPING_UNAVAILABLE` with `Selected topping`); **inactive extended modifiers** — cheese, sauce, standard topping, half-and-half config produce `*_UNAVAILABLE` with **placeholder** names (B-20.2's active-only lookup hides the row, identical to foreign); **foreign extended modifiers** — same `*_UNAVAILABLE` with the same placeholders. Every case: `all_available=false`, `unavailable_count=1`, `subtotal_paise=0` (unavailable lines excluded), `total_item_count=1`, line `is_available=false`, `cart_id=null`. A fully valid control item yields no issues and a priced subtotal | **PASS** |
| M5-VAL-02 (hard-write path) | `pg18_m5_val02_replace_hard_write_matrix` | Foreign base references fail with **400** `INVALID_PRODUCT_ID` / `VARIANT_PRODUCT_MISMATCH` / `INVALID_CRUST_ID` / `INVALID_TOPPING_ID` and persist nothing. An **inactive product is persisted with a soft issue** (200, `is_available=false`, `PRODUCT_UNAVAILABLE` naming it, `all_available=false`, `unavailable_count=1`, subtotal 0, `cart_items` count 1) — the soft-view versus hard-write distinction. **B-20.2:** inactive-existing extended modifiers fail hard writes with **400 `CHEESE_NOT_IN_PRODUCT` / `SAUCE_NOT_IN_PRODUCT` / `STANDARD_TOPPING_NOT_IN_PRODUCT` / `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`** instead of the canonical `*_UNAVAILABLE` (422); foreign extended modifiers produce the identical codes, so inactive-existing and foreign rows are indistinguishable at hard-write (recorded, not endorsed). **B-20.1:** an active half config whose submitted left array differs from the configured left array is rejected with **400 `HALF_AND_HALF_TOPPING_MISMATCH`** (exact-array rule; the accepted contract has no exact-array-equality rule — recorded as the divergence). No rejected write ever persists additional rows | **PASS** |

Existing hermetic coverage (`tests/m5_commerce_contracts.rs`, 17 tests) is preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **3 passed / 0 failed / 0 ignored**, exit 0 — two serial runs after the final expectation correction, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related cart regression green |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 73 ignored across 43 groups**, exit 0 — this suite adds exactly +3 ignored live tests |
| `git diff --check` | exit 0 |

## 5. Storage before/after evidence (VAL-01)

- Before validation: cart row UUID, item IDs, `updated_at` timestamp, and the raw GET JSON were captured. After both a non-empty and an empty validation, the raw GET JSON is identical (`serde_json::Value` equality), the cart row UUID is unchanged, `updated_at` is unchanged (`chrono::DateTime<Utc>` equality), item IDs are unchanged, and `cart_items` count is unchanged (1).
- A second customer's validation creates no `carts` row for that user (`cart_row_for_user` returns `None`).
- This proves validate is read-only at the HTTP and database layers, not just at the DTO layer (`cart_id=null`).

## 6. B-20 limitations (recorded, not implemented)

- **B-20.2 (active-only modifier lookup):** the extended catalog lookup filters `is_active = TRUE` for cheeses, sauces, standard toppings, and half-and-half configs. Consequences verified live:
  - Hard writes on inactive-existing extended modifiers fail with **400 `*_NOT_IN_PRODUCT`** instead of the canonical **422 `*_UNAVAILABLE`**.
  - On the soft validate path, inactive extended modifiers produce **placeholder** messages (e.g., `Selected cheese is not available on this pizza.`) identical to foreign references, because the inactive row is hidden from the lookup. Base references (product/variant/crust/topping) are not filtered and keep their real names in soft messages.
- **B-20.1 (exact-config rule):** an active half-and-half config whose submitted left/right arrays differ from the configured arrays is rejected with **400 `HALF_AND_HALF_TOPPING_MISMATCH`**. The accepted contract has no exact-array-equality rule; this is the recorded divergence. The pre-check is skipped for inactive/absent configs, which fall through to the soft `HALF_AND_HALF_UNAVAILABLE` issue instead.
- **M5-VAL-05 (four-entry-point parity)** remains gated and is not claimed; only the validate and replace paths were exercised here (quote and checkout parity belong to their own gated tasks).

## 7. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_96bfa63fafa8` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `920f9418` unchanged; the only new untracked source file is the suite (plus this report).

## 8. Limitations and remaining gated work

- **M5-VAL-03/04** (modifier persistence detail, legacy payload behavior, feature-disabled behavior) belong to Session 4 (w1:p5) in a separate file and are not covered here.
- **M5-VAL-05** (B-20 parity across all four entry points) remains behind the M5 plan-review gate and is not claimed.
- **UD-11** (cart versioning/`If-Match`/mutation responses) remains an owner decision; no versioning fields were introduced or asserted as approved anywhere.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending.**

## 9. Next step

Live slot is released after the final cleanup above. Session 4 (w1:p5) can execute VAL-03/04 live on the same disposable environment, then Session 2 (w1:p2) independently reviews both packages.
