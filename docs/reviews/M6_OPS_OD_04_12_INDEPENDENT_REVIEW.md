# M6-OD-04 / M6-OD-12 — Independent Decision-Package Review

**Verdict: REJECT**

**Date:** 2026-12-17

**Branch:** `rust-m4-auth`

**HEAD:** `1887aa4c47bae1c31bd673167ceba26d8bf37115`

**Review type:** Documentation-only independent review of decision preparation, not owner approval and not a production-readiness assessment.

The two packages have sound owner-gate framing, but corrections are required before they are presented as owner-ready. The pending serialized register links are intentionally not findings. No task, register, implementation, or status file was edited.

## 1. Findings — M6-OD-04 Worker Reliability

### OD04-R-01 — P1: The recommended concurrency setting is outside the stated authorized implementation scope

**Location:** `docs/roadmap/decisions/M6-OD-04_WORKER_RELIABILITY.md` §3 D-04.7 and §6.1–6.2.

**Observed:** D-04.7 recommends `WORKER_DISPATCH_CONCURRENCY`, while §6.1 limits a future assignment to `rust/crates/pizzora-workers/src/*` only. The accepted architecture makes `pizzora-config` the single source of runtime configuration. Current `rust/crates/pizzora-config/src/lib.rs:192-202` parses every other `WORKER_*` setting into `WorkerConfig`, whose fields at `:473-483` do not include dispatcher concurrency. `WorkerRuntime::from_components` currently passes literal `4` at `rust/crates/pizzora-workers/src/runtime.rs:84-94`.

M6-OPS-T02 §4 permits another crate only when the design decision names it. This package does not name `pizzora-config`; consequently, owner approval of the recommendation as written would not authorize the changes needed to implement it. The same workers-source-only wording also leaves unclear where the required tests, especially any separately authorized live restart/drain tests, may live.

**Expected:** The decision must name every crate and file family required by its recommended option and must preserve the accepted configuration ownership boundary.

**Required correction:** Explicitly name the `pizzora-config` parsing/`WorkerConfig` changes and their tests, the worker runtime consumer, and the exact test ownership (inline unit tests and/or specifically named `pizzora-workers/tests/*` files). Keep all other crates excluded unless separately named. Do not work around the omission by parsing environment directly in `pizzora-workers`.

### OD04-R-02 — P1: Failure, hang/stall, restart, and drain semantics are not yet a determinate lifecycle contract

**Location:** M6-OD-04 §3 D-04.1–D-04.3, D-04.5–D-04.6, §4, and §7.

**Observed:**

- D-04.1 says an ordinary iteration failure enters `DEGRADED` and schedules a bounded restart, but a healthy cycle returns to `RUNNING`; D-04.6 says replacement occurs only after the prior handle terminates. The current loops continue polling after ordinary errors (`sequencer.rs:106-141`, `dispatcher.rs:271-326`, `expiry_sweep.rs:245-293`, `reconciler.rs:31-62`), so the proposal does not say whether an ordinary error terminates the old loop, whether a pending restart is cancelled by recovery, or how both rules hold simultaneously.
- D-04.2 detects a non-returning iteration only as stale/readiness-unhealthy. It does not say whether the minimal recommendation intentionally provides detection without automatic hang recovery, or whether a watchdog cancels/restarts the loop. A permanently blocked optional loop therefore has no proposed recovery path, while a required loop only becomes unavailable.
- D-04.5 requires no new claims after cancellation and a deadline outcome, but leaves the deadline disposition unresolved: abort and join remaining work, detach it, or exit with an error. The outer `JoinHandle` is also not the whole dispatcher lifecycle: payment and email lanes spawn child tasks in `JoinSet`s (`dispatcher.rs:115-163` and `:177-220`). Outer-handle termination alone does not document that all dispatch children are quiescent before replacement.

**Expected:** The owner must be able to approve an unambiguous state machine and shutdown/restart contract that cannot overlap old and new work. Necessary bounded reliability must be distinguished from any optional watchdog or multi-instance expansion.

**Required correction:** Define transitions separately for ordinary iteration error, panic, unexpected exit, stale/hang detection, recovery, and shutdown. Either (a) explicitly choose staleness detection/readiness only and record no automatic hang restart as a limitation/owner choice, or (b) specify bounded watchdog cancellation/abort-and-join behavior. Reconcile ordinary-error retry with the rule that replacement starts only after the old loop **and its dispatch children** have terminated. Specify drain-deadline outcome/process behavior and tests for a non-returning loop, panic during dispatch, recovery while backoff is pending, cancellation between lanes with no subsequent claim, and deadline expiry. Preserve the proposed-not-approved status of all thresholds and states.

### OD04-R-03 — P1: “Duplicate execution prevention” overstates the current business-operation guarantee

**Location:** M6-OD-04 §1 current-source fact 5, §3 D-04.6, and §7.3.

**Observed:** The package says the existing lease/idempotency model avoids duplicate work within a process and presents “Duplicate execution prevention” without distinguishing scheduling from side effects. Current code supports an **at-least-once** recovery model:

- `rust/crates/pizzora-db/src/outbox.rs:90-179` claims both `PENDING` and lease-expired `PROCESSING` rows; `:348-392` increments attempts and moves the lease in a transaction. Completion/retry methods at `:181-291` are keyed by event ID, not a lease owner/fencing token.
- The existing worker test explicitly simulates a post-SMTP-250/pre-`DISPATCHED` failure and observes **two** sends with the same stable Message-ID (`rust/crates/pizzora-workers/tests/pg18_workers.rs:245-308`). This is evidence of duplicate external execution with a stable idempotency identity, not universal exactly-once delivery.
- Payment dispatch uses stable receipt/refund idempotency material (`pizzora-payments/src/outbox_dispatch.rs:58-69`, `:163-168`, and `:304-317`), and inbox rows have a `(user_id,event_id)` uniqueness guard. Those durable protections are important but do not prove that every external email or pub/sub side effect occurs once.

One outer loop per type can prevent duplicate **loop scheduling**; it cannot by itself prevent a post-side-effect/pre-completion retry. Multi-instance fencing is correctly excluded, but the remaining single-process guarantee also needs precise wording and acceptance evidence.

**Expected:** Distinguish (1) no concurrent outer loop, (2) transactional/lease claim behavior, and (3) business-operation idempotency and its residual duplicate-side-effect limits. Do not imply exactly-once execution or multi-instance safety.

**Required correction:** Rename/reword the option around duplicate-loop avoidance plus at-least-once business recovery. Document stable payment/refund keys, inbox uniqueness, stable email Message-ID, and the fact that expired leases and post-side-effect crashes can repeat external attempts. Add acceptance criteria for restart/retry after side effect but before outbox completion, using in-memory providers where applicable: prove the existing stable identities and PostgreSQL uniqueness/idempotency outcomes, and record any residual duplicate email/pub-sub or provider-side effect as an explicit limitation rather than inventing an exactly-once requirement. Require prior dispatch children to be quiescent before replacement without adding fencing or schema migration by default.

### OD04-R-04 — P2: T02/T04 shared-file ownership and threshold authority need explicit separation

**Location:** M6-OD-04 §6.5 and §8; M6-OPS-T04 §4.

**Observed:** T02's workers-source scope overlaps T04's explicit ownership of `rust/crates/pizzora-workers/src/metrics.rs` and `http.rs`. The package says T04 may consume the health contract but does not state how exclusive write ownership is serialized. It also says “this package does not approve thresholds or alert behavior” even though D-04.2 and §7.1 ask the owner to approve a readiness staleness threshold.

**Expected:** T04's independent API-side work may remain parallel, but shared worker files require one active writer or serialized assignments. M6-OD-04 owns the proposed loop/readiness staleness policy; M6-OD-06 separately owns alert/SLO thresholds and escalation. Neither decision grants the other implementation scope.

**Required correction:** State the exact shared-file serialization rule for `metrics.rs` and `http.rs`, and qualify the threshold sentence as no approval of **M6-OD-06 alert/SLO thresholds**, while retaining the proposed M6-OD-04 readiness threshold for explicit owner selection.

## 2. Findings — M6-OD-12 M1-T03 Closure Options

### OD12-R-01 — P2: The error/status evidence row overclaims universal nested-envelope coverage

**Location:** `docs/roadmap/decisions/M6-OD-12_M1_T03_CLOSURE_OPTIONS.md` §3, row “Error/status expansion beyond envelope.”

**Observed:** The package states that every operation documents success and error responses with nested `ApiErrorEnvelope`. Current source and the cited P05 test have explicit exceptions:

- `/api/v1/health/live`, `/api/v1/openapi.json`, and `/metrics` each define only a 200 success (`rust/crates/pizzora-api/src/openapi.rs:2873-2888`, `:2906-2921`, and `:2923-2931`).
- `/api/v1/health/ready` defines 200 and 503 as `HealthReadinessResponse`, not `ApiErrorEnvelope` (`openapi.rs:2890-2904`).
- `m6ops_t01_p05_error_envelope_status_and_code_completeness` deliberately skips all four operational paths (`m6_ops_t01_openapi_contract.rs:537-546`). P05 otherwise checks 4xx/5xx responses, codes, and resolvable schemas.

The accepted evidence supports full global route/method coverage with documented operational exceptions; it does not support the literal “every operation” envelope statement.

**Expected:** Preserve the actual evidence and exceptions rather than broadening it. UD-10/UD-11 conflict-envelope exceptions must also remain explicit.

**Required correction:** Reword the row to distinguish universal success responses from error coverage: identify the four operational exceptions and the health-ready 503 schema, then state that the remaining operations carry the checked 4xx/5xx error/code/schema metadata, including the UD-10/UD-11 conflict schemas. Do not change or weaken the original M1-T03 criterion to fit the wording.

### OD12-R-02 — P3: The closure package omits the four-operation baseline delta it relies on

**Location:** M6-OD-12 §3, row “Global route surface.”

**Observed:** The row gives final 82-path/103-operation parity but never states the baseline 79 paths/99 operations or names the four previously missing operations. Those operations are present in the actual T01 evidence: R16 `PATCH` and `DELETE /api/v1/me/addresses/{id}`, R35 `POST /api/v1/orders/{id}/reorder`, and R18 `PATCH /api/v1/owner/staff/{userId}`. Current static source comparison confirms all four are present and that router and operation-builder sets match at 103/103.

**Expected:** The owner-facing evidence should show exactly what changed from the accepted preparation baseline to final parity, not only the final totals.

**Required correction:** Add the 79-path/99-operation baseline and name all four added operations, then retain the final 82-path/103-operation/103-of-103 parity statement.

## 3. Per-package assessment

### M6-OD-04

The package correctly identifies M6-OD-04 and the T02 gate; preserves the accepted single-consumer topology; keeps lease fencing, multi-instance orchestration, and any additive migration behind separate owner authorization; excludes Worker Expiry Phase 2, committed-COD changes, production/shared access, and production-readiness claims; and labels proposed states, thresholds, backoff, and circuit-breaker values as recommendations. Its source inventory broadly matches the current four-loop runtime, fixed dispatcher concurrency, third-failure health behavior, readiness aggregation, and transactional claim shape.

However, OD04-R-01 through OD04-R-04 leave the recommended option internally unimplementable within its named scope and ambiguous on central reliability guarantees. Correction and independent re-review are required before owner presentation.

### M6-OD-12

The package accurately preserves M1-T03 as `PLANNED`, records M6-OD-12 as `AWAITING OWNER`, offers close-by-reference/separate-prioritization/leave-open options with owner control, and recommends close-by-reference only after explicit owner acceptance. It correctly distinguishes 82 route paths from 103 method operations, cites parity 103/103, P01–P08 at 8 passed/0 failed, hermetic 168 passed/0 failed/135 ignored, and independent ACCEPT. The 135 ignored tests are correctly described as not executed and not passing. W-C WebSocket artifacts, schemas, auth/permission marking, no-new-implementation boundaries, and the prohibition on automatic closure are present.

OD12-R-01 and OD12-R-02 are focused evidence-accuracy/completeness corrections. The owner-choice structure itself is sound, but the factual evidence rows should be corrected and independently re-reviewed before use for closure.

## 4. Evidence inspected

Read in full or in the cited relevant regions, against current files rather than only the authors' summaries:

- Both complete decision packages; `AGENTS.md`; `CLAUDE.md`; roadmap README/status/index/next-task records; `POST_M5_OWNER_DECISIONS.md`; accepted architecture §§2, 4, 6, 8–9, 11–13; M5 D-02; M6-OPS-T02/T04 and milestone records.
- Current `pizzora-workers` runtime, sequencer, dispatcher, expiry, reconciler, metrics, HTTP, main, email, and broadcast source; current `pizzora-db/src/outbox.rs` and `0001_core_schema.sql`; current `pizzora-config/src/lib.rs`; payment outbox dispatch and the relevant worker recovery test.
- Original full M1-T03 and M6-OPS-T01 records; T01 preparation report/review, implementation report, implementation independent review/re-review, completion-sync independent review, closure-evidence note, WebSocket contract, `COMPLETED.md`, current task/index status, `openapi.rs` relevant operation/schema sections, and the complete P01–P08 test source.

The register currently remains `AWAITING OWNER` for M6-OD-04 and M6-OD-12. M6-OPS-T02 and M1-T03 remain `PLANNED` in the authoritative task records/index. The intentionally pending register links to these two package files were not treated as defects.

## 5. Validation commands and observed results

All commands were read-only from `/workspace/pizzabi` unless stated otherwise.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git rev-parse HEAD`; `git status --short --branch`; `git worktree list` | Repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD exactly `1887aa4c47bae1c31bd673167ceba26d8bf37115`; pre-existing register modification, untracked decision/review files, and Android schema observed and preserved; existing worktrees untouched. |
| `git log -5 --oneline --decorate`; `git show --stat --oneline --summary 8540b5d…`; `git show --stat --oneline --summary 1887aa4…` | Confirmed T01 implementation commit ancestry/content and the baseline completion-sync commit. No application test inferred from Git inspection. |
| Inline Python balanced-parenthesis/static router and OpenAPI-builder comparison, first pass | **FAILED (review tooling), exit 1.** The first OpenAPI regex counted only 98 literal builders and omitted the five table-driven KDS operations; assertion failed. No source/document was changed. This was not an application test failure. |
| Corrected inline Python static comparison, including the KDS table | **PASSED, exit 0:** 82 route call sites/unique paths; 103 method operations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7); 103 OpenAPI builders = 98 literal + 5 KDS; 82 OpenAPI paths; symmetric set delta 0; all four baseline-missing operations present; 103 `pub async fn` handlers. Static corroboration only; no emitted-document or runtime execution. |
| Inline Python Markdown/link/hygiene/secret validator over both complete packages | **PASSED, exit 0.** OD-04: 1 link, OD-12: 4 links; 0 missing and 0 placeholder links; 0 trailing-whitespace lines; balanced fences (0 markers each); exactly a final newline; 0 credential/URI/JWT/key/password-assignment pattern matches; each package has two `AWAITING OWNER` markers. |
| Inline Python self-check of this review | First pass **FAILED (review tooling), exit 1** on four metadata hard-break trailing spaces; metadata formatting only was corrected. Final rerun **PASSED, exit 0**: one verdict marker, final newline, no trailing whitespace, balanced fences, no missing links, and no secret-pattern matches. |
| Direct source/test inspection for exceptions and worker semantics | Confirmed the four P05 operational exclusions, health-ready response schema, fixed worker configuration ownership, expired-lease reclaim behavior, child `JoinSet` dispatch, and the two-send post-250 recovery test cited above. Inspection only; no test execution. |

`git show-ref --verify refs/remotes/origin/rust-m4-auth` returned `d0662355e06857148024a9354a96a49e23369019`; the branch is locally ahead 12. This remote-tracking ref is not live-remote evidence. The packages' statement that the live remote matched the baseline was **not independently verified**, because network/remote operations were prohibited; no contradictory live-remote conclusion is drawn.

## 6. NOT EXECUTED

- **Application builds and tests — NOT EXECUTED:** documentation-only assignment and explicit prohibition. This includes Cargo fmt/Clippy/check/workspace suites and a fresh P01–P08 run. Historical 8/0 and 168/0/135 evidence was inspected, not rerun.
- **The 135 ignored tests — NOT EXECUTED / IGNORED in the cited hermetic evidence:** they are not passing evidence. No ignored/live test was run by this review.
- **OpenAPI emission or live HTTP/WebSocket execution — NOT EXECUTED:** the review used static source comparison plus the existing independent execution report; it did not compile or run the router/document.
- **Database, Redis, staging, shared, production, payment, email, migration, and cleanup operations — NOT EXECUTED:** not applicable and expressly prohibited.
- **CI execution — NOT EXECUTED:** outside this documentation-only assignment.
- **Git staging, commits, pushes, worktree mutations, and live-remote queries — NOT EXECUTED:** prohibited/orchestrator-owned.
- **Owner/task/register/status updates — NOT EXECUTED:** expressly outside scope.

## 7. Files, Git, scope, and integration recommendation

- **File created by this review:** `docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md` only.
- **Other files modified:** none. In particular, the register, M6-OD-05/06/07 packages and their review corrections, task/status records, implementation source, and `app/schemas/com.example.core.database.PizzoraDatabase/4.json` were preserved untouched.
- **Commits/pushes/staging:** none.
- **Scope deviations:** none.
- **Integration recommendation:** hold both packages from owner-ready integration pending OD04-R-01…R-04 and OD12-R-01…R-02 corrections and independent re-review. The later serialized register-link additions remain permitted by the orchestrator's existing process and are not a rejection ground. M6-OD-04/M6-OD-12 remain `AWAITING OWNER`; M6-OPS-T02 and M1-T03 remain `PLANNED`. This review grants no implementation, closure, migration, environment, deployment, or production-readiness authorization.
