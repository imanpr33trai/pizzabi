# M6-OPS-T04 — Observability and health readiness

| Field | Value |
|---|---|
| Task ID | M6-OPS-T04 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no implementation |
| Priority | MEDIUM |
| Complexity | **M/L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **thresholds/alerting gated on M6-OD-06** observability threshold/alert decision |
| Dependencies | M6-OD-06 for thresholds; optionally the T02 health contract; feeds T05 smoke checks and T08 |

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

`rust/crates/pizzora-api/src/metrics.rs`, health modules; `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`; documentation. Read-only DB access only. Until M6-OD-06 lands: indicator definition work only.

## 5. Dependencies

- M6-OD-06 (hard gate for thresholds/alerting).
- Soft: T02 health contract for worker indicators; falls back to existing last-beat metrics if T02 is deferred.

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

No thresholds/alerting before M6-OD-06; no schema change; no external monitoring-service integration; no production or shared-environment access; no Worker Phase 2.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) but retained the individual gate: thresholds and alerting cannot be finalized until M6-OD-06 is recorded. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-06)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); gated on M6-OD-06; no implementation started |
