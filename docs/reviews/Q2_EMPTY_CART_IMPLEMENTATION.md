# Q-2 — Empty-Cart Quote Implementation Evidence

- **Task:** Q-2, Implementor B
- **Branch / base:** `m5-q2-impl` at `7107a4dac4adaaa698ff01893ae6d93be67837a1`
- **Worktree:** `/workspace/worktree/pizzabi-m5-q2`
- **Decision:** D-05 approved the M5 plan, including `400 EMPTY_CART` for empty quote input
- **Status:** **IMPLEMENTED AND LIVE-VERIFIED — required total 6/0; independent review pending.**

## 1. Approved behavior and narrow implementation

`PricingService::quote_price` now checks `request.items.is_empty()` at the quote entry, before modifier-feature checks, parsing, database acquisition, address lookup, or delivery-zone resolution. It returns:

```text
HTTP 400
error.code = EMPTY_CART
error.message = At least one cart item is required for a pricing quote.
error.details = {}
```

The nested error envelope remains unchanged. Nonempty quote calculations, Q-1 delivery-minimum enforcement, checkout behavior, and all other operations are untouched. Cart validation retains its separate canonical empty-input response; no shared validator or core behavior changed.

## 2. Files changed

- `rust/crates/pizzora-api/src/services/pricing.rs` — the single quote-boundary empty-list guard.
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs` — the former zero-value Q-2 observation now expects 400 `EMPTY_CART`; Q-1/Q-3 and other quote coverage remain.
- `rust/crates/pizzora-api/tests/pg18_m5_q2_empty_cart.rs` — new one-test live suite for exact empty-quote envelope, one-item ordinary quote, and empty cart-validation regression.
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — Q-2 note only, preserving the historical observation and recording implementation with live verification pending.
- `docs/roadmap/tasks/Q-2.md` — task status/checklist/history.
- `docs/reviews/Q2_EMPTY_CART_IMPLEMENTATION.md` — this report.

No production file other than `pricing.rs` changed. No Q-1, Q-3, B-20, D-01, checkout, error-mapping, catalog, core, migration, Android, or shared roadmap status file was edited.

## 3. Added live coverage

`pg18_m5_q2_empty_quote_rejected_and_cart_validate_stays_empty` proves:

1. Empty delivery quote with a nonexistent address still returns 400 `EMPTY_CART`, demonstrating the guard precedes address/zone resolution. It asserts exact code/message, empty details, and nonempty correlation ID/timestamp.
2. One ordinary delivery item returns 200 with subtotal 40000, discount 0, tax 2000, delivery fee 4000, total 46000, and a resolved delivery zone, preserving nonempty/Q-1 behavior.
3. Empty cart validation returns 200 with `cart_id=null`, no items, zero subtotal/count, `all_available=true`, zero unavailable count, and no persisted cart or order.

The existing `pg18_m5_quote_core` error matrix now expects the same canonical empty-quote rejection on its zone-free path. Existing `pg18_m5_cart_validation` VAL-01 continues to assert empty validation and read-only behavior.

## 4. Offline verification

Commands ran from `/workspace/worktree/pizzabi-m5-q2/rust` unless noted.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** — no diff after formatting, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** — exit 0 |
| `cargo test --workspace --all-features --locked` | **PASS** — **155 passed / 0 failed / 109 ignored across 55 groups**; merged baseline 155/0/108 across 54 changed only by the one new ignored test and its binary |
| `cargo test -p pizzora-api --test pg18_m5_q2_empty_cart --all-features --locked --no-run` | **PASS** — focused live suite compiles; not live execution |
| `git diff --check` (worktree root) | **PASS** — exit 0 |

The hermetic output explicitly lists the new test as ignored. No hermetic test was added or removed.

## 5. Authorized live execution and results

The orchestrator granted a serial slot. Preflight with `psql` reported **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5)**, zero `pizzora_it_%` databases, and zero active non-idle sessions. The three authorized suites ran separately and serially with the same URL and `--ignored --test-threads=1`:

| Command | Actual result |
|---|---|
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_q2_empty_cart --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed**, 0.51s |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed**, 1.10s |
| `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_validation --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed**, 1.43s |

Required total: **6 passed / 0 failed**. No other live suite ran.

Passing tests:

- `pg18_m5_q2_empty_quote_rejected_and_cart_validate_stays_empty`;
- `pg18_m5_quote01_canonical_pricing_delivery_pickup_discounts_modifiers`;
- `pg18_m5_quote02_error_matrix_and_observed_divergences`;
- `pg18_m5_val01_validate_is_read_only`;
- `pg18_m5_val02_replace_hard_write_matrix`;
- `pg18_m5_val02_validate_soft_issue_matrix`.

## 6. Cleanup and earlier environment interruption

An earlier slot attempt could not start because the sandbox had removed `psql` and the listener (`Connection refused`). The blocker was reported without self-provisioning. The orchestrator subsequently restored the documented disposable PostgreSQL 18.7 environment, enabling the successful preflight and runs above.

After the three suites, the only leftover was `pizzora_it_d89d312b842a`. Exact-name cleanup terminated zero remaining backends and successfully executed `DROP DATABASE "pizzora_it_d89d312b842a"`. The final combined query returned zero `pizzora_it_%` databases and zero active non-idle sessions. `pizzora_admin` and `pizzora_it_admin` remain intact.

The six owned files are committed separately on `m5-q2-impl`; the exact commit hash is included in the orchestrator report. No push occurs and independent acceptance is not claimed.
