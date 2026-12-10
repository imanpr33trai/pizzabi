# T07-EXPIRY-WORKER — Worker-Driven Expiry Evidence Path Investigation

| Field | Value |
|---|---|
| Assignment | Read-only investigation of M5-T07's remaining worker-driven expiry lifecycle gate |
| Session | Agent A / Session 1 (w1:p1) |
| Date | 2026-12-10 |
| HEAD investigated | `2b98443403f747a6a2e69cbb0a60e99efdb41c5b` (branch `rust-m4-auth`) |
| Scope discipline | Read-only investigation; only this report created. No production, test, roadmap, or manifest changes. No PostgreSQL accessed. No expiry behavior implemented. Not self-approved. |

## 1. Executive summary

The worker-driven expiry path is **already implemented as production code and already covered by an existing ignored live test** in `rust/crates/pizzora-workers/tests/pg18_workers.rs`. The missing evidence is **execution**: the four `#[ignore]`d workers live tests have never been run in any recorded session. No new harness, manifest change, or production change is required to produce the evidence — the authorized live slot plus a serial execution of the existing `pizzora-workers` suite is sufficient. A bounded, assertions-only extension of the existing expiry test can close the coverage gaps listed in §7, and two findings (no deterministic multi-worker `SKIP LOCKED` contention test; run-loop interval/cancellation only partially exercised) are recorded as residual.

## 2. Architecture and source evidence

### 2.1 Expiry sweep worker — the production expiry path

| Element | Location | Evidence |
|---|---|---|
| Worker struct | `rust/crates/pizzora-workers/src/expiry_sweep.rs:23-27` | `ExpirySweepWorker { pool, outbox_repo, batch_size, outbox_retention_days }`; constructor clamps batch_size to 1..=200 and retention to >= 1 day (`:30-38`) |
| Single-cycle entry point | `expiry_sweep.rs:41-54` | `pub async fn run_once(&self) -> ExpirySweepSummary` — expires orders, scrubs expired email envelopes, purges dispatched email rows past retention |
| Candidate selection | `expiry_sweep.rs:56-79` | `SELECT id FROM orders WHERE status = 'PENDING_PAYMENT' AND expires_at IS NOT NULL AND expires_at <= NOW() ORDER BY expires_at ASC LIMIT $1` — deterministic, time-based, batched |
| Per-order expiry transaction | `expiry_sweep.rs:81-215` (`expire_single_order`) | Single transaction: candidate **re-check under `FOR UPDATE SKIP LOCKED`** (`:88-99`, safe under multi-worker contention); payment row `FOR UPDATE` (`:104-110`); order → `status='EXPIRED'`, `version = old+1` (`:112-117`); `order_status_history` row with reason `'Payment window expired'` (`:119-129`); `payment_attempts` → `EXPIRED` for INITIATING/AWAITING/AUTHORIZED (`:135-143`); `payments` → `EXPIRED` when UNPAID (`:145-150`); **inventory release** via `InventoryService::release_reserved_inventory(tx, order_id, expired=true, None)` (`:152`); **coupon release** via `CouponService::release_reserved_coupon(tx, order_id, expired=true)` (`:153`); **guarded slot release** — reservation `ACTIVE→EXPIRED` with `RETURNING slot_id`, then `reserved_count = GREATEST(0, reserved_count - 1)` (`:155-172`); gateway outbox row → `DISPATCHED` with `last_error='Order expired prior to gateway dispatch'` (`:174-186`); **`ORDER_EXPIRED` outbox event** (`:188-199`); audit log `ORDER_EXPIRED` with before/after versions (`:201-215`); commit → `Ok(true)` |
| Background loop | `expiry_sweep.rs:216-290` (`run_loop`) | Tick-sleep loop with `CancellationToken` shutdown, consecutive-failure tracking, metrics (`record_loop_success/error`, `inc_orders_expired`, envelope/purge counters), `set_loop_healthy(false)` on exit |

### 2.2 Release-path semantics (pizzora-db)

| Element | Location | Evidence |
|---|---|---|
| Inventory release (expired) | `rust/crates/pizzora-db/src/inventory.rs:746-810` (`release_reserved_inventory`) | Loads ACTIVE reservations `FOR UPDATE`, locks inventory rows in sorted id order, sets reservation status `EXPIRED` (when `expired=true`), writes **`inventory_ledger` rows with `reason='EXPIRE_RELEASE'`, `delta_on_hand=0`, `delta_reserved=-quantity`**, and decrements `inventory.reserved_qty` — restoring availability without returning stock to on-hand |
| Coupon release (expired) | `rust/crates/pizzora-db/src/coupons.rs:651-670` (`release_reserved_coupon`) | `coupon_reservations.status → 'EXPIRED'` when `expired=true`; no redemption and no `usage_count` change (usage increments only on commit) |

### 2.3 Runtime composition and test seams

| Element | Location | Evidence |
|---|---|---|
| Worker runtime | `rust/crates/pizzora-workers/src/runtime.rs:27-46` | `WorkerRuntime` composes sequencer, dispatcher, expiry sweep, reconciler, metrics, shutdown token |
| Component injection | `runtime.rs:52-92` (`from_components`) | Builds all workers from `AppConfig` + injected `RazorpayGateway` and `EmailDeliveryProvider` — the test seam used by the existing harness with `InMemoryRazorpayGateway` / `InMemoryEmailDeliveryProvider` |
| In-process production cycle | `runtime.rs:126-138` (`run_all_once`) | Public method running expiry sweep → sequencer → dispatcher → reconciler once each, returning a `WorkerCycleReport` — **the same production code path the background loops call, executable in-process without spawning the worker binary** |
| Background loops | `runtime.rs:140+` (`spawn_background_loops`), `shutdown_and_drain` at `runtime.rs:191` | Spawned per-worker loops with per-worker poll intervals and `CancellationToken`; drain helper for graceful shutdown |
| Binary startup | `rust/crates/pizzora-workers/src/main.rs:18-50` | `AppConfig::from_env`, pool, optional `--migrate-only`, startup migrations, then background loops + HTTP health/metrics router — a real worker process is **not required** for expiry evidence because `run_once`/`run_all_once` are public in-crate seams |
| Sweep interval / batch config | `runtime.rs:73-78`, `expiry_sweep.rs:30-38` | `config.worker.batch_size`, `config.worker.outbox_retention_days`, `config.worker.sequencer_poll_ms`; sweep interval passed to `run_loop` by the spawn helper |

### 2.4 Expiry source in checkout (what makes an order expirable)

| Element | Location | Evidence |
|---|---|---|
| `expires_at` origin | `rust/crates/pizzora-api/src/services/checkout.rs:16` (`PAYMENT_WINDOW_SECONDS: i64 = 15 * 60`) and order insert columns `:381-410` | Non-COD checkouts set `expires_at = NOW() + 15 minutes` with status `PENDING_PAYMENT`; COD commits immediately (`expires_at = NULL`, `PLACED`) — so the expirable population is exactly the non-committed (Razorpay-path) orders |

## 3. Existing coverage — the evidence path already has a harness and a test

`rust/crates/pizzora-workers/tests/pg18_workers.rs` is an existing ignored live suite with the full isolation strategy:

- **Isolation** (`setup_pool_and_config`, `:44-77`): own `pizzora_it_<12hex>` database per test, leftovers dropped first, `run_locked_handoff` migrations, serial `--test-threads=1` — the same strategy as the API-side suites.
- **Seams**: `WorkerRuntime::from_components` with `InMemoryRazorpayGateway` and `InMemoryEmailDeliveryProvider` (no external payment/email services), `cfg.worker.lease_seconds = 1` for deterministic dispatcher leases.
- **The expiry lifecycle test already exists**: `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` (`:623-1000+`, `#[ignore = "Requires live PostgreSQL 18.6 at DATABASE_URL"]`, `#[tokio::test]`). It seeds an expired `PENDING_PAYMENT` order with **ACTIVE inventory reservation (200 units), ACTIVE coupon reservation, ACTIVE scheduled-slot reservation, and a PENDING gateway outbox row** (`:629-778`), then runs **`runtime.run_all_once()`** (`:790`) and asserts:
  - `report.expiry.expired_orders >= 1` and `sequenced_events >= 1` (`:791-792`);
  - order status `EXPIRED` (`:795-799`);
  - `inventory.reserved_qty` released to **0** (`:801-807`);
  - slot `reserved_count` decremented (`:809-816`);
  - gateway outbox row `DISPATCHED` (`:818-825`);
  - `notification_inbox` created with `SENT_WS` (`:827-836`);
  - Redis-unavailable fallback → notification `PENDING` (`:838-858`);
  - reconciler captures an open `AWAITING_CUSTOMER_PAYMENT` payment (`:860-930`);
  - background loops, `/health/worker`, `/metrics`, graceful `shutdown_and_drain` (`:932-995`).

**The four `#[ignore]`d workers tests have never been executed in any recorded session** — the workers live suites are part of the ignored-test population in every workspace run (e.g., 85-90 ignored in the M5 sessions). The evidence gap is execution, not implementation.

## 4. Dependency graph and API-harness verdict

```
pizzora-core ──▶ pizzora-db ──▶ pizzora-payments ──▶ pizzora-workers ──▶ (binary: main.rs)
      │              │                  │                    │
      └──────────────┴────────────────┴──▶ pizzora-auth ───┘
pizzora-api depends on: core, config, db, auth, payments  (rust/crates/pizzora-api/Cargo.toml:17-21)
pizzora-workers depends on: core, config, db, auth, payments  (rust/crates/pizzora-workers/Cargo.toml:17-21)
```

- **The API test harness cannot currently reach the worker**: `pizzora-api` has no dependency on `pizzora-workers` (verified in `rust/crates/pizzora-api/Cargo.toml:17-21`), and the checkout service only stamps `expires_at` — it never invokes expiry logic. Closing that gap from the API side would require adding a `pizzora-workers` dev-dependency to `pizzora-api` (a manifest change) or spawning the worker binary from the API test harness (process orchestration). **Both are unnecessary**: the workers crate already owns a complete live harness with the same isolation strategy.
- **Verdict**: the API harness is the wrong vehicle for this evidence. The existing `pizzora-workers` live suite is the correct and sufficient vehicle. **No test-manifest or harness change is required** to produce the worker-driven expiry evidence.

## 5. Authorization requirements

| Item | Authorization needed? | Notes |
|---|---|---|
| Execute the existing ignored `pizzora-workers` suite (`pg18_workers.rs`, 4 tests) in the authorized disposable slot | Orchestrator live-slot grant (same discipline as T01/T02/T05/T06/T07 executions) | Suite, harness, and isolation already exist; serial `--test-threads=1`; zero leftover inventory after exact-name cleanup |
| Extend the existing expiry test's database assertions (coupon reservation status, `EXPIRE_RELEASE` ledger rows, order version bump, status-history row, audit row) | Yes — a bounded test-file correction scope (assertions-only, like the CHK packages) | The extension edits `pg18_workers.rs`, which is outside any single package's exclusive-file grant; the orchestrator must issue it |
| Add multi-worker `SKIP LOCKED` contention and `run_loop` interval/cancellation tests | Yes — new-scope decision (new tests, not assertions-only) | Recorded as residual (§7); not required for the expiry lifecycle evidence itself |
| Production or migration changes | **No** | The production expiry path is complete; nothing observed requires code changes |
| API dev-dependency on pizzora-workers | **Not recommended** | Unnecessary given the existing workers harness; would blur crate boundaries for no evidence gain |

## 6. Proposed next implementation task and phases

**Proposed task: M5-T07-EXPIRY-WORKER — execute the worker-driven expiry lifecycle evidence (and bounded assertion extension).**

- **Dependencies:** the authorized disposable PostgreSQL 18.7 slot (same environment and discipline as all M5 live executions); stable toolchain; `DATABASE_URL` as documented in [NEXT_TASK.md](../roadmap/NEXT_TASK.md).
- **Phase 1 — execute (evidence):**
  - `cargo test -p pizzora-workers --test pg18_workers --all-features --locked -- --ignored --test-threads=1` (4 ignored tests, including the expiry lifecycle test).
  - Pre-flight: cluster online, zero `pizzora_it_%` databases, zero active sessions; exact-name cleanup after; `git diff --check`.
- **Phase 2 — bounded assertion extension (separate correction scope, assertions-only):** extend `pg18_expiry_sweep_...` to assert the residue dimensions the current test leaves uncovered (§7 list) — no behavior change.
- **Phase 3 — evidence recording:** implementation report under `docs/reviews/`, roadmap consolidation by the orchestrator, independent review by w1:p2.
- **Verification:** `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo test -p pizzora-workers --all-features --locked`; `cargo test --workspace --all-features --locked`; `git diff --check`; exact per-test live counts and DB-state assertions.

## 7. Residual risks and what remains unverified

- **Unexecuted:** the entire existing workers live suite (4 ignored tests) — expiry lifecycle, sequencer advisory lock, email crash-window recovery, email security rotation/scrub/purge. Execution evidence does not exist until Phase 1 runs.
- **Assertion gaps in the existing expiry test** (candidates for the Phase 2 extension; none assert ordering/state beyond the following observed gaps):
  - `coupon_reservations.status` transition (`ACTIVE → EXPIRED`) is not asserted — only the slot/inventory release outcomes are;
  - `inventory_ledger` `EXPIRE_RELEASE` rows (`delta_reserved = -200`) are not asserted — only `inventory.reserved_qty == 0`;
  - `orders.version` increment (`1 → 2`) and the `order_status_history` row (`'Payment window expired'`) are not asserted;
  - the `audit_log` `ORDER_EXPIRED` row is not asserted;
  - coupon `usage_count` unchanged after expiry (release must not increment usage) is not asserted.
- **Untested concurrency/robustness dimensions:** multi-worker `SKIP LOCKED` contention (two concurrent sweeps over the same candidates), `batch_size` LIMIT paging across sweeps, `run_loop` consecutive-failure/metrics behavior under injected DB faults, and sweep-interval timing. These are optional hardening beyond the lifecycle evidence.
- **Risks:** the expiry sweep's guarded slot release decrements only on `ACTIVE → EXPIRED` (guarded, so double-sweeps cannot double-decrement — verified by code at `expiry_sweep.rs:155-172`, but not covered by a dedicated double-sweep test); email envelope scrub/purge interacts with retention config (`outbox_retention_days`) — the existing test covers the happy path only.
- **Not in scope anywhere:** Q-3/B-20 parity, UD-10 quote identity, CHK-06 payment-provider lifecycle beyond the reconciler capture already covered, and M5 exit (owner review).

## 8. Investigation method note

All findings derive from reading the named source files at HEAD `2b984434` with file:line references above. No PostgreSQL connection was made, no test was executed, and no behavior was implemented or claimed as verified.
