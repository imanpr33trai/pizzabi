# Next Recommended Task

## Current follow-up after M6-OD-04 architecture approval and M6-OD-05/M6-OD-06 partial decisions with the M6-OD-06 threshold-catalog amendment (2026-12-19)

**Status:** [M6-OPS](milestones/M6-OPS.md) is **approved with amendments** as the active development milestone (owner decisions M6-OD-02/M6-OD-03 in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md)); the owner approved **M6-OD-13 (W-C HYBRID)** and **M6-OD-14 (IN-PLACE EXTENSION)** on 2026-12-17, and **T01's implementation is now complete and integrated at `8540b5d`**. **M6-OD-04 bounded supervisor architecture was approved on 2026-12-18**, but T02 remains `PLANNED` until a separate scoped implementation assignment. **M6-OD-05 is a PARTIAL OWNER DECISION dated 2026-12-18**, not full approval; T03 remains `PLANNED` behind exact CORS-origin and MATRIX approvals plus implementation scope/ownership gates. **M6-OD-06 is a PARTIAL OWNER DECISION dated 2026-12-19 with a same-date threshold-catalog amendment**, not full approval; T04 remains `PLANNED` behind open proposed SLO values plus implementation scope/ownership/verification/review gates. M6-OPS is 2/8 completed, 0 ready, 4 planned, 2 blocked; the milestone remains distinct from any production deployment authorization, and no production-readiness claim is made.

**Recommended next work — no M6-OPS implementation without task-specific scoped assignments and remaining owner decisions.** M6-OD-04 design approval does not start T02, M6-OD-05 partial design selections do not start T03, and the M6-OD-06 threshold-catalog amendment does not start T04; all remaining work is gated:

- **M6-OD-04 (worker supervisor architecture) → [M6-OPS-T02](tasks/M6-OPS-T02.md):** **APPROVED 2026-12-18** for the bounded supervisor design only. T02 remains `PLANNED`; no implementation without a separate scoped assignment and exact exclusive file ownership.
- **M6-OD-05 (security/config policy) → [M6-OPS-T03](tasks/M6-OPS-T03.md):** **PARTIAL OWNER DECISION 2026-12-18**, not full approval. CORS-A is direction only with exact origins deferred and no domain or empty allowlist approved; METRICS-A selects private/loopback binding for both API and worker `/metrics` listeners as design policy only; BOOT-A selects guarded one-shot CLI design policy with production `BOOTSTRAP_OWNER_*` fail-fast behavior, fresh-database or explicit recovery, existing-email refusal outside recovery, credential cleanup, and repeat tests; SEC-A selects fail-fast validation/redaction across all production-required families; MATRIX is direction only with no row or value approved. T03 remains `PLANNED`: exact CORS origins, explicit matrix approval, a separate scoped implementation assignment, and the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` remain gates before implementation or `READY`. Exact metrics deployment/listener topology is later scoped with M6-OD-07.
- **M6-OD-06 (observability thresholds/alert policy) → [M6-OPS-T04](tasks/M6-OPS-T04.md):** **PARTIAL OWNER DECISION 2026-12-19 with same-date threshold-catalog amendment**, not full approval. Expanded observability/D-06.2 direction, Health Option A/current worker behavior with the existing `HEALTHY`/`UNHEALTHY` mapping and no response-shape compatibility change, `client_ip` hashing with raw paths replaced by route template or unmatched, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved. Proposed SLO values remain OPEN, no SLO is approved, and that unresolved status is recorded as an explicit T08 limitation and a later optional decision. The package's proposed Health Option B and no-T02 fallback remain request-time history and do not imply M6-OD-04 implementation. No implementation, deployed dashboard, alert deployment, external platform adoption, schema change, or environment access is authorized. T04 remains `PLANNED`: a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, verification, and independent review remain gates before implementation or `READY`.
- **M6-OD-07 (isolated staging authorization) → [M6-OPS-T05](tasks/M6-OPS-T05.md):** remains `PLANNED`; no implementation or environment execution.
- **M6-OD-08 (UD-06 owner/DBA evidence/declaration) → [M6-OPS-T07](tasks/M6-OPS-T07.md)** and **M6-OD-09 (cutover authorization boundary) → [M6-OPS-T08](tasks/M6-OPS-T08.md):** both remain `BLOCKED`.
- **M6-OD-10 (committed-COD treatment)** and **M6-OD-11 (Worker Expiry Phase 2)** remain exclusions, not work items.
- **M6-OD-12 (M1-T03 absorption/closure disposition):** M1-T03 remains `PLANNED` even though T01's global contract evidence is complete — its status change remains an orchestrator/owner action. Evidence note: [M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md).
- **M6-OD-01 (broader M5 exit/owner acceptance)** remains a separate owner decision and a future T08 gate input.

**M6-OPS-T01 is `COMPLETED` for its full authorized scope (2026-12-17):** global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension, integrated at `8540b5ddca7054eb3968d2197871821687489a38` — OpenAPI coverage 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic workspace 168/0/135 (the 135 ignored tests were not passing and not executed); fmt/Clippy/check PASS; independent review **ACCEPT** ([report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)) after correction of the implementation report ignored count from 121 to 135. The accepted preparation baseline (99/103) is preserved as history; this is completed implementation evidence, not preparation.

**M6-OPS-T06 is `COMPLETED` for its authorized scope (2026-12-16):** the [residual evidence matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) (32 rows: 20 PRESENT / 9 GAP / 3 EXCLUDED) was accepted by independent re-review ([review](../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md)) after an initial REJECT → documentation-only correction → re-review ACCEPT. No new test implementation or runtime work occurred; all execution figures in it are historical citations; its GAP rows (M6OPS-EV-011, EV-014, EV-016, EV-024–029) remain open and unexecuted; its EXCLUDED rows (EV-030–032) remain owner-gated. Any new tests or gap-closing work require a separate scoped assignment.

**Explicitly gated (do not start without the orchestrator's scoped assignment):**

- [M6-OPS-T01](tasks/M6-OPS-T01.md) — `COMPLETED` for its full authorized scope at `8540b5d`; no further implementation work remains for this task. M1-T03 closure/status remains a separate orchestrator/owner action (M6-OD-12).
- [M6-OPS-T02](tasks/M6-OPS-T02.md) — `PLANNED`; M6-OD-04 bounded supervisor architecture approved 2026-12-18, but no implementation without a separate scoped assignment and serialized T02/T04 shared-file ownership.
- [M6-OPS-T03](tasks/M6-OPS-T03.md) — `PLANNED`; M6-OD-05 is only a partial decision, with exact CORS origins and explicit MATRIX approval still required, plus a separate scoped implementation assignment and required T03/T04 scope amendment and exclusive serialized worker `http.rs`/`main.rs` ownership before implementation or `READY`; no implementation.
- [M6-OPS-T04](tasks/M6-OPS-T04.md) — `PLANNED`; M6-OD-06 is a partial owner decision with threshold catalog T-01–T-10 approved and proposed SLO values OPEN, with a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02, verification, and independent review still required before implementation or `READY`; no implementation.
- [M6-OPS-T05](tasks/M6-OPS-T05.md) — `PLANNED`, gated on M6-OD-07 (isolated staging authorization); no environment execution.
- [M6-OPS-T07](tasks/M6-OPS-T07.md) — `BLOCKED` on M6-OD-08 (UD-06 owner/DBA evidence/declaration).
- [M6-OPS-T08](tasks/M6-OPS-T08.md) — `BLOCKED` on M6-OD-09 (cutover authorization boundary).

**Scope restrictions (unchanged):** no production deployment/cutover, production DB, unauthorized shared environment, schema migration (including supervisor/lease-fencing changes without separate authorization), committed-COD behavior change, Worker Phase 2, or unrelated feature work. Do not mark any task `READY` until the owner decision and prerequisites specific to its next scope are satisfied.

## M5 state (unchanged by this registration)

The owner accepted M5 for exit at current scope on 2026-12-14 in [M5_OWNER_ACCEPTANCE.md](../reviews/M5_OWNER_ACCEPTANCE.md). UD-10 (`127ca1b`), UD-11 (`47633642`), the bounded CPN-05/SLOT-04 expiry-release scope (`57431b4`), and the owner-authorized 2026-12-16 M5-T08 parent consolidation (`891748b`) are complete and integrated. The current parent record is [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md).

**Still-open owner decisions:** broader M5 exit/owner acceptance (M6-OD-01), committed-COD cancellation coupon treatment (M6-OD-10), and any Worker Expiry Phase 2 scope (M6-OD-11) — none is authorized by the bounded CPN-05/SLOT-04 work, M5-T08 parent completion, or the M6-OPS registration. Durable server undo, new mutation routes, mandatory preconditions before rollout approval, a quote table, quote-required checkout, and worker Phase 2 remain unauthorized without further explicit owner decisions.

## State at this handoff

- **M6-OPS-T01 implementation completed (2026-12-17)** — integrated at `8540b5ddca7054eb3968d2197871821687489a38` under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension: OpenAPI coverage 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [M6_OPS_T01_WEBSOCKET_CONTRACT.md](../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic workspace 168/0/135 (ignored tests not passing, not executed); fmt/Clippy/check PASS; independent review **ACCEPT** ([report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)) after correction of the implementation report ignored count from 121 to 135. The prior preparation baseline (82/82/103/103 inventory, strict 79/99, parity 99/103, three missing paths, R01–R82 matrix) is preserved as history: [preparation](../reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md), [preparation review](../reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md). M1-T03 closure evidence: [M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md); M1-T03 itself remains `PLANNED` (M6-OD-12).
- **M6-OD-06 threshold-catalog amendment recorded (2026-12-19)** — T-01–T-10, including proposed indicators, numeric thresholds, windows/evaluation, startup grace, hold-downs, and escalation, are approved exactly as in the reviewed package as threshold policy; proposed SLO values remain OPEN with no SLO approved and are recorded as an explicit T08 limitation and later optional decision. The overall decision remains a partial owner decision: Expanded direction, Health Option A/current behavior, `client_ip` hashing, worker/event/cycle correlation, and the threshold catalog are approved; SLOs remain unresolved. No implementation, dashboard, alert deployment, platform adoption, schema change, or environment access is authorized; T04 remains `PLANNED` behind scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review.
- **M5-T08 parent completed (2026-12-16)** — the owner authorized final parent consolidation at the latest verified HEAD. Final HEAD `891748b`: fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **160/0/135**, and final serial live matrix **118/0** at loopback disposable PG 18.7. The test-only VAL-03 correction (21/2) was independently **ACCEPT** and pins UD-11's PUT-only additive mutation object. Final inventory zero test DBs/non-idle sessions; no secret persisted. [M5-T08](tasks/M5-T08.md) is `COMPLETED`; broader M5 owner acceptance, committed-COD treatment, Worker Phase 2, order version/status-history/audit, contention, and paging remain separate/unauthorized. Evidence: [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md).
- **CPN-05/SLOT-04 completed (2026-12-15)** — the owner authorized bounded, test-only expiry-release assertions. Integration `57431b4`: workers test **+48/−0**; review REJECT for persisted secrets, redaction correction, and re-review **ACCEPT**. Review evidence: focused expiry live **1/0** (3 filtered), full workers live **4/0**, hermetic workers **4/0 with 4 ignored**, targeted workers Clippy PASS, local stable toolchain 1.100.1. Orchestrator integration-tree verification: fmt PASS, workspace Clippy PASS, hermetic workspace **160/0/135**, selected serial live regressions workers 4/0, coupons 4/0, delivery 5/0, checkout lifecycle 2/0, zero-total 6/0 (**21/0**); current-run leftover `pizzora_it_8c2a2a89ab0c` dropped by exact name with final zero. [M5-T05](tasks/M5-T05.md) and [M5-T06](tasks/M5-T06.md) are `COMPLETED`; committed-COD behavior, Worker Phase 2, order version/status-history/audit, contention, and paging remain separate/unauthorized. Evidence: [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md).
- **T08.2 completed (2026-12-14)** — final exact-SHA commerce matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424`: static/hermetic **155 passed / 0 failed / 114 ignored across 56 groups**, live **97/0**, independent review **ACCEPT** with no P0/P1/P2 findings. All 48 routes have evidence or explicit blocked limitations. Final disposable DB inventory is zero after exact-name cleanup. Evidence: [M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-2 completed (2026-12-13)** — quote-only early guard rejects `items=[]` with direct `400 EMPTY_CART` and the accepted Kotlin message, before feature checks, parsing, DB acquisition, address lookup, and zone resolution. Nonempty quote and Q-1 behavior are unchanged; empty cart validation remains a separate canonical 200 response. Implementation `fb8e6b2`; independent review **ACCEPT** `d1d1917`; integration merge `9be12ad`. Final hermetic **155/0/109 across 55 groups**, selected live **47/0**, fmt/Clippy exit 0. Evidence: [M5_Q2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-1 completed (2026-12-12)** — delivery-minimum quote enforcement at the established zone boundary, with the checkout's exact `422 DELIVERY_MIN_ORDER_NOT_MET` message/detail and pickup/unserviceable behavior preserved. Implementation `d83f2e6`; independent review **ACCEPT** `3d2dcaa`; integration merge `14e79f0`. Final hermetic **155/0/108 across 54 groups**, selected live **46/0**, fmt/Clippy exit 0. Evidence: [M5_Q1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).
- **D-01/T07-ZERO-TOTAL resolved (2026-12-12)** — approved Option A contract documentation and six focused live tests covering ZT-A-01…12, with no production behavior change. Implementation `b4a6a1a`; independent review **ACCEPT** `6cae44d`; merge `7e1d06e`. Final hermetic **155/0/105 across 53 groups**, selected live **43/0**, fmt/Clippy exit 0. Evidence: [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md). M5-T07 was subsequently `COMPLETED`.
- **[B-20.1](tasks/B-20.1.md) and [M5-T03](tasks/M5-T03.md) `COMPLETED` (2026-12-12)** — the Rust-only exact-array rejection is removed and custom config-owned selections are accepted across all four entry points; ownership/activity/per-half checks remain. Independent review **ACCEPT WITH LIMITATIONS** `4595c1a` retained three P3 records. Merge `750f061`; final hermetic **155/0/99 across 52 groups**, selected live **37/0**, fmt/Clippy exit 0. VAL-05 is complete, closing M5-T03. Evidence: [M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).
- **D-01/T07-ZERO-TOTAL accepted and integrated (2026-12-12)** — accepted Option A contract documentation plus six focused live tests covering ZT-A-01…12; independent review **ACCEPT** `6cae44d`; merge `7e1d06e`; final hermetic **155/0/105 across 53 groups**, selected live **43/0**, fmt/Clippy exit 0. No production change.
- **[B-20.2](tasks/B-20.2.md) `COMPLETED` (2026-12-11)** — inactive-existing modifiers now produce direct 400 `*_UNAVAILABLE` on hard paths and soft 200 issues on validate; public display stays active-only and foreign behavior is preserved. Initial review `REQUEST CHANGES` was corrected at `91d11a`; independent re-review **ACCEPT** `a119fcdc`; merge `fe8ac50`. Final hermetic **155/0/95 across 51 groups**, selected live **33/0**, fmt/Clippy exit 0. Evidence: [M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).
- **[Q-3](tasks/Q-3.md) `COMPLETED` (2026-12-11)** — plural `422 CART_ITEMS_UNAVAILABLE` implemented on quote and checkout; quote includes first-issue message + `issue_code`/`product_id`, checkout includes the issue message with empty details. Implementation `4eadf47`; independent **ACCEPT** `03865ff`; final hermetic **155/0/93 across 50 groups**, focused live **12/0**, fmt/Clippy exit 0. Evidence: [M5_Q3_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-PLAN-REVIEW](BLOCKED.md) `RESOLVED`** — the owner approved the M5 plan as written (D-05). Q-1 and Q-2 are complete. D-01 Option A and D-02 Phase 1 closure are also approved; no UD-10/UD-11 or worker Phase 2 work is authorized. T08.2 is complete with independent **ACCEPT**.
- **[M5-T08.1](tasks/M5-T08.1.md) `COMPLETED`** — independently verified baseline (48-route inventory, deterministic fixtures, offline harness) under `rust/crates/pizzora-api/tests/common/m5/`.
- **[M5-T08](tasks/M5-T08.md) `COMPLETED` (2026-12-16)** — final parent consolidation at `891748b`; final exact-HEAD static/hermetic/live evidence reconciles all M5 tasks, UD-10/UD-11, and bounded CPN-05/SLOT-04 work.
- **[M5-T01](tasks/M5-T01.md) `COMPLETED`** (2026-12-07) — hermetic slice (`tests/m5_catalog_contracts.rs`, 6 tests) plus live verification (`tests/pg18_m5_catalog.rs`, 5 tests, 5/0 passed serially).
- **[M5-T06](tasks/M5-T06.md) `COMPLETED` (2026-12-15)** — reviewed live scope was independently **ACCEPT** on 2026-12-08; the separately authorized bounded SLOT-04 expiry-release assertions were reviewed **ACCEPT** and integrated at `57431b4`.
- **[M5-T05](tasks/M5-T05.md) `COMPLETED` (2026-12-15)** — CPN-01–04 live evidence was independently **ACCEPT** on 2026-12-08; the separately authorized bounded CPN-05 expiry-release assertions were reviewed **ACCEPT** and integrated at `57431b4`. Evidence: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md) and [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T02](tasks/M5-T02.md) `COMPLETED`** — current-contract CART-01/04 evidence was independently **ACCEPT** on 2026-12-08; UD-11's version behavior was later implemented and integrated at `47633642`. Evidence: [reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T03](tasks/M5-T03.md) `COMPLETED` (2026-12-12)** — VAL-01–05 completed after the independently accepted B-20.2/B-20.1 reconciliations. Evidence: [reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T04](tasks/M5-T04.md) `COMPLETED` (2026-12-14)** — QUOTE-01–04 completed under UD-10 Option D, integrated at `127ca1b`. Evidence: [reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T07](tasks/M5-T07.md) `COMPLETED` (2026-12-10)** — current-contract CHK-01..06 independently **ACCEPT**; Q-3/B-20/D-01 and UD-10 evidence subsequently completed. D-02 closes worker expiry at Phase 1 scope and does not authorize Phase 2. Evidence: [reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains.** The formerly gated pre-DB checkout paths are now covered by the completed T07/T02/T03/T04 evidence; do not invent new hermetic scope without a separate owner authorization.
- **Hermetic workspace state after Q-3 + B-20.2 + B-20.1 + D-01 + Q-1 + Q-2 + T08.2:** **155 passed / 0 failed / 114 ignored across 56 groups** under the owner-authorized stable 1.100.1 toolchain. T08.2 added five ignored inventory/recipe tests to the prior 109-ignored baseline. Bounded CPN-05/SLOT-04 integration verification was **160 passed / 0 failed / 135 ignored**; final M5-T08 parent verification is **160 passed / 0 failed / 135 ignored** plus final serial live **118/0** at `891748b`.

## Why T07 was not complete at its earlier snapshots

All executable current-contract CHK-01..06 evidence was independently accepted. Q-3, B-20.2, B-20.1, D-01/T07-ZERO-TOTAL, Q-1, Q-2, and UD-10 quote verification were resolved, with UD-10 implemented and integrated at `127ca1b`. D-01 Option A approved the existing final-payable-total behavior and required only documentation/tests. D-02 closed worker expiry at Phase 1 scope and explicitly did not authorize Phase 2. **M5-T07 is `COMPLETED`.** No real-money payment action is authorized.

## Historical disposable PostgreSQL environment (2026-12-07 recipe; credentials redacted 2026-12-15)

The owner authorized the M5 disposable live phase with "proceed to next task". Boundary stays strict: loopback-only, disposable, current-run test resources only, fresh fixtures, serial execution, environment identity captured per run, **never production or a production clone**. New live execution requires a current orchestrator-granted slot; do not reuse this historical recipe as blanket authorization.

- **Identity at the time:** PostgreSQL **18.7** (PGDG `18.7-1.pgdg24.04+5`), cluster `18/main`, 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Version delta: the historical M2/M4 environment was 18.6; 18.7 is the newer minor of the same major — recorded, not silent.
- **Connection handling:** credentials and `JWT_SECRET` values were supplied through secure local injection and are intentionally redacted here. Do not restore plaintext disposable passwords into repository documentation.
- **Pre-flight before any live run:** `pg_lsclusters` online, zero current-run test databases, zero active non-idle DB sessions. If the sandbox reset removed PostgreSQL or another session is active, report BLOCKED to the orchestrator instead of reprovisioning or interfering yourself.
- **Bootstrap recipe (historical operational mechanics; secret values intentionally omitted):**
  1. `sudo install -d /usr/share/postgresql-common/pgdg && sudo curl -fsS -o /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc https://www.postgresql.org/media/keys/ACCC4CF8.asc`
  2. `echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] http://apt.postgresql.org/pub/repos/apt noble-pgdg main" | sudo tee /etc/apt/sources.list.d/pgdg.list`
  3. `sudo apt-get update && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y postgresql-18`
  4. `sudo pg_ctlcluster 18 main start`
  5. Create the disposable role/admin database with an orchestrator-approved, securely injected password; do not paste credentials into documentation.
  6. Verify service identity with the injected connection without echoing it.
- **Test invocation pattern (established):** `cargo test -p pizzora-api --test <suite> --all-features --locked -- --ignored --test-threads=1` — each test gets a fresh migrated `pizzora_it_<12hex>` database via `setup_pool()`; clean only verified current-run resources by exact name. No broad cleanup; never drop `pizzora_admin` or any role.
- Run from `rust/` with the repository-selected **stable** toolchain (`rust/rust-toolchain.toml`; historical stable 1.100.1 with rustfmt/clippy). Historical evidence recorded under 1.88.0 remains valid for those runs; do not rewrite it.

## Historical T07 scope summary

- **Accepted:** all executable current-contract CHK-01..06 evidence, including worker-driven expiry via `WorkerRuntime::run_all_once`. The separately authorized 2026-12-15 bounded scope added coupon/slot reservation expiry-release and `EXPIRE_RELEASE` ledger assertions at `57431b4`.
- **Worker Phase 2:** **not authorized (D-02).** Order version bump, `order_status_history`, `audit_log` assertions, multi-worker contention, and paging remain not covered and not authorized. The bounded CPN-05/SLOT-04 work does not reopen Phase 2.
- **T07-ZERO-TOTAL:** **resolved** — D-01 Option A implemented as documentation/tests only; independent **ACCEPT** `6cae44d`; merged hermetic **155/0/105 across 53 groups**, selected live **43/0**.
- **Q-3:** **resolved** — implementation `4eadf47`, independent **ACCEPT** `03865ff`, final live **12/0**.
- **B-20.2:** **resolved** — independent re-review **ACCEPT** `a119fcdc`; merged hermetic **155/0/95 across 51 groups**, selected live **33/0**.
- **B-20.1:** **resolved** — independent review **ACCEPT WITH LIMITATIONS** `4595c1a`; merged hermetic **155/0/99 across 52 groups**, selected live **37/0**.
- **Q-1:** **resolved** — implementation `d83f2e6`, independent **ACCEPT** `3d2dcaa`; merged hermetic **155/0/108 across 54 groups**, selected live **46/0**.
- **Still gated:** UD-10 (`127ca1b`) and UD-11 (`47633642`) are complete; CPN-05/SLOT-04 expiry-release assertions are complete at `57431b4`; M5-T08 parent is complete at `891748b`. Worker Phase 2, committed-COD behavior, and broader owner acceptance remain gated without further owner decisions.

## Verification record (2026-12-16, M5-T08 final parent consolidation + VAL-03 correction)

- Owner authorized final parent-level consolidation at the latest verified HEAD on 2026-12-16. Final HEAD: `891748b3025d051cb154b2da64c67c4885cc099c`; branch `rust-m4-auth`; live HTTPS remote matched after publication.
- Commit `891748b` contains only `rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs` (**21 added / 2 deleted**) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md). The independent review was **ACCEPT**: the correction adds `assert_ud11_mutation_stripped_cart_equality`, requiring UD-11's accepted `mutation` object on PUT, its absence on GET, removal of only that key, and exact remaining-body equality.
- Exact-HEAD static/hermetic gates: fmt PASS; workspace Clippy PASS; `cargo check --workspace --all-features --locked` PASS; hermetic workspace **160 passed / 0 failed / 135 ignored**. The ignored tests are not passing.
- Final serial live matrix at the same HEAD passed **118 passed / 0 failed**, including catalog 5, cart core 2, cart persistence/concurrency 2, cart validation 3, coupons 4, delivery 5, quote core 2, quote/checkout consistency 3, checkout idempotency residue 3, checkout inventory race 3, checkout lifecycle 2, checkout snapshots 4, Phase 8 6, Q-1 3, Q-2 1, Q-3 3, B-20.1 4, B-20.2 2, zero-total 6, inventory/recipe 5, HTTP contracts 17, VAL-03 legacy 1, VAL-03 Phase 8 1, VAL-04 4, UD-10 10, UD-11 11, workers 4, capture/webhook 1, and retry 1.
- Environment: loopback disposable PostgreSQL **18.7** at `127.0.0.1:5432`, admin DB `pizzora_admin`, canonical live configuration with no `JWT_SECRET`, zero preflight test DBs/non-idle sessions, fresh isolated `pizzora_it_%` databases, and no secrets persisted. Final current-run leftover `pizzora_it_c81d91030dc2` was verified as a 12-migration disposable DB and dropped exact-name; final zero test DBs/sessions.
- Operational history preserved: rustfmt/clippy component installation was environment-only; first live attempt failed before DB creation from empty `DATABASE_URL`; second live attempt reached UD-10 L05 and failed `400 QUOTE_INVALID` versus `409 QUOTE_STALE` because `JWT_SECRET` was set when UD-10 requires no/default secret, with DB `pizzora_it_2b0570f36b13` verified/dropped; stale unrelated `pizzora_it_a819ad720744` was verified and dropped. CI-pinned 1.88.0 was **NOT EXECUTED**.
- T08.1/T08.2, T01–T07, UD-10 `127ca1b`, UD-11 `47633642`, and CPN-05/SLOT-04 `57431b4` are reconciled. [M5-T08](tasks/M5-T08.md) is `COMPLETED`; broader M5 owner acceptance remains separate.
- Evidence: [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md).

## Verification record (2026-12-15, bounded CPN-05/SLOT-04 expiry release + integration)

- Owner authorized bounded, test-only expiry-release assertions on 2026-12-15. Implementor A changed only `rust/crates/pizzora-workers/tests/pg18_workers.rs` (**48 added / 0 deleted**) after `WorkerRuntime::run_all_once()`.
- Assertions: coupon reservation `EXPIRED`/`expires_at NULL`; coupon `usage_count=0`; scheduled-slot reservation `EXPIRED`/`expires_at NULL`; exactly one `EXPIRE_RELEASE` ledger row for the seeded order/ingredient with deltas `0`/`-200`; existing slot decrement assertion unchanged.
- Independent review initially **REJECT** for persisted disposable DB URI/password and test JWT in the implementation report. The correction redacted all such values while preserving evidence; independent re-review was **ACCEPT** with the 48-line patch unchanged.
- Independent verification: focused expiry live **1/0** (3 filtered), full workers live **4/0**, hermetic workers **4/0 with 4 ignored**, targeted workers Clippy PASS; local stable toolchain **1.100.1**.
- Orchestrator integration-tree verification at `57431b4`: fmt PASS, workspace Clippy PASS, hermetic workspace **160/0/135**, and selected serial live regressions workers 4/0, coupons 4/0, delivery 5/0, checkout lifecycle 2/0, zero-total 6/0 (**21/0**).
- Environment: loopback disposable PG **18.7** at `127.0.0.1:5432`, admin DB `pizzora_admin`; preflight zero test DBs/non-idle sessions; current-run leftover `pizzora_it_8c2a2a89ab0c` dropped by exact name with final zero; no secrets persisted.
- Git: local HEAD and live HTTPS remote ref matched `57431b4d52c1596430992a7b7372a993a641490e`. The initial SSH host-key check failed before any connection, so publication used the existing GitHub credential mechanism over HTTPS; `origin` still uses SSH. No secret is recorded.
- Boundaries: committed-COD behavior, Worker Phase 2, order version/status-history/audit, contention, and paging remain not covered/not authorized. *(Historical status at that record: [M5-T08](tasks/M5-T08.md) was still `PLANNED`; it was completed on 2026-12-16.)*
- Evidence: [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md), [M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md](../reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md), and [M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md](../reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md).

## Verification record (2026-12-14, T08.2 final exact-SHA matrix + independent review)

- Owner authorized final-matrix execution on 2026-12-14 at exact SHA `4e29d7f2c332a0c49e9e04a9dc911859c7563424`.
- Static/hermetic verification passed: workspace **155 passed / 0 failed / 114 ignored across 56 groups**; focused contracts catalog **6/0**, coupons **3/0**, delivery **4/0**, commerce **17/0**.
- Serial live matrix passed **97/0** across catalog, cart, validation, coupons, delivery, quote, checkout, Phase 8, Q-1/Q-2/Q-3, B-20.1/B-20.2, D-01, owner inventory/recipes, HTTP contracts, VAL-03, four dedicated VAL-04 processes, workers, capture, and retry.
- All 48 `COMMERCE_ROUTES` have executed evidence or explicit blocked limitations. UD-10/UD-11 remain blocked. CPN-05/SLOT-04 remain PARTIALLY SATISFIED. Worker Phase 2 remains unauthorized.
- Independent review **ACCEPT** reproduced the exact matrix with no P0/P1/P2 findings; four P3 records retained. Review-run leftovers were dropped by exact name, and final `pizzora_it_%` count is zero.
- Evidence: [final matrix report](../reviews/M5_T08_2_FINAL_MATRIX_REPORT.md), [independent review](../reviews/M5_T08_2_FINAL_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-13, Q-2 implementation + independent review + final integration)

- Implementation `fb8e6b2` adds only a quote-boundary early guard rejecting `items=[]` with direct `400 EMPTY_CART` and the accepted Kotlin message. It runs before feature checks, parsing, DB acquisition, address lookup, and zone resolution. Nonempty quote and Q-1 delivery-minimum behavior are unchanged; cart validation remains a separate canonical 200 response.
- Independent review **ACCEPT** `d1d1917` found no P0/P1/P2 findings; two P3 observations retained. Independent live rerun: Q-2 focused **1/0**, quote core **2/0**, cart validation **3/0**.
- Integration merge `9be12ad` preserves implementation/review history.
- Orchestrator merged-state verification: fmt/Clippy exit 0; hermetic **155 passed / 0 failed / 109 ignored across 55 groups**; selected live **47/0** (Q-2 focused 1, Q-1 focused 3, quote core 2, quote/checkout consistency 3, B-20.2 2, D-01 zero-total 6, B-20.1 4, cart validation 3, Q-3 3, checkout snapshots 4, cart core 2, cart persistence/concurrency 2, VAL-03 2, four dedicated VAL-04 processes 4, Phase 8 reorder 6).
- The first live attempt was blocked by a sandbox reset that removed PostgreSQL/client tools; the orchestrator restored the authorized disposable 18.7 environment using the documented recipe. Test DB `pizzora_it_75fab3135ffe` was dropped by exact name; zero `pizzora_it_%` databases remain.
- Evidence: [implementation report](../reviews/Q2_EMPTY_CART_IMPLEMENTATION.md), [independent review](../reviews/M5_Q2_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-12, Q-1 implementation + independent review + final integration)

- Implementation `d83f2e6` adds only quote delivery-minimum enforcement at the established zone boundary: pre-discount `evaluated.subtotal_paise` against zone `min_order_paise`, with the checkout's exact `422 DELIVERY_MIN_ORDER_NOT_MET` message/detail and pickup/unserviceable behavior preserved. Q-2 behavior and checkout are unchanged.
- Independent review **ACCEPT** `3d2dcaa` found no P0/P1/P2 findings; three P3 observations retained. Independent live rerun: Q-1 focused **3/0**, quote core **2/0**, quote/checkout consistency **3/0**, B-20.2 **2/0**.
- Integration merge `14e79f0` preserves implementation/review history.
- Orchestrator merged-state verification: fmt/Clippy exit 0; hermetic **155 passed / 0 failed / 108 ignored across 54 groups**; selected live **46/0** (Q-1 focused 3, quote core 2, quote/checkout consistency 3, B-20.2 2, D-01 zero-total 6, B-20.1 4, cart validation 3, Q-3 3, checkout snapshots 4, cart core 2, cart persistence/concurrency 2, VAL-03 2, four dedicated VAL-04 processes 4, Phase 8 reorder 6).
- The first live attempt was blocked by a sandbox reset that removed PostgreSQL; the orchestrator restored the authorized disposable 18.7 environment using the documented recipe. Test DBs `pizzora_it_8dc6d48dacdb` and `pizzora_it_43240a624e5c` were dropped by exact name; zero `pizzora_it_%` databases remain.
- Evidence: [implementation report](../reviews/M5_Q1_IMPLEMENTATION_REPORT.md), [independent review](../reviews/M5_Q1_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-12, D-01 implementation + independent review + final integration)

- Approved D-01 Option A required no production behavior change. Implementation `b4a6a1a` added the accepted-contract record, implementation/test evidence, and six focused live tests covering ZT-A-01…12.
- Independent review **ACCEPT** `6cae44d` verified the exact three-file scope, contract wording, no production change, in-memory gateways only, and DB/payment/outbox assertions. No P0/P1/P2 findings; three P3 records retained.
- Non-FF integration merge `7e1d06e` preserves implementation/review history.
- Orchestrator merged-state verification: fmt/Clippy exit 0; hermetic **155 passed / 0 failed / 105 ignored across 53 groups**; selected live **43/0** (zero-total 6, B-20.1 4, B-20.2 2, cart validation 3, Q-3 3, quote core 2, quote/checkout consistency 3, checkout snapshots 4, cart core 2, cart persistence/concurrency 2, VAL-03 2, four dedicated VAL-04 processes 4, Phase 8 reorder 6).
- `T07-ZERO-TOTAL` is resolved; *(historical status at that record: M5-T07 still awaited UD-10, which was later completed.)*
- Test DB `pizzora_it_59b085b2c726` was dropped by exact name; zero `pizzora_it_%` databases remain.
- Evidence: [contract](../reviews/T07_ZERO_TOTAL_OPTION_A_CONTRACT.md), [implementation evidence](../reviews/T07_ZERO_TOTAL_OPTION_A_TEST_EVIDENCE.md), [independent review](../reviews/M5_D01_ZERO_TOTAL_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-12, B-20.1 implementation + independent review + final integration)

- Implementation `f14f97b` removed only the active-config exact left/right array-equality rejection; ownership, present-inactive continuation, and all canonical per-half checks remain.
- Independent offline/source review and live verification produced **ACCEPT WITH LIMITATIONS** `4595c1a`: focused matrix **4/0**, existing cart-validation matrix **3/0**, B-20.2 regression **2/0**; no P0/P1/P2 findings.
- Three P3 records are retained: custom-selection wording accuracy, the verified pre-existing hard-path limit/overlap 400 `VALIDATION_ERROR` mapping gap (separate future item), and coverage of canonical limit/overlap cases on validate/hard-replace but not also quote/checkout.
- Non-FF integration merge `750f061` preserves implementation/review history.
- Orchestrator merged-state verification: fmt/Clippy exit 0; hermetic **155 passed / 0 failed / 99 ignored across 52 groups**; selected live **37/0** (B-20.1 4, B-20.2 2, cart validation 3, Q-3 3, quote core 2, quote/checkout consistency 3, checkout snapshots 4, cart core 2, cart persistence/concurrency 2, VAL-03 2, four dedicated VAL-04 processes 4, Phase 8 reorder 6).
- VAL-05 and M5-T03 are therefore complete; [M5-T03.md](tasks/M5-T03.md) records the transition.
- Test DBs `pizzora_it_2457572d51e2` and `pizzora_it_34adbcf5e29d` were dropped by exact name; zero `pizzora_it_%` databases remain.
- Evidence: [implementation report](../reviews/M5_B201_IMPLEMENTATION_REPORT.md), [independent review](../reviews/M5_B201_INDEPENDENT_REVIEW.md), [orchestrator acceptance](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-11, B-20.2 corrections + independent re-review + final integration)

- Initial implementation `fc4c85d` removed four active-only validation-loader filters and added the four-kind/four-entry-point matrix. Initial independent review `d7cefec` returned **REQUEST CHANGES** for direct-code, inactive-half-soft-validate, and stale-matrix defects.
- Correction `91d11a` added only the four inactive `DomainError` mappings, allowed inactive half configs to reach soft validation, and reconciled focused/pre-existing tests without weakening foreign or residue coverage.
- Independent re-review **ACCEPT** `a119fcdc` found all findings resolved and no remaining P0–P3 findings. Non-FF integration merge `fe8ac50` preserves the complete history.
- Orchestrator merged-state verification: fmt/Clippy exit 0; hermetic **155 passed / 0 failed / 95 ignored across 51 groups**; selected live **33/0** (B-20.2 2, cart validation 3, Q-3 3, quote core 2, quote/checkout consistency 3, checkout snapshots 4, cart core 2, cart persistence/concurrency 2, VAL-03 2, four dedicated VAL-04 processes 4, Phase 8 reorder 6).
- Test DBs `pizzora_it_d03e66c63cdc` and `pizzora_it_9db5be67312d` dropped by exact name; zero `pizzora_it_%` databases remain.
- Evidence: [implementation/corrections](../reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md), [initial review](../reviews/B20_2_INDEPENDENT_REVIEW.md), [re-review](../reviews/B20_2_REREVIEW.md), [orchestrator acceptance](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-11, Q-3 implementation + independent review + final integration)

- Approved decision: D-03 Option A, with D-05 plan approval; owner register `7e538f1`.
- Implementation: `4eadf47` by Implementor A (`w1:p1`), scoped to quote/checkout unavailable-item mapping, owned fixtures/tests, and evidence.
- Independent review: **ACCEPT** by `w1:p2`, committed as `03865ff`; no P0/P1/P2 findings. P3 `Q3-R-01` records inherited live-harness limitations only.
- Orchestrator final verification after fast-forward integration: fmt/Clippy exit 0; hermetic workspace **155 passed / 0 failed / 93 ignored across 50 groups**; focused live **12/0** (Q-3 suite 3/0, quote core 2/0, quote/checkout consistency 3/0, checkout snapshots 4/0).
- The first live attempt failed before assertions because a sandbox reset removed PostgreSQL. The orchestrator restored the authorized loopback-only disposable PG **18.7** cluster using the documented recipe and reran serially with zero pre-existing test DBs. Final leftover `pizzora_it_c3459f392d16` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_Q3_IMPLEMENTATION_REPORT.md](../reviews/M5_Q3_IMPLEMENTATION_REPORT.md), [M5_Q3_INDEPENDENT_REVIEW.md](../reviews/M5_Q3_INDEPENDENT_REVIEW.md), [M5_Q3_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-10, M5-T07 final CHK-03/06 + all-CHK acceptance)

- Integration commit: `ea2dea2dacf37a10a2b5d2feb15dad5d68a8cd76`.

- Independent review: inventory race **3/0 twice**, checkout lifecycle **2/0**, commerce regression **1/0**, hermetic baseline **17/0**, workspace **155/0/90 across 49 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/90**, selected live **72/0** (prior accepted matrix 67 plus inventory race 3 and lifecycle 2).
- Final-run leftover `pizzora_it_f2e6bc9f3570` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Remaining T07 items: worker-driven expiry lifecycle evidence, `T07-ZERO-TOTAL`, Q-3/B-20 parity, and UD-10.
- Evidence: [M5_T07_CHK03_06_INDEPENDENT_REVIEW.md](../reviews/M5_T07_CHK03_06_INDEPENDENT_REVIEW.md) and [M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-10, M5-T07 reconciliation + stable compatibility)

- Parallel-history reconciliation merge: `e85be0163208632994dd9dfc7c75ffd6ea3bac04`; post-merge fmt/Clippy, checkout snapshots **4/0**, hardened coupons **4/0**, golden parity **11/0**, UniFFI **13/0**, and workspace **155/0/85 across 47 groups** all passed.
- Finding-ID collision reconciled: `T07-R-F01` remains the reviewer's P3 harness observation; the full-discount delivery zero-total contract question is **T07-ZERO-TOTAL**.
- Post-merge leftover `pizzora_it_3c7a2f627fad` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T07 cycle 1 + stable compatibility)

- Independent review: checkout idempotency **3/0**, validation/snapshots **4/0**, commerce regression **1/0**, workers **4/0**, golden parity **11/0**, payments units **6/0**, workspace Clippy PASS, workspace **155/0/83 across 47 groups** at review time.
- Orchestrator final verification after CPN-04 race hardening: fmt/Clippy PASS, workspace **155/0/85 across 47 groups**, selected live **71/0**.
- Selected live coverage: quotes 2+3, cart 2+2, validation 3, VAL-03 2, VAL-04 four dedicated processes, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17, checkout 3+4, workers 4.
- CPN-04 hardening accepts either canonical race-loser outcome (`422` validate-stage or `409` reserve-stage) while preserving one winner and all DB invariants.
- Final-run leftover `pizzora_it_ec9169b886e7` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T07_INDEPENDENT_REVIEW.md](../reviews/M5_T07_INDEPENDENT_REVIEW.md) and [M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T04 split implementation + independent review)

- Independent review: quote core **2/0 twice**, checkout consistency **3/0 twice**, commerce regression **1/0**, hermetic baseline **17/0**, workspace **155/0/78 across 45 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/78**, selected live **60/0** (quotes 2+3, cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_740e6ecda9ea` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T04_INDEPENDENT_REVIEW.md](../reviews/M5_T04_INDEPENDENT_REVIEW.md) and [M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T03 split implementation + independent review)

- Independent review: validation **3/0**, VAL-03 **2/0**, four dedicated VAL-04 processes **1/0 each**, related cart regression **1/0**, hermetic baseline **17/0**, workspace **155/0/73 across 43 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/73**, selected live **55/0** (cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_5b92eada94ee` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T03_INDEPENDENT_REVIEW.md](../reviews/M5_T03_INDEPENDENT_REVIEW.md) and [M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-08, M5-T02 split implementation + independent review)

- Independent review: `pg18_m5_cart_core` **2/0** twice and `pg18_m5_cart_persistence_concurrency` **2/0** twice; related cart regression **1/0**; hermetic `m5_commerce_contracts` **17/0**; workspace **155/0/67 across 41 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/67**, selected live **46/0** (cart 2+2, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_32d543601f57` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T02_INDEPENDENT_REVIEW.md](../reviews/M5_T02_INDEPENDENT_REVIEW.md) and [M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).

## Historical verification record (2026-12-08, M5-T05 session)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_coupons --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **4 passed / 0 failed / 0 ignored**, exit 0 — two serial runs, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** — related regression green |
| `cargo test -p pizzora-api --test m5_coupons_contracts --all-features --locked` | **3 passed / 0 failed** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 63 ignored across 39 groups**, exit 0 |
| `git diff --check` | exit 0 |

Cleanup evidence: leftover `pizzora_it_0731dbecc0d7` dropped by exact name; final inventory zero `pizzora_it_%` databases, zero active non-idle sessions; `pizzora_admin` and `pizzora_it_admin` untouched.

## Outstanding gates (current)

- **UD-10:** **resolved 2026-12-14** — Option D implemented, independently reviewed **ACCEPT**, integrated at `127ca1b`; QUOTE-04 resolved; M5-T04 and M5-T07 `COMPLETED`.
- **UD-11:** **resolved 2026-12-15** — Option B implemented (authorized additive migration), independently reviewed **ACCEPT**, integrated at `47633642`; live UD-11 suite 11/0.
- **CPN-05/SLOT-04:** **resolved 2026-12-15** under the separately authorized bounded, test-only scope, integrated at `57431b4`; Worker Phase 2 remains separately unauthorized.
- **M5-T08 parent:** **resolved 2026-12-16** — completed at `891748b` under separate owner authorization; final serial live matrix 118/0. Broader M5 exit/owner acceptance remains separate.
- **M5 plan review:** resolved under D-05. Q-1/Q-2/Q-3, B-20.1/B-20.2, T08.2, UD-10, UD-11, bounded CPN-05/SLOT-04, and final T08 parent consolidation are complete and independently accepted. Broader M5 owner acceptance remains separate.
- **M6-OD-05 security/config policy:** **PARTIAL OWNER DECISION 2026-12-18**, not full approval. Exact CORS origins remain deferred and MATRIX still requires explicit row/value approval; T03 remains `PLANNED`. Any implementation or `READY` transition also needs a separate scoped assignment and the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs`; exact metrics deployment/listener topology is later scoped with M6-OD-07.
- **M6-OD-06 observability/health policy:** **PARTIAL OWNER DECISION 2026-12-19 with same-date threshold-catalog amendment**, not full approval. Expanded observability/D-06.2 direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved; proposed SLO values remain OPEN with no SLO approved and are an explicit T08 limitation plus a later optional decision; T04 remains `PLANNED`. Any implementation or `READY` transition still requires a separate scoped assignment, exact exclusive/serialized shared-file ownership with T02 including worker `metrics.rs`/`http.rs`, verification, and independent review.
- **Committed-COD cancellation coupon treatment:** **OPEN business-contract question**; not completed by the expiry-release or parent-consolidation work.
- **T07-EXPIRY-WORKER:** resolved at Phase 1 scope under D-02; Phase 2 is not authorized. The bounded CPN-05/SLOT-04 scope and final T08 parent do not reopen it.
- **UD-06:** shared environments remain off limits.

## Repository state at handoff

- Branch `rust-m4-auth`; final parent verification commit `891748b3025d051cb154b2da64c67c4885cc099c`; the live HTTPS remote ref matched after publication. Earlier bounded-scope integration commit `57431b4d52c1596430992a7b7372a993a641490e` also had live HTTPS verification. The initial SSH host-key check failed before connection, so publication used the existing GitHub credential mechanism over HTTPS; `origin` still uses SSH. No Git or remote configuration was changed by documentation work.
- The final M5-T08 parent record and roadmap synchronization are documentation-only; this pass creates no commit/push.
- The unrelated `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remains untracked and is not part of this work.
- No production/shared database state was changed by this documentation pass. Historical disposable PG runs remain documented without plaintext credentials.
