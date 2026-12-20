# M6-OD-06 — Observability Thresholds and Alert Policy Decision Package

| Field | Value |
|---|---|
| Decision ID | **M6-OD-06** |
| Status | **PARTIAL OWNER DECISION — SELECTED DESIGN POLICY COMPLETE (owner amendments 2026-12-19/20)** — D-06.2 expanded direction, Health Option A, client_ip hashing, worker/event/cycle correlation, threshold catalog T-01–T-10, **and the four SLOs are approved as policy** (values verbatim, unchanged). **This is not implementation authorization**: no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized, and T04 remains `PLANNED` pending a separate scoped assignment |
| Owner dispositions | Recorded 2026-12-19: **D-06.2 expanded direction selected** (no implementation/deployed dashboard/platform); **Health Option A — keep current behavior** (no response-shape change); **hash client_ip** (approved design policy, tests at implementation); **worker/event/cycle correlation default** (approved design policy, request linkage remains a recorded gap). **Amended 2026-12-19: threshold catalog APPROVED as threshold policy (T-01–T-10, values verbatim). Amended 2026-12-20: all four proposed SLOs APPROVED as policy (values verbatim) — the selected design policy is now complete** |
| Related task | [M6-OPS-T04](../tasks/M6-OPS-T04.md) — Observability and health readiness (`PLANNED`, gated on this decision) |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Correction state | Corrected after independent review R-01/R-06/R-07/R-08/R-09 and re-review R-01/R-06/R-07/R-09 ([review](../../reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md), [re-review](../../reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW.md)); both preserved as history |
| Source of problem | [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) M6-OD-06; static inspection of API `health.rs`/`metrics.rs`/`middleware.rs`/`main.rs`/`services/checkout.rs`/`services/kitchen.rs` and workers `metrics.rs`/`http.rs`/`main.rs`/`runtime.rs`, plus `pizzora-db/src/outbox.rs` and the refunds table definition in migration `0001` |

> This package presents options and a recommendation, now supplemented by the **recorded owner dispositions in §14** and the **owner amendments in §12 (threshold catalog, 2026-12-19) and §13 (SLO approval, 2026-12-20)**. The owner selected the **D-06.2 expanded direction** and **Health Option A (keep current worker behavior)**, approved client_ip hashing and the worker/event/cycle correlation default as design policy, **approved T-01 through T-10 — indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation — as threshold policy with the values below verbatim and unchanged**, and **approved all four proposed SLOs as policy with their values verbatim and unchanged**. **The full selected M6-OD-06 design policy is now complete.** This is **not implementation authorization**: no implementation, dashboard deployment, or alerting change is authorized. **T04 remains `PLANNED`**: implementation still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02 (including worker `metrics.rs`/`http.rs`), the established metrics exposure policy, verification, and independent review.

## 1. Problem statement — actual inventory versus real gaps

**Existing series (source-verified; these already exist and must not be re-proposed as new):**

| Surface | Existing metrics |
|---|---|
| API `metrics.rs` | In-flight requests, total requests, 5xx, per-route counts and durations keyed by method/route-template/exact numeric status, WebSocket session counts, `pizzora_db_pool_connections{state}`, `pizzora_outbox_pending_total`, `pizzora_outbox_dead_letter_total`, `pizzora_outbox_unsequenced_total`, `pizzora_realtime_high_water_seq`, `pizzora_refunds_pending_total` |
| Workers `metrics.rs` — loop health | Per-loop `healthy` flag, cycles and error counters, `pizzora_worker_last_heartbeat_epoch_seconds{loop}` (**initialized to 0**) |
| Workers `metrics.rs` — dispatched lane set | `pizzora_worker_dispatched_total{lane}` with lanes **payment, refund, email, broadcast** (`metrics.rs:208-220`) |
| Workers `metrics.rs` — dead-letter-marked lane set | `pizzora_worker_dead_letter_marked_total{lane}` with lanes **email, broadcast only** (`metrics.rs:222-230`) — **not** payment or refund lanes |
| Workers `metrics.rs` — orders/outbox/refunds/pool | Orders-expired counters, `pizzora_db_pool_connections{state}`, `pizzora_outbox_pending_total`, `pizzora_outbox_pending_dispatch_total`, `pizzora_outbox_dead_letter_total`, `pizzora_outbox_unsequenced_total`, `pizzora_realtime_high_water_seq`, `pizzora_stream_last_seq` (**both rendered from the same `high_water` value**), `pizzora_refunds_pending_total`, `pizzora_refunds_failed_total` |

**Existing health endpoints:** API `/health/live` (always 200 HEALTHY with the server dependency) and `/health/ready` (postgres/redis/storage probes with required/optional mapping); worker `/health/worker` and `/metrics` (unauthenticated; separate listener — exposure policy is M6-OD-05's scope, coordinated here).

**Real gaps (not missing base series):**
1. **Derived indicators:** age/growth/rate calculations on existing gauges (oldest-pending age, backlog growth rate, dead-letter age, refund pending/failed age) and their freshness/startup semantics.
2. **Alert policy:** no owner-approved thresholds, evaluation windows, hold-downs, escalation, or SLOs exist; the T04 gate requires the full selected catalog approved before implementation, including raw indicators.
3. **Health/readiness semantics:** worker health currently maps only loop flags + PostgreSQL to HEALTHY/UNHEALTHY with 503 on any down dependency; there is no degraded state, no heartbeat-age use, no startup grace, and no shutdown/drain semantics. §4 gives the exact current-versus-proposed mapping with one outcome per condition.
4. **Cardinality/sensitive-data policy:** existing label sets (exact numeric status, lane, pool state) and existing logs (rate-limit warnings include the concrete request path and `client_ip`; request-completion logs carry the concrete path for unmatched routes) are not reconciled with the intended policy. §5 resolves this.
5. **Correlation consistency:** both binaries already emit JSON production logs; API request logs use `correlation_id` while worker logs use `outbox_event_id` and loop counters, and loops are timer-driven, not request-derived. §6 limits the default to worker/event/cycle correlation and records the request-linkage gap explicitly.

## 2. Options and trade-offs

### D-06.1 Minimal-indicator option (lowest change)

| Aspect | Content |
|---|---|
| **Metrics** | Reuse only the existing series in §1; add **no new base series and no duplicates**. |
| **Derived indicators** | None added; derived age/growth questions remain documented **manual read-time checks** (explicitly not "manual-only visibility" — the gauges already exist). |
| **Health semantics** | Document current live/ready behavior exactly as in §4's current column; no response change. |
| **Alerts (proposed, not approved)** | Only the API 5xx ratio (T-01) and worker loop `healthy=false` (T-04) rows from §3's catalog, with the same windows/hold-downs. **This subset also requires owner approval before any implementation — the minimal option is not an implementation shortcut.** |
| **Logging/tracing** | Keep existing JSON logs and `correlation_id`; adopt §6's field catalog as documentation only. |
| **Trade-offs** | Smallest change; derived-age/backlog-depth alerting and refund/dead-letter aging stay manual and must be recorded as accepted limitations for the T08 gate. |

### D-06.2 Expanded observability option (recommended)

| Aspect | Content |
|---|---|
| **Metrics** | Add **derived indicators only**, computed from existing tables/gauges via **read-only, bounded queries** (no schema change, no duplicate base series): oldest-pending outbox age, outbox backlog growth rate, dead-letter age, refund pending/failed age, and loop heartbeat-age-at-scrape (computed only when `last_heartbeat_epoch_seconds > 0`). |
| **Health semantics** | Apply §4's current/proposed table: degraded-readiness mapping as an **owner-approved compatibility decision** when selected, with startup grace, the zero-heartbeat-after-grace outcome, and the no-T02 fallback. |
| **Indicators** | Everything in D-06.1 plus the derived rows in §3's catalog. |
| **Alerts (proposed, not approved)** | The full §3 catalog with windows, startup grace, hold-down, and escalation. |
| **Logging/tracing** | §6's field catalog and propagation model, implemented in the named files. |
| **Dashboards** | A dashboard **specification** (not a deployed dashboard) covering API health, worker loop health, outbox depth/age, dead-letter, and refund queues. |
| **Trade-offs** | Stronger early-warning and a usable T08 input; more surface to implement, review, and maintain; derived queries must be bounded/index-friendly to avoid hot-table load. |

### D-06.3 External monitoring platform option

Adopt an external alerting/monitoring/tracing platform now. **Not recommended for this decision:** it adds an external dependency and architecture change requiring its own owner decision, and it does not replace the indicators above. Recorded for completeness only; any such platform is a separate gated decision.

## 3. Threshold catalog — APPROVED as threshold policy (owner amendment, 2026-12-19); SLOs remain open proposals

**Owner amendment (2026-12-19):** T-01 through T-10 — their indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation — are **APPROVED as threshold policy**, with the values below **verbatim and unchanged**. The proposed SLOs were subsequently **APPROVED as policy by the owner amendment of 2026-12-20** (values verbatim and unchanged — see §13). T04 implementation — **including raw-indicator work** — still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02, the established metrics exposure policy (M6-OD-05), verification, and independent review; **no implementation, dashboard, or alert deployment is authorized by these approvals.**

| # | Indicator (existing source) | Proposed threshold (not approved) | Window / evaluation | Startup grace | Hold-down | Escalation |
|---|---|---|---|---|---|---|
| T-01 | API 5xx ratio | Warning: > 2%; Page: > 5% | 5-minute rolling window, evaluated every 60 s | 5 min after deploy | 10 min | Warning → page after two consecutive windows |
| T-02 | API **mean** request latency, derived as `rate(pizzora_http_request_duration_seconds_sum[window]) / rate(pizzora_http_requests_total[window])` (ratio of rates over the same window; per-route variant uses `pizzora_http_route_requests_total`) | Warning: mean > 2 s; Page: mean > 5 s | 5-minute rolling window; **ratio-of-rates aggregation**: sum of duration-sum deltas divided by sum of request-count deltas over the identical window; a window with zero requests is excluded (not an alert) | 5 min after deploy | 10 min | Warning → page after two consecutive windows |
| T-03 | Worker heartbeat staleness per loop (`pizzora_worker_last_heartbeat_epoch_seconds{loop}`) | **Stale:** age > 3× loop poll interval. **Hard-down:** age > 10× loop poll interval. (Intervals: sequencer 150 ms, dispatcher 150 ms, expiry sweep 15 s, reconciler 30 s) | Evaluated at scrape and every 60 s; **only when last-beat > 0**. Precedence per §4 so each condition has exactly one outcome | Zero last-beat **within** grace (2× interval + 60 s) = no alert and not stale. Zero last-beat **after** grace = **UNHEALTHY for that loop and a page after the 2-minute hold-down** | 2 min | Stale → warning; hard-down or post-grace zero → page |
| T-04 | Worker loop `healthy=false` (any loop) | Any loop flagged unhealthy | Continuous, evaluated every 60 s | 5 min after deploy | 2 min | Page |
| T-05 | Outbox pending depth (`pizzora_outbox_pending_total`) | Oldest pending row age > 15 min (warning); > 60 min (page) | 5-minute rolling window | 5 min | 10 min | Warning → page |
| T-06 | Outbox backlog growth | > 500 new pending rows over 15 min | 15-minute window | 5 min | 10 min | Warning only |
| T-07 | Dead-letter presence (`pizzora_outbox_dead_letter_total`) | Any dead-letter row present | 5-minute rolling window after gauge semantics are confirmed | 5 min | 5 min | Page |
| T-08 | Refund queue (`pizzora_refunds_pending_total`, `pizzora_refunds_failed_total`) | Oldest pending refund age > 30 min (warning); any failed refund present > 15 min (page) | 5-minute rolling window | 5 min | 10 min | Warning → page |
| T-09 | Reconciliation queue age — **defined source:** `refunds` rows with `status IN ('PENDING','PROCESSING') AND updated_at < now() - interval '60 minutes'` (migration `0001` refunds table) | Any such row exists (queue age > 60 min) | 15-minute window | 5 min | 15 min | Warning only |
| T-10 | Unsequenced outbox backlog (`pizzora_outbox_unsequenced_total` — rows with `stream_seq IS NULL` in PENDING/PROCESSING) | > 1,000 unsequenced rows for 10 min | 10-minute window | 5 min | 10 min | Warning only |

**Indicator-source validation:** T-02 is explicitly a **mean**, computable from the existing sum-and-count series only (`pizzora_http_request_duration_seconds_sum` and `pizzora_http_requests_total`/`pizzora_http_route_requests_total`); **no percentile latency is claimed from existing data**, because the implementation stores only a cumulative duration sum and request counts, with no histogram, buckets, samples, or quantile source. T-09 uses the concrete refunds-table query above rather than an undefined "reconciliation queue". T-10 uses `pizzora_outbox_unsequenced_total` directly rather than the `pizzora_realtime_high_water_seq`/`pizzora_stream_last_seq` aliases (which render the same value). T-03 and T-04 use only the real loop-health series; no dispatched-lane or dead-letter-lane series is assumed for lanes that do not exist (dead-letter-marked has **email/broadcast lanes only**).

**SLOs — APPROVED as policy, values verbatim and unchanged (owner amendment, 2026-12-20):** API availability 99.5% monthly; **mean** request duration < 2 s on read routes (matching T-02's warning; the mean is computable from the existing sum/count series, and **no percentile SLO is proposed from existing data**); worker cycle success > 99% per loop per day; outbox pending oldest-age < 15 min at steady state. **All four SLOs are approved as policy exactly as reviewed** (see §13). With this amendment, **the full selected M6-OD-06 design policy is complete**; T04 implementation still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02, the established metrics exposure policy, verification, and independent review — **no implementation, dashboard, or alert deployment is authorized by this amendment.**

**Evaluation policy (approved as threshold policy, 2026-12-19):** warnings never page directly without their hold-down; pages require the stated hold-down plus the escalation column; deploys get the startup grace before any alert is eligible; all alert payloads must exclude secrets and personal data.

## 4. Health/readiness — current versus proposed (R-07 correction)

| Endpoint | Current behavior (source-verified) | Proposed behavior (owner decision required) |
|---|---|---|
| API `/health/live` | Always `200 HEALTHY` with the server dependency only (`health.rs:10-18`) | Unchanged |
| API `/health/ready` | Dependencies postgres/redis/storage(minio). Postgres always required; Redis required only when `REDIS_REQUIRED=true`; storage optional. Required down → `UNHEALTHY` + **503**; optional down → `DEGRADED` + **200**; all up → `HEALTHY` + **200** (`health.rs:20-70`) | Unchanged; documented as the reference for worker degraded semantics |
| Worker `/health/worker` | Loop `healthy` flags + PostgreSQL probe only → `HEALTHY` + **200** or `UNHEALTHY` + **503** on any down dependency (`http.rs:99-141`). **No heartbeat-age computation, no degraded state, no startup grace, no drain semantics** | Option A (default): unchanged. Option B (owner-approved compatibility change): apply the precedence table below, with distinct stale/degraded and hard-down/unhealthy outcomes. Any response change is an owner-approved compatibility decision, not implied by M6-OD-04 |
| Worker startup / last-beat zero | Last-beat initializes to **0** | Within startup grace (2× loop interval + 60 s): zero last-beat = no heartbeat yet, **no alert and not stale**. **After** grace with last-beat still 0: **UNHEALTHY for that loop and a page after the 2-minute hold-down** — a loop that never recorded a heartbeat is down, not perpetually suppressed |
| Worker shutdown/drain | No readiness behavior defined for drain | Proposed: during drain, readiness reports not-ready. This belongs to the supervisor contract (M6-OD-04/T02) and is recorded as proposed, not approved |
| No-T02 fallback | — | Use current flags plus last-beat values with T-03's staleness rules; **all loops keep equal weight** (no required/optional split exists yet); the absence of a supervisor contract is recorded as a limitation rather than implied approval |

**Option B readiness precedence (each observable condition maps to exactly one outcome):**

| Order | Condition evaluated | Outcome |
|---|---|---|
| 1 | PostgreSQL probe down | `UNHEALTHY` + **503** |
| 2 | Any loop `healthy=false` | `UNHEALTHY` + **503** |
| 3 | Any loop last-beat age > 10× its poll interval (last-beat > 0) | `UNHEALTHY` + **503** |
| 4 | Any loop last-beat = 0 after startup grace | `UNHEALTHY` + **503** for that loop, plus a page after the 2-minute hold-down |
| 5 | Any loop last-beat age > 3× its poll interval (and not hard-down above) | `DEGRADED` + **200** |
| 6 | Otherwise | `HEALTHY` + **200** |

The stale (3×) and hard-down (10×) thresholds are distinct, so a loop beyond the staleness threshold is never simultaneously classified DEGRADED and UNHEALTHY: precedence order 3/4 wins before order 5. Acceptance tests must pin each row of this table, including the post-grace zero-heartbeat row.

## 5. Cardinality and sensitive-data policy (R-08 correction — preserved)

**Allowed existing bounded labels (kept):** route template or `{unmatched}`, HTTP method, **exact numeric HTTP status** (bounded 100–599, not "status class"), worker **lane** — with the split sets in §1 (dispatched: payment/refund/email/broadcast; dead-letter-marked: email/broadcast only), **pool state** (total/idle), and **loop name**. Changing any existing label set is an **owner-approved compatibility decision**; this package proposes keeping them.

**Prohibited:** per-user/per-order/per-request identifiers in metric labels, raw request paths in metric labels, client IPs in metrics, and secrets/tokens/connection strings in any metric, log field, dashboard, or alert payload.

**Log-field reconciliation (current behavior addressed, not ignored):**
- Rate-limit warning logs currently include the **concrete request path** and **`client_ip`** (`middleware.rs:177-200`).
- Request-completion logs carry the concrete request path for unmatched routes, while metrics correctly use the bounded `{unmatched}` label (`middleware.rs:225-255`).
- **Proposed production policy:** `client_ip` is **hashed or omitted** (owner selects); raw request paths in production logs are replaced by the route template or `{unmatched}`, matching the existing metric bound. Redaction tests cover both fields. Implementation ownership: `pizzora-api/src/middleware.rs` plus its tests. No metric-series change is required unless the owner separately approves one.

## 6. Correlation field catalog and propagation model (R-09 correction)

**Current structured logging:** both `pizzora-api/src/main.rs:211-224` and `pizzora-workers/src/main.rs:96-109` already select JSON production logging. API request logs use `correlation_id`; worker logs use `outbox_event_id` and loop-specific counters. `runtime.rs:134-173` spawns **timer-driven loops**, not one request-derived cycle per API request.

**Default scope — limited to worker/event/cycle correlation (no end-to-end claim):** by default, correlation is defined **only inside workers**: `outbox_event_id` correlates outbox rows to worker dispatch/email logs, and `cycle_id` correlates timer-driven loop iterations. **API request→outbox→worker linkage is recorded as a GAP**, not claimed as solved: current API insertion sites generate a fresh event ID at insertion (`pizzora-db/src/outbox.rs:39-88`) and **discard the returned ID**, and their payloads carry no request `correlation_id` (`services/checkout.rs:757-765`, `services/checkout.rs:776-784`, `services/kitchen.rs:248-256`). No current path teaches an API request the outbox event ID it caused.

**Field catalog:**

| Field | Meaning and scope |
|---|---|
| `correlation_id` | API request-scoped ID (existing middleware behavior, bounded and opaque) |
| `outbox_event_id` | Worker-side correlation handle for outbox-driven work (already present in worker logs); **not** an end-to-end cross-service mechanism by itself |
| `loop` / `cycle_id` | Worker loop name and a **cycle-scoped synthetic ID** for timer-driven cycles — not a request correlation |
| `service` | `pizzora-api` or `pizzora-workers` for cross-service filtering |

**Optional owner-selectable propagation contract (not the default):** if the owner selects end-to-end linkage, it must be implemented as a bounded mapping through the **named API writers** — `services/checkout.rs` (both insertion sites), `services/kitchen.rs`, and `pizzora-db/src/outbox.rs` (ID generation) — capturing the generated event ID at insertion and recording the mapping to the request `correlation_id`, with **scoped compatibility tests** and an explicit owner-selected design. **Any persisted-column alternative (e.g., adding `correlation_id` to outbox rows) is separately gated as a schema decision and is not included by default.**

**Timer cycles, retries, and fan-out** preserve `outbox_event_id` and receive a `cycle_id`, not a request correlation; unrelated system events receive service-scoped IDs only. **Named implementation surface for the default:** `pizzora-workers/src/dispatcher.rs`, `email_dispatch.rs`, and the loop implementations, with unit tests asserting field presence. No external tracing platform and no schema change is included.

## 7. Cross-cutting requirements for any option

1. Cardinality bounds per §5; label changes only by owner-approved compatibility decision.
2. Sensitive-data rules per §5, with redaction tests for the concrete current fields (`client_ip`, raw request paths).
3. Read-only observability: derived indicators read existing tables only; no schema change and no new write path.
4. Alert-policy separation: existing metrics (implemented) are distinguished from the proposed §3 catalog, and any SLOs remain **proposed** until owner approval of the full selected catalog.
5. Readiness coupling: required/optional loop semantics belong to M6-OD-04/T02 when approved; the no-T02 fallback in §4 is mandatory if T02 is deferred, and no M6-OD-04 approval is implied.
6. Exposure policy for both metrics listeners follows M6-OD-05, with coordinated (never "co-owned") file ownership per M6-OD-05 §5.

## 8. Recommended option

**D-06.2 (expanded observability)** with a hard approval gate:

- **Gate:** the owner approves the full selected indicator-and-threshold catalog (§3) before any implementation **including raw indicators**. A direction-only approval leaves T04 `PLANNED` and requires a later threshold decision. *(Superseded by the 2026-12-19 threshold amendment in §12 and the 2026-12-20 SLO-approval amendment in §13: the full selected design policy — thresholds and SLOs — is approved; T04 implementation still requires the separate scoped assignment, exclusive/serialized shared-file ownership with T02, the established exposure policy, verification, and independent review.)*
- **Implementation (separate scoped assignment):** derived indicators, health-semantics documentation per §4, correlation field catalog per §6, redaction tests per §5, and the dashboard specification; verified with hermetic tests and an optional authorized disposable live run.

D-06.1 remains an acceptable reduced scope if the owner prefers minimal change; it must then record the derived-age/backlog/refund/dead-letter alerting gap as an accepted limitation for the T08 gate, and **its indicator subset also requires owner approval before implementation**.

## 9. Scope and exclusions

- **In scope:** indicator catalog, derived-indicator definitions, health/readiness semantics documentation, structured correlation field catalog, proposed alert/SLO catalog for owner review, dashboard specification, cardinality and sensitive-data rules including current-field reconciliation.
- **Out of scope:** any deployed alerting/monitoring platform, any schema change, any new write path, any production or shared-environment operation, Worker Phase 2, any numeric threshold presented as already-approved policy, any duplicate of the existing series in §1, and any end-to-end request→outbox→worker correlation claim without the optional owner-selected propagation contract.
- No new endpoints beyond the existing metrics/health surfaces; `/metrics` exposure policy on both listeners follows M6-OD-05.

## 10. Implementation consequences (if approved)

1. Scoped assignment for `rust/crates/pizzora-api/src/metrics.rs`, health modules, `rust/crates/pizzora-workers/src/metrics.rs`, `http.rs`, `middleware.rs` (log redaction), `dispatcher.rs`, `email_dispatch.rs`, and documentation.
2. Evidence required: the **owner-approved full selected catalog** (indicators and thresholds), hermetic tests for metric rendering, readiness mapping (including every §4 precedence row), field presence, and redaction, an optional authorized disposable live run for derived indicator queries, dashboard specification, and independent review.
3. Dependencies: T02's health contract (soft — the §4 no-T02 fallback applies if T02 is deferred); M6-OD-05 exposure policy for both metrics listeners; outputs feed M6-OD-07 staging smoke checks and the T08 gate.

## 11. Acceptance criteria (for the decision and any future implementation)

1. The owner selects an option (or a documented reduced variant) and the indicator catalog. **Thresholds are approved (owner amendment 2026-12-19) and all four SLOs are approved as policy (owner amendment 2026-12-20) — the full selected design policy is complete.** T04 implementation still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02, the established metrics exposure policy, verification, and independent review — no raw-indicator or other implementation proceeds without that assignment.
2. Any implementation satisfies: all derived indicators read-only with bounded queries and **validated sources per §3**; **no duplicate base series**; cardinality bounds per §5 with redaction tests for `client_ip` and raw request paths; structured correlation fields per §6 present in the named files, with the **request-linkage gap recorded unless the optional propagation contract is explicitly selected**; §4 health semantics documented with the no-T02 fallback and every precedence row tested, including the post-grace zero-heartbeat outcome; dashboard specification reviewed.
3. Hermetic gates and independent review pass; any live run uses a current exclusive slot with exact preflight and cleanup.
4. No task becomes `READY` from this package.

## 12. Threshold-catalog amendment disposition (owner, 2026-12-19)

**Owner amendment (2026-12-19): "Approve thresholds, leave SLOs open."** Recorded exactly:

1. **Approved — threshold policy:** T-01 through T-10, including their indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation **as proposed in §3**, are **APPROVED as threshold policy**. The §3 values are verbatim and unchanged by this amendment.
2. **Not approved — SLOs (superseded in part by the 2026-12-20 SLO-approval amendment in §13):** this item originally recorded all proposed SLO values as **OPEN PROPOSALS: none is approved**, with the absence of approved SLOs as an explicit T08 limitation. **On 2026-12-20 the owner approved all four proposed SLOs as policy (values verbatim and unchanged — see §13)**, resolving that limitation. The threshold-policy portion of this item remains in force unchanged.
3. **Overall state:** M6-OD-06 is a **PARTIAL OWNER DECISION with the threshold catalog approved**; it **remains not full approval because the SLOs are unresolved**. **No implementation is authorized and T04 is not transitioned.**
4. **T04 implementation requirements (unchanged):** a **separate scoped assignment**, **exact exclusive/serialized shared-file ownership with T02**, the **established metrics exposure policy** (M6-OD-05), **verification**, and **independent review**. **No implementation, dashboard, alert deployment, or environment work is authorized by this amendment.**
5. **Non-alteration:** no threshold value in §3 was changed by this amendment; only the approval status moved from proposed to approved-as-threshold-policy.

## 13. SLO-approval amendment disposition (owner, 2026-12-20)

**Owner amendment (2026-12-20): "Approve all four SLOs."** Recorded exactly:

1. **Approved — SLO policy:** the **four proposed SLOs are APPROVED as policy exactly as reviewed**, with values **verbatim and unchanged**: (a) **API availability 99.5% monthly**; (b) **API mean request duration < 2 s on read routes** (matching T-02's warning; the mean is computable from the existing sum/count series — no percentile SLO is proposed from existing data); (c) **worker cycle success > 99% per loop per day**; (d) **outbox pending oldest-age < 15 min at steady state**. No SLO or threshold value was changed by this amendment.
2. **Selected design policy now complete:** with this amendment, the selected M6-OD-06 design policy is **complete**: **D-06.2 expanded direction** (2026-12-19), **Health Option A current behavior** (2026-12-19), **client_ip hashing** (2026-12-19), **worker/event/cycle correlation default** (2026-12-19), **threshold catalog T-01 through T-10** (2026-12-19 amendment), and **these four SLOs** (2026-12-20 amendment).
3. **Not implementation authorization:** this amendment authorizes **no implementation, dashboard, alert deployment, platform adoption, schema change, or environment access**.
4. **T04 gating (unchanged):** **T04 remains `PLANNED`** and still requires a **separate scoped implementation assignment**, **exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`**, the **established metrics exposure policy** (M6-OD-05), **verification**, and **independent review**. **No implementation, dashboard, or alert deployment proceeds from this amendment.**
5. **Non-alteration:** no SLO value, threshold value, or any other reviewed section content was changed by this amendment; only the SLO approval status moved from open proposal to approved policy.

## 14. Recorded owner dispositions (2026-12-19)

The owner made the following explicit selections on **2026-12-19**. They are recorded here exactly, **without converting them into full M6-OD-06 approval**. The options, recommendation, actual metric inventory, split lane sets, complete proposed threshold/SLO catalog, health current/proposed table, cardinality/sensitive-data analysis, and prior review/re-review history in §§1–11 are preserved unchanged as request-time design/history and remain the design baseline for later scoped decisions.

| Area | Owner selection (2026-12-19) | Recorded effect | Remaining gate |
|---|---|---|---|
| **Scope** | "Expanded observability / **D-06.2**" | **Selected direction only.** No implementation, no deployed dashboard, and no platform change is authorized. **No external monitoring/tracing platform is adopted**; that remains a separate decision. | Implementation, dashboard deployment, and platform adoption each require their own later scoped decisions and assignments. |
| **Indicator catalog and SLOs** | **"Direction only"** for T-01 through T-10 and the proposed SLOs | **No numeric threshold, window, grace, hold-down, escalation, or SLO value is approved.** The complete catalog in §3 and the proposed SLOs are preserved as proposals only. *(Superseded in part: the threshold catalog was approved 2026-12-19, and all four proposed SLOs were approved as policy 2026-12-20 — see §12 and §13.)* | A **later explicit catalog/SLO decision** is required; **T04 remains `PLANNED` until the full selected catalog is approved.** |
| **Worker health/readiness** | **"Keep current behavior / Health Option A"** | The **current worker HEALTHY/UNHEALTHY mapping is the selected behavior**; **no response-shape compatibility change is approved** (the §4 Option B precedence table remains request-time option/history, unselected). The documented current/proposed table and the no-T02 fallback are preserved as request-time history/options; **no M6-OD-04 implementation is implied.** | Any future response-shape change (including the Option B degraded mapping) remains an owner-approved compatibility decision. |
| **Sensitive logs** | **"Hash client_ip"** | **Approved design policy only:** production `client_ip` is **hashed**, raw request paths are **replaced by the route template or `{unmatched}`**, and **redaction tests are required at implementation**. | Redaction tests must pass at implementation; **no implementation is authorized now.** |
| **Correlation** | **"Worker/event/cycle default"** | **Approved design policy only:** the default correlation field catalog (`correlation_id`, `outbox_event_id`, `loop`/`cycle_id`, `service`) applies, and **API request→outbox→worker linkage explicitly remains a recorded gap**. | The **optional end-to-end propagation design and any persisted column remain unselected and separately gated** as their own decisions. |

**Distinction to preserve:** the D-06.2 direction, Health Option A, client_ip hashing, and the correlation default are **selected design policy only** — they authorize no implementation, no dashboard deployment, no alert deployment, and no platform adoption. The numeric catalog was approved 2026-12-19, and **all four proposed SLOs were approved as policy on 2026-12-20 (see §13)**; no threshold, window, grace, hold-down, escalation, or SLO **value** was changed by any amendment. **T04 remains `PLANNED`.**

## 15. Current decision state

**PARTIAL OWNER DECISION — SELECTED DESIGN POLICY COMPLETE (owner amendments 2026-12-19/20); not implementation authorization.** The owner approved the **D-06.2 expanded direction** (no implementation, deployed dashboard, or platform change), **Health Option A** (current worker HEALTHY/UNHEALTHY behavior kept, no response-shape change), **client_ip hashing**, the **worker/event/cycle correlation default** (with API request→outbox→worker linkage remaining a recorded gap), the **threshold catalog T-01 through T-10** (2026-12-19 amendment, values verbatim), and **all four proposed SLOs as policy** (2026-12-20 amendment, values verbatim: API availability 99.5% monthly; mean request duration < 2 s on read routes; worker cycle success > 99% per loop per day; outbox pending oldest-age < 15 min at steady state). **The full selected M6-OD-06 design policy is complete, but this is not implementation authorization.** M6-OPS-T04 remains `PLANNED`; implementation still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02 (including worker `metrics.rs`/`http.rs`), the established metrics exposure policy, verification, and independent review. **No implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized by these dispositions.**
