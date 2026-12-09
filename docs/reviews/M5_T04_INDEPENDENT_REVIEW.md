# Independent Review — M5-T04 Split Packages QUOTE-01..QUOTE-03 (Sessions 1 and 4)

- **Reviewer:** Session 2 (w1:p2), sole independent reviewer for both packages
- **Review date:** 2026-12-09 (source/diff review + hermetic reproduction + live verification on the exclusive reviewer DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; reviewer made no commits)
- **Subjects under review:** `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs` (Session 1, QUOTE-01/02, 2 tests), `rust/crates/pizzora-api/tests/pg18_m5_quote_checkout_consistency.rs` (Session 4, QUOTE-03, 3 tests), `docs/reviews/M5_QUOTE_01_02_IMPLEMENTATION_REPORT.md`, `docs/reviews/M5_QUOTE_03_IMPLEMENTATION_REPORT.md`, and the actual pricing/quote/zone/address/coupon/checkout services they assert against.
- **Prior verdicts preserved:** M5-T01 ACCEPT; RT-01/API-01/API-02 remediation ACCEPT; M5-T06 ACCEPT (scoped); M5-T05 ACCEPT (scoped live) plus hermetic ACCEPT WITH LIMITATIONS; M5-T02 ACCEPT (current contract); M5-T03 VAL-01–04 ACCEPT (scoped). No roadmap task started; no implementation or roadmap file modified by this review.

## Verdict

**ACCEPT (scoped to the current-contract evidence for QUOTE-01 through QUOTE-03).** All five live tests were independently executed twice by this reviewer (2/0 and 3/0 per suite, both runs), the commerce HTTP regression passed 1/0, all hermetic checks passed (including a fresh full workspace run), and every asserted behavior was verified line-by-line against the production services — including the canonical pricing vectors (GST splits, caps, round-half-up boundary, half-and-half averaging), the complete error matrix, the Q-1/Q-2/Q-3 divergences asserted as observed current behavior only, and the quote/checkout consistency with direct order-row and coupon-state assertions. No defects found; neither implementor needs to change anything.

**This verdict does not complete M5-T04.** **Q-1/Q-2/Q-3 production dispositions remain behind the M5 plan-review gate** (asserted here as observed divergences only, never fixed or presented as parity), **VAL-05/B-20 parity** and **UD-10** (quote identity/TTL/binding — the stateless response shape is recorded as the UD-10 baseline only) remain gated, and **QUOTE-04/T07 lifecycle** claims are absent. Independent review acceptance ≠ owner acceptance (pending with the orchestrator).

## Commands and results (all executed by this reviewer; hermetic runs touched no database)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — T08.1 hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 78 ignored across 45 groups**, exit 0 (reviewer tallied: 45 result groups; passes sum to 155; ignored sum to 78 = 73 prior + 2 + 3, none executed hermetically) |
| `git diff --check` | exit 0 |
| Live: `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` (run 1) | **2 passed / 0 failed / 0 ignored**, exit 0, 1.88s — both QUOTE-01 and QUOTE-02 individually `ok` |
| Live: `... cargo test -p pizzora-api --test pg18_m5_quote_checkout_consistency --all-features --locked -- --ignored --test-threads=1` (run 1) | **3 passed / 0 failed / 0 ignored**, exit 0, 2.52s — all three QUOTE-03 tests individually `ok` |
| Live run 2 (repeat of both suites for flake evidence) | `pg18_m5_quote_core` **2/0** exit 0 (1.78s); `pg18_m5_quote_checkout_consistency` **3/0** exit 0 (2.39s) |
| Live regression: `... cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** (16 filtered), exit 0, 1.26s |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: zero `pizzora_it_%` databases, no other session on `pizzora_admin`/`pizzora_it_%`, no other Pizzora test process. HEAD `920f9418` unchanged.

## Item-by-item verification (each independently executed live and source-checked)

1. **QUOTE-01** (`pg18_m5_quote01_canonical_pricing_delivery_pickup_discounts_modifiers`): canonical pricing verified end-to-end on the real engine — delivery (subtotal 80,000, taxable 80,000, fee 4,000, GST 500 bps, tax 4,000 with cgst 2,000/sgst 2,000, total 88,000, zone DTO resolved) and pickup (fee 0, `delivery_zone` null, total 84,000); flat 10,000 → taxable 70,000, tax 3,500 (1,750/1,750), total 77,500 with the applied coupon echoing the **normalized uppercase** code; percent 20% uncapped → 16,000; percent 50% capped → raw 40,000 **capped to 10,000** (`PricingEngine::calculate_discount_paise` caps at `max_discount_paise`, `pricing.rs:160-165`); the **round-half-up boundary** flat 9,990 → taxable 70,010 → tax **3,501** with the asymmetric cgst 1,750/sgst 1,751 split (matching `tax_paise = Money::bps_of(...)` with cgst = tax/2, sgst = tax − cgst, `pricing.rs:219-221`); modifier extras with half-and-half averaging → unit 51,200 (`avg(40,000, 44,000) + 4,000 surcharge + 2,500 cheese + 1,500 sauce + 1,200 standard`), `modifier_extra_paise` 9,200, tax 2,560 (1,280/1,280), total 57,760, with resolved item views. **UD-10 baseline only:** the raw quote contains none of `quote_id`/`quote_hash`/`generation`/`issued_at`/`expires_at`/`cart_version`. **VERIFIED.**
2. **QUOTE-02** (`pg18_m5_quote02_error_matrix_and_observed_divergences`): unserviceable pincode → 422 `ZONE_UNSERVICEABLE`; unknown address → 404 `ADDRESS_NOT_FOUND`; another customer's address → 403 `FORBIDDEN` (address ownership enforced on the quote path); inactive product → **422 singular `CART_ITEM_UNAVAILABLE`** (Q-3 observed divergence: canonical plural code and per-item details absent); foreign product → 400 `INVALID_PRODUCT_ID` (the quote path runs the hard FK check); expired → 422 `COUPON_EXPIRED`; unknown → 422 `COUPON_NOT_FOUND`. The **Q-1 divergence is recorded as observed behavior only**: a zone with `min_order_paise` 100,000 is resolved for a subtotal of 80,000 and the quote returns 200 with the zone attached (fee 5,000, total 89,000) and no `DELIVERY_MIN_ORDER_NOT_MET`. The **Q-2 divergence** is recorded: an empty item list quotes successfully (subtotal 0, tax 0, total = the 4,000 fee) instead of the canonical 400 `EMPTY_CART`. Delivery without address or pincode resolves no zone and no fee. Nothing was fixed or presented as parity. **VERIFIED.**
3. **QUOTE-03** (three tests): for identical quote/checkout inputs, delivery (80,000/0/4,000/4,000/88,000), pickup (40,000/0/0/2,000/42,000), and flat-coupon delivery (80,000/10,000 → 70,000 taxable/4,000/3,500/77,500) match across the quote breakdown, the checkout response, and the **direct `orders`/`order_items` rows** (subtotal/discount/fee/tax/total/gst snapshot, coupon snapshot, item count 1, matching unit/line totals); the coupon case additionally asserts `usage_count=1` and one redemption row. The Q-1/Q-3 test proves below-min subtotal 10,000 quotes successfully while checkout rejects 422 `DELIVERY_MIN_ORDER_NOT_MET` (with `min_order_paise` detail), and an unavailable item produces the same singular generic code and message with **empty details** on both paths — with **zero orders persisted after all failure paths**. No quote identity/TTL/binding/stale assertion and no T07 lifecycle claim anywhere. **VERIFIED twice.**
4. **Scope/gates:** neither package introduced production, shared-helper, migration, or roadmap changes (verified by inspection of the working tree and both reports). `tests/m5_commerce_contracts.rs` (17 hermetic tests) still passes; the commerce HTTP regression passes. Session 4's initial helper failure was confined to **its own test file** (a nonexistent `order_items.created_at` column in its SQL helper, corrected to order by the existing `order_items.id`), with the failed-run database `pizzora_it_75382d52cae9` dropped **by exact name** before rerunning — matching its report §6.2 and requiring no production change. **VERIFIED.**

## Findings

| ID | Severity | Finding | Evidence |
|---|---|---|---|
| T04-R-F01 | P3 | Inherited harness observations (pre-existing `tests/common/mod.rs`, unchanged by these packages): no in-code loopback/disposable guard on `DATABASE_URL` (procedural boundary + `pizzora_it_%` pattern only), serial `--test-threads=1` required but not code-enforced, and lazy teardown leaves the final test's DB until the next run or explicit cleanup. Same substance as the earlier reviews' harness findings; not introduced or worsened by these suites. | `tests/common/mod.rs:153-216`; this run's cleanup below |
| T04-R-F02 | info | Session 4's initial helper failure (PostgreSQL `42703: column oi.created_at does not exist`) was a test-authoring defect confined to its own file, fixed only there, with the failed-run DB dropped by exact name — exactly as reported; no production or shared change was involved. | `M5_QUOTE_03_IMPLEMENTATION_REPORT.md` §6.2; `pg18_m5_quote_checkout_consistency.rs:258-276` |
| T04-R-F03 | info | Q-1/Q-2/Q-3 and the UD-10 baseline are asserted purely as observed current behavior; no quote-identity, TTL, binding, stale-rejection, parity, or T07 lifecycle claim exists in either suite. VAL-05/B-20 remain behind the M5 plan-review gate. | both suites' doc comments; both reports' "Current-behavior boundaries" |

No P0/P1/P2 findings; **no required fixes for either owner** (Session 1 for QUOTE-01/02, Session 4 for QUOTE-03).

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After the live invocations, the only leftover `pizzora_it_%` database was **`pizzora_it_53baedf36014`** (created by this review's runs; the slot baseline was empty).
- Dropped by exact name: `DROP DATABASE "pizzora_it_53baedf36014"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present, `rolsuper=t`.

## Acceptance layers

Implementation completion (Session 1 for QUOTE-01/02; Session 4 for QUOTE-03, per their reports) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). M5-T04 must not be represented as completed while Q dispositions, VAL-05/B-20, or UD-10 gates remain open.
