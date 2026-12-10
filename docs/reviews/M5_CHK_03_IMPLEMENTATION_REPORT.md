# M5-T07 Package M5-CHK-03 Implementation Report

| Field | Value |
|---|---|
| Package | **M5-T07 — Checkout and order creation**, package **M5-CHK-03** only (stock reservation/decrement, insufficient-stock rollback, deterministic concurrent final-unit race) |
| Session | Session 1 / implementation agent (w1:p1) — owner of CHK-03. Session 4 (w1:p5) owns CHK-06 separately; Session 2 (w1:p2) reviews after both packages. T02 is COMPLETED with independent ACCEPT; T04 QUOTE-01–03 are independently ACCEPT. |
| Date | 2026-12-10 |
| Branch | `rust-m4-auth` |
| HEAD at assignment | `e85be0163208632994dd9dfc7c75ffd6ea3bac04` (integration merge); the tree had advanced to `00eb29171d932f136a9676b8b9b2672edc739a84` (docs commit on top) when work began — all verification ran at `00eb2917`. No commits or pushes by this session. |
| Status | Implementation and live verification complete for CHK-03. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. M5-T07 stays `IN_PROGRESS` while CHK-06 (Session 4) and the remaining packages/acceptance are outstanding. |
| Production changes | **None.** Test suite and this report only. No schema/migration change (migrations `0001`–`0011` untouched). No roadmap documents were edited — the orchestrator consolidates roadmap evidence. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, seeded dough 2000g / cheese 500g with recipes 250g dough per variant unit and 50g cheese per topping unit, slot date `2099-01-01`).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_checkout_inventory_race.rs` — 3 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_CHK_03_IMPLEMENTATION_REPORT.md` (this report).

**Preserved untouched:** all prior M5 artifacts (including Session 4's `pg18_m5_checkout_lifecycle.rs`, which briefly blocked the workspace clippy gate mid-session with 5 compile errors while in progress and was completed by its owner before this session's final verification), the landed M5 integration work, and all review reports and roadmap documents.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| CHK-03 (stock reservation/decrement) | `pg18_m5_chk03_stock_reservation_and_decrement` | Pre-checkout stock asserted (dough 2000/0, cheese 500/0). First COD checkout qty 2 → **201**; DB: dough `on_hand` 2000→**1500** (2 × 250g), cheese 500→**400** (2 × 50g), `reserved_qty=0` (COD commit decrements on-hand, not reserved); exactly **2 `inventory_reservations` rows** for the order with `status='COMMITTED'` and quantities 500/100; exactly **2 `inventory_ledger` COMMIT rows** with `delta_on_hand` −500 (dough) / −100 (cheese) and `delta_reserved=0`. Second checkout qty 1 → dough 1250, cheese 350; 2 orders total | **PASS** |
| CHK-03 (insufficient-stock rollback) | `pg18_m5_chk03_insufficient_stock_rollback_residue` | Scheduled COD checkout qty 25 with coupon + slot (demand 6250g dough > 2000g) fails at the inventory stage (client error, canonical `INSUFFICIENT_INVENTORY` envelope) **after** the order insert and the in-transaction slot reservation. Full residue: **no order**, the in-transaction slot reservation **rolls back** (`reserved_count=0`, no slot reservation row), no coupon reservation/redemption/usage change, **no inventory ledger movement**, stock unchanged (dough and cheese), no cart mutation. A second attempt (qty 24, demand 6000g) behaves identically; qty 30 was observed to fail pre-transaction with `INVALID_QUANTITY` (quantity cap) and is not used for the residue claim | **PASS** |
| CHK-03 (concurrent final-unit race) | `pg18_m5_chk03_concurrent_final_unit_race` | Three races; each sets dough to exactly **500g** (one qty-2 checkout's worth) and releases two barrier-coordinated COD checkouts (distinct idempotency keys, qty 2 → 500g demand each). The checkout transaction's ordered `FOR UPDATE` inventory row locks make the outcome deterministic: exactly **one 201** and exactly **one 422 `INSUFFICIENT_INVENTORY`** per race; DB: dough `on_hand` **0** (consumed exactly once), `reserved=0`, cheese 400 (one decrement), winner's 2 reservation rows + 2 COMMIT ledger rows only, order count consistent. 9/9 races across 3 runs behaved identically | **PASS** |

Existing hermetic coverage (`tests/m5_commerce_contracts.rs`, 17 tests) is preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override), `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_checkout_inventory_race --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **3 passed / 0 failed / 0 ignored**, exit 0 — two serial runs after the final corrections, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related commerce regression green |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **exit 0** — the gate passes at the current tree (mid-session it was briefly blocked by Session 4's in-progress `pg18_m5_checkout_lifecycle.rs` with 5 compile errors; its owner completed the file before this session's final verification, and the gate now passes without any edit from this session) |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 90 ignored across 49 groups**, exit 0 — this suite adds exactly +3 ignored live tests (87 → 90); the rest of the delta reflects other sessions' suites landed with the integration commits |
| `git diff --check` | exit 0 |

## 5. Stock, race, and residue evidence

- **Reservation/decrement:** COD commit path verified with direct DB assertions — `inventory.on_hand_qty` decremented by the exact recipe demand (dough 250g/unit, cheese 50g/unit), `reserved_qty` unchanged (commit decrements on-hand), `inventory_reservations` rows `status='COMMITTED'` with exact quantities, and idempotent `inventory_ledger` COMMIT rows (`operation_id = commit:{order_id}:{ingredient_id}`) with `delta_on_hand` −500/−100 and `delta_reserved=0`.
- **Rollback:** the single-transaction checkout design rolls back the order insert, the in-transaction slot reservation, and any inventory state together when the inventory stage fails; verified with before/after stock, ledger, reservation, coupon, slot, and cart counts.
- **Race:** the `lock_inventory_rows_ordered` FOR UPDATE locks (sorted by ingredient id) serialize the concurrent transactions on the contended dough row; the loser resumes after the winner's commit and deterministically observes the post-commit stock (0 available) → canonical 422 `INSUFFICIENT_INVENTORY`. Barrier coordination releases both requests simultaneously; the outcome is guaranteed by the row lock, not timing. 9/9 races identical across 3 suite runs.

## 6. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_e7ae6b01ee08` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `00eb2917` unchanged; the only new untracked source file is the suite (plus this report).

## 7. Limitations and remaining gated work

- **M5-CHK-06** (payment/cancel/expiry lifecycle) belongs to Session 4 (w1:p5) and is not covered here; the COD commit path is exercised only as far as reservation/decrement proof requires.
- **Q-3/B-20 parity**, **quote verification at checkout**, and **UD-10 quote identity** remain gated; not asserted here.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending.**

## 8. Next step

Live slot is released after the final cleanup above. Session 4 (w1:p5) can execute CHK-06 live on the same disposable environment, then Session 2 (w1:p2) independently reviews both packages.
