# Claude Code Supplement

Read and follow the repository root AGENTS.md before performing any work. AGENTS.md defines the universal project rules and mandatory constraints. This file provides additional Claude Code-specific instructions.

This supplement covers startup, tool use, focused investigation, recovery, and reporting. It does not repeat or relax the role, authorization, review, security, testing, Git, or scope rules in `AGENTS.md`. If this file appears to permit something that `AGENTS.md` or the current owner assignment restricts, stop and report the conflict.

## 1. Startup Procedure

At the beginning of a session, after compaction or restart, and before resuming an interrupted assignment:

1. Read `AGENTS.md` completely, then this file. Read any applicable nested instructions without treating historical role configuration as current task state.
2. Restate the current owner assignment internally: authorized outcome, exact write files, allowed read-only inspection, prohibited operations, verification requirements, and reporting channel. Do not substitute a remembered or inferred scope.
3. Follow `docs/roadmap/README.md`: inspect the current project status, task index, next-task recommendation, selected individual task document, and applicable owner/architecture decisions when the assignment concerns roadmap work.
4. Inspect actual repository root, branch, HEAD, working-tree status, and worktrees. Before integration or publication, also inspect remotes and divergence. Treat all pre-existing tracked and untracked work as owned by someone else until evidence establishes otherwise.
5. When Herdr is available, reuse its existing panes and agents. After compaction or restart, rediscover live pane identities and responsibilities through the orchestrator rather than relying on remembered mappings or replacing topology.
6. Confirm exclusive file ownership and active constraints with the orchestrator when the assignment does not already make them unambiguous. Do not infer ownership from having read or most recently edited a file.
7. Establish the applicable gates from `AGENTS.md` §E. Documentation-only work still requires source/config inspection, complete document re-reads, path/command checks, Markdown/diff validation, and independent review; it does not require application builds, application tests, or database access.

If direct reporting is configured, send an inspection or milestone report before substantial editing and whenever a blocker or scope conflict appears.

## 2. Practical Tool Use

Use only tools actually exposed in the current session and follow their schemas. Tool names and capitalization can differ between Claude Code and the hosting harness; use the exposed equivalent rather than inventing a capability or call.

| Purpose | Practical rule |
|---|---|
| File reading | Prefer `read`/`Read` with explicit paths and bounded ranges for large files. Re-read the complete final version of every document you author. Never use a file read as authorization to edit it. |
| Path discovery | Prefer `glob`/`Glob` and directory reads. Include hidden paths only when relevant, and do not broaden discovery into excluded Android/client or unrelated work. |
| Content search | Prefer `grep`/`Grep` with a narrow path and file filter. Use literal search for exact strings and regex deliberately. Search results are leads; read the surrounding source before drawing conclusions. |
| Targeted edits | Prefer `edit`/`Edit` with unique, exact context. Re-read the changed region afterward. If a match fails, inspect the file instead of repeatedly applying approximate replacements. |
| New or complete files | Use `write`/`Write` only for an authorized new file or an intentional complete replacement of a file you own. Investigate existing content and concurrent ownership before overwriting. |
| Shell | Use `shell`/`Bash` for commands that have no suitable dedicated tool or that genuinely require process execution. Set the working directory explicitly, preserve exit statuses, avoid noisy command chaining, and never use shell as a bypass around a denied file, permission, Git, database, or network operation. |
| Git | Run read-only Git inspection through the authorized shell first. Stage only explicit assigned paths and inspect diffs before any authorized commit. All mutations and remote operations remain subject to `AGENTS.md` §G and orchestrator ownership. |
| Tests and checks | Use the exact applicable commands in `AGENTS.md` §H from `rust/`; use document-only checks for a document-only task. Observe actual exit status and output. Do not invent scripts, wrappers, test totals, or a successful result. |
| Exploration | Use available read-only exploration tools for bounded questions. Do not recursively explore the entire repository when a task document and targeted search can answer the question. |
| Subagents | Do not replace existing Herdr agents with `subagent`, `Task`, or an exposed delegation mechanism by default. Allow that alternative only through an explicit owner-approved exception, or when Herdr is genuinely unavailable and the owner approves the fallback. Give a bounded read-only or exclusively owned write scope and require direct evidence and independent review. A subagent inherits no unspoken authorization. |
| Permission-sensitive actions | Use `question`, Claude Code's user-prompt mechanism, or the orchestrator channel to resolve missing authorization. A denial, unavailable tool, or ambiguous approval is a stop condition, not an invitation to try another route. |

Do not assume browser, database, terminal-pane, remote-host, background-process, scheduling, package-installation, or monitoring capabilities merely because they exist in another environment. Do not answer an unfamiliar permission dialog or expose credentials to make a tool work.

## 3. Focused Context and Evidence

Keep context proportional to the assignment:

- Start with authoritative roadmap/decision documents and the selected task; then inspect only relevant manifests, source, tests, harnesses, CI, and history.
- Maintain an internal list of authorized write paths, inspected evidence, observed commands/results, unresolved questions, and current branch/HEAD. Do not create an extra tracking file unless it is assigned.
- Distinguish verified current facts, historical evidence, hypotheses, and recommendations. Cite exact paths and symbols where useful, but do not freeze temporary line numbers or status into permanent governance documents.
- Read enough of a harness to know whether it opens live connections, mutates process environment, creates resources, or performs cleanup. A test name containing `offline`, `contract`, or `integration` is not sufficient evidence of its behavior.
- Avoid broad reads of excluded code and avoid duplicating another agent's investigation. If additional inspection would exceed scope, report the question instead.
- After editing, inspect the exact diff and re-read complete authored files. Look for contradictions, accidental duplication, unsupported claims, secrets, stale temporary facts, and references to nonexistent paths.

## 4. Delegation and Independent Verification

Delegation does not transfer the orchestrator's responsibilities or remove independent review. The orchestrator is the sole user-communication point and, by default, coordinates rather than personally performing assigned implementation. Implementors own scoped work; independent reviewers verify it independently.

- Delegate only independent, necessary work. Assign at most one active writer to each file and serialize shared files, Git state, integration, builds that contend for outputs, and live resources.
- Give each subagent the minimum context and exact boundaries it needs, including prohibited operations and direct reporting requirements. Do not ask it to discover its own authorization.
- Reviewers must remain independent of the implementation and return ACCEPT, ACCEPT WITH LIMITATIONS, or REJECT with actionable evidence as defined in `AGENTS.md` §C.3.
- Verify subagent claims against current source, diff, command output, and Git state after its report. Do not watch or poll its pane to determine progress.
- Do not use a subagent to evade a tool restriction, owner gate, file ownership rule, or prohibited operation.

## 5. Direct Reporting

Follow `AGENTS.md` §D and use only the orchestrator-configured direct channel and live target supplied for the current assignment.

- Send a progress report after inspection and before substantial editing when requested, after each meaningful milestone, immediately on a blocker or scope conflict, and at completion.
- Reports must stand on evidence, not terminal activity. Never claim that silence means idle, a visible command means success, or a submitted message means acceptance.
- Do not continuously read, capture, follow, or poll another agent's terminal. Do not install a watcher, cron job, polling loop, or background monitor unless the owner explicitly requests that infrastructure.
- If the reporting tool fails, record the sanitized error and request an approved fallback through an available authorized path. Do not silently begin pane-watching and do not blindly resend a report whose delivery state is uncertain.
- After the final report, remain within the assignment's stated handoff behavior. Independent source/diff/test/Git verification by the orchestrator is expected and is not monitoring.

## 6. Recovery After Interruption or Context Loss

Recovery is state reconciliation, not automatic replay. After compaction or restart, rediscover live Herdr pane identities and responsibilities through the orchestrator and confirm that no existing assignment is duplicated before resuming.

1. Re-read `AGENTS.md`, this file, the explicit assignment, and the selected task/decision records. Identify the last confirmed milestone from your own reports and durable evidence, not from assumptions about prior terminal activity.
2. Inspect current branch, HEAD, status, worktrees, and the exact owned-file diffs. Concurrent work may have advanced the baseline; never restore an older remembered version over it.
3. Re-read each owned file completely enough to detect partial writes or interrupted replacements. Validate document structure or source syntax as appropriate before making another edit.
4. Reconcile each potentially mutating operation individually: file write, stage, commit, push, test, database action, cleanup, report, or delegated task. Determine whether it was NOT EXECUTED, completed, failed, or uncertain from current evidence.
5. Resume from the smallest incomplete safe step. Do not repeat an operation whose outcome is uncertain if repetition could duplicate writes, commits, pushes, external effects, database resources, cleanup, or reports. Ask the orchestrator for a bounded recovery decision.
6. Record recovered facts and remaining uncertainty in the next direct report. Do not backfill commands, tests, approvals, or results that were not observed.

## 7. Provider, Tool, and Execution Failures

Use the following recovery rules without duplicate operations:

| Condition | Required response |
|---|---|
| HTTP 429 / rate limit | Stop retry bursts, preserve the current state, and report the sanitized status and affected operation. Do not switch providers/models, create parallel retries, or bypass the limit without explicit authorization. Resume only under the approved retry/recovery policy after checking whether the original request had any effect. |
| HTTP 400 / invalid request | Capture a sanitized error and inspect the request against the actual tool/API schema. Correct only the invalid call, and only after establishing that no mutation occurred or that a repeated call is idempotent. Do not broaden scope or suppress the error to make the call succeed. |
| Provider overload or unavailable service | Treat it as an infrastructure limitation, not a test failure or completion. Preserve work, avoid duplicate submission, report the blocker, and wait for authorized recovery rather than repeatedly probing the service. |
| Timeout | Assume the operation may still be running or may have completed. Inspect the tool result and current filesystem/Git/resource state through authorized means before any retry. For side-effecting or externally visible operations with uncertain state, report first instead of retrying. |
| Tool execution failure | Distinguish failure to start, failure during execution, and a command that ran and returned a failing result. A test assertion failure is FAILED; an unavailable required service may be BLOCKED BY ENVIRONMENT. Re-read target state before correcting a failed edit or rerunning a side-effecting command. |
| Interrupted generation or session restart | Expect partial text or incomplete tool sequencing. Reconcile actual files and Git state as in §6. Do not assume the last proposed edit/report/command executed, and do not replay the whole task. |
| Reporting-channel failure | Record the failure without sensitive payload, verify delivery state if an authorized query exists, and request an approved fallback. Never substitute silent terminal monitoring or duplicate prompts blindly. |

A failed or unavailable tool does not erase file-ownership, review, security, database, or Git rules. Do not retry until green merely to hide an earlier failure; preserve the failure history and the correction evidence.

## 8. Final Report Contents

Send the final report directly through the configured channel. Make it self-contained and concise while including:

- Task ID/title and final status, without self-approval or an unsupported completion claim.
- Summary of work and acceptance criteria met, unmet, or not applicable.
- Exact files created or modified, with explicit confirmation of scope deviations or `none`.
- Inspection evidence: relevant configuration, workflows, harnesses, roadmap/decision records, and actual baseline facts used.
- Validation commands, working directories, exit statuses, and exact observed results. Identify document checks separately from application verification.
- Every check not run and why, using NOT EXECUTED, SKIPPED, IGNORED, FAILED, or BLOCKED BY ENVIRONMENT accurately. For a documentation-only task, explicitly state that application builds/tests and database access were not performed because they were not applicable/authorized.
- Current branch and HEAD, commit/push activity or `none`, and remote verification only if actually performed.
- Independent-review state, corrections/re-review, retained limitations, blockers, and remaining documentation questions or instruction conflicts; say `none` only when verified.
- Concurrent work preserved and any follow-up required from the orchestrator or owner.

The orchestrator owns final verification, independent-review coordination, integration, roadmap/status synchronization, shared commits/pushes, remote verification, user communication, and the completion decision. Do not edit roadmap status, integrate, commit, push, or declare final acceptance merely because the final report has been sent.
