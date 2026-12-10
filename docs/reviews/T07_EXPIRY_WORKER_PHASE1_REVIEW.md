# Independent Review — T07 Expiry-Worker Phase 1 Execution (Session 1 / Agent A)

- **Reviewer:** Session 2 (w1:p2), independent reviewer (not the implementer; not self-approved)
- **Review date:** 2026-12-10 (independent live reproduction on the exclusive reviewer DB slot)
- **Subject under review:** `docs/reviews/T07_EXPIRY_WORKER_PHASE1_EXECUTION.md` (Phase 1: execution of the existing four-test `pizzora-workers` live suite) at HEAD `2b98443403f747a6a2e69cbb0a60e99efdb41c5b`, against the suite source previously verified in `docs/reviews/T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md`.
- **Prior verdicts preserved:** the evidence-path review (ACCEPT) stands; no implementation or roadmap file modified by this review; Phase 2 was not started and remains unauthorized.

## Verdict

**ACCEPT (scoped to Phase 1 execution evidence at current-contract scope).** The existing four-test workers live suite was independently reproduced by this reviewer under the repository stable toolchain with the prescribed `DATABASE_URL`: **4 passed / 0 failed / 0 ignored**, exit 0 — including `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown`, which genuinely executes worker-driven expiry through `WorkerRuntime::run_all_once()` → `ExpirySweepWorker::run_once()` → `expire_single_order` (the production `FOR UPDATE SKIP LOCKED` path verified line-by-line in the evidence-path review). Session 1's reported results (two runs, 4/0 each) are consistent with my reproduction in every per-test outcome. **The worker-driven expiry lifecycle gate is evidenced at current-contract scope.** The Phase 2 assertion-depth gaps and multi-worker contention hardening remain open and must not be represented as covered.

## Independent reproduction (reviewer's own runs, stable toolchain, prescribed DATABASE_URL)

| Run | Command | Result |
|---|---|---|
| R1 | `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-workers --test pg18_workers --all-features --locked -- --ignored --test-threads=1` | **4 passed / 0 failed / 0 ignored**, exit 0, 2.75s — all four tests individually `ok` |
| R2 (expiry test isolated, stability) | same prefix + filter `pg18_expiry_sweep` | **1 passed / 0 failed** (3 filtered), exit 0, 0.51s |

| Test (R1) | Outcome |
|---|---|
| `pg18_sequencer_advisory_lock_assigns_monotonic_gap_free_sequences` | ok |
| `pg18_email_post_smtp_crash_window_recovers_and_keeps_single_use_tokens` | ok |
| `pg18_email_security_key_rotation_aad_tamper_dead_letter_scrub_purge_and_zero_log_leakage` | ok |
| `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` | ok |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER, canlogin), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: zero `pizzora_it_%` databases, no other session, no other Pizzora test process. HEAD `2b984434` unchanged.

## Worker-driven expiry — actually executed, verified

The passing expiry test drives the real production cycle: `WorkerRuntime::run_all_once()` (`runtime.rs:120-136`) → `ExpirySweepWorker::run_once()` (`expiry_sweep.rs:41-58`) → `expire_pending_orders_once` → `expire_single_order` (`:81-233`) with the production `FOR UPDATE SKIP LOCKED` re-check and the full release/outbox/audit chain — all verified at source in `T07_EXPIRY_WORKER_EVIDENCE_REVIEW.md` and now **executed** here. The nine assertion groups Session 1's report §3 lists match the test source I verified assertion-by-assertion, and all passed in my runs:

1. `report.expiry.expired_orders >= 1` + `report.sequenced_events >= 1` (the sweep expired the seeded order);
2. order → `EXPIRED`;
3. inventory release to `reserved_qty == 0`;
4. slot `reserved_count` decremented by exactly 1;
5. gateway outbox row → `DISPATCHED` (order expired prior to gateway dispatch);
6. `notification_inbox` `SENT_WS`;
7. Redis-unavailable fallback → `PENDING`;
8. reconciler capture of the open `AWAITING_CUSTOMER_PAYMENT` payment;
9. `spawn_background_loops` + `/health/worker` Healthy + `/metrics` + graceful `shutdown_and_drain`.

## Session 1 report verification

| Claim | Verification |
|---|---|
| Two runs, **4 passed / 0 failed** each (1.19s / 1.18s) | Consistent with my independent 4/0 reproduction (2.75s — duration variance is machine-load only, immaterial) |
| Per-test outcomes (§2 table) | Identical to my run |
| §3 expiry assertions (nine groups) | Match the test source verified in the evidence-path review; all passed in my runs |
| §3 remaining-gaps list | Accurate and identical in substance to `T07_EXPIRY_WORKER_EVIDENCE_PATH.md` §7 (see gaps below) |
| Cleanup: leftover `pizzora_it_54099b6b11a2` dropped by exact name; final inventory zero | Consistent with the harness design (lazy teardown) and my own cleanup below |
| HEAD unchanged; only the report created | Verified: `git status` shows only the two untracked investigation/report docs; HEAD `2b984434` |

## Remaining Phase 2 gaps (still unexecuted — recorded, not covered)

1. `coupon_reservations.status` transition (`ACTIVE → EXPIRED`) — not directly asserted.
2. `inventory_ledger` `EXPIRE_RELEASE` rows (`delta_reserved = -quantity`) — not asserted (only the `reserved_qty == 0` outcome).
3. `orders.version` increment (`1 → 2`) — not asserted.
4. `order_status_history` row (`'Payment window expired'`) — not asserted.
5. `audit_log` `ORDER_EXPIRED` row — not asserted.
6. Coupon `usage_count` unchanged after expiry — not asserted.
7. Multi-worker `SKIP LOCKED` contention and `batch_size` paging across sweeps — not exercised (optional hardening scope).

These require the Phase 2 assertions-only extension (and, for item 7, new-scope tests), which remains unauthorized and unstarted. The production code paths for items 1–6 are source-verified (`expiry_sweep.rs:88-233`, `inventory.rs:746-810`, `coupons.rs:651-670`), so the gaps are assertion-depth, not implementation gaps.

## Findings

| ID | Severity | Finding | Owner / action |
|---|---|---|---|
| EXW-P1-F01 | P3 | Reviewer-side transparency: my first execution attempt omitted the prescribed `DATABASE_URL`, so the harness's `AppConfig::from_env()` fell back to a dev-default URL (user `pizzora`) and failed fast at the admin-pool connect (PostgreSQL `28P01`) **before creating any database** — zero `pizzora_it_%` residue existed before my corrected rerun. Recorded as a positive fail-closed observation: without an authorized connection string the workers harness cannot touch the cluster. My error, not the suite's. | None. |
| EXW-P1-F02 | P3 | Inherited harness observations: the `#[ignore]` text says "Requires live PostgreSQL 18.6" (provisioned env is 18.7 — documented delta); lazy teardown leaves the final test's DB until the next run/exact-name cleanup. Unchanged from prior reviews. | None required. |
| EXW-P1-F03 | info | Run-duration variance between Session 1's runs (1.19s/1.18s) and mine (2.75s/0.51s isolated) is machine-load variance; outcomes identical. | None. |
| EXW-P1-F04 | info | The six assertion-depth gaps and the concurrency hardening (item 7 above) remain the open Phase 2/optional scope; the production paths behind them are source-verified, so they are assertion gaps, not implementation gaps. | Orchestrator: issue the Phase 2 assertions-only corrections scope (and optionally the contention scope) if those dimensions should be closed. |

No P0/P1/P2 findings; **no required fixes**. Session 1's Phase 1 report is accurate.

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After my live invocations, the only leftover `pizzora_it_%` database was **`pizzora_it_d9594ab7d62e`** (created by this review's runs; the slot baseline was empty, and my aborted first attempt created nothing).
- Dropped by exact name: `DROP DATABASE "pizzora_it_d9594ab7d62e"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present with `rolsuper=t`, `rolcanlogin=t`.

## Gate statement and acceptance layers

**The worker-driven expiry lifecycle gate is evidenced at current-contract scope:** the production expiry path is source-verified, and its execution is now proven twice by Session 1 and once (plus an isolated re-run) by this reviewer — all green. What remains open is assertion-depth (Phase 2), concurrency hardening (optional), and the separate owner gates (Q-3/B-20 parity, UD-10, `T07-ZERO-TOTAL`). Implementation completion (Session 1's Phase 1 execution) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). Phase 2 must not be represented as covered.
