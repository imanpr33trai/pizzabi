# M5-T02 Package CART-01 / CART-02 Implementation Report

| Field | Value |
|---|---|
| Package | **M5-T02 — Cart create/update/read/replace-clear**, packages **M5-CART-01** and **M5-CART-02** only |
| Session | Session 1 / implementation agent (w1:p1) — owner of CART-01/02. Session 4 (w1:p5) owns CART-03/04 in a separate file; Session 2 (w1:p2) reviews after both packages complete. |
| Date | 2026-12-08 |
| Branch | `rust-m4-auth` |
| HEAD (start and end) | `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; no commits/pushes) |
| Status | Implementation and live verification complete for CART-01/02. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. M5-T02 stays `IN_PROGRESS` while CART-03/04 and the T03 dependency remain. |
| Production changes | **None.** Test suite and this report only. No schema/migration change (migrations `0001`–`0011` untouched). No roadmap documents were edited — the orchestrator consolidates roadmap evidence after both packages. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, fixed paise values, fixed topping sets).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_cart_core.rs` — 2 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_CART_01_02_IMPLEMENTATION_REPORT.md` (this report).

**Preserved untouched:** all prior M5 artifacts (`tests/common/m5/`, `m5_*_contracts.rs`, `pg18_m5_catalog.rs`, `pg18_m5_delivery.rs`, `pg18_m5_coupons.rs`), Session 3 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`), the pre-existing `tests/common/mod.rs` +2 edit, Session 4's file, and all review reports and roadmap documents.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| M5-CART-01 | `pg18_m5_cart01_ownership_and_principal_isolation` | Anonymous GET/PUT → **401 UNAUTHORIZED**; kitchen-staff GET/PUT → **403 MISSING_PERMISSION**; A writes a real cart (subtotal 80000, count 2); **B's read is B's own empty cart** (`cart_id=null`, no items, subtotal 0, `all_available=true`, `unavailable_count=0`) — B never sees A's items; B writes a different cart and A's cart is unchanged (distinct `cart_id`s, A's totals intact); B clears with empty PUT while A's cart persists; DB isolation: one `carts` row per principal (exactly 2), `cart_items` for A=1 and for B=0, distinct cart UUIDs. Ownership is enforced by the session principal's user id — there is no client-supplied identity field on the cart routes, so the "IDOR" surface is the cross-user read/write behavior itself, which is fully isolated | **PASS** |
| M5-CART-02 | `pg18_m5_cart02_replace_clear_merge_limits_and_response_shape` | Empty PUT on a fresh account creates an owned empty cart (row present, items=[], subtotal 0, `updated_at` RFC3339). **Order-insensitive duplicate merge with modifier-inclusive identity:** `[A,B]` + `[B,A]` merge into one line (qty 5, both toppings retained, unit 49000, line total 245000) while `[A]` alone stays a separate config (qty 1, line total 40000) → subtotal 285000, count 6, `all_available=true`, no issues. Canonical item fields (`product_id`, `variant_id`, `crust_id`, `base_price_paise`, `crust_extra_price_paise`, `crust_name`, `is_available`, `issues=[]`, topping views with availability and prices); `updated_at` RFC3339. **UD-11 baseline only:** response contains no `version`/`etag`/`if_match`/`mutation`/`resulting_item_id` — recorded as current shape, not as approval of a versioning policy. Quantity cap: two 20s of the same config merge to **25** (line total 1,000,000) and replace regenerates item IDs (new id ≠ prior id). Quantity 0 and 26 → **400 INVALID_QUANTITY**; 51 raw lines → **400 CART_LIMIT_EXCEEDED**; malformed product UUID → **400 INVALID_UUID**; rejected writes leave the previous cart intact (count 25). Empty PUT clears: items empty, subtotal 0, `cart_items` count 0 in DB while the owned cart row persists | **PASS** |

Existing hermetic coverage (`tests/m5_commerce_contracts.rs`, 17 tests) is preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_cart_core --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **2 passed / 0 failed / 0 ignored**, exit 0 — three serial runs (initial, repeat, and after formatting), identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — existing related regression green |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 65 ignored across 40 groups**, exit 0 — this suite adds exactly +2 ignored live tests (63 → 65, 39 → 40 groups) |
| `git diff --check` | exit 0 |

## 5. Database state assertions

- **CART-01:** `carts` row count exactly 2 after both customers write (one per principal); `cart_items` for user A = 1 (merged line) and for user B = 0 (after B clears); distinct cart UUIDs for A and B; B's empty read has `cart_id=null` before B writes.
- **CART-02:** after the duplicate-merge PUT, `cart_items` for the user = 2 (merged line + separate config); after the cap PUT, `cart_items` = 1 with quantity 25; after the clear PUT, `cart_items` = 0 while the owned cart row persists.
- Rejected writes (quantity 0/26, 51 lines, malformed UUID) leave the previously capped cart unchanged (`total_item_count = 25`), proving the pre-transaction validation boundary.

## 6. UD-11 baseline (recorded, not approved)

The current cart response has no `version`, `etag`, `if_match`, `mutation`, or `resulting_item_id` fields; whole-cart replace regenerates item IDs on each PUT. This is recorded as the **UD-11 baseline only**. No versioning, `If-Match`, optimistic-concurrency, or mutation-response policy is asserted or endorsed here; the Option B proposal remains an owner decision.

## 7. Cleanup evidence

- After the live runs, the leftover `pizzora_it_%` databases were `pizzora_it_46ca097be6a1` (from the initial run, dropped automatically by the next run's `setup_pool()` at start) and `pizzora_it_8f5a41a99e41` (from the final formatted-state run, dropped **by exact name**). Final inventory: **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `920f9418` unchanged; the only new untracked source file is the suite (plus this report).

## 8. Limitations and remaining gated work

- **CART-03/04** (persistence detail and concurrent whole-cart replacement) belong to Session 4 (w1:p5) in a separate file and are not covered here.
- **M5-T03** (validation/persistence) is not started; T03's B-20 parity items remain behind the M5 plan-review gate.
- **UD-11** (cart versioning/`If-Match`/mutation responses) remains an owner decision; only the current no-version baseline is recorded.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending.**

## 9. Next step

Live slot is released after the final cleanup above. Session 4 (w1:p5) can execute CART-03/04 live on the same disposable environment, then Session 2 (w1:p2) independently reviews both packages.
