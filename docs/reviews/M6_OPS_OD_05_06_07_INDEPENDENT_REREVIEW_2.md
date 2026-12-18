# M6-OPS M6-OD-05/06/07 Independent Re-review 2

| Field | Value |
|---|---|
| Current verdict | **REJECT** |
| Review date | 2026-12-17 |
| Review type | Second documentation-only independent re-review after another correction round; not an owner disposition and not implementation approval |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Prior records | `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md` and `M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW.md`, both preserved unchanged |
| Revised inputs | `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md`, `M6-OD-06_OBSERVABILITY.md`, `M6-OD-07_ISOLATED_STAGING.md`, and scoped M6-OD-05/06/07 entries in `docs/roadmap/POST_M5_OWNER_DECISIONS.md` |
| Contract inputs | Current M6-OPS-T03/T04/T05 task documents, `NEXT_MILESTONE_DEPENDENCIES.md`, roadmap state, and current Rust source/config |
| Exclusions | Pending M6-OD-04/12 package files were not reviewed or edited; no implementation, application verification, environment, payment, email, database, CI, remote, or production action occurred |

## 1. Verdict and integration recommendation

**REJECT.** This round closes ten findings: **R-01, R-02, R-03, R-04, R-07, R-08, R-09, R-10, R-11, and R-12**. Two findings remain open:

- **R-05:** the production matrix is substantially expanded but still omits the active `RUST_LOG` configuration family, incorrectly groups optional `S3_PUBLIC_URL` with required fields, and gives incompatible outcomes for a missing/non-production `PIZZORA_ENV`.
- **R-06:** T-09 and T-10 are now computable and the package/register approval gates agree, but T-02's p95 latency alert cannot be calculated from the existing per-route duration **sum**. The same defect affects the proposed p95 SLO.

These are acceptance-blocking because both packages explicitly require a complete matrix/catalog before implementation. They are not minor limitations to carry into owner disposition.

**Integration recommendation: HOLD as decision-ready work.** Preserve both prior reviews and this record, correct R-05 and R-06 without weakening the ten closures, and obtain another independent re-review before owner disposition or any implementation/task-`READY` transition. This re-review does not select an option or authorize implementation, staging, production, payment, email, migration, or environment activity.

## 2. R-01 through R-12 closure matrix

| Finding | Closure state | Independent closure evidence |
|---|---|---|
| **R-01 — exact existing metric inventory and lane sets** | **CLOSED** | M6-OD-06 §1 now separates dispatched lanes payment/refund/email/broadcast from dead-letter-marked lanes email/broadcast only. This matches `pizzora-workers/src/metrics.rs:208-230`. Existing high-water aliases are also disclosed rather than treated as independent lag sources. |
| **R-02 — worker listener, task scope, and exclusive ownership** | **CLOSED** | M6-OD-05 D-05.2 and §5 explicitly require an owner-approved T03/T04 scope amendment before any affected task becomes `READY`, task/dependency synchronization, and orchestrator-assigned exclusive serialized ownership for worker main/http and auth bootstrap. “Co-owned” is expressly rejected. The scoped register repeats this boundary. |
| **R-03 — bootstrap mutation and one-shot semantics** | **CLOSED, non-regressed** | Current repeat password reset/reactivation/OWNER upsert and absent persisted guard remain documented. BOOT-A/B/C now have independent acceptance rows, existing-email refusal/recovery behavior, credential cleanup, and positive/negative repeat tests. CLI optional profile semantics are corrected in the matrix. |
| **R-04 — independent option-specific acceptance IDs** | **CLOSED** | CORS-A/B/C, METRICS-A/B/C, BOOT-A/B/C, SEC-A/B, and MATRIX each have exactly one acceptance row and no criterion bundles two areas. Previous dangling 3C/4B references are gone; mixed selections no longer inherit a combined 2A requirement. |
| **R-05 — complete source-accurate production matrix** | **OPEN** | The matrix now names every directly read `env.get(...)` variable found by the static comparison and corrects CLI optionality. It still omits `RUST_LOG`, misstates optional `S3_PUBLIC_URL` as required when storage is enabled, and has contradictory `PIZZORA_ENV` handling. See detailed finding below. |
| **R-06 — computable full selected catalog and identical gates** | **PARTIAL / OPEN** | T-09 now has a concrete refunds query, T-10 uses `pizzora_outbox_unsequenced_total`, and package/register require full selected-catalog approval before any implementation, including raw indicators and the minimal subset. T-02 p95 is not computable from the cited existing duration series. |
| **R-07 — one readiness outcome per condition and no-T02 fallback** | **CLOSED** | M6-OD-06 §4 now gives distinct 3× stale/degraded and 10× hard-down/unhealthy thresholds with precedence. PostgreSQL-down and `healthy=false` win, zero heartbeat after grace becomes UNHEALTHY+503 with a page after hold-down, and the no-T02 fallback gives all loops equal weight. |
| **R-08 — actual labels and sensitive telemetry** | **CLOSED, non-regressed** | Exact numeric status, split lane sets, pool state, loop name, bounded `{unmatched}`, current `client_ip` and raw-path logs, owner-selected hash/omission, middleware ownership, and redaction tests remain explicitly reconciled. |
| **R-09 — default correlation scope and optional writer path** | **CLOSED** | Default claims are limited to worker/event/cycle correlation, with request→outbox→worker linkage explicitly recorded as a GAP. Optional end-to-end linkage requires an owner-selected design, named checkout/kitchen/outbox writers, bounded mapping, and compatibility tests; persisted columns remain separately gated. |
| **R-10 — hard T05 predecessors** | **CLOSED, non-regressed** | M6-OD-07 §4 and §7 still require T03/T04/T06 and migration-strategy input before staging or `READY`; only a separately owner-approved T05 dependency amendment can alter that path. |
| **R-11 — worker-inclusive forward-only rollback** | **CLOSED, non-regressed** | The matched API/worker generation, one worker family, start/stop order, no implicit down migration, schema compatibility, outbox/email quarantine or proof, protected-data checks, queue-safe worker verification, and NO-GO criteria remain intact. |
| **R-12 — full-versus-reduced staging boundaries** | **CLOSED** | D-07.2 and the register retain the identical reduced smoke list. M6-OD-07 §6 item 3 and §7 criterion 2 now explicitly make Mailpit and sandbox payment simulation full-option-only; reduced uses neither and records both gaps. |

## 3. Open findings requiring correction

### R-05 — P2: The production matrix is not yet complete and source-accurate

- **Location:** `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md` §2 D-05.5 rows `PIZZORA_ENV`, storage fields, and the complete-matrix claim; §6 MATRIX.
- **Observed:** The matrix says it covers every current variable at variable level. It has no `RUST_LOG` row even though both binaries consume that environment setting and the production image supplies it. The storage row groups `S3_PUBLIC_URL` with fields “required only when storage is enabled.” `PIZZORA_ENV` is required to be `production` and every non-production value is forbidden, yet its contradiction handler says a missing value falls back to development and is “documented, not an error.”
- **Expected:** Every active configuration family must have one source-accurate purpose/default/production requirement/forbidden-value/contradiction/redaction outcome. Optional values must remain optional, and the environment selector must have one unambiguous production-profile result.
- **Reproduction / missing evidence:** `pizzora-api/src/main.rs:211-224` and `pizzora-workers/src/main.rs:96-109` call `EnvFilter::try_from_default_env()` with a fallback filter; `infra/Dockerfile.rust:58-63` sets `RUST_LOG` in the production image. `pizzora-config/src/storage.rs:209-216` explicitly treats absent `S3_PUBLIC_URL` as valid and derives `<endpoint>/<bucket>`. `pizzora-config/src/lib.rs:63-70` defaults missing `PIZZORA_ENV` to development. The static direct-`env.get` comparison found no other missing names, which makes the actively consumed `RUST_LOG` omission and these semantic errors decisive rather than repeating the earlier broad-missing-variable claim.
- **Required correction:** Add `RUST_LOG` with its current fallback/image default, production logging requirement, invalid/unsafe directive handling, and redaction treatment. Split `S3_PUBLIC_URL` from required storage fields and mark it optional with the derived default. Choose one `PIZZORA_ENV` rule: missing/non-production fails the production profile, or it explicitly selects development and therefore is not a production deployment; remove the forbidden-versus-no-error contradiction. Revalidate the complete matrix against current source before calling it complete.

### R-06 — P1: T-02 p95 cannot be computed from the existing duration series

- **Location:** `docs/roadmap/decisions/M6-OD-06_OBSERVABILITY.md` §3 T-02, Indicator-source validation, and Proposed SLOs; §11 criterion 2.
- **Observed:** T-02 claims p95 request latency from existing per-route duration data. The implementation stores only a cumulative duration sum per method/route and request counts. Those values can support a mean over a window, but not a percentile/histogram. The proposed p95 SLO repeats the same unsupported assumption.
- **Expected:** Every selected indicator must be computable from its named existing source within the approved no-duplicate/read-only design, or the package must explicitly propose and gate the new telemetry needed.
- **Reproduction / missing evidence:** `pizzora-api/src/metrics.rs:66-69` accumulates `duration_secs` into a single sum; lines 129-142 render only `pizzora_http_request_duration_seconds_sum`. Request counts are separately available by method/route/status at lines 112-127. No duration buckets, samples, histogram, or percentile source exists; the targeted source search found only the `_sum` series. A sum and count do not identify the 95th percentile.
- **Required correction:** Either replace T-02 and the SLO with an explicitly labeled **mean** derived from `rate(duration_sum) / rate(request_count)` and define its aggregation, or propose an owner-approved duration histogram/raw-sample design with its compatibility, cardinality, implementation scope, and acceptance evidence. Do not describe p95 as sourced from the existing sum. Preserve the corrected T-09 refunds query, T-10 unsequenced gauge, and full-selected-catalog approval gate.

## 4. Authority and non-regression checks

- All three package headers and final sections remain **AWAITING OWNER**; their register summary rows also remain **AWAITING OWNER**.
- All numeric thresholds, SLOs, matrix requirements, and other proposed values remain proposals for owner disposition, not approved policy.
- M6-OD-05 still requires a separate scoped assignment and the stated owner-approved scope amendment/exclusive ownership for added files. M6-OD-06 consistently requires the full selected catalog before any implementation, including raw indicators. M6-OD-07 retains hard predecessors and is distinct from M6-OD-09 production cutover authorization.
- No blanket implementation, database, staging, production, real-payment, real-email, migration, or task-`READY` authorization was found. Optional end-to-end correlation remains an explicit owner-selected design rather than a default claim.
- Closed findings R-03/R-08/R-10/R-11 were rechecked for non-regression; no earlier rejection or re-review text was edited.

## 5. Commands and document validation

All commands ran from `/workspace/pizzabi`. Source inspection was static only.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git branch --show-current`; `git rev-parse HEAD`; `git status --short`; `git worktree list --porcelain` | **PASSED (inspection):** repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115`; concurrent/untracked files and worktrees identified for preservation |
| Complete reads of both prior reviews, all three current packages, full register, and T03/T04/T05/roadmap state | **PASSED (inspection):** all 12 findings evaluated against the actual revised full text and current contracts |
| Current source/config inspection in §6 | **PASSED (static):** exact lanes, listener/bootstrap behavior, duration-sum implementation, storage optionality, environment selector, logging configuration, readiness, correlation writers, and refunds schema checked |
| Python direct config-variable comparison against D-05.5 | **PASSED with residual-gap identification:** no directly read `env.get(...)` variable is now absent verbatim from the matrix; `RUST_LOG` is absent despite being consumed outside `AppConfig::from_env_map` and set in the image |
| Python acceptance-ID row check | **PASSED:** CORS-A/B/C, METRICS-A/B/C, BOOT-A/B/C, SEC-A/B, and MATRIX each have exactly one acceptance row; old dangling 3C/4B references absent |
| Targeted duration telemetry source search | **PASSED (gap demonstration):** only `pizzora_http_request_duration_seconds_sum` was found; no duration histogram/bucket/sample/quantile source exists |
| Refunds schema check in migration `0001` | **PASSED:** `refunds.status` permits PENDING/PROCESSING and `updated_at` exists, supporting T-09's stated query |
| `git diff -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED (scope inspection):** tracked diff is confined to M6-OD-05/06/07 background/options/impact/package entries; no unrelated tracked modification |
| `git diff --check -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED:** exit 0, no whitespace diagnostics |
| `git diff --no-index --check /dev/null <each current package>` | **PASSED for whitespace validation:** each returned expected difference status 1 with no whitespace diagnostics; no check error |
| Python relative-link check over the three packages and register | **PASSED:** 39 relative targets checked, 0 missing; external URLs not fetched |
| Python Markdown/newline/fence/table/trailing-whitespace check | **PASSED:** package line counts 146/180/94; all four scoped documents end with LF, no CRLF, zero fence delimiters, no table-column errors, no trailing whitespace |
| Targeted secret-pattern scan plus full manual read | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates in the three packages; register diff contains no secret values |
| `sha256sum <prior reviews and revised inputs>` | **PASSED (identity capture):** hashes recorded in §6; both prior reviews and revised inputs unchanged during this re-review |
| Complete final re-read and Python structural check of this re-review | **PASSED:** one current verdict (**REJECT**), detailed open findings R-05/R-06 each contain location/observed/expected/reproduction-or-missing-evidence/required-correction fields, tables/trailing whitespace clean, fences balanced, final LF and no CRLF |
| Targeted secret-pattern scan of this re-review | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates |
| `git diff --no-index --check /dev/null docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW_2.md` | **PASSED for whitespace validation:** expected difference status 1 with no whitespace diagnostics or check error |
| Final `git status` and branch/HEAD check | **PASSED (scope inspection):** only this second re-review was added by the reviewer; all pre-existing/concurrent paths, including other review artifacts, preserved; no staging, commits, pushes, or remote operations |

No Markdown linter or application command was run; targeted document checks are not represented as application-test evidence.

## 6. Evidence identity and inspected sources

SHA-256 values at this second re-review:

```text
b81dbd074958a6056e7fdfee958b3c6b619768633e718c92c90632780364df34  prior INDEPENDENT_REVIEW.md
6ad590a8b436659bc6bbe59bae921354c64a897d508b78d15bd37f21b6190ec3  prior INDEPENDENT_REREVIEW.md
fdcd4f75fdaf716e5290d39de8ee1063bb4830dc2a7d82e700714360c7161b7a  M6-OD-05_SECURITY_CONFIGURATION.md
545be33754091a193afc5ff74478804eb5c527a75ea76ebf8f886f6e312dec02  M6-OD-06_OBSERVABILITY.md
7713e48cb84ddccefcb1fa2f5bad4f45071ffc9a185654d4726b67e2572f1627  M6-OD-07_ISOLATED_STAGING.md
716e55e9b3def5011cbf82e0480e5098eabfd55040f7519a1f7cd824ce47c43b  POST_M5_OWNER_DECISIONS.md
```

Current source/contracts inspected as needed:

- `rust/crates/pizzora-config/src/lib.rs` and `storage.rs` for the environment selector, storage enablement/defaults, and optional public-URL derivation.
- `pizzora-api/src/main.rs`, `pizzora-workers/src/main.rs`, and `infra/Dockerfile.rust` for active `RUST_LOG` consumption/default and production listener context.
- `rust/crates/pizzora-api/src/metrics.rs` for duration-sum versus request-count telemetry and the absence of a percentile source.
- `rust/crates/pizzora-workers/src/metrics.rs` for exact lane sets, high-water aliases, and unsequenced backlog semantics.
- `rust/crates/pizzora-db/migrations/0001_core_schema.sql` for T-09's refunds statuses and `updated_at` source.
- Current T03/T04/T05 task documents and `NEXT_MILESTONE_DEPENDENCIES.md` for implementation scope, approval gates, and hard predecessors.
- Current M6-OD-05 bootstrap/worker scope text and M6-OD-07 rollback/staging boundaries for non-regression of R-02/R-03/R-10/R-11/R-12.

## 7. Files, scope, NOT EXECUTED items, and final state

- **File created by this reviewer:** `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW_2.md` only.
- **Other files modified by this reviewer:** none. Both prior reviews, packages, register, task/status files, source, CI, pending M6-OD-04/12 files, and Android schema were not edited.
- **Scope deviations:** none.
- **Git mutations:** no staging, commits, pushes, branch/worktree changes, integration, or remote operations.
- **Application builds, formatting, Clippy, compilation, unit/integration/API tests, and ignored/live tests:** **NOT EXECUTED** — documentation-only decision-preparation re-review; no application change or test authorization applied. Inspected source/tests are not claimed as current passing evidence.
- **Database, Redis, staging, shared/production environment, migration, cleanup, payment, Mailpit/email, container build/publish, deployment, rollback, and CI execution:** **NOT EXECUTED** — prohibited/out of scope.
- **Owner disposition and roadmap/task synchronization:** **NOT EXECUTED** — outside reviewer authority. M6-OD-05/06/07 remain **AWAITING OWNER** and associated task states remain unchanged.
- **Final branch/HEAD and status:** reconfirmed after authoring as `rust-m4-auth` at `1887aa4c47bae1c31bd673167ceba26d8bf37115`; only the authorized second re-review file was added by this reviewer, with all pre-existing and concurrent work preserved.

## 8. Required next gate

Correct R-05 and R-06 while preserving the other ten closures. The production matrix must be genuinely complete/source-accurate, and T-02 plus its SLO must use a computable latency source or an explicitly gated new telemetry design. Another independent re-review must verify the complete corrected documents and current contracts before any owner disposition or implementation/staging/task-`READY` recommendation.
