# M6-OD-04 / M6-OD-12 — Independent Re-review After Correction

**Verdict: REJECT**

**Date:** 2026-12-17

**Branch:** `rust-m4-auth`

**HEAD:** `1887aa4c47bae1c31bd673167ceba26d8bf37115`

**Review type:** Documentation-only independent re-review of decision preparation, not owner approval and not a production-readiness assessment.

The original [independent review](M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md) remains unchanged. Five of its six findings are fully closed. OD04-R-02 is only partially resolved, and one new readiness-mapping gap was identified. M6-OD-12 has no remaining finding from this review; the open findings are confined to M6-OD-04.

## 1. Per-finding closure evidence

| Original finding | Current disposition | Evidence from the complete corrected packages and current source/contracts |
|---|---|---|
| **OD04-R-01 — configuration and test ownership** | **CLOSED** | M6-OD-04 D-04.7 and §5.1 now name `pizzora-config/src/lib.rs`, `WorkerConfig.dispatch_concurrency`, parsing default 4/clamp `1..=16`, inline parsing tests, `WorkerRuntime::from_components` consumer wiring, inline worker tests, and proposed `pizzora-workers/tests/worker_supervisor_integration.rs`. Only `pizzora-config` and `pizzora-workers` are named; direct worker environment parsing is expressly rejected. Current source confirms `pizzora-config/src/lib.rs:192-202,473-483` owns the existing settings and `runtime.rs:84-94` still supplies literal 4. A worker-source search found no direct `env::var`/`var_os` use or existing `WORKER_DISPATCH_CONCURRENCY`. |
| **OD04-R-02 — determinate lifecycle, hang, recovery, and drain** | **PARTIALLY RESOLVED — remains OPEN** | Ordinary errors now continue polling with `DEGRADED -> RUNNING` on recovery; panic/unexpected exit require parent plus all dispatch children to be quiescent before replacement; backoff waits are cancellation-aware; staleness is explicitly detection-only with operator-intervention limitations; shutdown cancellation between lanes and deadline abort/join have explicit behavior. However, the mandatory capped exponential schedule and restart-storm circuit are no longer specified, `FATAL` has no entry transition, and the drain-deadline terminal lifecycle state is unnamed. See OD04-R-02 detail below. |
| **OD04-R-03 — duplicate-loop versus business recovery** | **CLOSED** | §4 now distinguishes outer-loop scheduling from at-least-once business recovery and residual provider effects. It records stable payment receipt/refund material, `(user_id,event_id)` inbox uniqueness/`ON CONFLICT`, stable outbox-event/domain-derived email Message-ID, the actual two-send post-SMTP-250 test, and residual email/pub-sub/provider duplicates. Current `outbox.rs:90-179`, `outbox_dispatch.rs:48-177`, `notifications.rs:314-347`, and `pg18_workers.rs:245-308` corroborate those statements. §4.4 requires recovery evidence and parent/child quiescence without default fencing or migration. |
| **OD04-R-04 — T02/T04 ownership and threshold authority** | **CLOSED** | §5.2 assigns M6-OD-04 the loop/readiness staleness policy and M6-OD-06 separate alert/SLO thresholds/escalation. It requires exactly one active writer or orchestrator-serialized assignments for shared `metrics.rs` and `http.rs`; non-overlapping T02/T04 work may remain parallel. T04 §4 confirms those same shared files. |
| **OD12-R-01 — operational error-envelope exceptions** | **CLOSED** | M6-OD-12 §3 now names success-only `/api/v1/health/live`, `/api/v1/openapi.json`, and `/metrics`, plus `/api/v1/health/ready` 200/503 using `HealthReadinessResponse`. It accurately states P05 excludes those four paths and that remaining checked 4xx/5xx responses have codes/resolvable schemas, including UD-10/UD-11 conflicts. Current `openapi.rs:2873-2931`, P05 at `m6_ops_t01_openapi_contract.rs:537-577`, and the `QuoteStaleConflict`/`CartVersionConflict` schema uses agree. |
| **OD12-R-02 — four-operation baseline delta** | **CLOSED** | §3 now records the 79-path/99-operation baseline, names R16 PATCH+DELETE `/api/v1/me/addresses/{id}`, R35 POST `/api/v1/orders/{id}/reorder`, and R18 PATCH `/api/v1/owner/staff/{userId}`, and retains final 82-path/103-operation parity 103/103. Independent static source comparison reproduced those final counts, zero set delta, all four additions, and 103 handlers. |

## 2. Open finding — OD04-R-02 residual

**Severity:** P1 — acceptance-blocking incomplete reliability policy.

**Location:** Corrected M6-OD-04 §2 necessary requirements, §3 D-04.1/D-04.4/D-04.6, and §7.1–7.3.

**Observed versus expected:** §2 still requires “capped exponential backoff plus restart-storm protection,” and §7.1 requires the owner to record a capped backoff/restart policy. Yet no proposed exponential sequence/cap, persistent-failure/restart threshold, restart budget/window, or circuit-breaker policy is defined. `FATAL` appears in the state list and readiness mapping but no transition enters it. D-04.6 correctly requires deadline abort/join and an explicit failure outcome, but does not name the resulting lifecycle transition (`DRAINING -> FATAL`, a failed terminal `STOPPED`, or another explicit outcome).

The package therefore does not yet provide the determinate mandatory backoff/restart-storm and drain-deadline contract that its own requirements say the owner must approve. This is a correction-introduced omission from the prior proposed 300-second cap and restart-storm circuit, not a request to treat any former value as approved.

**Reproduction/evidence:** A complete read found “capped exponential” and “restart-storm” only as requirement labels. Searches for `300`, `60 seconds`, `5 restarts`, and `circuit` supply no schedule/budget/circuit definition; `FATAL` occurs only in the state list and readiness classification. No application execution is needed to establish the missing contract text.

**Required correction:** Add an explicit proposed-not-approved bounded exponential schedule and cap, the ordinary/persistent-failure threshold that stops a loop for replacement, and a per-loop restart-storm circuit with budget/window/reset semantics. Define the transition into `FATAL`, subsequent no-restart/readiness behavior, and tests for cap, storm cutoff, and recovery. Name the terminal state after deadline abort/join while retaining `DRAIN_DEADLINE_EXCEEDED` and explicit process failure. Values may be the former 300-second/5-in-60-second proposals or owner-selectable alternatives, but they must be concrete enough for the owner to approve and must remain proposals.

## 3. New finding — OD04-R-05

**Severity:** P2 — required correction for complete readiness semantics.

**Location:** M6-OD-04 D-04.1, D-04.5, and §7.2; current `pizzora-workers/src/metrics.rs:28-35`.

**Observed versus expected:** `STARTING` transitions to `RUNNING` after initialization/first healthy cycle, but the readiness rule lists only `DEGRADED`, `RESTARTING`, `FATAL`, stale, unexpected stopped, and shutdown. It does not define readiness during `STARTING`. Current loop health defaults to `true`, so leaving this unmapped can preserve ready-before-first-cycle behavior without an explicit owner choice. Expected terminal completion also enters `STOPPED`, but readiness for an expected `STOPPED` outside an explicitly draining process is not defined.

**Required correction:** Map `STARTING` readiness explicitly for required and optional loops and add the corresponding acceptance test. Either constrain expected terminal completion to shutdown/drain or define readiness for unexpected-versus-expected `STOPPED` in all process states. Keep any M6-OD-06 startup **alert grace/hold-down** policy separate from this M6-OD-04 readiness mapping.

## 4. Other contract and boundary checks

- Both packages remain **AWAITING OWNER** in their metadata and closing sections and in the decision register. All lifecycle states, thresholds, and policies are framed as proposals, not approved or implemented facts.
- M6-OPS-T02 and M1-T03 remain `PLANNED` in their task documents and the authoritative task index. M6-OD-12 retains explicit owner selection, orchestrator-only status synchronization, no automatic closure, and no production-readiness/deployment claim.
- M6-OD-04 preserves the single-consumer topology and excludes default fencing, multi-instance orchestration, schema migration, a second consumer/source of truth, direct worker environment parsing, Worker Expiry Phase 2, committed-COD changes, and production/shared access. Future fencing still requires a new owner decision and additive expand-and-contract migration with rollback evidence.
- M6-OD-12 still distinguishes the 82-path/103-operation surface, P01–P08 historical evidence at 8/0, hermetic 168/0/135 with ignored tests not executed/not passing, independent ACCEPT, W-C WebSocket artifacts, and no new implementation scope. No additional M6-OD-12 contradiction was found.
- Pending serialized register links to these package files remain intentional and are not findings.

## 5. Validation commands and observed results

Read-only commands ran from `/workspace/pizzabi`; no application code or tests were executed.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git rev-parse HEAD`; `git status --short --branch`; `git worktree list` | Repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD exactly `1887aa4c47bae1c31bd673167ceba26d8bf37115`. Existing register modification, original review, M6-OD-05/06/07 packages/reviews, decision packages, other worktrees, and Android schema observed and preserved. |
| Complete reads of the original review, both corrected packages, M6-OPS-T02/T04, M1-T03, roadmap status/index/next-task records, and cited current worker/config/outbox/payment/OpenAPI source | Produced the closure dispositions above directly from current text/source, not the author's correction report. |
| Worker-source `std::env::var` / `env::var` / `var_os` / `WORKER_DISPATCH_CONCURRENCY` search | **PASSED:** no matches in `pizzora-workers/src`; the proposed setting exists only as package prose. Current config/runtime source confirms the required future edit locations. |
| Inline Python balanced-parenthesis/static router and OpenAPI-builder comparison | **PASSED, exit 0:** 82 route call sites and unique paths; 103 operations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7); 103 OpenAPI builders and 82 paths; router/OpenAPI symmetric set delta 0; 103 handlers; all four baseline additions present. Static corroboration only, not OpenAPI emission or a runtime test. |
| Inline Python Markdown/link/newline/fence/trailing-whitespace/placeholder/secret validator over both corrected packages | **PASSED, exit 0.** M6-OD-04: 211 lines/1 link; M6-OD-12: 112 lines/4 links; zero missing or placeholder links, trailing-whitespace lines, or secret-pattern matches; zero fence markers in each; exactly one final newline; two `AWAITING OWNER` markers in each. |
| Lifecycle text searches for `FATAL`, `STARTING`, `DRAIN_DEADLINE_EXCEEDED`, `300`, `60 seconds`, `5 restarts`, and `circuit` | Confirmed the open evidence: named states/deadline outcome exist, but no concrete storm budget/cap or `FATAL` transition and no explicit `STARTING` readiness mapping. |
| `sha256sum docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md` | Recorded original-review digest `98d2e0d53f1e074b5ba5d95ad300c9af63e6833ac5741d30fda41e3d4dd2532e`; the original file was not edited. |

The package statements that a live remote ref matched the baseline were **not independently verified** because remote operations were prohibited. No network query was made and no remote conclusion is inferred from the local remote-tracking display.

## 6. NOT EXECUTED

- **Application builds/tests and OpenAPI emission — NOT EXECUTED:** documentation-only re-review and explicit prohibition. Historical P01–P08 and hermetic figures were inspected only, not rerun.
- **Ignored/live tests — NOT EXECUTED:** no live environment or exclusive slot was authorized; the cited 135 ignored tests remain not executed and not passing evidence.
- **Database, Redis, staging, shared, production, payment, email, migration, and cleanup operations — NOT EXECUTED:** prohibited and not applicable.
- **CI — NOT EXECUTED:** outside this assignment.
- **Git staging, commits, pushes, worktree mutations, and live-remote operations — NOT EXECUTED:** prohibited/orchestrator-owned.
- **Owner/register/task/status edits — NOT EXECUTED:** outside scope.

## 7. Files, scope, and integration recommendation

- **File created by this re-review:** `docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REREVIEW.md` only.
- **Files modified:** none. The original review, corrected packages, register, M6-OD-05/06/07 work/reviews, implementation source, task/status records, and `app/schemas/com.example.core.database.PizzoraDatabase/4.json` were preserved.
- **Commits/pushes/staging:** none.
- **Scope deviations:** none.
- **Integration recommendation:** M6-OD-12's two corrections are closed and it may proceed through the orchestrator's normal serialized owner-preparation/integration path without automatic M1-T03 closure. Hold M6-OD-04 pending the OD04-R-02 residual and OD04-R-05 corrections followed by independent re-review. Do not treat this combined verdict as approval of either decision, as implementation authorization, or as a production-readiness determination.
