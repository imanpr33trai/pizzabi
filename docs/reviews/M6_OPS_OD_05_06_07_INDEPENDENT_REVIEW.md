# M6-OPS M6-OD-05/06/07 Independent Decision-Preparation Review

| Field | Value |
|---|---|
| Current verdict | **REJECT** |
| Review date | 2026-12-17 |
| Review type | Documentation-only independent review of decision preparation; not an owner disposition and not implementation approval |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Reviewer involvement | Independent of package preparation; no package or implementation content was authored by this reviewer |
| Reviewed packages | `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md`, `M6-OD-06_OBSERVABILITY.md`, `M6-OD-07_ISOLATED_STAGING.md` |
| Linked register | `docs/roadmap/POST_M5_OWNER_DECISIONS.md`, limited to the M6-OD-05/06/07 links, status, options, and dependency context |
| Task contracts | `docs/roadmap/tasks/M6-OPS-T03.md`, `M6-OPS-T04.md`, `M6-OPS-T05.md`; T02 interaction checked against `M6-OPS-T02.md` only |
| Exclusions preserved | Pending M6-OD-04 and M6-OD-12 package files were not reviewed or edited; no implementation, environment, payment, database, CI, or production action occurred |

## 1. Verdict and integration recommendation

**REJECT.** The packages have the requested document sections and consistently say **AWAITING OWNER**, but they are not ready to present as decision-complete packages. The principal blockers are:

- M6-OD-06 misclassifies already implemented outbox, dead-letter, and refund metrics as missing and proposes adding them again.
- M6-OD-05 does not explicitly close the separate unauthenticated worker `/metrics` listener, and its bootstrap recommendation does not account for the current credential-reset/reactivation behavior on repeated provisioning.
- M6-OD-06 does not resolve the numeric threshold/SLO gate that T04 requires before implementation.
- M6-OD-07 weakens T05's hard predecessor dependencies and does not carry the accepted worker-inclusive, matching-generation rollback/outbox-compatibility boundary into the rehearsal.
- Several alternatives and register/package descriptions contradict their own acceptance criteria or one another.

**Integration recommendation: HOLD as decision-ready work.** Preserve these drafts and this review as evidence, correct every finding without converting recommendations into approvals, and obtain independent re-review before owner disposition or any task-status transition. This review does not select an option, approve an owner decision, authorize implementation, or make any task `READY`.

Severity convention used here: **P1** = high-impact decision, security, or authorization defect that must be corrected before the package is decision-ready; **P2** = material ambiguity, contradiction, or missing decision content that must also be corrected before owner disposition. No finding is offered as a safely carry-forward limitation.

## 2. Findings

### R-01 — P1: M6-OD-06 proposes adding metrics that already exist

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §1 (“Missing or unverified”), §2 D-06.1 Trade-offs and D-06.2 Metrics; `docs/roadmap/POST_M5_OWNER_DECISIONS.md` M6-OD-06 Background.
- **Observed:** The package lists outbox backlog depth, dead-letter presence, and refund/reconciliation queue indicators as missing/unverified. D-06.1 says minimal scope leaves them to manual database checks; D-06.2 proposes to add them from existing tables. The register says no worker depth indicators exist.
- **Expected:** Existing and proposed signals must be inventoried separately. New work should be limited to genuinely absent derived indicators, query/freshness semantics, performance/safety corrections, alert rules, or explicitly justified changes.
- **Reproduction / missing evidence:** Current `rust/crates/pizzora-api/src/metrics.rs:168-205` queries and renders `pizzora_outbox_pending_total`, `pizzora_outbox_dead_letter_total`, `pizzora_outbox_unsequenced_total`, and `pizzora_refunds_pending_total`. Current `rust/crates/pizzora-workers/src/metrics.rs:263-315` renders those plus pending-dispatch and failed-refund gauges. No source evidence supports the package's missing-indicator classification.
- **Required correction:** Rewrite the baseline, minimal/expanded trade-offs, implementation consequences, and register background against the actual metric names and query semantics. Identify the real gaps (for example age/growth/rate calculations, startup/failure/freshness behavior, or dashboard/alert use) without proposing duplicate series or implying that existing visibility is manual-only.

### R-02 — P1: M6-OD-05 does not explicitly secure the worker metrics listener

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §1 item 2, §2 D-05.2, §5, and §6; `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §5.
- **Observed:** The security baseline cites only the API `/metrics` route. The options and evidence requirements do not explicitly cover the worker's separate `/metrics` listener. M6-OD-06 nevertheless says `/metrics` exposure follows M6-OD-05.
- **Expected:** The policy must cover both API and worker exposure mechanisms and bind addresses, with explicit implementation ownership and acceptance evidence for every listener.
- **Reproduction / missing evidence:** `rust/crates/pizzora-workers/src/http.rs:92-96` registers unauthenticated `/metrics`; `rust/crates/pizzora-workers/src/main.rs:64-73` binds the worker health server to `0.0.0.0:<WORKER_HEALTH_PORT>`. `infra/Dockerfile.rust:58-65` exposes both 8080 and 8081. Securing only the API route would leave the worker surface unchanged.
- **Required correction:** Add the worker listener to the current-state problem, every relevant option, compatibility/deployment trade-offs, implementation scope, and acceptance tests. State whether API and worker metrics use separate private listeners, scrape-only network controls, authentication, or an explicitly accepted alternative; coordinate file ownership with T04 rather than leaving the worker behind an ambiguous cross-reference.

### R-03 — P1: The bootstrap recommendation omits current account-overwrite semantics and lacks an enforceable one-shot contract

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §1 item 3, §2 D-05.3, §4 Compatibility note, and §6; `docs/roadmap/tasks/M6-OPS-T03.md` §3 requirement 3.
- **Observed:** The package recommends a “one-shot” CLI and says bootstrap changes affect provisioning mechanics, not existing accounts. It does not describe what the current bootstrap function does when the email already exists, nor does it define idempotency/repeat-invocation acceptance behavior. “Run once” is an operational instruction, not a technical guard.
- **Expected:** The owner must see the current mutation behavior and choose exact initial-admin, repeat-invocation, credential-reset, reactivation, role-promotion, and environment-gating semantics. The acceptance criteria must prevent an unintended silent account reset while preserving any explicitly authorized recovery path.
- **Reproduction / missing evidence:** `rust/crates/pizzora-auth/src/bootstrap.rs:58-98` updates an existing user's password hash, full name, phone, verification, and active state; lines 100-114 upsert active OWNER staff membership. `rust/crates/pizzora-api/src/main.rs:87-119` shows that the CLI exits after invocation but has no persisted one-shot/consumed guard. Lines 122-146 invoke the same mutation automatically whenever persistent bootstrap variables remain present.
- **Required correction:** Document these current effects and distinguish idempotent initial provisioning from password reset/reactivation/role escalation. Specify production fail-fast or removal behavior for `BOOTSTRAP_OWNER_*`, preconditions for CLI use, treatment of an existing email/account, secure credential cleanup, and positive/negative repeat-invocation tests. Do not claim existing accounts are unaffected unless the proposed implementation and tests establish that boundary.

### R-04 — P2: M6-OD-05 alternatives contradict unconditional acceptance criteria

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.1 option B and D-05.2 options B/C versus §6 criterion 2; `docs/roadmap/tasks/M6-OPS-T03.md` §6 criterion 1.
- **Observed:** The owner may select permissive wildcard CORS (D-05.1 B) or public metrics (D-05.2 B), but the implementation acceptance criteria unconditionally require no production wildcard and no unauthenticated public metrics. T03 also currently requires CORS no longer to be `Any` in production.
- **Expected:** Every offered option must have a coherent acceptance path, and any option that amends the authoritative task contract must say so explicitly.
- **Reproduction / missing evidence:** Selecting either B option produces a direct option-versus-acceptance contradiction; no option-specific acceptance matrix or task-amendment procedure resolves it. Disabling metrics under D-05.2 C also lacks a corresponding observability limitation/dependency disposition.
- **Required correction:** Either remove alternatives that the package will not accept, or make acceptance criteria option-specific and explicitly record the required T03 contract amendment, accepted risk, compatibility effect, and M6-OD-06/T08 limitation. Do not leave an owner-selected option impossible to accept by construction.

### R-05 — P2: M6-OD-05 defers the actual production safety choices instead of presenting them for decision

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.4/D-05.5, §3, and §6 criterion 1.
- **Observed:** The recommendation is to create a production profile matrix later. The package does not provide a complete current inventory or recommended required/optional/forbidden values for the production profile. Its secret-validation examples do not explicitly inventory all currently required production families, and the decision acceptance criteria do not require the owner to resolve the matrix values.
- **Expected:** A production-profile decision package should present the proposed matrix and contradictory combinations for owner disposition, or explicitly state that M6-OD-05 is only a direction decision and that T03 remains gated until a later matrix is approved.
- **Reproduction / missing evidence:** Current `rust/crates/pizzora-config/src/lib.rs:149-175` covers JWT, lines 190 and `outbox_crypto.rs:35-44` cover required production outbox encryption configuration, and `lib.rs:204-229` requires three Razorpay values in production. SMTP still defaults to localhost/port 1025 with STARTTLS false and optional credentials (`lib.rs:122-147`); Redis defaults to not required (`lib.rs:111-118`), startup migrations default to not-production (`lib.rs:100-102`), and production storage defaults disabled (`storage.rs:65-67`). These materially different behaviors are not converted into explicit owner choices.
- **Required correction:** Add a complete, secret-free proposed production matrix covering all current variable families, including JWT/database/outbox/Razorpay/SMTP/storage/Redis/migration behavior, with current defaults, proposed production requirements, forbidden development values, contradiction handling, and verification. Otherwise split the decision explicitly and keep implementation gated pending owner approval of that later matrix.

### R-06 — P1: M6-OD-06 does not resolve T04's threshold/SLO authorization gate

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §2 alert rows, §4 Recommended option, §6, and §7; `docs/roadmap/tasks/M6-OPS-T04.md` §3 requirement 1, §4, and §6 criterion 1.
- **Observed:** The package supplies only phrases such as a “proposed multiple,” “elevated,” “sustained,” and “beyond a proposed age.” It contains no numeric threshold, evaluation window, startup grace, alert hold-down, or actual SLO target. Its recommended two-phase delivery allows an implementation phase after approval of the indicator catalog and the principle of thresholds, while exact values are deferred to another catalog.
- **Expected:** Proposed-not-approved thresholds are appropriate, but they must be concrete enough for the owner to approve. T04 requires an owner-approved indicator and threshold catalog; this package must not imply that a direction-only approval unlocks implementation.
- **Reproduction / missing evidence:** No numeric alert or SLO proposal exists in the package. T04's acceptance criterion requires the indicator **and threshold** catalog to be recorded and owner-approved, and its implementation scope is post-gate.
- **Required correction:** Either add a concrete proposed catalog (clearly labeled proposed, not approved) covering 5xx rate/window, heartbeat staleness by loop and startup state, backlog growth/age, dead-letter response, refund/reconciliation age, evaluation/hold-down behavior, and escalation, or explicitly split M6-OD-06 into direction and later threshold decisions with T04 remaining `PLANNED` until the second approval. Implementation consequences must require owner approval of the full catalog before implementation.

### R-07 — P2: Health/readiness wording does not distinguish current behavior from the proposed T02-aligned contract

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §2 D-06.1 Health semantics, D-06.2 Health semantics, and §3 item 5.
- **Observed:** D-06.1 describes worker health as flags plus last-beat age computed at scrape time, although the current health endpoint does not use last-beat age. D-06.2 calls for degraded readiness when a required loop is down but does not define HTTP/body behavior or distinguish current behavior from a future behavior change. Startup and zero-heartbeat semantics are absent.
- **Expected:** The package needs an exact current-versus-proposed mapping for API liveness/readiness and worker health, with T02 alignment remaining a soft dependency and a fully specified fallback if T02 is deferred.
- **Reproduction / missing evidence:** `rust/crates/pizzora-workers/src/http.rs:99-141` maps loop flags/PostgreSQL to only `HEALTHY` or `UNHEALTHY`, returning 503 for any down dependency; it does not compute heartbeat age. `rust/crates/pizzora-workers/src/metrics.rs:29-35` initializes last-beat to zero, so an unqualified age alert can fire at startup. `rust/crates/pizzora-api/src/health.rs:20-70` has separate API `HEALTHY`/`DEGRADED`/`UNHEALTHY` and 200/503 semantics that the package does not enumerate.
- **Required correction:** Add an endpoint-by-endpoint current/proposed table covering status enum, HTTP status, dependency mapping, required/optional loops, stale versus unhealthy, startup/last-beat-zero grace, shutdown, and the no-T02 fallback. Identify any response change as an owner-approved compatibility decision; do not imply M6-OD-04 approval.

### R-08 — P2: Cardinality and sensitive-data rules conflict with existing telemetry and lack an implementation boundary

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §3 items 1-2 and §7 criterion 2.
- **Observed:** The package restricts labels to route template, method, status class, and loop name, and requires no personal data in logs. Existing series also use exact numeric status, lane, and database-pool state labels; existing rate-limit logs include client IP and raw unmatched request paths. The package neither reconciles these differences nor scopes the necessary log audit/changes.
- **Expected:** The owner needs a precise allowed-label/catalog and sensitive-field policy that distinguishes safe bounded existing labels from prohibited values and identifies any compatibility migration or cleanup work.
- **Reproduction / missing evidence:** `rust/crates/pizzora-api/src/metrics.rs:9-14,52-69,117-143` records exact numeric status, not status class. `rust/crates/pizzora-workers/src/metrics.rs:208-230` uses lane labels, and both metric modules use pool state labels. `rust/crates/pizzora-api/src/middleware.rs:177-200,225-255` logs `client_ip` and, for unmatched routes, the concrete request path. No package implementation item covers these files or defines whether IP/path data is forbidden, redacted, hashed, or explicitly permitted.
- **Required correction:** Reconcile the label allowlist with actual series (including status-code-versus-class and lane/state), state any metric-compatibility impact, and define sensitive-log treatment with concrete field rules and redaction tests. Add the necessary implementation ownership; do not claim “no PII anywhere” while leaving contrary current fields unaddressed.

### R-09 — P2: The structured correlation/tracing proposal has no workable propagation contract or complete scope

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §2 D-06.1/D-06.2 Logging/tracing and §6 Implementation consequences.
- **Observed:** The expanded option requests consistent structured correlation IDs across API and workers and mentions worker cycles “where a cycle is request-derived.” It does not define propagation from API requests to outbox rows and then to worker logs, how timer-driven/fan-out cycles should correlate, or which field names are authoritative. The listed implementation files omit relevant middleware/runtime/dispatch code.
- **Expected:** Distinguish existing JSON formatting and correlation capabilities from the proposed cross-service contract, and define a no-schema-change propagation model and exact implementation surface.
- **Reproduction / missing evidence:** Both `pizzora-api/src/main.rs:211-224` and `pizzora-workers/src/main.rs:96-109` already select JSON production logging. API request logs use `correlation_id` (`pizzora-api/src/middleware.rs:246-255`), while worker logs use fields such as `outbox_event_id` and loop-specific counters without a common request-correlation field (`pizzora-workers/src/dispatcher.rs`, `email_dispatch.rs`, and loop implementations). `runtime.rs:134-173` spawns timer-driven loops, not one request-derived cycle per API request.
- **Required correction:** Inventory current structured logging, specify the correlation field catalog and request/outbox/worker propagation boundaries (including timer cycles, fan-out, retries, and unrelated system events), state whether existing opaque event IDs are sufficient, and name the actual files/tests. Keep any schema or external tracing-platform change separately gated.

### R-10 — P1: M6-OD-07 turns T05's hard prerequisites into optional gaps

- **Location:** `docs/roadmap/decisions/M6-OD-07_ISOLATED_STAGING.md` §4 Dependencies; `docs/roadmap/tasks/M6-OPS-T05.md` header Dependencies and §5; `docs/roadmap/NEXT_MILESTONE_DEPENDENCIES.md` §2.1 T05 row.
- **Observed:** The package permits staging with the current configuration surface if M6-OD-05 is undecided and with missing indicators if T04 has not produced them, recording only a gap. The authoritative T05 task and dependency table require T03, T04, and T06 outputs/completion plus migration-strategy input.
- **Expected:** Dependency inputs must not be weakened or converted into blanket staging authorization. A staging decision may authorize only the explicitly selected resources/scope; predecessor completion or an explicit owner-approved dependency amendment remains separate.
- **Reproduction / missing evidence:** T05 header line 11 and §5 lines 34-37 name T03/T04/T06 outputs; the dependency table labels “T03, T04, T06 complete” as hard. No accepted owner amendment authorizes the package's fallback-to-current-config/missing-indicator path.
- **Required correction:** Align §4 and the acceptance criteria with the hard dependencies: no staging execution or `READY` transition until required predecessors are satisfied. If the owner is to be offered a reduced-dependency alternative, label it as an explicit T05 scope/dependency amendment with exact missing inputs, risks, T08 limitations, and orchestrator synchronization—not as an automatic fallback.

### R-11 — P1: The rollback rehearsal omits accepted worker-inclusive and outbox/data compatibility boundaries

- **Location:** `docs/roadmap/decisions/M6-OD-07_ISOLATED_STAGING.md` §2 D-07.1 Migration rehearsal/Rollback rehearsal and §7 criterion 2.
- **Observed:** The proposed drill rolls back to a prior image reference and checks service health with data-compatibility notes. It does not require an API-plus-worker matching-generation rollback, exclusion of a second worker family, forward-only schema handling, or verification/quarantine of incompatible outbox/email rows.
- **Expected:** The rehearsal must carry the accepted migration/rollback architecture into concrete artifacts and pass/fail criteria, rather than treating application-image rollback and health as sufficient.
- **Reproduction / missing evidence:** `docs/RUST_PORT_ARCHITECTURE.md` §9.3 lines 205-209 requires worker-inclusive rollback, exactly one worker family, and compatibility/quarantine for cross-generation rows; §13 lines 244-250 repeats matching-generation and protected-data rules. The image contains both binaries (`infra/Dockerfile.rust:53-54`). The authorized UD-11 migration rule is forward-only with rollback evidence, and no down-migration files were found under `rust/crates/pizzora-db/migrations/`. The package does not resolve how a pre-migration image interacts with a post-migration schema/outbox.
- **Required correction:** Specify a matched API/worker image-digest pair and startup/stop order, one-worker-family enforcement, schema-version compatibility checks, forward-only/no-implicit-down-migration behavior, outbox/email row quarantine or compatibility proof, protected-data checks, and explicit NO-GO criteria for an incompatible prior image. Require post-rollback worker activity and queue safety in addition to health checks.

### R-12 — P2: The register and package define the reduced staging option inconsistently

- **Location:** `docs/roadmap/POST_M5_OWNER_DECISIONS.md` M6-OD-07 Options versus `docs/roadmap/decisions/M6-OD-07_ISOLATED_STAGING.md` §2 D-07.1/D-07.2 and §7.
- **Observed:** The register's reduced option is “build + smoke only, no payment sandbox.” The package's D-07.2 says “same isolation requirements” and removes only migration and rollback rehearsals; D-07.1's incorporated smoke requirements include catalog→checkout with a sandbox provider and Mailpit.
- **Expected:** The owner must see one unambiguous reduced scope, including whether checkout/payment simulation and Mailpit are required and which limitations remain.
- **Reproduction / missing evidence:** The two scoped documents use contradictory reduced-option descriptions; D-07.2 does not independently resolve the contradiction by listing its exact smoke matrix.
- **Required correction:** Use one identical option definition in both files. Enumerate the reduced smoke checks and explicitly state sandbox/Mailpit inclusion or exclusion, associated untested payment/email limitations, and the acceptance/T08 consequences.

## 3. Structural and authority checklist

This table records structural presence only; it does not override the findings above.

| Check | Result |
|---|---|
| Decision IDs, problem statements, options/trade-offs, recommendations, scope/exclusions, implementation consequences, and acceptance criteria | Present in all three packages; viability and completeness exceptions are R-01 through R-12 |
| M6-OD-05 CORS origins, credentials, and compatibility | Covered explicitly, but option/acceptance conflict remains (R-04) |
| M6-OD-05 `/metrics` authentication/exposure | API covered; worker listener and acceptance ownership incomplete (R-02) |
| M6-OD-05 initial administrator bootstrap | Two paths identified; repeat mutation/idempotency decision incomplete (R-03) |
| M6-OD-05 secrets/config validation and production safety | Fail-fast/redaction direction present; concrete production profile unresolved (R-05) |
| M6-OD-06 existing versus proposed metrics | Failed: three central indicator families already exist (R-01) |
| M6-OD-06 health/readiness and T02 interaction | Soft T02 dependency stated, but exact current/proposed semantics and startup behavior incomplete (R-07) |
| M6-OD-06 structured logs, tracing, and correlation | Direction present; current JSON baseline and propagation/ownership contract incomplete (R-09) |
| M6-OD-06 proposed-not-approved SLO/alert thresholds | Explicit non-approval wording is present, but concrete threshold/SLO choices are absent and the T04 gate is not resolved (R-06) |
| M6-OD-06 cardinality and sensitive-data limits | Rules stated, but current label/log conflicts are unaddressed (R-08) |
| M6-OD-07 isolation, data protection, fresh migration rehearsal, provenance, credentials/payment boundaries, cleanup, and production exclusion | Substantially covered; no production access, production clone, shared environment, live provider, real money, or real email is authorized |
| M6-OD-07 rollback | Insufficient against accepted worker/data/outbox boundaries (R-11) |
| M6-OD-07 staging versus M6-OD-09 production cutover | Explicitly distinct; successful staging is not production approval |
| Dependency interactions and blanket authorization | Packages repeatedly deny self-authorization, but OD-07's predecessor fallback is an unauthorized dependency relaxation (R-10) |
| Final state | All three package files and their register summary entries remain **AWAITING OWNER**; none grants implementation, environment, staging, production, payment, migration, or task-`READY` authority |

## 4. Source and contract evidence inspected

The review used current files at the stated HEAD plus the uncommitted decision documents, not historical reports alone.

- Governance/roadmap: `AGENTS.md`, `CLAUDE.md`, `docs/roadmap/README.md`, `PROJECT_STATUS.md`, `TASK_INDEX.md`, `NEXT_TASK.md`, `decisions/README.md`, `M5_OWNER_DECISION_REGISTER.md`, and `milestones/M6-OPS.md`.
- Scoped decision/task documents: all files named in the metadata, plus `NEXT_MILESTONE_DEPENDENCIES.md` and `docs/RUST_PORT_ARCHITECTURE.md` §9.3/§11-§13.
- Security/config: `rust/crates/pizzora-api/src/router.rs`, `routes/ops.rs`, `main.rs`, `middleware.rs`; `rust/crates/pizzora-auth/src/bootstrap.rs`; `rust/crates/pizzora-config/src/lib.rs`, `storage.rs`, and `outbox_crypto.rs`.
- Observability: `rust/crates/pizzora-api/src/metrics.rs`, `health.rs`, `middleware.rs`, `main.rs`; `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`, `main.rs`, `runtime.rs`, and relevant dispatch/loop logging. Existing unit tests were inspected only where useful for current behavior; they were not run.
- Staging/provenance: `infra/Dockerfile.rust`, `.github/workflows/publish-rust-backend.yml`, and the migration inventory `rust/crates/pizzora-db/migrations/0001_*.sql` through `0012_*.sql` (12 files present).

Reviewed-input SHA-256 values at inspection time:

```text
73a22fb894ae2875ad6b7815830bba632b3aa2f6514b09c78ed0786c8d85afd5  M6-OD-05_SECURITY_CONFIGURATION.md
2d5660c08624e2221a5f3c8abbbc3b4fa16b5624e757348a8ab3f5770da0179d  M6-OD-06_OBSERVABILITY.md
9c52346dcad3a0a5a3e401b713720633c41dce688c0860fee789fe7b23a59c25  M6-OD-07_ISOLATED_STAGING.md
0efad41d0f7227f73686211729722dcb1f0b0d1407548ca8226a70550130b837  POST_M5_OWNER_DECISIONS.md
```

## 5. Documentation and Git validation

All commands ran from `/workspace/pizzabi` unless stated otherwise. No command accessed a database, staging/shared/production environment, payment/email provider, or remote deployment service.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git branch --show-current`; `git rev-parse HEAD`; `git status --short`; `git worktree list --porcelain` | **PASSED (inspection):** repository `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD exactly `1887aa4c47bae1c31bd673167ceba26d8bf37115`; existing worktrees and concurrent/untracked work identified for preservation |
| `git diff -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED (scope inspection):** only three two-line decision-package link/status additions, 6 insertions / 0 deletions |
| Complete reads of the three untracked packages; line counts | **PASSED (scope inspection):** new files of 96, 90, and 79 lines respectively; no application/source/test/CI content in the scoped package change |
| `git diff --check -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED:** exit 0, no whitespace diagnostics |
| `git diff --no-index --check /dev/null <each new package>` | **PASSED for whitespace validation:** each returned the expected difference status 1 with no whitespace diagnostics; no status greater than 1/check error |
| Python relative-Markdown-link check over the three packages and scoped register | **PASSED:** 33 relative targets checked, 0 missing; external URLs were not fetched |
| Python targeted Markdown structure check | **PASSED:** no table-column inconsistencies or trailing whitespace in the three packages; 13/12/12 headings respectively |
| Newline/fence scan | **PASSED:** all four scoped documents end with LF, contain no CRLF, and contain zero fenced-code delimiters (balanced trivially) |
| Targeted secret-pattern scan plus complete manual read | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates in the three packages; the register diff contains links/descriptions only |
| `sha256sum <three packages and register>` | **PASSED (identity capture):** values recorded above; rechecked unchanged after the server restart |
| Complete final re-read and Python structural check of this review | **PASSED:** exactly one current verdict field (**REJECT**), findings R-01 through R-12 each contain location/observed/expected/reproduction-or-missing-evidence/required-correction fields, table columns and trailing whitespace are clean, fences are balanced, and the file ends with LF and has no CRLF |
| `git diff --no-index --check /dev/null docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md` | **PASSED for whitespace validation:** expected difference status 1, no whitespace diagnostics or check error |
| Targeted secret-pattern scan of this review | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates |
| Final `git status`/diff review | **PASSED (scope inspection):** only this review file was added by the reviewer; pre-existing and concurrent paths remained as listed in §6; no staging/commit/push performed |

No Markdown linter was run; the documented targeted checks above are not represented as a full Markdown-parser or application-test result.

## 6. Files, scope, and final repository state

- **File created by this reviewer:** `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md` only.
- **Files modified by this reviewer:** none. The pre-existing modification to `docs/roadmap/POST_M5_OWNER_DECISIONS.md` and the three untracked packages were inspected, not edited.
- **Preserved concurrent work:** the untracked Android schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remains untouched. A later status also showed untracked pending M6-OD-04 and M6-OD-12 package files; they were excluded from review and not opened, edited, staged, or deleted. All listed worktrees and unrelated work remain untouched.
- **Scope deviations:** none.
- **Git mutations:** no staging, commits, pushes, branch changes, worktree changes, or remote verification; none was authorized or needed.
- **Historical evidence:** no existing report, register history, task history, or review was rewritten.

## 7. NOT EXECUTED items

- Application builds, formatting, Clippy, compilation, unit/integration/API tests, and ignored/live tests: **NOT EXECUTED** — documentation-only decision-preparation review; no application change and no test authorization was required or granted. Inspected tests are not claimed as current passing evidence.
- Database, Redis, staging, shared-environment, production, migration, cleanup, payment, Mailpit/email, container build/publish, deployment, rollback, and CI workflow execution: **NOT EXECUTED** — prohibited/out of scope for this review.
- Remote Git inspection, integration, commit, and push: **NOT EXECUTED** — orchestrator-owned and unnecessary for this local documentation review.
- Owner disposition and task-status/roadmap synchronization: **NOT EXECUTED** — outside reviewer authority. All three decisions remain **AWAITING OWNER** and all associated task states remain unchanged.

## 8. Required next gate

The package owners should correct R-01 through R-12 in the scoped decision documents and linked register entries, preserving this rejection as historical evidence. The corrected full documents, exact diff, and refreshed source/config evidence then require independent re-review. Until that re-review supports the packages and the owner separately records each disposition, there is no implementation, staging, production, environment, payment, or task-`READY` authorization.
