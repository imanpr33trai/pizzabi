# M6-OD-04 / M6-OD-12 — Second Independent Re-review

**Verdict: ACCEPT**

**Date:** 2026-12-18

**Branch:** `rust-m4-auth`

**HEAD:** `1887aa4c47bae1c31bd673167ceba26d8bf37115`

**Review type:** Documentation-only second independent re-review after the narrow M6-OD-04 correction. This is decision-preparation review, not owner approval, implementation authorization, automatic task closure, or a production-readiness determination.

Both packages are **decision-preparation ready**. All original findings, the OD04-R-02 residual, and OD04-R-05 are closed. No open or new finding was identified. The intentional detection-only hang limitation, at-least-once external-effect limitations, optional-loop readiness behavior, and lack of multi-instance fencing are explicitly recorded in the package rather than hidden review limitations.

## 1. Preservation and unchanged evidence

- The original [independent review](M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md) and first [independent re-review](M6_OPS_OD_04_12_INDEPENDENT_REREVIEW.md) were re-read completely and were not edited. Their observed SHA-256 digests are respectively `98d2e0d53f1e074b5ba5d95ad300c9af63e6833ac5741d30fda41e3d4dd2532e` and `ab3e06ce751f8d91789cbfe09a184acb7e5c15c9f17f0e690e05f707b2a3ffcc`.
- M6-OD-12 was re-read completely and its SHA-256 is exactly the required `83f8d734bd98b91ad8fc73238f3a1a80fb1532e0826dcfe2a86bfa86583b4017`.
- The complete current 255-line M6-OD-04 package was read directly. No author correction report was used as evidence.
- Before writing, `docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REREVIEW_2.md` did not exist. The interrupted attempt created no review file and performed no mutation.

## 2. Per-finding closure evidence

| Finding | Disposition | Current evidence |
|---|---|---|
| **OD04-R-01 — configuration and test ownership** | **CLOSED — non-regression confirmed** | D-04.7 and §5.1 name `pizzora-config/src/lib.rs`, `WorkerConfig.dispatch_concurrency`, default 4/clamp `1..=16`, inline parsing tests, `WorkerRuntime::from_components` consumer wiring, inline worker tests, and proposed `pizzora-workers/tests/worker_supervisor_integration.rs`. Only `pizzora-config` and `pizzora-workers` are named. Current config still owns all `WORKER_*` parsing and has no concurrency field; runtime still passes literal 4. Worker source has no direct `env::var`/`var_os` or existing `WORKER_DISPATCH_CONCURRENCY`; direct worker parsing is explicitly rejected. |
| **OD04-R-02 — lifecycle, backoff, storm circuit, and drain** | **CLOSED** | D-04.1 stops replacement on the third consecutive ordinary error after that iteration returns, forbids a fourth ordinary iteration, resets the counter on a healthy iteration, and requires old parent plus all dispatch children to be quiescent before replacement. D-04.4 gives the proposed-not-approved formula `delay_n=min(2^(n+1),300)` seconds: 2, 4, 8, 16, 32, 64, 128, 256, 300, then 300. Its per-loop rolling 60-second budget allows five restart starts; the sixth enters `FATAL` and is not attempted. Reset requires both the full window and a healthy cycle; failed replacement/time alone does not reset. `FATAL` has no automatic restart, required loops fail readiness, optional loops remain degraded-only, and operator recovery requires diagnosis plus explicit approved action after quiescence. D-04.6 maps deadline abort/join to `DRAINING → FATAL`, records `DRAIN_DEADLINE_EXCEEDED`, and exits the process with explicit failure. §3 and §7 require the corresponding schedule, cutoff, reset, storm, readiness, backoff-cancellation, child-quiescence, and deadline tests. |
| **OD04-R-03 — duplicate-loop versus at-least-once recovery** | **CLOSED — non-regression confirmed** | §4 still distinguishes one outer loop from at-least-once business recovery, stable payment/refund identities, inbox `(user_id,event_id)` uniqueness, stable email Message-ID, the actual two-send post-SMTP-250 test, and residual email/pub-sub/provider effects. Current `pg18_workers.rs:245-308` still records two sends with the same Message-ID. No exactly-once, multi-instance-safety, default-fencing, or migration claim was introduced. |
| **OD04-R-04 — T02/T04 ownership and threshold authority** | **CLOSED — non-regression confirmed** | §5.2 still requires exactly one active writer or orchestrator-serialized assignments for shared `metrics.rs` and `http.rs`, matching T04 §4. M6-OD-04 owns loop/readiness staleness; M6-OD-06 separately owns alert/SLO thresholds, escalation, and startup alert grace/hold-down. D-04.5A expressly says the M6-OD-04 readiness rule does not create, reuse, or imply M6-OD-06 grace. The current M6-OD-06 package independently places startup grace in its proposed alert policy. |
| **OD04-R-05 — STARTING and terminal readiness** | **CLOSED** | D-04.5A now maps required **and optional** `STARTING` to `NOT READY` before the first completed healthy cycle, rather than relying on the current `healthy=true` metric default confirmed at `metrics.rs:28-35`. First healthy completion enters `RUNNING`; first-cycle error follows required/optional `DEGRADED` behavior. Expected `STOPPED` is confined to shutdown/drain and is not-ready; every other terminal exit is unexpected and follows `DEGRADED → RESTARTING` after parent/child quiescence. Required tests cover both `STARTING` classes, first healthy/error outcomes, expected-versus-unexpected terminal behavior, and separation from M6-OD-06 startup alert grace. |
| **OD12-R-01 — operational OpenAPI exceptions** | **CLOSED — unchanged** | M6-OD-12 §3 retains the three success-only operational paths, health-ready 200/503 using `HealthReadinessResponse`, the four P05 exclusions, remaining checked error/code/schema coverage, and UD-10/UD-11 conflict envelopes. Current source/test anchors remain consistent. |
| **OD12-R-02 — four-operation delta and final parity** | **CLOSED — unchanged** | M6-OD-12 retains the 79-path/99-operation baseline, all four named additions, and final 82-path/103-operation parity 103/103. Independent static comparison reproduced 82 route call sites/unique paths, 103 method operations and OpenAPI builders, zero symmetric set delta, 103 handlers, and all four additions. |

## 3. Cross-contract consistency and readiness assessment

- **Ordinary recovery/backoff:** first/second ordinary errors allow polling and recovery; a healthy iteration resets the error counter; only the third consecutive error triggers replacement. Backoff is cancellation-aware, starts no business work before quiescence, permits no early replacement on fault clearing, and enters `DRAINING` without a later claim on shutdown.
- **Hang and shutdown distinctions:** normal-operation staleness remains detection-only, with required-loop not-ready and optional-loop operator-intervention limitations. Automatic watchdog cancellation remains separately gated. Deadline abort/join is confined to shutdown and does not silently authorize a normal-operation watchdog.
- **Single consumer and migration:** the accepted single-consumer topology remains intact. Multi-instance fencing, a second consumer/source of truth, and every schema migration remain excluded by default; any future fencing requires separate owner authorization and additive expand-and-contract migration with rollback evidence.
- **Owner/task state:** both packages remain `AWAITING OWNER` in their metadata/closing sections and the decision register. M6-OPS-T02 and M1-T03 remain `PLANNED` in their task records and the authoritative index. Proposed values are not approved or implemented facts.
- **Closure and production boundaries:** M6-OD-12 still requires explicit owner selection and orchestrator-owned status synchronization. There is no automatic M1-T03 closure, implementation grant, deployment/cutover authorization, or production-readiness claim. Worker Phase 2 and committed-COD changes remain excluded.
- **Links and dependencies:** pending serialized register links are intentional and are not findings. No dependency creates blanket authorization for T04, T03, staging, T08, or another task.

**M6-OD-04 decision-preparation readiness: READY.** The necessary lifecycle/restart/backoff/drain policy is concrete and internally consistent, with optional expansion separately gated.

**M6-OD-12 decision-preparation readiness: READY.** Its corrected evidence and owner-controlled closure options are unchanged and remain consistent with current source/contracts.

“Ready” here means ready for orchestrator/owner decision preparation only, not `READY` task status or owner acceptance.

## 4. Validation commands and observed results

Read-only commands ran from `/workspace/pizzabi`; no application build, application test, or OpenAPI emission was run.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git rev-parse HEAD`; `git status --short --branch`; `git worktree list` | Repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD exactly `1887aa4c47bae1c31bd673167ceba26d8bf37115`. Existing register modification, prior reviews, M6-OD-05/06/07 packages/reviews, decision packages, worktrees, and Android schema observed and preserved. |
| Complete reads of both prior reviews and current M6-OD-04; complete M6-OD-12 read; current task/index/status/next-task and cited worker/config/outbox/payment/OpenAPI/M6-OD-06 source inspection | Supplied the closure and non-regression evidence above directly from current files. Current anchors include the metric default `healthy=true`, current third-failure health behavior, literal dispatcher concurrency 4, and the two-send SMTP recovery test. |
| `sha256sum docs/roadmap/decisions/M6-OD-12_M1_T03_CLOSURE_OPTIONS.md docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REREVIEW.md` | **PASSED:** M6-OD-12 matched required digest `83f8d734…b4017`; prior-review digests recorded above and files left unchanged. |
| Inline Python arithmetic/text validator for the proposed schedule and required lifecycle markers | **PASSED, exit 0:** computed attempts 0–11 = `2,4,8,16,32,64,128,256,300,300,300,300`; third-error/no-fourth, rolling budget, sixth-not-attempted, healthy-window reset, no-restart-after-FATAL, drain-FATAL/error, STARTING-not-ready, expected-STOPPED-only-in-drain, no-worker-env, and AWAITING-OWNER markers all present. |
| Inline Python balanced-parenthesis/static router/OpenAPI comparison | **PASSED, exit 0:** 82 route call sites and unique paths; 103 operations (GET 38, POST 40, PATCH 14, PUT 4, DELETE 7); 103 OpenAPI builders/82 paths; zero set delta; 103 handlers; all four baseline additions present. Static corroboration only, not emitted-document execution. |
| Inline Python Markdown/link/newline/fence/trailing-whitespace/placeholder/secret validator over both packages | **PASSED, exit 0:** M6-OD-04 255 lines/1 link; M6-OD-12 112 lines/4 links; zero missing/placeholder links, trailing-whitespace lines, or secret-pattern matches; zero fence markers in each; exactly one final newline; two `AWAITING OWNER` markers in each. |
| Worker-source `std::env::var` / `env::var` / `var_os` / `WORKER_DISPATCH_CONCURRENCY` search | **PASSED:** no matches in `pizzora-workers/src`. |
| `git diff --check` | **PASSED, exit 0**, no output. This does not execute or validate application behavior and does not include untracked-file content; the explicit document validator above covered both untracked packages. |

The packages' live-remote-match statements were **not independently verified** because remote operations were prohibited. No network query was made and no conclusion is inferred from the local remote-tracking display.

## 5. NOT EXECUTED

- **Application builds/tests and OpenAPI emission — NOT EXECUTED:** documentation-only assignment and explicit prohibition. Historical P01–P08 and hermetic figures were inspected only, not rerun.
- **Ignored/live tests — NOT EXECUTED:** no live environment or exclusive slot was authorized; the cited 135 ignored tests remain not executed and are not passing evidence.
- **Database, Redis, staging, shared, production, payment, email, migration, and cleanup operations — NOT EXECUTED:** prohibited and not applicable.
- **CI — NOT EXECUTED:** outside this assignment.
- **Git staging, commits, pushes, worktree mutations, and live-remote operations — NOT EXECUTED:** prohibited/orchestrator-owned.
- **Owner/register/task/status edits — NOT EXECUTED:** outside scope.

## 6. Files, scope, and integration recommendation

- **File created by this second re-review:** `docs/reviews/M6_OPS_OD_04_12_INDEPENDENT_REREVIEW_2.md` only.
- **Files modified:** none. Both prior reviews, M6-OD-12, M6-OD-04, the register, M6-OD-05/06/07 work/reviews, task/status records, implementation source, and `app/schemas/com.example.core.database.PizzoraDatabase/4.json` were preserved.
- **Commits/pushes/staging:** none.
- **Scope deviations:** none.
- **Integration recommendation:** both packages may proceed through the orchestrator's serialized decision-preparation/integration path, including the intentionally pending register-link updates. M6-OD-04 and M6-OD-12 remain `AWAITING OWNER`; M6-OPS-T02 and M1-T03 remain `PLANNED`. Any owner selection, subsequent task-status transition, implementation assignment, migration, environment execution, or production-readiness determination remains a separate explicit gate. This review is not owner approval and does not close M1-T03 automatically.
