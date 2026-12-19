# Project Status

Last roadmap update: **2026-12-19** (M6-OD-06 partial/direction-only owner decision recorded; decision/status sync only, no implementation)
Snapshot type: **M5 accepted at current scope 2026-12-14 with all 17 tasks completed (final parent consolidation at `891748b`); [M6-OPS](milestones/M6-OPS.md) approved with amendments 2026-12-16 as the active development milestone, now **2/8 completed**: **T06 COMPLETED for its authorized scope** (evidence matrix + implementation preparation, independent re-review ACCEPT) and **T01 COMPLETED for its full authorized scope** (global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension, integrated at `8540b5d` with parity 103/103 and independent review ACCEPT); no task `READY`; T02 remains `PLANNED` after M6-OD-04 bounded supervisor architecture approval on 2026-12-18 pending a separate scoped implementation assignment; T03 remains `PLANNED` after the M6-OD-05 **PARTIAL OWNER DECISION** on 2026-12-18 with exact CORS origins, explicit MATRIX approval, and implementation scope/ownership gates still open; T04 remains `PLANNED` after the M6-OD-06 **PARTIAL/DIRECTION-ONLY OWNER DECISION** on 2026-12-19 with full selected catalog/SLO approval, scoped assignment, exclusive/serialized shared-file ownership with T02, and required review still open; T05 `PLANNED` behind owner gates; T07/T08 `BLOCKED`. Broader M5 owner acceptance, committed-COD treatment, Worker Phase 2, and M1-T03 remain separate; M6-OPS is distinct from any production deployment authorization.**

## Current phase

- **Final parent verification commit:** `891748b3025d051cb154b2da64c67c4885cc099c` — `test(api): reconcile VAL-03 cart equality with UD-11 response` (verified live on HTTPS; see [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md)).
- **CPN/SLOT integration commit:** `57431b4d52c1596430992a7b7372a993a641490e` — `test(workers): close CPN-05/SLOT-04 expiry-release evidence` (verified live on HTTPS at bounded-scope verification; see [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md)).
- **Earlier integration commit:** `47633642d54109593a387767bda192d8f0529f5e` — UD-11 Option B cart versioning/mutation response.
- **Earlier integration commit:** `127ca1b56c0935eb61a0be323e2ca9cdc50caacb` — UD-10 Option D stateless quote identity.
- **Earlier integration commit:** `ea2dea2dacf37a10a2b5d2feb15dad5d68a8cd76` — `feat(rust): verify checkout inventory and cancellation lifecycle` (pushed to `origin/rust-m4-auth`).
- **Earlier integration commit:** `e85be0163208632994dd9dfc7c75ffd6ea3bac04` — `merge: reconcile M5-T07 cycle and stable-toolchain cleanup` (pushed to `origin/rust-m4-auth`).
- **Q-3 accepted integration:** implementation `4eadf47` plus independent review `03865ff` fast-forwarded onto `rust-m4-auth`; final orchestrator evidence is [M5_Q3_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md). The owner-decision register was separately committed and pushed as `7e538f1`.
- **B-20.2 accepted integration:** implementation `fc4c85d`, initial `REQUEST CHANGES` review `d7cefec`, correction `91d11a`, and independent re-review **ACCEPT** `a119fcdc` merged at `fe8ac50f038ff5256e9c589469fb898ad2b17ab1`. Final evidence: [M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).
- **B-20.1 accepted integration:** implementation `f14f97b` plus independent review **ACCEPT WITH LIMITATIONS** `4595c1a` merged at `750f0610a307af5705925ed0b53bafdbabd55915`; three P3 records retained. Final evidence: [M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).
- **D-01 accepted integration:** implementation `b4a6a1a` plus independent review **ACCEPT** `6cae44d` merged at `7e1d06e455aaf20b903a042ec1848793413d43dd`; documentation/tests only, no production change. Final evidence: [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-1 accepted integration:** implementation `d83f2e6` plus independent review **ACCEPT** `3d2dcaa` merged at `14e79f0bba3344e99a833669367c7894adea778a`; quote delivery-minimum parity with no Q-2 change. Final evidence: [M5_Q1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-2 accepted integration:** implementation `fb8e6b2` plus independent review **ACCEPT** `d1d1917` merged at `9be12ad819995e2944eb1bba97ca4105a162d32a`; quote-only `400 EMPTY_CART` guard with cart-validation behavior preserved. Final evidence: [M5_Q2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).
- **M5-T08 final parent consolidation:** `891748b3025d051cb154b2da64c67c4885cc099c` — `test(api): reconcile VAL-03 cart equality with UD-11 response`. Final fmt/Clippy/check PASS, hermetic **160/0/135**, and final serial live matrix **118/0** at the exact HEAD. Evidence: [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md).
- **T08.2 accepted integration:** exact-SHA final matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` with live **97/0** and independent **ACCEPT**. Final evidence: [M5_T08_2_FINAL_MATRIX_REPORT.md](../reviews/M5_T08_2_FINAL_MATRIX_REPORT.md) and [M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).
- **Active milestone:** [M6-OPS — Rust Production Readiness and Controlled Cutover Preparation](milestones/M6-OPS.md), **approved with amendments 2026-12-16** (owner decisions M6-OD-02/M6-OD-03). Registration is complete; **T01 implementation is complete and integrated at `8540b5d`, while T02 implementation has not started**, and the milestone is distinct from any production deployment authorization.
- **M6-OPS completion state:** **T06 COMPLETED for its authorized scope** (residual evidence matrix + implementation preparation): [matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) with 32 rows (20 PRESENT / 9 GAP / 3 EXCLUDED), initial review REJECT → documentation-only correction → independent re-review **ACCEPT** ([review](../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md)); no new tests or runtime work; remaining gaps open. **T01 is `COMPLETED` for its full authorized scope** (2026-12-17): global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension, integrated at `8540b5ddca7054eb3968d2197871821687489a38` — OpenAPI coverage 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic workspace 168/0/135 (the 135 ignored tests were not passing and not executed); fmt/Clippy/check PASS; independent review **ACCEPT** ([report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)) after correction of the implementation report ignored count from 121 to 135. [M1-T03 closure evidence](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md) is recorded — M1-T03 itself remains `PLANNED` (M6-OD-12 AWAITING OWNER). No task is `READY`. T02 remains `PLANNED` after M6-OD-04 bounded supervisor architecture approval on 2026-12-18; implementation requires a separate scoped assignment. T03 remains `PLANNED` after the M6-OD-05 partial decision: CORS-A is direction only with exact origins deferred, METRICS-A/BOOT-A/SEC-A are design policies only, and MATRIX is direction only; exact origins and explicit matrix approval plus a scoped assignment and required scope/ownership amendments remain gates. T04 remains `PLANNED` after the M6-OD-06 partial/direction-only decision: Expanded observability/D-06.2 and T-01–T-10/proposed SLOs are direction only, while Health Option A/current behavior, sensitive-log redaction, and worker/event/cycle correlation are design directions/policies only; full selected catalog/SLO approval plus scoped assignment, exclusive/serialized shared-file ownership with T02, and required review remain gates. T05 remains `PLANNED` behind M6-OD-07; T07/T08 `BLOCKED` on M6-OD-08/09. Scope restrictions: no production deployment/cutover, production DB, unauthorized shared environment, schema migration, supervisor/lease-fencing change, committed-COD behavior change, Worker Phase 2, or unrelated feature work.
- **Current accepted milestones:** [M4 — Custom Authentication Consolidation and Hardening](milestones/M4.md) and [M5 — Catalog, Cart and Commerce APIs](milestones/M5.md). M4.1–M4.9 are accepted and closed; M5 is accepted for exit at its 2026-12-14 current scope, the bounded CPN-05/SLOT-04 follow-up is complete, and the 2026-12-16 T08 parent consolidation is complete without broadening that acceptance.
- **Current next work:** **no M6-OPS implementation without task-specific scoped assignments and remaining owner decisions.** T01 is `COMPLETED` at `8540b5d` and T06 is `COMPLETED` for its authorized scope. M6-OD-04 bounded supervisor architecture is **APPROVED 2026-12-18**, but T02 remains `PLANNED` until a separate implementation assignment with exact ownership and verification. Remaining owner gates: M6-OD-05 exact CORS origins and explicit MATRIX approval for T03, with exact metrics deployment/listener topology later scoped with M6-OD-07 and required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` before implementation or `READY`; M6-OD-06 full selected catalog/SLO approval for T04, with exact exclusive/serialized shared-file ownership with T02 and required review before implementation or `READY`; M6-OD-07 for T05; M6-OD-08/09 for T07/T08; M6-OD-10 committed-COD and M6-OD-11 Worker Phase 2 remain exclusions; M6-OD-12 for M1-T03 closure disposition (M1-T03 remains `PLANNED`); M6-OD-01 broader M5 exit/owner acceptance.
- **M5 implementation state:** the hermetic foundation, accepted T01–T07 current-contract evidence, **Q-3's plural unavailable-item contract**, **B-20.2's inactive-modifier reconciliation**, **B-20.1's exact-config reconciliation**, **M5-T03's VAL-01–05 program**, **D-01's approved zero-total contract/evidence**, **Q-1's delivery-minimum quote parity**, **Q-2's quote-only empty-cart contract**, **T08.2's exact-SHA final matrix**, **UD-10's stateless quote identity**, **UD-11's cart versioning/mutation response**, the **bounded CPN-05/SLOT-04 expiry-release assertions**, and the **final T08 parent consolidation** are in place. Verification at `891748b`: fmt/Clippy/check clean, hermetic **160/0/135**, final serial live matrix **118/0**, zero leftover test DBs. Broader M5 owner acceptance remains separate.

## Verified Git snapshot

| Field | Current value |
|---|---|
| Branch | `rust-m4-auth` |
| M5-T08 final parent verification | `891748b3025d051cb154b2da64c67c4885cc099c` (`test(api): reconcile VAL-03 cart equality with UD-11 response`); local HEAD and live HTTPS remote ref matched. Commit contains only the reviewed VAL-03 correction (`rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs`, 21/2) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md). |
| CPN-05/SLOT-04 integration at verification | `57431b4d52c1596430992a7b7372a993a641490e` (`test(workers): close CPN-05/SLOT-04 expiry-release evidence`); local HEAD and live HTTPS remote ref matched at integration verification. The initial SSH host-key check failed before any connection, so publication used the existing GitHub credential mechanism over HTTPS; `origin` still uses SSH, which explains stale remote-tracking display. |
| Accepted UD-11 integration at verification | `47633642d54109593a387767bda192d8f0529f5e` (merge preserving implementation, correction, and independent **ACCEPT**) |
| Accepted UD-10 integration at verification | `127ca1b56c0935eb61a0be323e2ca9cdc50caacb` |
| Accepted Q-3 integration at verification | `03865ff` (`docs(q3): independent review - ACCEPT`), fast-forwarded after implementation `4eadf47` |
| Accepted B-20.2 integration at verification | `fe8ac50f038ff5256e9c589469fb898ad2b17ab1` (merge preserving implementation, correction, and independent **ACCEPT** `a119fcdc`) |
| Decision-register baseline | `7e538f1` (documentation-only, pushed to `origin/rust-m4-auth`) |
| Roadmap closeout | Documentation-only synchronization following `03865ff`; the exact final commit and remote verification are reported with the accepted task |
| Accepted M4 commit | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Tracked changes before roadmap creation | None |
| Pre-existing untracked entries before roadmap creation | 20 with `git status -uall`: the 19 paths recorded by the M5 audit plus the untracked M5 plan |
| Tracked change at latest inspection | `rust/crates/pizzora-api/tests/common/mod.rs` (+2 lines, `pub mod m5;`) — user work, not created or edited by this roadmap pass |
| Additional unrelated worktree changes observed during this session | A candidate M5-T08.1 implementation and report appeared: `rust/crates/pizzora-api/tests/common/m5/{mod,contract,fixtures,harness}.rs`, `rust/crates/pizzora-api/tests/m5_commerce_contracts.rs`, the `tests/common/mod.rs` edit above, and `docs/RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md`. They were not created or edited by this roadmap work and must be preserved |
| Commits/pushes by roadmap bootstrap | None |
| 2026-12-15 CPN/SLOT documentation session check | Bounded-scope integration HEAD `57431b4`; live HTTPS ref matched at integration verification. The documentation pass created only the ten assigned roadmap records and [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md); unrelated untracked work, including the Android schema, remained untouched. No commits/pushes by this documentation session. |
| 2026-12-07 session check | Same branch/HEAD `920f9418`; tracked change still only `tests/common/mod.rs` (+2); 103 untracked paths preserved; the only file added by the 2026-12-07 session is `rust/crates/pizzora-api/tests/m5_catalog_contracts.rs` (untracked). No commits/pushes. |
| 2026-12-07 second-session check | Same branch/HEAD `920f9418`; tracked change unchanged; prior untracked paths preserved; the only file added by the second session is `rust/crates/pizzora-api/tests/m5_delivery_contracts.rs` (untracked). No commits/pushes. Local environment only: the 1.88.0 toolchain's rustfmt component was repaired by reinstall because `cargo-fmt` was missing from the auto-installed toolchain; no repository content was affected. |
| 2026-12-07 third-session check | Same branch/HEAD `920f9418`; tracked change unchanged; prior untracked paths preserved; the only file added by the third session is `rust/crates/pizzora-api/tests/m5_coupons_contracts.rs` (untracked). No commits/pushes. |
| 2026-12-07 fourth-session check | Same branch/HEAD `920f9418`; tracked change unchanged; all prior untracked paths preserved; the only file added by the fourth session is `rust/crates/pizzora-api/tests/pg18_m5_catalog.rs` (untracked). A stray untracked `docs/RUST_BEST_PRACTICES_ISSUES.md` (read-only external audit, not created by this roadmap work) appeared in the worktree and was preserved untouched. No commits/pushes. |
| 2026-12-07 fifth-session check (w1:p1) | Same branch/HEAD `920f9418`; all pre-existing tracked/untracked work preserved (including RT-01/API-01/API-02 remediation and both independent review reports). New files by this session: `rust/crates/pizzora-api/tests/pg18_m5_delivery.rs` and `docs/reviews/M5_T06_IMPLEMENTATION_REPORT.md` (untracked), plus M5-T06-related roadmap evidence edits. No commits/pushes. |
| 2026-12-08 M5-T05 session check (w1:p1) | Same branch/HEAD `920f9418`; all pre-existing tracked/untracked work preserved (including M5-T01, M5-T06, RT-01/API-01/API-02 work and all review reports). New files by this session: `rust/crates/pizzora-api/tests/pg18_m5_coupons.rs` and `docs/reviews/M5_T05_IMPLEMENTATION_REPORT.md` (untracked), plus M5-T05-related roadmap evidence edits. No commits/pushes. |
| 2026-12-16 M6-OPS registration session check | Registration baseline `80c20d50ab467e55a7fea70b2a06f1e7cb74ed15` (`docs(roadmap): propose post-M5 operational readiness milestone`), branch `rust-m4-auth`; tree clean except the preserved untracked Android schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json`. The registration pass created `milestones/M6-OPS.md`, `tasks/M6-OPS-T01.md`–`T08.md`, and edited the assigned registry/status/planning documents only. Documentation-only: no Cargo command, database, environment, commit, or push. |
| 2026-12-16 M6-OPS-T06 completion sync session check | Baseline `5329bec7fa9baab42f89039465286118cd9e3edb` (`docs(roadmap): register approved M6-OPS milestone`), branch `rust-m4-auth`. The T06 evidence matrix and its independent re-review exist under `docs/reviews/` (matrix ACCEPT after initial REJECT → documentation-only correction → re-review ACCEPT). The sync edited only the six assigned roadmap documents (`tasks/M6-OPS-T06.md`, `milestones/M6-OPS.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `NEXT_TASK.md`, `COMPLETED.md`). Documentation/status-only: no Cargo command, database, environment, commit, or push; the matrix and review files themselves were not modified by the sync. |
| 2026-12-17 M6-OPS-T01 preparation-complete sync session check | Starting HEAD `a5654bc23365e7635c1a751f93a835fe483f3a89` (`docs(roadmap): complete M6-OPS-T06 evidence matrix`), branch `rust-m4-auth`. The T01 preparation report and independent review exist under `docs/reviews/`; the reviewer accepted the report as-is, withdrew its original trailing-whitespace P3 as a tooling false positive, and returned no-op re-review **ACCEPT**. This sync edits only the six assigned roadmap/status documents (`tasks/M6-OPS-T01.md`, `milestones/M6-OPS.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `NEXT_TASK.md`, `POST_M5_OWNER_DECISIONS.md`). Documentation/status-only: no Cargo command, database, environment, commit, or push; the preparation report and review record were not modified by the sync. |
| 2026-12-17 M6-OPS-T01 implementation-ready sync session check | Starting HEAD `fa50968b7d2b1a2eba76fafeaeb92689e5de4412` (`docs(roadmap): complete M6-OPS-T01 preparation and gate implementation`), branch `rust-m4-auth`; tree clean except the preserved untracked Android schema. The owner approved M6-OD-13 (W-C HYBRID) and M6-OD-14 (in-place extension) on 2026-12-17; this sync records both decisions in the register and transitions T01 `PLANNED` → `READY` for implementation execution across the seven assigned documents. Documentation/status-only: no Cargo command, database, environment, commit, or push; no implementation started. |
| 2026-12-17 M6-OPS-T01 completion sync session check | Starting HEAD `8540b5ddca7054eb3968d2197871821687489a38` (`feat(api): complete global OpenAPI contract`), branch `rust-m4-auth`; tree clean except the preserved untracked Android schema. T01 implementation is integrated at `8540b5d` and independently reviewed **ACCEPT** after the ignored-count correction (121 → 135). This sync edits only the six assigned roadmap/status documents plus the new closure-evidence note `docs/reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md`. Documentation/status-only: no Cargo command, database, environment, commit, or push by this sync. Operational note: an unowned TASK_INDEX drift (stale content matching `fa50968`) was preserved at `/tmp/opencode/TASK_INDEX.stale-drift-20261217T0000Z.md` and the committed implementation-ready content from `b7fb8bb` was restored. |
| 2026-12-18 M6-OD-05 partial-decision sync session check | Starting HEAD `7b65940f0aac181dcd11d58a668c8482e1f9bdfc` (`docs(governance): restore Herdr coordination workflow`), branch `rust-m4-auth`; tracked tree clean except the preserved untracked Android Room schema. The owner recorded M6-OD-05 as a **PARTIAL OWNER DECISION**; this sync edits only the six assigned roadmap records (`POST_M5_OWNER_DECISIONS.md`, `tasks/M6-OPS-T03.md`, `milestones/M6-OPS.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `NEXT_TASK.md`). Documentation/status-only: no Cargo command, database, environment, commit, or push; the decision package, reviews, source, tests, CI, governance files, and Android schema were not modified by this sync. |
| 2026-12-19 M6-OD-06 partial-decision sync session check | Starting HEAD `708c7301eb580d6df788c0366711acb20a3b6df9` (`docs(roadmap): record partial M6-OD-05 security decision`), branch `rust-m4-auth`; tracked tree clean except the preserved untracked Android Room schema. The owner recorded M6-OD-06 as a **PARTIAL/DIRECTION-ONLY OWNER DECISION**; this sync edits only the six assigned roadmap records (`POST_M5_OWNER_DECISIONS.md`, `tasks/M6-OPS-T04.md`, `milestones/M6-OPS.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `NEXT_TASK.md`). Documentation/status-only: no Cargo command, database, environment, commit, or push; the M6-OD-06 decision package, reviews, source, tests, CI, governance files, and Android schema were not modified by this sync (any concurrent package change by its owner remains preserved). |

The 2026-12-07 first session **independently reran and confirmed** the candidate M5-T08.1 results (focused suite 17/0/0, fmt exit 0, Clippy exit 0, workspace 128/0/47 across 33 groups), after which M5-T08.1 moved to `COMPLETED`. The 47 ignored live-PostgreSQL tests remain unexecuted and are not passing tests. Recheck `git status` at the start of every session; this table is not a substitute for a current Git check.

## Milestone summary

| Milestone | Roadmap state | Evidence |
|---|---|---|
| M0 | Historically accepted read-only baseline; 10 completed tasks | Baseline report and subsequent M2 acceptance record; baseline is untracked |
| [M1](milestones/M1.md) | Accepted with unresolved legacy gates; 7 completed tasks, 1 planned, 2 blocked, 1 cancelled | M1 report and subsequent M2 acceptance record; report is untracked |
| [M2](milestones/M2.md) | Completed with shared-environment UD-06 boundary preserved; 11 completed tasks | M2 report; disposable PostgreSQL evidence is historical |
| [M3](milestones/M3.md) | Implementation and verification completed; 9 completed tasks | M3 report and commits `9ccfa3f`, `8091017`, `f3213cf` |
| [M4](milestones/M4.md) | **Accepted and closed**; M4.1–M4.9 completed; 7 superseded legacy IDs retained as cancelled | M4 plan/reports, verified commit ancestry, current owner baseline |
| [M5](milestones/M5.md) | Accepted at 2026-12-14 current scope; all 17 current tasks completed as of 2026-12-16, including the final T08 parent consolidation | [M5_OWNER_ACCEPTANCE.md](../reviews/M5_OWNER_ACCEPTANCE.md), [M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md), [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md), and the completed task/review evidence indexed in [TASK_INDEX.md](TASK_INDEX.md) |
| [M6-OPS](milestones/M6-OPS.md) | **Approved with amendments 2026-12-16 as the active development milestone**; **2/8 completed**: **T06 COMPLETED for its authorized scope** (evidence matrix, independent re-review ACCEPT) and **T01 COMPLETED for its full authorized scope** (global API contract/OpenAPI completion under M6-OD-13/14, integrated at `8540b5d`, independent review ACCEPT); no task `READY`; T02 `PLANNED` after M6-OD-04 architecture approval pending a separate scoped assignment; T03 `PLANNED` after M6-OD-05 partial owner decision with exact-origin, matrix, and implementation scope/ownership gates still open; T04 `PLANNED` after M6-OD-06 partial/direction-only owner decision with full selected catalog/SLO, scoped assignment, exclusive/serialized shared-file ownership with T02, and required review still open; T05 `PLANNED` behind gates; T07/T08 `BLOCKED`; **distinct from the legacy M6 record below and from any production deployment authorization** | Owner decisions M6-OD-02/M6-OD-03 (2026-12-16), M6-OD-13/M6-OD-14 (2026-12-17), M6-OD-04 bounded supervisor architecture (2026-12-18), M6-OD-05 partial security/config design directions with deferred CORS origins and MATRIX approval (2026-12-18), and M6-OD-06 partial/direction-only observability directions/design policies with catalog/SLO approval deferred (2026-12-19) in [POST_M5_OWNER_DECISIONS.md](POST_M5_OWNER_DECISIONS.md); T01 evidence: [implementation report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [independent review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md), and [M1-T03 closure evidence](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md); T06 evidence: [matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) and [independent re-review](../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md) |
| M6 | 8 planned; M5/sandbox/policy gates | Legacy HTML retained; no M6 acceptance evidence |
| M7 | 10 planned; M1/M6/topology/policy gates | Legacy HTML retained; no M7 consolidation acceptance evidence |
| M8 | 8 planned; predecessor-gated | Legacy HTML retained; no M8 acceptance evidence |
| M9 | 10 deferred outside Rust-only scope | Legacy client IDs retained without execution or cancellation |
| M10 | 8 planned, 1 blocked | No deployment/digest/rollback execution evidence |
| M11 | 8 planned, 1 blocked, 1 deferred | Staging authorization/predecessors missing |
| M12 | 5 planned, 1 blocked, 2 deferred | No production approval/action; retirement records outside scope |

The current central registry contains **72 task records**, with **55 `COMPLETED`** (including `M6-OPS-T06` for its authorized scope and `M6-OPS-T01` for its full authorized scope), **0 `IN_PROGRESS`**, **5 `PLANNED`** (`M1-T03` + `M6-OPS-T02/T03/T04/T05`), **0 `READY`**, **4 `BLOCKED`** (`M1-T07`, `M1-T08`, `M6-OPS-T07`, `M6-OPS-T08`), **8 `CANCELLED`**, and **64 active**. Future tasks are not ready merely because they exist in the legacy HTML. Thirteen non-Rust client/retirement records remain outside current execution scope and require an explicit owner scope change. M6-OPS is distinct from the legacy HTML "M6" record and from any production deployment authorization.

## Rust workspace

The existing eight-crate workspace is retained:

| Crate | Responsibility |
|---|---|
| `pizzora-core` | Deterministic money, pricing, cart validation, coupons, and state machines; no I/O |
| `pizzora-uniffi` | Existing FFI boundary; not active M5 execution scope |
| `pizzora-config` | Fail-fast environment configuration and secret handling |
| `pizzora-db` | SQLx repositories and the only migrator for accepted migrations `0001`–`0011` |
| `pizzora-auth` | Custom identity, sessions, refresh lifecycle, RBAC, WS tickets, sealed email outbox |
| `pizzora-payments` | Razorpay/payment lifecycle support; only checkout dependencies in M5 |
| `pizzora-workers` | Existing worker loops and outbox processing; no M5 redesign |
| `pizzora-api` | Axum HTTP/WS, DTOs, OpenAPI, commerce routes/services, and M5 tests |

See [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md) §4 and [decisions/README.md](decisions/README.md).

## Verification evidence — historical, not rerun now

### M5 planning audit at the same HEAD (reported 2026-12-05)

Run from `rust/` with `RUSTUP_TOOLCHAIN=1.88.0`:

| Command | Historical result |
|---|---|
| `cargo fmt --all -- --check` | Passed, exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed, exit 0 |
| `cargo test --workspace` | **111 passed / 0 failed / 47 ignored** |

The 47 ignored tests were live-PostgreSQL suites. **They were not executed and were not passing tests in that audit. No live database was used.** Source: [RUST_PORT_M5_COMMERCE_PLAN.md](../RUST_PORT_M5_COMMERCE_PLAN.md) §3.2 and Appendix B.

### Earlier M4.9 verification (historical)

The M4.9 report records the same 111/0/47 hermetic result and, separately, **47 passed / 0 failed** in an owner-authorized disposable PostgreSQL 18.6 live matrix. That earlier live run does not establish current M5 commerce coverage and was not rerun during roadmap creation. Source: [RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md](../RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md) §G.

### Roadmap bootstrap verification

No Cargo command, migration, database operation, build, or deployment was run for this documentation-only assignment. Documentation structure, status arithmetic, relative links, and Git diff scope are checked separately and recorded in the final handoff.

### M5-T08.1 independent verification and M5-T01 hermetic slice (2026-12-07)

Run from `rust/` with toolchain 1.88.0 (pinned by `rust-toolchain.toml`), branch `rust-m4-auth`, HEAD `920f9418` before and after, no database or external service:

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_commerce_contracts -- --test-threads=1` | **17 passed / 0 failed / 0 ignored**, exit 0 — confirms the T08.1 report claim |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` (pre-change tree) | **128 passed / 0 failed / 47 ignored across 33 groups**, exit 0 — confirms the T08.1 report claim |
| `cargo test -p pizzora-api --test m5_catalog_contracts` (new T01 slice, run twice) | **6 passed / 0 failed / 0 ignored** both runs — deterministic, no state leaks |
| `cargo fmt --all -- --check` / `cargo clippy --workspace --all-targets -- -D warnings` (post-change) | both exit 0 |
| `cargo test --workspace` (post-change) | **134 passed / 0 failed / 47 ignored across 34 groups**, exit 0 — T08.1 baseline 128 + 6 new; ignored count unchanged |

The 47 ignored tests are live-PostgreSQL suites; they were not executed and are not passing tests. No PostgreSQL, Redis, Razorpay, migration, or production data was touched. Evidence sources: [M5-T08.1 task document §16](tasks/M5-T08.1.md), [M5-T01 task document §15](tasks/M5-T01.md).

### M5-T06 hermetic slice and hermetic-remainder audit (2026-12-07 second session)

The M5-T01 handoff required verifying that no hermetic opportunity was missed before stopping at the live-PG gate. That audit **corrected the previous session's claim** that every pre-database commerce validation was already covered: zones `create_zone` had untested `INVALID_AREA_NAME`/`INVALID_MIN_ORDER` and slots `create_slot` had untested `INVALID_TIME`/`INVALID_CUTOFF_MINUTES`, all running before their first query. T06's dependency list has no T01 prerequisite and the task-index notes explicitly permit T05/T06 work to precede T07, so the hermetically executable T06 slice was implemented without crossing any authorization gate. The same audit recorded remaining hermetic opportunities that belong to prerequisites-incomplete tasks: M5-T05 coupon create-path codes (`INVALID_DISCOUNT_VALUE`, `INVALID_PERCENT_BPS`, `INVALID_MAX_DISCOUNT`, `INVALID_MIN_ORDER`, `INVALID_MAX_USES_PER_USER`, all pre-DB via `CouponEvaluator::validate_coupon_params`), and the pre-DB checkout cart-parse/`EMPTY_CART` plus env-flag `FEATURE_DISABLED` paths under T07/T02/T03/T04.

Run from `rust/` with toolchain 1.88.0, branch `rust-m4-auth`, HEAD `920f9418` before and after, no database or external service:

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_delivery_contracts` (new T06 slice, run twice) | **4 passed / 0 failed / 0 ignored** both runs — deterministic, no state leaks |
| `cargo fmt --all -- --check` | exit 0 (after repairing the local toolchain's missing `cargo-fmt` binary by reinstalling the 1.88.0 toolchain; environment repair only) |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` (post-change) | **138 passed / 0 failed / 47 ignored across 35 groups**, exit 0 — previous state 134 + 4 new; ignored count unchanged |

Evidence source: [M5-T06 task document §15](tasks/M5-T06.md).

### M5-T05 hermetic slice — hermetic remainder exhausted (2026-12-07 third session)

With the live-PostgreSQL gate still closed, the handoff's fallback path was executed: M5-T05's hermetically executable slice. New `rust/crates/pizzora-api/tests/m5_coupons_contracts.rs` (3 tests, no production source change) pins the `M5-CPN-001`–`005` inventory and `cart:manage`/`owner:coupons_manage` permissions, proves the five previously uncovered pre-DB create-path validations at the service boundary (`INVALID_DISCOUNT_VALUE`, `INVALID_PERCENT_BPS`, `INVALID_MAX_DISCOUNT`, `INVALID_MIN_ORDER`, `INVALID_MAX_USES_PER_USER` — all raised by `CouponEvaluator::validate_coupon_params` before the first query), and extends the executable OpenAPI item-route gap to the coupon surface. Existing core evaluator coverage was reused, not duplicated; the T08.1-proven `INVALID_COUPON_CODE`/`INVALID_COUPON_WINDOW`/`INVALID_MAX_USES` codes were not re-asserted. One intermediate fix: a single-element `for` loop was replaced with a direct assertion after rustfmt and `clippy::single_element_loop` both flagged it. After this slice, **no hermetic M5 authoring remains**: the pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete.

Run from `rust/` with toolchain 1.88.0, branch `rust-m4-auth`, HEAD `920f9418` before and after, no database or external service:

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_coupons_contracts` (new T05 slice, run twice) | **3 passed / 0 failed / 0 ignored** both runs — deterministic, no state leaks |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 (exit code captured from cargo itself, not the pipeline) |
| `cargo test --workspace` (post-change) | **141 passed / 0 failed / 47 ignored across 36 groups**, exit 0 — previous state 138 + 3 new; ignored count unchanged |

Evidence source: [M5-T05 task document §15](tasks/M5-T05.md).

### M5-T01 live catalog verification (2026-12-07 fourth session)

The owner instructed "proceed to next task", which authorized the disposable live phase for the current handoff task (M5-T01). The sandbox had no PostgreSQL, so a loopback-only disposable environment was provisioned and documented: PGDG `postgresql-18` **18.7** (Ubuntu 18.7-1.pgdg24.04+5; the historical M2/M4 environment was 18.6 — same major, newer minor, recorded here as the version delta), cluster `18/main` on 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Each live test gets a fresh migrated `pizzora_it_<12hex>` database via the existing `setup_pool()` harness; serial `--test-threads=1`; 0 leftover `pizzora_it_%` databases after cleanup. The bootstrap recipe is in [NEXT_TASK.md](NEXT_TASK.md).

New `rust/crates/pizzora-api/tests/pg18_m5_catalog.rs` (5 live ignored tests): active-only public menu + modifier wire fields with product scoping; inactive-row exclusion and owner lists including inactive rows; owner CRUD/soft-deactivation success plus `CATEGORY_EXISTS`/`CRUST_EXISTS`/`TOPPING_EXISTS` and `CATEGORY_NOT_FOUND`/`PRODUCT_NOT_FOUND`/`VARIANT_NOT_FOUND`/`CRUST_NOT_FOUND`/`TOPPING_NOT_FOUND` negatives; `401`/`403` (`MISSING_PERMISSION`)/owner-success RBAC matrix across all owner catalog write classes; cache invalidation after every owner catalog write class. Modifier rows seeded via the documented test-only SQL path; no owner modifier-admin route added.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_catalog -- --ignored --test-threads=1` | **5 passed / 0 failed / 0 ignored**, exit 0 — repeated runs, including after the final negative-code addition and after the sandbox restart re-provisioned the environment |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage -- --ignored --test-threads=1` | **1 passed / 0 failed** — existing image/catalog regression preserved and green at the same HEAD |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace` (hermetic) | **141 passed / 0 failed / 52 ignored across 37 groups**, exit 0 — 52 ignored = 47 prior live suites + the 5 new live tests; hermetic passes unchanged |

No production source, route, schema, migration, or M4 change; no commits or pushes. Evidence source: [M5-T01 task document §15](tasks/M5-T01.md).

### M5-T06 live zone/slot verification (2026-12-07 fifth session, w1:p1)

Exclusive disposable-PostgreSQL slot, pre-flight verified: cluster online, zero `pizzora_it_%` databases, zero active non-idle sessions. New `rust/crates/pizzora-api/tests/pg18_m5_delivery.rs` (5 live ignored tests, suite-local helpers, no shared-file edits) proves the remaining M5-T06 live scope: serviceability hit/miss and owner zone CRUD with minimum/fee boundaries; public slot listing bookability and reasons; owner slot CRUD, duplicate/not-found conflicts, and capacity guards with real reservations; scheduled-checkout validation (`SCHEDULED_SLOT_REQUIRED`, `UNEXPECTED_SCHEDULED_SLOT`, `SLOT_NOT_FOUND`, `SLOT_UNAVAILABLE` mismatch/inactive, `SLOT_CUTOFF_PASSED`, `SLOT_FULL`) plus valid scheduled/ASAP success; three deterministic final-seat races (barrier-released, `FOR UPDATE` row-lock serialization) with exactly one winner each and DB `reserved_count=1`/one reservation/one order per slot; in-use delete guard `SLOT_IN_USE` versus unused 204.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_delivery -- --ignored --test-threads=1` (live, disposable PG 18.7) | **5 passed / 0 failed / 0 ignored**, exit 0 — three serial runs, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** — related regression green |
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | **4 passed / 0 failed** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 59 ignored across 38 groups**, exit 0 — this suite adds exactly +5 ignored live tests; other deltas come from external RT-01/API-01/API-02 remediation work in the tree |
| `git diff --check` | exit 0 |

Cleanup: leftover `pizzora_it_689654e40c24` dropped by exact name; final inventory **zero** `pizzora_it_%` databases, zero active sessions. `pizzora_admin` and `pizzora_it_admin` untouched. No production source, schema, migration, or M4 change; no commits or pushes. Evidence source: [reviews/M5_T06_IMPLEMENTATION_REPORT.md](../reviews/M5_T06_IMPLEMENTATION_REPORT.md).

### M5-T05 live coupon verification (2026-12-08, w1:p1)

The sandbox reset wiped PostgreSQL before the live run; a BLOCKED report was sent to the orchestrator, which restored the environment using the documented NEXT_TASK.md recipe; execution resumed from the bounded state without repeating authoring. Exclusive disposable-PostgreSQL slot, pre-flight verified: cluster online, zero `pizzora_it_%` databases, zero active non-idle sessions. New `rust/crates/pizzora-api/tests/pg18_m5_coupons.rs` (4 live ignored tests, suite-local helpers, no shared-file edits) proves the remaining M5-T05 live scope: available-coupon filtering with eligibility reasons, remaining global/user uses and estimated discounts, time/inactive exclusion, min-order ordering, no-subtotal behavior, and lowercase-code redemption normalization; inactive/not-started/expired/min-order negative matrix with 422 codes plus global/per-user limit rejections; owner CRUD with code normalization, duplicate/not-found conflicts, malformed timestamp, usage-bound limit updates, delete-unused hard delete versus delete-used soft-deactivation with customer-list exclusion; three deterministic final-global-use races (barrier + `FOR UPDATE` row lock) with exactly one winner each and DB `usage_count=1`/one redemption/one reservation per coupon.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_coupons --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **4 passed / 0 failed / 0 ignored**, exit 0 — two serial runs, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** — related regression green |
| `cargo test -p pizzora-api --test m5_coupons_contracts --all-features --locked` | **3 passed / 0 failed** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 63 ignored across 39 groups**, exit 0 — this suite adds exactly +4 ignored live tests |
| `git diff --check` | exit 0 |

Verified status distinctions: lookup-by-code `COUPON_NOT_FOUND` 422 (`DbError::Unprocessable`) versus owner-CRUD by-id 404 (`DbError::NotFound`), and sequential validate-stage 422 versus concurrent reserve-stage 409 for usage-limit errors. Cleanup: leftover `pizzora_it_0731dbecc0d7` dropped by exact name; final inventory **zero** `pizzora_it_%` databases, zero active sessions; `pizzora_admin` and `pizzora_it_admin` untouched. No production source, schema, migration, or M4 change; no commits or pushes. Evidence source: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md).

### Bounded CPN-05/SLOT-04 expiry-release verification (2026-12-15)

Run under the owner's separately authorized, test-only scope. Implementor A changed only `rust/crates/pizzora-workers/tests/pg18_workers.rs` (**48 added / 0 deleted**). The patch asserts, after `WorkerRuntime::run_all_once()`: `coupon_reservations` `EXPIRED` with `expires_at NULL`; `coupons.usage_count=0`; `scheduled_slot_reservations` `EXPIRED` with `expires_at NULL`; exactly one `order_id`/`ingredient_id`/`EXPIRE_RELEASE` ledger row with deltas `0`/`-200`; the existing `scheduled_slots.reserved_count` decrement assertion unchanged.

Independent review initially **REJECT**ed persistence of disposable DB URI/password and test JWT in the implementation report. The report was redacted without changing the 48-line patch, and independent re-review was **ACCEPT**.

| Command / check | Result |
|---|---|
| `cargo fmt --all -- --check` (implementation and integration tree) | PASSED, exit 0 |
| Targeted workers Clippy (implementation) and workspace Clippy (integration tree) | PASSED, no warnings/errors |
| `cargo test -p pizzora-workers --all-features --locked` (hermetic workers) | PASSED: **4 passed / 0 failed**, with **4 ignored** live workers tests |
| Focused live expiry test | PASSED: **1 passed / 0 failed / 3 filtered** |
| Full workers live suite | PASSED: **4 passed / 0 failed** |
| Hermetic workspace at integration tree | PASSED: **160 passed / 0 failed / 135 ignored** |
| Serial live selected regressions | PASSED: workers 4/0, coupons 4/0, delivery 5/0, checkout lifecycle 2/0, zero-total 6/0 (**21/0**) |

Environment was loopback-only disposable PostgreSQL **18.7** at `127.0.0.1:5432` with admin DB `pizzora_admin`; preflight found zero test databases and zero non-idle sessions. One current-run leftover, `pizzora_it_8c2a2a89ab0c`, was dropped by exact name with a final zero inventory; no secret was persisted. The integration commit is `57431b4d52c1596430992a7b7372a993a641490e`, and the live HTTPS remote ref matched. The initial SSH host-key check failed before any connection, so publication used the existing GitHub credential mechanism over HTTPS.

Boundaries: committed-COD behavior, Worker Phase 2, order version/status-history/audit assertions, multi-worker contention, and paging remain unauthorized/not covered.

### M5-T08 final parent consolidation (2026-12-16)

Owner authorization covered the final parent-level consolidation at the latest verified HEAD. The final VAL-03 correction at `891748b` was test-only (**21/2**) and independently reviewed **ACCEPT**. It adds `assert_ud11_mutation_stripped_cart_equality`, requiring UD-11's accepted additive `mutation` object on PUT, its absence on GET, removal of only that key, and exact remaining-body equality.

| Check / command | Result |
|---|---|
| `git rev-parse HEAD` | `891748b3025d051cb154b2da64c67c4885cc099c` |
| `git ls-remote https://github.com/imanpr33trai/pizzabi.git refs/heads/rust-m4-auth` | Same `891748b…` after publication |
| `cargo fmt --all -- --check` | PASSED |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASSED |
| `cargo check --workspace --all-features --locked` | PASSED |
| `cargo test --workspace --all-features --locked` (hermetic) | PASSED: **160 passed / 0 failed / 135 ignored** |
| Final serial live matrix | PASSED: **118 passed / 0 failed** |

The **135 ignored tests were not passing** in the hermetic gate. Final live suite counts were catalog 5, cart core 2, cart persistence/concurrency 2, cart validation 3, coupons 4, delivery 5, quote core 2, quote/checkout consistency 3, checkout idempotency residue 3, checkout inventory race 3, checkout lifecycle 2, checkout snapshots 4, Phase 8 6, Q-1 3, Q-2 1, Q-3 3, B-20.1 4, B-20.2 2, zero-total 6, inventory/recipe 5, HTTP contracts 17, VAL-03 legacy 1, VAL-03 Phase 8 1, VAL-04 4, UD-10 10, UD-11 11, workers 4, capture/webhook 1, and retry 1.

Environment was loopback-only disposable PostgreSQL **18.7** at `127.0.0.1:5432`, admin DB `pizzora_admin`, with zero preflight test DBs/non-idle sessions, fresh isolated `pizzora_it_%` databases, and no secrets persisted. Final current-run leftover `pizzora_it_c81d91030dc2` was verified as a 12-migration disposable DB and dropped exact-name; final inventory was zero test DBs and zero non-idle sessions.

Operational history is preserved: rustfmt/clippy component installation was environment-only; the first live attempt failed before DB creation because automatic extraction produced an empty `DATABASE_URL`; the second live attempt reached UD-10 L05 and failed `400 QUOTE_INVALID` versus `409 QUOTE_STALE` because `JWT_SECRET` was set although the UD-10 suite requires no/default secret, and its DB `pizzora_it_2b0570f36b13` was verified/dropped; stale unrelated `pizzora_it_a819ad720744` was verified and dropped. CI-pinned `1.88.0` was **NOT EXECUTED**.

[M5-T08](tasks/M5-T08.md) is therefore `COMPLETED` at `891748b`. Broader M5 owner acceptance remains separate.

## Open blockers and unresolved decisions

- **M5 plan review:** **resolved 2026-12-11 (D-05 approved as written)**. The authorized behavior changes subsequently received their own implementation, independent review, and evidence; all are now reconciled by the 2026-12-16 final parent consolidation.
- **B-20.1:** **resolved** — independent review **ACCEPT WITH LIMITATIONS** `4595c1a`; merged hermetic **155/0/99 across 52 groups**, selected live **37/0**. The three P3 records, including the pre-existing hard-path limit/overlap mapping item, are retained in [M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).
- **B-20.2:** **resolved** — independent re-review **ACCEPT** `a119fcdc`; merged hermetic **155/0/95 across 51 groups**, selected live **33/0**. Evidence: [M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-1:** **resolved** — implementation `d83f2e6`, independent **ACCEPT** `3d2dcaa`; merged hermetic **155/0/108 across 54 groups**, selected live **46/0**. Evidence: [M5_Q1_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-2:** **resolved** — implementation `fb8e6b2`, independent **ACCEPT** `d1d1917`; merged hermetic **155/0/109 across 55 groups**, selected live **47/0**. Evidence: [M5_Q2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).
- **T08.2:** **completed** — final exact-SHA matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` with live **97/0** and independent **ACCEPT**. Evidence: [M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-3:** **resolved** — implementation `4eadf47`, independent **ACCEPT** `03865ff`, final hermetic **155/0/93 across 50 groups**, focused live **12/0**. Evidence: [M5_Q3_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).
- **T07-ZERO-TOTAL:** **resolved** — D-01 Option A implemented as documentation/tests only; independent review **ACCEPT** `6cae44d`; merged hermetic **155/0/105 across 53 groups**, selected live **43/0**. Evidence: [M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md).
- **Worker expiry Phase 2:** not authorized under D-02. Phase 1 remains accepted; the separate bounded 2026-12-15 CPN-05/SLOT-04 scope at `57431b4` does not reopen or authorize it.
- **UD-10:** **resolved 2026-12-14** — Option D implemented (`1c0266f`), independent review **ACCEPT**, integrated at `127ca1b`; live UD-10 suite 10/0; QUOTE-04 satisfied; M5-T04 and M5-T07 `COMPLETED`.
- **UD-11:** **resolved 2026-12-15** — Option B implemented (`dcdcba2`/`4d092de`), independent review **ACCEPT**, integrated at `47633642`; live UD-11 suite 11/0; the authorized additive `0012` migration is applied and existing migrations remain immutable. Durable undo, new routes, and mandatory preconditions before rollout approval remain unauthorized.
- **CPN-05/SLOT-04 expiry release:** **resolved 2026-12-15** under the separately authorized bounded, test-only scope at `57431b4`. Committed-COD cancellation coupon treatment remains a separate open business-contract question; no broader M5 owner acceptance is claimed here.
- **M5-T08 parent:** **completed 2026-12-16** at `891748b`; broader M5 exit/owner acceptance remains a separate owner decision.
- **Live PostgreSQL authorization:** given by the owner for the M5 disposable phase, the bounded CPN/SLOT run, and the 2026-12-16 final parent matrix; each remains loopback-only and disposable: never production, never a production clone, current-run test resources only.
- **UD-06 shared-environment history:** remains unattested and restricts shared-environment migration execution; it is not a reason to access a shared database.
- **M6-OD-05 security/config policy:** **PARTIAL OWNER DECISION 2026-12-18**, not full approval. Exact CORS origins remain deferred and MATRIX still requires explicit row/value approval; T03 remains `PLANNED`. Exact metrics deployment/listener topology is later scoped with M6-OD-07, and implementation or `READY` still requires a separate scoped assignment and the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs`.
- **M6-OD-06 observability/health policy:** **PARTIAL/DIRECTION-ONLY OWNER DECISION 2026-12-19**, not full approval. Expanded observability/D-06.2 and T-01–T-10/proposed SLOs remain direction only, with no numeric threshold/window/grace/hold-down/escalation/SLO approved; T04 remains `PLANNED`. Health Option A keeps current worker behavior and the existing `HEALTHY`/`UNHEALTHY` mapping, sensitive-log redaction and worker/event/cycle correlation are design policies only, and implementation or `READY` still requires full selected catalog/SLO approval, a separate scoped assignment, exclusive/serialized shared-file ownership with T02, and required review.

See [BLOCKED.md](BLOCKED.md) for dependencies and work that can proceed independently.

## Current handoff

[M5-T08.1](tasks/M5-T08.1.md), [M5-T01](tasks/M5-T01.md), [M5-T02](tasks/M5-T02.md), [M5-T03](tasks/M5-T03.md), [M5-T04](tasks/M5-T04.md), [M5-T05](tasks/M5-T05.md), [M5-T06](tasks/M5-T06.md), [M5-T07](tasks/M5-T07.md), [M5-T08.2](tasks/M5-T08.2.md), [M5-T08](tasks/M5-T08.md), [Q-3](tasks/Q-3.md), [Q-1](tasks/Q-1.md), [Q-2](tasks/Q-2.md), [B-20.2](tasks/B-20.2.md), [B-20.1](tasks/B-20.1.md), [UD-10](tasks/UD-10.md), and [UD-11](tasks/UD-11.md) are `COMPLETED`. The final parent verification at `891748b` passed fmt/Clippy/check, hermetic **160/0/135**, and the final serial live matrix **118/0**, including UD-10 10/0, UD-11 11/0, and workers 4/0. M5 remains accepted only at its 2026-12-14 current scope: broader owner acceptance is separate, committed-COD treatment is open, Worker Phase 2 is not authorized, and no M5 task is `READY`. Full handoff: [NEXT_TASK.md](NEXT_TASK.md).

**M6-OPS handoff (2026-12-17, after the T01 completion sync):** the owner approved [M6-OPS](milestones/M6-OPS.md) with amendments as the active development milestone (M6-OD-02/M6-OD-03). [M6-OPS-T06](tasks/M6-OPS-T06.md) is **`COMPLETED` for its authorized scope only** — the [residual evidence matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) (32 rows: 20 PRESENT / 9 GAP / 3 EXCLUDED) was initially REJECTed (citation-accuracy P2, precision P3), corrected documentation-only, and independently re-reviewed **ACCEPT** ([review](../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md)); no new tests or runtime work occurred; its GAP rows remain open and its EXCLUDED rows remain owner-gated. [M6-OPS-T01](tasks/M6-OPS-T01.md) is **`COMPLETED` for its full authorized scope**: global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension, integrated at `8540b5ddca7054eb3968d2197871821687489a38` — OpenAPI coverage 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic workspace 168/0/135 (the 135 ignored tests were not passing and not executed); fmt/Clippy/check PASS; independent review **ACCEPT** ([report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)) after the ignored-count correction (121 → 135). [M1-T03 closure evidence](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md) is recorded — M1-T03 itself remains `PLANNED` because M6-OD-12 remains AWAITING OWNER. [M6-OPS-T02](tasks/M6-OPS-T02.md)–[M6-OPS-T05](tasks/M6-OPS-T05.md) are `PLANNED` behind M6-OD-04/05/06/07; [M6-OPS-T07](tasks/M6-OPS-T07.md) and [M6-OPS-T08](tasks/M6-OPS-T08.md) are `BLOCKED` on M6-OD-08/09. No task is `READY`, and no production deployment authorization or production-readiness claim is implied.

**M6-OD-05 partial-decision handoff (2026-12-18):** the owner recorded **M6-OD-05 as a PARTIAL OWNER DECISION, not full APPROVED**. CORS-A is selected as direction only with the exact origin list deferred and no domain or empty allowlist approved. METRICS-A is design policy only for private/loopback binding of both API and worker `/metrics` listeners; exact deployment/listener topology is later scoped with M6-OD-07. BOOT-A selects guarded one-shot CLI design policy with production `BOOTSTRAP_OWNER_*` fail-fast behavior, fresh-database or explicit recovery, existing-email refusal outside recovery, credential cleanup, and repeat tests. SEC-A selects fail-fast validation/redaction across all production-required families. MATRIX is direction only with no row or value approved. T03 remains `PLANNED`; exact CORS origins, explicit matrix approval, a separate scoped implementation assignment, and the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` remain gates before implementation or `READY`. Milestone and registry totals remain **2/8** and **72 total / 55 completed / 0 ready / 5 planned / 4 blocked / 8 cancelled / 64 active**, respectively. No implementation, environment access, or production-readiness claim is authorized by this sync.

**M6-OD-06 partial-decision handoff (2026-12-19):** the owner recorded **M6-OD-06 as a PARTIAL/DIRECTION-ONLY OWNER DECISION, not full APPROVED**. Expanded observability/D-06.2 is direction only, with no implementation, deployed dashboard, alert deployment, or external platform adoption. T-01–T-10 and proposed SLOs are direction only; no numeric threshold, window, grace, hold-down, escalation, or SLO is approved, and later explicit full selected catalog/SLO approval is required. Health / Option A keeps current worker behavior and the existing `HEALTHY`/`UNHEALTHY` mapping with no response-shape compatibility change; the package's proposed Option B and no-T02 fallback remain request-time history and do not imply M6-OD-04 implementation. Sensitive-log policy selects `client_ip` hashing and raw-path replacement by route template or unmatched as design policy only, with redaction tests required at implementation. Correlation selects the worker/event/cycle default as design policy only; API request-to-outbox-to-worker linkage remains a recorded gap, and optional end-to-end design/persisted columns remain unselected and separately gated. T04 remains `PLANNED`; full selected catalog/SLO approval, a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02, and required review remain gates before implementation or `READY`. Milestone and registry totals remain **2/8** and **72 total / 55 completed / 0 ready / 5 planned / 4 blocked / 8 cancelled / 64 active**, respectively. No implementation, environment access, or production-readiness claim is authorized by this sync.
