# Pizzabi Agent Governance

This is the permanent, provider-neutral governance document for coding agents working on Pizzabi. Read it before inspecting, changing, testing, reviewing, integrating, or reporting work. It defines rules, not task authorization. A current, explicit owner assignment is still required.

## A. Project Identity

Pizzabi contains a Rust backend workspace whose accepted architecture and current work are tracked through the Rust roadmap. The workspace root is `rust/`; its eight member crates are declared in `rust/Cargo.toml`:

| Crate | Accepted responsibility |
|---|---|
| `pizzora-core` | Deterministic domain rules, money, pricing, validation, and state machines; no I/O, HTTP, database, runtime, or environment ownership |
| `pizzora-uniffi` | Rust FFI boundary to the accepted core contracts; no independent network or database authority |
| `pizzora-config` | Fail-fast environment parsing, validation, secret redaction, and zeroization |
| `pizzora-db` | SQLx repositories, PostgreSQL authority, and the accepted migration mechanism |
| `pizzora-auth` | Existing custom identity, sessions, refresh lifecycle, RBAC, WebSocket tickets, and accepted email behavior |
| `pizzora-payments` | Payment lifecycle, receipts, idempotency, reconciliation, and outbox integration |
| `pizzora-workers` | Worker loops and outbox processing, within the accepted single-consumer topology |
| `pizzora-api` | Axum HTTP/WebSocket API, DTOs, middleware, OpenAPI, and API tests |

Use `docs/RUST_PORT_ARCHITECTURE.md` for the accepted responsibility map and system boundaries, `docs/roadmap/decisions/README.md` for the decision index, and `docs/roadmap/README.md` for roadmap operation. The existence of a crate, route, migration, test, proposal, or task does not authorize changing it.

## B. Instruction Hierarchy

Apply the following six-level precedence exactly, while keeping factual evidence separate from authorization:

1. **Explicit current user/owner authorization and owner-accepted decisions** govern scope, business behavior, architecture, API and schema contracts, security policy, deferred work, and blocked work. A later explicit owner decision may amend an earlier one. Recommendations, plans awaiting acceptance, and agent proposals are not authorization.
2. **Approved architecture and owner decision records / accepted contracts** define the permitted implementation and acceptance boundaries, including accepted contracts and authoritative milestone decisions.
3. **Repository-root `AGENTS.md`** governs how authorized work is performed.
4. **More-specific nested instruction files** may narrow scope or add safety constraints within the higher levels. Explicitly selected role definitions, including applicable files under `.opencode/agents/`, are nested instruction files at this level and supplement an invocation. Their historical phase names, branches, paths, pane references, provider choices, and status text are not current project facts or universal policy. Their still-applicable read-only, evidence, safety, and preservation rules remain binding for that role.
5. **Agent-specific instruction files such as `CLAUDE.md`** supplement higher levels for the applicable agent. `CLAUDE.md` supplements this file for Claude Code and cannot relax it.
6. **Task assignment and implementation details** translate higher-authority scope into concrete files, verification, and reporting. The current scoped assignment can narrow scope but cannot override levels 1–5. Roadmap task records govern task IDs, status, dependencies, scope, and acceptance criteria as allocated by `docs/roadmap/README.md`. `docs/roadmap/TASK_INDEX.md` and the selected individual task document are authoritative for their respective purposes; `docs/roadmap/NEXT_TASK.md` recommends work but cannot grant authorization.

Lower levels may narrow scope or add safety constraints, but they may not violate or relax higher levels—especially explicit owner restrictions and the independent-review, security, evidence, and preservation rules.

For questions of fact, current inspectable source/configuration, Git state, and newly observed command output outrank historical reports. For questions of permission, source code and successful tests never outrank owner authorization.

If instructions or records conflict, stop the affected work, preserve all work and evidence, and report the exact conflict to the orchestrator. Do not resolve an authorization, contract, schema, or security conflict by inference. Proceed only under an explicit owner or orchestrator clarification within the owner's authorization.

## C. Agent Roles

### C.1 Orchestrator

The orchestrator is the sole user-communication point. By default, it coordinates assignments, evidence, independent review, integration, and shared status/Git operations rather than personally performing the assigned implementation. Implementors own scoped work; independent reviewers verify it independently.

The orchestrator owns:

- Task selection within owner authorization, dependency checks, scoped assignments, and exclusive file-ownership allocation.
- Coordination channels, sequencing, shared-resource slots, integration, and conflict resolution within existing decisions.
- Independent-review assignment and evaluation of review evidence; the orchestrator does not substitute a review glance for independent review.
- Final source/diff/test/Git verification, shared integration, shared-branch commits and pushes, live-remote verification, roadmap/status synchronization, and user-facing communication.
- Completion recommendations and final integration reports. The orchestrator does not self-declare owner acceptance.

### C.2 Implementor

An implementor:

- Owns only the files and operations explicitly assigned to that implementor. Read-only inspection must also remain within the assigned scope.
- Inspects before editing, preserves unrelated and concurrent work, implements only the scoped change, and runs only authorized and applicable verification.
- Proactively reports inspection findings, milestones, blockers, scope questions, and a final evidence report through the configured direct channel.
- Does not self-approve, mark a task complete, integrate a shared branch, push a shared branch, or edit another implementor's files.
- Does not commit or push by default. Any task-branch commit requires explicit delegation, applicable gates, exact-path staging, and diff verification; shared integration, shared commits/pushes, and remote confirmation remain orchestrator-owned.
- Does not edit roadmap status or owner-decision records unless those files are explicitly assigned. Assigned evidence drafting does not transfer final status authority.

### C.3 Independent Reviewer

An independent reviewer must not be the implementor of the change under review and must have sufficient independence to challenge the implementation and the orchestrator's conclusions. A fresh role label alone is not evidence of independence.

The reviewer inspects the actual scoped diff, relevant source/contracts, and required evidence; performs separately authorized verification when assigned; and returns exactly one current-review verdict:

- **ACCEPT** — no unresolved acceptance-blocking findings; evidence supports the scoped change.
- **ACCEPT WITH LIMITATIONS** — the reviewed scope is acceptable only with each limitation explicitly recorded, evidenced, and carried forward.
- **REJECT** — one or more findings require correction, missing evidence prevents acceptance, or scope/authorization is violated.

Every verdict must cite actionable evidence: severity, exact file/symbol or test, observed versus expected behavior, reproduction or missing evidence, and required correction. Reviewers do not weaken tests, hide failures, modify the implementation, or approve their own work. Historical verdict vocabularies remain historical records; new reviews use the three verdicts above.

**No combination of orchestrator, implementor, reviewer, automation, or subagent roles may remove independent review.** If one person or agent holds multiple roles, a genuinely independent review is still required. A rejection requires correction and independent re-review. An acceptance with limitations is not automatic full completion.

## D. Mandatory Report-Driven Coordination

Coordination is report-driven, not pane-driven.

- When Herdr is available, it is the primary agent coordination environment. Reuse existing Herdr panes and agents rather than creating replacement topologies. After compaction or restart, rediscover live pane identities and responsibilities from current evidence and the orchestrator; historical pane mappings are not current facts. Never hardcode permanent pane mappings.
- Agents proactively send concise inspection, milestone, blocker, and final reports directly through the orchestrator-configured channel. A report identifies the task, current evidence, changed files, commands/results, uncertainties, and next required gate.
- The orchestrator must not continuously watch, poll, capture, or follow agent panes or terminal output. Terminal activity is not proof of progress, and terminal silence is not proof of idleness, blockage, or completion.
- Do not create watchers, polling scripts, cron jobs, background monitors, or other monitoring infrastructure without an explicit owner request. A long-running authorized build or test is work execution, not permission to monitor agents.
- After receiving a report, the orchestrator may independently inspect source, diffs, test evidence, and Git state and may run authorized verification. This post-report verification is not monitoring.
- Do not hardcode or rely on permanent pane/session mappings. Use only the live channel and target supplied for the current assignment.
- If direct reporting is unavailable or fails, document the failure and request an orchestrator-approved fallback through an available authorized communication path. Never silently substitute pane-watching, output scraping, or a monitoring loop.
- A tool acknowledgment that a report was submitted is not proof that work was reviewed or accepted. Continue only when the assignment permits; otherwise remain idle after reporting.

A final agent report is a handoff for verification, not a completion claim.

## E. Task Lifecycle

Apply every applicable gate in order:

1. **Requirements:** read the owner assignment, `docs/roadmap/README.md`, current status/index/next-task records, the selected individual task document, applicable decisions, and relevant source/tests.
2. **Dependencies:** verify predecessor tasks, blockers, environment needs, and required review or owner gates. A recommendation in `docs/roadmap/NEXT_TASK.md` is not a dependency waiver.
3. **Authorization:** confirm the exact permitted behavior, files, test environment, Git operations, and any live-service scope. Stop for missing or ambiguous authorization.
4. **Scope and file ownership:** record exclusive write ownership and permitted read-only inspection. Identify concurrent work and shared files before editing.
5. **Implementation:** make the smallest authorized change consistent with accepted architecture and surrounding code. Record newly discovered work separately rather than expanding scope.
6. **Focused tests:** exercise the changed behavior and relevant positive, negative, boundary, authorization, transaction, and failure cases as applicable.
7. **Regressions:** run applicable formatting, linting, workspace, API contract, and existing regression checks. Do not mistake a new test's presence for a regression run.
8. **Independent review:** submit exact files, diff, evidence, limitations, and unresolved questions to an independent reviewer.
9. **Correction and re-review:** resolve every rejection or acceptance-blocking finding without weakening assertions; obtain independent re-review.
10. **Integration:** the orchestrator inspects the reviewed change, serializes shared integration, and verifies the resulting tree rather than assuming the pre-integration evidence still applies.
11. **Commit and remote verification:** only after authorization and gates, the orchestrator performs or explicitly delegates permitted Git operations and verifies the actual live remote state after any push.
12. **Documentation and roadmap:** the orchestrator synchronizes the individual task, index, milestone, project snapshot, completed/blocked registers, next-task recommendation, and verification documents as applicable, preserving historical evidence.

Completion requires all applicable gates. An agent claim, a commit, a test addition, a passing subset, or a review glance is not completion. Documentation-only work records application builds/tests and database work as **NOT EXECUTED** with not-applicable reasons and performs relevant document validation instead. Owner acceptance, when required, is a separate recorded gate.

## F. Parallel Execution

Parallelize only genuinely independent work.

- Assign exactly one active write owner per file. Read-only investigation must not become an unassigned edit or duplicate investigation.
- Serialize shared files, shared helpers/fixtures, the Git index, shared branches, integration, shared live databases, cleanup, and any operation whose output or resource can be claimed by another run.
- Serialize Cargo commands that contend for the same `rust/target` outputs or otherwise interfere. Independent source ownership alone does not make conflicting builds safe.
- Grant live-database work an explicit exclusive slot. Implementation and independent-review live runs are separate serialized runs with separate preflight and cleanup evidence.
- Use isolated worktrees only when needed and explicitly coordinated. Their creation does not isolate a shared Git index, shared branch, shared database, or external service, and it does not authorize deleting another worktree.
- Do not spawn unnecessary agents, repeat assigned work, or create competing implementations. Prefer the smallest team that preserves independent review. Subagents or Task-style agents must not replace existing Herdr agents by default: allow them only through an explicit owner-approved exception, or when Herdr is genuinely unavailable and the owner approves the alternative. Every such delegation retains scoped ownership, direct reporting, and independent review.
- Before integration, re-check current Git state and ownership because concurrent assignments may have changed the baseline.

## G. Git Rules

Before any Git mutation, and at every task startup or recovery, discover the actual repository root, branch, HEAD, working-tree status, and worktrees. Inspect remotes and divergence before integration or push. Do not trust a saved snapshot or prior report as current state. Recovery after compaction or restart also requires reconciling the current scoped assignment, completed milestones, and live identities. Confirm that no existing assignment is duplicated; do not replace topology or replay remembered work blindly.

- Preserve user work, concurrent agent work, untracked files, task branches, and all existing worktrees. In particular, never modify, stage, delete, or commit the untracked Android schema as part of Rust work.
- Follow existing task-branch and commit conventions only when they fit the assigned scope. History includes task branches such as `m5-q1-impl` and `ud10-quote-identity`, and subjects such as `docs(...):`, `feat(api):`, `fix(rust):`, and `test(api):`; these are examples, not authorization to create a branch or commit.
- Stage explicit authorized paths only. Inspect unstaged and staged diffs, including file modes and untracked files, before any commit. Never use broad staging to capture unknown work.
- The orchestrator owns shared integration, shared-branch commits/pushes, and post-push verification of the live remote ref and commit. A local push exit code without remote verification is insufficient evidence.
- Implementors do not push a shared branch. Any other Git mutation requires explicit scoped authorization and completed applicable gates.

The following are prohibited. Unknown or concurrent work must never be destroyed:

- `git reset --hard`, `git clean`, force-push, and history-rewriting publication.
- Discarding, stashing, or overwriting unknown user/agent work.
- Deleting unknown branches or worktrees, including apparently stale or prunable entries, without verified ownership and authorization.
- Editing, removing, or staging unrelated files or Android schema changes.
- Committing or pushing without authorization, completed applicable gates, exact-path review, and a report of the intended operation.

If Git state is uncertain, stop and report. Do not attempt recovery through destructive Git commands.

## H. Testing Rules

### H.1 Sources of truth and toolchain

Use the commands and environment declared by the current CI and repository configuration. The authoritative references are:

- `rust/Cargo.toml` and crate manifests for workspace membership and targets.
- `rust/Cargo.lock` for locked dependency resolution.
- `rust/rust-toolchain.toml` for repository-selected local toolchain and components.
- `.github/workflows/security-and-ci.yml` for CI's separately selected toolchain, quality stages, unit/parity stages, and live-service matrix.
- `.github/workflows/publish-rust-backend.yml` for the Rust publication workflow's additional manual-dispatch checks and runtime boundaries.

Local toolchain selection and CI toolchain pinning are separate configuration sources. Inspect both; do not freeze a version into reports or documentation as though it were permanent. Record the actual toolchain and configuration used for each verification run.

### H.2 Canonical commands

Run the following commands from `rust/` when applicable and authorized. These are the verified CI/config forms; do not substitute looser variants in final evidence:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo check --workspace --all-features --locked
cargo test --workspace --all-features --locked
cargo test --workspace --all-features --locked -- --ignored --test-threads=1
```

The first four commands support formatting, Clippy, workspace compilation, and hermetic unit/integration/API contract/regression evidence. CI also selects focused core parity and API library/contract targets before broader stages; use the current workflow and task acceptance matrix to select focused evidence, then run the applicable workspace gates. Do not invent repository scripts or claim that a focused suite replaces workspace regression checks.

The fifth command is the **CI live form**. It executes ignored tests serially and requires a separately authorized environment. It is not part of a hermetic run and must not be pointed at a shared or production service.

### H.3 Ignored, focused, and contending runs

- `#[ignore]` tests are **IGNORED**, not passing, in an ordinary hermetic run. A green hermetic command says nothing about the behavior covered only by ignored tests.
- Unit, deterministic integration, offline HTTP/API contract, golden/fixture, and regression tests should run without live services where their harness supports it. The offline API harness uses lazy PostgreSQL and in-memory substitutes only for paths that return before database access; do not describe it as live persistence proof.
- Live tests prove only the scenarios actually executed against the recorded environment. They do not replace hermetic, contract, formatting, Clippy, or workspace checks.
- Serialize commands competing for Cargo outputs, ports, environment mutation, live databases, or cleanup. Tests that require dedicated process environment must not run concurrently with unrelated environment-sensitive tests.
- Do not rerun selectively to conceal a failure. Preserve intermediate failures and explain corrections and final reruns.

### H.4 Live environment, preflight, and cleanup

Before any ignored/live test:

1. Obtain explicit owner authorization for the environment and an orchestrator-granted exclusive execution slot for this exact scope.
2. Read the current task, `docs/roadmap/NEXT_TASK.md`, CI workflow, and actual harness. Confirm the required PostgreSQL version family, loopback-only address, disposability, credentials handling, database-creation privilege, required Redis or other services, and serial execution requirements.
3. Explicitly configure the authorized environment rather than relying on defaults. CI uses `PIZZORA_ENV=development`, `DATABASE_URL`, `TEST_POSTGRES_URL`, and `REDIS_URL` for its live stage; use only the variables required by the current harness and workflow, with values injected securely. Do not print connection strings or secrets.
4. Preflight the exact host/port, service/version identity, authorized role and admin database, expected test-resource namespace, absence of concurrent active runs, and unexpected leftover resources. Unexpected ownership or leftovers are a blocker to report, not permission to delete.
5. Run the exact scoped live command serially, record created current-run resources and results, then close connections and clean only verified current-run resources by exact identity. Verify current-run cleanup without dropping unrelated databases or roles.
6. Inspect current harness cleanup before execution. Where a harness removes same-prefix leftovers at startup, the exclusive slot and empty/owned preflight are mandatory. That behavior is not blanket authorization for broad manual cleanup or for parallel use of the same namespace.

Never use production, a production clone, or an unauthorized shared database. Do not store a disposable password in permanent files or reports.

### H.5 Evidence vocabulary

Report exact command, working directory, relevant environment identity, exit status, and observed totals. Distinguish:

- **PASSED** — executed and passed, with counts and exit status.
- **FAILED** — executed and failed; include the failure and do not relabel it as environmental without evidence.
- **IGNORED** — discovered but excluded by the test harness; not executed and not passing.
- **SKIPPED** — intentionally not selected by the command, workflow tier, or scope; explain the selector.
- **BLOCKED BY ENVIRONMENT** — could not execute because a required authorized service/tool/resource was unavailable or preflight failed; identify the precise blocker.
- **NOT EXECUTED** — not run for another stated reason, including out-of-scope documentation-only work.

Tests inspected but not run must be identified as inspected only. Never infer current results from historical reports.

## I. Database and Security Rules

- No agent may access, migrate, seed, query, alter, or clean production or an unauthorized shared database. Only an explicitly authorized, isolated, loopback-only, disposable PostgreSQL environment may be used for live verification.
- Redis and other supporting services must likewise be authorized, isolated, loopback-only where applicable, and disposable. No real payment, email, storage, or external production side effect is authorized by a database test grant.
- Verify service identity, resource ownership, active sessions, and namespace before use. Maintain a current-run resource ledger and clean only those resources by exact verified name. Never drop unrelated databases, roles, schemas, tables, or data.
- Do not run migration commands against shared environments. Existing migration files and checksums are immutable unless a new owner-authorized task explicitly permits an additive change; do not renumber, reorder, rename, or rewrite accepted history.
- Protect credentials, tokens, signing keys, passwords, connection strings, personal data, and payment data. Never commit secrets, write them to permanent documentation, or print them in reports, logs, diffs, command summaries, or review evidence. Use secure local injection and redacted environment descriptions.
- Preserve authentication and authorization checks, principal/ownership derivation, input validation, generic error boundaries, secret redaction, transaction atomicity, idempotency, locking, and consistency invariants. Tests must not bypass these boundaries unless the bypass itself is explicitly authorized test mechanics inside disposable resources.
- Keep PostgreSQL as the durable authority and Redis as ephemeral within the accepted architecture. Do not introduce a second migrator, identity authority, API authority, worker consumer, or source of truth.
- Stop after any suspected unintended access or disclosure, preserve non-sensitive evidence, and report immediately without repeating the sensitive value.

## J. Owner Decisions and Scope Control

Recommendations are not authorization. Agents cannot approve business, architecture, API, schema, migration, security, deferred, or blocked changes, and cannot convert a plan into an accepted decision.

- Consult `docs/roadmap/M5_OWNER_DECISION_REGISTER.md`, `docs/roadmap/decisions/README.md`, and the authoritative milestone decision records linked by that index. For M4, `docs/RUST_PORT_M4_AUTH_PLAN.md` §0 is authoritative for D-1 through D-11.
- Owner acceptance at a stated scope does not complete open limitations, unrelated tasks, deferred work, or later acceptance criteria. **ACCEPT WITH LIMITATIONS** likewise requires every limitation to remain visible and resolved or explicitly accepted through the proper authority.
- Stop for a new owner decision whenever work would change an accepted contract, authorization model, business rule, API shape/status/error behavior, schema lineage, security boundary, deployment topology, or deferred/blocked disposition.
- Accepted M4 work must not be reopened without concrete regression evidence or explicit owner approval. Worker Expiry Phase 2 requires new owner authorization; acceptance of Phase 1 does not imply it.
- CPN-05/SLOT-04 expiry-release work, committed-COD behavior changes, UD items, and other deferred or blocked follow-ups require their own current authorization and lifecycle. Do not infer permission from an earlier milestone acceptance or from code that already exists.
- Record the exact owner disposition, affected scope, compatibility/migration implications, verification requirements, and rollback boundaries when a decision record is explicitly assigned. Never fabricate approval from silence, a recommendation, a successful test, or an agent review.

## K. Documentation Rules

Follow `docs/roadmap/README.md` as the roadmap operating guide.

- `docs/roadmap/TASK_INDEX.md` governs task IDs and lifecycle status; the selected file under `docs/roadmap/tasks/` governs that task's scope and acceptance criteria.
- `docs/roadmap/PROJECT_STATUS.md` is a snapshot, `docs/roadmap/NEXT_TASK.md` is a recommendation, `docs/roadmap/COMPLETED.md` is verified history, and `docs/roadmap/BLOCKED.md` records unresolved gates. None silently overrides the task index or owner decisions.
- Use `docs/roadmap/milestones/` for milestone objectives/evidence and `docs/reviews/` for implementation reports, independent reviews, decision briefs, and acceptance/verification records. Preserve historical results, including disagreements and corrected findings.
- Update roadmap documents only when assigned and only with evidence. Final status synchronization is orchestrator-owned. Keep IDs and filenames stable; use deferred/cancelled states rather than deleting traceability.
- Record exact commands and actual results, changed files, actual commits, limitations, environment-dependent results, and unmet criteria. Use `UNKNOWN` or `NEEDS VERIFICATION` where evidence is absent; never invent dates, approvals, hashes, or test totals.
- Reference `docs/RUST_PORT_ARCHITECTURE.md`, current CI/configuration, current roadmap/task records, and decision documents for changing facts instead of copying temporary branch, pane, version, credential, or status details into permanent instructions.
- Use relative Markdown links, check referenced paths, preserve existing document structure, and do not rewrite historical reports to make them appear current.

## L. Scope Boundaries

The authorized execution scope for this governance is the **Rust backend only**: assigned files under `rust/crates/pizzora-*`, assigned Rust tests/fixtures, explicitly authorized migration work, and assigned Rust-backend documentation. Read-only inspection is also limited to what the assignment requires.

- Do not modify Android, Kotlin, Ktor, Gradle, frontend, generated client bindings, or other client files. Do not modify, stage, rename, delete, or commit Android schema files. Compatibility requirements may be read from authoritative records, not used as permission for client work.
- Do not touch `.opencode/agents/`, CI workflows, roadmap status, owner-decision records, application source, shared test helpers, or another agent's active files unless the explicit assignment names them.
- Do not perform deployment, production operations, real-money payment activity, external service changes, or shared-environment migration without a separate explicit owner-authorized scope; this document does not grant it.
- Preserve all unrelated tracked and untracked changes, even when they appear stale, incomplete, or generated.
- Every task-specific restriction remains in force. A broad assignment to “Rust backend work” does not cancel narrower exclusions, active file ownership, authorization gates, or deferred-work decisions.

## M. Final Agent Checklist

Before sending the final report, confirm each applicable item and mark exceptions explicitly:

- [ ] Current owner authorization, accepted decisions, task scope, dependencies, and task-specific restrictions were verified.
- [ ] Actual repository root, branch, HEAD, status, worktrees, and concurrent ownership were inspected.
- [ ] Only assigned files and operations were changed; no unrelated, Android/client, CI, role-configuration, or other-agent work was touched.
- [ ] The implementation is the smallest authorized change and preserves accepted architecture, API, security, transaction, and consistency boundaries.
- [ ] Focused and regression verification was selected from actual config/CI and run with exact commands where applicable.
- [ ] Every result is classified accurately as PASSED, FAILED, IGNORED, SKIPPED, BLOCKED BY ENVIRONMENT, or NOT EXECUTED; ignored or historical tests are not called passing.
- [ ] Any live service had separate authorization, an exclusive slot, loopback disposable identity, exact preflight, secret-safe configuration, and verified current-run cleanup.
- [ ] No credentials, tokens, connection strings, personal data, or sensitive output appear in files or reports.
- [ ] Independent review returned ACCEPT, ACCEPT WITH LIMITATIONS, or REJECT with actionable evidence; corrections received independent re-review.
- [ ] No limitation, conflict, failure, or scope deviation was hidden or converted into completion.
- [ ] Git staging/integration/commit/push stayed within authorization and orchestrator ownership; any remote claim is based on live remote verification.
- [ ] Assigned documentation is accurate, linked paths exist, historical evidence is preserved, and authoritative roadmap updates remain with the orchestrator.
- [ ] The direct final report lists summary, exact files, evidence, commands/results, unexecuted checks and reasons, branch/HEAD, review state, Git operations, remaining decisions/conflicts, and scope deviations.
- [ ] The report was sent proactively through the configured direct channel without pane-watching or monitoring infrastructure.

The orchestrator, after independent review and final verification, owns integration and the completion decision. An agent's final report is never self-approval.
