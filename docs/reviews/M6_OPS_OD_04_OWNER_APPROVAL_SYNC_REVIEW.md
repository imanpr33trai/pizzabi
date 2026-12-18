# M6-OD-04 Owner-Approval Recording and Roadmap Sync — Independent Review

**Verdict: REJECT**

**Date:** 2026-12-18

**Branch:** `rust-m4-auth`

**HEAD:** `d25de10d9e8ae976a5dac89ec48dee0e46210386`

**Review type:** Documentation-only review of the explicit owner-approval recording and seven-file roadmap synchronization. This is not a new owner decision, implementation authorization, or production-readiness determination.

The owner-selection and design-policy recording is substantively correct, but two documentation synchronization defects require correction and independent re-review. The rejection does not reopen the owner's bounded-supervisor selection or any accepted package content.

## 1. Owner disposition and approved design policy — verified

The current register and M6-OD-04 package record exactly **“Approve bounded supervisor (Recommended)”** on 2026-12-18. They consistently describe this as architecture/design approval only and require a separate scoped implementation assignment. The baseline M6-OD-04 package at `d25de10` hashes to the independently accepted `23e23d2c34920f2ea45e25bc7d4a6288145376a8584801766e6d1eeae06110e1`; the current changes are the owner-approval recording, not silent package drift.

The recorded policy matches the accepted recommendation:

- Bounded lifecycle and explicit `STARTING`/terminal readiness.
- Third consecutive ordinary error terminates for replacement without a fourth ordinary iteration, with the old parent and all dispatch children quiescent before replacement.
- Proposed schedule `2,4,8,16,32,64,128,256,300,300…` seconds with a 300-second cap.
- Per-loop five-start/rolling-60-second storm circuit; the sixth start enters `FATAL` and is not attempted. Reset requires the full window plus a healthy cycle; failed replacement/time alone does not reset. `FATAL` has no automatic restart and requires explicit operator recovery.
- Detection-only normal-operation hang handling, including required-loop not-ready and optional-loop operator-intervention limitations; no automatic watchdog is approved.
- Sequencer and dispatcher required; expiry sweep and reconciler optional for readiness.
- Graceful drain with no later lane claim, deadline abort-and-join, `DRAINING → FATAL`, `DRAIN_DEADLINE_EXCEEDED`, and explicit process failure.
- `WORKER_DISPATCH_CONCURRENCY` default 4 and clamp `1..=16` owned by `pizzora-config`, with no direct worker environment parsing.
- Duplicate-loop avoidance with stable idempotency identities and explicit at-least-once external-effect limitations, not exactly-once execution.
- Single-consumer topology preserved.

The request-time options, independent-review history, and unselected alternatives remain present as history. No unselected alternative is represented as approved.

## 2. Authorization and task/dependency boundaries — verified

- T02 remains `PLANNED` in the task document, task index, milestone, project status, and next-task recommendation. The design gate is satisfied, but implementation requires a separate scoped assignment, focused and regression verification, and independent review.
- Future ownership names `pizzora-config/src/lib.rs`, bounded worker source/test areas, runtime consumer wiring, inline tests, and the proposed supervisor integration test. Shared worker `metrics.rs` and `http.rs` require exclusive serialized T02/T04 ownership. Other crates are excluded unless separately authorized.
- No fencing, multi-instance orchestration, schema migration, Worker Expiry Phase 2, committed-COD change, environment access, deployment, production execution, or production-readiness authority is granted.
- M6-OD-05/06/07/12 remain `AWAITING OWNER`; M1-T03 remains `PLANNED`. Other prior owner decisions retain their statuses. There is no automatic M1-T03 closure.
- Registry arithmetic is unchanged and mechanically reproduced: **72 total, 55 completed, 0 ready, 5 planned, 4 blocked, 8 cancelled, 64 active**. M6-OPS remains **2/8 completed**, with planned identities M1-T03 plus T02–T05 and blocked identities M1-T07/T08 plus M6-OPS-T07/T08.
- The actual tracked diff contains exactly the seven assigned files and no source/test/CI/task-status file beyond those assigned roadmap records. Before this review was created, the only untracked path was the preserved Android schema.

## 3. Findings requiring correction

### SYNC-01 — P2: `TASK_INDEX` retains the prior synchronization timestamp

**Location:** `docs/roadmap/TASK_INDEX.md:3`.

**Observed:** `Last synchronized: 2026-12-17 (M6-OPS-T01 completion sync; implementation integrated at 8540b5d)`. The actual current diff records M6-OD-04's approval on 2026-12-18 across seven files, while `PROJECT_STATUS.md:3` correctly uses 2026-12-18.

**Expected:** The central index's current synchronization metadata must identify the actual M6-OD-04 owner-approval sync and distinguish it from the earlier T01 completion sync.

**Reproduction/evidence:** Read the current `TASK_INDEX` header alongside `git log -3 --oneline --decorate` and the full seven-file diff. HEAD is `d25de10`, and the working-tree changes are the 2026-12-18 owner-approval sync, not the 2026-12-17 T01 sync.

**Required correction:** Update `Last synchronized` to the 2026-12-18 M6-OD-04 bounded-supervisor owner-approval/decision-status sync, explicitly noting no implementation. Keep the actual status counts unchanged. Align the index's next-work phrase with the other documents' task-specific scoped-assignment/remaining-owner-decision wording if necessary to avoid implying that M6-OD-04 itself is still undecided.

### SYNC-02 — P2: Three current-status passages falsely say no M6-OPS implementation has started

**Locations:**

- `docs/roadmap/TASK_INDEX.md:192` — current M6-OPS section says **No M6-OPS implementation has started**, while `:196` records T01 implementation completed and integrated at `8540b5d`.
- `docs/roadmap/PROJECT_STATUS.md:22` — current-phase active-milestone bullet says **no M6-OPS implementation has started**, while `:23` records T01's completed implementation.
- `docs/roadmap/milestones/M6-OPS.md:3` — current status banner says **No implementation has started**, while the task table at `:38` records T01 completed for its full authorized implementation scope.

**Observed versus expected:** These unqualified current statements contradict the same documents' completed T01 implementation. The owner-approval sync should preserve history without presenting pre-implementation statements as current fact. Expected wording is that T01 implementation is complete and **T02 implementation has not started** (or equivalently precise wording limited to remaining work).

**Reproduction/evidence:** Compare each cited line with the adjacent T01 `COMPLETED` row and the actual commit `8540b5ddca7054eb3968d2197871821687489a38` (`feat(api): complete global OpenAPI contract`). The separately labeled historical sections in `milestones/M6-OPS.md:47` and `:70-74` are not findings: those sections explicitly identify the earlier T01 implementation-ready snapshot.

**Required correction:** Rewrite the three unqualified current statements to distinguish completed T01 implementation from T02's not-started implementation. Preserve the explicitly labeled historical T01 implementation-ready sections and all accepted evidence; do not convert this editorial correction into an implementation or status transition.

## 4. Validation commands and observed results

Read-only commands ran from `/workspace/pizzabi`; no application build/test or environment/remote operation was performed.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git rev-parse HEAD`; `git status --short --branch`; `git worktree list`; `git log -3 --oneline --decorate` | Repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD exactly `d25de10d9e8ae976a5dac89ec48dee0e46210386`; seven expected modified files and only the Android schema untracked; existing worktrees preserved. |
| `git diff --name-only`; `git diff --numstat`; complete `git diff -- <seven assigned paths>` | Full seven-file diff inspected. No eighth tracked path and no source/test/CI change. Insert/delete counts by file: NEXT_TASK 6/5, register 9/5, PROJECT_STATUS 5/5, TASK_INDEX 4/4, M6-OD-04 package 6/4, milestone 4/4, T02 9/8. |
| `git show d25de10…:docs/roadmap/decisions/M6-OD-04_WORKER_RELIABILITY.md` (output piped to `sha256sum`); `sha256sum` on M6-OD-12 and the three OD04/12 prior reviews | Baseline M6-OD-04 accepted package hash matched `23e23d2c…10e1`. M6-OD-12 remains `83f8d734…b4017`; prior review hashes remain `98d2e0d5…`, `ab3e06ce…`, and `4fad86ef…`, preserving review history. |
| Inline Python task-row extraction and arithmetic | First invocation **FAILED (review tooling syntax error)** from a missing parenthesis. Corrected rerun **PASSED:** 72 total/55 completed/0 ready/5 planned/4 blocked/8 cancelled/64 active; exact planned/blocked identities; 72 unique task IDs. |
| Inline Python relative-link/Markdown/newline/fence/trailing-whitespace/CRLF/placeholder/secret validator over all seven current files | **PASSED:** 414 relative links, 0 missing, 0 placeholders, 0 trailing-whitespace lines, 0 unclosed fences, 0 CRLF, 0 secret-pattern matches; every file ends with exactly one LF. External URLs were not fetched. |
| `git diff --check`; `git ls-files --others --exclude-standard` | `git diff --check` **PASSED, exit 0**. Before authoring, the only untracked path was `app/schemas/com.example.core.database.PizzoraDatabase/4.json`; after authoring, the only additional path is this assigned review. |
| Targeted current/historical text inspection | Confirmed SYNC-01 and the three SYNC-02 passages. Also confirmed that the milestone's later T01 implementation-ready sections are explicitly historical and are not misclassified as current state. |

The assignment states that the live remote matched before this sync. No remote query was made; that remote claim was not independently reverified.

## 5. NOT EXECUTED

- **Application builds, formatting, Clippy, compilation, unit/integration/API tests, ignored/live tests, and OpenAPI emission — NOT EXECUTED:** documentation-only review with no implementation or test authorization.
- **Database, Redis, staging, shared/production environment, payment, email, migration, deployment, rollback, cleanup, and CI execution — NOT EXECUTED:** prohibited and not applicable.
- **Git staging, commits, pushes, worktree changes, and live-remote queries — NOT EXECUTED:** expressly prohibited/orchestrator-owned.
- **Owner/task/status edits and any new owner-disposition inference — NOT EXECUTED:** outside reviewer authority. This review records findings only and is not an owner decision.

## 6. File, deviations, and integration recommendation

- **File created by this review:** `docs/reviews/M6_OPS_OD_04_OWNER_APPROVAL_SYNC_REVIEW.md` only.
- **Files modified by this review:** none. All seven synchronization files, prior packages/reviews, source/test/CI records, and the Android schema were preserved.
- **Scope deviations:** none.
- **Integration recommendation:** hold the seven-file owner-approval synchronization pending correction of SYNC-01 and SYNC-02 and independent re-review. The owner-selection/design recording itself is accurate and need not be reopened. After the metadata/current-history corrections, the orchestrator may proceed with exact-path integration of the synchronized documents and this review. No implementation, staging, production, task-`READY`, automatic M1-T03 closure, push, or remote action is authorized by this review.
