# M6-OPS M6-OD-05/06/07 Independent Re-review

| Field | Value |
|---|---|
| Current verdict | **REJECT** |
| Review date | 2026-12-17 |
| Review type | Documentation-only independent re-review after correction; not an owner disposition and not implementation approval |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Prior review | `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md` — original **REJECT** preserved unchanged; SHA-256 `b81dbd074958a6056e7fdfee958b3c6b619768633e718c92c90632780364df34` |
| Revised inputs | `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md`, `M6-OD-06_OBSERVABILITY.md`, `M6-OD-07_ISOLATED_STAGING.md`, and scoped M6-OD-05/06/07 entries in `docs/roadmap/POST_M5_OWNER_DECISIONS.md` |
| Contract inputs | Current M6-OPS-T02/T03/T04/T05 task documents, `NEXT_MILESTONE_DEPENDENCIES.md`, `docs/RUST_PORT_ARCHITECTURE.md`, and current Rust source/config |
| Exclusions | Pending M6-OD-04/12 package files were not reviewed or edited; no implementation, application verification, environment, payment, email, database, CI, remote, or production action occurred |

## 1. Verdict and integration recommendation

**REJECT.** The revision closes **R-03, R-08, R-10, and R-11**. R-01, R-02, R-06, and R-12 are substantially improved but remain partially open; R-04, R-05, R-07, and R-09 remain open. The blockers are not merely editorial:

- M6-OD-05's option-specific acceptance references are incomplete and mixed option selections can impose mutually contradictory requirements.
- Its claimed complete production matrix omits current security/runtime/payment configuration and contains inaccurate CLI-required semantics.
- M6-OD-06's full catalog contains indicators with undefined or incorrect sources, while the register still says T04 can implement raw indicators without full catalog approval.
- Worker readiness has unresolved stale-versus-down and zero-heartbeat-after-grace outcomes.
- The correlation proposal still lacks an actual API-request-to-outbox-to-worker linkage under its default no-new-write/no-schema-change constraints.
- M6-OD-07's reduced option matches the register, but an unqualified Mailpit requirement elsewhere in the same package contradicts it.

**Integration recommendation: HOLD as decision-ready work.** Preserve the original rejection and this re-review, correct every open item below, and obtain another independent re-review before owner disposition or any task-status transition. This re-review does not approve an option, authorize implementation/staging/production activity, or make any task `READY`.

## 2. R-01 through R-12 closure matrix

| Finding | Closure state | Current evidence |
|---|---|---|
| **R-01 — existing metric inventory** | **PARTIAL / OPEN** | M6-OD-06 §1 now separates existing base series from derived gaps, but its worker inventory groups dispatched and dead-letter metrics under payment/refund/email/broadcast lanes even though dead-letter has only email/broadcast lanes. See open finding R-01 below. |
| **R-02 — worker listener exposure and ownership** | **PARTIAL / OPEN** | Both listeners and the `0.0.0.0` worker bind are now explicitly covered. However, implementation now names worker and auth files outside T03's authoritative scope and says “co-owned with T04,” without a task-scope amendment or exclusive per-file ownership path. |
| **R-03 — bootstrap mutation and one-shot semantics** | **CLOSED** | M6-OD-05 §1 item 3 accurately documents password reset/reactivation/OWNER upsert and absent persisted guard. D-05.3 defines production fail-fast/dev-only/current-risk alternatives, existing-email refusal outside authorized recovery, credential cleanup, and positive/negative repeat tests. A separate matrix wording error is tracked under R-05. |
| **R-04 — option-specific acceptance coherence** | **OPEN** | D-05.3 C references nonexistent criterion 3C; D-05.4 B references nonexistent criterion 4B. Criterion 2A combines CORS, metrics, bootstrap, secrets, and inventory so mixed selections can conflict. |
| **R-05 — production matrix completeness** | **OPEN** | A matrix is now present, but it is not the complete current configuration inventory and lacks T03's variable-purpose-redaction detail. Email enablement is conditional on a nonexistent toggle, and the CLI row calls optional variables required. |
| **R-06 — concrete threshold/SLO catalog and approval gate** | **PARTIAL / OPEN** | Numeric thresholds, SLOs, windows, grace, hold-downs, and a full-approval gate now exist. Nevertheless T-02 names a nonexistent configured HTTP in-flight limit, T-09 lacks a defined queue source, T-10 cites aliases assigned the same value, and register Impact still permits raw implementation without full approval. |
| **R-07 — current/proposed health and no-T02 fallback** | **OPEN** | Current API/worker mappings and a fallback are now documented. The proposed worker Option B assigns both DEGRADED and UNHEALTHY to a required loop beyond the same T-03 staleness threshold, and zero-heartbeat behavior after startup grace is not defined consistently. |
| **R-08 — actual labels and sensitive log fields** | **CLOSED** | M6-OD-06 §5 preserves the real exact-status/lane/pool-state/loop labels, prohibits unbounded values, addresses current `client_ip` and raw-path logs, assigns `middleware.rs` ownership, and requires redaction tests. |
| **R-09 — correlation propagation and scope** | **OPEN** | The field catalog now distinguishes request IDs, event IDs, and timer cycle IDs. It still calls `outbox_event_id` an authoritative cross-service handle without defining how an API request learns or logs that ID, and default propagation is limited to paths that already carry correlation without naming one. |
| **R-10 — hard T05 predecessors** | **CLOSED** | M6-OD-07 §4 and §7 restore T03/T04/T06 plus migration-strategy inputs as hard prerequisites. Any early/reduced-dependency path now requires an explicit owner-approved T05 amendment and orchestrator synchronization. |
| **R-11 — worker-inclusive forward-only rollback** | **CLOSED** | M6-OD-07 §2.1 now requires a matched API/worker generation, one worker family, start/stop order, schema compatibility with no implicit down migration, outbox/email quarantine or proof, protected-data checks, queue-safe worker verification, and explicit NO-GO criteria. |
| **R-12 — identical reduced staging definition** | **PARTIAL / OPEN** | D-07.2 and the register now give the same reduced smoke list and exclude payment sandbox, Mailpit, migration, and rollback. However §6 item 3 again requires “Mailpit for email” without limiting it to the full option. |

## 3. Open findings requiring correction

### R-01 — P2: The existing worker metric inventory remains inaccurate as written

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §1 Existing series, workers row.
- **Observed:** `pizzora_worker_dispatched_total{lane}` and `pizzora_worker_dead_letter_marked_total{lane}` are jointly followed by “payment/refund/email/broadcast lanes,” implying that both metric families expose all four lanes.
- **Expected:** Existing series and label sets must be stated independently and exactly so the owner does not approve alerts or dashboards for nonexistent series.
- **Reproduction / missing evidence:** `rust/crates/pizzora-workers/src/metrics.rs:208-220` renders dispatched payment/refund/email/broadcast, but lines 222-230 render dead-letter only for email and broadcast.
- **Required correction:** Split the two inventory entries and their allowed lane sets: dispatched = payment/refund/email/broadcast; dead-letter-marked = email/broadcast. Recheck every §3 indicator against the corrected inventory.

### R-02 — P1: Worker/bootstrap implementation consequences exceed authoritative task scope and retain ambiguous shared ownership

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.2/D-05.3 and §5 item 1; `docs/roadmap/tasks/M6-OPS-T03.md` §4; `docs/roadmap/tasks/M6-OPS-T04.md` §4.
- **Observed:** The package assigns `pizzora-workers/src/http.rs`, `pizzora-workers/src/main.rs`, and `pizzora-auth/src/bootstrap.rs`, and calls worker files “co-owned with T04.” T03's implementation scope names API router/middleware/state and `pizzora-config`, not worker or auth files. T04 names worker metrics/http, not worker main or auth bootstrap. “Co-owned” does not establish the required single active writer per file.
- **Expected:** Listener and bootstrap coverage must have an explicit owner-approved task-scope amendment and an exclusive, serialized file-assignment path before implementation becomes `READY`.
- **Reproduction / missing evidence:** Current task scopes do not authorize the complete §5 file set, and no acceptance criterion requires those scopes to be amended. This is a scope/authorization gap even though the listener problem statement itself is now accurate.
- **Required correction:** Add an explicit T03/T04 scope-amendment and synchronization requirement for every added file, including worker main/http and auth bootstrap. Replace “co-owned” with orchestrator-assigned exclusive file ownership/serialization; do not allow implementation from the package alone.

### R-04 — P2: Option-specific acceptance is still internally inconsistent

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.1 through D-05.4 and §6 criteria 2-4.
- **Observed:** D-05.3 C points to criterion “3C,” which does not exist. D-05.4 B points to “4B,” also nonexistent. Criterion 2A requires no wildcard CORS, restricted metrics, bootstrap guard, fail-fast/redaction, and complete inventory as one bundle. A mixed owner selection such as CORS B + metrics A would both permit wildcard (2B) and forbid it (2A); bootstrap C similarly conflicts with 2A's guard.
- **Expected:** Every independent option in every area must have an existing, noncontradictory acceptance target, including mixed selections.
- **Reproduction / missing evidence:** The document contains the literal dangling 3C/4B references and no per-area acceptance matrix resolving mixed choices.
- **Required correction:** Use separate criteria such as CORS-A/B/C, metrics-A/B/C, bootstrap-A/B/C, secrets-A/B/C, and matrix approval, each with complete evidence. Ensure selecting any valid combination does not simultaneously require and forbid the same behavior.

### R-05 — P2: The “complete” production matrix is incomplete and partly inaccurate

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.5 and §6 criterion 4; `docs/roadmap/tasks/M6-OPS-T03.md` §3 requirement 5.
- **Observed:** The matrix omits current configuration needed to define the production posture, does not provide T03's required variable/purpose/redaction-status inventory, conditions SMTP on email being “enabled” without identifying an enablement setting, and labels all `OWNER_*` CLI variables required.
- **Expected:** A complete secret-free proposal must enumerate every current variable family and its purpose, production requirement, default, forbidden values, contradiction handling, and redaction treatment, with source-accurate optional/required semantics.
- **Reproduction / missing evidence:** Current `pizzora-config/src/lib.rs:63-277` includes, among others, `PIZZORA_ENV`, `PORT`, `SHUTDOWN_TIMEOUT_SECS`, `DATABASE_USER`, `DATABASE_PASSWORD`, pool/timeout settings, `REDIS_TIMEOUT_MS`, `JWT_ISSUER` and TTLs, `RAZORPAY_BASE_URL`, `TRUSTED_PROXY_IPS`, body/ws limits, and `RATE_LIMIT_ENABLED`; these are not fully represented. `storage.rs` also names `S3_ENDPOINT`, `S3_BUCKET`, `S3_REGION`, access/secret keys, and `S3_PUBLIC_URL`, not a complete variable-level row. No `EMAIL_ENABLED`/`SMTP_ENABLED` or HTTP in-flight limit was found. `pizzora-api/src/main.rs:96-106` gives OWNER_NAME/PHONE defaults and optional employee code, contradicting the matrix's blanket “Required” wording.
- **Required correction:** Produce the actual complete variable-level matrix with purpose and redaction status. Define whether production email is mandatory or introduce a separately decided enablement policy; define Razorpay endpoint and security/rate-limit/proxy/runtime settings. Correct CLI optional/default semantics and validate every row against current source.

### R-06 — P1: The threshold catalog and register still do not form an implementable full-approval gate

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §3 T-02/T-09/T-10 and §8/§11; `docs/roadmap/POST_M5_OWNER_DECISIONS.md` M6-OD-06 Impact.
- **Observed:** T-02 uses 80% of a “configured in-flight limit” that does not exist. T-09's reconciliation queue has no defined source/query. T-10 names high-water and stream-last gauges but its threshold uses unsequenced depth. The register says that without full catalog approval “T04 can still implement raw indicators,” directly contradicting the package's full-approval-before-implementation rule.
- **Expected:** Every proposed indicator must have an actual source and computable definition within the approved read-only scope, and the package/register must state one authorization rule.
- **Reproduction / missing evidence:** `pizzora-api/src/metrics.rs:16-49,88-94` has only an in-flight counter; `pizzora-config/src/lib.rs:63-277` defines no HTTP in-flight limit. No reconciliation-queue source is specified in the catalog. `pizzora-workers/src/metrics.rs:286-309` assigns the same `high_water` value to both `pizzora_realtime_high_water_seq` and `pizzora_stream_last_seq`, while the unsequenced count is a different value at lines 285 and 301-303. T04 §4 remains post-gate.
- **Required correction:** Define and scope an actual in-flight limit and its owner-selected value, or replace T-02 with a computable absolute/latency indicator. Specify T-09's table/status/age query. Rewrite T-10 around `pizzora_outbox_unsequenced_total` or define a real sequence-lag source. Change register Impact to say raw implementation also remains gated without full approval; align minimal-option approval with the “full catalog” requirement.

### R-07 — P2: Worker readiness still has conflicting state and startup outcomes

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §3 T-03 and §4 Worker `/health/worker`, startup/zero heartbeat, and no-T02 fallback.
- **Observed:** Option B proposes DEGRADED+200 for a stale required loop “per T-03” while a required loop “down beyond threshold” remains UNHEALTHY+503, but T-03 supplies the single staleness threshold used by both phrases. T-03 also calls zero last-beat “not an alert,” while §4 says it is not an alert only until grace expires; neither defines the required post-grace zero state unambiguously.
- **Expected:** Each observable condition must map to exactly one readiness/alert outcome, including no-T2 fallback and a process that never records its first heartbeat.
- **Reproduction / missing evidence:** There is no second hard-down threshold or state machine separating stale-degraded from down-unhealthy. The zero-heartbeat wording can be read as suppressing alerts forever or only during grace.
- **Required correction:** Define distinct stale/degraded and hard-down/unhealthy conditions (or choose one), with exact flag/age thresholds, HTTP/body results, and no-T02 loop weights. State explicitly whether zero last-beat after grace becomes stale/unhealthy/pages, and align T-03, §4, and acceptance tests.

### R-09 — P2: `outbox_event_id` is not yet an end-to-end cross-service correlation mechanism

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §6 field catalog, propagation boundaries, and named implementation surface.
- **Observed:** The package calls `outbox_event_id` authoritative for cross-service correlation but does not define how the API request that caused the row learns/logs that ID or maps it to `correlation_id`. Default request-ID propagation is allowed only where the existing write path already carries it, yet no such path is identified. API outbox-writing services are absent from the implementation surface.
- **Expected:** Either define an actual bounded request→outbox→worker mapping with named writers/tests, or explicitly limit the proposal to worker/event-scoped correlation and record the request-linkage gap rather than claiming cross-service consistency.
- **Reproduction / missing evidence:** `pizzora-db/src/outbox.rs:39-88` generates a new event ID at insertion. All three API insertion call sites (`services/checkout.rs:757-765,776-784` and `services/kitchen.rs:248-256`) discard the returned ID and their payloads contain no request `correlation_id`. API request logs contain `correlation_id`, not `outbox_event_id` (`middleware.rs:246-255`). The package names middleware and worker files, not these API writers.
- **Required correction:** Present a viable owner-selectable propagation contract: either add a safe bounded mapping through existing payload/log paths with the API writer files and compatibility tests explicitly scoped, or record request-to-worker correlation as an accepted limitation and restrict claims to `outbox_event_id`/cycle correlation inside workers. Keep any persisted-column alternative separately gated.

### R-12 — P2: Reduced staging still conflicts with an unqualified Mailpit requirement

- **Location:** `docs/roadmap/decisions/M6-OD-07_ISOLATED_STAGING.md` §2 D-07.2 versus §6 item 3 and §7 criterion 2.
- **Observed:** D-07.2 and the register now consistently exclude payment sandbox and Mailpit. Section 6 item 3 nevertheless lists “Mailpit for email” among boundaries enforced in evidence for an approved rehearsal without saying full option only. Criterion 2 qualifies Mailpit but leaves “sandbox payment provider only” to be interpreted alongside the reduced exclusion.
- **Expected:** Every implementation-consequence and acceptance statement must apply the same full-versus-reduced boundaries.
- **Reproduction / missing evidence:** The package simultaneously says reduced = no payment sandbox/no Mailpit and generic rehearsal evidence = Mailpit/sandbox boundaries. This did not exist in the aligned D-07.2/register text and prevents unconditional closure.
- **Required correction:** Qualify §6 item 3 as full-option-only for Mailpit and payment simulation, and state that the reduced option performs neither. Make §7 criterion 2 explicitly conditional: full uses Mailpit plus sandbox; reduced uses neither and records both gaps.

## 4. Authority and non-regression checks

- All three package headers and final sections remain **AWAITING OWNER**. Their scoped register summary rows also remain **AWAITING OWNER**.
- The packages still require separate scoped implementation assignments, independent review, and lifecycle evidence. No production cutover authorization is introduced; M6-OD-07 remains distinct from M6-OD-09.
- No package was observed granting database, staging, production, real-payment, real-email, migration, or task-`READY` authority. The remaining problems are coherence/completeness and task-scope alignment, not an owner approval fabricated by the reviewer.
- Original R-03, R-08, R-10, and R-11 closures were independently checked against the revised text and current contracts/source; no correction was accepted solely from the author's report.

## 5. Commands and document validation

All commands ran from `/workspace/pizzabi`. Source inspection was static only.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git branch --show-current`; `git rev-parse HEAD`; `git status --short`; `git worktree list --porcelain` | **PASSED (inspection):** repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115`; concurrent/untracked files and worktrees identified for preservation |
| Complete reads: original review, all three corrected packages, full register, T02/T03/T04/T05, roadmap state | **PASSED (inspection):** R-01 through R-12 each evaluated against revised full text and current task contracts |
| Current source/config inspection listed in §6 | **PASSED (static):** listener/bootstrap behavior, actual metric names/lanes/aliases, health mappings, in-flight counter, config variables, log fields, and all three API outbox insertion sites checked |
| Python direct config-variable comparison against D-05.5 | **PASSED (gap demonstration):** directly read variables absent verbatim included `PIZZORA_ENV`, `DATABASE_USER`, `DATABASE_PASSWORD`, `JWT_ISSUER`, `RAZORPAY_BASE_URL`, `TRUSTED_PROXY_IPS`, and detailed S3 fields; additional dynamically parsed settings were verified manually |
| `git diff -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED (scope inspection):** tracked diff is confined to M6-OD-05/06/07 background/options/impact/package entries; no unrelated tracked modification |
| `git diff --check -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED:** exit 0, no whitespace diagnostics |
| `git diff --no-index --check /dev/null <each corrected package>` | **PASSED for whitespace validation:** each returned expected difference status 1 with no whitespace diagnostics; no check error |
| Python relative-link check over the three packages and register | **PASSED:** 37 relative targets checked, 0 missing; external URLs not fetched |
| Python Markdown/newline/fence/table/trailing-whitespace check | **PASSED:** package line counts 117/163/94; all four scoped documents end with LF, no CRLF, zero fence delimiters, no table-column errors, no trailing whitespace |
| Targeted secret-pattern scan plus full manual read | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates in the three packages; register diff contains no secret values |
| `sha256sum <prior review and revised inputs>` | **PASSED (identity capture):** hashes recorded in §6; prior review unchanged and revised inputs unchanged during this re-review |
| Complete final re-read and Python structural check of this re-review | **PASSED:** one current verdict (**REJECT**), detailed open findings R-01/R-02/R-04/R-05/R-06/R-07/R-09/R-12 each contain location/observed/expected/reproduction-or-missing-evidence/required-correction fields, tables/trailing whitespace clean, fences balanced, final LF and no CRLF |
| Targeted secret-pattern scan of this re-review | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates |
| `git diff --no-index --check /dev/null docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW.md` | **PASSED for whitespace validation:** expected difference status 1 with no whitespace diagnostics or check error |
| Final `git status` and branch/HEAD check | **PASSED (scope inspection):** only this re-review was added by the reviewer; all pre-existing/concurrent paths preserved; no staging, commits, pushes, or remote operations |

No Markdown linter or application command was run; targeted document checks are not represented as application-test evidence.

## 6. Evidence identity and inspected sources

Revised-input SHA-256 values at this re-review:

```text
29cd5e4d37a212b147f168393a1e82d3635a04d400db9330ad4c0ed7780f7b33  M6-OD-05_SECURITY_CONFIGURATION.md
3d332f9e39d6952eb889fddfff586d8d7a47da58ef5be2b23a1e95a407a3cb30  M6-OD-06_OBSERVABILITY.md
409b7fad738fde0649f4b9b5e406d90a77ba018fcbf3e22541913bff3f18ef54  M6-OD-07_ISOLATED_STAGING.md
326383cb1da2c605e1a1fa220bc6c9c819949132c6b959b48bbbeab9ba6ba32c  POST_M5_OWNER_DECISIONS.md
```

Current source/contracts inspected as needed:

- `rust/crates/pizzora-config/src/lib.rs`, `storage.rs`, and `outbox_crypto.rs` for production variables/defaults and nonexistent email/in-flight toggles.
- `rust/crates/pizzora-api/src/metrics.rs`, `health.rs`, `middleware.rs`, `main.rs`, `services/checkout.rs`, and `services/kitchen.rs` for actual gauges, health behavior, in-flight tracking, sensitive fields, and outbox writers.
- `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`, and `main.rs` for exact lane sets, high-water aliases, heartbeat metrics, readiness, listener binding, and JSON production logging.
- `rust/crates/pizzora-db/src/outbox.rs` for event-ID generation and insertion inputs.
- `rust/crates/pizzora-auth/src/bootstrap.rs` for repeat-account mutation semantics.
- `docs/RUST_PORT_ARCHITECTURE.md` §9.3/§13, `NEXT_MILESTONE_DEPENDENCIES.md`, and the current M6-OPS task documents for rollback, hard predecessors, authorization, and implementation scope.

## 7. Files, scope, NOT EXECUTED items, and final state

- **File created by this reviewer:** `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW.md` only.
- **Other files modified by this reviewer:** none. The original review, corrected packages, register, task/status files, source, CI, pending M6-OD-04/12 files, and Android schema were not edited.
- **Scope deviations:** none.
- **Git mutations:** no staging, commits, pushes, branch/worktree changes, integration, or remote operations.
- **Application builds, formatting, Clippy, compilation, unit/integration/API tests, and ignored/live tests:** **NOT EXECUTED** — documentation-only decision-preparation re-review; no application change or test authorization applied. Inspected source/tests are not claimed as current passing evidence.
- **Database, Redis, staging, shared/production environment, migration, cleanup, payment, Mailpit/email, container build/publish, deployment, rollback, and CI execution:** **NOT EXECUTED** — prohibited/out of scope.
- **Owner disposition and roadmap/task synchronization:** **NOT EXECUTED** — outside reviewer authority. M6-OD-05/06/07 remain **AWAITING OWNER** and associated task states remain unchanged.
- **Final branch/HEAD and status:** reconfirmed after authoring as `rust-m4-auth` at `1887aa4c47bae1c31bd673167ceba26d8bf37115`; only the authorized re-review file was added by this reviewer, with all pre-existing and concurrent work preserved.

## 8. Required next gate

Correct open findings R-01, R-02, R-04, R-05, R-06, R-07, R-09, and R-12 without weakening the closed R-03/R-08/R-10/R-11 corrections. Preserve both review records and the revised-input history. Another independent re-review must verify the full corrected documents and current contracts before any owner disposition or implementation/staging/task-`READY` recommendation.
