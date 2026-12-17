# Post-M5 Owner Decision Register — Proposed M6-OPS (ALL DECISIONS AWAITING OWNER)

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` |
| Status | **Decision register.** M6-OD-02 and M6-OD-03 are **APPROVED WITH AMENDMENTS (owner, 2026-12-16)**; **M6-OD-13 and M6-OD-14 are APPROVED (owner, 2026-12-17)** — T01 implementation strategy only. All other entries remain AWAITING OWNER DECISION — nothing unapproved here is inferred or self-granted. |
| Precedence note | This register supports [M1-T08](tasks/M1-T08.md) (owner-decision umbrella) and [BLOCKED.md](BLOCKED.md); it does not replace them and edits no status records. |
| Companion documents | [NEXT_MILESTONE_PROPOSAL.md](NEXT_MILESTONE_PROPOSAL.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) · [NEXT_MILESTONE_DEPENDENCIES.md](NEXT_MILESTONE_DEPENDENCIES.md) · [POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) |

> **Recommendations are not authorization.** Silence, a passing test, a successful review, or the existence of code never converts any item below into an approved decision. Each decision takes effect only when the owner records it explicitly. Historical registers remain authoritative for past decisions: [M5_OWNER_DECISION_REGISTER.md](M5_OWNER_DECISION_REGISTER.md) and the decision index under `docs/roadmap/decisions/`.

## Decision summary

| ID | Topic | Blocks | Current status |
|---|---|---|---|
| M6-OD-01 | Broader M5 exit/owner acceptance | M6-OPS-T08 gate input | AWAITING OWNER |
| M6-OD-02 | M6-OPS milestone approval and roadmap registration | All M6-OPS tasks | **APPROVED WITH AMENDMENTS 2026-12-16** |
| M6-OD-03 | Per-task scope approval (T01–T08, incl. residual verification dimensions) | T02–T06 specifics | **APPROVED WITH AMENDMENTS 2026-12-16** |
| M6-OD-04 | Worker supervisor architecture (+ any lease-fencing migration) | M6-OPS-T02 implementation | AWAITING OWNER |
| M6-OD-05 | Security/config policy (CORS, `/metrics`, limits, bootstrap) | M6-OPS-T03 | AWAITING OWNER |
| M6-OD-06 | Observability thresholds and alert policy | M6-OPS-T04 | AWAITING OWNER |
| M6-OD-07 | Isolated staging environment authorization | M6-OPS-T05 | AWAITING OWNER |
| M6-OD-08 | UD-06 shared-environment evidence path (owner/DBA) | M6-OPS-T07; M1-T07 closure | AWAITING OWNER |
| M6-OD-09 | Cutover authorization boundary | M6-OPS-T08; any future execution milestone | AWAITING OWNER |
| M6-OD-10 | Committed-COD cancellation coupon contract | T06 excluded rows only | AWAITING OWNER |
| M6-OD-11 | Worker Expiry Phase 2 authorization | Excluded from M6-OPS; future scope | AWAITING OWNER |
| M6-OD-12 | M1-T03 prioritization / absorption into M6-OPS-T01 | M1-T03 status handling | AWAITING OWNER |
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

## M6-OD-04 — Worker supervisor architecture (+ any lease-fencing migration)

**Background.** Workers spawn four loops with drain but no restart/backoff/fencing policy ([POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) §3 rows 6–7). A supervisor contract is proposed in M6-OPS-T02; lease fencing would additionally require an additive migration beyond immutable `0001`–`0012`.

**Options.** (a) Approve the supervisor design direction (states, heartbeats, panic restart with backoff, required/optional policy, degraded readiness, drain, configurable dispatcher concurrency) and defer fencing; (b) approve including fencing **plus its separate additive migration authorization**; (c) decline — keep current runtime.

**Recommendation.** (a); treat fencing as its own decision only if multi-instance operation becomes a real requirement.

**Impact.** T02 implementation cannot start before this decision; the accepted single-consumer topology is preserved in all options.

## M6-OD-05 — Security/config policy (CORS, `/metrics`, limits, bootstrap)

**Background.** The router currently uses `allow_origin(Any)`; `/metrics` is a public route; bootstrap-owner and SMTP fail-fast coverage is not evidenced at policy level ([POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) §3 rows 10–11).

**Options.** (a) Approve explicit production CORS origins + restricted `/metrics` exposure + documented bootstrap policy (development posture may stay permissive); (b) approve partial policy; (c) keep current posture and record it as accepted risk.

**Recommendation.** (a), with the concrete origin list and `/metrics` restriction supplied by the owner at decision time.

**Impact.** Option (a) changes client-visible behavior for cross-origin callers; compatibility impact is part of the decision. Option (c) must be recorded explicitly to be legitimate.

## M6-OD-06 — Observability thresholds and alert policy

**Background.** No alert thresholds, dashboards, or worker depth indicators exist; M6-OPS-T04 proposes an indicator/threshold catalog.

**Options.** (a) Approve threshold catalog drafted by T04 (owner reviews before implementation); (b) supply owner-defined thresholds; (c) defer observability.

**Recommendation.** (a).

**Impact.** Without it, T04 can still implement raw indicators but no alerting; the T08 gate records the gap.

## M6-OD-07 — Isolated staging environment authorization

**Background.** T05 needs a separate, disposable, owner-authorized staging environment (own PostgreSQL/Redis/secrets, Mailpit, sandbox payments). No staging evidence exists today.

**Options.** (a) Authorize staging as described with an exclusive slot; (b) authorize a reduced rehearsal (build + smoke only, no payment sandbox); (c) decline staging.

**Recommendation.** (a) or (b); (c) leaves a permanent NO-GO input at the T08 gate.

**Impact.** Boundary: loopback/disposable where applicable, no production access, no real money, verified cleanup by exact identity.

## M6-OD-08 — UD-06 shared-environment evidence path (owner/DBA)

**Background.** UD-06 remains unattested ([M1-T07](tasks/M1-T07.md) BLOCKED; [BLOCKED.md](BLOCKED.md)). Agents cannot access shared environments; only the owner/DBA can attest.

**Options.** (a) Owner/DBA review the T07 attestation package and return evidence or an accepted declaration; (b) owner declares shared environments out of scope for cutover (recorded decision); (c) leave open.

**Recommendation.** (a) once T07's package exists.

**Impact.** Directly gates M1-T07 closure and is a T08 input; (c) forces a NO-GO recording.

## M6-OD-09 — Cutover authorization boundary

**Background.** Production execution is excluded from M6-OPS; T08 only assembles the gate. The owner must define what a future cutover authorization would cover (environment, data migration, DNS/traffic, rollback authority, freeze windows).

**Options.** (a) Define the boundary now so T08 can target it; (b) define it after T01–T07 complete; (c) decline any cutover path.

**Recommendation.** (b) — decide the boundary when the readiness package exists, but confirm now that execution stays owner-gated.

**Impact.** T08 remains BLOCKED until at least the boundary decision exists; M6-OPS itself performs no production action under every option.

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

## M6-OD-12 — M1-T03 prioritization / absorption into M6-OPS-T01

**Background.** [M1-T03](tasks/M1-T03.md) is the only remaining PLANNED roadmap task; its scope equals proposed M6-OPS-T01 (global OpenAPI/error/status completion).

**Options.** (a) Absorb M1-T03 into M6-OPS-T01 upon milestone approval, closing M1-T03 by reference when T01 completes; (b) keep M1-T03 separate and prioritize it immediately as a standalone task; (c) leave as is.

**Recommendation.** (a), to avoid duplicate scope; closure evidence produced by T01, status edit orchestrator-owned.

**Impact.** If (b), M1-T03 could be prioritized before any M6-OPS approval; that is the owner's call and not inferred from this proposal.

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
