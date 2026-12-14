# Next Recommended Task

## Post-acceptance follow-up decisions — UD-10, UD-11, and lifecycle gaps

**Status:** owner accepted M5 for exit at current scope on 2026-12-14 in [M5_OWNER_ACCEPTANCE.md](../reviews/M5_OWNER_ACCEPTANCE.md). T08.2 is complete with independent **ACCEPT** and final matrix **97/0** at exact SHA `4e29d7f2c332a0c49e9e04a9dc911859c7563424`. Acceptance does not complete unresolved decisions or lifecycle criteria.

**Next eligible decisions:** UD-10 implementation under the approved scoped plan ([UD10_IMPLEMENTATION_PLAN.md](../reviews/UD10_IMPLEMENTATION_PLAN.md), approved as written 2026-12-14 with all six parameters); then UD-11 planning (Option B with the authorized additive cart-version column migration); optional separately authorized CPN-05/SLOT-04 expiry-release assertions; and the committed-COD cancellation coupon-treatment business-contract question.

**UD decisions recorded (2026-12-14):** the owner accepted **UD-10 Option D** (single authoritative quote route; opaque quote ID + canonical payload hash/generation; fixed TTL; user/cart/item-set binding; stale `409` with fresh quote; optional checkout verification; stateless with no quote table) and **UD-11 Option B** (server-generated canonical line IDs with client correlation keys; modifier-inclusive signature normalized to the core merge key; cart version/ETag/`If-Match`; stale `409` with fresh cart; mutation response; local-only undo; existing PUT-only route; optional precondition during adoption), and **authorized UD-11's additive cart-version column migration** (forward-only, existing migrations immutable, rollback evidence required). Both tasks are `READY`; no implementation has started.

**Gates preserved:** durable server undo, new mutation routes, mandatory preconditions before rollout approval, a quote table, quote-required checkout, and worker Phase 2 remain unauthorized without further explicit owner decisions.

## State at this handoff

- **T08.2 completed (2026-12-14)** — final exact-SHA commerce matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424`: static/hermetic **155 passed / 0 failed / 114 ignored across 56 groups**, live **97/0**, independent review **ACCEPT** with no P0/P1/P2 findings. All 48 routes have evidence or explicit blocked limitations. Final disposable DB inventory is zero after exact-name cleanup. Evidence: [M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-2 completed (2026-12-13)** — quote-only early guard rejects `items=[]` with direct `400 EMPTY_CART` and the accepted Kotlin message, before feature checks, parsing, DB acquisition, address lookup, and zone resolution. Nonempty quote and Q-1 behavior are unchanged; empty cart validation remains a separate canonical 200 response. Implementation `fb8e6b2`; independent review **ACCEPT** `d1d1917`; integration merge `9be12ad`. Final hermetic **155/0/109 across 55 groups**, selected live **47/0**, fmt/Clippy exit 0. Evidence: [M5_Q2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-1 completed (2026-12-12)** — delivery-minimum quote enforcement at the established zone boundary, with the checkout's exact `422 DELIVERY_MIN_ORDER_NOT_MET` message/detail and pickup/unserviceable behavior preserved. Implementation `d83f2e6`; independent review **ACCEPT** `3d2dcaa`; integration merge `14e79f0`. Final hermetic **155/0/108 across 54 groups**, selected live **46/0**, fmt/Clippy exit 0. Evidence: [M5_Q1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).
- **D-01/T07-ZERO-TOTAL resolved (2026-12-12)** — approved Option A contract documentation and six focused live tests covering ZT-A-01…12, with no production behavior change. Implementation `b4a6a1a`; independent review **ACCEPT** `6cae44d`; merge `7e1d06e`. Final hermetic **155/0/105 across 53 groups**, selected live **43/0**, fmt/Clippy exit 0. Evidence: [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md). M5-T07 remains `IN_PROGRESS` only for UD-10.
- **[B-20.1](tasks/B-20.1.md) and [M5-T03](tasks/M5-T03.md) `COMPLETED` (2026-12-12)** — the Rust-only exact-array rejection is removed and custom config-owned selections are accepted across all four entry points; ownership/activity/per-half checks remain. Independent review **ACCEPT WITH LIMITATIONS** `4595c1a` retained three P3 records. Merge `750f061`; final hermetic **155/0/99 across 52 groups**, selected live **37/0**, fmt/Clippy exit 0. VAL-05 is complete, closing M5-T03. Evidence: [M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).
- **D-01/T07-ZERO-TOTAL accepted and integrated (2026-12-12)** — accepted Option A contract documentation plus six focused live tests covering ZT-A-01…12; independent review **ACCEPT** `6cae44d`; merge `7e1d06e`; final hermetic **155/0/105 across 53 groups**, selected live **43/0**, fmt/Clippy exit 0. No production change.
- **[B-20.2](tasks/B-20.2.md) `COMPLETED` (2026-12-11)** — inactive-existing modifiers now produce direct 400 `*_UNAVAILABLE` on hard paths and soft 200 issues on validate; public display stays active-only and foreign behavior is preserved. Initial review `REQUEST CHANGES` was corrected at `91d11a`; independent re-review **ACCEPT** `a119fcdc`; merge `fe8ac50`. Final hermetic **155/0/95 across 51 groups**, selected live **33/0**, fmt/Clippy exit 0. Evidence: [M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).
- **[Q-3](tasks/Q-3.md) `COMPLETED` (2026-12-11)** — plural `422 CART_ITEMS_UNAVAILABLE` implemented on quote and checkout; quote includes first-issue message + `issue_code`/`product_id`, checkout includes the issue message with empty details. Implementation `4eadf47`; independent **ACCEPT** `03865ff`; final hermetic **155/0/93 across 50 groups**, focused live **12/0**, fmt/Clippy exit 0. Evidence: [M5_Q3_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-PLAN-REVIEW](BLOCKED.md) `RESOLVED`** — the owner approved the M5 plan as written (D-05). Q-1 and Q-2 are complete. D-01 Option A and D-02 Phase 1 closure are also approved; no UD-10/UD-11 or worker Phase 2 work is authorized. T08.2 is complete with independent **ACCEPT**.
- **[M5-T08.1](tasks/M5-T08.1.md) `COMPLETED`** — independently verified baseline (48-route inventory, deterministic fixtures, offline harness) under `rust/crates/pizzora-api/tests/common/m5/`.
- **[M5-T01](tasks/M5-T01.md) `COMPLETED`** (2026-12-07) — hermetic slice (`tests/m5_catalog_contracts.rs`, 6 tests) plus live verification (`tests/pg18_m5_catalog.rs`, 5 tests, 5/0 passed serially).
- **[M5-T06](tasks/M5-T06.md) `IN_PROGRESS`** — reviewed live scope is independently **ACCEPT** with final combined verification passed on 2026-12-08 (hermetic **155/0/59**, selected live **38/0**); its T07-dependent reservation lifecycle remains open.
- **[M5-T05](tasks/M5-T05.md) `IN_PROGRESS`** — live evidence complete for CPN-01/02/03/04 (`tests/pg18_m5_coupons.rs`, **4/0 passed in two serial runs** on the disposable PG 18.7 environment on 2026-12-08; report: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md)). **CPN-05 reservation lifecycle remains T07-gated; Q-1 untouched. Independent review is ACCEPT (2026-12-08) and final combined verification passed (hermetic 155/0/63, selected live 42/0); owner acceptance remains unrecorded.**
- **[M5-T02](tasks/M5-T02.md) `COMPLETED` (current contract only)** — split CART-01/02 (`tests/pg18_m5_cart_core.rs`) and CART-03/04 (`tests/pg18_m5_cart_persistence_concurrency.rs`) independently **ACCEPT** on 2026-12-08. Final combined verification: hermetic **155/0/67 across 41 groups**, selected live **46/0**. Regenerated IDs and last-writer-wins are observed only; UD-11 remains open. Evidence: [reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T03](tasks/M5-T03.md) `IN_PROGRESS`** — VAL-01–04 independently **ACCEPT** on 2026-12-08; final combined verification on 2026-12-09: hermetic **155/0/73 across 43 groups**, selected live **55/0**. VAL-05 B-20 parity remains gated and no divergence was changed. Evidence: [reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T04](tasks/M5-T04.md) `IN_PROGRESS`** — QUOTE-01–03 independently **ACCEPT** on 2026-12-09. Q-1/Q-2/Q-3 are resolved with focused live evidence; only UD-10 remains. Earlier evidence: [reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T07](tasks/M5-T07.md) `IN_PROGRESS`** — current-contract CHK-01..06 independently **ACCEPT** on 2026-12-10. Q-3 is resolved; B-20 evidence and D-01 ZT-A documentation/tests remain; UD-10 stays gated. D-02 closes worker expiry at Phase 1 scope and does not authorize Phase 2. Earlier evidence: [reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_FINAL_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains.** The pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete — do not pull them forward.
- **Hermetic workspace state after Q-3 + B-20.2 + B-20.1 + D-01 + Q-1 + Q-2 + T08.2:** **155 passed / 0 failed / 114 ignored across 56 groups** under the owner-authorized stable 1.100.1 toolchain. T08.2 added five ignored inventory/recipe tests to the prior 109-ignored baseline.

## Why T07 is not complete

All executable current-contract CHK-01..06 evidence remains independently accepted. Q-3, B-20.2, B-20.1, D-01/T07-ZERO-TOTAL, Q-1, and Q-2 are resolved. D-01 Option A approves the existing final-payable-total behavior and required only documentation/tests, which are integrated. D-02 closes worker expiry at Phase 1 scope and explicitly does not authorize Phase 2. UD-10 quote verification is the only remaining criterion: UD-10 Option D was accepted 2026-12-14 and the task is `READY` for scoped implementation planning, which has not started. No real-money payment action is authorized.

## Disposable PostgreSQL environment (authorized by the owner on 2026-12-07)

The owner instructed "proceed to next task", authorizing the M5 disposable live phase. Boundary stays strict: loopback-only, disposable, `pizzora_it_%` create/drop only, fresh fixtures, serial execution, environment identity captured per run, **never production or a production clone**. Session 2 (w1:p2, independent reviewer) must not run live DB tests until the orchestrator grants a review slot after the current implementation session reports back.

- **Identity:** PostgreSQL **18.7** (PGDG `18.7-1.pgdg24.04+5`), cluster `18/main`, 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Version delta: the historical M2/M4 environment was 18.6; 18.7 is the current minor of the same major — recorded, not silent.
- **Connection for tests:** `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'` plus `JWT_SECRET` (any ≥32-char value; dev default otherwise).
- **Pre-flight before every live run:** `pg_lsclusters` online, zero `pizzora_it_%` databases, zero active non-idle DB sessions (`SELECT datname, pid, state FROM pg_stat_activity WHERE state <> 'idle' AND pid <> pg_backend_pid();`). If the sandbox reset removed PostgreSQL again or another session is active, report BLOCKED to the orchestrator (current pane **w1:p3**; the former w1:pV is stale) instead of reprovisioning or interfering yourself. On 2026-12-08 the sandbox reset wiped the instance once and the orchestrator restored it using the recipe below.
- **Bootstrap recipe (needed again if the sandbox resets):**
  1. `sudo install -d /usr/share/postgresql-common/pgdg && sudo curl -fsS -o /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc https://www.postgresql.org/media/keys/ACCC4CF8.asc`
  2. `echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] http://apt.postgresql.org/pub/repos/apt noble-pgdg main" | sudo tee /etc/apt/sources.list.d/pgdg.list`
  3. `sudo apt-get update && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y postgresql-18`
  4. `sudo pg_ctlcluster 18 main start`
  5. `sudo -u postgres psql -c "CREATE ROLE pizzora_it_admin LOGIN PASSWORD 'pizzora_it_local_disposable' SUPERUSER;" -c "CREATE DATABASE pizzora_admin OWNER pizzora_it_admin;"`
  6. Verify: `PGPASSWORD='pizzora_it_local_disposable' psql -h 127.0.0.1 -U pizzora_it_admin -d pizzora_admin -tAc "SELECT version();"`
- **Test invocation pattern (established):** `cargo test -p pizzora-api --test <suite> --all-features --locked -- --ignored --test-threads=1` — each test gets a fresh migrated `pizzora_it_<12hex>` database via `setup_pool()`; leftovers are dropped at the start of each test, and drop any remaining `pizzora_it_%` databases by exact name after the run for hygiene (no broad cleanup; never drop `pizzora_admin` or any role).
- Run from `rust/` with the repository-selected **stable** toolchain (`rust/rust-toolchain.toml`, owner-authorized on 2026-12-09; stable 1.100.1 with rustfmt/clippy installed). Historical evidence recorded under 1.88.0 remains valid for those runs; do not rewrite it.

## Remaining T07 scope

- **Accepted:** all executable current-contract CHK-01..06 evidence, including worker-driven expiry via `WorkerRuntime::run_all_once`.
- **Worker Phase 2:** **not authorized (D-02).** Coupon reservation status, `EXPIRE_RELEASE` ledger, version bump, status-history, audit row, and unchanged usage count remain recorded assertion-depth gaps; contention/paging is also not authorized.
- **T07-ZERO-TOTAL:** **resolved** — D-01 Option A implemented as documentation/tests only; independent **ACCEPT** `6cae44d`; merged hermetic **155/0/105 across 53 groups**, selected live **43/0**.
- **Q-3:** **resolved** — implementation `4eadf47`, independent **ACCEPT** `03865ff`, final live **12/0**.
- **B-20.2:** **resolved** — independent re-review **ACCEPT** `a119fcdc`; merged hermetic **155/0/95 across 51 groups**, selected live **33/0**.
- **B-20.1:** **resolved** — independent review **ACCEPT WITH LIMITATIONS** `4595c1a`; merged hermetic **155/0/99 across 52 groups**, selected live **37/0**.
- **Q-1:** **resolved** — implementation `d83f2e6`, independent **ACCEPT** `3d2dcaa`; merged hermetic **155/0/108 across 54 groups**, selected live **46/0**.
- **Still gated:** nothing is blocked on decisions anymore; UD-10 and UD-11 are `READY` for scoped implementation planning. CPN-05/SLOT-04 expiry-release assertions and worker Phase 2 remain unauthorized without further owner decisions.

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
- `T07-ZERO-TOTAL` is resolved; M5-T07 remains `IN_PROGRESS` only for UD-10.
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

- **UD-10 / UD-11:** decided 2026-12-14 — UD-10 Option D and UD-11 Option B accepted with UD-11's additive cart-version column migration authorized. Both are `READY`; scoped implementation planning is next and no implementation has started.
- **M5 plan review:** resolved under D-05. Q-1/Q-2/Q-3, B-20.1/B-20.2, and T08.2 are complete and independently accepted. M5 exit was accepted at current scope on 2026-12-14.
- **T07-ZERO-TOTAL:** resolved under D-01 with integrated documentation/tests and independent **ACCEPT**.
- **T07-EXPIRY-WORKER:** resolved at Phase 1 scope under D-02; Phase 2 is not authorized.
- **UD-06:** shared environments remain off limits.
- **T05/T06 lifecycle items (CPN-05, SLOT-04)** retain their T07 dependencies; current-contract worker expiry evidence is accepted.

## Repository state at handoff

- Branch `rust-m4-auth`; decision register `7e538f1` pushed; Q-3 implementation `4eadf47` and independent review `03865ff` fast-forwarded onto the branch. The final orchestrator acceptance record and roadmap synchronization form the documentation-only closeout commit.
- B-20.2/B-20.1/D-01/Q-1/Q-2 implementation and review histories are merged (`fe8ac50`, `750f061`, `7e1d06e`, `14e79f0`, `9be12ad`, then `a94a295`). T08.2's final matrix evidence and roadmap synchronization form the documentation-only closeout. M5 exit review and owner acceptance are next.
- The unrelated `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remains untracked and is not part of this work.
- No production/shared database state was changed. The disposable PG 18.7 environment was restored after a sandbox reset, and Q-3's final test database was dropped by exact name.
