# Rust Backend Roadmap

This directory is the persistent handoff system for the **Rust backend only**. It records verified history, current scope, task state, blockers, and the single recommended next task. It does not replace the detailed milestone plans and reports; it links to them.

Start here, then read [PROJECT_STATUS.md](PROJECT_STATUS.md), [TASK_INDEX.md](TASK_INDEX.md), and [NEXT_TASK.md](NEXT_TASK.md). Open the selected task's individual document before doing any work.

## Scope and authority

- Execution scope is `rust/crates/pizzora-*`, Rust tests/fixtures, read-only inspection of existing migrations, and Rust-backend documentation.
- Ktor, Kotlin, Android, Gradle, client applications, cross-runtime implementation, another backend runtime, deployment, and production operations are outside this roadmap's execution scope.
- The accepted architecture is preserved: eight existing Rust crates, PostgreSQL/SQLx, custom HS256 JWT, Argon2id, existing sessions and refresh rotation/reuse detection, existing RBAC, PostgreSQL-authoritative one-time WebSocket tickets, and the Rust sealed email outbox.
- Accepted M4 work must not be reopened without concrete regression evidence or explicit owner approval.
- [docs/RUST_BACKEND_PORT_ROADMAP.html](../RUST_BACKEND_PORT_ROADMAP.html) is retained as a broad historical port-plan artifact. Where its old M4 tasks conflict with the accepted M4 retarget, [docs/RUST_PORT_M4_AUTH_PLAN.md](../RUST_PORT_M4_AUTH_PLAN.md) §0 wins. Non-Rust legacy backlog is not executable under this roadmap.

## Document map

| Document | Purpose |
|---|---|
| [PROJECT_STATUS.md](PROJECT_STATUS.md) | Current phase, Git snapshot, verification evidence, blockers, and update date |
| [TASK_INDEX.md](TASK_INDEX.md) | Central task registry, milestone progress, status counts, and verification-scenario inventory |
| [NEXT_TASK.md](NEXT_TASK.md) | Exactly one recommended executable task and its handoff |
| [COMPLETED.md](COMPLETED.md) | Verified historical task and milestone completion register |
| [BLOCKED.md](BLOCKED.md) | Open divergences, owner decisions, authorization gates, and independent work |
| [decisions/README.md](decisions/README.md) | Accepted architecture decisions and links to authoritative records |
| [milestones/](milestones/) | Milestone objectives, task states, evidence, and outstanding work |
| [tasks/](tasks/) | One authoritative document per registered task, including superseded legacy IDs |

## Which document wins a conflict

1. **Explicit current owner decisions and accepted contracts** govern authorization and architecture. A proposal is never an accepted decision.
2. **Current inspectable Git/source evidence and newly recorded command output** govern the actual implementation state. Historical reports do not prove a current run.
3. **[TASK_INDEX.md](TASK_INDEX.md)** is authoritative for task IDs and lifecycle status; the linked **individual task document** is authoritative for that task's scope and acceptance criteria.
4. **[NEXT_TASK.md](NEXT_TASK.md)** is authoritative only for the current recommendation. It cannot grant authorization or override dependencies.
5. **[PROJECT_STATUS.md](PROJECT_STATUS.md)** is a snapshot, and **[COMPLETED.md](COMPLETED.md)** is historical evidence. Neither may silently override the task registry.
6. Original plans/reports remain evidence for their own time. If records conflict, stop, preserve the evidence, mark uncertainty where needed, and reconcile the roadmap before execution. Newer prose alone is not proof.

## Status vocabulary

| Status | Meaning |
|---|---|
| `UNKNOWN` | Insufficient evidence to determine the task state |
| `PLANNED` | Identified but not ready to execute |
| `READY` | Prerequisites satisfied and the task can start |
| `IN_PROGRESS` | Actively being implemented |
| `BLOCKED` | Cannot proceed until a dependency or decision is resolved |
| `COMPLETED` | Implementation and acceptance criteria are verified; owner acceptance is recorded separately when relevant |
| `DEFERRED` | Intentionally postponed |
| `CANCELLED` | Explicitly removed from scope; superseded IDs remain for traceability |

A compile is not completion. A unit test is not live-database proof. Ignored tests are not passing tests. A plan or implementation report alone is not owner acceptance.

## Selecting work

1. Confirm the requested task is the one in [NEXT_TASK.md](NEXT_TASK.md), or obtain owner direction for a different task.
2. Select only tasks whose dependencies are satisfied and whose status is `READY`.
3. Exclude work requiring an unresolved owner decision, live database access, production access, deployment, or another unavailable authorization.
4. Prefer foundational work that unblocks multiple downstream tasks and hermetic verification when infrastructure is unavailable.
5. Do not select by task number alone. Record exactly one recommendation and the reason.

After acceptance or a blocker change, rerun selection and synchronize `NEXT_TASK.md`, `PROJECT_STATUS.md`, and `TASK_INDEX.md`.

## Updating records

- Keep IDs and filenames stable. Never silently delete or rename a task; use `CANCELLED` or `DEFERRED` with evidence and a reason.
- Keep the index, individual task document, milestone summary, and project snapshot synchronized.
- Record status transitions and reasons in the individual task document.
- Put newly discovered work in a separate task rather than expanding the active task silently.
- Record exact commands and actual results, including skipped, ignored, unavailable, and environment-dependent tests separately.
- Use relative Markdown links and check them after editing.
- Do not fabricate dates, commits, approvals, results, or completion. Use `UNKNOWN` or `NEEDS VERIFICATION` where evidence is absent.
- Preserve existing plans and reports; link them rather than copying their full contents.

## MANDATORY ROADMAP MAINTENANCE RULES FOR AGENTS

### Before starting any task

1. Read `docs/roadmap/README.md`.
2. Read `docs/roadmap/PROJECT_STATUS.md`.
3. Read `docs/roadmap/TASK_INDEX.md`.
4. Read `docs/roadmap/NEXT_TASK.md`.
5. Read the individual task document.
6. Inspect the current Git branch, HEAD, and working-tree status.
7. Inspect relevant Rust source code and existing tests.
8. Verify dependencies and blockers.
9. Confirm the requested task matches the roadmap.
10. Never assume a previous agent's report is current without checking evidence.

### During implementation

1. Work only within the authorized task scope.
2. Preserve unrelated user changes and untracked files.
3. Do not silently expand scope.
4. Do not change accepted architecture decisions without authorization.
5. Record newly discovered issues as separate tasks.
6. Do not mark dependent tasks complete merely because their prerequisites are finished.
7. Keep the individual task document's checklist accurate.

### After implementation

Before finishing, the agent must:

1. Run the applicable formatting, linting, and tests.
2. Record exact commands and actual results.
3. Record skipped, ignored, unavailable, and environment-dependent tests separately.
4. Record modified files.
5. Record relevant commit hashes only if they actually exist.
6. Update the individual task document.
7. Update `TASK_INDEX.md`.
8. Update `PROJECT_STATUS.md`.
9. Update `COMPLETED.md` if the task is genuinely complete.
10. Update `BLOCKED.md` if blockers changed.
11. Select and document the next eligible task in `NEXT_TASK.md`.
12. Update milestone progress.
13. Check that all roadmap links work.
14. Ensure status counts match the actual task registry.
15. Provide a concise handoff report.

### Mandatory handoff report

Every agent must finish with:

- Task ID and title.
- Final status.
- Summary of work.
- Files changed.
- Tests executed and exact results.
- Tests not executed and why.
- Acceptance criteria met and unmet.
- Decisions made, if authorized.
- Newly discovered issues.
- Roadmap documents updated.
- Next recommended task and why.
- Git branch and HEAD.
- Whether commits or pushes occurred.

The agent must update this repository roadmap itself. The user must not need to transfer a prior agent report into the next prompt.
