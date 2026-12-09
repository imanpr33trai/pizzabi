# M5-T04 Packages M5-QUOTE-01 / M5-QUOTE-02 Implementation Report

| Field | Value |
|---|---|
| Package | **M5-T04 — Pricing quote APIs**, packages **M5-QUOTE-01** and **M5-QUOTE-02** only |
| Session | Session 1 / implementation agent (w1:p1) — owner of QUOTE-01/02. Session 4 (w1:p5) owns QUOTE-03 in a separate file; Session 2 (w1:p2) reviews after both packages. T03 VAL-01–04 are independently ACCEPT; VAL-05 remains gated. |
| Date | 2026-12-08 |
| Branch | `rust-m4-auth` |
| HEAD (start and end) | `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; no commits/pushes) |
| Status | Implementation and live verification complete for QUOTE-01/02. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. M5-T04 stays `IN_PROGRESS` while QUOTE-03, the Q plan-review dispositions, and UD-10 remain. |
| Production changes | **None.** Test suite and this report only. No schema/migration change (migrations `0001`–`0011` untouched). No roadmap documents were edited — the orchestrator consolidates roadmap evidence after both packages. |
| Session note | A sandbox reset wiped PostgreSQL after authoring; a BLOCKED report was sent to the orchestrator, which restored the environment using the documented NEXT_TASK.md recipe; execution resumed from the bounded state without repeating authoring. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001` with min-order 20000/fee 4000/ETA 30, seeded GST 500 bps from migration `0002`, fixed paise values, a second topping and an active half config seeded through the approved test-only SQL path).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs` — 2 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_QUOTE_01_02_IMPLEMENTATION_REPORT.md` (this report).

**Preserved untouched:** all prior M5 artifacts (`tests/common/m5/`, `m5_*_contracts.rs`, `pg18_m5_catalog.rs`, `pg18_m5_delivery.rs`, `pg18_m5_coupons.rs`, `pg18_m5_cart_core.rs`, `pg18_m5_cart_validation.rs`), Session 3 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`), the pre-existing `tests/common/mod.rs` +2 edit, Session 4's file, and all review reports and roadmap documents.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| QUOTE-01 (delivery) | `pg18_m5_quote01_canonical_pricing_delivery_pickup_discounts_modifiers` | Delivery, no coupon: subtotal 80000, taxable subtotal 80000, discount 0, taxable amount 80000, fee 4000, gst 500 bps, **tax 4000** (cgst 2000 / sgst 2000), total 88000; zone DTO resolved (pincode, min-order 20000, fee 4000, ETA 30); item view line total 80000; `is_accepting_orders=true` | **PASS** |
| QUOTE-01 (pickup) | same test | Pickup: fee 0, **`delivery_zone` null**, tax 4000, total 84000 | **PASS** |
| QUOTE-01 (flat discount) | same test | FLAT 10000: discount 10000, taxable amount 70000, tax 3500 (cgst 1750 / sgst 1750), total 77500; `applied_coupon` echoes the **normalized uppercase** code with `discount_paise` 10000 | **PASS** |
| QUOTE-01 (percent uncapped) | same test | PERCENT_BPS 2000: discount 16000 (half-up rounding of 16000.5), taxable 64000, tax 3200, total 71200 | **PASS** |
| QUOTE-01 (percent capped) | same test | PERCENT_BPS 5000 with `max_discount_paise` 10000: raw 40000 capped to **10000**, tax 3500, total 77500 | **PASS** |
| QUOTE-01 (round-half-up boundary) | same test | FLAT 9990 → taxable amount 70010 → **tax 3501** (70010 × 500 bps = 3500.5 rounds half-up; cgst 1750 / sgst 1751 asymmetry), total 77511 | **PASS** |
| QUOTE-01 (modifier extras + half averaging) | same test | Cheese 2500 + sauce 1500 + standard 1200 + half config (left=[A], right=[B], surcharge 4000): unit = avg(variant+crust+left, variant+crust+right) + surcharge + cheese + sauce + std = **51200**; `modifier_extra_paise` **9200**; tax 2560 (cgst 1280 / sgst 1280); total 57760; item modifier views present with `half_and_half_surcharge_paise` 4000 and `is_available` true | **PASS** |
| UD-10 baseline | same test | The stateless quote response contains no `quote_id`/`quote_hash`/`generation`/`issued_at`/`expires_at`/`cart_version` fields (baseline only; no policy asserted) | **PASS** |
| QUOTE-02 (unserviceable zone) | `pg18_m5_quote02_error_matrix_and_observed_divergences` | Pincode 560099 → **422 ZONE_UNSERVICEABLE** | **PASS** |
| QUOTE-02 (missing address) | same test | Unknown address UUID → **404 ADDRESS_NOT_FOUND** | **PASS** |
| QUOTE-02 (foreign address) | same test | Another customer's address → **403 FORBIDDEN** — address ownership/IDOR is distinct from zone serviceability | **PASS** |
| QUOTE-02 (unavailable item) | same test | Inactive product → **422 singular `CART_ITEM_UNAVAILABLE`** — the **Q-3 observed divergence** (canonical plural `CART_ITEMS_UNAVAILABLE`; no per-item issue details) recorded, not implemented | **PASS** |
| QUOTE-02 (foreign product) | same test | Unknown product UUID → **400 INVALID_PRODUCT_ID** (the quote path runs the hard FK check) | **PASS** |
| QUOTE-02 (expired/unknown coupon) | same test | Expired coupon → **422 COUPON_EXPIRED**; unknown code → **422 COUPON_NOT_FOUND** | **PASS** |
| QUOTE-02 (Q-1 divergence) | same test | A zone with `min_order_paise` 100000 is resolved for a subtotal of 80000: the quote returns **200** with the zone attached (fee 5000, total 89000) and **no `DELIVERY_MIN_ORDER_NOT_MET`** — the Q-1 observed divergence (checkout enforces the minimum; the quote does not) recorded, not implemented | **PASS** |
| QUOTE-02 (Q-2 divergence) | same test | Empty item list → **200** with subtotal 0, tax 0, items empty, and total equal to the delivery fee (4000) — the Q-2 observed divergence (canonical 400 `EMPTY_CART`) recorded, not implemented | **PASS** |
| QUOTE-02 (no zone on delivery) | same test | Delivery without address or pincode → 200 with `delivery_zone` null and fee 0 (documented behavior) | **PASS** |

Existing hermetic coverage (`tests/m5_commerce_contracts.rs`, 17 tests) is preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **2 passed / 0 failed / 0 ignored**, exit 0 — two serial runs after the final corrections, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related commerce regression green |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 78 ignored across 45 groups**, exit 0 — this suite adds exactly +2 ignored live tests |
| `git diff --check` | exit 0 |

During live bring-up, two of my own expectations were corrected against source-verified behavior (not weakened): the applied coupon code echoes the normalized uppercase form, and the half-and-half case's tax is 2560 paise exactly (51200 × 500 bps). All other totals matched the source-derived arithmetic on the first run.

## 5. Pricing, error, and Q-divergence evidence

- **Pricing formula verified end-to-end live:** subtotal → coupon discount (flat value; percent with half-up paise rounding; `max_discount_paise` cap; capped at subtotal) → taxable amount (full-subtotal discount subtraction when all lines are taxable) → GST via `bps_of` half-up rounding → cgst/sgst split (`tax/2`, remainder to sgst) → total = (subtotal − discount) + delivery fee + tax.
- **Q-1 (recorded divergence):** the quote resolves a zone whose `min_order_paise` (100000) exceeds the subtotal (80000) and returns 200 with the zone attached — no `DELIVERY_MIN_ORDER_NOT_MET` on the quote path. Checkout enforces the minimum; parity is the separately gated Q-1 task.
- **Q-2 (recorded divergence):** an empty item list quotes successfully (200, subtotal 0, total = delivery fee) instead of the canonical 400 `EMPTY_CART`.
- **Q-3 (recorded divergence):** an unavailable item fails the quote with the singular 422 `CART_ITEM_UNAVAILABLE` and no per-item issue details; the canonical contract uses plural `CART_ITEMS_UNAVAILABLE` with details.
- **UD-10 baseline:** the stateless quote carries no identity/TTL/generation/binding fields; no policy is asserted or endorsed.

## 6. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_befa1143541f` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `920f9418` unchanged; the only new untracked source file is the suite (plus this report).

## 7. Limitations and remaining gated work

- **M5-QUOTE-03** (quote/checkout total consistency) belongs to Session 4 (w1:p5) in a separate file and is not covered here.
- **M5-QUOTE-04** (quote identity/TTL/binding/stale behavior) is **blocked on UD-10**; only the stateless baseline was recorded.
- **Q-1/Q-2/Q-3 production changes** remain behind the M5 plan review; only observed divergences were recorded. **VAL-05** (B-20 four-entry-point parity) remains gated.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending.**

## 8. Next step

Live slot is released after the final cleanup above. Session 4 (w1:p5) can execute QUOTE-03 live on the same disposable environment, then Session 2 (w1:p2) independently reviews both packages.
