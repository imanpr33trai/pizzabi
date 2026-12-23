# Post-M5 Owner Decision Register — Proposed M6-OPS

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` |
| Status | **Decision register.** M6-OD-02 and M6-OD-03 are **APPROVED WITH AMENDMENTS (owner, 2026-12-16)**; **M6-OD-13 and M6-OD-14 are APPROVED (owner, 2026-12-17)** — T01 implementation strategy only; **M6-OD-04 is APPROVED (owner, 2026-12-18)** — bounded supervisor architecture only, with implementation still separately assigned; **M6-OD-05 is a PARTIAL OWNER DECISION (owner, 2026-12-18; amended 2026-12-20)** — METRICS-A, BOOT-A, SEC-A, and the production configuration matrix (approved 2026-12-20 as proposed, verbatim values) are approved design policy, while CORS-A remains direction only with exact origins deferred and T03 remaining `PLANNED`; **M6-OD-06 is a PARTIAL OWNER DECISION (owner, 2026-12-19; same-date threshold-catalog amendment; 2026-12-20 SLO amendment)** — Expanded direction, Health Option A, client_ip hashing, worker/event/cycle correlation, threshold catalog T-01–T-10, and all four proposed SLOs (approved 2026-12-20 exactly as reviewed) are approved; T04 remains `PLANNED`; **M6-OD-07 is APPROVED (owner, 2026-12-20)** — Full isolated rehearsal/D-07.1 resource class only, for a future exclusive rehearsal slot, with T05 remaining `PLANNED` and no staging resource creation or execution now; **M6-OD-12 is APPROVED (owner, 2026-12-20)** — **Close by reference (Recommended)**: M1-T03 is closed by reference to accepted, integrated M6-OPS-T01 evidence at `8540b5d`, with M6-OPS counts unchanged; **M6-OD-08 is APPROVED (owner, 2026-12-21)** — the Owner/DBA review path (option a): T07 may prepare the attestation package and is `READY` for that documentation/evidence scope only, with owner/DBA evidence or an explicit accepted declaration still required before completion and M1-T07 remaining `BLOCKED`; **M6-OD-09 is APPROVED (owner, 2026-12-22)** — **Define boundary now**: a future cutover boundary targeting a fresh Rust-owned production DB (ENV-12/D9-04) subject to separate provisioning authorization, fresh empty schema via the sole migrator with no protected-data import without a separate authorized plan, a future explicit owner-approved DNS/traffic switch with rollback path, and an owner-approved rollback plan plus explicit maintenance/freeze window — defining the future boundary only, with T08 remaining `BLOCKED` and no production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment authorized now. All other entries remain AWAITING OWNER DECISION — nothing unapproved here is inferred or self-granted. |
| Precedence note | This register supports [M1-T08](tasks/M1-T08.md) (owner-decision umbrella) and [BLOCKED.md](BLOCKED.md); it does not replace them and edits no status records. |
| Companion documents | [NEXT_MILESTONE_PROPOSAL.md](NEXT_MILESTONE_PROPOSAL.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) · [NEXT_MILESTONE_DEPENDENCIES.md](NEXT_MILESTONE_DEPENDENCIES.md) · [POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) |

> **Recommendations are not authorization.** Silence, a passing test, a successful review, or the existence of code never converts any item below into an approved decision. Each decision takes effect only when the owner records it explicitly. Historical registers remain authoritative for past decisions: [M5_OWNER_DECISION_REGISTER.md](M5_OWNER_DECISION_REGISTER.md) and the decision index under `docs/roadmap/decisions/`.

## Decision summary

| ID | Topic | Blocks | Current status |
|---|---|---|---|
| M6-OD-01 | Broader M5 exit/owner acceptance | M6-OPS-T08 gate input | AWAITING OWNER |
| M6-OD-02 | M6-OPS milestone approval and roadmap registration | All M6-OPS tasks | **APPROVED WITH AMENDMENTS 2026-12-16** |
| M6-OD-03 | Per-task scope approval (T01–T08, incl. residual verification dimensions) | T02–T06 specifics | **APPROVED WITH AMENDMENTS 2026-12-16** |
| M6-OD-04 | Worker supervisor architecture (+ any lease-fencing migration) | M6-OPS-T02 implementation | **APPROVED 2026-12-18 (bounded supervisor; implementation separately assigned; no fencing/migration)** |
| M6-OD-05 | Security/config policy (CORS, `/metrics`, limits, bootstrap) | M6-OPS-T03 | **PARTIAL OWNER DECISION 2026-12-18, amended 2026-12-20** — production matrix APPROVED as proposed (verbatim values) alongside METRICS-A/BOOT-A/SEC-A design policy; CORS-A still direction only with origins deferred; T03 `PLANNED` |
| M6-OD-06 | Observability thresholds and alert policy | M6-OPS-T04 | **PARTIAL OWNER DECISION 2026-12-19 (same-date threshold-catalog amendment; 2026-12-20 SLO amendment)** — Expanded direction, Health Option A, client_ip hashing, worker/event/cycle correlation, T-01–T-10 threshold policy, and all four proposed SLOs approved exactly as reviewed; T04 `PLANNED` |
| M6-OD-07 | Isolated staging environment authorization | M6-OPS-T05 | **APPROVED 2026-12-20 (Full isolated rehearsal/D-07.1)** — authorized future exclusive rehearsal slot only; no resource creation/execution now; T05 `PLANNED` behind hard predecessors |
| M6-OD-08 | UD-06 shared-environment evidence path (owner/DBA) | M6-OPS-T07; M1-T07 closure | **APPROVED 2026-12-21 (OWNER/DBA REVIEW PATH — OPTION A)** — T07 `READY` strictly for attestation-package preparation (documentation/evidence only); owner/DBA evidence or an explicit accepted declaration remains required before completion; M1-T07 remains `BLOCKED` |
| M6-OD-09 | Cutover authorization boundary | M6-OPS-T08; any future execution milestone | **APPROVED 2026-12-22 (DEFINE BOUNDARY NOW)** — future cutover boundary defined: fresh Rust-owned production DB ENV-12/D9-04 subject to separate provisioning authorization, fresh empty schema via the sole migrator, no protected-data import without a separate authorized plan, future explicit owner-approved DNS/traffic switch with rollback path, owner-approved rollback plan and explicit maintenance/freeze window; boundary definition only, no production execution now; T08 remains `BLOCKED` |
| M6-OD-10 | Committed-COD cancellation coupon contract | T06 excluded rows only | AWAITING OWNER |
| M6-OD-11 | Worker Expiry Phase 2 authorization | Excluded from M6-OPS; future scope | AWAITING OWNER |
| M6-OD-12 | M1-T03 prioritization / absorption into M6-OPS-T01 | M1-T03 status handling | **APPROVED 2026-12-20 (CLOSE BY REFERENCE — RECOMMENDED)** — M1-T03 `COMPLETED` by reference to accepted, integrated M6-OPS-T01 evidence at `8540b5d`; no new implementation |
| M6-OD-13 | WebSocket contract representation | M6-OPS-T01 implementation | **APPROVED 2026-12-17 (W-C HYBRID)** |
| M6-OD-14 | OpenAPI implementation strategy/artifact scope | M6-OPS-T01 implementation | **APPROVED 2026-12-17 (in-place extension)** |

---

## M6-OD-01 — Broader M5 exit/owner acceptance

**Background.** The owner accepted M5 for exit at its 2026-12-14 **current scope**; the 2026-12-16 M5-T08 parent completion at `891748b` met parent criteria but does not broaden that acceptance ([BLOCKED.md](BLOCKED.md) BROADER-M5-EXIT-ACCEPTANCE).

**Options.** (a) Grant broader M5 exit acceptance at the consolidated evidence; (b) keep acceptance limited to the 2026-12-14 scope; (c) require additional evidence first.

**Recommendation.** (b) for now — let M6-OPS produce the readiness package first; broader acceptance then rides on the T08 gate.

**Impact.** Affects only the T08 gate's recorded input; blocks no M6-OPS planning task.

## M6-OD-02 — M6-OPS milestone approval and roadmap registration — **APPROVED WITH AMENDMENTS 2026-12-16**

**Background.** M6-OPS is proposed in [NEXT_MILESTONE_PROPOSAL.md](NEXT_MILESTONE_PROPOSAL.md) with eight tasks ([NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md)); it exists nowhere in [TASK_INDEX.md](TASK_INDEX.md) yet.

**Options.** (a) Approve M6-OPS as proposed; (b) approve a reduced/reshaped subset; (c) decline and keep the roadmap as is.

**Recommendation at request time.** (a), with per-task scope confirmed via M6-OD-03.

**Recorded decision (owner, 2026-12-16).** M6-OPS is **APPROVED WITH AMENDMENTS** as the next development milestone; milestone registration and roadmap updates are authorized; M5 completion and history are preserved. Amendments: all eight tasks are approved **as structure** while the orchestrator retains individual authorization/dependency gates; T01 and T06 may proceed to detailed requirements and implementation preparation; T02/T03/T04 require their architecture/policy decisions before implementation; T05 requires explicit isolated staging authorization; T07 remains blocked on UD-06 owner/DBA evidence; T08 remains blocked on explicit cutover-boundary approval. M6-OPS is distinct from production deployment authorization. Registration state: [M6-OPS](milestones/M6-OPS.md) and [TASK_INDEX.md](TASK_INDEX.md).

## M6-OD-03 — Per-task scope approval (T01–T08) — **APPROVED WITH AMENDMENTS 2026-12-16**

**Background.** Task definitions, complexities, and classifications are in the breakdown document; T06 in particular needs the owner to name which residual verification dimensions are in scope (order version, `order_status_history`, `audit_log` depth, others).

**Options.** (a) Approve all eight as defined; (b) approve with amendments (state which); (c) defer individual tasks.

**Recommendation at request time.** (a) with explicit confirmation that T06's residual scope lists the authorized dimensions row by row.

**Recorded decision (owner, 2026-12-16).** All eight tasks are approved **as structure with amendments**: [M6-OPS-T01](tasks/M6-OPS-T01.md) and [M6-OPS-T06](tasks/M6-OPS-T06.md) are `READY` for their authorized scopes only — T01: detailed requirements/specification and implementation preparation (exact acceptance criteria established in the task document; implementation not started; does not require M6-OD-12; M1-T03 closure/status remains a separate orchestrator/owner action after evidence); T06: residual payment/order/worker operational evidence matrix and implementation preparation only (no new test implementation in this registration; committed-COD behavior and Worker Phase 2 explicitly excluded; completed M5 evidence not reopened). T02–T05 remain `PLANNED` behind M6-OD-04/05/06/07; T07/T08 remain `BLOCKED` on M6-OD-08/09. No task other than T01/T06 is `READY`, and none may become `READY` until its authorization and prerequisites are satisfied.

## M6-OD-04 — Worker supervisor architecture (+ any lease-fencing migration) — **APPROVED (BOUNDED SUPERVISOR) 2026-12-18**

**Status: APPROVED (owner, 2026-12-18) for the recommended bounded supervisor architecture only. Prior AWAITING OWNER status, options, recommendation, and independently reviewed package content are preserved below as request-time history.**

**Background.** Workers spawn four loops with drain but no restart/backoff/fencing policy ([POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) §3 rows 6–7). A supervisor contract is proposed in M6-OPS-T02; lease fencing would additionally require an additive migration beyond immutable `0001`–`0012`.

**Options.** (a) Approve the supervisor design direction (states, heartbeats, panic restart with backoff, required/optional policy, degraded readiness, drain, configurable dispatcher concurrency) and defer fencing; (b) approve including fencing **plus its separate additive migration authorization**; (c) decline — keep current runtime.

**Recommendation.** (a); treat fencing as its own decision only if multi-instance operation becomes a real requirement.

**Impact.** T02 implementation cannot start before this decision; the accepted single-consumer topology is preserved in all options.

**Decision package (prepared 2026-12-17; independent final re-review ACCEPT 2026-12-18):** [M6-OD-04_WORKER_RELIABILITY.md](decisions/M6-OD-04_WORKER_RELIABILITY.md) — bounded supervisor lifecycle, concrete proposed-not-approved restart/backoff/storm policy, required/optional startup and terminal readiness, graceful drain with parent/child quiescence, duplicate-loop avoidance with explicit at-least-once external-effect limitations, configurable dispatcher concurrency through `pizzora-config`, and serialized T02/T04 shared-file ownership. Single-consumer topology is preserved; fencing, multi-instance operation, schema migration, Worker Phase 2, and committed-COD changes remain separately gated or excluded. The package was AWAITING OWNER at independent final review.

**Recorded decision (owner, 2026-12-18).** **M6-OD-04 APPROVED — recommended bounded supervisor architecture.** The owner selected **“Approve bounded supervisor (Recommended)”**. The approved design policy comprises the package's recommended lifecycle and `STARTING`/terminal readiness; third-consecutive-ordinary-error replacement after parent/child quiescence; backoff `2,4,8,16,32,64,128,256,300,300…` seconds with the five-start/60-second per-loop storm circuit and no automatic restart after `FATAL`; detection-only normal-operation hang handling; required sequencer/dispatcher and optional expiry/reconciler classification; structured drain with deadline abort-and-join to `FATAL`; `WORKER_DISPATCH_CONCURRENCY` default 4 and clamp `1..=16` through `pizzora-config`; and duplicate-loop avoidance with at-least-once external-effect limitations. Single-consumer topology is preserved. Fencing, multi-instance orchestration, schema migration, Worker Expiry Phase 2, committed-COD changes, and environment access are not approved. **T02 remains `PLANNED`** and requires a separate scoped implementation assignment, exact exclusive file ownership with serialized T02/T04 shared files, verification, and independent review.

## M6-OD-05 — Security/config policy (CORS, `/metrics`, limits, bootstrap) — **PARTIAL OWNER DECISION 2026-12-18 (amended 2026-12-20: production matrix approved)**

**Status: PARTIAL OWNER DECISION (owner, 2026-12-18; amended 2026-12-20), not full approval. The owner's 2026-12-20 amendment approved the complete proposed production configuration matrix as proposed, verbatim values; CORS-A remains direction only with exact origins deferred. Prior AWAITING OWNER status, options, recommendation, impact, independently reviewed package content, and the 2026-12-18 partial disposition are preserved below as request-time history.**

**Background.** The router currently uses `allow_origin(Any)`. Two unauthenticated metrics surfaces exist: the API `/metrics` route and the worker health server's `/metrics`, which binds `0.0.0.0:<WORKER_HEALTH_PORT>` (Dockerfile exposes both ports). Bootstrap currently resets password hash, full name, phone, verification, and active state and upserts active OWNER membership when the email already exists; the CLI has no persisted one-shot guard, and `BOOTSTRAP_OWNER_*` re-provisions on every start where set. Production-required configuration families include JWT, outbox encryption, and all three Razorpay values; SMTP/storage/Redis/migration defaults differ by environment. ([POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) §3 rows 10–11 plus current-source verification.)

**Options.** (a) Approve explicit production CORS origins + restricted exposure on **both** metrics listeners + one-shot bootstrap provisioning with a repeat-invocation guard (development posture may stay permissive); (b) approve partial policy; (c) keep current posture and record it as accepted risk — **which also requires the T03 §6 criterion 1 contract amendment and the observability/T08 limitation entry**.

**Recommendation.** (a), with the concrete origin list and the exposure mechanism for both listeners supplied by the owner at decision time.

**Impact.** Option (a) changes client-visible behavior for cross-origin callers; compatibility impact is part of the decision. Option (c) must be recorded explicitly to be legitimate and requires the T03 contract amendment; acceptance is evaluated independently per area (CORS-A/B/C, METRICS-A/B/C, BOOT-A/B/C, SEC-A/B, MATRIX), so any mixed selection is coherent. Any implementation touching `pizzora-workers/src/http.rs`, `pizzora-workers/src/main.rs`, or `pizzora-auth/src/bootstrap.rs` additionally requires an explicit owner-approved T03/T04 scope amendment and orchestrator-assigned exclusive serialized file ownership — never "co-owned".

**Decision package (prepared 2026-12-17; independent final re-review ACCEPT 2026-12-18):** [M6-OD-05_SECURITY_CONFIGURATION.md](decisions/M6-OD-05_SECURITY_CONFIGURATION.md) — options, trade-offs, recommendation, and independent per-area option-specific acceptance IDs for CORS origins/credentials, API **and worker** `/metrics` exposure, one-shot bootstrap provisioning with current repeat-mutation semantics documented and enforceable repeat tests, secret validation with redaction statuses, and the complete variable-level secret-free proposed production configuration matrix (purpose/default/proposed requirement/forbidden values/contradiction handling/redaction) including runtime, security, payment, proxy, body, WS, rate-limit, JWT, database, Redis, SMTP, storage, outbox, and CLI-optional `OWNER_*` semantics. Request-time status: **AWAITING OWNER**; the 2026-12-18 partial disposition superseded only that status, and the owner's 2026-12-20 amendment later approved the package's proposed production configuration matrix as proposed, verbatim values (recorded amendment below); the package's other unapproved details remain unchanged as history.

**Recorded partial disposition (owner, 2026-12-18).** **M6-OD-05 is a PARTIAL OWNER DECISION, not full APPROVED.** **CORS-A is selected as direction only**: the exact origin list is **DEFERRED**, no exact origin or empty allowlist is approved, and the CORS area remains gated. **METRICS-A is selected as approved design policy only**: both the API and worker `/metrics` listeners must use private/loopback binding; exact deployment/listener topology will be scoped later with M6-OD-07, and before any T03 implementation or `READY` transition the required owner-approved T03/T04 scope amendment and orchestrator-assigned exclusive serialized ownership of worker `http.rs`/`main.rs` must be in place. **BOOT-A is selected as approved design policy**: a guarded one-shot CLI with production `BOOTSTRAP_OWNER_*` fail-fast behavior, a fresh database or explicit recovery path, existing-email refusal outside recovery, credential cleanup, and repeat-invocation tests. **SEC-A is selected as approved design policy**: fail-fast validation and redaction across all production-required configuration families. **MATRIX is direction only**: no row or value is approved, and a later explicit matrix approval is required. **T03 remains `PLANNED`**; its full implementation gate still requires exact CORS origins and explicit matrix approval, plus a separate scoped implementation assignment and all required scope/ownership amendments. This disposition authorizes no implementation, environment access, or production-readiness claim.

**Recorded amendment (owner, 2026-12-20).** **The M6-OD-05 production configuration matrix is APPROVED as proposed, with the package's variable-level values approved verbatim and unchanged** (runtime, security, payment, proxy, body, WS, rate-limit, JWT, database, Redis, SMTP, storage, outbox, and CLI-optional `OWNER_*` semantics, with purpose/default/proposed requirement/forbidden values/contradiction handling/redaction exactly as reviewed in the [package](decisions/M6-OD-05_SECURITY_CONFIGURATION.md)). The combined approved design policies are therefore: **METRICS-A** private/loopback binding for both the API and worker `/metrics` listeners; **BOOT-A** guarded one-shot CLI with production `BOOTSTRAP_OWNER_*` fail-fast behavior, a fresh database or explicit recovery path, existing-email refusal outside recovery, credential cleanup, and repeat-invocation tests; **SEC-A** fail-fast validation and redaction across all production-required configuration families; and the approved **MATRIX**. **CORS-A remains DIRECTION ONLY**: the exact origin list is still **DEFERRED**, and no allowlist or domain is approved. **M6-OD-05 therefore remains a PARTIAL OWNER DECISION, not full approval, because the exact CORS origins are unresolved.** **T03 remains `PLANNED`**; implementation or `READY` still requires the exact CORS-origin decision, a separate scoped implementation assignment, the required owner-approved T03/T04 scope amendment, orchestrator-assigned exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs`, verification, and independent review. This amendment authorizes no implementation, environment, migration, payment, email, or production operation, and no production-readiness claim.

## M6-OD-06 — Observability thresholds and alert policy — **PARTIAL OWNER DECISION 2026-12-19 (same-date threshold-catalog amendment; 2026-12-20 SLO amendment)**

**Status: PARTIAL OWNER DECISION (owner, 2026-12-19; SLOs amended 2026-12-20). The owner amended the same-date partial/direction-only decision to approve the T-01–T-10 threshold catalog, and further amended it on 2026-12-20 to approve all four proposed SLOs exactly as reviewed. The selected design policy is now complete: Expanded direction, Health Option A, client_ip hashing, worker/event/cycle correlation, the threshold catalog, and all four SLOs are approved; this is not implementation authorization. Prior AWAITING OWNER status, options, recommendation, impact, independently reviewed package content, the earlier partial/direction-only disposition, and the threshold-catalog amendment are preserved below as history.**

**Background.** API and workers already expose outbox pending/dead-letter/unsequenced gauges, refunds pending (and failed on workers), high-water and last-sequence gauges, pool-state series, and per-loop health/heartbeat metrics. The gaps are **derived age/growth/rate indicators**, owner-approved alert thresholds/SLOs, dashboards, health/readiness semantic mapping (including degraded-readiness and startup-grace behavior), correlation-field consistency across services, and log-field sensitive-data policy (current `client_ip` and raw request paths). M6-OPS-T04 proposes an indicator/threshold catalog.

**Options.** (a) Approve the **full selected** indicator-and-threshold catalog in the decision package before any implementation **including raw indicators** (a direction-only approval leaves T04 `PLANNED` and requires a later threshold decision); (b) supply owner-defined thresholds instead; (c) defer observability.

**Recommendation.** (a).

**Impact.** Without the full selected catalog approval, **no T04 implementation is authorized, including raw indicators**; the T08 gate records the gap. The minimal option's indicator subset likewise requires owner approval before implementation.

**Decision package (prepared 2026-12-17; independent final re-review ACCEPT 2026-12-18):** [M6-OD-06_OBSERVABILITY.md](decisions/M6-OD-06_OBSERVABILITY.md) — minimal versus expanded observability options against the actual existing series with the split lane sets (dispatched payment/refund/email/broadcast; dead-letter-marked email/broadcast only), concrete proposed-not-approved threshold/SLO catalog with computable sources (**mean** latency from the existing duration sum and request-count series with ratio-of-rates aggregation and no percentile claim, refunds-table reconciliation-age query, `pizzora_outbox_unsequenced_total`), distinct stale/degraded and hard-down/unhealthy readiness thresholds with explicit post-grace zero-heartbeat outcome and no-T02 equal weights, cardinality/sensitive-data reconciliation for existing labels and current `client_ip`/raw-path logs, and a default limited to worker/event/cycle correlation with the request-linkage gap recorded (optional owner-selected propagation contract with named API writers and scoped tests; persisted columns separately gated). Request-time status: **AWAITING OWNER**; the partial/direction-only disposition, the later same-date threshold-catalog amendment, and the owner's 2026-12-20 SLO amendment below supersede only that status, not the package's unapproved details.

**Historical partial/direction-only disposition (owner, 2026-12-19; retained before the later same-date threshold amendment below).** **M6-OD-06 is a PARTIAL/DIRECTION-ONLY OWNER DECISION, not full APPROVED.** **Expanded observability / D-06.2 is selected as direction only**: no implementation, deployed dashboard, alert deployment, or external platform adoption is authorized. **The T-01–T-10 catalog and proposed SLOs are direction only**: no numeric threshold, window, grace, hold-down, escalation, or SLO is approved, and a later explicit full selected catalog/SLO approval is required. **Health / Option A — keep current worker behavior — is selected as the current-behavior direction**: the existing `HEALTHY`/`UNHEALTHY` mapping is the selected behavior with no response-shape compatibility change; the package's proposed Option B and no-T02 fallback remain request-time history, and this selection does not imply M6-OD-04 implementation. **Sensitive-log policy is selected as approved design policy only**: `client_ip` hashing is the selected direction, raw paths are to be replaced by route template or unmatched, and redaction tests are required at implementation. **Correlation is selected as approved design policy only**: the worker/event/cycle default is the selected direction; the API request-to-outbox-to-worker linkage remains a recorded gap, and the optional end-to-end design and persisted columns remain unselected and separately gated. **T04 remains `PLANNED`**; any implementation or `READY` transition still requires the later full selected catalog/SLO approval, a separate scoped implementation assignment, exact exclusive/serialized file ownership including shared worker files with T02, and required review before implementation. This disposition authorizes no implementation, environment access, or production-readiness claim.

**Recorded threshold-catalog amendment (owner, 2026-12-19).** The owner amended the same-date partial/direction-only disposition to approve **T-01 through T-10 exactly as in the reviewed package**, including the proposed indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation, as **threshold policy**. **Proposed SLO values remain OPEN: no SLO is approved.** This unresolved SLO status is recorded as an **explicit T08 limitation** and remains subject to a later optional owner decision. The overall decision remains **M6-OD-06 PARTIAL OWNER DECISION**: Expanded observability/D-06.2 direction, Health Option A/current behavior, `client_ip` hashing/raw-path replacement, worker/event/cycle correlation, and the T-01–T-10 threshold catalog are approved; SLOs remain unresolved. No implementation, deployed dashboard, alert deployment, external platform adoption, schema change, or environment access is authorized. **T04 remains `PLANNED`**; any T04 implementation still requires a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, verification, and independent review. This amendment authorizes no production-readiness claim.

**Recorded SLO amendment (owner, 2026-12-20).** **All four proposed SLOs are APPROVED as policy exactly as reviewed**: API availability **99.5% monthly**; API mean request duration **<2s on read routes**; worker cycle success **>99% per loop per day**; and outbox pending oldest-age **<15m at steady state**. With this amendment, the overall M6-OD-06 selected design policy is **complete**: Expanded observability/D-06.2 direction, Health Option A/current behavior, `client_ip` hashing with raw paths replaced by route template or unmatched, worker/event/cycle correlation, the T-01–T-10 threshold catalog, and all four SLOs are approved. The earlier "SLO values remain OPEN" status is superseded by this approval and is retained above as history. **This is not implementation authorization**: no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized. **T04 remains `PLANNED`**; any T04 implementation still requires a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, the established metrics exposure policy, verification, and independent review. This amendment authorizes no production-readiness claim.

## M6-OD-07 — Isolated staging environment authorization — **APPROVED (FULL ISOLATED REHEARSAL / D-07.1) 2026-12-20**

**Status: APPROVED (owner, 2026-12-20) for the Full isolated rehearsal / D-07.1 resource class only, for a future exclusive rehearsal slot. No staging resource creation or execution is authorized now, T05 remains `PLANNED`, and hard predecessors remain mandatory. Prior AWAITING OWNER status, options, recommendation, impact, and independently reviewed package content are preserved below as request-time history.**

**Background.** T05 needs a separate, disposable, owner-authorized staging environment (own PostgreSQL/Redis/secrets, Mailpit, sandbox payments). No staging evidence exists today. Hard predecessors are the T03 config inventory, T04 indicators, the T06 evidence matrix, and migration-strategy input for T07; a rollback drill must be worker-inclusive and matched-generation with forward-only schema handling and outbox/email compatibility or quarantine (architecture §9.3/§13).

**Options.** (a) Authorize full staging as described with an exclusive slot; (b) authorize a **reduced rehearsal — build + smoke only (health endpoints, auth flow (non-payment), catalog read paths, worker loop activity, metrics scrape), no payment sandbox and no Mailpit**, with untested payment/email limitations and no migration or rollback rehearsal recorded as T08 limitations; (c) decline staging.

**Recommendation.** (a) or (b); (c) leaves a permanent NO-GO input at the T08 gate.

**Impact.** Boundary: loopback/disposable where applicable, no production access, no real money, verified cleanup by exact identity. Hard predecessors are not weakened; any reduced-dependency path requires a separate owner-approved T05 dependency amendment, not an automatic fallback.

**Decision package (prepared 2026-12-17; independent final re-review ACCEPT 2026-12-18):** [M6-OD-07_ISOLATED_STAGING.md](decisions/M6-OD-07_ISOLATED_STAGING.md) — full versus reduced isolated rehearsal options with one identical reduced definition (build + smoke only, no payment sandbox, no Mailpit), separate disposable staging PostgreSQL/Redis/secrets, sandbox payment provider and Mailpit qualified **full-option-only everywhere** (the reduced option uses neither and records both gaps), migration rehearsal on a fresh staging database, exact-HEAD provenance capture, worker-inclusive matched-generation rollback with forward-only schema handling, outbox/email quarantine or compatibility proof and explicit NO-GO criteria, and hard T03/T04/T06 predecessors preserved with any reduced-dependency alternative requiring a separate owner-approved T05 amendment. Request-time status: **AWAITING OWNER**; the approved decision below supersedes only that status, not the package's unapproved details.

**Recorded decision (owner, 2026-12-20).** **M6-OD-07 APPROVED — Full isolated rehearsal / D-07.1.** The approved resource class comprises separate disposable staging PostgreSQL/Redis/secrets, Mailpit, and a sandbox payment provider only; fresh migration rehearsal; exact-HEAD provenance; full smoke checks; worker-inclusive matched-generation rollback; exact-identity cleanup; and rehearsal evidence. The selected isolated/disposable/private resource class is authorized now **for a future exclusive rehearsal slot only**; no resource creation or execution is authorized by this decision. A later scoped assignment must name the exact resources, preflight and cleanup, ownership, and exclusive slot. Hard predecessors remain mandatory before staging execution or T05 `READY`: the approved T03 config inventory, approved T04 indicators/implementation outputs, the completed T06 matrix, and migration-strategy input for T07. **T05 remains `PLANNED`**; its execution also requires a separate scoped implementation assignment, an exclusive slot, and independent review. Staging remains distinct from M6-OD-09 production cutover. This approval authorizes no production or shared environment, real money/live payment provider/real email, protected-data import, second worker family, implicit down migration, CI change, Worker Expiry Phase 2, committed-COD work, or production-readiness claim.

## M6-OD-08 — UD-06 shared-environment evidence path (owner/DBA) — **APPROVED (OWNER/DBA REVIEW PATH — OPTION A) 2026-12-21**

**Background.** UD-06 remains unattested ([M1-T07](tasks/M1-T07.md) BLOCKED; [BLOCKED.md](BLOCKED.md)). Agents cannot access shared environments; only the owner/DBA can attest.

**Options.** (a) Owner/DBA review the T07 attestation package and return evidence or an accepted declaration; (b) owner declares shared environments out of scope for cutover (recorded decision); (c) leave open.

**Recommendation.** (a) once T07's package exists.

**Impact.** Directly gates M1-T07 closure and is a T08 input; (c) forces a NO-GO recording.

**Recorded decision (owner, 2026-12-21).** **M6-OD-08 is APPROVED for the Owner/DBA review path (option a).** [M6-OPS-T07](tasks/M6-OPS-T07.md) transitioned from `BLOCKED` to **`READY` strictly for documentation/evidence-package preparation**: T07 may compile the attestation request package (lineage `0001`–`0012`, the environments in question, and a concrete evidence checklist) and deliver it to the owner/DBA, who will return evidence or an explicit accepted declaration. **T07 cannot complete until the owner/DBA evidence or accepted declaration is returned and the package passes independent review.** No shared-environment access, migration, code, or environment work of any kind is authorized: agents never access shared environments, and the attestation itself remains producible only by the owner/DBA. **[M1-T07](tasks/M1-T07.md) remains `BLOCKED`**; no closure, shared access, migration, or production work is authorized for it. [M6-OPS-T08](tasks/M6-OPS-T08.md) remains `BLOCKED` on M6-OD-09. Decision package: [M6-OD-08_UD06_EVIDENCE_PATH.md](decisions/M6-OD-08_UD06_EVIDENCE_PATH.md). The prior AWAITING OWNER status and the options, recommendation, and impact above are preserved as request-time history.

## M6-OD-09 — Cutover authorization boundary — **APPROVED (DEFINE BOUNDARY NOW) 2026-12-22**

**Background.** Production execution is excluded from M6-OPS; T08 only assembles the gate. The owner must define what a future cutover authorization would cover (environment, data migration, DNS/traffic, rollback authority, freeze windows).

**Options.** (a) Define the boundary now so T08 can target it; (b) define it after T01–T07 complete; (c) decline any cutover path.

**Recommendation.** (b) — decide the boundary when the readiness package exists, but confirm now that execution stays owner-gated.

**Impact.** T08 remains BLOCKED until at least the boundary decision exists; M6-OPS itself performs no production action under every option.

**Recorded decision (owner, 2026-12-22).** **M6-OD-09 is APPROVED for "Define boundary now" (option a).** The future cutover boundary is defined as: a target **fresh Rust-owned production DB (ENV-12/D9-04)** subject to separate provisioning authorization; a **fresh empty schema created via the sole migrator**, with **no protected-data import** absent a separate authorized plan; a future **explicit owner-approved DNS/traffic switch with rollback path**; and an **owner-approved rollback plan plus explicit maintenance/freeze window**. **This defines a future boundary only and authorizes NO production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment now.** [M6-OPS-T08](tasks/M6-OPS-T08.md) **remains `BLOCKED`**: the boundary is now one defined input, but T08 still requires the full input set — T01–T07 outputs/evidence, the T05 staging rehearsal when executed, the T07 UD-06 owner/DBA returns, and separate future cutover authorization/go-no-go. Decision package: [M6-OD-09_CUTOVER_BOUNDARY.md](decisions/M6-OD-09_CUTOVER_BOUNDARY.md). The prior AWAITING OWNER status and the options, recommendation, and impact above are preserved as request-time history.

## M6-OD-10 — Committed-COD cancellation coupon contract

**Background.** Current behavior keeps an already-committed coupon redeemed after committed-COD cancellation; whether that is final is an open business decision ([BLOCKED.md](BLOCKED.md) COMMITTED-COD-COUPON-TREATMENT).

**Options.** (a) Accept current behavior as the final contract (documentation only); (b) require a behavior change via a separately scoped contract amendment; (c) leave open.

**Recommendation.** Owner's business call; either way, no M6-OPS task changes this behavior, and T06 records it as an excluded row.

**Impact.** Any change path requires its own scope, tests, review, and compatibility/rollback analysis.

## M6-OD-11 — Worker Expiry Phase 2 authorization

**Background.** D-02 closed worker expiry at Phase 1 scope; Phase 2 and contention/paging are not authorized, and the bounded CPN-05/SLOT-04 work does not reopen them.

**Options.** (a) Keep Phase 2 unauthorized; (b) authorize a bounded Phase 2 scope as a separate future task; (c) fold selected dimensions into T06 scope under M6-OD-03.

**Recommendation.** Keep unauthorized for M6-OPS (default (a)); revisit only with concrete regression or business need.

**Impact.** If (c), only the explicitly listed dimensions enter T06; Phase 2 itself still needs its own record.

## M6-OD-12 — M1-T03 prioritization / absorption into M6-OPS-T01 — **APPROVED (CLOSE BY REFERENCE — RECOMMENDED) 2026-12-20**

**Status: APPROVED (owner, 2026-12-20) for **Close by reference (Recommended)**. M1-T03 transitions from `PLANNED` to `COMPLETED` by reference to accepted, integrated M6-OPS-T01 evidence at `8540b5d`. This is a documentation/status disposition only: no new implementation, route, DTO, schema, test, migration, or environment execution is authorized. Prior AWAITING OWNER status, options, recommendation, impact, and independently reviewed package content are preserved below as request-time history.**

**Background.** [M1-T03](tasks/M1-T03.md) is the only remaining PLANNED roadmap task; its scope equals proposed M6-OPS-T01 (global OpenAPI/error/status completion).

**Options.** (a) Absorb M1-T03 into M6-OPS-T01 upon milestone approval, closing M1-T03 by reference when T01 completes; (b) keep M1-T03 separate and prioritize it immediately as a standalone task; (c) leave as is.

**Recommendation.** (a), to avoid duplicate scope; closure evidence produced by T01, status edit orchestrator-owned.

**Impact.** If (b), M1-T03 could be prioritized before any M6-OPS approval; that is the owner's call and not inferred from this proposal.

**Decision package (prepared 2026-12-17; independent final re-review ACCEPT 2026-12-18):** [M6-OD-12_M1_T03_CLOSURE_OPTIONS.md](decisions/M6-OD-12_M1_T03_CLOSURE_OPTIONS.md) — original M1-T03 acceptance criteria, exact T01 evidence from the 79-path/99-operation preparation baseline to the four added operations and final 82-path/103-operation parity, explicit operational error-envelope exceptions, and separate close-by-reference, standalone-prioritization, and leave-open options. Close-by-reference is recommended only after explicit owner acceptance; M1-T03 remains PLANNED and no automatic closure or new implementation is authorized. Request-time status: **AWAITING OWNER**; the approved disposition below supersedes only that status, not the package's unapproved details.

**Recorded decision (owner, 2026-12-20).** **M6-OD-12 APPROVED — Close by reference (Recommended).** M1-T03 transitions from `PLANNED` to `COMPLETED` by reference to the accepted, integrated **M6-OPS-T01** evidence at `8540b5ddca7054eb3968d2197871821687489a38` (`feat(api): complete global OpenAPI contract`). The closure evidence comprises the T01 implementation commit, the [T01 implementation report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), the independent review **ACCEPT** ([review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)), the [M1-T03 closure-evidence note](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md), the [W-C WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md), and the [M6-OD-12 package](decisions/M6-OD-12_M1_T03_CLOSURE_OPTIONS.md). Operational error-envelope exceptions and the hermetic workspace's **135 ignored tests** are retained as limitations: the ignored tests were not executed and were not passing. This is a documentation/status sync only: no new implementation, route, DTO, schema, test, migration, or environment execution is authorized, and no production-readiness claim is made. M6-OPS remains **2/8 completed**, while M1 becomes **8/11 completed with 0 planned**. Other decisions and task statuses are unchanged; M6-OD-08/09/10/11 remain unaffected.

## M6-OD-13 — WebSocket contract representation — **APPROVED (W-C HYBRID) 2026-12-17**

**Status: APPROVED (owner, 2026-12-17). Prior AWAITING OWNER status, options, and recommendation are preserved below as request-time history.**

**Background.** [M6-OPS-T01](tasks/M6-OPS-T01.md) preparation is complete and independently accepted. It records the implemented `/ws/v1/events` behavior—ticket-or-bearer auth, `since_seq` replay, `WsEventsFrame` envelope, heartbeat session revalidation, bounded replay paging, and close/resume semantics—but OpenAPI 3.1 does not natively model bidirectional WebSocket exchange. The preparation report presents three representations and leaves the choice to the owner.

**Options.**
- **W-A:** document WebSocket behavior as an OpenAPI 3.1 descriptive extension (for example `x-pizzora-websocket`) on the GET operation. *This is the preparation report's recommendation, not an owner decision.*
- **W-B:** add a supplementary, separately reviewed WebSocket contract document.
- **W-C:** hybrid: a concise OpenAPI extension plus a detailed supplementary artifact.

**Recommendation.** W-A if a single machine-readable contract artifact is preferred; W-C if richer human-oriented lifecycle documentation is also desired. W-B alone is not recommended by the preparation report. The owner must select one; the recommendation does not select it.

**Recorded decision (owner, 2026-12-17).** **M6-OD-13 APPROVED — W-C HYBRID**: OpenAPI 3.1 descriptive extensions for discoverability, a supplementary WebSocket contract document for detailed protocol behavior, and consistent references between the two artifacts. This approval covers T01 implementation strategy only: no unrelated API behavior changes, no unauthorized route changes, no production/shared-environment operations, no schema changes, no unrelated refactoring, and no implementation without a separate explicit task assignment. Independent review and the full verification lifecycle remain mandatory.

**Impact.** Until the owner records a choice, T01 implementation cannot start. The selected form also determines the future contract artifact, its validation approach, and part of the hermetic parity test. No runtime behavior or endpoint is changed by the choice itself.

## M6-OD-14 — OpenAPI implementation strategy/artifact scope — **APPROVED (IN-PLACE EXTENSION) 2026-12-17**

**Status: APPROVED (owner, 2026-12-17). Prior AWAITING OWNER status, options, and recommendation are preserved below as request-time history.**

**Background.** T01 preparation recommends extending `rust/crates/pizzora-api/src/openapi.rs` in place while preserving `build_openapi_document(&str) -> serde_json::Value`, but also identifies generator-based and supplementary-only alternatives. It does not authorize implementation or infer approval.

**Options.** The owner should explicitly confirm:
- in-place `openapi.rs` extension versus a generator-based approach;
- whether internal helpers/refactoring within `openapi.rs` are permitted while preserving the public function signature and emitted contract semantics;
- artifact locations/naming for any WebSocket or implementation evidence documents;
- the corresponding scope boundaries for the future implementation assignment.

**Recommendation.** In-place extension with internal `openapi.rs` helpers, as recommended by the preparation report, is the preparation-only recommendation. It is not authorization and does not bind the owner.

**Recorded decision (owner, 2026-12-17).** **M6-OD-14 APPROVED — IN-PLACE EXTENSION**: extend the existing `rust/crates/pizzora-api/src/openapi.rs`; permit bounded internal refactoring only when necessary for correctness/maintainability; do not introduce a generator unless the implementor presents concrete technical evidence that the existing approach cannot satisfy requirements; document artifact locations/ownership; preserve existing route/operation behavior; implement parity verification against the accepted **82-route and 103-operation** baseline. This approval covers T01 implementation strategy only: no unrelated API behavior changes, no unauthorized route changes, no production/shared-environment operations, no schema changes, no unrelated refactoring, and no implementation without a separate explicit task assignment. Independent review and the full verification lifecycle remain mandatory.

**Impact.** This decision gates T01 implementation together with M6-OD-13. It determines whether source changes are limited to `openapi.rs`, whether a dependency/manifest change is possible, which artifacts are owned, and how compatibility/no-behavior-change review is performed. A separate scoped implementation assignment and independent review remain required in every option.

---

## Register rules

1. A decision takes effect only via an explicit owner record; agents never mark any item here approved.
2. When a decision lands, the orchestrator updates the affected task documents and index **with evidence**, preserving history; entries here are then annotated with the decision pointer, not erased.
3. New decisions discovered during M6-OPS work are appended here rather than resolved by inference.
4. No decision in this register, alone or combined, authorizes: production execution, Ktor retirement, live money movement, shared-environment access, or Worker Phase 2 — each of those stays behind its own explicit owner authorization.
