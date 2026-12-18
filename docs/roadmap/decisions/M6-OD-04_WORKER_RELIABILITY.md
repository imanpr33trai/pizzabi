# M6-OD-04 — Worker Reliability / Supervisor Lifecycle Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-04** |
| Status | **APPROVED (owner, 2026-12-18) — bounded supervisor architecture only; no implementation authorized** |
| Related task | [M6-OPS-T02](../tasks/M6-OPS-T02.md) — Worker runtime reliability and supervisor contract (`PLANNED`, gated on this decision) |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115`; remote ref `refs/heads/rust-m4-auth` matched |
| Evidence sources | Current `runtime.rs`, `sequencer.rs`, `dispatcher.rs`, `expiry_sweep.rs`, `reconciler.rs`, `metrics.rs`, `http.rs`, `main.rs`, `pizzora-config/src/lib.rs`, `pizzora-db/src/outbox.rs`, `pizzora-payments/src/outbox_dispatch.rs`, and `rust/crates/pizzora-workers/tests/pg18_workers.rs` |

> This package preserves the options and recommendation reviewed before the owner decision. On 2026-12-18 the owner approved the recommended bounded supervisor architecture, including its concrete lifecycle, backoff/storm, readiness, drain, and concurrency proposals as **design policy**. Unselected alternatives remain unapproved. This decision grants no implementation scope, behavior change, or environment access; implementation requires a separate scoped assignment with independent review and the full verification lifecycle.

## 1. Problem statement

The current runtime starts four Tokio tasks—sequencer, dispatcher, expiry sweep, and reconciler—and later awaits them through `shutdown_and_drain`. There is no documented supervisor lifecycle, panic-to-restart policy, capped restart backoff, required-vs-optional readiness policy, or configurable dispatcher concurrency. The owner must decide which bounded reliability properties are required before production preparation, and which are optional architecture expansion requiring another owner gate.

The decision must preserve the accepted single-consumer topology and the current outbox claim/idempotency model rather than introducing a competing consumer authority.

### Current source facts

1. `WorkerRuntime::spawn_background_loops` creates four `JoinHandle`s. Current `run_loop` implementations continue polling after ordinary errors. On exit, each loop marks itself unhealthy.
2. Sequencer, dispatcher, expiry sweep, and reconciler mark unhealthy only after the third consecutive failure, but this is not an explicit readiness policy.
3. `shutdown_and_drain` cancels the shared shutdown token and waits for handles with a timeout. Timeout is only logged as a warning; there is no structured per-loop drain result or explicit process-exit policy.
4. Dispatcher concurrency is constructed as literal `4` in `WorkerRuntime::from_components`, clamped to `1..=16`. It is not read from configuration.
5. `pizzora-config` parses all current `WORKER_*` settings into `WorkerConfig`, which currently has no dispatcher-concurrency field. The worker runtime must not parse environment variables directly.
6. Outbox claims use transactional `FOR UPDATE SKIP LOCKED` plus a short processing lease, attempt counter increment, and idempotent dispatch handling. Both `PENDING` and lease-expired `PROCESSING` rows can be reclaimed. That is at-least-once business recovery, not universal exactly-once execution.
7. Payment and email lanes spawn child tasks in `JoinSet`s. The outer loop handle alone does not prove that all dispatch children are quiescent before replacement.
8. `http.rs` exposes readiness based on all recorded dependencies, not a required-vs-optional loop policy.

## 2. Necessary reliability requirements versus optional expansion

### Necessary bounded reliability for this decision

- An explicit per-loop lifecycle/state machine and readiness mapping.
- Heartbeat/staleness detection with an owner-visible threshold.
- Panic detection and restart with capped exponential backoff plus restart-storm protection.
- A required-vs-optional loop policy so a required loop degrades readiness while an optional loop can be degraded without globally taking the worker down.
- Explicit graceful shutdown/drain semantics and tests.
- Dispatcher concurrency made configurable through `pizzora-config` with current behavior as the default.
- Duplicate-loop avoidance with an explicit at-least-once business-recovery and side-effect limitation statement.

### Optional later expansion, not authorized by this package

- Multi-instance lease ownership/fencing, split-brain prevention, or cross-instance recovery orchestration.
- Any schema migration, including additive lease/fencing tables, indexes, or ownership rows.
- A second consumer, a second source of truth, a new runtime topology, or any shared-environment implementation.
- Worker Expiry Phase 2, committed-COD behavior changes, or unrelated feature work.
- Automatic watchdog cancellation/restart of a stalled loop. The recommended default detects staleness for readiness only; any bounded abort/join watchdog requires a separate owner decision.

## 3. Determinate lifecycle and recovery contract

### D-04.1 State machine and ordinary iteration errors

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | **Bounded supervisor lifecycle**: `STARTING`, `RUNNING`, `DEGRADED`, `RESTARTING`, `DRAINING`, `STOPPED`, `FATAL`. `STARTING` becomes `RUNNING` after initialization/first healthy cycle. An ordinary iteration error records the error and enters `DEGRADED`; the current loop is still allowed to continue polling. A subsequent healthy iteration returns to `RUNNING`. A restart is scheduled only when the current loop's error policy says it should stop, and starts only after the old loop and all dispatch children have terminated. | Makes ordinary recoverable error different from panic/replacement. Avoids treating every error as a reason to replace an active loop and preserves the current retry behavior. |
| **B** | Replace the loop after every ordinary error. | Simpler rule, but can discard recoverable work and cause unnecessary restarts. |
| **C** | Introduce an actor-framework or distributed supervision system now. | Potentially richer lifecycle tooling, but new architecture/dependency and operational complexity outside the bounded requirement. Not authorized here. |

The recommended ordinary-error policy is:

1. `RUNNING -> DEGRADED` on iteration error, with metrics updated and polling allowed to continue.
2. `DEGRADED -> RUNNING` after a healthy iteration. A healthy iteration also resets the consecutive-ordinary-error counter to zero.
3. `DEGRADED -> RESTARTING` only after the current iteration returns and the old loop has stopped, or after a panic/unexpected terminal exit. Replacement is never started while the old loop is still executing.
4. **Third consecutive ordinary iteration error without an intervening healthy iteration:** terminate the current loop for replacement after it returns; do not start a fourth ordinary iteration. After the old parent and all dispatch children are quiescent, enter `RESTARTING` with capped backoff. The first or second consecutive error does not trigger replacement and must not be conflated with persistent-failure replacement.
5. An expected terminal completion enters `STOPPED` **only during shutdown/drain**. Any terminal exit outside shutdown/drain is unexpected and enters `DEGRADED`; after the old parent and all dispatch children are quiescent, it enters `RESTARTING` with capped backoff. No restart is scheduled from expected `STOPPED` or from `DRAINING`.

### D-04.2 Panic, unexpected exit, and child quiescence

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | Capture `JoinError` at the outer loop boundary. Classify panic and unexpected terminal exit separately from normal completion. Before any replacement, require the old parent handle **and all dispatch child `JoinSet` tasks** to have terminated or been joined. Only then schedule a new loop after backoff. | Prevents overlapping payment/email/broadcast work with the replacement. Requires explicit child-lifecycle evidence, not just an outer handle await. |
| **B** | Await only the outer `JoinHandle` and immediately restart. | Could overlap an outer supervisor restart with unfinished child dispatch work. Not acceptable. |
| **C** | Do not restart; terminate the process and rely on external process management. | Lowest in-process complexity, but makes degraded recovery dependent on an external supervisor not defined by this milestone. |

### D-04.3 Heartbeat and stale/hang detection

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | Record a heartbeat timestamp on every completed iteration (success or error), and mark a loop **stale** when no heartbeat is observed within `max(3 × configured poll interval, 5 seconds)`. A stale required loop makes readiness unhealthy/503; a stale optional loop alone does not make readiness fail. **Choose detection-only by default**: no automatic hang abort/restart in this option. The limitation is recorded explicitly: a permanently blocked optional loop may require operator intervention, and a permanently blocked required loop keeps readiness unhealthy. | Detects both repeated errors and a non-returning loop without inventing unsafe task-abort semantics. It does not itself recover a permanently blocked loop. A later watchdog requires a separate owner decision with bounded abort/join evidence. |
| **B** | Add a watchdog that aborts and joins a loop after the same staleness threshold, then restarts after child quiescence. | Offers an automatic recovery path but introduces cancellation risk for PostgreSQL transactions, provider calls, and child tasks. Not authorized in the minimal option. |
| **C** | Use only the existing last-successful-heartbeat timestamp. | A loop repeatedly returning errors would look stalled even while it is actively recovering. |

### D-04.4 Proposed exponential backoff, storm circuit, and reset

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | Use the proposed-not-approved exponential restart schedule `delay_n = min(2^(n+1), 300)` seconds for zero-based restart attempt `n`: **2, 4, 8, 16, 32, 64, 128, 256, 300, then 300 seconds** for every later attempt. Each new loop starts only after the previous parent and all dispatch children are quiescent. The first healthy cycle returns to `RUNNING`. Backoff waits are cancellation-aware; shutdown during a wait enters `DRAINING` without restarting. A fault clearing during backoff does not create an early replacement. | Concrete bounded schedule with no hot loop. It preserves a 300-second cap and makes the initial and terminal behavior reviewable. The limitation is that recovery waits for the scheduled backoff unless the owner explicitly selects a different schedule. |
| **B** | Owner-selectable alternative: immediate first restart with the same cap and budget semantics. | May shorten recovery but requires an explicit owner choice and must not silently replace the proposed initial 2-second delay. |
| **C** | Restart immediately on every failure with no cap. | Can create a restart storm and is rejected. |

The proposed-not-approved restart-storm circuit is **per loop**:

1. Allow at most **5 restart starts within a rolling 60-second window**. The sixth start within that window enters `FATAL`; it is not attempted.
2. A budget window starts at the first restart start. The counter decrements only when the window has fully elapsed **and** the current loop has completed one healthy cycle. A healthy cycle after all five starts are older than 60 seconds resets the budget to zero for the next failure window.
3. A failed replacement does not reset the budget. Time passing alone does not reset it if no healthy cycle has occurred.
4. `FATAL` has no automatic restart afterward. A required loop makes readiness unhealthy/503; an optional loop is recorded as degraded but does not independently fail global readiness. Operator recovery requires diagnosis and an explicit approved recovery action after parent/child quiescence, not another implicit restart.
5. The third consecutive ordinary failure is the replacement cutoff; it does not itself enter `FATAL` unless the storm budget is also exhausted.

Acceptance tests for this section must cover:

- The exact schedule through attempt 9 and the 300-second cap on later attempts.
- Third-failure replacement cutoff, with no fourth ordinary iteration before quiescence.
- Sixth restart within 60 seconds producing `FATAL` and no automatic restart thereafter.
- Budget reset only after the full 60-second window plus one healthy cycle; a failed replacement does not reset it.
- Required-loop unhealthy and optional-loop degraded-only behavior after `FATAL`, plus explicit operator-recovery gating.
- Recovery during backoff with no early replacement and cancellation during backoff with no later claim.

### D-04.5 Required-vs-optional loop policy

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | Classify **sequencer and dispatcher as required** for durable processing, and **expiry sweep and reconciler as optional/recovery loops**. A required loop in `DEGRADED`, `RESTARTING`, `FATAL`, stale, or unexpected stopped state makes readiness unhealthy/503. An optional loop in those states is recorded as degraded but does not, by itself, make readiness fail. During shutdown, readiness is not-ready regardless of classification. | Makes primary durability availability explicit while allowing bounded recovery work to be temporarily degraded. Owner must confirm this classification before implementation because expiry/reconciler are operationally important even though they are optional in this readiness model. |
| **B** | Treat all four loops as required. | Simpler mapping, but an optional/recovery loop outage would make the entire worker unavailable and could increase unnecessary downtime. |
| **C** | Treat all four loops as optional except dispatcher. | Maximum availability, but sequencing could silently stop and make durable event ordering unavailable while health remains green. |

### D-04.5A STARTING and terminal readiness mapping

The proposed readiness mapping is explicit for every state and does not rely on the current loop-health default of `true`:

| State | Required loop readiness | Optional loop readiness |
|---|---|---|
| `STARTING` before the first completed healthy cycle | **NOT READY** | **NOT READY** |
| `RUNNING` after a healthy cycle | Ready if all required dependencies are also healthy | Ready |
| `DEGRADED` | Not ready / 503 | Degraded but ready unless a required dependency is unhealthy |
| `RESTARTING` | Not ready / 503 | Degraded but ready unless a required dependency is unhealthy |
| `DRAINING` | Not ready | Not ready |
| Expected `STOPPED` after all handles join during shutdown/drain | Not ready | Not ready |
| `FATAL` | Not ready / 503; no automatic restart and operator recovery required | Degraded but ready unless a required dependency is unhealthy; no automatic restart and operator recovery required |

- Before the first completed healthy cycle, `STARTING` is never ready for either loop class. A loop that has not yet produced an outcome must not silently appear ready because its metric default is `true`.
- On the first healthy cycle, transition to `RUNNING` and apply the normal required/optional mapping. On a first-cycle error, transition to `DEGRADED` and apply that mapping; do not retroactively mark startup as ready.
- Expected `STOPPED` is confined to shutdown/drain. Any other terminal exit is classified as unexpected and follows the `DEGRADED -> RESTARTING` path, not the expected `STOPPED` path.
- M6-OD-06 owns any startup **alert grace or hold-down** policy. This M6-OD-04 readiness rule does not create, reuse, or imply that grace period.

Acceptance tests for this section must cover:

- Required and optional `STARTING` states returning not-ready before the first completed healthy cycle.
- First healthy cycle moving both classes to `RUNNING` and applying the normal readiness mapping.
- First-cycle error moving required to not-ready/503 and optional to degraded-only rather than silently ready.
- Expected `STOPPED` only during drain, with terminal exit outside drain treated as unexpected and never silently mapped as an expected stopped state.
- M6-OD-06 startup grace/hold-down remaining a separate policy and not being used to force `STARTING` readiness.

### D-04.6 Graceful shutdown, cancellation between lanes, and deadline expiry

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | On shutdown: stop accepting new work and new outbox claims, cancel the shared token, signal all child tasks to drain, and wait for active iterations/batches with the configured deadline. `DRAINING → STOPPED` only when all parent and child handles have joined. If cancellation occurs between payment, email, or broadcast lane claims, no subsequent lane claim is started. On deadline expiry, abort pending parent/child work and join it, then transition **`DRAINING → FATAL`**; do not detach, silently exit, or claim success. Record `DRAIN_DEADLINE_EXCEEDED` and exit the process with an explicit failure outcome. Readiness remains not-ready throughout drain and `FATAL`. | Makes cancellation between lanes determinate and prevents a late lane claim. Deadline abort/join is a shutdown safety rule, not the default normal-operation hang watchdog. Requires proving no subsequent claim, no detached child, and the named terminal `FATAL` state after abort-and-join. |
| **B** | Preserve the current wait-and-log behavior without structured per-loop outcome. | Minimal change, but does not prove which loop stopped or whether a timeout left unjoined work. |
| **C** | Immediately abort all tasks on shutdown without joining them. | Faster exit but can strand provider/database effects and makes idempotency/resume semantics unclear. |

### D-04.7 Dispatcher concurrency and configuration ownership

| Option | Description | Trade-offs |
|---|---|---|
| **A (recommended)** | Add `dispatch_concurrency` to `WorkerConfig` in `pizzora-config`, parsed from `WORKER_DISPATCH_CONCURRENCY` with default **4** and existing `1..=16` clamp. `WorkerRuntime::from_components` passes `config.worker.dispatch_concurrency` into `OutboxDispatcherWorker::new`, replacing the literal 4. Preserve the existing batch semantics and default runtime behavior. | Keeps `pizzora-config` as the only runtime configuration authority while allowing bounded tuning. No environment parsing in workers. |
| **B** | Keep the hardcoded default of 4 and document it as immutable. | No config change, but reduces operability under varying load. |
| **C** | Parse `WORKER_DISPATCH_CONCURRENCY` directly in `pizzora-workers`. | Violates the accepted configuration ownership boundary; explicitly rejected. |

## 4. Duplicate-loop avoidance and at-least-once recovery

The recommended option is **duplicate-loop avoidance plus at-least-once business recovery**, not exactly-once execution.

### 4.1 Scheduling guarantee

- Exactly one in-process instance of each loop may exist at a time. A replacement may start only after the previous parent and all dispatch children have terminated or been joined.
- This is an outer-loop scheduling guarantee. It does not prove multi-instance safety and does not prove that a provider receives each side effect exactly once.
- Existing transactional outbox claims use `FOR UPDATE SKIP LOCKED`, a short processing lease, and idempotency data. Expired leases may be reclaimed. They must not be described as universal duplicate-execution prevention.

### 4.2 Stable business identities and durable protections

- **Payment/gateway order:** receipt material comes from the payload or payment-attempt id; gateway order/payment mappings and the outbox event `outbox_order:{gateway_order_id}` provide stable idempotency material.
- **Refund:** `idempotency_key` is preserved through dispatch, and gateway payment/refund mappings provide stable reconciliation material.
- **Notification inbox:** `(user_id, event_id)` uniqueness plus `ON CONFLICT (user_id, event_id) DO NOTHING` suppresses duplicate inbox rows for the same user/event identity.
- **Email:** `Message-ID` is derived from the stable outbox event ID and SMTP from-domain. The current post-SMTP-250/pre-`DISPATCHED` recovery test observes two sends with the same stable Message-ID. That is evidence of duplicate external execution with a stable idempotency identity, not exactly-once delivery.

### 4.3 Explicit residual limitation

A crash after a provider accepts an effect but before the outbox is marked `DISPATCHED` can repeat an external attempt on retry. Payment/email/pub-sub/provider effects may therefore occur more than once even though stable identities and PostgreSQL uniqueness/idempotency prevent duplicate durable records. No default lease fencing or schema migration is introduced to disguise that limitation.

### 4.4 Required recovery acceptance evidence

The future acceptance suite must include post-side-effect/pre-completion recovery cases:

1. Prove the existing stable receipt/refund/idempotency-key mappings and PostgreSQL idempotency outcomes after retry.
2. Prove `(user_id, event_id)` notification-inbox uniqueness on duplicate insert attempts.
3. Prove a retry after SMTP 250 but before `DISPATCHED` reuses the same outbox event ID and `Message-ID`, and records the residual second external send as a limitation rather than an exactly-once guarantee.
4. Use in-memory providers for SMTP and Razorpay gateway behavior wherever applicable. Any PostgreSQL uniqueness/idempotency proof requires a separately authorized disposable slot with preflight and exact-name cleanup.
5. Prove that no replacement starts until both the old parent and all dispatch children are quiescent.

## 5. Scope, artifact ownership, and exclusions

### 5.1 Future implementation file ownership if approved

The following ownership is explicit so the recommendation is implementable within the T02 design:

| Area | Exact ownership |
|---|---|
| Configuration parsing | `rust/crates/pizzora-config/src/lib.rs`: add `WorkerConfig.dispatch_concurrency`, parse `WORKER_DISPATCH_CONCURRENCY` with default 4 and clamp `1..=16`, and add inline parsing tests for default, valid, boundary, invalid, and secret-free error text. |
| Runtime consumer | `rust/crates/pizzora-workers/src/runtime.rs`: pass `config.worker.dispatch_concurrency` to `OutboxDispatcherWorker::new`, preserving the default of 4. |
| Loop/readiness policy | `rust/crates/pizzora-workers/src/metrics.rs` and `rust/crates/pizzora-workers/src/http.rs`: proposed loop state, heartbeat, staleness, and required/optional readiness policy only. These shared files require exclusive serialized ownership with T04. |
| Supervisor implementation | Existing worker modules and, if needed for bounded supervision, `rust/crates/pizzora-workers/src/supervisor.rs`. |
| Unit tests | Inline tests in `pizzora-config/src/lib.rs` and worker source modules for parsing, state transitions, backoff, stale detection, and default behavior. |
| Integration tests | Proposed `rust/crates/pizzora-workers/tests/worker_supervisor_integration.rs` for non-returning loop, panic during dispatch, recovery during backoff, cancellation between lanes with no later claim, deadline expiry, storm cutoff, and post-side-effect recovery. `STARTING` and first-cycle readiness tests must also be explicit. Existing `tests/pg18_workers.rs` is preserved and is not a workaround for missing coverage. |

Only `pizzora-config` and `pizzora-workers` are named for this future implementation. Other crates are excluded unless a later owner decision explicitly names them. No schema or migration file is authorized.

### 5.2 Shared worker file serialization with T04

- M6-OD-04 owns the proposed **loop/readiness staleness policy** in `metrics.rs` and `http.rs`.
- M6-OD-06 separately owns **alert/SLO thresholds and escalation**. The sentence that this package does not approve thresholds means **it does not approve M6-OD-06 alert/SLO thresholds**, not that M6-OD-04 has no proposed readiness staleness threshold.
- T02/T04 may have parallel non-overlapping work, but `metrics.rs` and `http.rs` require exactly one active writer at a time or orchestrator-serialized assignments. No concurrent write grant is implied by either package.

### 5.3 Exclusions

- Any implementation, schema/migration change, multi-instance fencing, external process supervisors, a second consumer, a second source of truth, production/shared-environment access, Worker Phase 2, committed-COD behavior changes, or unrelated runtime redesign.
- Any exactly-once business-side-effect guarantee, default fencing, or universal duplicate-execution prevention claim.
- Any environment-variable parsing in workers.
- Any new threshold for M6-OD-06 alert/SLO policy; that policy remains separately gated.
- **D-02 boundary:** Worker Expiry Phase 2 remains separate and unauthorized. This decision must not be used to reopen order version/status-history/audit expansion, contention/paging work, or committed-COD changes.
- **No production-readiness claim:** this package does not authorize or imply production deployment, production readiness, or production execution.

## 6. Implementation consequences (if approved)

1. A scoped assignment covering only the named `pizzora-config` and `pizzora-workers` areas above, with a bounded supervisor around existing loop implementations and per-loop lifecycle metrics/readiness mappings.
2. Tests for ordinary iteration error, panic, unexpected exit, stale/hang, backoff pending recovery, cancellation between lanes, deadline expiry, and child quiescence before replacement.
3. Existing outbox lease, claim, idempotency, and stable-identity behavior preserved; no new lease or migration authority.
4. If multi-instance fencing is later proposed, it requires a **new owner decision** and an additive, expand-and-contract migration plan with rollback evidence; immutable existing migrations are preserved.
5. T04 may consume the health/readiness contract only after serialized file ownership is assigned; M6-OD-06 may consume metric naming for its separate alert/SLO policy. Those consumers do not gain blanket authorization.
6. T03 configuration inventory must include the new dispatcher setting only if approved; no secrets are introduced.

## 7. Acceptance criteria (for the decision and any future implementation)

1. The owner records a supervisor lifecycle option, heartbeat/staleness threshold, capped backoff/restart policy, required/optional loop classification, drain/deadline behavior, and dispatcher concurrency default before implementation begins.
2. The selected design explicitly distinguishes ordinary error continuation, panic, unexpected exit, stale/hang detection-only behavior, recovery during backoff, and shutdown between lanes. It records the exact proposed-not-approved exponential schedule `2,4,8,16,32,64,128,256,300,300…` with a 300-second cap, the third-consecutive-failure replacement cutoff, and the per-loop restart-storm budget/window/reset semantics. It records whether watchdog abort/restart is excluded or separately authorized.
3. Replacement cannot begin until the old parent and all dispatch children are quiescent. Tests cover the backoff cap, third-failure cutoff, sixth-restart `FATAL`, stable-recovery budget reset, no automatic restart after `FATAL`, non-returning loop, panic during dispatch, recovery while backoff pending, cancellation between lanes with no later claim, and deadline expiry with abort-and-join and explicit failure outcome.
4. No lease fencing, schema migration, second consumer, or new source of truth is introduced by default. Outbox claims remain transactional and idempotent.
5. Stable payment/refund keys, inbox uniqueness, and stable email Message-ID are proven after post-side-effect/pre-completion retry, with PostgreSQL idempotency outcomes and residual duplicate provider effects explicitly recorded.
6. `pizzora-config` parsing and `WorkerConfig` ownership, inline parsing tests, runtime consumer wiring, and exact integration test file ownership are evidenced. No direct environment parsing occurs in workers.
7. Shared `metrics.rs`/`http.rs` have exclusive serialized write ownership between T02/T04. M6-OD-04 owns readiness staleness policy; M6-OD-06 owns alert/SLO thresholds and escalation.
8. Hermetic state-machine, backoff, staleness, readiness, configuration, drain, and recovery tests pass, including exact `STARTING` not-ready acceptance tests and `DRAINING → FATAL` deadline behavior. Any separately authorized disposable live restart/drain evidence uses an exclusive slot.
9. Independent review returns **ACCEPT** or **ACCEPT WITH LIMITATIONS** with those limitations recorded. No task becomes `READY` from this package alone.

## 8. Dependencies and interactions

- **M6-OD-06 (observability):** heartbeat and loop-state metrics may feed the indicator/threshold catalog; this package does not approve M6-OD-06 alert/SLO thresholds or escalation behavior.
- **M6-OD-05 (configuration):** dispatcher configuration becomes part of the production profile inventory, with current defaults preserved.
- **M6-OD-07 (staging):** any restart/drain rehearsal must be separately authorized and disposable; no production or shared environment is implied.
- **M6-OPS-T04:** may consume readiness mapping and health contract after shared-file serialization is recorded.
- **M6-OPS-T08:** may record residual limitations; it does not gain production-readiness or cutover authorization.
- **D-02 / Worker Phase 2:** remains separate and unauthorized.

## 9. Recorded owner decision and current state

**APPROVED (owner, 2026-12-18) — recommended bounded supervisor architecture.** The owner selected **“Approve bounded supervisor (Recommended)”** after independent final re-review ACCEPT. This approves the recommended D-04.1 through D-04.7 design policy: explicit lifecycle and `STARTING`/terminal readiness; third-consecutive-ordinary-error replacement; the `2,4,8,16,32,64,128,256,300,300…` second backoff schedule with the per-loop five-start/60-second storm circuit and `FATAL` behavior; detection-only normal-operation hang handling; required sequencer/dispatcher and optional expiry/reconciler classification; structured drain with deadline abort-and-join to `FATAL`; dispatcher concurrency default 4 with clamp `1..=16` owned by `pizzora-config`; and duplicate-loop avoidance with explicit at-least-once external-effect limitations.

The request-time **AWAITING OWNER** state and all unselected alternatives are preserved above as history. Single-consumer topology remains mandatory. This approval does **not** authorize implementation, fencing, multi-instance operation, schema migration, Worker Expiry Phase 2, committed-COD changes, or any environment access. **M6-OPS-T02 remains `PLANNED`** and requires a separate scoped implementation assignment, exact exclusive file ownership (including serialized T02/T04 shared files), focused and regression verification, and independent review before any integration.
