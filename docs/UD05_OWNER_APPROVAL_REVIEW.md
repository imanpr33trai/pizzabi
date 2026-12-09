# UD-05 — Owner Approval Review Package

| Field | Value |
|---|---|
| Document type | Read-only decision brief; not an implementation plan |
| Review date | 2026-11-29 |
| Baseline | `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Review verdict | `UD-05 DESIGN READY FOR OWNER REVIEW — OWNER APPROVAL REQUIRED` |
| UD-05 status | `RECOMMENDED — OWNER APPROVAL REQUIRED`; not approved and not implemented |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Overall decision-record status | `PENDING OWNER REVIEW` |
| Database access | None |
| Migration, code, deployment, or Git mutation | None |

> This package explains the pending UD-05 decision. It does not approve the design, create migration SQL, modify the migrator, change any database, or authorize any implementation or operational action. Source conclusions are preserved; where source documents use different process verdicts for related facts, both are stated.

## Source basis

All seven required source documents exist and were read before this package was written.

| Source document | Sections used as authority in this brief |
|---|---|
| `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` | §1 Executive decision; §2 Migration lineage; §3 Canonical sequence; §4 Conflict matrix; §5 Proposed corrections; §6 Reconciliation matrix; §8 Inventory; §11 Unresolved owner evidence; §13 Authorization boundary |
| `docs/OWNER_ARCHITECTURE_DECISIONS.md` | §1 Decision summary; §2 Evidence limitations; §3 UD-01; §4 UD-02; §5 UD-03; §7 UD-05; §8 UD-06; §16 Dependency matrix; §18 Owner approval checklist; §19 Final owner-review position |
| `docs/UD06_MIGRATION_HISTORY_AUDIT.md` | §1 Executive summary; §3 Evidence method; §6 Conflict analysis; §7 Environment inventory; §8 Classification; §9 Findings; §10 Decision impact; §11 Read-only evidence request |
| `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` | §2 Evidence ladder; §3 Configuration inventory; §4 Deployment timeline; §5 Payload; §6 Execution-path analysis; §7 UI exposure; §8 Gaps; §9 Findings and verdict |
| `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` | §1 Purpose; §2 Safety rules; §3 Environment register; §4 Evidence set A; §5 Evidence set B; §6 Evidence set C; §7 Evidence set D; §8 Evidence set E; §9 Submission |
| `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` | §6 Canonical builder decision; §6.2 Recommendation; §6.3 Current UD-03 scope and deferred inventory redesign |
| `docs/BRANCH_INTEGRATION_AUDIT.md` | §5.2 Semantic conflicts; §5.3 Database migration incompatibility |

---

## Section A — Executive decision summary

### What UD-05 is deciding

UD-05 decides whether the owner accepts the finalized **proposed SQLx migration sequence** for combining the UI branch with nightly. The decision covers:

- preservation of the historical `0001`–`0003` set and nightly `0004_custom_pizza_builder.sql`;
- reissue of UI V4–V11 as corrected `0012`–`0019`;
- retirement of versions `0005`–`0011`;
- correction of the conflicting UI `cart_items.cheese_id` and `cart_items.sauce_id` DDL;
- use of non-identity product overlays instead of competing `cheeses`, `sauces`, and `standard_toppings` identities; and
- acceptance of database-specific reconciliation profiles rather than automatic history repair.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §1, §3, §5, §6; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §7.

### Why owner approval is required

The design changes how SQLx versions are assigned and how canonical ingredient identity is represented. SQLx treats applied version number, description, checksum, and success flag as authoritative history. Two different files cannot both own version `4`, and renumbering an already-applied UI migration does not make its history disappear. The proposal also changes whether product-specific cheese, sauce, and topping rows are identities or overlays, which affects the preserved UD-03 catalog scope.

The source documents classify UD-05 as `RECOMMENDED — OWNER APPROVAL REQUIRED`, not as approved. The design is implementation-ready as a specification but is explicitly unapproved and unimplemented.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §1, §3.3–3.4, §13; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §1, §7; `docs/BRANCH_INTEGRATION_AUDIT.md`, §5.2–5.3.

### What repository evidence establishes

- Flyway V1–V3 and SQLx `0001`–`0003` are byte-identical.
- Nightly and `origin/main` carry `0004_custom_pizza_builder.sql`; the UI branch carries the conflicting `0004_product_toppings.sql`.
- SQLx stores SHA-384 checksums of file bytes; the migrator rejects failed rows, checksum mismatches, and unknown applied versions.
- UI `0009_cart_modifier_columns.sql` adds `cart_items.cheese_id` and `cart_items.sauce_id` with foreign keys to `cheeses` and `sauces`, while nightly V4 already defines those columns with foreign keys to `cheese_options` and `sauce_options`.
- No `0012`–`0019` migration file exists in the working tree or anywhere in reviewed Git history.
- Repository evidence confirms UI V4–V11 in local disposable Phase 8 QA databases only.
- Railway deployment records cover `bubbly-peace / production` from 2026-11-15 through 2026-11-20. The latest record is `7939680981`, deploying `415c17b`, whose tree contains nightly V4. No deployed SHA contains UI V4–V11.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §2; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §1, §5–§8; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §4–§7.

### What remains unknown

The owner-held database evidence needed for UD-06 has not been supplied. Repository and deployment records do not establish:

- whether the live Railway configuration matched `.railway/railway.ts`;
- whether any pre-deploy migration command executed;
- whether it exited successfully;
- which `_sqlx_migrations` or `flyway_schema_history` rows exist in shared databases;
- whether any shared database has UI V4–V11, nightly V4, mixed, manually edited, or restored history; or
- whether railway staging, backups, restored copies, or non-Railway production databases exist and what lineage they carry.

Source: `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §1, §8, §11; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §2, §6, §8; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §1, §3–§9.

### Why approval does not authorize implementation

An owner decision on UD-05 would accept or reject the design. It would not, by itself, authorize creating files, editing `migrator.rs`, provisioning staging, connecting to a database, running a migration, repairing history, changing production, deploying an image, cutting over from Ktor, or releasing Android. Each action needs its own explicit authorization and validation.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §12–§13; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §18–§19; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §9.5; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §9.5.

### Current verdict

`UD-05 DESIGN READY FOR OWNER REVIEW — OWNER APPROVAL REQUIRED`

UD-06 remains `UNRESOLVED — MORE EVIDENCE REQUIRED`. Its companion process verdicts are `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` in the audit and `UD-06 READY FOR OWNER EVIDENCE COLLECTION` in the Railway provenance report. These are process states; none resolves UD-06 or approves UD-05.

---

## Section B — Current decision status

| Decision | Current status | Evidence | Owner action |
|---|---|---|---|
| UD-02 — half-and-half pricing precedence | `UNRESOLVED — MORE EVIDENCE REQUIRED`; not approved. Option C (explicit policy discriminator, nightly arithmetic as legacy default, UI fixed surcharge only by approved config) is the design recommendation. | Nightly uses max-delta/split-sauce arithmetic; UI uses fixed surcharge and averaged halves. No product/finance approval or combined vectors were found. Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §1, §4. | Select A/B/C/D; approve surcharge, sauce-splitting, zero-credit, and historical repricing policy; supply combined vectors. Do not treat this review as selection or approval. |
| UD-03 — global catalog scope and deferred inventory redesign | Overall `UNRESOLVED — MORE EVIDENCE REQUIRED`; the current scope direction is `DECIDED — EVIDENCE SUPPORTED`; not fully approved. Nightly global catalog and FKs are preserved for current integration; full inventory and recipe redesign is deferred to the Ktor-to-Rust migration. | Nightly owns `cheese_options`, `sauce_options`, `cheese_recipes`, `sauce_recipes`, and canonical `cart_items` FKs. UI mapping coverage, product-specific price/availability representation, recipe preservation, current inventory behavior, and data/API compatibility remain unresolved. Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §1, §5; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, §6.2–6.3. | Confirm the recorded scope direction; review mapping evidence; approve or explicitly defer the remaining technical details. Do not infer approval of the overall decision from the scope direction. |
| UD-05 — migration sequence design | `RECOMMENDED — OWNER APPROVAL REQUIRED`; final design ready for owner review; not approved and not implemented. | `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` fixes the sequence, conflicts, overlays, target inventory, profiles, and rejection rules. `docs/OWNER_ARCHITECTURE_DECISIONS.md` §7 preserves the same status and lists UD-03 and UD-06 as gates. | Approve, reject, or defer the design in Section I. Approval must be explicit and separate from implementation authorization. |
| UD-06 — applied migration history and Railway provenance | `UNRESOLVED — MORE EVIDENCE REQUIRED`; not approved. Companion verdicts: `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` and `UD-06 READY FOR OWNER EVIDENCE COLLECTION`. | UI V4–V11 are confirmed only in local disposable databases. No shared-environment history rows exist in repository evidence. Thirteen production deployment records establish deployments, not migration execution, success, history rows, or schema. Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §1, §8; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §1, §8, §10; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §2, §4, §6, §9. | Name the evidence provider, authorize separate read-only collection, and return the signed evidence package for every non-local environment. Do not infer a resolved status from repository-only findings. |
| UD-01 — unified builder architecture | `RECOMMENDED — OWNER APPROVAL REQUIRED`; still pending and not approved. Option C, layered unified builder, is recommended in principle. | Nightly owns a complete Rust builder with consumed UniFFI symbols; UI replaces it with product-scoped modifier logic. No combined corpus, exact integrated proof, precedence contract, or approved symbol set exists. Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §1, §3; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, §6.1–6.2. | Approve or reject Option C in principle and confirm Rust core/API authority after UD-02, UD-03 technical details, UD-04, and UD-10 are answered. |

No decision in this table has been upgraded by this review package.

---

## Section C — Proposed migration sequence for approval

> **Proposed target sequence only.** This sequence is neither implemented nor approved. No `0012`–`0019` migration file has been created, and no database has been migrated. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §1, §3.1, §13.

| Version | Proposed responsibility |
|---|---|
| 0001–0003 | Historical migrations; immutable |
| 0004 | Canonical nightly custom pizza builder migration; immutable |
| 0012 | Product toppings |
| 0013 | Product cheeses |
| 0014 | Product sauces |
| 0015 | Product standard toppings |
| 0016 | Half-and-half configurations |
| 0017 | Cart modifier columns |
| 0018 | Order modifier columns |
| 0019 | Modifier indexes |
| 0020+ | Future migrations |

The proposed file identities are:

| Version | Proposed file name | Origin and content action |
|---|---|---|
| 0001 | `0001_core_schema.sql` | Shared; unchanged |
| 0002 | `0002_seed_rbac_and_settings.sql` | Shared; unchanged |
| 0003 | `0003_hot_path_indexes.sql` | Shared; unchanged |
| 0004 | `0004_custom_pizza_builder.sql` | Nightly; unchanged and canonical |
| 0012 | `0012_product_toppings.sql` | UI V4; rename only in the proposal |
| 0013 | `0013_product_cheeses.sql` | UI V5; redesign as a non-identity overlay |
| 0014 | `0014_product_sauces.sql` | UI V6; redesign as a non-identity overlay |
| 0015 | `0015_product_standard_toppings.sql` | UI V7; redesign as a non-identity overlay |
| 0016 | `0016_half_and_half_configs.sql` | UI V8; rename plus dependency/validation comments |
| 0017 | `0017_cart_modifier_columns.sql` | UI V9; correct duplicate cheese/sauce DDL |
| 0018 | `0018_order_modifier_columns.sql` | UI V10; rename plus canonical-ID documentation |
| 0019 | `0019_modifier_indexes.sql` | UI V11; rename three overlay indexes |

Versions `0005`–`0011` are retired in the proposed sequence. They are deliberately absent and must never be reassigned to another migration. Any future `0012_worker_lease_fencing.sql` proposal must move to `0020` or later if approved, because V12–V19 are reserved for the UI reissue.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §2.1, §3.1, §4.3.

### Why renumbering is not a repair

- SQLx permits one applied row per numeric migration version.
- A nightly V4 database has version `4` with the nightly checksum; embedding UI `0004_product_toppings.sql` at version `4` produces a checksum mismatch.
- A UI V4–V11 database has version `4` with the UI checksum; embedding nightly V4 produces a checksum mismatch. Reissuing the UI files as `0012`–`0019` leaves the already-applied `0005`–`0011` rows as unknown versions.
- The design forbids deleting, reordering, or re-checksumming migration-history rows and forbids editing historical SQL.
- Any database with UI V4–V11 history, mixed history, failed rows, unknown versions, manual DDL, or unidentified lineage requires a database-specific DBA reconciliation plan.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §3.3–3.4, §6, §6.1, §7.1; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §6.2, §6.5, §10.3.

### Decisive source hashes

The final design contains the full SHA-256 and SHA-384 inventory. The version collision is defined by these exact values:

| Migration | File SHA-256 | SQLx SHA-384 |
|---|---|---|
| Nightly V4 `0004_custom_pizza_builder.sql` | `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | `614ce24c4a033998c4feba7928230047f7e66bcd0924667d0311b9003e1170d6c60bebf00ab394e8adbb8bb459e25557` |
| UI V4 `0004_product_toppings.sql` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | `db6a990ccd42494e94508d1304b3d2728cbabd19c1f457475b58921994fc21dc9a1388770e2f6704fe080ce94d4eba61` |

Shared historical SHA-256 values are V1 `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9`, V2 `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c`, and V3 `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a`. The Flyway CRC-32 pins are `-1549990012`, `-1701246598`, and `-1177665950`.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §2.1; `docs/BRANCH_INTEGRATION_AUDIT.md`, §5.3.

---

## Section D — Canonical schema decisions

The following is the proposed canonical schema model in the final UD-05 design. It is an owner-review position, not a statement that the schema has been implemented.

1. **Nightly V4 remains the canonical custom pizza builder migration.** `0004_custom_pizza_builder.sql` is the only V4 on `origin/main`, `origin/nightly`, the reviewed integration branch, and the latest inspected production deployment commit. It is immutable in the design.

2. **Global `cheese_options` and `sauce_options` remain canonical option identities.** The public selection identity for cheese and sauce remains the global option ID. UI product-scoped `cheeses` and `sauces` are not imported as competing authorities.

3. **`cheese_recipes` and `sauce_recipes` remain the canonical recipe structures.** The design preserves existing nightly recipe relationships and does not claim recipe-versioning parity.

4. **Existing `cart_items.cheese_id` and `cart_items.sauce_id` relationships remain authoritative.** Nightly V4's foreign keys to `cheese_options.id` and `sauce_options.id` are preserved. Corrected V17 must not add or retarget those columns.

5. **Product-specific UI functionality should use overlays that reference canonical identities.** Proposed `product_cheeses`, `product_sauces`, and `product_standard_toppings` tables carry product-specific availability, price, default, sort, and active metadata. Their references are to `cheese_options.id`, `sauce_options.id`, and `toppings.id`. Overlay row IDs are internal keys and are not ingredient identities.

6. **Full inventory and recipe redesign is deferred to the Ktor-to-Rust migration.** The deferred workstream includes ingredient identity/catalog administration, product-specific configuration, recipe ownership/versioning, stock and purchasing, consumption and deductions, transactional deductions, duplicate order processing, reconciliation/rollback, parity, and staging validation. None of those capabilities is assumed to be implemented or proven.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §3.2, §4.1–4.3, §5.2–5.4, §8; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §5, §17.1; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, §6.2–6.3.

### Removal of duplicate cheese/sauce identity columns

UI V9 adds `cart_items.cheese_id ... REFERENCES cheeses(id)` and `cart_items.sauce_id ... REFERENCES sauces(id)`. Nightly V4 already creates the same column names with foreign keys to `cheese_options` and `sauce_options`. The design therefore removes both UI V9 `ADD COLUMN` statements from corrected V17 and keeps only the additive UI modifier columns:

- `standard_topping_ids`
- `half_and_half_config_id`
- `half_and_half_left_topping_ids`
- `half_and_half_right_topping_ids`

This correction prevents duplicate columns on a nightly-upgrade database and prevents two catalog authorities for the same cart fields. The nightly relationships must be preserved because they are tied to the owner's recorded UD-03 scope, existing recipes, seeded global options, and already-deployed V4 payload.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §4.2, §5.6; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §1, §6.3; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §5, §7.

### Source note on expected counts

`docs/UD06_OWNER_EVIDENCE_PACKAGE.md` §5.4 describes `57` as a provisional combined table count. `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` §8 later decomposes the same proposed target into 46 baseline tables, six nightly V4 tables, and five overlay tables, totaling 57, with 25 expected indexes. This review uses the final decomposition as the proposed target expectation. It does not claim that any real database currently has that schema.

---

## Section E — Explicit owner approval questions

No answer below is marked approved. Each question remains open.

### UD05-01 — Migration numbering

**Question.** Should the owner approve the proposed sequence `0001`–`0004`, `0012`–`0019`, with future migrations starting at `0020`, and with versions `0005`–`0011` retired?

**Choices.** Approve the sequence; reject it and require a new design; or defer pending UD-03/UD-06 evidence.

**Proposed recommendation from the design.** Approve Option A with mandatory corrections as the target design, subject to the stated evidence gates and separate implementation authorization.

**Supporting evidence.** The final design fixes the exact file set and explains the V4 version collision, SQLx version uniqueness, and checksum behavior. The branch audit recommends preserving nightly V4 and renumbering UI V4–V11. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §1, §3; `docs/BRANCH_INTEGRATION_AUDIT.md`, §5.2–5.3.

**What remains uncertain.** No shared-database applied history has been attested; UD-03 mapping and overlay details are incomplete; no future implementation has been authorized.

**Consequence of approving.** The owner accepts the proposed target sequence as the basis for later implementation planning. No file, migrator, database, or deployment change is authorized by the approval alone.

**Consequence of rejecting.** Conflicting V4 versions remain unresolved; integration phases that depend on one SQLx lineage remain blocked, and a new design would be required.

**Consequence of deferring.** Deferral preserves the current design without authorizing an alternative and leaves the implementation gate closed.

**Blocks implementation?** Yes. An explicit sequence decision is required before implementation planning can freeze.

---

### UD05-02 — Canonical V4

**Question.** Should nightly `0004_custom_pizza_builder.sql` remain the immutable canonical V4 migration?

**Choices.** Approve nightly V4 immutability; reject it and require a new V4 strategy; or defer.

**Proposed recommendation from the design.** Yes. Nightly V4 remains unchanged and canonical.

**Supporting evidence.** Nightly V4 is present on the integration base and in production deployment `7939680981` for `415c17b`; its file SHA-256 is `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` and SQLx SHA-384 is `614ce24c4a033998c4feba7928230047f7e66bcd0924667d0311b9003e1170d6c60bebf00ab394e8adbb8bb459e25557`. It owns the global catalog, recipes, product defaults, and canonical cart FKs. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §2.1, §3.2; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §4–§5.

**What remains uncertain.** Deployment records do not prove that the nightly V4 pre-deploy ran or that any database recorded V4. The database-side lineage remains owner evidence.

**Consequence of approving.** The nightly V4 checksum and objects are protected; future work must add later versions rather than rewrite V4. This does not prove that V4 was applied to any real database.

**Consequence of rejecting.** Any alternative breaks the deployed automated-path payload assumption and requires a new evidence and migration package.

**Consequence of deferring.** Deferral leaves the design unapproved and the V4 decision unresolved.

**Blocks implementation?** Yes. The canonical V4 decision is part of the sequence decision.

---

### UD05-03 — Modifier identity model

**Question.** Should product-specific cheese/sauce functionality use overlays referencing global canonical option IDs rather than separate competing identity tables?

**Choices.** Approve the overlay model; reject and require a new identity/recipe design; or defer pending mapping evidence.

**Proposed recommendation from the design.** Yes. Use `product_cheeses` and `product_sauces` overlays keyed to `cheese_options.id` and `sauce_options.id`; do not create `cheeses` or `sauces` identity tables. Apply the same non-identity principle to standard toppings through `product_standard_toppings` keyed to `toppings.id`.

**Supporting evidence.** The owner's recorded UD-03 scope preserves nightly global catalog, recipes, and cart FKs. The final design identifies UI `cheeses`, `sauces`, and `standard_toppings` as competing identities and replaces them with overlays. Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §5; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, §6.2–6.3; `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §4.2, §5.2–5.4.

**What remains uncertain.** Mapping coverage, product-specific price/availability representation, row-level seed values, recipe preservation, data/API compatibility, and current inventory-consumption behavior remain unresolved.

**Consequence of approving.** The owner accepts the non-identity representation as the design direction. It does not establish that every UI modifier can be mapped or that application behavior is resolved.

**Consequence of rejecting.** Rejection returns competing ingredient identity and recipe redesign to current scope and requires a new migration package.

**Consequence of deferring.** Deferral leaves V13–V15 and V17 unready.

**Blocks implementation?** Yes. This is an explicit gate in the final design and owner decision record.

---

### UD05-04 — Product/topping seeding

**Question.** The design identifies a significant V12 cross-product seeding behavior. Should that behavior be approved as designed, revised before implementation, or deferred?

**Choices.** Approved as designed, subject to documented constraints; revised before implementation; or deferred until the relevant product availability and mapping policy is decided.

**Observed risk.** Proposed V12 retains the UI V4 seed `INSERT ... SELECT p.id, t.id, 0 FROM products p CROSS JOIN toppings t`. On a fresh or Flyway-adopted database, the catalog tables are empty at migration time, so it inserts zero rows. On a populated nightly-upgrade database, it can insert every product/topping pair. That is a product availability policy decision, not merely a rename.

**Proposed recommendation from the design.** The design does not approve a final seed policy. It retains the seed byte-for-byte in the proposed rename and flags it for explicit UD-03 availability-policy review and approval before implementation. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §5.1, §8, §11; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §5.

**Supporting evidence.** Nightly V4 separately owns `product_included_toppings`; UI V4 `product_toppings` represents availability. The design states these meanings differ and must not be silently merged.

**What remains uncertain.** Required product/topping availability coverage, row-level result on each starting profile, and the authority for product availability policy.

**Consequence of approving.** The owner accepts cross-product insertion on populated databases and must record constraints that make that behavior acceptable.

**Consequence of rejecting and revising.** V12 content and checksum may need to change before implementation.

**Consequence of deferring.** Deferral requires an explicit statement that no implementation may occur until the mapping/availability policy is decided.

**Blocks implementation?** Yes. The final design requires UD-03 review and explicit approval of the row-level seed policy before implementation.

---

### UD05-05 — Pricing and precedence

**Question.** Should the unresolved V13–V15 questions be resolved before migration implementation, or explicitly deferred to a later application-design decision?

**Choices.** Resolve the questions before migration implementation; explicitly defer application behavior to a later design decision; or reject the current V13–V15 model and require a revised design.

**Unresolved questions presented by the design.**

- Which row-level overlay seeds are required per product.
- Which price value wins when UI `extra_price_paise` overlaps nightly `cheese_options.extra_price_paise`, `extra_cheese_price_paise`, `sauce_options.extra_price_paise`, or `extra_sauce_price_paise`.
- How `product_standard_toppings.is_default` interacts with nightly `product_included_toppings` and `removed_included_topping_ids`.
- How product-specific availability and price metadata are represented without changing canonical identity.
- Which product-specific behaviors are unsupported and must be documented as deferred capabilities.

**Proposed recommendation from the design.** No DDL may silently choose a precedence rule. The design defers UI-versus-nightly pricing and inclusion precedence to owner-approved application decisions and identifies UD-02, UD-03, and UD-04 as unresolved gates. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §4.4, §5.2–5.4, §11; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §4–§5, §7.

**Supporting evidence.** Nightly and UI encode different pricing and entitlement models. The final design preserves canonical IDs and records overlay metadata but does not settle application precedence.

**What remains uncertain.** Product/finance approval, combined vectors, mapping inventory, recipe preservation, and data/API compatibility.

**Consequence of approving resolution before implementation.** A future implementation plan can encode approved values and precedence without inventing hidden behavior; checksums and SQL content must reflect those decisions.

**Consequence of rejecting the current model.** A revised V13–V15 design is required before implementation.

**Consequence of deferring.** The owner must explicitly accept that V13–V15 implementation remains unready, or that implementation is limited to schema that does not encode a precedence choice. UD-03, UD-06, and separate implementation authorization still remain.

**Blocks implementation?** Yes for row-level seeding and any DDL that encodes precedence. Application-only behavior may be deferred only if the owner explicitly accepts the deferral and confirms the schema does not decide the policy.

---

### UD05-06 — Half-and-half behavior

**Question.** How should the owner treat the unresolved difference between UI named half-and-half configurations and nightly placement/right-side behavior?

**Choices.** Resolve precedence before implementation; keep the named-config table as an additive overlay and explicitly defer behavior; or require a revised schema/application design.

**Considerations presented by the sources.**

- UI `half_and_half_configs` stores named presets, left/right topping ID arrays, and a fixed surcharge.
- Nightly stores `is_half_and_half`, `right_*` fields, placement on `cart_item_toppings`, and size-rule flags.
- The design keeps the config table, adds JSONB array checks and validation comments, and does not alter nightly half-and-half fields.
- Application-side validation is required because JSONB array elements cannot be enforced as foreign keys in PostgreSQL.
- UD-02 pricing precedence remains unresolved.

**Proposed recommendation from the design.** The schema treatment is additive and preserved, but no final named-versus-placement behavior or pricing precedence is chosen. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §4.4, §5.5; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §4; `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`, §7.1.

**Supporting evidence.** Nightly V4 owns placement-level topping and right-side fields; UI V8 owns named preset arrays and a fixed surcharge. The final design explicitly leaves their precedence unresolved and prohibits silently modifying nightly fields.

**What remains uncertain.** Whether UI fixed surcharge, nightly max-delta/split-sauce arithmetic, or an approved discriminator is canonical; how left/right topping subsets are validated; and how historical quotes or orders are treated.

**Consequence of approving resolution now.** A later implementation can design one evaluator and combined vectors against an approved policy.

**Consequence of rejecting the additive model.** A revised V16 schema/application design is required before implementation.

**Consequence of deferring.** The named-config table may remain additive only. Deferral must not be represented as a decision that the two models have equivalent behavior.

**Blocks implementation?** Conditional. It blocks any implementation that encodes precedence or pricing behavior; schema-only work may proceed only if the owner explicitly defers semantics and all other gates close.

---

### UD05-07 — Database reconciliation policy

**Question.** Does the owner acknowledge that different database histories require different reconciliation paths?

**Choices.** Acknowledge and approve the profile policy; reject it and require a new reconciliation policy; or defer.

**Profiles for acknowledgment.**

- Fresh Rust-owned database.
- Valid Flyway V1–V3 adoption.
- Nightly V4 upgrade.
- UI V4–V11 history.
- Mixed, failed, unknown, or manually modified migration history.

**Proposed recommendation from the design.** Accept the profile matrix. Treat the first three as safe starting profiles only when their preflight checks pass. Treat local disposable UI V4–V11 databases as historical artifacts to archive and dispose or quarantine, never as history to rewrite. Treat the last two categories as hard stops requiring database-specific DBA plans. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §6, §6.1, §9; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §6.5, §8, §10.3.

**Supporting evidence.** The migrator rejects checksum mismatches, unknown versions, failed rows, invalid Flyway history, and non-empty untracked databases. Renumbering does not make an applied UI lineage disappear.

**What remains uncertain.** The actual profile of every shared database; whether any environment is disposable; backup and restore lineage; and whether history was manually edited.

**Consequence of approving.** Future planning can use per-profile paths and explicit stop conditions. It does not authorize a run against any profile.

**Consequence of rejecting.** A new reconciliation policy would be required; accepting mixed or applied UI history through automatic renumbering is not an evidenced alternative.

**Consequence of deferring.** No safe rule exists for treating discovered histories, and any implementation remains blocked.

**Blocks implementation?** Yes. Shared-environment work cannot be authorized without accepted profiles and matching evidence.

**Explicit limitation.** Databases with UI V4–V11 history and databases with mixed, failed, unknown, or manually modified history cannot be repaired through automatic migration renumbering.

---

### UD05-08 — UD-06 evidence dependency

**Question.** Does the owner acknowledge that UD-06 remains unresolved and that owner/DBA evidence is required before any shared-environment migration authorization?

**Choices.** Acknowledge and assign evidence collection; reject the dependency and supply an alternative evidence basis; or defer.

**Proposed recommendation from the design.** Yes. Require a named owner/DBA, a separate read-only authorization, and a signed evidence package for every non-local environment, including railway staging, `bubbly-peace` production, a fresh production database if provisioned, backups, restored copies, and other shared or owner-operated databases. Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §11; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §8, §11; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §11; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §8–§9; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §1–§9.

**Supporting evidence.** Repository evidence identifies only local Phase 8 QA databases with applied UI V4–V11 history. No `_sqlx_migrations` or `flyway_schema_history` output exists for shared databases. Railway deployment records do not contain pre-deploy logs, database identifiers, exit codes, or history rows.

**What remains uncertain.** Every shared-database fact listed in Section F of this brief.

**Consequence of approving and acknowledging.** A separate read-only evidence collection can be scoped and routed. UD-06 may then move toward resolution under the audit criteria; this still does not approve UD-05.

**Consequence of rejecting.** Rejection without equivalent evidence would leave an unquantified risk of checksum mismatch, duplicate-column DDL, or mixed lineage and would require a new evidence basis.

**Consequence of deferring.** UD-05 remains blocked until the evidence dependency is accepted and satisfied.

**Blocks implementation?** Yes. Shared-environment implementation is blocked until UD-06 evidence is complete and reconciled.

---

## Section F — UD-06 outstanding evidence

### Evidence ladder

The Railway provenance report defines evidence levels L0 through L6. This review preserves the distinction between them. Source: `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §2.2, §6.2.

| Level | What it means | Current evidence status | Owner/DBA artifact needed |
|---|---|---|---|
| L0 — configuration exists in Git | Exact-SHA migration and Railway configuration files were inspected | Verified. `.railway/railway.ts` defines the Rust `--migrate-only` pre-deploy and disables startup migrations; the same hash appears on the reviewed main, nightly, UI, and integration refs. | None for L0; preserve exact SHA. |
| L1 — configuration was applied to the Railway service | Live service configuration matches the repository file | Unknown. Configuration-as-code is intent, not a service record. | `railway config plan` output, `railway config apply` output, dashboard export/screenshot with secrets redacted, or a written statement that it was never applied. |
| L2 — a deployment occurred | A deployment record exists with SHA and timestamp | Verified for the documented path. Thirteen `bubbly-peace / production` records exist from 2026-11-15 through 2026-11-20; latest is `7939680981` for `415c17b`. No record after UI V4–V11 were added; no staging deployment record. | Service-level deploy IDs and names for each record; confirmation of any CLI or manual deployment. |
| L3 — migration command executed | Build/pre-deploy log shows command and target | Unknown. Deployment records contain no command, target, or log. | Railway build/pre-deploy log with exact command and target. |
| L4 — command succeeded | Command exit code `0` appears in a log | Indirect only. A deployment `success` status is not command-level proof. | Exit code and log line for each relevant pre-deploy. |
| L5 — migration history rows were written | `_sqlx_migrations` and/or `flyway_schema_history` output exists | Unknown for every shared database. No such artifact is in the repository. | Raw read-only history-query output with version, description, script, checksum, success, and installed time. |
| L6 — resulting schema matches a named lineage | History rows plus schema discriminators and cart FKs agree | Unknown. Counts and object presence alone are not lineage proof. | Lineage-object queries, decisive `cart_items` foreign-key definitions, modifier-column inventory, and table/index inventory. |

**Preserved conclusion.** Railway deployment records do not prove that the migration command executed successfully, do not prove that a pre-deploy was configured on the live service, and do not prove that a particular database schema or migration lineage exists. A `success` deployment is compatible with no pre-deploy, a worker deployment with no pre-deploy, an unexecuted pre-deploy, or an executed pre-deploy whose output was not retained. Source: `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §2.1, §4.4, §6.3–6.4.

### Repository facts versus runtime unknowns

| Question | Repository/deployment evidence | Runtime status |
|---|---|---|
| Do nightly V4 and UI V4 differ? | Yes; different files and exact hashes | Not applicable |
| Did UI V4–V11 apply anywhere? | Committed QA evidence confirms three local disposable databases | No shared application is attested |
| Did nightly V4 apply anywhere? | Source and static deployment payload only | No database history evidence |
| Did shared staging apply either lineage? | Staging is documented but unattested | Unknown |
| Did production apply either lineage? | Repository expectation is Flyway V1–V3; latest deployment tree has nightly V4; no deployed SHA has UI V4–V11 | Unknown |
| Was a fresh Rust production database provisioned? | Phase 9 target only | No provisioned database evidenced |

Source: `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §8; `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §7–§8; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §4–§7.

### Specific owner/DBA evidence still needed

The owner/DBA should return the signed collection package in `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` under a separate read-only authorization. It must include:

- a complete environment register covering railway staging (`ENV-10`), `bubbly-peace` production (`ENV-11`), a fresh production database if one exists (`ENV-12`), CI ephemeral databases (`ENV-13`), backups (`ENV-14`), restored copies (`ENV-15`), and any other shared or owner-operated PostgreSQL (`ENV-16`), with explicit “none” answers where applicable;
- signed statements identifying which environments are disposable and which are protected, including confirmation that `pizzora_p8_check`, `pizzora_p8cli_fresh`, and `pizzora_p8cli_adopt` are local, disposable, and never shared;
- database identity output and history-table existence output for each environment;
- raw Flyway history output, with checksums compared to `-1549990012`, `-1701246598`, and `-1177665950`;
- raw SQLx history output, with checksums compared to the known V1–V4 and UI V4–V11 SHA-384 values in the source documents;
- schema discriminators for nightly and UI lineage objects;
- decisive `cart_items` foreign-key definitions to distinguish `cheese_options`/`sauce_options` from `cheeses`/`sauces`;
- `cart_items` modifier-column inventory and table/index inventory, with counts treated only as supporting evidence;
- signed attestation of migrations run outside Railway, UI V4–V11 application, manual DDL, history-table edits, `flyway repair` or checksum overrides, CLI deployments, UI-branch images pointed at shared databases, and restores from UI-lineage backups;
- Railway config-apply evidence, live pre-deploy command confirmation, service-level deploy records, image digests, build/pre-deploy logs with exit codes, and branch-tracking confirmation for `pizzabi` and `pizzabi-worker`;
- explicit statements about staging existence, any deployment outside the thirteen records, and any non-Railway VPS/Compose/systemd production stack; and
- backup and restore registers with source environment, creation time, storage identifier, checksum, restore target, operator, and history rows observed in restored copies.

Source: `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, §11; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §8; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §3–§9.

This request deliberately includes no passwords, raw credentials, connection strings, tokens, secret values, application rows, customer data, order data, or payment data. Redaction and read-only rules are specified in `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §2 and §7.5.

### Stop conditions

Evidence collection must stop and escalate if it finds:

- a UI V4–V11 row or unknown version in `_sqlx_migrations` in a shared database;
- a Flyway row outside V1–V3;
- both canonical and UI cheese/sauce foreign keys on `cart_items`;
- evidence of manual migration-history editing or repair;
- a backup or restored copy with unknown lineage; or
- an environment that cannot be named or inventoried.

Source: `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §8.3; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §9.3.

---

## Section G — Approval boundaries

Owner approval of the UD-05 design does **not** authorize any of the following. Each action requires its own appropriate authorization, scope, validation, and evidence.

- Creating migration SQL files.
- Modifying the Rust migrator.
- Changing database schemas.
- Connecting to production or staging databases.
- Running migrations.
- Repairing or rewriting migration history.
- Creating or modifying Railway environments.
- Changing deployment configuration.
- Changing production data.
- Performing Ktor-to-Rust production cutover.
- Retiring Ktor.
- Releasing the Android application.

Additional boundaries preserved from the source documents:

- no historical migration SQL may be edited;
- no `0012`–`0019` file may be created until a separate implementation authorization exists;
- no migration-history row may be deleted, reordered, or re-checksummed;
- no down-migration is proposed; rollback requires a verified snapshot and redeploy plan;
- no fresh staging database may be provisioned without owner authorization; and
- no production action is authorized by repository evidence, design approval, or staging success.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §6.1, §9.1, §10.2, §12–§13; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §18–§19; `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, §9.5; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §9.5.

---

## Section H — Recommended approval order

This is the recommendation recorded in the source documents, not an owner decision. Completing this review does not automatically authorize the next step.

1. Review the proposed UD-05 migration sequence.
2. Resolve or explicitly defer the outstanding schema and application-behavior questions.
3. Collect UD-06 owner/DBA evidence.
4. Reconcile the evidence against the proposed database profiles.
5. Obtain explicit UD-05 owner approval.
6. Only then prepare a separate implementation authorization and implementation plan.

Source: `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, §11–§13; `docs/OWNER_ARCHITECTURE_DECISIONS.md`, §16–§18; `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, §9.

---

## Section I — Owner decision record

The owner should complete one row for every UD05 approval question. All entries are intentionally blank.

| Decision ID | Decision: `APPROVE`, `REJECT`, or `DEFER` | Optional conditions | Owner confirmation | Date |
|---|---|---|---|---|
| UD05-01 — Migration numbering | ____________________ | ____________________ | ____________________ | __________ |
| UD05-02 — Canonical V4 | ____________________ | ____________________ | ____________________ | __________ |
| UD05-03 — Modifier identity model | ____________________ | ____________________ | ____________________ | __________ |
| UD05-04 — Product/topping seeding | ____________________ | ____________________ | ____________________ | __________ |
| UD05-05 — Pricing and precedence | ____________________ | ____________________ | ____________________ | __________ |
| UD05-06 — Half-and-half behavior | ____________________ | ____________________ | ____________________ | __________ |
| UD05-07 — Database reconciliation policy | ____________________ | ____________________ | ____________________ | __________ |
| UD05-08 — UD-06 evidence dependency | ____________________ | ____________________ | ____________________ | __________ |

Global confirmation placeholder:

| Item | Decision: `APPROVE`, `REJECT`, or `DEFER` | Conditions | Owner confirmation | Date |
|---|---|---|---|---|
| Separate authorization is still required for implementation, database access, deployment, cutover, Ktor retirement, and Android release | ____________________ | ____________________ | ____________________ | __________ |

Final overall status: `PENDING OWNER REVIEW`
