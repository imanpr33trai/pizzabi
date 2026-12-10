# Independent Review — M5-T07 Split Packages CHK-01..CHK-05 and Stable-Toolchain Migration

- **Reviewer:** Session 2 (w1:p2), sole independent reviewer for both packages and the toolchain migration
- **Review date:** 2026-12-10 (source/diff review + hermetic reproduction + live verification on the exclusive reviewer DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, integration HEAD `55a92c6582762ec7c6cdda62b78c7a83ed74c355` (`feat(rust): land M5 verification suites and reliability remediation` — other-session work, preserved) plus the reviewed working-tree changes. The reviewer made no commits.
- **Subjects under review:** `rust/crates/pizzora-api/tests/pg18_m5_checkout_idempotency_residue.rs` (Session 1, CHK-01/04, 3 tests), `rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs` (Session 4, CHK-02/05, 4 tests), `docs/reviews/M5_CHK_01_04_IMPLEMENTATION_REPORT.md`, `docs/reviews/M5_CHK_02_05_IMPLEMENTATION_REPORT.md`, the stable-toolchain migration (`rust/rust-toolchain.toml` 1.88.0 → stable), the `AtomicU64::fetch_update` → `try_update` correction (`pizzora-payments/src/in_memory_gateway.rs`), the stable-Clippy mechanical fixes, and the unused-dependency removals.
- **Prior verdicts preserved:** M5-T01 ACCEPT; remediation ACCEPT; M5-T06 ACCEPT (scoped); M5-T05 ACCEPT (scoped live) + hermetic ACCEPT WITH LIMITATIONS; M5-T02 ACCEPT (current contract); M5-T03 VAL-01–04 ACCEPT (scoped); M5-T04 QUOTE-01–03 ACCEPT (scoped). No roadmap task started; no implementation or roadmap file modified by this review.

## Verdict

**ACCEPT WITH LIMITATIONS.** All seven live tests across both packages were independently executed under the repository **stable** toolchain (3/0 and 4/0, with the race suite repeated green), the commerce regression passed 1/0, all hermetic checks passed under stable, the stable-toolchain migration is verified behavior-preserving with no loss of metrics functionality, and every asserted checkout behavior was verified line-by-line against the production services. **The limitation is the open `ZERO_ORDER_TOTAL` contract question (T07-R-F01):** a full-discount **delivery** checkout currently creates an order with total = delivery fee and zero tax instead of rejecting with `ZERO_ORDER_TOTAL`, while full-discount **pickup** is rejected. This is verified from source and Session 4's live reproduction, and it requires an explicit owner/plan disposition before the checkout contract area can be considered closed. **M5-T07 must not be represented as completed while CHK-03 (inventory races), CHK-06 (payment/cancel/expiry lifecycle), Q-3/B-20 parity, and UD-10 remain gated.** Independent review acceptance ≠ owner acceptance.

## Section A — CHK-01/CHK-04 (Session 1 package)

### Commands and results (stable toolchain, no override)

| Command | Result |
|---|---|
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_checkout_idempotency_residue --all-features --locked -- --ignored --test-threads=1` (run 1) | **3 passed / 0 failed / 0 ignored**, exit 0, 2.75s — all three tests individually `ok` |
| Same command (run 2 — race flake evidence) | **3 passed / 0 failed**, exit 0, 2.57s — the concurrent identical-key races green again |

### Item verification

1. **CHK-01 idempotency** (`pg18_m5_chk01_idempotency_keys_replay_conflict_and_hash_sensitivity`): key validation matches source exactly — trimmed-empty key → 400 `MISSING_IDEMPOTENCY_KEY`, >128 chars → 400 `INVALID_IDEMPOTENCY_KEY` (`services/checkout.rs:50-62`), and invalid keys create zero orders. A valid create yields 201 with a 64-hex SHA-256 `request_hash`, one `COD_PENDING` payment, one coupon reservation + redemption + `usage_count=1`, exactly one `ORDER_PLACED` outbox event and zero gateway events for COD. Same-key identical-payload replay → 200 with `idempotent_replay=true`, the **same order id**, and no side effects (usage still 1, no duplicate event). The hash is **modifier-inclusive and order-insensitive** — `compute_request_hash` sorts topping/standard/half ID arrays and the item parts (`checkout.rs:782-843`) — so a topping-order permutation replays while a real modifier change conflicts with `IDEMPOTENCY_CONFLICT`; changed quantity/coupon/fulfillment also conflict with no new order. **VERIFIED.**
2. **CHK-01 concurrent identical-key race** (`pg18_m5_chk01_concurrent_identical_key_barrier`): three Barrier(2) races; canonical outcome in every race — exactly **one 201 create** and **one 200 idempotent replay**, both referencing the same order id; DB holds exactly one order per key, one payment, one `ORDER_PLACED` event. The serialization is real: `pg_advisory_xact_lock(hashtext(customer_id), hashtext(key))` (`checkout.rs:84-87`) serializes same-key transactions inside PostgreSQL, so the second transaction re-reads and replays — deterministic, not timing-dependent. Green in both of my runs (6 additional races beyond Session 1's reported 15/15). **VERIFIED.**
3. **CHK-04 failure residue** (`pg18_m5_chk04_reservation_failure_residue`): the control establishes real state (order, slot `reserved_count=1` + one slot reservation, coupon reservation + redemption + usage 1, inventory ledger rows > 0). SLOT_FULL at the slot stage → 409 with no new order, unchanged `reserved_count`, no ledger movement. Coupon exhaustion **after** the in-transaction slot reservation → 422 with the slot reservation **rolled back** (`reserved_count=0`, no row), no order, no ledger movement. Inventory insufficiency **after** order + slot + coupon reservations → client error with **everything rolled back**: no order, `reserved_count=0`, no slot row, coupon reservation/redemption/usage at baseline, no ledger movement. All checkouts use `clear_cart=false` with no prior cart: **zero `carts` rows** — no unintended cart mutation. The single-transaction rollback semantics match the checkout implementation (all reservation stages inside one `tx`). **VERIFIED.**

### CHK-01/04 findings

- **T07-R-F02 (P3):** inherited harness observations (no in-code loopback guard on `DATABASE_URL`; serial `--test-threads=1` not code-enforced; lazy teardown), unchanged from previous reviews and not worsened by this suite. Owner: no code action required; boundary remains procedural.
- Note: Session 1's fmt/clippy/workspace evidence was captured at 1.88.0; its suite was re-confirmed at the integration HEAD, and **this review's runs supersede both** — everything here was re-executed under the stable toolchain at the integration HEAD plus working tree, all green.

## Section B — CHK-02/CHK-05 (Session 4 package)

### Commands and results

| Command | Result |
|---|---|
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1` | **4 passed / 0 failed / 0 ignored**, exit 0, 3.34s — all four tests individually `ok` |

### Item verification

4. **CHK-02 validation/state matrix** (three tests): empty items → 400 `EMPTY_CART`; invalid payment method → 400 `MALFORMED_REQUEST`; ASAP-with-slot → 400 `UNEXPECTED_SCHEDULED_SLOT`; SCHEDULED-without-slot → 400 `SCHEDULED_SLOT_REQUIRED`; store paused via `restaurant_settings` → 409 `STORE_CLOSED`; address required/missing/foreign → 400 `ADDRESS_REQUIRED` / 404 `ADDRESS_NOT_FOUND` / 403 `FORBIDDEN`; unserviceable pincode → 422 `ZONE_UNSERVICEABLE` with the pincode detail; below-minimum → 422 `DELIVERY_MIN_ORDER_NOT_MET` with `min_order_paise` detail; unavailable item → 422 singular `CART_ITEM_UNAVAILABLE` with empty details (Q-3 recorded only); coupon not-found/inactive/expired/min-order → the four canonical 422s; slot not-found/inactive → 404 `SLOT_NOT_FOUND` / 422 `SLOT_UNAVAILABLE` with `reserved_count` unchanged. **Every failure path asserts `assert_no_checkout_residue`** — zero rows in `orders`, `payments`, `payment_attempts`, `inventory_reservations`, order-linked `inventory_ledger` (`WHERE order_id IS NOT NULL`, correctly isolating storefront recipe seeding), `coupon_reservations`, `coupon_redemptions`, and `scheduled_slot_reservations`. **VERIFIED.**
5. **CHK-05 placement/snapshots/clear-cart** (`pg18_m5_chk05_cod_razorpay_snapshots_and_clear_cart`): the full-modifier fixture (unit 47,400) is persisted via `PUT /api/v1/cart` first, so clear-cart behavior is genuinely exercised. **COD:** 201, order `PLACED`, payment `CodPending`, subtotal 94,800, discount 10,000, fee 4,000, tax 4,240, total 93,040, coupon snapshot set; direct DB asserts the order row (status/fulfillment/schedule/all amounts/gst 500/coupon), the address snapshot (address_id/pincode/label/line1/city), the full modifier snapshots (`toppings_snapshot` names, `standard_topping_ids`/`standard_topping_removed_ids`, `modifiers_snapshot` keys incl. `standard_topping:<id>` and `standard_topping_removed:<id>` names, `half_and_half_config_name`), payment `COD`/`COD_PENDING`/93,040 with captured/refunded 0, attempt `COD`/`AWAITING_CUSTOMER_PAYMENT` with **no gateway_order_id** — no external gateway call. **Razorpay** (with `clear_cart=true` after a persisted cart): order `PENDING_PAYMENT`, payment `Unpaid`, subtotal 94,800, discount 0 (no coupon), fee 4,000, tax 4,740, total 103,540; attempt `RAZORPAY`/`INITIATING` with no gateway order id (in-memory gateway only; the pre-existing gateway-event/external-service boundary holds). `clear_cart=true` empties `cart_items` while the cart row persists; `clear_cart=false` leaves 1 item; and clearing the cart **does not mutate the already-persisted COD order/item snapshots** (re-read equality). The tax difference (4,240 vs 4,740) is the real engine on the discounted vs undiscounted taxable base. **VERIFIED.**

### CHK-02/05 findings

- **T07-R-F01 (P2 — open contract question, no owner fix assigned):** the reported full-discount delivery divergence is confirmed from source and Session 4's live reproduction. The checkout guard is `if breakdown.total_paise <= 0 → 422 ZERO_ORDER_TOTAL` (`services/checkout.rs:346-351`), so a full-discount **delivery** (subtotal 80,000, coupon 80,000, fee 4,000) produces total 4,000 > 0 and is **accepted as a `PLACED` order with zero tax and total = the delivery fee**, rather than being rejected or explicitly handled as a free-order case; full-discount **pickup** (total 0) does trigger the guard. Session 4's report §3.3 records the observed 201/total-4,000 behavior as a defect reproduction only. This review verifies the observed behavior and the source guard and **makes no disposition**: whether a full-discount delivery is a legitimate fee-only order, requires `ZERO_ORDER_TOTAL`, or requires a free-order contract path is an owner/plan-review question that must be registered (alongside Q-1/Q-2/Q-3) before the checkout contract area closes. Required action: orchestrator/owner disposition; no implementor code change in this review cycle.
- **T07-R-F03 (P3):** inherited harness observations, as above. Owner: no code action required.

## Section C — Stable-toolchain migration and cleanup changes

### Reviewed diffs

- `rust/rust-toolchain.toml`: `channel = "1.88.0"` → `channel = "stable"` (targets re-formatted to multiple lines — cosmetic). Stable resolves to **Rust 1.100.1** (cargo 1.100.1 / rustc 1.100.1 verified on this machine).
- `pizzora-payments/src/in_memory_gateway.rs`: two call sites `AtomicU64::fetch_update(Ordering::SeqCst, Ordering::SeqCst, |cur| cur.checked_sub(1))` → `try_update(...)` — the semantics-preserving rename for a closure that may return `None` (`checked_sub` at 0); identical loop, orderings, and `Err(current)` result. Test-gateway-only code; no production payment behavior touched.
- Stable-Clippy mechanical fixes: `services/checkout.rs:778` (dropped needless `&` in `id_hex[..4].to_ascii_uppercase()` — identical output), `pg18_http_contracts.rs` (three needless-borrow/format-block fixes), `pizzora-core/tests/phase8_golden_parity_tests.rs` and `pizzora-payments/tests/common/mod.rs` (needless-borrow fixes), `pizzora-workers/tests/pg18_workers.rs`, and `pizzora-uniffi/src/lib.rs` (`if let Some/unwrap_err/unwrap` → equivalent `match` — identical semantics, asserted messages unchanged). All output-identical.
- Dependency removals: workspace `metrics = "0.24.2"` and `metrics-exporter-prometheus = "0.17.0"` removed (with the `pizzora-api` entries), and `pizzora-core` removed from `pizzora-config` (no remaining reference, verified by grep). `Cargo.lock`: **0 packages added, 29 removed** (the unused exporters' transitive tree, e.g. `aws-lc-rs`/`aws-lc-sys`) — pure removal, no version churn.

### Verification

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` (stable) | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` (stable) | exit 0 — the migration is clippy-clean under stable with warnings denied |
| `cargo test --workspace --all-features --locked` (stable, fresh) | **155 passed / 0 failed / 85 ignored across 47 groups**, exit 0 — identical hermetic pass count to every prior review (155), so no coverage was lost; ignored 85 = 78 prior + 3 (CHK-01/04) + 4 (CHK-02/05), none executed hermetically |
| Metrics functionality | Preserved: the `/metrics` route (`router.rs:58`) still serves `ops::metrics_scrape` → `state.metrics.render_prometheus(...)`, and `metrics.rs` is a self-contained hand-written Prometheus formatter (std + sqlx only, no external `metrics` crate import) — the removed crates were the audit's recorded *unused-exporter* dependency (API-13 note), so nothing functional was lost |

**Conclusion:** the migration and cleanup changes are behavior-preserving; all changed crates (`pizzora-api`, `pizzora-config`, `pizzora-payments`, `pizzora-uniffi`, `pizzora-workers`, `pizzora-core` tests) retain equivalent coverage, evidenced by the unchanged 155 hermetic passes and the green live commerce regression under stable.

## Commands summary (all under the repository stable toolchain 1.100.1 unless noted)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed** |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 85 ignored across 47 groups**, exit 0 |
| Live: `... pg18_m5_checkout_idempotency_residue ...` | **3/0**, exit 0, runs 1 and 2 (2.75s / 2.57s) |
| Live: `... pg18_m5_checkout_validation_snapshots ...` | **4/0**, exit 0, 3.34s |
| Live regression: `... pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports ...` | **1/0** (16 filtered), exit 0, 1.26s |
| `git diff --check` | exit 0 |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER, canlogin), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: zero `pizzora_it_%` databases, no other session, no other Pizzora test process. Integration HEAD `55a92c6` unchanged.

## Findings register

| ID | Severity | Finding | Owner / required action |
|---|---|---|---|
| T07-R-F01 | **P2** | Open contract question: full-discount **delivery** checkout is accepted (`PLACED`, total = fee, tax 0) instead of `ZERO_ORDER_TOTAL`; guard is `total_paise <= 0` only (`checkout.rs:346-351`). Verified from source and Session 4's live reproduction; **not fixed and not labeled parity** by this review. | Orchestrator/owner: register the divergence (alongside Q-1/Q-2/Q-3) and disposition it under the M5 plan review. No implementor code change in this cycle. |
| T07-R-F02 | P3 | Inherited harness observations: no in-code loopback guard on `DATABASE_URL`; serial execution not code-enforced; lazy teardown (final test DB persists until next run/cleanup). | No code action required; procedural boundary stands. |
| T07-R-F03 | P3 | Same harness observations recorded for the CHK-02/05 package. | No code action required. |
| T04-R-F04 | info | CHK-03 (inventory races) and CHK-06 (payment/cancel/expiry lifecycle) are **not claimed** by either suite or report; Q-3/B-20 parity and UD-10 remain gated. | Future tasks/owner gates. |
| T07-R-F05 | info | Toolchain migration verified behavior-preserving (see Section C). | None. |

No P0/P1 findings; **no required fixes for either implementor** (Session 1 for CHK-01/04, Session 4 for CHK-02/05). The only required action is the T07-R-F01 owner disposition.

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After the live invocations, the only leftover `pizzora_it_%` database was **`pizzora_it_b7af14ce449f`** (created by this review's runs; the slot baseline was empty).
- Dropped by exact name: `DROP DATABASE "pizzora_it_b7af14ce449f"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present with `rolsuper=t`, `rolcanlogin=t`.

## Acceptance layers

Implementation completion (Session 1 for CHK-01/04; Session 4 for CHK-02/05; the toolchain migration per the working tree) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). M5-T07 remains incomplete by design while CHK-03/06 and the gated parity/UD/contract-disposition work (including T07-R-F01) remain open.
