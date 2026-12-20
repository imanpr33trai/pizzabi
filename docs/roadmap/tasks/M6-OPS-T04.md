# M6-OPS-T04 — Observability and health readiness

| Field | Value |
|---|---|
| Task ID | M6-OPS-T04 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no implementation |
| Priority | MEDIUM |
| Complexity | **M/L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-06 PARTIAL OWNER DECISION 2026-12-19 (same-date threshold-catalog amendment; 2026-12-20 SLO amendment)** approves Expanded observability/D-06.2 direction, Health Option A/current behavior, client_ip hashing/raw-path replacement, worker/event/cycle correlation, threshold catalog T-01–T-10 exactly as reviewed, and all four proposed SLOs exactly as reviewed. A separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02, verification, and independent review remain gates |
| Dependencies | None remaining from M6-OD-06 (threshold catalog and all four SLOs approved 2026-12-20; the selected design policy is complete); T02 health contract remains optional request-time history without implying M6-OD-04 implementation; exact exclusive/serialized ownership of shared worker files with T02; feeds T05 smoke checks and T08; redaction tests required at implementation |

## 1. Problem

The API exposes `/health/live`, `/health/ready` (postgres/redis/storage probes) and Prometheus metrics (requests, 5xx, per-route counts/durations, WS session counts); workers expose `/health/worker` and `/metrics` with per-loop counters. Missing or NEEDS VERIFICATION: alert thresholds, dashboards, worker depth indicators (outbox backlog, dead-letter presence, refund queue), heartbeat-staleness alerting, documented live/ready semantics, and log/correlation consistency across services.

## 2. Business and technical value

Makes degradation visible instead of silent; a go/no-go gate without observability is not credible.

## 3. Requirements

1. Indicator/threshold catalog (owner-approved): API saturation/error indicators plus worker heartbeat staleness, outbox depth, dead-letter presence, refund/reconciliation queue depth.
2. Missing indicators implemented from existing tables via read-only queries; no schema change.
3. Live vs ready semantics documented, including behavior under a degraded required worker loop (aligned with T02 when it lands).
4. Dashboard specification consumable by the owner's monitoring stack.
5. Correlation-ID consistency across API and worker logs.

## 4. Implementation scope (post-gate)

`rust/crates/pizzora-api/src/metrics.rs`, health modules; `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`; documentation. Read-only DB access only. The 2026-12-19 M6-OD-06 partial owner decision, its same-date threshold-catalog amendment, and the owner's 2026-12-20 SLO amendment do not authorize implementation: the T-01–T-10 threshold catalog and all four proposed SLOs are approved exactly as reviewed, completing the selected design policy, but no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized. Shared worker files also require exact exclusive/serialized ownership with T02. No implementation is authorized by this synchronization.

## 5. Dependencies

- M6-OD-06 is a **PARTIAL OWNER DECISION with a same-date threshold-catalog amendment and a 2026-12-20 SLO amendment**: T-01–T-10 threshold policy and all four proposed SLOs are approved exactly as reviewed; the selected design policy is complete, and this is not implementation authorization.
- T02 health contract remains optional request-time history; its selected current-behavior direction does not imply M6-OD-04 implementation, and existing last-beat metrics remain the no-T02 fallback if T02 is deferred.
- Shared worker files require exact exclusive/serialized ownership with T02 before any implementation.

## 6. Acceptance criteria (for the future implementation scope)

1. Indicator and threshold catalog recorded and owner-approved.
2. New indicators implemented and rendered in Prometheus output; tested.
3. Live/ready semantics documented; dashboard spec reviewed.
4. Hermetic gates pass (fmt/Clippy/check/workspace hermetic); optional authorized disposable live run for indicator queries.
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded).

## 7. Testing strategy

Hermetic unit tests for metric rendering and readiness mapping; optional authorized disposable live run only with an exclusive slot.

## 8. Security considerations

Metrics must not expose PII or secrets; label cardinality bounded; `/metrics` exposure follows the T03 policy; read-only queries only.

## 9. Documentation requirements

Runbook-style indicator catalog with thresholds and escalation notes; readiness-semantics text for T08.

## 10. Explicit exclusions

No implementation, deployed dashboard, alert deployment, external platform adoption, or schema change before a separate scoped implementation assignment and applicable verification/independent-review gates; no schema change; no external monitoring-service integration; no production or shared-environment access; no Worker Phase 2.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) and recorded **M6-OD-06 as a PARTIAL OWNER DECISION on 2026-12-19, with a same-date threshold-catalog amendment and a 2026-12-20 SLO amendment**: Expanded observability/D-06.2 direction, Health Option A/current behavior with the existing `HEALTHY`/`UNHEALTHY` mapping, `client_ip` hashing with raw paths replaced by route template or unmatched, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved; on 2026-12-20 the owner approved **all four proposed SLOs exactly as reviewed** — API availability 99.5% monthly, API mean request duration <2s on read routes, worker cycle success >99% per loop per day, and outbox pending oldest-age <15m at steady state — completing the selected design policy. No implementation, deployed dashboard, alert deployment, external platform adoption, schema change, or environment access is authorized. Any T04 implementation still requires a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, the established metrics exposure policy, verification, and independent review. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-06)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); gated on M6-OD-06; no implementation started |
| 2026-12-19 | Remains **`PLANNED`** — threshold-catalog amendment recorded | M6-OD-06 remains a partial owner decision: T-01–T-10 threshold policy is approved exactly as reviewed, while proposed SLO values remain OPEN with no SLO approved and are recorded as an explicit T08 limitation and later optional decision; no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized, and scoped assignment/exclusive serialized shared-file ownership with T02/verification/independent review remain gates |
| 2026-12-20 | Remains **`PLANNED`** — SLO amendment recorded | M6-OD-06 amended: all four proposed SLOs are APPROVED as policy exactly as reviewed (API availability 99.5% monthly; API mean request duration <2s on read routes; worker cycle success >99% per loop per day; outbox pending oldest-age <15m at steady state), completing the selected design policy (expanded direction, Health Option A, client_ip hashing, worker/event/cycle correlation, T-01–T-10, and all four SLOs); this is not implementation authorization; no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized, and scoped assignment/exclusive serialized shared-file ownership with T02/verification/independent review remain gates |
