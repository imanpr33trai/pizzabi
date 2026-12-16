# Next Milestone Proposal — M6-OPS (PROPOSED, awaiting owner approval)

| Field | Value |
|---|---|
| Date | 2026-12-16 |
| Baseline | Branch `rust-m4-auth`, HEAD `ada8dd348a8445218a58b0e948cea3336905bfe1` |
| Status | **APPROVED WITH AMENDMENTS 2026-12-16** (owner decisions M6-OD-02/M6-OD-03): adopted as the next development milestone with the orchestrator retaining individual task gates. The proposal content below is preserved as the original recommendation record; the authoritative task specifications are [tasks/M6-OPS-T01.md](tasks/M6-OPS-T01.md)–[tasks/M6-OPS-T08.md](tasks/M6-OPS-T08.md) and [milestones/M6-OPS.md](milestones/M6-OPS.md). |
| Recommendation | Adopt **M6-OPS — Rust Production Readiness and Controlled Cutover Preparation** as the next milestone, with all eight tasks classified `PLANNED` (T01–T06) or `BLOCKED` (T07–T08). |
| Companion documents | [POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) · [NEXT_MILESTONE_DEPENDENCIES.md](NEXT_MILESTONE_DEPENDENCIES.md) · [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md) |

> **Recommendations are not authorization.** Nothing in this proposal approves scope, architecture, migrations, environments, or any execution. Every proposed task starts only after the owner records the corresponding decision in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md). No proposed task may be classified `READY` by this document.
>
> **2026-12-16 amendment record.** The owner approved M6-OPS with amendments on 2026-12-16 (M6-OD-02/M6-OD-03). The direction recommendation above was accepted as the milestone's basis; the amendment retains individual orchestrator gates, makes only T01/T06 `READY` for their authorized preparation scopes, keeps T02–T05 `PLANNED` behind gates and T07/T08 `BLOCKED`, and preserves this document's original proposal nature and the recommendation-not-authorization history. The direction-comparison text below is historical proposal content and does not re-authorize anything.

## 1. Executive summary

M5 is complete at task level (17/17) with exact-HEAD hermetic and live evidence at `891748b`, but the post-M5 assessment ([POST_M5_TECHNICAL_ASSESSMENT.md](POST_M5_TECHNICAL_ASSESSMENT.md)) shows the platform is not yet *operationally decidable*: contract completeness, worker supervisor behavior, security policy closure, observability, deployment provenance, and migration attestation are either partial, unverified, or owner-blocked. The recommended next milestone therefore prepares for a **controlled cutover decision** without executing any cutover.

## 2. Direction comparison

Five directions were considered:

| Direction | What it would deliver | Key strengths | Key weaknesses | Assessment |
|---|---|---|---|---|
| **A. Operational readiness and controlled cutover preparation** | Contract completion, supervisor contract, security/config closure, observability, provenance + staging rehearsal, verification matrix, UD-06 evidence package, go/no-go gate | Directly addresses every open evidence gap; keeps production execution out; respects all D-decisions and blocked records; converts scattered evidence into one gate | Larger surface; two tasks are inherently owner-blocked | **Recommended** |
| **B. Inventory/recipe parity hardening** | Deeper inventory/recipe consistency assertions and edge coverage | Narrow, well-understood area; builds on T08.2 work | Does not address any cutover-blocking gap; parity evidence already includes 5 executed inventory/recipe live tests at `891748b`; low marginal risk reduction | Deferred; fold residual gaps into M6-OPS-T06 only if the owner scopes them |
| **C. OpenAPI/contract-only milestone** | Complete M1-T03 OpenAPI expansion alone | Smallest scope; closes the oldest open task | Leaves supervisor, security policy, observability, and provenance gaps open; does not enable a go/no-go decision | Too narrow as a milestone; absorbed as M6-OPS-T01 |
| **D. Immediate production cutover** | Deploy the Rust backend to production now | None identified | No readiness package exists; UD-06 unattested; supervisor/security/observability gaps open; production execution lacks owner authorization; violates every caution in [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md) ("Production authorization: None") | Rejected; execution without a gate and explicit owner authorization is out of bounds |
| **E. Do nothing / await owner decisions only** | No new work until every open decision lands | Zero risk | Leaves evidence gaps unprepared while decisions are pending; cutover decision would then wait on a full milestone anyway; wastes the current no-READY window on idleness | Rejected as a milestone; owner decisions proceed in parallel regardless |

**Recommendation: Direction A.** It is the only direction that produces the artifacts a real go/no-go decision needs, while explicitly excluding cutover execution, Ktor retirement, live money movement, shared environments, and Worker Phase 2.

## 3. Proposed milestone objective

Prepare the Rust backend for an owner-controlled production cutover **decision** by closing verifiable readiness gaps — with **no production execution**:

1. Complete the global API contract/OpenAPI (closing the M1-T03 scope).
2. Propose and, after architecture approval, implement a worker reliability/supervisor contract.
3. Close security/configuration policy gaps with an owner-approved policy and a complete config inventory.
4. Establish observability indicators, thresholds, and dashboards sufficient to detect degradation.
5. Produce deployment provenance and rehearse in an isolated, disposable, owner-authorized staging environment.
6. Consolidate residual payment/order/worker verification into one matrix, closing only authorized gaps.
7. Compile UD-06/migration attestation evidence for owner/DBA action.
8. Assemble the cutover readiness package and go/no-go gate for the owner.

## 4. Explicit non-objectives (exclusions)

- **No production cutover or deployment execution.** T08 assembles a gate; it performs no production action.
- **No Ktor retirement.** Out of scope entirely.
- **No live money movement.** Payment work is verification-only against sandbox/disposable resources; no real payment side effects.
- **No shared-environment access or migration.** UD-06 remains owner/DBA territory; agents never touch shared environments.
- **No Worker Expiry Phase 2.** D-02 remains in force; Phase 2 needs its own authorization.
- **No committed-COD behavior change.** Open business-contract decision only.
- **No migration changes** beyond what an owner separately authorizes (e.g., optional lease fencing).
- **No roadmap status changes** by this proposal; index/status edits remain orchestrator-owned after owner approval.

## 5. Proposed task summary

Full definitions: [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md).

| Task | Title | Complexity | Proposed classification |
|---|---|---|---|
| M6-OPS-T01 | Global API contract/OpenAPI completion (closes M1-T03 scope) | L | PLANNED |
| M6-OPS-T02 | Worker runtime reliability/supervisor contract | L/XL | PLANNED (implementation gated on owner architecture approval) |
| M6-OPS-T03 | Security and configuration hardening closure | M/L | PLANNED |
| M6-OPS-T04 | Observability and health readiness | M/L | PLANNED |
| M6-OPS-T05 | Deployment provenance and isolated staging rehearsal | L | PLANNED (becomes BLOCKED only if staging authorization is declined) |
| M6-OPS-T06 | Residual payment/order/worker operational verification matrix | L | PLANNED |
| M6-OPS-T07 | Migration/runbook/UD-06 readiness evidence | S | **BLOCKED** (owner/DBA gate) |
| M6-OPS-T08 | Controlled production cutover readiness gate | M | **BLOCKED** (owner cutover gate) |

No task is `READY`. `PLANNED` here means *proposed and defined, awaiting milestone and scope approval*, not *actionable now*.

## 6. Architecture impact (no change approved)

- **`pizzora-api`:** OpenAPI document and tests (T01); CORS/`/metrics` policy per approved decision (T03); metrics additions (T04). No route/handler behavior change proposed.
- **`pizzora-workers`:** supervisor state machine, backoff, drain semantics (T02) — architecture change requires the owner decision M6-OD-04 before any implementation.
- **`pizzora-config`:** inventory, fail-fast coverage, redaction tests (T03); no schema of configuration removed.
- **`pizzora-db`:** no changes in the default proposal; lease fencing under T02 would need a separate owner-authorized additive migration.
- **Docker/Railway/CI:** T05 documents provenance and runs CI at exact HEAD; no workflow edits are part of the proposed scope.
- **Observability:** indicators, thresholds, dashboards, correlation consistency (T04); read-only database queries only.

## 7. Database impact

- Lineage `0001`–`0012` is verified and immutable; any new migration (e.g., lease fencing) requires separate owner authorization, additive expand-and-contract design, and its own review lifecycle.
- All live verification remains loopback-only, disposable, serial, and exclusively slot-granted; production and shared databases are off limits.

## 8. API and security compatibility boundaries

- T01 documents existing behavior; it adds no compatibility layer and no endpoints.
- T03 policy changes (CORS origins, `/metrics` exposure, limits) are owner decisions with explicit client-impact analysis; the current `allow_origin(Any)` posture is recorded, not silently changed.
- Auth boundaries, validation, error envelopes, idempotency, and locking invariants are preserved everywhere; tests never bypass them.

## 9. Security considerations (milestone level)

- No secrets, tokens, connection strings, or credentials may enter any produced document; secrets are injected securely at runtime and redacted everywhere.
- Staging (T05) uses its own isolated PostgreSQL/Redis/secrets, Mailpit for email, and a sandbox payment gateway — never production credentials or real money.
- Every task preserves authentication/authorization checks and generic error boundaries; reviews must verify no boundary weakening.

## 10. What the owner is asked to decide

The complete decision list with options, recommendations, and impacts is [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md) (M6-OD-01 through M6-OD-12). At minimum: milestone approval, per-task scope approval, worker supervisor architecture, security/observability policy, staging authorization, UD-06 evidence path, cutover authorization boundary, committed-COD, Worker Phase 2, and M1-T03 prioritization.
