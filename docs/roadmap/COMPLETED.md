# Completed Work Register

This register records completed work with its evidence. Test results are **historical** unless a new execution record explicitly says otherwise. Dates below come from repository documents or verified Git commit metadata; no dates are inferred.

Current acceptance note: the owner baseline supplied for this roadmap on **2026-12-06** records **M4.1–M4.9 accepted and closed**. This current status supersedes older report banners that said “awaiting owner acceptance”; those reports are preserved unchanged.

M5 completion is recorded per task below. **M5-T08.1**, **M5-T01**, **M5-T02 (current contract)**, **Q-3**, and **B-20.2** are completed with their scoped evidence. M5-T02 remains limited by UD-11. B-20.1/Q-1/Q-2 and other M5 parents remain open as indexed.

## Milestone ledger

| Milestone | Completion state | Commit/evidence | Important areas | Verification and acceptance |
|---|---|---|---|---|
| M0 — repository baseline | Historically accepted according to M2 report §1; all 10 baseline tasks completed | [RUST_PORT_BASELINE.md](../RUST_PORT_BASELINE.md), [legacy HTML](../RUST_BACKEND_PORT_ROADMAP.html); no M0 commit asserted | Baseline inventory and audit | M0's broad multi-runtime audit is historical evidence, not current execution scope. Individual baseline records are retained without authorizing new non-Rust work. |
| [M1 — architecture reconciliation](milestones/M1.md) | Complete with blockers; M2 report §1 records owner acceptance of M0/M1 | [RUST_PORT_M1_REPORT.md](../RUST_PORT_M1_REPORT.md), [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md); report is untracked and no M1 commit is claimed | Conflict register C-01–C-13, crate map, accepted contracts and decision gates | Documentation-only report dated 2026-12-02. OpenAPI expansion and explicit owner-gated tasks were not falsely closed. |
| [M2 — database foundation](milestones/M2.md) | Complete with blockers; post-acceptance record retained | [RUST_PORT_M2_REPORT.md](../RUST_PORT_M2_REPORT.md); report is untracked and no M2 commit is claimed | Accepted migrations `0001`–`0011`, invariants, locking, fresh/adoption/recovery profiles | Historical 2026-12-02 disposable PG 18.6: 67 hermetic passed/21 ignored plus 21 live passed, combined 88/0. UD-06 shared-environment fact remains open. |
| [M3 — Rust core](milestones/M3.md) | Implementation and verification completed | `9ccfa3f26eb9a8070be8490ec3aeffeaf36fadb1`, `80910170dbf2c0bcf46ee62dca116d73baeb5ae9`, `f3213cf9c4dda913a5ab39fdd418662795576724`; [M3 report](../RUST_PORT_M3_REPORT.md) | Core pricing/cart/coupon/state rules and minimal API loader correction | Detailed body reports 84 hermetic passed/0 failed/22 ignored and later 22 live passed. Header's 21 ignored is an unresolved documentation inconsistency. M3 report initially said ready for owner review; subsequent accepted M4 baseline consumes it as a predecessor. |
| [M4 — authentication/security](milestones/M4.md) | **M4.1–M4.9 accepted and closed under current owner baseline** | Final accepted HEAD `920f9418af5453ace2178dab0d1dd2b742071b71`; detailed tasks below | Custom auth, passwords, refresh, recovery, RBAC, API/WS/DB security, final verification | M4.9 historically reports 111 hermetic passed/47 ignored and a separate 47/0 disposable-PG live matrix. No current rerun was performed for this roadmap. |

## M1 completed tasks

Evidence for all rows: [RUST_PORT_M1_REPORT.md](../RUST_PORT_M1_REPORT.md) and [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md), with owner acceptance recorded in [RUST_PORT_M2_REPORT.md](../RUST_PORT_M2_REPORT.md) §1. M1 was documentation-only; no source implementation or M1 commit is asserted.

| Task ID | Name | Status | Changed areas / acceptance evidence | Date |
|---|---|---|---|---|
| M1-T01 | Route responsibility matrix | COMPLETED | Baseline route matrix and architecture §5 disposition; detailed field freeze correctly left to later work | 2026-12-02 |
| M1-T02 | Rust API contracts and DTO policy | COMPLETED | Compatibility-first policy and seven divergence dispositions recorded | 2026-12-02 |
| M1-T04 | Auth/authz boundaries | COMPLETED | Custom HS256/Argon2id authority and RBAC boundaries preserved; Better Auth not silently substituted | 2026-12-02 |
| M1-T05 | Preserved client integration requirements | COMPLETED | Historical boundary documentation completed; no client execution or modification is claimed by this registry | 2026-12-02 |
| M1-T09 | Target architecture document | COMPLETED | `RUST_PORT_ARCHITECTURE.md` created with eight-crate map and authority rules | 2026-12-02 |
| M1-T10 | Conflict reconciliation | COMPLETED | Thirteen evidence-backed C-01–C-13 records and non-conflicts recorded | 2026-12-02 |
| M1-T11 | M1 report | COMPLETED | Initial state, decisions, evidence, unresolved gates, and M2 entry conditions recorded | 2026-12-02 |

M1-T03 remains planned, M1-T07/M1-T08 blocked, and M1-T06 cancelled by later accepted M4 D-1/D-10. They are not listed as completed.

## M2 completed tasks

Evidence: [RUST_PORT_M2_REPORT.md](../RUST_PORT_M2_REPORT.md), especially §§4–12. All execution was on an owner-authorized disposable PostgreSQL 18.6 environment. These are historical results, not a current live-database claim.

| Task ID | Name | Status | Completion and verification evidence | Date |
|---|---|---|---|---|
| M2-T01 | Immutable Flyway V1–V3 | COMPLETED | Static byte identity and live adoption/fresh paths passed | 2026-12-02 |
| M2-T02 | Accepted SQLx `0001`–`0011` | COMPLETED | Fresh bootstrap, synthetic Flyway adoption, rollback/reapply; 11/11 SQLx checksums verified live | 2026-12-02 |
| M2-T03 | Competing lineage reconciliation | COMPLETED | Owner-confirmed accepted lineage; competing proposals remain not adopted | 2026-12-02 |
| M2-T04 | M2 decision dependencies | COMPLETED | UD-05 confirmed; UD-06 handled only as an owner-directed test-scope restriction, not factual shared-history resolution | 2026-12-02 |
| M2-T05 | Fresh database profile | COMPLETED | Isolated, empty, loopback-only disposable profile defined and exercised; managed staging not claimed | 2026-12-02 |
| M2-T06 | Schema invariants | COMPLETED | 51 tables, 25 named indexes, FK/check inventory and tamper-negative verification recorded | 2026-12-02 |
| M2-T07 | Migration locking/concurrency | COMPLETED | Advisory lock `884210001` and concurrent migrator serialization executed | 2026-12-02 |
| M2-T08 | Fresh migration/recovery | COMPLETED | Fresh/adoption/reapply, interruption/resume, connection failure and recovery profiles passed | 2026-12-02 |
| M2-T09 | Static exact-HEAD integrity audit | COMPLETED | Versions, additive strategy, table/index sets, FK resolution, checksums, and byte identity audited | 2026-12-02 |
| M2-T10 | M2 report | COMPLETED | Gates, environment identity, commands/results, limitations, and M3 readiness recorded | 2026-12-02 |
| M2-T11 | Owner/DBA prerequisite guide | COMPLETED | M2 §11 records the guide; available evidence is `RUST_PORT_UD06_EVIDENCE_GUIDE.md`. The legacy HTML's `M2_OWNER_PREREQUISITES_GUIDE.md` filename is not present and is treated as a stale citation. | 2026-12-02 |

## M3 completed tasks

Implementation commit: `9ccfa3f26eb9a8070be8490ec3aeffeaf36fadb1` (2026-12-02). Post-acceptance loader correction: `80910170dbf2c0bcf46ee62dca116d73baeb5ae9` (2026-12-03). CI documentation: `f3213cf9c4dda913a5ab39fdd418662795576724` (2026-12-03). Evidence: [RUST_PORT_M3_REPORT.md](../RUST_PORT_M3_REPORT.md).

| Task ID | Name | Status | Changed areas and acceptance evidence |
|---|---|---|---|
| M3-T01 | Canonical modifier behavior audit | COMPLETED | Accepted UI-lineage rules pinned; competing nightly concepts not imported; UD-01/02/04 untouched |
| M3-T02 | Pricing calculations | COMPLETED | Checked integer-paise arithmetic, rounding, allocation, tax split, overflow and boundary tests |
| M3-T03 | Cart validation/configuration identity | COMPLETED | Modifier-array normalization, order-insensitive merge/cap, sync rules, and canonical config validation |
| M3-T04 | Cheese/sauce/topping rules | COMPLETED | Availability-gated extras, canonical issue codes, standard-topping views, and vectors |
| M3-T05 | Half-and-half calculations | COMPLETED | Averaged-half arithmetic, limits, identity-keyed checks, unavailable fallback; later loader regression fixed and tested |
| M3-T06 | Coupon/discount calculations | COMPLETED | Eligibility, limits, reasons, caps, and rounding test matrix |
| M3-T07 | Delivery/checkout calculations | COMPLETED | Pure arithmetic verified; DB-coupled API behavior explicitly left to M5 |
| M3-T08 | Order state transitions | COMPLETED | Customer/owner/KDS/payment forbidden paths and causal tracker coverage |
| M3-T09 | Golden parity verification | COMPLETED | Combined corpus and canonical 33-vector fixture historically executed; report and raw evidence retained. No cross-runtime command was run for this roadmap. |

Historical M3 detailed verification: Rust hermetic **84 passed / 0 failed / 22 ignored**, focused core suites green, and a later disposable-PG round **22 passed / 0 failed**. The report header says 21 ignored; that discrepancy is not silently corrected here.

## M4.1–M4.9 completion history

All listed commits were checked for existence and ancestry to current HEAD. Test results below are document-reported historical evidence. “Changed areas” summarizes the accepted record rather than authorizing new work.

| Task | Status | Verified commit references | Important changed areas | Historical verification and acceptance evidence | Evidence date |
|---|---|---|---|---|---|
| **M4.1 — JWT/session security** | COMPLETED; owner-accepted | `eae3c696c687a4b811a97ba45e70fc6beaa9c4e0` | Test-only JWT/session matrix; no production change | Plan §2/§15: 11 added tests; auth lib 17/0/1, workspace 95/0/22, disposable live 22/0. Accepted policies include HS256, issuer, no audience, leeway 0, and fail-closed sessions. | 2026-12-03 |
| **M4.2 — Password security** | COMPLETED; owner-accepted | `0154f2c8b01551292e097f59998fe17dcc8dec12`, `448eb262e0c7d462f12ac6c50e09de741936449f` | Argon2id PHC resource bounds; unknown-account dummy verification; tests | Plan §3/§15: 8 added tests; auth lib 25/0/1, workspace 103/0/22, live 22/0. Rehash-on-login deferred, not incomplete acceptance. | 2026-12-03 |
| **M4.3 — Refresh-token lifecycle** | COMPLETED; owner-accepted | `91f4d951e60971899745e17386871eeb1c86d31a`, `5aba6f2` (additional execution evidence), `c39b19e701876a25562d5d11814eb5a6540a42da`, `a2bf0e36d079e51d7212762e0ecb0a20ed871bc7` | Six live tests for rotation, reuse, concurrency, isolation, rollback, and SQL contract; no production change | Plan §4/§15: workspace 103/0/28, live 28/0. Expired-row retention remains an accepted follow-up. `5aba6f2` was omitted from the supplied shorthand list but is verified and retained. | 2026-12-03 |
| **M4.4 — Account recovery/verification** | COMPLETED; owner-accepted | `48357f430a4e040f5ee95cb3323cf4dfc1264308`, `9709afa988e7ca7b0c6d86a6714ccfe73855cc63`, `6ef3e9a4c0b06f4f17e7d9298a81b8957004ff2c` | Recovery, verification, enumeration/rate-limit live matrix; pinned invariant; sealed outbox retained | Plan §5/§15: 3 live tests; workspace 103/0/31, live 31/0. OD-15 resolved for Rust sealed outbox; multiple active tokens retained with TTL/rate bounds. | 2026-12-04 |
| **M4.5 — Authorization/RBAC** | COMPLETED; owner-accepted | `ea1b059946b9f3d61dff855470ee883906892bcc`, `6ef3e9a4c0b06f4f17e7d9298a81b8957004ff2c`; closeout `a2b93a6` | Privilege escalation, staff lifecycle, IDOR, role/permission staleness matrices; no production authz change | Plan §6/§15: 3 live tests; workspace 103/0/34, live 34/0. Accepted role/cache staleness bounds retained. | 2026-12-04 |
| **M4.6 — API boundary/security hardening** | COMPLETED under current owner baseline | `5fa4ea6113115499ede58965d0e5a17e79a501d5`, `c812f8a3c13764f18065ba7f7ff8452ac4763695` | Last-active-owner protection; request/trust/internal boundaries; config test | Plan §7 records Rust-only completion, config 6/0 and live 36/0. Exact hermetic total is **UNKNOWN / not explicitly recorded**. Older text lacks an explicit acceptance banner; current owner baseline closes it. | 2026-12-04 |
| **M4.7 — WebSocket security** | COMPLETED under current owner baseline | `4cc6c54fc3fe2a41995f69ddb4bf7f05da2c9db5`, `a1f110a1875e09946efc3d1de23d9e7ad88ffa38`, `a6d773964caab210a204042f3b79ea5efc3513d1` | PostgreSQL-authoritative one-time tickets; bounded connection revalidation; unit/live matrices | Report and plan: 7 added unit tests, WS live 8/0, workspace 111/0/41; combined M4.7/M4.8 live 44/0 after an earlier payments-isolation failure. Historical report said awaiting acceptance; current baseline closes it. | 2026-12-04 |
| **M4.8 — DB integrity/future readiness** | COMPLETED under current owner baseline | `6679b4d731039c0449279354e6a148e33d7da204`, `6ecedbad98c355605246ec2b9c7bfc8fc38f6fbf` | Auth index coverage, integrity invariants, migration/schema shape; no migration added | Report: 3 live tests, workspace 111/0/44, combined M4.7/M4.8 live 44/0. Historical report said awaiting acceptance; current baseline closes it. | 2026-12-04 |
| **M4.9 — Final security verification** | COMPLETED under current owner baseline | `84d8c30fd7638e2f8f8ac1c1308dd62b9fadd68c`, `1e9355b2df6cf940675f48753fe1e469b4e06c54`, `920f9418af5453ace2178dab0d1dd2b742071b71` | Payments per-test database isolation; three outage/revocation regressions; final report | Report §G: hermetic 111/0/47; separate live 47/0; payments 20/20 executions across 10 repeated runs. No production source or migration change. Historical report said awaiting acceptance; current baseline closes M4. | 2026-12-05 |

Additional verified closeout commit `a2b93a660209f15bdd0ff0ba7922620d0bdc1ef5` records M4.1–M4.5 owner acceptance. The M4 retarget commit is `8ca662c8bc1ce93800ad97b212b9d367cf3acf4d`; it superseded earlier M4 plan revisions and legacy M4-T01–M4-T07 IDs.

## M5 completed tasks

| Task ID | Name | Status | Changed areas and verification evidence | Date |
|---|---|---|---|---|
| M5-T08.1 | Commerce contract baseline and deterministic fixture/harness layer | COMPLETED (implementation verified; owner acceptance not separately recorded) | Untracked artifacts at HEAD `920f9418`: 48-row `COMMERCE_ROUTES` inventory with 8 registered known gaps, deterministic `common::m5` fixtures, offline Axum harness (lazy pool, in-memory cache), 17 hermetic tests in `tests/m5_commerce_contracts.rs`, baseline report `RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md`, and a two-line `tests/common/mod.rs` export. No live database, Redis, Razorpay, or migration was used. | 2026-12-07 |
| M5-T01 | Catalog and product APIs | COMPLETED (implementation verified hermetically + live; independent review **ACCEPT** 2026-12-07 with P2/P3 limitations documented; owner acceptance not separately recorded) | Untracked at HEAD `920f9418`: hermetic `tests/m5_catalog_contracts.rs` (6 tests: `M5-CAT-001`–`021` inventory, fixture round trips, pre-DB create-path validation, executable OpenAPI gap) and live `tests/pg18_m5_catalog.rs` (5 tests: active-only public visibility and modifier wire fields, inactive-row exclusion, owner lists with inactive rows, CRUD/soft-deactivation success plus conflict/not-found negatives, 401/403/owner-success RBAC matrix, cache invalidation). Live execution: serial `--test-threads=1` on fresh migrated `pizzora_it_%` databases against a loopback-only disposable PostgreSQL 18.7 cluster (`18/main`, 127.0.0.1:5432; historical M2/M4 environment was 18.6 — same major, version identity recorded), authorized by the owner's 2026-12-07 "proceed to next task" instruction. Results: live suite **5/0** (repeated), existing image/catalog regression **1/0**, fmt exit 0, Clippy exit 0, hermetic workspace **141/0/52 across 37 groups** (52 ignored = 47 prior live + these 5). No production source, route, schema, or M4 change; no commits/pushes; 0 leftover test databases. | 2026-12-07 |

| M5-T02 | Cart create/update/read/replace-clear | **COMPLETED — current contract only** (independent review **ACCEPT** 2026-12-08; UD-11 remains an open owner decision; owner acceptance not separately recorded) | Split implementation by Session 1 (CART-01/02, `tests/pg18_m5_cart_core.rs`) and Session 4 (CART-03/04, `tests/pg18_m5_cart_persistence_concurrency.rs`), with no production/shared-helper/migration change. Independent review reproduced both suites twice (**2/0 each per run**) plus related cart regression **1/0**, hermetic baseline **17/0**, and workspace **155/0/67 across 41 groups**. Orchestrator final verification: focused suites green, workspace **155/0/67**, selected live **46/0** (cart 2+2, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17). Proves principal isolation, replace/clear/merge/limits/response shape, full modifier persistence, and atomic whole-cart replacement with no interleaved state. Regenerated IDs and last-writer-wins are observed only, never a UD-11/stale-write approval. Final-run leftover `pizzora_it_32d543601f57` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact. Evidence: `docs/reviews/M5_T02_INDEPENDENT_REVIEW.md` and `M5_T02_ACCEPTANCE_AND_VERIFICATION.md`. | 2026-12-08 |
| Q-3 | Unavailable cart-item error contract | **COMPLETED** (owner D-03/D-05 approved; independent review **ACCEPT**; orchestrator final verification passed) | Implementation `4eadf47` changes only quote/checkout unavailable-item mapping: both return `422 CART_ITEMS_UNAVAILABLE`; quote includes first-issue message plus `issue_code`/`product_id`, checkout includes the issue message with empty details. T08.1 historical divergence is preserved and marked resolved. Independent review commit `03865ff` found no P0/P1/P2 issues. Final hermetic **155 passed / 0 failed / 93 ignored across 50 groups**; focused live **12/0** (Q-3 3/0, quote core 2/0, quote/checkout consistency 3/0, checkout snapshots 4/0); fmt/Clippy exit 0. Disposable PG 18.7 was restored after a sandbox reset; leftover `pizzora_it_c3459f392d16` dropped by exact name; zero test DBs. Evidence: `docs/reviews/M5_Q3_IMPLEMENTATION_REPORT.md`, `M5_Q3_INDEPENDENT_REVIEW.md`, and `M5_Q3_ACCEPTANCE_AND_VERIFICATION.md`. | 2026-12-11 |
| B-20.2 | Inactive catalog-row filtering reconciliation | **COMPLETED** (owner D-04B/D-05 approved; independent re-review **ACCEPT**; orchestrator merged verification passed) | Implementation `fc4c85d`; initial review **REQUEST CHANGES** `d7cefec`; correction `91d11a`; independent re-review **ACCEPT** `a119fcdc`; merge `fe8ac50`. Validation lookup retains inactive rows while public display remains active-only. Hard replace/quote/checkout return direct 400 `*_UNAVAILABLE`; validate returns soft 200 issues; foreign behavior, soft views, and canonical standard-topping order are preserved. Final hermetic **155 passed / 0 failed / 95 ignored across 51 groups**; selected live **33/0**; fmt/Clippy exit 0. Exact-name test DB cleanup completed; zero `pizzora_it_%` remain. Evidence: `docs/reviews/B20_2_INACTIVE_MODIFIER_RECONCILIATION.md`, `B20_2_INDEPENDENT_REVIEW.md`, `B20_2_REREVIEW.md`, and `M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md`. | 2026-12-11 |

Verification: reported by the implementing agent (17/0/0 focused; 128/0/47 workspace) and **independently rerun on 2026-12-07 by a fresh-session agent with identical results** — focused suite 17 passed/0 failed/0 ignored, `cargo fmt --all -- --check` exit 0, `cargo clippy --workspace --all-targets -- -D warnings` exit 0, `cargo test --workspace` 128 passed/0 failed/47 ignored across 33 groups. The 47 ignored live-PostgreSQL tests were not executed. Source: [M5-T08.1 task document §16](tasks/M5-T08.1.md).

## Evidence limitations

- M1/M2 reports and the baseline are currently untracked working-tree documents; their claims are preserved but are not commit-backed at this HEAD.
- No separate signed M4.1–M4.5 acceptance artifact was found beyond the plan's explicit acceptance record; the current owner baseline additionally closes all M4 phases.
- M4.6's exact hermetic count and M3's header/body ignored-count discrepancy remain unresolved historical documentation issues. They are not guessed or “fixed” arithmetically.
- Historical live results do not authorize or replace a current M5 live PostgreSQL run.
