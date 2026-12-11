# T07-EXPIRY-WORKER Phase 1 — Workers Live Suite Execution Report

| Field | Value |
|---|---|
| Assignment | PHASE 1 authorization — execute the existing ignored `pizzora-workers` live suite only (test-execution authorization; no implementation) |
| Session | Agent A / Session 1 (w1:p1) |
| Date | 2026-12-10 |
| Branch | `rust-m4-auth` |
| HEAD | `2b98443403f747a6a2e69cbb0a60e99efdb41c5b` (unchanged; no commits/pushes) |
| Status | **Phase 1 execution complete.** All four ignored workers live tests passed, including the worker-driven expiry lifecycle test. Not self-accepted — independent review and orchestrator acceptance pending. Phase 2 (assertion extension) remains unauthorized and was not started. |
| Files created | `docs/reviews/T07_EXPIRY_WORKER_PHASE1_EXECUTION.md` (this report). No source, test, manifest, roadmap, or toolchain files were edited. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions.
- Harness: `pizzora-workers/tests/pg18_workers.rs` `setup_pool_and_config()` — own `pizzora_it_<12hex>` database per test with `run_locked_handoff` migrations, leftovers dropped at test start, serial `--test-threads=1`.
- Workers runtime exercised via `WorkerRuntime::from_components` with `InMemoryRazorpayGateway` and `InMemoryEmailDeliveryProvider` — no real money or external services. No production/shared environment access.

## 2. Exact commands and results

Run from `rust/` with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override), `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set:

```
cargo test -p pizzora-workers --test pg18_workers --all-features --locked -- --ignored --test-threads=1
```

| Run | Result |
|---|---|
| Run 1 | **4 passed / 0 failed / 0 ignored**, exit 0, finished in 1.19s |
| Run 2 (repeat, stability) | **4 passed / 0 failed / 0 ignored**, exit 0, finished in 1.18s |

Per-test outcomes (identical in both runs):

| Test | Outcome |
|---|---|
| `pg18_sequencer_advisory_lock_assigns_monotonic_gap_free_sequences` | **PASS** — advisory-lock serialized event sequencing assigns monotonic, gap-free stream sequences |
| `pg18_email_post_smtp_crash_window_recovers_and_keeps_single_use_tokens` | **PASS** — outbox email dispatch recovers across a simulated SMTP crash window; single-use token semantics hold |
| `pg18_email_security_key_rotation_aad_tamper_dead_letter_scrub_purge_and_zero_log_leakage` | **PASS** — AAD-tampered envelopes dead-letter, expired envelopes scrubbed, rows purged past retention, zero sensitive values in tracing logs |
| `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` | **PASS** — the worker-driven expiry lifecycle (see §3) |

## 3. Worker-driven expiry lifecycle — actually executed assertions

The passing `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` test executed the production cycle through `WorkerRuntime::run_all_once()` (which calls `ExpirySweepWorker::run_once()`) over a seeded expired `PENDING_PAYMENT` order carrying **ACTIVE** inventory, coupon, and scheduled-slot reservations plus a PENDING gateway outbox row. Assertions actually executed and passing:

1. `report.expiry.expired_orders >= 1` and `report.sequenced_events >= 1` — the real sweep expired the seeded order.
2. Order status transitioned to **`EXPIRED`**.
3. **Inventory release**: `inventory.reserved_qty` returned to **0** for the reserved ingredient.
4. **Slot release**: `scheduled_slots.reserved_count` decremented by exactly 1 for the reserved slot.
5. Gateway outbox row transitioned to **`DISPATCHED`** (order expired prior to gateway dispatch).
6. `notification_inbox` created for the expired order with `SENT_WS` delivery status.
7. Redis-unavailable fallback marks subsequent notifications `PENDING`.
8. Reconciler capture: an open `AWAITING_CUSTOMER_PAYMENT` Razorpay payment is captured by the reconciliation worker.
9. `spawn_background_loops` + `/health/worker` (Healthy) + `/metrics` (uptime/stream-seq metrics present) + graceful `shutdown_and_drain` with loop-health snapshot.

**Not executed / not asserted (recorded as remaining gaps):** coupon reservation status transition (`ACTIVE → EXPIRED`) is not directly asserted; `inventory_ledger` `EXPIRE_RELEASE` rows are not asserted (only the `reserved_qty == 0` outcome); order `version` increment, `order_status_history` row, `audit_log` `ORDER_EXPIRED` row, and coupon `usage_count` unchanged are not asserted; multi-worker `SKIP LOCKED` contention and `batch_size` paging are not exercised. These require the Phase 2 assertions-only extension (unauthorized in this phase).

## 4. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_54099b6b11a2` (the final test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases.
- Final `pg_stat_activity`: zero active non-idle DB sessions.
- `pizzora_admin` remains present and untouched; `pizzora_it_admin` and all other roles untouched; no broad cleanup performed.
- HEAD `2b984434` unchanged; no commits or pushes; the only file created is this report.

## 5. Limitations

- Execution-only authorization: no assertion extensions were made (Phase 2 gaps listed in §3 and detailed in [T07_EXPIRY_WORKER_EVIDENCE_PATH.md](T07_EXPIRY_WORKER_EVIDENCE_PATH.md) §7).
- The expiry sweep was exercised through `run_all_once()` in-process (the production cycle code path); a separately spawned worker binary and multi-worker `SKIP LOCKED` contention were not part of this phase.
- Payment/cancel/expiry lifecycle beyond the sweep (manual cancel, gateway failure release) remains CHK-06-scoped work already accepted elsewhere; not re-claimed here.

## 6. Acceptance

This report records test execution and outcomes only. Independent review (w1:p2) and orchestrator acceptance (w1:p3) are required before the evidence is treated as accepted.
