# Central Task Index

Last synchronized: **2026-12-20** (M6-OD-05 production-matrix amendment/status sync; no implementation)
Next recommended work: **no M6-OPS implementation without task-specific scoped assignments and remaining owner decisions.** [M6-OPS-T01](tasks/M6-OPS-T01.md) is `COMPLETED` for its full authorized scope (global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension; integrated at `8540b5d` with parity 103/103 and independent review **ACCEPT**; [M1-T03 closure evidence](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md) recorded, and M1-T03 itself was **`COMPLETED` by reference** under M6-OD-12 on 2026-12-20). [M6-OPS-T06](tasks/M6-OPS-T06.md) is `COMPLETED` for its authorized scope ([matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) with independent re-review **ACCEPT**). T02 remains `PLANNED` after M6-OD-04 bounded supervisor architecture approval (2026-12-18), pending a separate scoped implementation assignment; T03 remains `PLANNED` after the M6-OD-05 **PARTIAL OWNER DECISION (2026-12-18, amended 2026-12-20)**: METRICS-A, BOOT-A, SEC-A, and the production configuration matrix (approved as proposed, verbatim values) are approved design policy, with the exact CORS-origin decision, a scoped implementation assignment, and required scope/ownership amendments still gated; T04 remains `PLANNED` after the M6-OD-06 **PARTIAL OWNER DECISION (2026-12-19) with same-date threshold-catalog amendment**: Expanded direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved, while proposed SLO values remain OPEN; scoped implementation assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review remain gates. T05 remains `PLANNED` after **M6-OD-07 was APPROVED (2026-12-20) for the Full isolated rehearsal/D-07.1 resource class**, with no staging resource creation/execution now and mandatory approved T03 config inventory, approved T04 indicators/implementation outputs, completed T06 matrix, migration-strategy input for T07, scoped assignment, exclusive slot, verification, and independent review still gating execution; T07/T08 are `BLOCKED` (M6-OD-08/09).

Status meanings and update rules are defined in [README.md](README.md). Existing implementation does not prove task completion. All current M5 tasks, including the T08 parent, now have consolidated executed evidence, but broader M5 owner acceptance remains separate.

## Status counts

| Status | Count |
|---|---:|
| `UNKNOWN` | 0 |
| `PLANNED` | 4 |
| `READY` | 0 |
| `IN_PROGRESS` | 0 |
| `BLOCKED` | 4 |
| `COMPLETED` | 56 |
| `DEFERRED` | 0 |
| `CANCELLED` | 8 |
| **Active** | **64** |
| **Total registered task records** | **72** |

The eight cancelled records are seven explicitly superseded legacy M4 IDs plus M1-T06, whose Better Auth direction was removed by accepted D-1/D-10. They remain visible for traceability. Numbered M5 verification scenarios and M5.0–M5.7 implementation checkpoints are indexed separately below and are not double-counted as project tasks. Counts were recomputed from the actual task rows on 2026-12-20 after the M6-OD-12 close-by-reference M1-T03 closure sync: `PLANNED` = `M6-OPS-T02/T03/T04/T05`; `READY` = none; `BLOCKED` = `M1-T07`, `M1-T08`, `M6-OPS-T07`, `M6-OPS-T08`; `COMPLETED` = 56 including `M6-OPS-T06` (authorized evidence-matrix scope, independent re-review ACCEPT), `M6-OPS-T01` (full authorized scope: global API contract/OpenAPI completion under M6-OD-13/14, integrated at `8540b5d`, independent review ACCEPT), and `M1-T03` (closed by reference under M6-OD-12 to the accepted, integrated T01 evidence). No further M6-OPS implementation is authorized without its own owner decision and scoped assignment.

## Milestone progress

| Milestone | Completed | Ready | Planned | Blocked | Cancelled | Other | Summary |
|---|---:|---:|---:|---:|---:|---:|---|
| [M1](milestones/M1.md) | 8 / 11 | 0 | 0 | 2 | 1 | 0 | Accepted with legacy owner/shared-environment gates still visible; M1-T03 was completed by reference under M6-OD-12 on 2026-12-20 |
| [M2](milestones/M2.md) | 11 / 11 | 0 | 0 | 0 | 0 | 0 | Completed with UD-06 shared-environment boundary preserved separately |
| [M3](milestones/M3.md) | 9 / 9 | 0 | 0 | 0 | 0 | 0 | Core implementation and historical verification complete |
| [M4](milestones/M4.md) | 9 / 9 current | 0 | 0 | 0 | 7 legacy | 0 | Accepted and closed under the current owner baseline |
| [M5](milestones/M5.md) | 17 / 17 | 0 | 0 | 0 | 0 | 0 | **ACCEPTED AT CURRENT SCOPE 2026-12-14**; UD-10 (`127ca1b`), UD-11 (`47633642`), bounded CPN-05/SLOT-04 (`57431b4`), and the final T08 parent consolidation (`891748b`) are complete; broader owner acceptance remains separate |
| [M6-OPS](milestones/M6-OPS.md) | 2 / 8 | 0 | 4 | 2 | 0 | 0 | **APPROVED WITH AMENDMENTS 2026-12-16** as the active development milestone; **T06 COMPLETED for its authorized scope** (evidence matrix, independent re-review ACCEPT) and **T01 COMPLETED for its full authorized scope** (global API contract/OpenAPI completion under M6-OD-13/14, integrated at `8540b5d`, independent review ACCEPT); no task `READY`; T02 `PLANNED` with M6-OD-04 bounded supervisor architecture approved 2026-12-18 but implementation awaiting a separate scoped assignment; T03 `PLANNED` after the M6-OD-05 partial owner decision amended 2026-12-20 (production matrix approved as proposed, verbatim values; METRICS-A/BOOT-A/SEC-A + MATRIX approved) with exact CORS origins and implementation scope/ownership gates still open; T04 `PLANNED` after M6-OD-06 partial owner decision with same-date threshold-catalog amendment: Expanded direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed approved; proposed SLO values remain OPEN; scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review still open; T05 `PLANNED` after M6-OD-07 approval for Full isolated rehearsal/D-07.1 with no staging resource creation/execution now and mandatory T03/T04/T06/T07 inputs, scoped assignment, exclusive slot, verification, and independent review still gating execution; T07/T08 `BLOCKED` on M6-OD-08/09; distinct from any production deployment authorization |

## M1 — Architecture and contract closure

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M1-T01 | M1 | Complete route responsibility matrix | COMPLETED | HIGH | M0 baseline; owner M1 acceptance recorded by M2 report | [M1-T01](tasks/M1-T01.md) |
| M1-T02 | M1 | Define Rust API contracts and DTOs | COMPLETED | HIGH | Accepted contracts and architecture precedence | [M1-T02](tasks/M1-T02.md) |
| M1-T03 | M1 | Define error response and HTTP status contracts / OpenAPI expansion | COMPLETED | MEDIUM | Closed by reference on 2026-12-20 under M6-OD-12 to accepted, integrated M6-OPS-T01 evidence at `8540b5d`; historical "full OpenAPI expansion not done" retained as pre-closure history | [M1-T03](tasks/M1-T03.md) |
| M1-T04 | M1 | Define authentication and authorization boundaries | COMPLETED | HIGH | Accepted custom-auth boundary; later M4 D-1–D-11 | [M1-T04](tasks/M1-T04.md) |
| M1-T05 | M1 | Document preserved client integration requirements | COMPLETED | MEDIUM | Historical architecture documentation only; no client execution in this roadmap | [M1-T05](tasks/M1-T05.md) |
| M1-T06 | M1 | Resolve Better Auth architecture | CANCELLED | HIGH | Superseded by accepted M4 D-1/D-10; custom auth retained and Better Auth RS not adopted | [M1-T06](tasks/M1-T06.md) |
| M1-T07 | M1 | Resolve database ownership and migration decisions | BLOCKED | HIGH | Lineage resolved; UD-06 shared-environment history and any shared execution remain gated | [M1-T07](tasks/M1-T07.md) |
| M1-T08 | M1 | Obtain owner decisions for unresolved blockers | BLOCKED | HIGH | Explicit owner decisions, including currently applicable committed-COD treatment, broader M5 exit/owner acceptance, and any Worker Phase 2 scope | [M1-T08](tasks/M1-T08.md) |
| M1-T09 | M1 | Produce RUST_PORT_ARCHITECTURE.md | COMPLETED | HIGH | M1 reconciliation | [M1-T09](tasks/M1-T09.md) |
| M1-T10 | M1 | Reconcile Rust-port conflicts against accepted contracts | COMPLETED | HIGH | C-01–C-13 conflict register | [M1-T10](tasks/M1-T10.md) |
| M1-T11 | M1 | Produce RUST_PORT_M1_REPORT.md | COMPLETED | MEDIUM | M1 evidence and owner review | [M1-T11](tasks/M1-T11.md) |

## M2 — Database and migration foundation

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M2-T01 | M2 | Verify immutable Flyway V1–V3 | COMPLETED | HIGH | Owner-confirmed lineage; disposable PostgreSQL evidence | [M2-T01](tasks/M2-T01.md) |
| M2-T02 | M2 | Re-verify accepted SQLx `0001`–`0011` lineage | COMPLETED | HIGH | M1; authorized disposable PG 18.6 | [M2-T02](tasks/M2-T02.md) |
| M2-T03 | M2 | Reconcile competing lineage proposals | COMPLETED | HIGH | Accepted contract; no renumbering/reordering | [M2-T03](tasks/M2-T03.md) |
| M2-T04 | M2 | Resolve M2 UD-02–UD-06 dependencies | COMPLETED | HIGH | UD-05 confirmed; UD-06 restricted to test-only M2 scope by owner | [M2-T04](tasks/M2-T04.md) |
| M2-T05 | M2 | Define fresh Rust-owned staging database profile | COMPLETED | HIGH | Disposable verification profile only; managed staging remains future work | [M2-T05](tasks/M2-T05.md) |
| M2-T06 | M2 | Verify table, FK, index, and constraint invariants | COMPLETED | HIGH | Accepted schema and disposable PG | [M2-T06](tasks/M2-T06.md) |
| M2-T07 | M2 | Test migration locking and concurrency prevention | COMPLETED | HIGH | Advisory lock `884210001`; disposable PG | [M2-T07](tasks/M2-T07.md) |
| M2-T08 | M2 | Test fresh migration and recovery paths | COMPLETED | HIGH | Fresh/adoption/reapply/failure profiles | [M2-T08](tasks/M2-T08.md) |
| M2-T09 | M2 | Audit migration integrity statically at exact HEAD | COMPLETED | HIGH | Static inventory plus historical live corroboration | [M2-T09](tasks/M2-T09.md) |
| M2-T10 | M2 | Produce RUST_PORT_M2_REPORT.md | COMPLETED | MEDIUM | M2 evidence and subsequent owner acceptance | [M2-T10](tasks/M2-T10.md) |
| M2-T11 | M2 | Prepare owner/DBA prerequisite collection guide | COMPLETED | MEDIUM | Available UD-06 evidence guide; legacy HTML filename is stale | [M2-T11](tasks/M2-T11.md) |

## M3 — Rust core and business rules

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M3-T01 | M3 | Audit canonical modifier behavior of selected lineage | COMPLETED | HIGH | M1 architecture; accepted behavior of record | [M3-T01](tasks/M3-T01.md) |
| M3-T02 | M3 | Implement or verify pricing calculations | COMPLETED | HIGH | `pizzora-core`; integer-paise rules | [M3-T02](tasks/M3-T02.md) |
| M3-T03 | M3 | Implement cart validation and configuration identity | COMPLETED | HIGH | Accepted normalization/merge/validation behavior | [M3-T03](tasks/M3-T03.md) |
| M3-T04 | M3 | Verify cheese, sauce, and topping rules | COMPLETED | HIGH | M3-T01/T02/T03 | [M3-T04](tasks/M3-T04.md) |
| M3-T05 | M3 | Verify half-and-half calculations | COMPLETED | HIGH | M3-T01–T04; post-acceptance loader fix | [M3-T05](tasks/M3-T05.md) |
| M3-T06 | M3 | Verify coupon and discount calculations | COMPLETED | HIGH | Core pricing/cart fixtures | [M3-T06](tasks/M3-T06.md) |
| M3-T07 | M3 | Verify delivery and checkout calculations | COMPLETED | HIGH | Pure core scope; DB-coupled behavior remains M5 | [M3-T07](tasks/M3-T07.md) |
| M3-T08 | M3 | Verify order state transitions | COMPLETED | HIGH | Existing order/payment/KDS state machines | [M3-T08](tasks/M3-T08.md) |
| M3-T09 | M3 | Run golden parity tests | COMPLETED | HIGH | Canonical corpus and production Rust engine; historical cross-runtime report retained as evidence only | [M3-T09](tasks/M3-T09.md) |

## M4 — Accepted authentication and security program

Current owner baseline: **M4.1–M4.9 accepted and closed**. Older reports' “awaiting owner acceptance” wording is preserved as historical text, not the current roadmap state.

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M4.1 | M4 | JWT/session security | COMPLETED | HIGH | M4 retarget; `eae3c69` | [M4.1](tasks/M4.1.md) |
| M4.2 | M4 | Password security | COMPLETED | HIGH | M4.1; `0154f2c`, `448eb26` | [M4.2](tasks/M4.2.md) |
| M4.3 | M4 | Refresh-token lifecycle | COMPLETED | HIGH | M4.1/M4.2; `91f4d95`, `5aba6f2`, `c39b19e`, `a2bf0e3` | [M4.3](tasks/M4.3.md) |
| M4.4 | M4 | Account recovery and verification | COMPLETED | HIGH | M4.1–M4.3; `48357f4`, `9709afa`, `6ef3e9a` | [M4.4](tasks/M4.4.md) |
| M4.5 | M4 | Authorization and RBAC | COMPLETED | HIGH | M4.1/M4.4; `ea1b059`, `6ef3e9a` | [M4.5](tasks/M4.5.md) |
| M4.6 | M4 | API boundary and security hardening | COMPLETED | HIGH | M4.5; `5fa4ea6`, `c812f8a`; historical hermetic total `UNKNOWN` | [M4.6](tasks/M4.6.md) |
| M4.7 | M4 | WebSocket security | COMPLETED | HIGH | M4.1/M4.5/M4.6; `4cc6c54`, `a1f110a`, `a6d7739` | [M4.7](tasks/M4.7.md) |
| M4.8 | M4 | Database integrity and future readiness | COMPLETED | HIGH | M4.3/M4.7; `6679b4d`, `6ecedba` | [M4.8](tasks/M4.8.md) |
| M4.9 | M4 | Final security verification | COMPLETED | HIGH | M4.1–M4.8; `84d8c30`, `1e9355b`, `920f941` | [M4.9](tasks/M4.9.md) |

### Superseded legacy M4 IDs

Accepted commit `8ca662c` and M4 plan §0 supersede the earlier Better Auth/RustAuth plan family. These IDs are cancelled as legacy plan records; their applicable work was performed under M4.1–M4.9 and must not be duplicated.

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M4-T01 | M4 | Integrate Better Auth as identity authority | CANCELLED | HIGH | Superseded by D-1/D-10 | [M4-T01](tasks/M4-T01.md) |
| M4-T02 | M4 | Remove competing custom identity control-plane behavior | CANCELLED | HIGH | Superseded by retention of custom auth | [M4-T02](tasks/M4-T02.md) |
| M4-T03 | M4 | Implement session and token verification | CANCELLED | MEDIUM | Legacy ID superseded; substance covered by M4.1 | [M4-T03](tasks/M4-T03.md) |
| M4-T04 | M4 | Implement customer, staff, kitchen, and owner permissions | CANCELLED | MEDIUM | Legacy ID superseded; substance covered by M4.5 | [M4-T04](tasks/M4-T04.md) |
| M4-T05 | M4 | Verify login, registration, and email verification | CANCELLED | MEDIUM | Legacy ID superseded; substance covered by M4.4 | [M4-T05](tasks/M4-T05.md) |
| M4-T06 | M4 | Verify refresh, logout, and password recovery | CANCELLED | MEDIUM | Legacy ID superseded; substance covered by M4.3/M4.4 | [M4-T06](tasks/M4-T06.md) |
| M4-T07 | M4 | Audit rate limiting, token storage, and sensitive logging | CANCELLED | MEDIUM | Legacy ID superseded; substance covered by M4.1–M4.9 | [M4-T07](tasks/M4-T07.md) |

## M5 — Catalog, cart, and commerce APIs

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M5-T01 | M5 | Catalog/product APIs | COMPLETED | HIGH | M5-T08.1 (satisfied); live execution completed 2026-12-07 under owner instruction on a disposable PG 18.7 environment | [M5-T01](tasks/M5-T01.md) |
| M5-T02 | M5 | Cart create/update/read/replace-clear | COMPLETED | HIGH | Current contract independently ACCEPT 2026-12-08; UD-11 versioning resolved and integrated at `47633642` | [M5-T02](tasks/M5-T02.md) |
| M5-T03 | M5 | Cart validation and persistence | COMPLETED | HIGH | VAL-01–05 complete; B-20.2/B-20.1 reconciliations independently accepted; merged hermetic 155/0/99, selected live 37/0 | [M5-T03](tasks/M5-T03.md) |
| M5-T04 | M5 | Pricing quote APIs | COMPLETED | HIGH | QUOTE-01–04 complete: QUOTE-04 resolved under UD-10 Option D with independent ACCEPT and live 10/0 at merged `127ca1b` | [M5-T04](tasks/M5-T04.md) |
| M5-T05 | M5 | Coupons and discounts | COMPLETED | HIGH | CPN-01–04 independently ACCEPT 2026-12-08; CPN-05 expiry-release assertions independently accepted and integrated at `57431b4` on 2026-12-15 | [M5-T05](tasks/M5-T05.md) |
| M5-T06 | M5 | Delivery zones and slots | COMPLETED | HIGH | Reviewed ZONE/SLOT scope independently ACCEPT 2026-12-08; SLOT-04 expiry-release assertions independently accepted and integrated at `57431b4` on 2026-12-15 | [M5-T06](tasks/M5-T06.md) |
| M5-T07 | M5 | Checkout and order creation | COMPLETED | HIGH | CHK-01..06, Q-3/B-20/D-01, and UD-10 quote verification all accepted; worker expiry closed at Phase 1 (D-02) | [M5-T07](tasks/M5-T07.md) |
| M5-T08 | M5 | API contract and integration tests | COMPLETED | HIGH | 2026-12-16 final parent consolidation at `891748b`: fmt/Clippy/check PASS, hermetic 160/0/135, final serial live matrix 118/0; broader owner acceptance remains separate | [M5-T08](tasks/M5-T08.md) |
| **M5-T08.1** | M5 | **Commerce contract baseline and deterministic fixture/harness layer** | **COMPLETED** | **HIGH** | **None for hermetic baseline; independently verified 2026-12-07 at HEAD `920f9418`** | **[M5-T08.1](tasks/M5-T08.1.md)** |
| M5-T08.2 | M5 | Exact-SHA live commerce matrix and evidence | COMPLETED | HIGH | Exact-SHA matrix 97/0 with independent ACCEPT at 4e29d7f; its recorded limitations were later addressed by UD-10/UD-11 and bounded expiry-release work, and the parent was consolidated at `891748b` | [M5-T08.2](tasks/M5-T08.2.md) |
| B-20.1 | M5 | Reconcile exact-config half-and-half validation | COMPLETED | HIGH | D-04A implemented; review ACCEPT WITH LIMITATIONS `4595c1a`; merged hermetic 155/0/99, selected live 37/0 | [B-20.1](tasks/B-20.1.md) |
| B-20.2 | M5 | Reconcile inactive catalog-row filtering | COMPLETED | HIGH | D-04B implemented; re-review ACCEPT `a119fcdc`; merged hermetic 155/0/95, selected live 33/0 | [B-20.2](tasks/B-20.2.md) |
| Q-1 | M5 | Enforce delivery minimum in pricing quote | COMPLETED | HIGH | D-05 implemented; independent ACCEPT `3d2dcaa`; merged hermetic 155/0/108, selected live 46/0 | [Q-1](tasks/Q-1.md) |
| Q-2 | M5 | Return canonical empty-cart quote behavior | COMPLETED | HIGH | D-05 implemented; independent ACCEPT `d1d1917`; merged hermetic 155/0/109, selected live 47/0 | [Q-2](tasks/Q-2.md) |
| Q-3 | M5 | Reconcile unavailable cart-item error contract | COMPLETED | HIGH | D-03 implemented `4eadf47`; independent ACCEPT `03865ff`; orchestrator live 12/0 and hermetic 155/0/93 | [Q-3](tasks/Q-3.md) |
| UD-10 | M5 | Decide and conditionally implement quote identity/stale handling | COMPLETED | HIGH | Option D implemented `1c0266f`, independent ACCEPT, integrated at `127ca1b`; live UD-10 suite 10/0; QUOTE-04 resolved | [UD-10](tasks/UD-10.md) |
| UD-11 | M5 | Decide and conditionally implement cart versioning/mutation behavior | COMPLETED | HIGH | Option B implemented `dcdcba2`/`4d092de`, independent ACCEPT, integrated at `47633642`; live UD-11 suite 11/0 | [UD-11](tasks/UD-11.md) |

### M5 dependency notes

- T08.1 is deliberately independent of T01–T07. The parent T08 dependency line in the detailed plan applies to final completion, not to the hermetic baseline. **T08.1 is now completed and independently verified (2026-12-07); its 48-row `COMMERCE_ROUTES` inventory and `common::m5` fixtures/harness are the reusable foundation for T01–T07 authoring.**
- T01 is **completed** (2026-12-07, hermetic + live): `tests/m5_catalog_contracts.rs` pins the `M5-CAT-001`–`021` inventory, pre-DB create-path validation, and the executable OpenAPI item-route gap; `tests/pg18_m5_catalog.rs` proves visibility, inactive-row exclusion, owner lists, CRUD/soft-deactivation, RBAC 401/403/success, cache invalidation, and modifier wire fields against live disposable PostgreSQL. See [M5-T01](tasks/M5-T01.md) §15.
- T06's hermetic slice is done (2026-12-07): `tests/m5_delivery_contracts.rs` pins the `M5-ZONE-001`–`005`/`M5-SLOT-001`–`005` inventory, completes zone/slot create-path validation coverage (`INVALID_AREA_NAME`, `INVALID_MIN_ORDER`, `INVALID_TIME`, `INVALID_CUTOFF_MINUTES`), and extends the executable OpenAPI item-route gap to the delivery surface. **Live evidence is also complete** for ZONE-01, SLOT-01, SLOT-02, SLOT-03, and the SLOT-04 in-use delete guard (`tests/pg18_m5_delivery.rs`, 5/5 passed serially on the disposable PG 18.7 environment). The separately authorized 2026-12-15 expiry-release assertions completed SLOT-04 at `57431b4`; independent review is **ACCEPT** for the reviewed live scope and final combined verification passed on 2026-12-08. Evidence: [reviews/M5_T06_INDEPENDENT_REVIEW.md](../reviews/M5_T06_INDEPENDENT_REVIEW.md), [reviews/M5_T06_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T06_ACCEPTANCE_AND_VERIFICATION.md), and [reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md).
- T05's hermetic slice is done (2026-12-07): `tests/m5_coupons_contracts.rs` pins the `M5-CPN-001`–`005` inventory, completes the coupon create-path pre-DB validation coverage, and extends the executable OpenAPI item-route gap to the coupon surface. **Live evidence is also complete** for CPN-01, CPN-02, CPN-03, and CPN-04 (`tests/pg18_m5_coupons.rs`, 4/4 passed serially on the disposable PG 18.7 environment on 2026-12-08, including three final-global-use races with DB invariants). The separately authorized 2026-12-15 expiry-release assertions completed CPN-05 at `57431b4`; independent review is **ACCEPT** for CPN-01–04 and final combined verification passed on 2026-12-08. Evidence: [reviews/M5_T05_INDEPENDENT_REVIEW.md](../reviews/M5_T05_INDEPENDENT_REVIEW.md), [reviews/M5_T05_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T05_ACCEPTANCE_AND_VERIFICATION.md), and [reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains after 2026-12-07.** The pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete; all other outstanding M5 verification requires the authorized disposable PostgreSQL environment.
- T05/T06 fixture and CRUD work preceded T07; the T07 lifecycle paths were accepted, and the owner's separate 2026-12-15 bounded expiry-release scope completed CPN-05/SLOT-04 at `57431b4`. That separate scope does not authorize Worker Phase 2.
- “Delete cart” means **replace/clear through `PUT /api/v1/cart` with an empty item list**. No `DELETE /api/v1/cart` route is authorized.
- B-20 plan review is not the same as an unresolved owner policy decision. UD-10 and UD-11 are explicit owner decisions. D-05 approved the M5 plan on 2026-12-11; D-04A/D-04B authorize the two B-20 reconciliations with no migration.
- **Q-3 completed 2026-12-11:** quote and checkout emit plural `422 CART_ITEMS_UNAVAILABLE`; quote includes first-issue message plus `issue_code`/`product_id`, checkout includes the issue message with empty details. Implementation `4eadf47`; independent review **ACCEPT** `03865ff`; final hermetic **155/0/93 across 50 groups**, focused live **12/0**. Evidence: [implementation](../reviews/M5_Q3_IMPLEMENTATION_REPORT.md), [review](../reviews/M5_Q3_INDEPENDENT_REVIEW.md), [acceptance](../reviews/M5_Q3_ACCEPTANCE_AND_VERIFICATION.md).
- **B-20.2 completed 2026-12-11:** inactive-existing modifiers now produce direct 400 `*_UNAVAILABLE` on hard paths and soft 200 issues on validate; public display stays active-only and foreign behavior is preserved. Original review `REQUEST CHANGES` was corrected; independent re-review **ACCEPT** `a119fcdc`. Final merged hermetic **155/0/95 across 51 groups**, selected live **33/0**. Evidence: [acceptance](../reviews/M5_B20_2_ACCEPTANCE_AND_VERIFICATION.md).
- **B-20.1 completed 2026-12-12:** the Rust-only active-config exact-array rejection is removed; custom config-owned selections are accepted across all four entry points while ownership/activity/per-half checks remain. Independent review **ACCEPT WITH LIMITATIONS** `4595c1a` with three retained P3 records. Merged hermetic **155/0/99 across 52 groups**, selected live **37/0**. Evidence: [acceptance](../reviews/M5_B20_1_ACCEPTANCE_AND_VERIFICATION.md).
- **M5-T03 completed 2026-12-12:** VAL-01–05 are complete after the B-20 reconciliations; the parent is `COMPLETED` with merged-state evidence and owner acceptance not separately recorded.
- **D-01/T07-ZERO-TOTAL resolved 2026-12-12:** approved Option A contract documented and proven by six focused live tests covering ZT-A-01…12; no production change. Independent review **ACCEPT** `6cae44d`. Merged hermetic **155/0/105 across 53 groups**, selected live **43/0**. Evidence: [acceptance](../reviews/M5_D01_ZERO_TOTAL_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-1 completed 2026-12-12:** quote delivery minimum now enforces pre-discount subtotal against zone `min_order_paise`, with the checkout's exact `422 DELIVERY_MIN_ORDER_NOT_MET` message/detail and pickup/unserviceable behavior preserved. Implementation `d83f2e6`; independent review **ACCEPT** `3d2dcaa`; integration merge `14e79f0`. Final hermetic **155/0/108 across 54 groups**, selected live **46/0**. Evidence: [acceptance](../reviews/M5_Q1_ACCEPTANCE_AND_VERIFICATION.md).
- **Q-2 completed 2026-12-13:** quote-only empty-list rejection returns direct `400 EMPTY_CART` with the accepted Kotlin message at the quote boundary, before feature checks/DB/address/zone work; cart validation retains its separate canonical empty response. Implementation `fb8e6b2`; independent review **ACCEPT** `d1d1917`; integration merge `9be12ad`. Final hermetic **155/0/109 across 55 groups**, selected live **47/0**. Evidence: [acceptance](../reviews/M5_Q2_ACCEPTANCE_AND_VERIFICATION.md).
- **T08.2 completed 2026-12-14:** final exact-SHA commerce matrix at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` with independent **ACCEPT**. Static/hermetic workspace **155 passed / 0 failed / 114 ignored across 56 groups**; live matrix **97 passed / 0 failed**. All 48 COMMERCE_ROUTES have executed evidence or explicit blocked limitations. Database cleanup by exact name leaves zero `pizzora_it_%` databases. Evidence: [M5_T08_2_FINAL_MATRIX_REPORT.md](../reviews/M5_T08_2_FINAL_MATRIX_REPORT.md), [M5_T08_2_FINAL_INDEPENDENT_REVIEW.md](../reviews/M5_T08_2_FINAL_INDEPENDENT_REVIEW.md), and [M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T08_2_ACCEPTANCE_AND_VERIFICATION.md).
- **M5-T08 parent completed 2026-12-16:** under separate owner authorization, the final parent consolidation at `891748b` reconciled T01–T07, T08.1/T08.2, UD-10/UD-11, and bounded CPN-05/SLOT-04 evidence. The test-only VAL-03 correction (21/2) was independently **ACCEPT** and pins UD-11's PUT-only additive mutation object. Exact-HEAD gates: fmt PASS, workspace Clippy PASS, `cargo check --workspace --all-features --locked` PASS, hermetic workspace **160/0/135**. Final serial live matrix: **118/0** with catalog 5, cart core 2, cart persistence/concurrency 2, cart validation 3, coupons 4, delivery 5, quote core 2, quote/checkout consistency 3, checkout idempotency residue 3, checkout inventory race 3, checkout lifecycle 2, checkout snapshots 4, Phase 8 6, Q-1 3, Q-2 1, Q-3 3, B-20.1 4, B-20.2 2, zero-total 6, inventory/recipe 5, HTTP contracts 17, VAL-03 legacy 1, VAL-03 Phase 8 1, VAL-04 4, UD-10 10, UD-11 11, workers 4, capture/webhook 1, and retry 1. The 135 hermetic ignored tests are not passing. Live HTTPS remote matched `891748b`. Broader M5 owner acceptance remains separate. Evidence: [M5_T08_FINAL_PARENT_CONSOLIDATION.md](../reviews/M5_T08_FINAL_PARENT_CONSOLIDATION.md) and [M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md](../reviews/M5_T08_VAL03_CORRECTION_INDEPENDENT_REVIEW.md).

## M5 verification-scenario registry

These stable IDs are verification children, not additional project-task records. Each is implemented and evidenced through its linked parent task. `M5-CAT-xx` and `M5-CON-xx` are prefixes in the plan; no numeric IDs are invented here. M5-T08.1 must enumerate the actual catalog and cross-cutting rows traceably.

| Scenario ID | Parent | Purpose | Status |
|---|---|---|---|
| M5-CART-01 | [M5-T02](tasks/M5-T02.md) | Ownership/isolation and principal-derived user ID | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-CART-02 | [M5-T02](tasks/M5-T02.md) | Replace/clear/merge/limits/response shape | COMPLETED — independently ACCEPT 2026-12-08; UD-11 version behavior later implemented at `47633642` |
| M5-CART-03 | [M5-T02](tasks/M5-T02.md) | Persistence and modifier fields | COMPLETED — independently ACCEPT 2026-12-08; regenerated IDs observed only |
| M5-CART-04 | [M5-T02](tasks/M5-T02.md) | Concurrent whole-cart replacement; UD-11 conditional assertions | COMPLETED — current contract independently ACCEPT; UD-11 version preconditions implemented and verified (live UD-11 suite 11/0 at `47633642`) |
| M5-VAL-01 | [M5-T03](tasks/M5-T03.md) | Validation is read-only and returns `cart_id=null` | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-VAL-02 | [M5-T03](tasks/M5-T03.md) | Unavailable/inactive issue matrix | COMPLETED — B-20.2 and B-20.1 independently accepted 2026-12-11/12 |
| M5-VAL-03 | [M5-T03](tasks/M5-T03.md) | Modifier persistence and legacy payload behavior | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-VAL-04 | [M5-T03](tasks/M5-T03.md) | Feature-disabled behavior | COMPLETED — independently ACCEPT with dedicated-process isolation |
| M5-VAL-05 | [M5-T03](tasks/M5-T03.md) | B-20.1/B-20.2 parity across four entry points | COMPLETED — B-20.2/B-20.1 independently accepted; merged selected live 37/0 |
| M5-QUOTE-01 | [M5-T04](tasks/M5-T04.md) | Canonical totals and item views | COMPLETED — independently ACCEPT 2026-12-09 |
| M5-QUOTE-02 | [M5-T04](tasks/M5-T04.md) | Q-1/Q-2/Q-3 and other error parity | COMPLETED — Q-1/Q-2/Q-3 implemented and independently ACCEPT 2026-12-11/12/13 |
| M5-QUOTE-03 | [M5-T04](tasks/M5-T04.md) | Quote versus checkout total consistency | COMPLETED — independently ACCEPT 2026-12-09 |
| M5-QUOTE-04 | [M5-T04](tasks/M5-T04.md), [UD-10](tasks/UD-10.md) | Conditional quote identity/TTL/binding/stale behavior | COMPLETED — UD-10 Option D independently ACCEPT and integrated at `127ca1b`; live UD-10 suite 10/0 |
| M5-CPN-01 | [M5-T05](tasks/M5-T05.md) | Available list and remaining/eligibility display | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-CPN-02 | [M5-T05](tasks/M5-T05.md) | Eligibility negative matrix | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-CPN-03 | [M5-T05](tasks/M5-T05.md) | Owner CRUD and soft-deactivation | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-CPN-04 | [M5-T05](tasks/M5-T05.md) | Concurrent final coupon use | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-CPN-05 | [M5-T05](tasks/M5-T05.md), [M5-T07](tasks/M5-T07.md) | Reservation commit/release lifecycle | COMPLETED — prior accepted lifecycle plus bounded 2026-12-15 expiry-release assertions at `57431b4`; Worker Phase 2 remains unauthorized |
| M5-ZONE-01 | [M5-T06](tasks/M5-T06.md) | Pincode, serviceability, CRUD, and minimum boundaries | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-SLOT-01 | [M5-T06](tasks/M5-T06.md) | Public listing, owner CRUD, and capacity | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-SLOT-02 | [M5-T06](tasks/M5-T06.md) | Scheduled-slot validation at checkout | COMPLETED — independently ACCEPT 2026-12-08 |
| M5-SLOT-03 | [M5-T06](tasks/M5-T06.md), [M5-T07](tasks/M5-T07.md) | Concurrent final seat | COMPLETED — independently ACCEPT 2026-12-08/09 |
| M5-SLOT-04 | [M5-T06](tasks/M5-T06.md), [M5-T07](tasks/M5-T07.md) | Reservation lifecycle and in-use deletion guard | COMPLETED — in-use guard accepted 2026-12-07; bounded 2026-12-15 expiry-release assertions at `57431b4`; Worker Phase 2 remains unauthorized |
| M5-CHK-01 | [M5-T07](tasks/M5-T07.md) | Idempotency and concurrent replay | COMPLETED — independently ACCEPT 2026-12-09 |
| M5-CHK-02 | [M5-T07](tasks/M5-T07.md) | Validation and store/address/zone state | COMPLETED — independently ACCEPT 2026-12-09; Q-3 plural contract implemented and ACCEPT 2026-12-11 |
| M5-CHK-03 | [M5-T07](tasks/M5-T07.md) | Inventory and rollback/concurrency | COMPLETED — independently ACCEPT 2026-12-10 |
| M5-CHK-04 | [M5-T07](tasks/M5-T07.md) | Coupon/slot rollback | COMPLETED — independently ACCEPT 2026-12-09 |
| M5-CHK-05 | [M5-T07](tasks/M5-T07.md) | Snapshots, statuses, and clear-cart behavior | COMPLETED — independently ACCEPT 2026-12-09; payment lifecycle remains CHK-06 |
| M5-CHK-06 | [M5-T07](tasks/M5-T07.md) | Payment/cancel/expiry lifecycle | COMPLETED — current-contract payment failure/cancellation/worker expiry independently ACCEPT; D-02 closes at Phase 1 scope, and the separate 2026-12-15 bounded CPN-05/SLOT-04 assertions at `57431b4` do not authorize Phase 2 |

## M6-OPS — Rust Production Readiness and Controlled Cutover Preparation

Owner-approved with amendments on 2026-12-16 (M6-OD-02/M6-OD-03) as the active development milestone; **distinct from the legacy HTML "M6" record and from any production deployment authorization**. The authoritative task specifications are the individual documents; [NEXT_MILESTONE_TASK_BREAKDOWN.md](NEXT_MILESTONE_TASK_BREAKDOWN.md) remains the preserved proposal source. **T01 implementation is complete and integrated at `8540b5d`; T02 implementation has not started.**

| Task ID | Milestone | Task name | Status | Priority | Dependencies | Task document |
|---|---|---|---|---|---|---|
| M6-OPS-T01 | M6-OPS | Global API contract/OpenAPI completion (closes the M1-T03 scope) | COMPLETED | HIGH | Completed 2026-12-17 for full authorized scope under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension; integrated at `8540b5d`: 82 paths / 103 method operations / parity 103/103 with the four missing operations added; W-C HYBRID via `x-pizzora-websocket` plus [WebSocket contract](../M6_OPS_T01_WEBSOCKET_CONTRACT.md); parity tests M6OPS-T01-P01..P08 8/0; hermetic 168/0/135 (ignored tests not passing, not executed); independent review ACCEPT after the ignored-count correction (121 → 135); [M1-T03 closure evidence](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md) — M1-T03 was closed by reference under M6-OD-12 on 2026-12-20 | [M6-OPS-T01](tasks/M6-OPS-T01.md) |
| M6-OPS-T02 | M6-OPS | Worker runtime reliability/supervisor contract | PLANNED | HIGH | M6-OD-04 bounded supervisor architecture approved 2026-12-18; no implementation without a separate scoped assignment; no fencing/migration | [M6-OPS-T02](tasks/M6-OPS-T02.md) |
| M6-OPS-T03 | M6-OPS | Security and configuration hardening closure | PLANNED | HIGH | M6-OD-05 **PARTIAL OWNER DECISION 2026-12-18, amended 2026-12-20**: production matrix approved as proposed (package values verbatim) with METRICS-A private/loopback binding for both API and worker listeners, BOOT-A, and SEC-A as approved design policy; CORS-A remains direction only with origins deferred; exact origins plus a scoped assignment and required scope/ownership amendments (including auth `bootstrap.rs`) remain gates; no implementation | [M6-OPS-T03](tasks/M6-OPS-T03.md) |
| M6-OPS-T04 | M6-OPS | Observability and health readiness | PLANNED | MEDIUM | M6-OD-06 **PARTIAL OWNER DECISION 2026-12-19 with same-date threshold-catalog amendment**: Expanded direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed approved; proposed SLO values remain OPEN; scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review remain gates; no implementation | [M6-OPS-T04](tasks/M6-OPS-T04.md) |
| M6-OPS-T05 | M6-OPS | Deployment provenance and isolated staging rehearsal | PLANNED | HIGH | M6-OD-07 **APPROVED 2026-12-20 (Full isolated rehearsal/D-07.1)** for a future exclusive rehearsal slot only, with no staging resource creation/execution now; mandatory T03/T04/T06/T07 inputs, scoped assignment, exclusive slot, verification, and independent review remain gates | [M6-OPS-T05](tasks/M6-OPS-T05.md) |
| M6-OPS-T06 | M6-OPS | Residual payment/order/worker operational evidence matrix | COMPLETED | HIGH | Completed 2026-12-16 for authorized scope only: 32-row matrix (20 PRESENT / 9 GAP / 3 EXCLUDED) citing existing M4/M5 records; initial review REJECT → documentation-only correction → independent re-review ACCEPT; no new tests or runtime work; remaining gaps open; committed-COD and Worker Phase 2 excluded | [M6-OPS-T06](tasks/M6-OPS-T06.md) |
| M6-OPS-T07 | M6-OPS | Migration/runbook/UD-06 readiness evidence | BLOCKED | HIGH | Blocked on M6-OD-08 UD-06 owner/DBA evidence/declaration | [M6-OPS-T07](tasks/M6-OPS-T07.md) |
| M6-OPS-T08 | M6-OPS | Controlled production cutover readiness gate | BLOCKED | HIGH | Blocked on M6-OD-09 cutover authorization boundary; depends on T01–T07 or explicitly accepted limitations | [M6-OPS-T08](tasks/M6-OPS-T08.md) |

Milestone progress: **2/8 completed; 0 ready; 4 planned; 2 blocked; 0 cancelled.** T06 is completed for its authorized scope only (residual evidence matrix + implementation preparation), with the [matrix](../reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md) and [independent re-review](../reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md) as evidence. T01 is `COMPLETED` for its full authorized scope: global API contract/OpenAPI completion under M6-OD-13 W-C HYBRID and M6-OD-14 in-place extension, integrated at `8540b5d` with parity 103/103 and independent review **ACCEPT** ([implementation report](../reviews/M6_OPS_T01_IMPLEMENTATION_REPORT.md), [independent review](../reviews/M6_OPS_T01_IMPLEMENTATION_INDEPENDENT_REVIEW.md)); M1-T03 closure evidence is recorded in [M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md](../reviews/M6_OPS_T01_M1_T03_CLOSURE_EVIDENCE.md), and M1-T03 itself was **`COMPLETED` by reference** under M6-OD-12 on 2026-12-20. M6-OD-05 is a **PARTIAL OWNER DECISION (2026-12-18, amended 2026-12-20)**: METRICS-A private/loopback binding for both API and worker `/metrics` listeners, BOOT-A, and SEC-A are approved design policies, and the production configuration matrix was approved on 2026-12-20 as proposed with the package's values verbatim and unchanged; CORS-A remains direction only with exact origins deferred, so M6-OD-05 remains partial, not full approval. T03 remains `PLANNED` pending the exact CORS-origin decision, a separate scoped implementation assignment, and required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs`; exact metrics deployment/listener topology is later scoped with M6-OD-07. M6-OD-06 is a **PARTIAL OWNER DECISION (2026-12-19) with same-date threshold-catalog amendment**: Expanded observability/D-06.2 direction, Health Option A/current behavior, sensitive-log redaction, worker/event/cycle correlation, and threshold catalog T-01–T-10 exactly as reviewed are approved; proposed SLO values remain OPEN, no SLO is approved, and that unresolved status is an explicit T08 limitation plus a later optional decision. T04 remains `PLANNED` pending a separate scoped implementation assignment, exact exclusive/serialized shared-file ownership with T02, verification, and independent review. M6-OD-07 is **APPROVED (2026-12-20) for the Full isolated rehearsal/D-07.1 resource class**: separate disposable staging PostgreSQL/Redis/secrets, Mailpit, sandbox payment provider only, fresh migration rehearsal, exact-HEAD provenance, full smoke checks, worker-inclusive matched-generation rollback, exact-identity cleanup, and rehearsal evidence. The resource class is authorized for a future exclusive rehearsal slot only; no resource creation or execution is authorized now. T05 remains `PLANNED` behind mandatory T03/T04/T06/T07 inputs, a later scoped assignment naming exact resources/preflight/cleanup/ownership/exclusive slot, verification, and independent review; staging remains distinct from M6-OD-09 production cutover. No M6-OPS task is `READY`; no further M6-OPS implementation is authorized without its remaining task-specific owner gates and scoped assignment. The matrix's GAP rows remain open and its EXCLUDED rows remain owner-gated; all execution figures in it are historical citations; no new tests or runtime work occurred. Scope restrictions: no production deployment/cutover, no production DB, no unauthorized shared environment, no schema migration (including supervisor/lease-fencing changes without separate authorization), no committed-COD behavior change, no Worker Phase 2, no unrelated feature work. A recommendation or approved structure is not a per-task authorization; the orchestrator retains individual gates.

## Blocked/deferred summary

- [M1-T07](tasks/M1-T07.md) remains blocked only for its unresolved shared-environment/UD-06 portion; accepted disposable M2 work is complete.
- [M1-T08](tasks/M1-T08.md) is an umbrella owner-decision record and is not an executable implementation task.
- No M5 task is `READY`. [M5-T08](tasks/M5-T08.md) is `COMPLETED` at `891748b`; broader M5 exit/owner acceptance requires a separate owner decision.
- [M6-OPS-T07](tasks/M6-OPS-T07.md) is `BLOCKED` on M6-OD-08 (UD-06 owner/DBA evidence/declaration) and [M6-OPS-T08](tasks/M6-OPS-T08.md) is `BLOCKED` on M6-OD-09 (cutover authorization boundary); [M6-OPS-T02](tasks/M6-OPS-T02.md) remains `PLANNED` after M6-OD-04 approval pending a separate scoped implementation assignment; [M6-OPS-T03](tasks/M6-OPS-T03.md) remains `PLANNED` after the M6-OD-05 partial decision (production matrix approved 2026-12-20) pending the exact CORS-origin decision and implementation scope/ownership gates; [M6-OPS-T04](tasks/M6-OPS-T04.md) remains `PLANNED` after the M6-OD-06 partial owner decision with threshold catalog T-01–T-10 approved and proposed SLO values OPEN, pending scoped assignment, exclusive/serialized shared-file ownership with T02, verification, and independent review; [M6-OPS-T05](tasks/M6-OPS-T05.md) remains `PLANNED` after the M6-OD-07 approval for Full isolated rehearsal/D-07.1 with no staging resource creation/execution now, pending mandatory T03/T04/T06/T07 inputs, scoped assignment, exclusive slot, verification, and independent review.
- The committed-COD cancellation coupon-treatment business contract remains an open owner decision and is not a completed M5 criterion. Worker Phase 2 remains not authorized.
- Live-PG evidence remains restricted to the authorized disposable environment documented in [BLOCKED.md](BLOCKED.md). No production/shared database access is authorized.
- No task is `READY`, `IN_PROGRESS`, `DEFERRED`, or `UNKNOWN` at this snapshot. [M6-OPS-T01](tasks/M6-OPS-T01.md) is `COMPLETED` for its full authorized scope (implementation integrated at `8540b5d` with independent review ACCEPT) and [M6-OPS-T06](tasks/M6-OPS-T06.md) is `COMPLETED` for its authorized scope. Accepted M4 follow-ups are intentionally not reclassified as new M5 tasks.
- M6-OD-13 (WebSocket contract representation — W-C HYBRID) and M6-OD-14 (OpenAPI implementation strategy — in-place extension) were **approved by the owner on 2026-12-17**; T01 implementation is now **completed and integrated at `8540b5d`**. M6-OD-12 (close-by-reference disposition) was **approved on 2026-12-20**, and M1-T03 is **`COMPLETED` by reference** to that accepted, integrated T01 evidence.

## Update checklist

After any transition, update the individual task document, milestone summary, [PROJECT_STATUS.md](PROJECT_STATUS.md), [NEXT_TASK.md](NEXT_TASK.md), [COMPLETED.md](COMPLETED.md) or [BLOCKED.md](BLOCKED.md) as applicable, and recompute this file's counts from the actual rows. Record the transition reason and evidence; never mark completion from a plan alone.
