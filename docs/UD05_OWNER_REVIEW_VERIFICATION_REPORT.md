# UD-05 — Owner Review Verification Report

| Field | Value |
|---|---|
| Document type | Independent verification report; not an owner decision |
| Verification date | 2026-11-30 |
| Baseline | `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Review package under test | `docs/UD05_OWNER_APPROVAL_REVIEW.md` |
| Review package SHA-256 | `f11cb50f5eb657e4e2ecd0dcb7073218f46237138d1bc6a90237301b38f5f8cd` |
| Review package line count | `551` |
| Review package Git state | Untracked, unstaged, not ignored |
| Verification verdict | `VERIFIED WITH QUALIFICATIONS — OWNER DECISION REMAINS PENDING` |
| UD-05 status | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Implementation authorization | None |
| Database, secret, migration, deployment, or Git mutation | None |

> **This report verifies the review package. It does not answer the eight UD-05 questions, approve the migration design, resolve UD-06, or authorize any implementation, database access, deployment, cutover, Ktor retirement, or Android release.**

## 1. Scope and method

This verification re-establishes the repository baseline, independently reproduces the review package's identity and structure, checks its sources and approval language, reconciles each UD05-01–UD05-08 recommendation, and classifies the UD-06 evidence still needed from the owner/DBA.

The method was read-only:

- local Git inspection of the current tree, refs, migration directories, and history;
- SHA-256 and SHA-384 reproduction for migration files;
- Python checks for headings, question fields, table pipe counts, document references, and section citations;
- direct reading of the review package and all seven cited source documents;
- comparison of pre-existing document hashes before and after this report was created.

No Railway API, GitHub deployment API, PostgreSQL instance, backup, or secret store was queried. Deployment-record facts are therefore verified as claims inside the cited source documents and as static repository facts, not re-queried from the external services. “Verified” in this report means independently reproduced from repository files and source documents; it never means that a live database or deployment has been inspected.

## 2. Repository baseline and working-tree state

| Item | Verified result |
|---|---|
| Repository root | `/workspace/pizzabi` |
| Current branch | `ui-ux-changes` |
| HEAD | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Upstream | `origin/ui-ux-changes` at the same SHA |
| Tracked unstaged changes | None; `git diff --name-only` is empty |
| Staged changes | None; `git diff --cached --name-only` is empty |
| Untracked files | Eight documentation files, listed below |
| Ignored review package | No; `git check-ignore` exits `1` |
| Implementation-file changes | None detected |

The eight untracked documents present before this report were:

- `docs/BRANCH_INTEGRATION_AUDIT.md`
- `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`
- `docs/OWNER_ARCHITECTURE_DECISIONS.md`
- `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`
- `docs/UD05_OWNER_APPROVAL_REVIEW.md`
- `docs/UD06_MIGRATION_HISTORY_AUDIT.md`
- `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`
- `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`

All eight are working-tree files without a commit-backed identity. The review package's hash is reproducible now, but its provenance is not anchored to a Git commit. The same applies to every source document it cites. If durable provenance is required, the documents must be preserved or committed under separate authorization; this report does not stage or commit them.

## 3. Review package identity and integrity

| Check | Result |
|---|---|
| Exact path | `docs/UD05_OWNER_APPROVAL_REVIEW.md` |
| SHA-256 | `f11cb50f5eb657e4e2ecd0dcb7073218f46237138d1bc6a90237301b38f5f8cd` |
| SHA-256 reproduced | Yes; matched on repeated `sha256sum` and Python reads |
| Line count | `551`; matched by `wc -l` and Python `splitlines()` |
| Byte count | `46,963` |
| Tracked by Git | No; `git ls-files --error-unmatch` exits `1` |
| Staged | No; `git diff --cached --name-only` contains no entry |
| Ignored | No; `git check-ignore -v` exits `1` |
| Review date | `2026-11-29` |
| Review baseline | `ui-ux-changes` @ `9e440ec...`; matches current HEAD |
| Prior hash and line-count claim | Accurate |

The review package's claimed path, SHA-256, and `551`-line count are correct. Its untracked state is also confirmed: it is a working-tree document, not a staged or committed file.

## 4. Structural verification

### 4.1 Required nine sections

The review has one H1, ten H2 headings (the source-basis heading plus Sections A–I), and 22 H3 headings. The nine required decision sections are present in order:

| Section | Start line | Present |
|---|---:|---|
| Section A — Executive decision summary | 33 | Yes |
| Section B — Current decision status | 95 | Yes |
| Section C — Proposed migration sequence for approval | 109 | Yes |
| Section D — Canonical schema decisions | 173 | Yes |
| Section E — Explicit owner approval questions | 210 | Yes |
| Section F — UD-06 outstanding evidence | 418 | Yes |
| Section G — Approval boundaries | 485 | Yes |
| Section H — Recommended approval order | 515 | Yes |
| Section I — Owner decision record | 530 | Yes |

The separate `Source basis` section begins at line 17. No required section is missing, duplicated, or out of order.

### 4.2 Eight owner questions and field completeness

All eight `UD05-01`–`UD05-08` questions are present. Each contains all nine inspected fields: question, choices, proposed recommendation, supporting evidence, remaining uncertainty, consequence of approving, consequence of rejecting, consequence of deferring, and whether it blocks implementation.

| Question | Heading line | Fields present | Missing fields | Result |
|---|---:|---:|---|---|
| UD05-01 — Migration numbering | 214 | 9/9 | None | Complete |
| UD05-02 — Canonical V4 | 236 | 9/9 | None | Complete |
| UD05-03 — Modifier identity model | 258 | 9/9 | None | Complete |
| UD05-04 — Product/topping seeding | 280 | 9/9 | None | Complete |
| UD05-05 — Pricing and precedence | 304 | 9/9 | None | Complete |
| UD05-06 — Half-and-half behavior | 334 | 9/9 | None | Complete |
| UD05-07 — Database reconciliation policy | 364 | 9/9 | None | Complete |
| UD05-08 — UD-06 evidence dependency | 396 | 9/9 | None | Complete |

### 4.3 Tables, links, and decision record

| Check | Result |
|---|---|
| Contiguous Markdown table groups | `10` |
| Tables with inconsistent pipe counts | `0` |
| Markdown inline links | `0`; no broken internal link exists |
| Backticked document paths | `7`; all seven files exist |
| Owner decision rows in Section I | `8` question rows plus one global confirmation row |
| Section I entries | All blank underscores; no question answered |
| Final overall status in Section I | `PENDING OWNER REVIEW` |

The absence of Markdown inline links means the internal-link check is vacuous but clean. Source references are expressed as backticked paths with section numbers.

## 5. Approval-language and status verification

| Check | Result |
|---|---|
| Literal `APPROVED` status tag | `0` occurrences |
| `RECOMMENDED — OWNER APPROVAL REQUIRED` | `4` occurrences, all preserving UD-05 as pending |
| `UNRESOLVED — MORE EVIDENCE REQUIRED` | `5` occurrences, including UD-06 and related unresolved decisions |
| UD-06 companion verdicts | Present: `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` and `UD-06 READY FOR OWNER EVIDENCE COLLECTION` |
| Recommendations described as approved | None |
| Question answered by the review | None |
| Decision status upgraded by the review | None |
| Section I completed | No; intentionally blank |
| `Approved as designed` wording | Appears only as a choice label in UD05-04, not as a decision or status |

The review states that UD-05 is “implementation-ready as a specification” at line 52, matching the final design's own wording. That phrase does not authorize implementation, and the same document repeatedly states that no file, migrator, database, deployment, or cutover action is authorized.

## 6. Source-reference verification

### 6.1 Cited source documents

All seven documents named in the review's source-basis table exist and were read for this verification:

| Source document | Exists | SHA-256 | Role in review |
|---|---|---|---|
| `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` | Yes | `89cec7e1484ebb273efe7f9b08aaf966b44934b0bb4a53c0c7c6421ed359422f` | Sequence, conflict matrix, overlays, profiles, evidence gates |
| `docs/OWNER_ARCHITECTURE_DECISIONS.md` | Yes | `1c86a07bd1345679371ec822a3553cb8d95f0c6d8adeb8cbcced3974a8694551` | UD-01–UD-13 statuses and owner direction |
| `docs/UD06_MIGRATION_HISTORY_AUDIT.md` | Yes | `f10bd4483642fe4fb0ff37745ccfcd2715f34a9c41c3415e9e0ef567ae730eec` | Applied-history audit and environment inventory |
| `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` | Yes | `c4a5b1f850e12e55b091f73e623102dbd46697bc813df32c63b9841db29858f5` | L0–L6 evidence ladder and deployment provenance |
| `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` | Yes | `7fb5cff676d10f98414b38b7943adc4cab0a99cecbde897d1688876f469bbe84` | Signed owner/DBA collection form |
| `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` | Yes | `bfaf9c1c45505e2ff4fc9285c7cac68a2c035ef61505330e139ae24622139c12` | Builder architecture and UD-03 scope |
| `docs/BRANCH_INTEGRATION_AUDIT.md` | Yes | `b546a246166893b14066b849f8f7566fb7b3188d19276d36657fad35c652e715` | Branch divergence and V4 collision |

The review's statement that all seven required sources exist is correct. “Were read before this package was written” cannot be independently proven from text, but no source is absent.

`docs/RUST_BACKEND_IMPROVEMENT_BACKLOG.md` does not exist in the working tree or in any reviewed Git history, and no matching backlog file was found elsewhere under the repository. The review does not cite or depend on it. If the owner expected that file to constrain UD-05, it must be supplied separately rather than reconstructed here.

### 6.2 Section citations

A document-scoped scan checked `158` `§` citations in the review against the actual `##` and `###` headings in the cited documents. No cited section number was missing. Ranges such as `§6.2–6.3` were checked at their first endpoint and read manually against both endpoints. All seven backticked document paths resolve.

### 6.3 Material source-reference defect: environment IDs

The review's Section F reproduces the environment IDs from `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` without noting that those IDs conflict with `docs/UD06_MIGRATION_HISTORY_AUDIT.md`:

| ID | Audit §7 definition | Evidence package §3 definition | Review usage | Result |
|---|---|---|---|---|
| ENV-01–ENV-03 | CI ephemeral and publish-smoke databases | Not listed | Not used in Section F | Audit-only |
| ENV-10 | Railway staging PostgreSQL | Railway staging PostgreSQL | Railway staging | Consistent |
| ENV-11 | Railway production `bubbly-peace` | Railway production `bubbly-peace` | Production | Consistent |
| ENV-12 | Proposed fresh Rust production database | Proposed fresh Rust production database | Fresh production | Consistent |
| ENV-13 | Legacy Ktor backend unit-test databases | CI ephemeral PostgreSQL | CI ephemeral databases | **Conflict** |
| ENV-14 | Not defined | Backups | Backups | Evidence-package only |
| ENV-15 | Not defined | Restored copies and restore-test targets | Restored copies | Evidence-package only |
| ENV-16 | Not defined | Any other shared or owner-operated PostgreSQL | Other shared databases | Evidence-package only |

This is a material documentation defect, not a defect in the underlying UD-05 recommendation. An owner/DBA using the review's Section F could route CI evidence to the wrong ID, omit the Ktor unit-test databases that the audit actually assigned to `ENV-13`, or treat `ENV-14`–`ENV-16` as audit-defined when they exist only in the collection form. The environment register must be reconciled before evidence collection. This report does not modify either source document.

## 7. UD05-01–UD05-08 reconciliation

All eight recommendations are supported by their cited sources. Two require qualifications that affect the supporting analysis, not the fact that the review leaves the decision open.

| ID | Recommendation in the review | Verification result | Qualification |
|---|---|---|---|
| UD05-01 | Adopt `0001`–`0004`, `0012`–`0019`; start future work at `0020`; retire `0005`–`0011` | Supported | None material |
| UD05-02 | Keep nightly `0004_custom_pizza_builder.sql` immutable and canonical | Supported | Deployment payload is proven; database application is not |
| UD05-03 | Use non-identity product overlays referencing global option IDs | Supported | Mapping coverage remains unresolved, as stated |
| UD05-04 | Treat V12 cross-product seeding as an explicit approval/revise/defer question | Supported with qualification | “Empty catalog” is not established for a populated Flyway production database |
| UD05-05 | Resolve or explicitly defer V13–V15 pricing and precedence | Supported | None material |
| UD05-06 | Keep named half-and-half configurations additive; defer behavior/pricing | Supported | UD-02 remains the pricing gate, as stated |
| UD05-07 | Use database-specific reconciliation profiles and hard stops | Supported | None material |
| UD05-08 | Acknowledge UD-06 dependency and require owner/DBA evidence | Supported with qualification | Environment IDs `ENV-13`–`ENV-16` conflict across sources |

### 7.1 UD05-01 — Migration numbering

**Review recommendation:** approve the target sequence `0001`–`0004`, `0012`–`0019`, future work at `0020+`, and retirement of `0005`–`0011`.

**Source check:** The final design's §1 items 1–3 and §3.1 table match the review exactly. The branch audit §5.2 recommends preserving nightly V4 and renumbering UI V4–V11; §5.3 documents the two V4 hashes. A search of all Git history found zero `0012`–`0019` migration files, and the current migration directory contains only `0001`–`0011`. The two V4 files have different SHA-256 values, so the SQLx version collision is real.

**Result:** `Supported`.

### 7.2 UD05-02 — Canonical V4

**Review recommendation:** keep nightly `0004_custom_pizza_builder.sql` immutable and canonical.

**Source check:** `origin/main`, `origin/nightly`, `integration/nightly-ui-ux-phased`, and the tree at `415c17b` all contain `0004_custom_pizza_builder.sql` and no UI V4 file. The nightly file reproduces SHA-256 `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` and SHA-384 `614ce24c4a033998c4feba7928230047f7e66bcd0924667d0311b9003e1170d6c60bebf00ab394e8adbb8bb459e25557`. Deployment record `7939680981` for `415c17b` is source-documented, not re-queried.

**Result:** `Supported — deployment payload only; runtime application remains unproven.` The review says this explicitly in the same section and in Section F, so no correction is required.

### 7.3 UD05-03 — Modifier identity model

**Review recommendation:** use `product_cheeses` and `product_sauces` overlays keyed to `cheese_options.id` and `sauce_options.id`, with the same non-identity principle for `product_standard_toppings`.

**Source check:** Owner decision record §5 fixes the current scope direction: nightly's global catalog, recipes, and `cart_items` foreign keys are preserved, and UI product-scoped tables are not competing authorities. Builder decision §6.2–6.3 recommends a resolver and warns against importing UI identities. Design §4.2 and §5.2–5.4 define the overlay tables and explicitly leave mapping, price/availability, recipe preservation, and inventory behavior unresolved.

**Result:** `Supported.`

### 7.4 UD05-04 — Product/topping seeding

**Review recommendation:** treat the V12 cross-product seed as an explicit approve-as-designed, revise-before-implementation, or defer decision.

**Source check:** UI `0004_product_toppings.sql` lines 16–19 contain `INSERT ... SELECT p.id, t.id, 0 FROM products p CROSS JOIN toppings t`. Design §5.1 retains the source bytes and flags the availability policy for UD-03 review. V1–V3 contain no `INSERT` into `products` or `toppings`, so a newly built V1–V3 baseline is empty at V12 time and the seed inserts zero rows. A populated nightly-upgrade database can insert every pair, as the review states.

**Qualification:** The review repeats the design's broader claim that a “fresh or Flyway-adopted database” has empty catalog tables. That is proven only for a newly provisioned V1–V3 baseline. A live Flyway V1–V3 production database may already contain product and topping rows; in that case V12 can also insert every pair. The review does not include that starting state. Before UD05-04 is decided, the owner should require a count-only preflight or an explicit statement about `products` and `toppings` row counts for each Flyway-adopted environment, without exposing application data.

**Result:** `Supported with qualification — expand the populated-Flyway starting-state analysis before approval.`

### 7.5 UD05-05 — Pricing and precedence

**Review recommendation:** resolve the V13–V15 price, default, availability, and unsupported-behavior questions before migration implementation, or explicitly defer them to a later application-design decision.

**Source check:** Design §4.4 lists the exact UI-versus-nightly price and inclusion overlaps. UI V5 and V6 define `extra_price_paise`, `is_active`, and `sort_order`; UI V7 defines `is_default` and `extra_price_paise`; nightly V4 defines `cheese_options.extra_price_paise`, `extra_cheese_price_paise`, `sauce_options.extra_price_paise`, `extra_sauce_price_paise`, and `product_included_toppings`. Design §11 and owner decisions §4–§5 and §7 preserve the unresolved status.

**Result:** `Supported.`

### 7.6 UD05-06 — Half-and-half behavior

**Review recommendation:** keep the named-configuration table as an additive overlay and defer the named-versus-placement behavior and pricing precedence.

**Source check:** UI V8 stores named presets, left/right JSONB topping arrays, and a fixed surcharge. Nightly V4 stores `is_half_and_half`, `right_sauce_id`, placement on `cart_item_toppings`, and half-and-half size-rule flags. Design §5.5 keeps the UI table, adds JSONB array checks and validation comments, and forbids changing nightly fields. Builder decision §7.1 item 6 records half-and-half policy as unresolved.

**Result:** `Supported.`

### 7.7 UD05-07 — Database reconciliation policy

**Review recommendation:** acknowledge the six database profiles, treat the first three as safe only after preflight, treat local UI V4–V11 databases as disposable historical artifacts, and treat unknown or mixed histories as hard stops.

**Source check:** Design §6 defines the profiles and §6.1 the non-negotiable rules; §9 defines the fresh staging path. Audit §6.5 shows that renumbering is safe only for databases that never applied UI V4–V11, and §10.3 defines the evidence outcomes. The migrator rejects failed rows, checksum mismatches, unknown versions, invalid Flyway history, and non-empty untracked databases.

**Result:** `Supported.`

### 7.8 UD05-08 — UD-06 evidence dependency

**Review recommendation:** acknowledge that UD-06 remains unresolved and require a named owner/DBA, separate read-only authorization, and a signed evidence package for every non-local environment.

**Source check:** Design §11 lists the unresolved owner evidence. Owner decision record §8 preserves the UD-06 status and required actions; §11 covers owner evidence. Audit §11 defines the read-only collection. Railway provenance §8.3 defines stop conditions and §9.5 preserves non-authorization. The evidence package §1–§9 provides the collection form and signature block. The substantive dependency is supported.

**Qualification:** The review's Section F environment list inherits the `ENV-13`–`ENV-16` conflict described in §6.3 of this report. The recommendation to collect evidence is correct, but the register must be reconciled before the owner/DBA uses those IDs.

**Result:** `Supported with qualification — reconcile the environment IDs before collection.`

## 8. UD-06 evidence checklist

Classification meaning:

| Classification | Meaning |
|---|---|
| `VERIFIED` | Independently reproduced from repository files or cited source documents; no live-system claim |
| `PARTIALLY VERIFIED` | Repository or source documents establish part of the item; runtime, completeness, or a decisive artifact is missing |
| `MISSING` | No artifact is present in the repository or supplied by the owner |
| `REQUIRES OWNER-DBA ATTESTATION` | Only an authorized owner or DBA can supply the item; its absence blocks shared-environment work |

| # | Evidence item | Required proof | Current verification | Classification |
|---:|---|---|---|---|
| 1 | Railway staging environment | Existence, service and database identity, owner, branch tracking, deploy records, history rows, schema | Documented as `ENV-10`; no staging deployment record or history artifact | `REQUIRES OWNER-DBA ATTESTATION` |
| 2 | Production `bubbly-peace` environment | Project/environment identity, service, database, branch tracking, history rows | Project and environment IDs are documented; thirteen deployment records exist in source documents; service and database identity are missing | `PARTIALLY VERIFIED` |
| 3 | Fresh production database | Existence, owner, PostgreSQL version, history, schema | Phase 9 target only; no provisioned database evidenced | `MISSING` |
| 4 | Backups and restored copies | Source environment, creation time, storage identifier, checksum, restore target, operator, history rows in restored copy | No backup or restore register, artifact, or attestation | `MISSING` |
| 5 | Applied Railway configuration (L1) | Live service configuration matches `.railway/railway.ts` | L0 configuration verified; the same SHA-256 appears on main, nightly, UI, integration, and `415c17b`; L1 application is unknown | `PARTIALLY VERIFIED` |
| 6 | Service-level deployment records | Service name/ID, deploy ID, image, branch, and manual/CLI confirmation for each deployment | Thirteen environment-scoped production records are documented; service-level identity is missing | `PARTIALLY VERIFIED` |
| 7 | Pre-deploy logs and exit codes (L3/L4) | Exact command, target database/service, raw log, and exit code `0` | No build or pre-deploy log; deployment success is not command-level proof | `MISSING` |
| 8 | Image digests and source SHAs | Image digest per deployment and exact source commit | Commit SHAs and the nightly V4 payload are verified for the documented path; image digests are missing | `PARTIALLY VERIFIED` |
| 9 | Schema discriminators | Nightly-only and UI-only objects, table/index inventory, and decisive catalog differences | Source definitions are verified; three local UI databases are confirmed; no shared-database output exists | `PARTIALLY VERIFIED` |
| 10 | Cart foreign keys and modifier columns | `cart_items.cheese_id`/`sauce_id` targets and the full modifier-column inventory | Source DDL proves the nightly/UI conflict; no shared-database foreign-key or column output exists | `PARTIALLY VERIFIED` |
| 11 | Manual, repair, CLI, and restore attestations | Signed statements on manual DDL, history edits, `flyway repair`, checksum overrides, CLI deploys, UI-image use against shared databases, and restores | No attestation exists | `REQUIRES OWNER-DBA ATTESTATION` |
| 12 | Flyway history rows | Raw rows with version, script, checksum, success, and installed time | Local adopted database shows pinned V1–V3; no shared-database output | `PARTIALLY VERIFIED` |
| 13 | SQLx history rows | Raw rows with version, description, checksum, success, and installed time | Two local CLI databases show versions 1–11, all successful; the third shows UI V1–V11 and 51 tables; no shared-database output | `PARTIALLY VERIFIED` |
| 14 | Table and index inventory | Runtime table/index names and counts, compared with the expected 46/51/52/57 counts and 25 indexes | Expected counts and decomposition are verified in the design; runtime counts are missing | `PARTIALLY VERIFIED` |
| 15 | Environment register completeness | One canonical ID set, explicit disposable/protected status, no omitted database, backup, or restore target | Audit defines `ENV-01`–`ENV-13`; evidence package redefines `ENV-13` and adds `ENV-14`–`ENV-16`; conflict unresolved | `PARTIALLY VERIFIED` |
| 16 | Owner/DBA authorization and signature | Named evidence provider, separate read-only scope, signed cover sheet, UTC timestamp | No signature or authorization | `MISSING` |
| 17 | UD-03 mapping and inventory evidence | Every required UI cheese/sauce/topping maps to a canonical ID; price/availability representation; recipe preservation; inventory behavior; data/API compatibility | Owner record says mapping, price/availability, recipe, inventory, and compatibility remain unresolved | `MISSING` |

### 8.1 Evidence that is genuinely verified

- Flyway `V1`–`V3` and SQLx `0001`–`0003` are byte-identical, with SHA-256 values matching both source documents and the branch audit.
- Flyway CRC-32 pins `-1549990012`, `-1701246598`, and `-1177665950` match `tools/golden-vectors/flyway_11_3_4_checksums.json`.
- Nightly V4 and UI V4 have distinct, reproduced SHA-256 and SHA-384 values.
- UI V9 adds `cart_items.cheese_id` and `sauce_id` with foreign keys to `cheeses` and `sauces`; nightly V4 already owns those column names with foreign keys to `cheese_options` and `sauce_options`.
- No `0012`–`0019` migration file exists in the current tree or reviewed Git history.
- `.railway/railway.ts` has the same SHA-256 on the reviewed main, nightly, UI, integration, and `415c17b` trees.
- Three local disposable Phase 8 QA databases are documented with UI V1–V11 history: `pizzora_p8_check`, `pizzora_p8cli_fresh`, and `pizzora_p8cli_adopt`.
- Thirteen production deployment records from 2026-11-15 through 2026-11-20 are documented in the Railway provenance report; deployment `7939680981` maps to `415c17b`.
- The design's proposed inventory decomposes to 46 baseline tables, six nightly V4 tables, and five overlay tables, totaling 57 tables and 25 indexes.

### 8.2 Evidence that remains blocking

- No shared-database `flyway_schema_history` or `_sqlx_migrations` rows, database identity, or schema output.
- No proof that the live Railway service uses the repository configuration, or that any pre-deploy command executed and exited successfully.
- No service-level deployment identity, image digest, or branch-tracking confirmation.
- No backup or restore lineage.
- No signed statement about manual DDL, `flyway repair`, checksum overrides, CLI deployments, UI-image use against shared databases, or restores.
- No reconciled environment register.
- No UD-03 mapping inventory, recipe-preservation evidence, inventory-consumption evidence, or data/API compatibility review.
- No owner/DBA authorization or signature.

## 9. Decision status after verification

| Decision | Status after verification | Changed by this report? |
|---|---|---|
| UD-05 | `RECOMMENDED — OWNER APPROVAL REQUIRED` | No |
| UD-06 | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No |
| UD-03 scope direction | `DECIDED — EVIDENCE SUPPORTED` | No |
| UD-03 overall | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No |
| UD-01 | `RECOMMENDED — OWNER APPROVAL REQUIRED` | No |
| Review package | `VERIFIED WITH QUALIFICATIONS — OWNER DECISION REMAINS PENDING` | Not applicable |
| Implementation, database access, deployment, cutover, Ktor retirement, Android release | Not authorized | No |

This report does not answer any of the eight UD-05 questions. The owner must still record `APPROVE`, `REJECT`, or `DEFER` for each question in the review package's Section I after the environment-ID conflict and the UD05-04 starting-state qualification are addressed. No approval, rejection, deferral, or implementation authorization is inferred from this verification.

## 10. Validation record

The following commands and checks were executed from `/workspace/pizzabi`. Exit code `0` means success; exit code `1` is recorded where it is the expected “no match” or “not tracked” result.

| Command or check | Exit | Observed result |
|---|---:|---|
| `pwd; git rev-parse --show-toplevel` | 0 | `/workspace/pizzabi` |
| `git branch --show-current` | 0 | `ui-ux-changes` |
| `git rev-parse HEAD` | 0 | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| `git status --porcelain=v1 --untracked-files=all` | 0 | Eight untracked documentation files before this report |
| `git diff --name-only` | 0 | Empty |
| `git diff --cached --name-only` | 0 | Empty |
| `wc -l docs/UD05_OWNER_APPROVAL_REVIEW.md` | 0 | `551` |
| `sha256sum docs/UD05_OWNER_APPROVAL_REVIEW.md` | 0 | `f11cb50f...f5f8cd` |
| `git ls-files --error-unmatch docs/UD05_OWNER_APPROVAL_REVIEW.md` | 1 | Not tracked |
| `git check-ignore -v docs/UD05_OWNER_APPROVAL_REVIEW.md` | 1 | Not ignored |
| Python heading and section check | 0 | One H1, ten H2, 22 H3, nine required sections |
| Python question-field check | 0 | All 8 questions have 9/9 fields |
| Python table check | 0 | 10 table groups, 0 inconsistent pipe counts |
| Python document-reference check | 0 | 7/7 cited source-document paths exist; the separately reported backlog path is intentionally absent |
| Python section-citation check | 0 | 158 document-scoped citations, 0 missing headings |
| `git log --all --name-only --pretty=format: -- rust/crates/pizzora-db/migrations > /tmp/opencode/ud05verify/hist.txt; grep -E '/001[2-9]_' /tmp/opencode/ud05verify/hist.txt` | 1 | No `0012`–`0019` file found |
| `find docs -maxdepth 2 -type f \( -iname '*backlog*' -o -iname '*improvement*' \)` | 0 | No matching file |
| `sha256sum` on the seven source documents | 0 | Matches the values in §6.1 |
| `sha256sum` / `sha384sum` on nightly V4 and UI V4 | 0 | Matches the values in §7.2 and §8.1 |
| `git show origin/nightly:rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql > /tmp/opencode/ud05verify/nightly_v4.sql; sha256sum /tmp/opencode/ud05verify/nightly_v4.sql` | 0 | `cf787c71...9149ec1` |

After the final write, the new report was checked with `wc -l`, `sha256sum`, heading and table checks, referenced-file checks, decision-status scans, `git status --porcelain=v1 --untracked-files=all`, `git diff --name-only`, and `git diff --cached --name-only`. Pre-existing document hashes were compared before and after to confirm that only the new report appeared and no existing document was modified. The report's own final line count and SHA-256 are reported in the completion output, because embedding them in the file would change the hash.

## 11. Limitations and non-authorization

- Repository and document verification cannot prove live database history, applied Railway configuration, pre-deploy execution, image digests, backups, or restores.
- Deployment records were not re-queried from GitHub or Railway; their facts are verified only as source-document claims and static Git-tree facts.
- “Empty catalog at V12 time” is not proven for a populated Flyway production database; the count-only preflight described in §7.4 is still required.
- The environment-ID conflict in §6.3 is unresolved in the source documents and must be corrected before evidence collection.
- All review and source documents are untracked; their hashes are working-tree hashes, not commit-backed identities.
- No database was connected to, no secret was accessed, no migration was created or run, no application, test, CI, Docker, Railway, or migration file was changed, and no Git staging, commit, push, merge, rebase, cherry-pick, reset, clean, or branch switch was performed.

**Verification conclusion:** the review package is structurally complete, its identity claims are accurate, its eight recommendations reconcile to the cited sources, and it does not infer approval. It is not error-free: the environment-ID conflict and the incomplete V12 starting-state analysis must be corrected or explicitly qualified before the owner relies on those supporting sections. UD-05 remains pending owner approval; UD-06 remains unresolved pending owner/DBA evidence.
