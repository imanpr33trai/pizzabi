# Independent Review — M5-T07 Final Packages CHK-03/CHK-06 and Combined T07 Verification

- **Reviewer:** Session 2 (w1:p2), sole independent reviewer
- **Review date:** 2026-12-11 (source/diff review + hermetic reproduction + live verification on the exclusive reviewer DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD `00eb29171d932f136a9676b8b9b2672edc739a84` (integration commits `d3480a8`/`e85be01`/`1bdd38a`/`00eb291` landed the prior suites and toolchain migration — other-session work, preserved). The reviewer made no commits.
- **Subjects under review:** `rust/crates/pizzora-api/tests/pg18_m5_checkout_inventory_race.rs` (Session 1, CHK-03, 3 tests), `rust/crates/pizzora-api/tests/pg18_m5_checkout_lifecycle.rs` (Session 4, CHK-06, 2 tests), `docs/reviews/M5_CHK_03_IMPLEMENTATION_REPORT.md`, `docs/reviews/M5_CHK_06_IMPLEMENTATION_REPORT.md`, and combined T07 consistency with the already-reviewed CHK-01/02/04/05 suites.
- **Prior verdicts preserved:** all earlier verdicts stand, including the M5-T07 CHK-01..05 ACCEPT WITH LIMITATIONS (whose T07-R-F01 P2 open `ZERO_ORDER_TOTAL` contract question remains open and was not revisited here — no disposition has been recorded yet).

## Verdict

**ACCEPT (scoped to the current-contract evidence actually reviewed: combined T07 across CHK-01..06).** Both new suites were independently executed live (3/0 and 2/0, with the final-unit race repeated green), the already-reviewed CHK-01/04 and CHK-02/05 suites were rerun green for combined confidence, the commerce regression passed 1/0, all hermetic checks passed under the stable toolchain, and every asserted behavior was verified line-by-line against the production services — including the ordered `FOR UPDATE` inventory locking that makes the final-unit race deterministic, the full single-transaction rollback, and the Razorpay/COD release/restore lifecycle. No defects found; neither implementor needs to change anything.

**Scope of this acceptance:** T07 is accepted **only for the current-contract evidence actually reviewed (CHK-01..06)**. The **expiry worker** is explicitly not claimed (the lifecycle suite documents that `pizzora-api` does not depend on it; cancellation is the asserted release path), and **Q-3/B-20 parity and UD-10** remain gated. The **T07-R-F01 P2 open contract question from the previous review (full-discount delivery vs `ZERO_ORDER_TOTAL`) remains open** — no disposition has been recorded. Independent review acceptance ≠ owner acceptance (pending with the orchestrator).

## Commands and results (all executed by this reviewer; hermetic runs touched no database)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored** — T08.1 hermetic baseline preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 (after the environment repair below) |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 90 ignored across 49 groups**, exit 0 (reviewer tallied; matches Session 1's claim exactly; see T07B-R-F01 for Session 4's count discrepancy) |
| `git diff --check` | exit 0 |
| Live: `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_checkout_inventory_race --all-features --locked -- --ignored --test-threads=1` (run 1) | **3 passed / 0 failed / 0 ignored**, exit 0, 5.21s — all three tests individually `ok` |
| Same command (run 2 — race flake evidence) | **3 passed / 0 failed**, exit 0, 1.58s — the final-unit race green again |
| Live: `... cargo test -p pizzora-api --test pg18_m5_checkout_lifecycle --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed / 0 ignored**, exit 0, 1.48s — both CHK-06 tests individually `ok` |
| Combined T07 rerun: `... pg18_m5_checkout_idempotency_residue ...` | **3 passed / 0 failed**, exit 0, 1.77s |
| Combined T07 rerun: `... pg18_m5_checkout_validation_snapshots ...` | **4 passed / 0 failed**, exit 0, 2.28s |
| Live regression: `... pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports ...` | **1 passed / 0 failed** (16 filtered), exit 0, 0.78s |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER, canlogin), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: zero `pizzora_it_%` databases, no Pizzora DB session other than the inspection backend, HEAD `00eb291` unchanged.

## Item-by-item verification (each independently executed live and source-checked)

1. **CHK-03 stock reservation/decrement** (`pg18_m5_chk03_stock_reservation_and_decrement`): direct DB assertions on `inventory`, `inventory_reservations`, and `inventory_ledger` — dough 2,000 → 1,500 (2 × 250 g recipe demand) and cheese 500 → 400 (2 × 50 g), `reserved_qty=0` (the COD commit path decrements on-hand, not reserved: `inventory.rs` `immediate_commit` → reservation `COMMITTED`, ledger deltas `(-qty, 0)`, reason `COMMIT`, idempotent `operation_id = commit:{order_id}:{ingredient_id}`); exactly 2 `COMMITTED` reservation rows and 2 COMMIT ledger rows for the order; second checkout decrements again (1,250/350). **VERIFIED.**
2. **CHK-03 insufficient-stock rollback** (`pg18_m5_chk03_insufficient_stock_rollback_residue`): qty 25 demands 6,250 g dough against 2,000 g on hand and fails at the inventory stage **after** the order insert and the in-transaction slot reservation, with the canonical `INSUFFICIENT_INVENTORY` envelope (`inventory.rs:595-602`: `available_qty = on_hand - reserved < required` under the row lock). Full residue: no order, the slot reservation rolls back (`reserved_count=0`, no row), coupon reservation/redemption/usage at baseline, **no ledger movement**, stock byte-identical, zero `carts` rows. A second attempt (qty 24) behaves identically; the report correctly notes qty 30 fails pre-transaction with `INVALID_QUANTITY` and is excluded from the residue claim. Single-transaction rollback semantics match the checkout implementation. **VERIFIED.**
3. **CHK-03 concurrent final-unit race** (`pg18_m5_chk03_concurrent_final_unit_race`): three races; each sets dough to exactly 500 g (one qty-2 checkout's worth) and releases two Barrier(2)-coordinated checkouts with **distinct idempotency keys** (so idempotency cannot mask the race). Exactly **one 201** and **one 422 `INSUFFICIENT_INVENTORY`** per race; DB: dough `on_hand` 0 (consumed exactly once), `reserved=0`, cheese 400, the winner's 2 reservation rows + 2 COMMIT ledger rows only, order count consistent. **The determinism is real:** `lock_inventory_rows_ordered` takes `ORDER BY ingredient_id::text ASC ... FOR UPDATE OF inv` (`inventory.rs:884-905`), so the loser blocks on the contended dough row and deterministically observes the post-winner stock. Green in both of my runs (6 additional races beyond Session 1's reported 9/9). **VERIFIED.**
4. **CHK-06 payment failure** (`pg18_m5_chk06_payment_failure_cancel_releases_and_replay_is_stable`): `POST /api/v1/orders/{id}/payments/fail` (router.rs:127) with `CLIENT_CANCELLED` marks the **latest attempt** `FAILED` with the failure code/reason and no gateway id, while the order stays `PENDING_PAYMENT`, the payment stays `UNPAID`, and **no reservation is prematurely released** — inventory/coupon/slot snapshots asserted equal before and after the failure (`orders`/`payments` services leave release to cancellation). Razorpay remains the in-memory test gateway (no external call; no outbox dispatch asserted). **VERIFIED.**
5. **CHK-06 cancellation releases/restores** (both tests): the cancel path (`orders.rs:658-675`) branches on order status — `PendingPayment` → `release_reserved_inventory` (ACTIVE → `RELEASED`, `reserved_qty` decremented by the reservation quantity with `on_hand` unchanged, ledger `RELEASE` rows) + `release_reserved_coupon` (coupon reservation `RELEASED`, usage/redemption still 0); `Placed`/`Accepted` (COD) → `restore_committed_inventory` (COMMITTED → `RESTORED`, `on_hand` **restored** by the reservation quantity, `reserved_qty` unchanged, ledger `CANCEL_RESTORE` rows); both paths release the scheduled slot (`RELEASED`, `reserved_count` → 0) and mark payment/attempt `CANCELLED`; an `ORDER_CANCELLED` outbox event is written. The test asserts every one of these per-reservation quantity restorations against before/after snapshots. **VERIFIED.**
6. **CHK-06 stable replay after cancellation**: the same idempotency key replayed after cancellation returns **200** with `idempotent_replay=true`, the **same order id**, status `CANCELLED` — no duplicate create (source: the replay path returns the existing order's detail regardless of terminal status, `checkout.rs:87-111`). **VERIFIED.**
7. **Scope/gates:** no external payment provider or real-money use (in-memory gateway only; the lifecycle suite's header and Session 4's report state this explicitly); **no expiry-worker claim** (the suite documents that `pizzora-api` does not depend on the expiry worker and that cancellation is the asserted release path); no production/shared/migration/roadmap change by either package (working tree contains only the two new untracked test files and reports); no Q-3/B-20/UD-10 parity or quote-verification claim. **VERIFIED.**

## Combined T07 consistency (CHK-01..06)

All five suites were green live in this review session under the stable toolchain at HEAD `00eb291`: CHK-01/04 3/0 (rerun), CHK-02/05 4/0 (rerun), CHK-03 3/0 ×2, CHK-06 2/0, plus the commerce regression 1/0 — 12 checkout tests + regression, all passing. The suites are complementary and non-overlapping (idempotency/residue, validation/snapshots, inventory race, lifecycle), and the cross-suite invariants agree (single-transaction rollback in CHK-04 and CHK-03; idempotency semantics in CHK-01 and CHK-06's replay; reservation state machines in CHK-03/04/06).

## Findings

| ID | Severity | Finding | Owner / required action |
|---|---|---|---|
| T07B-R-F01 | P3 | Session 4's hermetic report count (**92 ignored / 50 groups**) does not reproduce: the fresh, authoritative count is **90 ignored / 49 groups** (which matches Session 1's claim exactly and matches the source-level `#[ignore]` census of every suite, including the two new files). Both new suites' own counts (3 and 2) are correct and reproduce. No assertion or verdict is affected. | Roadmap consolidation should use the reproduced numbers (155/0/90/49); no implementor action. |
| T07B-R-F02 | info | The integration landing commit adopted this reviewer's T05-LIVE-F01 hardening recommendation exactly: `pg18_m5_coupons.rs` CPN-04 now accepts the race loser as 422 (validate-stage) or 409 (reserve-stage) with the same canonical `COUPON_USAGE_LIMIT_REACHED` code, plus a new orders-per-coupon invariant — verified as a strengthening, no weakening of any prior assertion. | None. |
| T07B-R-F03 | info | Environment notes: (a) the local stable-toolchain install had corrupted android-std component state (rustup install conflicts); repaired by a full `rustup toolchain uninstall/install` — environment repair only, no repository content affected (same precedent as the earlier `cargo-fmt` repair); (b) an unrelated `/workspace/signet` cargo test process was observed during pre-flight and verified to hold no Pizzora DB session; the Pizzora-specific baseline was exactly as granted. | None. |
| T07B-R-F04 | info | Session 4's initial live failure (cancel response decoded as `CheckoutResponse` instead of the bare `OrderDetailDto`) was confined to its own test file, corrected there, with the failed-run DB `pizzora_it_8fe4e89c95af` dropped by exact name — as reported. | None. |
| T07-R-F01 (carried) | P2 | The open `ZERO_ORDER_TOTAL` contract question from `M5_T07_INDEPENDENT_REVIEW.md` remains open (no disposition recorded). | Orchestrator/owner: register and disposition alongside Q-1/Q-2/Q-3. |

No P0/P1 findings; **no required fixes for either implementor** (Session 1 for CHK-03, Session 4 for CHK-06).

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After the live invocations, the only leftover `pizzora_it_%` database was **`pizzora_it_91a13ca5fed5`** (created by this review's runs; the slot baseline was empty).
- Dropped by exact name: `DROP DATABASE "pizzora_it_91a13ca5fed5"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present with `rolsuper=t`, `rolcanlogin=t`.

## Acceptance layers

Implementation completion (Session 1 for CHK-03; Session 4 for CHK-06, per their reports) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). M5-T07 is accepted only for the current-contract evidence actually reviewed (combined CHK-01..06); expiry-worker behavior, the T07-R-F01 disposition, and any gated Q/B-20/UD-10 work remain separate unless explicitly reviewed.
