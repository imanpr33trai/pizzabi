# UI-First Integration Phase 0 Repository Baseline

Status: **BASELINE VERIFIED — OWNER REVIEW REQUIRED**
Phase: **Phase 0 only. No Phase 1 integration, implementation, migration, deployment, or owner decision is authorized by this document.**
Date: 2026-11-30

This Phase 0 baseline is read-only. It records independently observed repository state and separates those observations from historical audit findings carried forward from existing documents.

| Label | Meaning |
|---|---|
| VERIFIED | Directly observed in this Phase 0 with read-only Git, filesystem, and source inspection. |
| HISTORICAL | Recorded in existing repository documents; identity and consistency checked where possible, but not owner-confirmed and not re-executed against shared systems. |
| OWNER-HELD | Evidence that exists outside this repository and must be supplied or attested by the owner or DBA. |

## A. Independently verified repository state

| Item | VERIFIED value |
|---|---|
| Repository root | `/workspace/pizzabi` |
| Current branch | `ui-ux-changes` |
| Current HEAD | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Upstream | `origin/ui-ux-changes`, in sync with local branch |
| Staged tracked changes | none |
| Unstaged tracked changes | none |
| Untracked files at Phase 0 start | 9 documentation files |
| Ignored entries reported by `git status --ignored --untracked-files=all` | 5111 |
| Report target at Phase 0 start | absent |
| Branch switches, branch creation, merges, cherry-picks, rebases, staging, commits, pushes, PRs | none performed |
| Source, CI, deployment, migration, or database changes | none performed |

### A.1 Refs observed without switching branches

| Ref | Object ID | VERIFIED note |
|---|---|---|
| `refs/heads/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | Current branch. |
| `refs/remotes/origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | Matches local branch. |
| `refs/remotes/origin/nightly` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Logical nightly baseline used for this audit. |
| `refs/heads/integration/nightly-ui-ux-phased` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Local branch at the same SHA as `origin/nightly`. |
| `refs/heads/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` | Checked out in a separate worktree; not modified. |
| `refs/remotes/origin/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` | Matches local `main`. |
| `refs/heads/nightly` | absent | No local branch literally named `nightly` exists. |

Other worktrees exist for `main`, `mattpocock`, and detached commits. They were observed only through `git worktree list --porcelain` and were not touched.

### A.2 Complete working-tree inventory at Phase 0 start

| Git status entry | State |
|---|---|
| `?? docs/BRANCH_INTEGRATION_AUDIT.md` | untracked, not ignored |
| `?? docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` | untracked, not ignored |
| `?? docs/OWNER_ARCHITECTURE_DECISIONS.md` | untracked, not ignored |
| `?? docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` | untracked, not ignored |
| `?? docs/UD05_OWNER_APPROVAL_REVIEW.md` | untracked, not ignored |
| `?? docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md` | untracked, not ignored |
| `?? docs/UD06_MIGRATION_HISTORY_AUDIT.md` | untracked, not ignored |
| `?? docs/UD06_OWNER_EVIDENCE_PACKAGE.md` | untracked, not ignored |
| `?? docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` | untracked, not ignored |

`git diff --name-only` and `git diff --cached --name-only` both returned empty output. All nine expected documents were confirmed not ignored with `git check-ignore -v`.

### A.3 Baseline document identities

| Path | Lines | SHA-256 |
|---|---:|---|
| `docs/BRANCH_INTEGRATION_AUDIT.md` | 624 | `b546a246166893b14066b849f8f7566fb7b3188d19276d36657fad35c652e715` |
| `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` | 626 | `bfaf9c1c45505e2ff4fc9285c7cac68a2c035ef61505330e139ae24622139c12` |
| `docs/OWNER_ARCHITECTURE_DECISIONS.md` | 439 | `1c86a07bd1345679371ec822a3553cb8d95f0c6d8adeb8cbcced3974a8694551` |
| `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` | 466 | `89cec7e1484ebb273efe7f9b08aaf966b44934b0bb4a53c0c7c6421ed359422f` |
| `docs/UD05_OWNER_APPROVAL_REVIEW.md` | 551 | `f11cb50f5eb657e4e2ecd0dcb7073218f46237138d1bc6a90237301b38f5f8cd` |
| `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md` | 374 | `d4acc7810ae3dafe812d75cd1a7db45994c2cb9d5c9e23a1912b0d02d50650f5` |
| `docs/UD06_MIGRATION_HISTORY_AUDIT.md` | 669 | `f10bd4483642fe4fb0ff37745ccfcd2715f34a9c41c3415e9e0ef567ae730eec` |
| `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` | 492 | `7fb5cff676d10f98414b38b7943adc4cab0a99cecbde897d1688876f469bbe84` |
| `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` | 455 | `c4a5b1f850e12e55b091f73e623102dbd46697bc813df32c63b9841db29858f5` |

These are working-tree hashes, not commit-backed identities: the documents are untracked.

## B. Independently verified branch relationships and historical baseline

### B.1 Divergence metrics

| Measurement | VERIFIED result |
|---|---|
| Merge base | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |
| `git rev-list --left-right --count origin/nightly...ui-ux-changes` | `19 43`: 19 nightly-only commits, 43 UI-only commits |
| Files changed from merge base to nightly | 64 files, 10954 insertions, 518 deletions |
| Files changed from merge base to UI | 915 files, 64431 insertions, 8673 deletions |
| Direct tree delta `origin/nightly..ui-ux-changes` | 949 files, 64639 insertions, 19317 deletions |
| Files changed on both sides from merge base | 30 |
| Nightly-only changed files | 34 |
| UI-only changed files | 885 |
| `origin/main..origin/nightly` | merge base `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191`, counts `0 1` |
| `origin/main..ui-ux-changes` | merge base `f0da67a8f3d986b96867e789afbe5f9b8117c70b`, counts `18 43` |

The logical nightly tip used throughout is `origin/nightly` because no local `refs/heads/nightly` exists.

### B.2 Historical claim reconciliation

| Historical claim | Document evidence | VERIFIED outcome | Verdict |
|---|---|---|---|
| Nightly baseline `29c79167...` | `docs/BRANCH_INTEGRATION_AUDIT.md` line 19; `docs/UD06_MIGRATION_HISTORY_AUDIT.md` lines 9, 11, 107-108; `docs/OWNER_ARCHITECTURE_DECISIONS.md` line 16 | `origin/nightly` resolves to `29c79167b571959180b0a3becc9ba99c0aea55f0` | reproduced |
| UI baseline `9e440ec...` | `docs/BRANCH_INTEGRATION_AUDIT.md` line 20; `docs/UD06_MIGRATION_HISTORY_AUDIT.md` lines 8, 10, 109; `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md` line 40 | UI branch and remote resolve to `9e440ec02dc206a03d21154c471b345547cc6f3a` | reproduced |
| Merge base `f0da67a8...` | `docs/BRANCH_INTEGRATION_AUDIT.md` line 22 | `git merge-base` resolves to `f0da67a8f3d986b96867e789afbe5f9b8117c70b` | reproduced |
| 19 nightly-only and 43 UI-only commits | `docs/BRANCH_INTEGRATION_AUDIT.md` lines 24-33 and 622 | `git rev-list --left-right --count` returns `19 43` | reproduced |
| 915 UI changed files | `docs/BRANCH_INTEGRATION_AUDIT.md` lines 58-67 | merge-base-to-UI diff reports 915 files | reproduced |
| 30 overlapping files | `docs/BRANCH_INTEGRATION_AUDIT.md` lines 65-69, 266, 587, 622 | intersection of merge-base-relative changed files contains exactly 30 paths | reproduced |
| 949 direct changed files | `docs/BRANCH_INTEGRATION_AUDIT.md` lines 61-62 | direct branch diff reports 949 files | reproduced |

The audit document is untracked in this working tree and absent at both exact branch refs; its numeric claims were reproduced from Git rather than assumed.

## C. Feature and capability inventory from branch refs

The following is VERIFIED from read-only inspection of `origin/nightly` and `ui-ux-changes`. "Nightly-only" means present or changed on `origin/nightly` relative to the merge base; "UI-only" means present or changed on `ui-ux-changes` relative to the merge base.

| Area | Nightly branch | UI branch | Independently observed conflict |
|---|---|---|---|
| Pizza builder | Owns `origin/nightly:rust/crates/pizzora-core/src/pizza_builder.rs`, `origin/nightly:shared/contracts/src/main/kotlin/com/pizzora/contracts/PizzaBuilderEngine.kt`, the custom-builder quote route, Room V4 columns, and Kotlin UniFFI bridge wiring | Owns `PizzaBuilderScreen.kt`, `PizzaCustomizerSheet.kt`, Phase 3/Phase 8 builder tests, and server-quoted modifier UI | Two builder authorities with different schemas and contracts |
| Modifier system | Global cheese/sauce concepts and different same-named DTO fields | Product-scoped `ui-ux-changes:rust/crates/pizzora-core/src/pricing.rs`, `ui-ux-changes:backend/src/main/kotlin/com/pizzora/backend/modifiers/Phase8Modifiers.kt`, V4-V11 SQLx migrations, golden vectors | Same type names with different fields and identity semantics; product-scoped versus global model |
| Cart editing and undo | `addConfiguredPizza`, configuration signature helpers, custom-builder cart columns | `CartEditResult`, `RemovedCartItemSnapshot`, `updateCustomizedItem`, `removeItemWithSnapshot`, `restoreRemovedItem`, transactional DAO merge/cap rules | Both sides modify cart repository, screen, view model, checkout, navigation, and DTO files |
| Reorder | No reorder route, DTO, service, or export | Rust route, Ktor route, Android client bridge, DTOs, and `reorder_validate_items` export | UI-only capability crosses both Rust and Ktor backends |
| API routes and DTOs | pizza-builder quote route, owner size-rule, cheese, and sauce routes; builder DTOs | order reorder route, modifier DTOs, extended cart and catalog views | Same files changed on both sides with incompatible contract shapes |
| Kotlin and Room | Room V4 with `MIGRATION_3_4`, custom-builder bridges, KDS, Room migration tests | Room V3 with transactional edit DAO changes, Phase 8 Ktor modifiers and feature flags, Phase 8 tests | Room schema inversion is a critical unresolved conflict |
| Rust domain logic | Separate builder engine in `pizza_builder.rs` and builder-specific core tests | Product-scoped pricing, modifier errors, golden parity tests, extended cart validation | Both lines modify shared core files and golden data |
| UniFFI exports | Builder signature/evaluation exports wired into Kotlin | Modifier and reorder exports not wired into Kotlin app code | Divergent exported surface plus unwired UI exports |
| SQLx and Flyway migrations | `origin/nightly:rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql`, SHA-256 `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | V4-V11 chain beginning with `ui-ux-changes:rust/crates/pizzora-db/migrations/0004_product_toppings.sql`, SHA-256 `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | Two V4 migration lineages; SQLx and migrator logic modified on both sides |
| CI workflows | Nightly full-validation tier, terminal gates, exact-SHA fail-closed checks, promotion workflow, protected publish environments | Emulator QA workflow and temporary Phase 8 workflow that was later removed | UI lacks nightly terminal gates and release protections |
| Release governance | Tag ruleset, manual promotion workflow, runbook, production publish gating | No equivalent release-control additions | Governance cannot be inherited by integrating UI files alone |
| Deployment configuration | Publish guards and runbook changes | Production, Railway, and Rust staging environment templates; Railway template and compose files unchanged | UI adds templates but does not prove applied configuration or deployed migration behavior |

In the table above, ref-scoped paths use `<ref>:<path>` notation and are prefixed with the branch that contains the cited content. Relative paths without a prefix are present in the current working tree or are common to both branches.

### C.1 Representative commits

| Branch | Commit | VERIFIED subject |
|---|---|---|
| nightly | `c67ac8cfac61b26652860e2a1647fb8e14f59483` | `feat: add pizza customization and display support` |
| nightly | `413ff0cb13586b810332d370e9bd5f86f101197a` | `ci(nightly): run full regression and require terminal nightly gate` |
| nightly | `ca81d9380bf2279a4813189d6c03466641b4ccb2` | `ci(nightly): fail closed on missing SHA identity in nightly gate` |
| nightly | `43a5b126584c7b91a0b071c1e32f5c0f63b493e7` | `ci(main): add main PR terminal gate and main branch protection` |
| nightly | `b2c571edddffd40e9492f544a332260fb0020797` | `ci(release): protect v* tags and gate production signing` |
| nightly | `cb0d95f46967989fc32d020c285b1c8a54afe3d1` | `ci: add manual nightly promotion and production release protection` |
| UI | `b9ceeeb15b6c437b885e5c28e4bf33795fd34583` | `feat(catalog): introduce standalone pizza builder` |
| UI | `eb396433282f378f34876a1b4048bcae10413405` | `feat(cart): implement cart item editing and undo` |
| UI | `897b8f918cb84d15bfbc7d6bfbcd615accb28376` | `feat(phase8): SQLx V4-V11 schema for extended pizza modifiers` |
| UI | `a332540b5c3e25abc7cf8bc2258ccdd7ecfd9b49` | `feat(phase8): shared DTOs, API modifiers, and reorder endpoint` |
| UI | `c9f10ab9d59400c77d7caf48d567235f2a430837` | `feat(phase8): functional UniFFI modifier and reorder exports` |
| UI | `5c21fa414db0e2cd40778fa93dd9be17b6cc1c77` | `feat(phase8): complete modifiers, reorder, runtime QA and review` |
| UI | `31f24b06ad3dbeeaa0bbfdafa2ab7fa819cbb261` | `chore(infra): add production, staging, and Railway env templates` |

## D. Independently verified conflict surface

A read-only three-way `git merge-tree` using the merge base, `origin/nightly`, and `ui-ux-changes` produced 103813 output lines, 30 `changed in both` records, and zero textual conflict-marker lines. This does not prove semantic compatibility. The 30 files are exactly the merge-base-relative overlap set.

### D.1 Critical conflict classes

| Class | VERIFIED evidence | Phase 0 interpretation |
|---|---|---|
| Migration identity collision | Two V4 SQLx files with different SHA-256 values | Cannot treat V4 as a single canonical migration without an owner-approved sequence |
| Room schema inversion | Nightly Room V4 and UI Room V3 on the same database class | Local persistence schema authority diverges from server migration authority |
| Builder authority split | Nightly Rust/Kotlin engine and route versus UI Compose builder and modifier model | UI integration must preserve nightly backend architecture by owner-selected direction |
| DTO identity mismatch | Same named cheese, sauce, and catalog reference types with different fields | Manual contract reconciliation is required |
| UniFFI divergence | Nightly exports wired into Kotlin; UI exports unwired | Export surface and bridge wiring must be reviewed together |
| Cart mutation semantics | Nightly configured-pizza addition versus UI edit/undo/merge behavior | Cart identity and undo invariants require explicit verification |
| CI and release governance | Nightly gates and promotions absent from UI | Acceptance cannot be inferred from UI compilation or tests alone |
| Dual backend implementations | UI Phase 8 reorder and modifiers exist in Rust and Ktor | Backend ownership must remain with nightly architecture under the selected strategy |

### D.2 Complete 30-file overlap inventory

| Path |
|---|
| `app/src/main/java/com/example/cart/CartRepository.kt` |
| `app/src/main/java/com/example/cart/CartScreen.kt` |
| `app/src/main/java/com/example/cart/CartViewModel.kt` |
| `app/src/main/java/com/example/catalog/CustomerCatalogViewModel.kt` |
| `app/src/main/java/com/example/catalog/CustomerMenuScreen.kt` |
| `app/src/main/java/com/example/catalog/PizzaCustomizerSheet.kt` |
| `app/src/main/java/com/example/checkout/CheckoutQuoteViewModel.kt` |
| `app/src/main/java/com/example/checkout/CheckoutViewModel.kt` |
| `app/src/main/java/com/example/core/network/PizzoraApiClient.kt` |
| `app/src/main/java/com/example/navigation/PizzoraNavHost.kt` |
| `app/src/main/java/com/example/orders/OrdersScreen.kt` |
| `app/src/main/res/values/strings.xml` |
| `rust/crates/pizzora-api/src/dto.rs` |
| `rust/crates/pizzora-api/src/router.rs` |
| `rust/crates/pizzora-api/src/services/cart.rs` |
| `rust/crates/pizzora-api/src/services/catalog.rs` |
| `rust/crates/pizzora-api/src/services/checkout.rs` |
| `rust/crates/pizzora-api/src/services/pricing.rs` |
| `rust/crates/pizzora-api/src/unit_tests.rs` |
| `rust/crates/pizzora-api/tests/pg18_http_contracts.rs` |
| `rust/crates/pizzora-api/tests/pg18_realtime_ws.rs` |
| `rust/crates/pizzora-core/src/cart_validation.rs` |
| `rust/crates/pizzora-core/src/lib.rs` |
| `rust/crates/pizzora-core/tests/unit_and_edge_tests.rs` |
| `rust/crates/pizzora-db/src/migrator.rs` |
| `rust/crates/pizzora-db/src/orders.rs` |
| `rust/crates/pizzora-uniffi/src/lib.rs` |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/CartDto.kt` |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/CatalogDto.kt` |
| `shared/contracts/src/main/kotlin/com/pizzora/contracts/OrderDto.kt` |

## E. Documentation baseline and historical qualifications

All documents listed in A.3 are present, untracked, not ignored, and match the hashes and line counts previously recorded for them. The status statements below are HISTORICAL and remain subject to owner decision.

| Source | Historical status statement |
|---|---|
| `docs/OWNER_ARCHITECTURE_DECISIONS.md` | UD-05 is `RECOMMENDED — OWNER APPROVAL REQUIRED`; UD-06 is `UNRESOLVED — MORE EVIDENCE REQUIRED` with audit state `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`; final verdict records `OWNER DECISIONS REQUIRE MORE EVIDENCE` |
| `docs/UD05_OWNER_APPROVAL_REVIEW.md` | `UD-05 DESIGN READY FOR OWNER REVIEW — OWNER APPROVAL REQUIRED`; final state `PENDING OWNER REVIEW` |
| `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md` | `VERIFIED WITH QUALIFICATIONS — OWNER DECISION REMAINS PENDING`; implementation, database, deployment, and cutover are not authorized |
| `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` | Recommended design is implementation-ready as a specification but not approved; no V12-V19 files are authorized |
| `docs/UD06_MIGRATION_HISTORY_AUDIT.md` | `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`; repository evidence cannot establish staged, production, or owner-operated database history |
| `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` | `UD-06 READY FOR OWNER EVIDENCE COLLECTION`; explicitly a process state, not resolution |
| `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` | Evidence request only; no approval of UD-05, no migration authorization, and no cutover authorization |
| `docs/BRANCH_INTEGRATION_AUDIT.md` | `NOT READY — ADDITIONAL WORK REQUIRED`; divergence and conflict blockers remain |
| `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` | UD-03 scope direction is `DECIDED — EVIDENCE SUPPORTED`; overall UD-03 remains `UNRESOLVED — MORE EVIDENCE REQUIRED` |

### E.1 Material historical qualifications carried forward

| Qualification | VERIFIED document observation | Phase 0 handling |
|---|---|---|
| Environment register mismatch | The audit register uses `ENV-13` for Ktor unit-test databases, while the evidence package and owner review use `ENV-13` for CI ephemeral databases and add `ENV-14` through `ENV-16` | Reconcile the register before owner or DBA evidence collection |
| V12 premise scope | The empty-catalog premise is demonstrated only for a fresh V1-V3 baseline, not for a populated Flyway database | Do not treat V12 as proven for production or adopted environments |
| Untracked evidence identity | The review, verification report, and design documents are working-tree files rather than commit-backed artifacts | Preserve hashes and avoid overwrite until owner review is complete |

## F. RB-001 evidence status

No RB-001 implementation, RB-001 report, or Rust backend improvement backlog was found.

| Search scope | VERIFIED result |
|---|---|
| Working-tree filenames matching backlog, improvement, `RB-001`, or `RB001` patterns | none |
| Working-tree content matches | only the negative statement at `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md` line 162 |
| Reachable history across 166 commits | no matching paths or content |
| All Git objects, including unreachable objects: 173 commits, 2265 blobs, 2139 trees, 3 tags | no matching paths, blob contents, or commit messages |
| Requested path `docs/RUST_BACKEND_IMPROVEMENT_BACKLOG.md` | absent; negative finding only |

There is therefore no repository evidence defining RB-001 status, scope, implementation, or completion. No RB-001 work may be assumed complete or authorized.

## G. UD-05 and UD-06 blockers

| Decision | Current status | Owner-held or repository blocker | Phase 0 effect |
|---|---|---|---|
| UD-05 | `RECOMMENDED — OWNER APPROVAL REQUIRED` | No explicit owner approval; no implementation authorization; UD-06 unresolved; UD-03 mapping and overlay details unresolved; V17 not ready; no DBA attestation; no fresh, adoption, or upgrade run; no production data authority | Remains unapproved and unimplemented |
| UD-06 | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No shared-database access; no owner-attested environment inventory; no staging or production `_sqlx_migrations` or Flyway rows; no applied-config output; no pre-deploy logs or exit codes; no deployed image digests; no service-level deploy proof; no backup or restore lineage; no DBA approval | Remains unresolved; cannot unlock UD-05 |
| UD-06 companion verdict, history audit | `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` | Repository evidence covers provenance but not owner-operated database history | Preserved, not promoted to resolved |
| UD-06 companion verdict, Railway provenance | `UD-06 READY FOR OWNER EVIDENCE COLLECTION` | Process state only; evidence collection has not occurred | Preserved, not treated as resolution |
| UD-03 | Scope direction `DECIDED — EVIDENCE SUPPORTED`; overall `UNRESOLVED — MORE EVIDENCE REQUIRED` | Mapping and product-identity overlay details remain owner/DBA evidence | Does not unlock UD-05 |

Historical deployment records identify Railway deployments through 2026-11-20, with the latest recorded deployment carrying nightly V4. They do not prove that configuration was applied, that pre-deploy commands ran or succeeded, that history rows were written, or that a corresponding schema exists. The precise environment register defect in E.1 must be fixed before collection.

## H. Phase 0 verdict and owner gate

**Verdict: BASELINE VERIFIED — READY FOR OWNER REVIEW.**

The repository baseline, branch relationships, historical numeric claims, documentation identities, capability split, conflict surface, RB-001 absence, and UD-05/UD-06 blockers are now recorded. The owner-selected integration direction is carried forward as context only: integrate accepted UI changes into nightly, preserve nightly backend architecture and governance, review the UI integration, create `backend/rust-port` from the updated nightly, and continue Rust porting independently.

No integration edits, migrations, renumbering, repairs, deployments, database access, secret access, branch operations, commits, or owner approvals were performed. Phase 0 stops here and waits for owner review before any Phase 1 work.

## I. Evidence index and validation notes

| Evidence class | VERIFIED source |
|---|---|
| Repository state | `git status`, `git diff`, `git diff --cached`, `git check-ignore`, `git worktree list --porcelain` |
| Refs and divergence | `git rev-parse`, `git show-ref`, `git merge-base`, `git rev-list --left-right --count`, `git diff --name-only`, `git diff --shortstat` |
| Conflict surface | read-only `git merge-tree` with merge base, `origin/nightly`, and `ui-ux-changes` |
| Branch source inspection | `git show <ref>:<path>`, `git cat-file -e <ref>:<path>`, `git log`, `git grep` |
| Document identities | `sha256sum`, `wc -l`, direct reads of the nine baseline documents |
| No repository mutation | empty staged and unstaged diffs; exact pre-existing untracked document set plus this report only |

The report SHA-256 and final line count are reported in the Phase 0 completion response because a file cannot contain its own digest. Post-creation validation must confirm that the nine baseline documents retain the hashes in A.3, no tracked file is modified, and the only additional untracked path is this report.
