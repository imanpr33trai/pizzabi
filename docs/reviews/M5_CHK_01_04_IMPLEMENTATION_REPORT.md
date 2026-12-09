# M5-T07 Packages M5-CHK-01 / M5-CHK-04 Implementation Report

| Field | Value |
|---|---|
| Package | **M5-T07 — Checkout and order creation**, packages **M5-CHK-01** (idempotency) and **M5-CHK-04** (coupon/slot failure residue) only |
| Session | Session 1 / implementation agent (w1:p1) — owner of CHK-01/04. Session 4 (w1:p5) owns CHK-02/05 in a separate file; Session 2 (w1:p2) reviews after both packages. T04 QUOTE-01–03 are independently ACCEPT with final combined verification passed. |
| Date | 2026-12-09 |
| Branch | `rust-m4-auth` |
| HEAD at assignment | `920f9418af5453ace2178dab0d1dd2b742071b71` (all live verification for this package executed here) |
| HEAD at completion | `55a92c6582762ec7c6cdda62b78c7a83ed74c355` — the landing commit `feat(rust): land M5 verification suites and reliability remediation` arrived from another session while this package ran; it was preserved untouched, and this package's suite was re-verified at the new HEAD (see §4). No commits or pushes were made by this session. |
| Status | Implementation and live verification complete for CHK-01/04. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. M5-T07 stays `IN_PROGRESS` while CHK-02/03/05/06 remain. |
| Production changes | **None by this session.** Test suite and this report only. The landing commit's remediation (middleware/router/realtime/config) is other-session work that was preserved. No schema/migration change (migrations `0001`–`0011` untouched). No roadmap documents were edited — the orchestrator consolidates roadmap evidence. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, slot date `2099-01-01` with fixed IST windows, fixed paise values, distinct idempotency keys per scenario).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_checkout_idempotency_residue.rs` — 3 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_CHK_01_04_IMPLEMENTATION_REPORT.md` (this report).

**Preserved untouched:** all prior M5 artifacts (including Session 4's files), the RT-01/API-01/API-02 remediation now landed in `55a92c6`, all review reports, and all roadmap documents. This session made **no** edits to production code, shared files, or roadmap documents.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| CHK-01 (key validation) | `pg18_m5_chk01_idempotency_keys_replay_conflict_and_hash_sensitivity` | Missing key → **400 MISSING_IDEMPOTENCY_KEY**; blank (whitespace-only) key → **400 MISSING_IDEMPOTENCY_KEY**; 129-character key → **400 INVALID_IDEMPOTENCY_KEY**; zero orders created by invalid keys | **PASS** |
| CHK-01 (create + state) | same test | Valid key K1 checkout (modifier-rich item + coupon + COD) → **201**, `idempotent_replay=false`; DB: one order with the key and a 64-hex SHA-256 `request_hash`; one payment `COD_PENDING`; one coupon reservation + redemption + `usage_count=1`; exactly one `ORDER_PLACED` outbox event and zero gateway events for COD | **PASS** |
| CHK-01 (replay) | same test | Same key + identical payload → **200** with `idempotent_replay=true` and the **same order id**; DB unchanged: still one order/payment, `usage_count` still 1 (no double increment), no duplicate outbox event | **PASS** |
| CHK-01 (order-insensitive hash) | same test | Same key + topping-order permutation ([A,B] → [B,A]) of the same logical request → **200 replay of the same order** (the hash sorts topping IDs); a real modifier change (dropping a topping) → **409 IDEMPOTENCY_CONFLICT** | **PASS** |
| CHK-01 (payload conflicts) | same test | Same key with changed quantity / removed coupon / changed fulfillment type → each **409 IDEMPOTENCY_CONFLICT** with no new order, payment, or outbox event | **PASS** |
| CHK-01 (concurrent identical key) | `pg18_m5_chk01_concurrent_identical_key_barrier` | Three races × two barrier-released identical-key identical-payload COD checkouts. **Canonical outcome in every race:** both requests succeed — exactly **one 201 create** and exactly **one 200 idempotent replay** — both referencing the **same order id**; DB: exactly one order per key, one payment, one `ORDER_PLACED` event; 15/15 races across 5 runs behaved identically | **PASS** |
| CHK-04 (control) | `pg18_m5_chk04_reservation_failure_residue` | Real successful scheduled COD checkout with coupon + slot (qty 2): **201**; DB: 1 order, slot `reserved_count=1`, one slot reservation row, one coupon reservation + redemption + `usage_count=1`, inventory ledger rows > 0, one `ORDER_PLACED` event | **PASS** |
| CHK-04 (slot-stage failure) | same test | Full slot (capacity 1 already filled) → **409 SLOT_FULL**; residue: no new order, `reserved_count` unchanged, no additional slot reservation row, no inventory ledger movement | **PASS** |
| CHK-04 (coupon-stage failure after slot reservation) | same test | Scheduled checkout on a fresh slot with an exhausted coupon (`max_uses=1` already used) → **422 COUPON_USAGE_LIMIT_REACHED**; residue: the in-transaction slot reservation **rolls back** (`reserved_count=0`, no slot reservation row), no order, no inventory movement | **PASS** |
| CHK-04 (inventory-stage failure after order + slot + coupon reservations) | same test | Scheduled checkout with coupon + slot + qty 25 (insufficient stock: seeded recipe demand exceeds on-hand) → client error (**INSUFFICIENT_INVENTORY** family); residue: the order insert **rolls back** (no order), the slot reservation rolls back (`reserved_count=0`, no row), the coupon reservation/redemption/usage roll back to baseline, no inventory ledger movement | **PASS** |
| CHK-04 (cart residue) | same test | All checkouts use `clear_cart=false` with no prior cart: **zero `carts` rows** exist after the control and every failure — no unintended cart mutation | **PASS** |

Existing hermetic coverage (`tests/m5_commerce_contracts.rs`, 17 tests) is preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_checkout_idempotency_residue --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **3 passed / 0 failed / 0 ignored**, exit 0 — at HEAD `920f9418` (two serial runs) and re-confirmed at HEAD `55a92c6` (three serial runs) after the landing commit |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related commerce regression green at both HEADs |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 81 ignored across 46 groups**, exit 0 — this suite adds exactly +3 ignored live tests (78 → 81); the remainder of the delta reflects the other sessions' suites landed in `55a92c6` |
| `git diff --check` | exit 0 |

## 5. Idempotency, race, and residue evidence

- **Hash sensitivity:** `compute_request_hash` covers fulfillment type, schedule type, slot id, address id, payment method, normalized coupon code, and per-merged-item product/variant/crust/sorted toppings/quantity/cheese/sauce/sorted standard toppings/half config/sorted left-right arrays, with items sorted. Verified live: a topping-order permutation replays (order-insensitive), while a dropped topping, changed quantity, removed coupon, or changed fulfillment type conflicts (modifier-sensitive).
- **Concurrent identical-key race:** 15/15 races across 5 runs produced the canonical outcome — one 201 create and one 200 idempotent replay referencing the same order id — with exactly one order, one payment, and one `ORDER_PLACED` event per key in the database. The barrier releases both requests deterministically; no timing-based conclusion is drawn, and the assertions accept only the canonical outcomes (any non-2xx fails the test).
- **Residue invariants (CHK-04):** every failing checkout (slot full, coupon exhausted at the validate stage, insufficient inventory after the order + slot + coupon reservations) left zero new orders, zero coupon reservations/redemptions, zero slot reservations, an unchanged `reserved_count`, zero inventory ledger movement, and zero cart rows. The single-transaction design rolls back all reservation stages together; the control proves the successful path creates them.

## 6. Cleanup evidence

- After the live runs, the leftover `pizzora_it_%` databases were dropped **by exact name** as identified per run (`pizzora_it_cb2bfc8c7e3f`, then `pizzora_it_1da15774f897` after the re-verification at `55a92c6`). Final inventory: **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- No commits or pushes were made by this session; the landing commit `55a92c6` is other-session work that was preserved, and this package's suite remains an untracked working-tree file on top of it.

## 7. Limitations and remaining gated work

- **M5-CHK-02** (validation/store/address/zone state), **M5-CHK-03** (inventory rollback/concurrency detail), **M5-CHK-05** (snapshots, statuses, clear-cart behavior), and **M5-CHK-06** (payment/cancel/expiry lifecycle) belong to Session 4 (CHK-02/05) and later packages; the payment success/failure/cancel/expiry release flows were deliberately not claimed here.
- **Q-3/B-20 parity** remains separate gated work; no parity claim is made. **Quote verification at checkout and quote identity/TTL/stale behavior** are blocked on UD-10 and were not asserted; the `coupon_code_snapshot` on the order is recorded as the current behavior only.
- **No real money or external payment provider** was used; Razorpay interactions remain on the authorized in-memory test gateway.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending.**

## 8. Next step

Live slot is released after the final cleanup above. Session 4 (w1:p5) can execute CHK-02/05 live on the same disposable environment, then Session 2 (w1:p2) independently reviews both packages.
