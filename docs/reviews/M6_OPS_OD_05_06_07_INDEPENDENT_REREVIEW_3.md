# M6-OPS M6-OD-05/06/07 Independent Re-review 3

| Field | Value |
|---|---|
| Current verdict | **ACCEPT** |
| Review date | 2026-12-18 |
| Review type | Third documentation-only independent re-review after narrow R-05/R-06 correction; decision-preparation review only, not owner approval or implementation authorization |
| Baseline | Branch `rust-m4-auth`, HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115` |
| Prior records | `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REVIEW.md`, `M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW.md`, and `M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW_2.md`, all preserved unchanged |
| Current inputs | `docs/roadmap/decisions/M6-OD-05_SECURITY_CONFIGURATION.md`, `M6-OD-06_OBSERVABILITY.md`, `M6-OD-07_ISOLATED_STAGING.md`, and scoped M6-OD-05/06/07 entries in `docs/roadmap/POST_M5_OWNER_DECISIONS.md` |
| Contract inputs | Current M6-OPS-T03/T04/T05 task documents, roadmap state, and current Rust source/config |
| Exclusions | M6-OD-04/12 package content was not reviewed or edited; their concurrent accepted review artifacts were checked only by path/hash/metadata. No implementation, application verification, environment, payment, email, database, CI, remote, or production action occurred |

## 1. Verdict and integration recommendation

**ACCEPT for decision preparation only.** The narrow correction closes R-05 and R-06 without regressing the ten findings already closed in the second re-review. All 12 findings are now closed, and no new acceptance-blocking contradiction was found.

**Integration recommendation:** the orchestrator may proceed with its normal final verification/integration of this documentation set while preserving all three prior reviews and this record. This verdict supports presenting M6-OD-05/06/07 to the owner; it does **not** record an owner disposition, approve a numeric value, make any task `READY`, or authorize implementation, staging, production, payment, email, migration, database, CI, commit, or remote activity. Each owner decision and any later execution remains separately gated.

## 2. R-01 through R-12 closure matrix

| Finding | Closure state | Independent closure evidence |
|---|---|---|
| **R-01 — exact existing metric inventory and lane sets** | **CLOSED** | M6-OD-06 §1 retains dispatched lanes payment/refund/email/broadcast and dead-letter-marked lanes email/broadcast only, matching `pizzora-workers/src/metrics.rs:208-230`. High-water aliases and existing base series remain accurately distinguished from derived gaps. |
| **R-02 — worker listener, task scope, and exclusive ownership** | **CLOSED** | M6-OD-05 D-05.2 and §5 retain the explicit owner-approved T03/T04 scope amendment and synchronization before `READY`, plus orchestrator-assigned exclusive serialized ownership for worker main/http and auth bootstrap. The register repeats the same boundary. |
| **R-03 — bootstrap mutation and one-shot semantics** | **CLOSED, non-regressed** | Repeat password reset/reactivation/OWNER upsert and the absent persisted guard remain documented. BOOT-A/B/C retain independent acceptance, recovery restrictions, credential cleanup, and positive/negative repeat tests. CLI optional profile fields remain source-accurate. |
| **R-04 — independent per-area acceptance IDs** | **CLOSED** | CORS-A/B/C, METRICS-A/B/C, BOOT-A/B/C, SEC-A/B, and MATRIX each retain one acceptance row. Mixed selections remain independent; no combined criterion forces contradictory behavior. |
| **R-05 — complete source-accurate production matrix** | **CLOSED** | `RUST_LOG` is now present with active fallback/image defaults and unsafe-directive handling; `S3_PUBLIC_URL` is a separate optional row with derived default; `PIZZORA_ENV` has one fail-closed production-profile rule. All directly read config variables found by the static comparison are named. See §3.1. |
| **R-06 — computable full selected catalog and identical gates** | **CLOSED** | T-02 and its SLO now explicitly use mean latency with ratio-of-rates aggregation, correct count variants, and zero-request exclusion. No existing-source p95 claim remains in package or register. T-09/T-10 and full-selected-catalog approval gates are preserved. See §3.2. |
| **R-07 — one readiness outcome per condition and no-T02 fallback** | **CLOSED, non-regressed** | Distinct 3× stale/degraded and 10× hard-down/unhealthy thresholds retain precedence. PostgreSQL-down and `healthy=false` win; zero heartbeat after grace becomes UNHEALTHY+503 with a page after hold-down; no-T02 loops retain equal weight. |
| **R-08 — actual labels and sensitive telemetry** | **CLOSED, non-regressed** | Exact numeric status, split lanes, pool state, loop name, bounded `{unmatched}`, current `client_ip` and raw-path handling, owner-selected IP hash/omission, middleware ownership, and redaction tests remain intact. |
| **R-09 — default correlation scope and optional writer path** | **CLOSED, non-regressed** | Default remains worker/event/cycle-only with the request-linkage gap explicit. Optional end-to-end linkage still requires an owner-selected design, named checkout/kitchen/outbox writers, bounded mapping, and compatibility tests; persisted columns remain separately gated. |
| **R-10 — hard T05 predecessors** | **CLOSED, non-regressed** | M6-OD-07 §4 and §7 retain T03/T04/T06 and migration-strategy inputs as hard prerequisites. Any early/reduced-dependency path still requires a separate owner-approved T05 amendment and synchronization. |
| **R-11 — worker-inclusive forward-only rollback** | **CLOSED, non-regressed** | Matched API/worker generation, one worker family, start/stop order, no implicit down migration, schema compatibility, outbox/email quarantine or proof, protected-data checks, queue-safe worker verification, and NO-GO criteria remain unchanged. |
| **R-12 — full-versus-reduced staging boundaries** | **CLOSED, non-regressed** | D-07.2 and the register retain the identical reduced smoke list. §6 item 3 and §7 criterion 2 explicitly make Mailpit and sandbox payment simulation full-option-only; reduced uses neither and records both gaps. |

## 3. Narrow correction evidence

### 3.1 R-05 closure: production matrix and logging configuration

- **`RUST_LOG`:** M6-OD-05 §2 D-05.5 now accurately cites `EnvFilter::try_from_default_env()` with fallback `info,sqlx::query=warn,tower_http=info`, the same value set in the production image, JSON production logs, and compact development logs. Proposed handling rejects or sanitizes unsafe directives with the rejection recorded and startup/redaction tests; it does not describe the current silent fallback as the proposed production policy. This matches `pizzora-api/src/main.rs:211-224`, `pizzora-workers/src/main.rs:96-109`, and `infra/Dockerfile.rust:58-63`.
- **Optional public storage URL:** the standalone `S3_PUBLIC_URL` row marks it optional, allows only valid HTTP(S) values when supplied, and permits the derived `<endpoint>/<bucket>` default. Required endpoint/bucket/region/access/secret fields are in a separate row. This matches `pizzora-config/src/storage.rs:209-216`.
- **Environment selector:** current source defaults a missing value to development (`pizzora-config/src/lib.rs:63-70`). The matrix now distinguishes that current non-production behavior from the production profile: only exactly `production` selects production; anything else is not a production deployment and cannot support a production-readiness claim. A production-intended deployment with any other value must be corrected before launch. There is no longer a forbidden-as-production versus no-error contradiction.
- **Matrix non-regression:** a static extraction of directly read `env.get(...)` names in `lib.rs`, `storage.rs`, and `outbox_crypto.rs` found no variable absent verbatim from the matrix. `RUST_LOG`, which is consumed outside `AppConfig::from_env_map`, is now also present. CLI optional `OWNER_NAME`, `OWNER_PHONE`, and `OWNER_EMPLOYEE_CODE` semantics remain correct.

### 3.2 R-06 closure: mean latency, source variants, and approval gates

- **Mean formula and aggregation:** T-02 now defines `rate(pizzora_http_request_duration_seconds_sum[window]) / rate(pizzora_http_requests_total[window])` and names `pizzora_http_route_requests_total` for the per-route variant. It explicitly sums duration-sum deltas and request-count deltas over the identical window, which correctly handles the status-labeled route-count series by aggregation rather than dividing mismatched individual series.
- **Zero-request handling:** a zero-request window is excluded and is not an alert, avoiding undefined 0/0 behavior and false page/warning outcomes.
- **Source computability:** `pizzora-api/src/metrics.rs:52-69` accumulates request duration sums and request counts; lines 96-127 render global and per-route request counts; lines 129-142 render the duration sum. These support the stated mean. The package explicitly disclaims percentile derivation because no histogram/buckets/samples/quantile source exists.
- **No residual p95 claim:** targeted case-insensitive checks found no literal `p95` and no `configured in-flight limit` in either M6-OD-06 or the register. The remaining percentile references are explicit negations. T-02 and the SLO both say **mean**.
- **Preserved indicators and authorization:** T-09 retains the refunds query using PENDING/PROCESSING and `updated_at`; T-10 retains `pizzora_outbox_unsequenced_total`. Package and register consistently require the full selected catalog before any implementation, including raw indicators and the minimal option's selected subset. All values remain proposals, not approved policy.

## 4. Authority and non-regression checks

- All three package headers/final sections and their register summary rows remain **AWAITING OWNER**.
- All numeric thresholds, SLOs, matrix requirements, and other values remain proposals for owner disposition, not approved policy.
- M6-OD-05 retains its separate scoped-assignment and scope-amendment/exclusive-ownership requirements. M6-OD-06 retains the full-selected-catalog gate before any implementation, including raw indicators. M6-OD-07 retains hard predecessors and is distinct from M6-OD-09 production cutover authorization.
- No blanket implementation, database, staging, production, real-payment, real-email, migration, or task-`READY` authorization was found. Optional end-to-end correlation remains explicitly owner-selected rather than a default claim.
- M6-OD-04/12 packages and their accepted review artifacts were not modified by this reviewer. The scoped tracked diff contains no M6-OD-04/12 path, their package mtimes predate the current correction artifacts, and current hashes are recorded below for preservation. Their contents were not used as evidence for this verdict.
- All three prior M6-OD-05/06/07 review files remain unchanged; the two intermediate-restored edits are present in the actual current documents and were verified directly rather than inferred from the handoff.

## 5. Commands and document validation

All commands ran from `/workspace/pizzabi`. Source inspection was static only.

| Command / check | Result |
|---|---|
| `git rev-parse --show-toplevel`; `git branch --show-current`; `git rev-parse HEAD`; `git status --short`; `git worktree list --porcelain` | **PASSED (inspection):** repository `/workspace/pizzabi`; branch `rust-m4-auth`; HEAD `1887aa4c47bae1c31bd673167ceba26d8bf37115`; concurrent/untracked files and worktrees identified for preservation |
| Complete reads of all three prior reviews, current packages, full register, and T03/T04/T05/roadmap state | **PASSED (inspection):** all 12 findings evaluated against the actual current text and current contracts |
| Current source/config inspection in §6 | **PASSED (static):** environment default, optional public URL, duration sum/global and per-route counts, `RUST_LOG` consumption/fallback/image default, and storage derivation checked |
| Python direct config-variable comparison against D-05.5 | **PASSED:** no directly read `env.get(...)` variable absent verbatim from the matrix; `RUST_LOG` present; separate optional `S3_PUBLIC_URL` row present |
| Targeted M6-OD-06/register text checks | **PASSED:** literal `p95` absent and `configured in-flight limit` absent in both; `mean` present in both; remaining percentile references are explicit negations |
| `git diff --name-only` and `git diff -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED (scope inspection):** only the register is tracked-modified, and its diff is confined to M6-OD-05/06/07 background/options/impact/package entries; no M6-OD-04/12, source, task/status, CI, or Android path appears |
| `git diff --check -- docs/roadmap/POST_M5_OWNER_DECISIONS.md` | **PASSED:** exit 0, no whitespace diagnostics |
| `git diff --no-index --check /dev/null <each current package>` | **PASSED for whitespace validation:** each returned expected difference status 1 with no whitespace diagnostics; no check error |
| Python relative-link check over the three packages and register | **PASSED:** 39 relative targets checked, 0 missing; external URLs not fetched |
| Python Markdown/newline/fence/table/trailing-whitespace check | **PASSED:** package line counts 148/180/94; all four scoped documents end with LF, no CRLF, zero fence delimiters, no table-column errors, no trailing whitespace |
| Targeted secret-pattern scan plus full manual read | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates in the three packages; register diff contains no secret values |
| `sha256sum` and `stat` on prior reviews, current inputs, and preserved M6-OD-04/12 artifacts | **PASSED (identity/scope capture):** hashes recorded in §6; M6-OD-04/12 package mtimes are 2026-12-17 and accepted review artifacts remain separate from the scoped correction diff |
| Complete final re-read and Python structural check of this re-review | **PASSED:** one current verdict (**ACCEPT**), closure rows R-01 through R-12 all present, tables/trailing whitespace clean, fences balanced, final LF and no CRLF |
| Targeted secret-pattern scan of this re-review | **PASSED, heuristic only:** no URI-userinfo, private-key, compact-JWT, or secret-assignment candidates |
| `git diff --no-index --check /dev/null docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW_3.md` | **PASSED for whitespace validation:** expected difference status 1 with no whitespace diagnostics or check error |
| Final `git status` and branch/HEAD check | **PASSED (scope inspection):** only this third re-review was added by the reviewer; all pre-existing/concurrent paths preserved; no staging, commits, pushes, or remote operations |

No Markdown linter or application command was run; targeted document checks are not represented as application-test evidence.

## 6. Current file hashes and inspected sources

SHA-256 values at this third re-review:

```text
b81dbd074958a6056e7fdfee958b3c6b619768633e718c92c90632780364df34  prior INDEPENDENT_REVIEW.md
6ad590a8b436659bc6bbe59bae921354c64a897d508b78d15bd37f21b6190ec3  prior INDEPENDENT_REREVIEW.md
b0d73d67a952f5780b7eb34eed6400b2677a52614e7d0b042941ee6958f7dd50  prior INDEPENDENT_REREVIEW_2.md
89cc9952f189113c649ec6475a8f638cd153e86a62cf055d64ebb2c0050733a2  M6-OD-05_SECURITY_CONFIGURATION.md
ee1db472c479284ebc40d46953095f91a34f55f85ef4025bcd9033843f104eaf  M6-OD-06_OBSERVABILITY.md
7713e48cb84ddccefcb1fa2f5bad4f45071ffc9a185654d4726b67e2572f1627  M6-OD-07_ISOLATED_STAGING.md
c570ecfde02c83bd6618163469c3205fb41029033fe261fd374819b0a181c09d  POST_M5_OWNER_DECISIONS.md
```

Preserved M6-OD-04/12 package and accepted-review artifact hashes (metadata only; their content was not reviewed):

```text
23e23d2c34920f2ea45e25bc7d4a6288145376a8584801766e6d1eeae06110e1  M6-OD-04_WORKER_RELIABILITY.md
83f8d734bd98b91ad8fc73238f3a1a80fb1532e0826dcfe2a86bfa86583b4017  M6-OD-12_M1_T03_CLOSURE_OPTIONS.md
98d2e0d53f1e074b5ba5d95ad300c9af63e6833ac5741d30fda41e3d4dd2532e  M6_OPS_OD_04_12_INDEPENDENT_REVIEW.md
ab3e06ce751f8d91789cbfe09a184acb7e5c15c9f17f0e690e05f707b2a3ffcc  M6_OPS_OD_04_12_INDEPENDENT_REREVIEW.md
4fad86ef85553e2b40eb6879e3fc1d1e1c3fe0182ef2ff64aec778312a9e3ecb  M6_OPS_OD_04_12_INDEPENDENT_REREVIEW_2.md
```

Current source/contracts inspected as needed:

- `rust/crates/pizzora-config/src/lib.rs:63-70` for the development default and production comparison.
- `rust/crates/pizzora-config/src/storage.rs:209-216` for optional `S3_PUBLIC_URL` derivation.
- `rust/crates/pizzora-api/src/metrics.rs:52-69,96-142` for duration-sum and global/per-route request-count variants supporting the mean.
- `pizzora-api/src/main.rs:211-224`, `pizzora-workers/src/main.rs:96-109`, and `infra/Dockerfile.rust:58-63` for `RUST_LOG` consumption, fallback, image default, and output formats.
- Current T03/T04/T05 task documents and roadmap state for implementation scope, approval gates, and hard predecessors.
- Current M6-OD-07 rollback/staging text for non-regression of R-10/R-11/R-12.

## 7. Files, scope, NOT EXECUTED items, and final state

- **File created by this reviewer:** `docs/reviews/M6_OPS_OD_05_06_07_INDEPENDENT_REREVIEW_3.md` only.
- **Other files modified by this reviewer:** none. All three prior reviews, packages, register, task/status files, source, CI, M6-OD-04/12 packages and accepted review artifacts, and Android schema were not edited.
- **Scope deviations:** none.
- **Git mutations:** no staging, commits, pushes, branch/worktree changes, integration, or remote operations.
- **Application builds, formatting, Clippy, compilation, unit/integration/API tests, and ignored/live tests:** **NOT EXECUTED** — documentation-only decision-preparation re-review; no application change or test authorization applied. Inspected source/tests are not claimed as current passing evidence.
- **Database, Redis, staging, shared/production environment, migration, cleanup, payment, Mailpit/email, container build/publish, deployment, rollback, and CI execution:** **NOT EXECUTED** — prohibited/out of scope.
- **Owner disposition and roadmap/task synchronization:** **NOT EXECUTED** — outside reviewer authority. M6-OD-05/06/07 remain **AWAITING OWNER** and associated task states remain unchanged.
- **Final branch/HEAD and status:** reconfirmed after authoring as `rust-m4-auth` at `1887aa4c47bae1c31bd673167ceba26d8bf37115`; only the authorized third re-review file was added by this reviewer, with all pre-existing and concurrent work preserved.

## 8. Next gate

The orchestrator may perform final documentation integration verification and present all three packages to the owner. Preserve this verdict and all prior rejections as history. Owner dispositions, task-status changes, implementation assignments, staging authorization, and any production/cutover decision remain separate mandatory gates; this review grants none of them.
