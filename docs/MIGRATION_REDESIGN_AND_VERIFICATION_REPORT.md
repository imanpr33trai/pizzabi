# PIZZORA — Database Migration Architecture Review, Redesign & Verification Report

| Field | Value |
|---|---|
| Document type | Read-only migration architecture review, redesign specification, and verification report |
| Date | 2026-12-01 |
| Baseline branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Nightly baseline | `origin/nightly` / `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Integration baseline | `integration/nightly-ui-ux-phased` / `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Production baseline | `origin/main` / `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` |
| Merge base | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |
| Authorized deliverable | This report only |
| Database access | None |
| Migration / DDL executed | None |
| Application, API, Rust, Kotlin, Android, CI, deployment, or workflow change | None |
| Commit, push, merge, rebase, or pull request | None |
| UD-05 status | `RECOMMENDED — OWNER APPROVAL REQUIRED`; not approved |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Design status | `PROPOSED — OWNER APPROVAL REQUIRED`; not implementation-ready |
| Overall verdict | `NIGHTLY LINEAGE PRESERVABLE — UI V4–V11 NOT MERGEABLE AS-IS — CORRECTED POST-V4 SEQUENCE PROPOSED — IMPLEMENTATION BLOCKED` |

> This report does not approve a migration design, create or edit migration SQL, change the migrator, connect to any database, inspect Railway or staging state, access secrets, modify application behavior, deploy, or commit. Every proposed file name and version below is a proposal. No historical migration was edited, renamed, renumbered, deleted, or replaced.

---

## Executive verdict

1. **Nightly is the canonical lineage.** `0001`–`0003` are byte-identical between Flyway and SQLx, and nightly `0004_custom_pizza_builder.sql` is the only V4 present on `origin/main`, `origin/nightly`, and the integration baseline. Those four migrations must remain immutable.
2. **The UI branch cannot be merged as-is.** UI `0004_product_toppings.sql` reuses SQLx version `4` with different bytes. UI V5–V7 create product-scoped `cheeses`, `sauces`, and `standard_toppings` identities that compete with nightly's global `cheese_options`, `sauce_options`, and `toppings`. UI V9 adds `cart_items.cheese_id` and `sauce_id` with foreign keys to the UI identities, while nightly V4 already owns those columns with foreign keys to the global catalogs.
3. **The existing V12–V19 proposal is directionally correct but not fully corrected.** It preserves nightly V4 and removes the worst V17 column defect, but it retains a non-deterministic cross-product seed, a duplicate standard-topping table, duplicate cart half-and-half arrays, and reuse of the `0012`–`0019` band.
4. **This report proposes a clean post-V4 boundary at `0020`–`0027`.** The redesign eliminates competing identity tables, consolidates standard-topping metadata into the nightly inclusion table (preferred path), removes duplicate cart cheese/sauce and half-and-half columns, keeps order history additive and FK-free, and preserves exactly 12 new indexes.
5. **Preferred result: 56 application tables and 25 indexes.** The 56-table count is 46 baseline + 6 nightly V4 + 4 new tables. If the owner rejects the preferred standard-topping consolidation, the fallback is 57 tables with a separate `product_standard_toppings` overlay.
6. **Implementation remains blocked.** UD-05 approval is absent; UD-06 shared-environment applied history is missing; UD-03 mapping/pricing evidence is incomplete; UD-04 topping precedence and UD-02 half-and-half pricing are unresolved; no database validation was executed.

---

# Part I — Detailed review (Sections 1–20)

## 1. Scope, authorization, and non-actions

### 1.1 Authorized scope

This review was limited to:

- reading repository migration files, Git objects, migrator source, CI definitions, runbooks, and existing architecture documents;
- verifying hashes, file inventories, version behavior, and static schema relationships;
- evaluating and redesigning the **future** migration sequence on paper;
- creating this single report.

### 1.2 Explicitly not authorized or performed

| Action | Status |
|---|---|
| Connecting to Railway, staging, production, CI, local, or backup PostgreSQL | Not performed |
| Reading secrets, credentials, connection strings, or environment values | Not performed |
| Executing `psql`, `pg_dump`, `pg_restore`, SQLx, Flyway, `--migrate-only`, or any DDL/DML | Not performed |
| Creating, editing, renaming, renumbering, deleting, or replacing a migration file | Not performed |
| Changing `migrator.rs`, `EXPECTED_TABLES`, indexes, tests, or application code | Not performed |
| Changing Rust, Kotlin, Android, API, DTO, UniFFI, or pricing behavior | Not performed |
| Implementing UI-010 or UI-011 | Not performed |
| Starting Phase 2, a backend port, or a cutover | Not performed |
| Changing CI, Railway, Compose, systemd, or deployment configuration | Not performed |
| Committing, pushing, merging, rebasing, resetting, or opening a PR | Not performed |
| Approving UD-05, resolving UD-06, or substituting for owner/DBA evidence | Not performed |

### 1.3 Evidence labels used in this report

| Label | Meaning |
|---|---|
| **Repository-verified** | Directly observed in the working tree or a Git object in this repository. |
| **Static design result** | Derived from migration text and schema relationships without executing SQL. |
| **Historical committed evidence** | A committed QA log or report recording an earlier local execution. It is not a new test result. |
| **Owner-held / unavailable** | External evidence that must come from the owner or DBA. It was not accessed. |
| **Not executed** | A validation step that was not run and is not claimed as passed. |

---

## 2. Repository and ref baseline

### 2.1 Verified refs

| Ref | Object ID | Role |
|---|---|---|
| `refs/heads/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | Current branch and feature source |
| `refs/remotes/origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | Same as local branch |
| `refs/remotes/origin/nightly` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Nightly canonical baseline |
| `refs/heads/integration/nightly-ui-ux-phased` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Integration baseline; same tree as nightly |
| `refs/remotes/origin/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` | Production-promotion baseline |
| `refs/heads/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` | Matches `origin/main` |
| Merge base (`origin/main`, `origin/ui-ux-changes`) | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` | V1–V3 only |

### 2.2 Migration locations and branch inventories

| Location / ref | Versions present | Observation |
|---|---|---|
| `backend/src/main/resources/db/migration/` on the UI branch | `V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, `V3__hot_path_indexes.sql` | Flyway V1–V3 only |
| `rust/crates/pizzora-db/migrations/` on the UI branch | `0001`–`0003` plus `0004_product_toppings.sql` through `0011_modifier_indexes.sql` | UI lineage |
| `rust/crates/pizzora-db/migrations/` on `origin/nightly` | `0001`–`0003` plus `0004_custom_pizza_builder.sql` | Nightly lineage |
| `rust/crates/pizzora-db/migrations/` on `origin/main` | Same as `origin/nightly` | Nightly V4 is the production-lineage V4 |
| `integration/nightly-ui-ux-phased` | Same as `origin/nightly` | Tree-equal to nightly |
| `rust/crates/pizzora-db/migrations/0012`–`0027` | Absent everywhere | No post-V4 unified migration exists |

**Repository-verified:** nightly `0004_custom_pizza_builder.sql` is absent from the UI branch working tree. It was inspected read-only through `git show origin/nightly:rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql`.

### 2.3 Working-tree state at review start

The working tree contained 13 untracked documentation files and no tracked modifications:

- `docs/BRANCH_INTEGRATION_AUDIT.md`
- `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`
- `docs/INTEGRATION_PHASE0_BASELINE.md`
- `docs/OWNER_ARCHITECTURE_DECISIONS.md`
- `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`
- `docs/UD05_OWNER_APPROVAL_REVIEW.md`
- `docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md`
- `docs/UD06_MIGRATION_HISTORY_AUDIT.md`
- `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`
- `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`
- `docs/UI_INTEGRATION_FEATURE_MATRIX.md`
- `docs/UI_INTEGRATION_FILE_OWNERSHIP.md`
- `docs/interactive/ui-architecture-review.html`

No migration, source, CI, or deployment file was modified.

---

## 3. Migration architecture as implemented

### 3.1 Two migration systems, one shared baseline

| System | Owner | Files | History table | Verification |
|---|---|---|---|---|
| Flyway | Legacy Ktor backend | `V1__core_schema.sql`–`V3__hot_path_indexes.sql` | `flyway_schema_history` | Pinned script names and CRC-32 values |
| SQLx | Rust backend | `0001_core_schema.sql`–current | `_sqlx_migrations` | Embedded migrator and SHA-384 checksums |

The Flyway V1–V3 files and SQLx `0001`–`0003` files are byte-identical. This is the only safe adoption bridge between the Ktor schema and the Rust migrator.

### 3.2 SQLx behavior that makes applied history decisive

| Mechanism | Implemented behavior |
|---|---|
| Migration embedding | `pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");` |
| Version / description | Derived from the numeric prefix and the remainder of the file name |
| Checksum | SHA-384 of the file bytes, stored in `_sqlx_migrations.checksum` |
| Version uniqueness | `_sqlx_migrations.version` is a primary key; one row per version |
| Failed row | `success = FALSE` causes a hard stop |
| Checksum mismatch | A stored checksum that differs from the embedded file causes `SqlxChecksumMismatch` |
| Unknown applied version | An applied version absent from the embedded set causes `UnsafeDatabaseState` with manual DBA intervention required |
| Advisory lock | `pg_advisory_lock(884210001)` held on one dedicated connection for the whole handoff |
| Handoff modes | `FreshBootstrap`, `ResumedSqlx`, `AdoptedExistingFlyway` |
| Flyway adoption | Accepts only V1–V3, exact script names, pinned CRC-32, no failed or duplicate rows |

### 3.3 Current invariant inventory

| Inventory | Current value | Source |
|---|---:|---|
| Baseline application tables after V1–V3 | 46 | `EXPECTED_BASELINE_TABLES`; V1 `CREATE TABLE` count |
| V3 hot-path indexes | 13 | `EXPECTED_V3_INDEXES`; V3 `CREATE INDEX` count |
| Nightly V4 tables | 6 | `pizza_size_rules`, `cheese_options`, `cheese_recipes`, `sauce_options`, `sauce_recipes`, `product_included_toppings` |
| UI Phase 8 tables | 5 | `product_toppings`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs` |
| Current UI expected tables | 51 | `EXPECTED_TABLES.len() == 51` |
| Current UI Phase 8 indexes | 12 | `EXPECTED_PHASE8_INDEXES` |
| Current UI total expected indexes | 25 | 13 V3 + 12 Phase 8 |

### 3.4 CI and release governance

- CI Stage 4 runs a PostgreSQL 18 service and the Rust workspace integration suites with `--ignored`.
- The Rust publish workflow smoke-starts the image with `RUN_MIGRATIONS_ON_STARTUP=true`.
- The Railway production definition uses a pre-deploy `/usr/local/bin/pizzora-api --migrate-only`.
- `infra/RUNBOOK.md` describes production as `V1`–`V3` Flyway parity with additive `V4+` SQLx migrations.
- No workflow or deployment file was changed.

**Repository-verified:** configuration proves intent, not execution. No CI, Railway, or staging database history was inspected.

---

## 4. Verified migration inventory

### 4.1 Shared immutable baseline

| Version | File | SHA-256 | Lines | Status |
|---|---|---|---:|---|
| V1 | `0001_core_schema.sql` / `V1__core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | 570 | Byte-identical; immutable |
| V2 | `0002_seed_rbac_and_settings.sql` / `V2__seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | 81 | Byte-identical; immutable |
| V3 | `0003_hot_path_indexes.sql` / `V3__hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | 46 | Byte-identical; immutable |

Byte identity was verified with `cmp` for all three Flyway/SQLx pairs. The V3 file creates 13 indexes. V1 creates 46 tables.

### 4.2 Nightly V4

| Version | File | SHA-256 | Lines | Status |
|---|---|---|---:|---|
| Nightly V4 | `0004_custom_pizza_builder.sql` | `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | 163 | Canonical; immutable |

Nightly V4 creates six tables and additively alters `product_variants`, `products`, `crust_options`, `toppings`, `cart_items`, `cart_item_toppings`, and `order_items`. It seeds four global cheese options and four global sauce options.

### 4.3 UI V4–V11 historical lineage

| Version | File | SHA-256 | Lines | Canonical status |
|---|---|---|---:|---|
| UI V4 | `0004_product_toppings.sql` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | 19 | Historical UI lineage; not canonical |
| UI V5 | `0005_cheeses.sql` | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | 12 | Historical UI lineage; not canonical |
| UI V6 | `0006_sauces.sql` | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | 12 | Historical UI lineage; not canonical |
| UI V7 | `0007_standard_toppings.sql` | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | 17 | Historical UI lineage; not canonical |
| UI V8 | `0008_half_and_half.sql` | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | 17 | Historical UI lineage; not canonical |
| UI V9 | `0009_cart_modifier_columns.sql` | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | 10 | Historical UI lineage; not canonical |
| UI V10 | `0010_order_modifier_columns.sql` | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | 17 | Historical UI lineage; not canonical |
| UI V11 | `0011_modifier_indexes.sql` | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | 40 | Historical UI lineage; not canonical |

UI V4–V8 create five tables. UI V11 creates 12 indexes. These files remain in Git history and are not edited by this report. They are not proposed for the canonical migrator at their current versions.

---

## 5. Historical preservation analysis

### 5.1 What must not change

| Asset | Preservation rule | Verified status |
|---|---|---|
| Flyway V1–V3 | No edit, rename, renumber, deletion, checksum change, or history rewrite | Unchanged |
| SQLx `0001`–`0003` | Same | Unchanged |
| Nightly V4 | No edit, rename, renumber, deletion, checksum change, or replacement | Unchanged |
| `flyway_schema_history` | Preserve V1–V3 rows on adoption; never rewrite | No database touched |
| `_sqlx_migrations` | Never delete, reorder, rewrite, or re-checksum a row | No database touched |
| V2 seeds | Roles, permissions, settings, event cursor preserved | Unchanged |
| Nightly builder objects | `cheese_options`, `sauce_options`, recipes, product defaults, cart FKs, placement PK, order snapshots | Preserved in design |
| Rust migration authority | SQLx remains the Rust migrator; no Ktor migration replacement | Preserved |
| CI/release governance | No workflow or deployment change | Preserved |

### 5.2 What may change, and only on paper

The **future** migration sequence may be redesigned. The task explicitly does not freeze the proposed V12–V19 sequence. This report therefore treats UI V4–V11 as historical evidence to be corrected, not as immutable applied history in the canonical lineage.

### 5.3 What this report does not claim

- It does not claim that nightly V4 was applied to any real database.
- It does not claim that production is on nightly V4, UI V4–V11, or Flyway V1–V3 only.
- It does not claim that any UI V4–V11 migration is safe to apply to a shared database.
- It does not claim that the local Phase 8 QA databases are the only databases in existence.
- It does not claim any validation test passed.

### 5.4 Preservation conclusion

The historical lineage is preservable because the canonical V1–V4 files are byte-identical to their existing objects and the redesign adds only new versions after V4. No historical file needs to be edited to reach the proposed schema. The UI V4–V11 files remain historical artifacts; their product-scoped identity tables are not imported as canonical authorities.

This design also preserves the recorded owner directions: UI-001 `KEEP_NIGHTLY`, UI-008 `DISCARD_UI_BUILDER`, UI-010 `BACKEND_PORT_DECISION_REQUIRED`, UI-011 `REPLACE_NIGHTLY_DURING_BACKEND_PORT`, UI-042 `REMOVE_FROM_INTEGRATION_SCOPE`, and UI-045 `KEEP_NIGHTLY`. It does not reintroduce the discarded UI-008 builder, does not decide UI-010, does not implement UI-011, and does not bring UI-042 into integration scope.

---

## 6. Conflict analysis

### 6.1 Version-level collision

| Fact | Evidence | Consequence |
|---|---|---|
| Both lineages use SQLx version `4` | Nightly `0004_custom_pizza_builder.sql` vs UI `0004_product_toppings.sql` | A database cannot contain both as version `4` |
| The files have different SHA-256 hashes | `cf787c71…9149ec1` vs `39a079bd…c92a263` | Checksums distinguish them decisively |
| UI adds V5–V11 after its V4 | UI migration directory | UI V5–V11 cannot follow nightly V4 through the normal migrator |
| Nightly has no V5–V11 | Nightly migration directory | A nightly-V4 database has no applied versions 5–11 |

**Static design result:** renumbering UI V4–V11 does not repair a database that already applied them. It only opens a safe path for databases that never applied them.

### 6.2 Column and foreign-key collision

| Object | Nightly V4 | UI V9 | Compatibility |
|---|---|---|---|
| `cart_items.cheese_id` | Exists; FK to `cheese_options(id)` | Adds the same column; FK to `cheeses(id)` | Hard collision |
| `cart_items.sauce_id` | Exists; FK to `sauce_options(id)` | Adds the same column; FK to `sauces(id)` | Hard collision |
| `cart_items.standard_topping_ids` | Absent | Adds JSONB default `[]` | Additive, but semantics unresolved |
| `cart_items.half_and_half_config_id` | Absent | Adds FK to `half_and_half_configs(id)` | Additive, but introduces a competing cart authority |
| `cart_items.half_and_half_left_topping_ids` | Absent | Adds JSONB | Duplicates nightly placement rows |
| `cart_items.half_and_half_right_topping_ids` | Absent | Adds JSONB | Duplicates nightly placement rows |
| `order_items.cheese_id` / `sauce_id` | Absent | Adds without FKs | Additive; historical-order intent is valid |
| `order_items.modifiers_snapshot` | Absent | Adds JSONB default `{}` | Additive |

### 6.3 Catalog identity collision

| Concept | Nightly V4 | UI V5–V7 | Conflict |
|---|---|---|---|
| Cheese identity | Global `cheese_options.id` + `cheese_recipes` | Product-scoped `cheeses.id` | Two identities; recipes attach only to nightly |
| Sauce identity | Global `sauce_options.id` + `sauce_recipes` | Product-scoped `sauces.id` | Two identities; recipes attach only to nightly |
| Topping identity | Global `toppings.id` | Product-scoped `standard_toppings.id` + local `name` | Two identities; local names duplicate global metadata |
| Product availability | `product_included_toppings` means included | `product_toppings` means available | Different meanings; both may be needed |
| Product default topping | `product_included_toppings` | `standard_toppings.is_default` | Overlapping inclusion semantics |

### 6.4 Half-and-half representation collision

| Aspect | Nightly V4 | UI V8/V9 | Conflict |
|---|---|---|---|
| Cart authority | `cart_item_toppings.placement` + `cart_items.right_*` | `cart_items.half_and_half_left/right_topping_ids` + `half_and_half_config_id` | Two cart representations |
| Pricing | `pizza_size_rules.ingredient_multiplier_bps` + catalog prices | `half_and_half_surcharge_paise` | Two pricing mechanisms |
| Presets | No named presets | `half_and_half_configs` | Additive, but must not become a second cart authority |

### 6.5 Order snapshot collision

Nightly V4 adds `order_items.customization_snapshot` and `price_breakdown_snapshot`. UI V10 adds eleven explicit modifier columns plus `modifiers_snapshot`. These are additive and do not duplicate columns, but they create two representations of the same historical order. The explicit columns are useful for querying; the snapshots must remain authoritative for display and historical integrity.

### 6.6 Index and table-name collision

UI V11 indexes reference `cheeses`, `sauces`, and `standard_toppings`. If those identity tables are eliminated, those indexes cannot be created. Index names must follow the surviving tables. Any rename changes the index inventory and must be reflected in `EXPECTED_PHASE8_INDEXES`.

### 6.7 Non-deterministic seed

UI V4 includes:

- a `product_toppings` DDL statement, and
- a cross-product seed `INSERT INTO product_toppings SELECT p.id, t.id FROM products p CROSS JOIN toppings t`.

On a fresh database, products and toppings are empty at migration time, so the seed inserts zero rows. On a populated nightly-upgrade database, it inserts every product × topping pair. The same migration therefore produces different availability behavior on fresh versus upgraded databases. This is a real design defect, not a cosmetic comment.

### 6.8 Version-band collision with other plans

`docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` proposes `0012_worker_lease_fencing.sql`. The UD-05 design reserves `0012`–`0019` for the UI reissue and moves the worker lease to `0020+`. Reusing `0012`–`0019` is technically safe because those versions were never applied to a canonical database, but it creates renumbering churn and keeps the future sequence inside the same band as a previously proposed migration.

### 6.9 Conflict register

| ID | Conflict | Severity | Evidence | Resolution in this redesign |
|---|---|---|---|---|
| C-01 | Version `4` has two meanings | Blocking | Nightly V4 vs UI V4 hashes | Nightly V4 stays canonical; UI V4 is not reissued at version 4 |
| C-02 | `cart_items.cheese_id` / `sauce_id` duplicate with different FK targets | Blocking | Nightly V4 `cart_items` alteration; UI V9 lines 4–10 | Remove both columns from the future cart migration; keep nightly columns and FKs |
| C-03 | Product-scoped `cheeses` identity | Blocking | UI V5; nightly `cheese_options` | Eliminate; replace with `product_cheeses` overlay keyed to `cheese_options.id` |
| C-04 | Product-scoped `sauces` identity | Blocking | UI V6; nightly `sauce_options` | Eliminate; replace with `product_sauces` overlay keyed to `sauce_options.id` |
| C-05 | Product-scoped `standard_toppings` identity | Blocking | UI V7; nightly `toppings` | Preferred: consolidate metadata into `product_included_toppings`; fallback: overlay keyed to `toppings.id` |
| C-06 | Two cart half-and-half representations | High | UI V8/V9; nightly placement and `right_*` | Keep nightly placement authority; presets become a catalog only; remove duplicate cart arrays |
| C-07 | Cross-product availability seed is non-deterministic | High | UI V4 seed; empty catalog on fresh install | DDL-only `product_toppings`; availability policy and backfill separated and owner-approved |
| C-08 | Order snapshots vs explicit modifier columns | Medium | Nightly V4 snapshots; UI V10 columns | Keep explicit columns additive and FK-free; snapshots remain authoritative |
| C-09 | Indexes reference eliminated tables | Medium | UI V11 | Rename and retarget to surviving tables; keep 12 indexes |
| C-10 | Future `0012` worker lease proposal | Low | Phase 9 document | Quarantine `0005`–`0019`; reserve `0020`–`0027` for integration; move worker lease to `0028+` |

---

## 7. Review of the existing V12–V19 proposal

### 7.1 What the proposal gets right

1. It keeps `0001`–`0003` byte-identical and nightly V4 immutable.
2. It recognizes that UI V4–V11 cannot retain their original numbers.
3. It correctly identifies the V9 duplicate-column defect and removes `cart_items.cheese_id`/`sauce_id` from the corrected V17.
4. It replaces product-scoped cheese/sauce identity with non-identity overlays keyed to the global catalogs.
5. It rejects a UI V4–V11 database rather than pretending renumbering repairs it.
6. It requires UD-03 and UD-06 evidence before implementation.
7. It specifies a fresh staging environment rather than reusing production or Ktor staging.
8. It defines a rollback boundary without down-migrations or history rewrites.

### 7.2 Where the proposal remains incomplete or risky

| Finding | Why it matters | Redesign response |
|---|---|---|
| V12 is “rename only,” so it retains the cross-product seed | Fresh and upgraded databases receive different availability data | Split DDL from availability policy; no seed in the schema migration |
| V13–V15 create a separate `product_standard_toppings` table | Two inclusion authorities remain: `product_included_toppings` and the new overlay | Preferred consolidation into `product_included_toppings`; fallback overlay with explicit precedence |
| V16/V17 keep duplicate half-and-half cart arrays | Nightly placement rows and UI JSONB arrays can disagree | Keep nightly placement authority; presets become catalog only; remove duplicate cart arrays |
| V17 still adds `half_and_half_left/right_topping_ids` | These duplicate `cart_item_toppings.placement` | Remove from cart migration; retain order snapshots only |
| V12–V19 reuse the `0012`–`0019` band | Forces the worker-lease proposal to move and keeps the sequence adjacent to a contaminated range | Start the integration sequence at `0020`; quarantine `0005`–`0019` |
| 57-table target includes the duplicate standard-topping table | Table count includes an avoidable second authority | Preferred target is 56 tables; fallback is 57 |
| Product overlay price vs global catalog price is unresolved | Two price sources can diverge | Overlay override only when a row exists; otherwise global; owner decision under UD-03 |
| Half-and-half surcharge vs size-rule multiplier is unresolved | Two pricing mechanisms can double-count | Preset surcharge is metadata; pricing authority requires UD-02 approval |
| Constraint and invariant changes are summarized, not fully enumerated | Implementation could miss PK/FK/CHECK expectations | Section 15 enumerates the required future constants and invariants |

### 7.3 Review verdict

`The UD-05 V12–V19 proposal is a sound starting point but is not implementation-ready. It preserves the right historical assets and removes the worst column defect, but it leaves three duplicate authorities and one non-deterministic seed. This report supersedes the proposal with a corrected 0020–0027 sequence.`

This is a design review conclusion, not owner approval. UD-05 remains `RECOMMENDED — OWNER APPROVAL REQUIRED`.

---

## 8. Redesign principles

1. **Nightly V4 is the only V4.** No second file may claim version `4`.
2. **No version reuse in the quarantined band.** Versions `0005`–`0019` remain retired. The integration sequence starts at `0020`.
3. **Global identity is canonical.** Cheese, sauce, and topping selections use `cheese_options.id`, `sauce_options.id`, and `toppings.id`.
4. **One authority per relationship.** Availability, inclusion, cart placement, and historical snapshots have distinct owners.
5. **Additive and idempotent DDL.** No destructive change, no history rewrite, no down-migration.
6. **No non-deterministic backfill in schema DDL.** Data seeding is a separately approved, idempotent operation.
7. **Order history is snapshot-first.** Explicit modifier columns are additive conveniences; snapshots remain authoritative.
8. **Every new object traces to a UI feature and a nightly canonical object.**
9. **UI V4–V11 databases are rejected, not repaired.** Renumbering is not a reconciliation mechanism.
10. **Design only.** Implementation, database access, and validation require separate authorization.

---

## 9. Redesigned canonical sequence

### 9.1 Proposed unified file set

| Version | Proposed file name | Supersedes | Action | Primary objects | Checksum effect |
|---|---|---|---|---|---|
| 0001 | `0001_core_schema.sql` | Shared | None | 46 baseline tables | Unchanged |
| 0002 | `0002_seed_rbac_and_settings.sql` | Shared | None | RBAC/settings seeds | Unchanged |
| 0003 | `0003_hot_path_indexes.sql` | Shared | None | 13 indexes | Unchanged |
| 0004 | `0004_custom_pizza_builder.sql` | Nightly | None | 6 tables, builder columns, seeds | Unchanged |
| 0020 | `0020_product_toppings.sql` | UI V4 | Redesign: DDL only | `product_toppings` | New |
| 0021 | `0021_product_cheeses.sql` | UI V5 | Redesign: non-identity overlay | `product_cheeses` | New |
| 0022 | `0022_product_sauces.sql` | UI V6 | Redesign: non-identity overlay | `product_sauces` | New |
| 0023 | `0023_product_included_toppings_metadata.sql` | UI V7 | Consolidate | New columns on `product_included_toppings` | New |
| 0024 | `0024_half_and_half_presets.sql` | UI V8 | Redesign: preset catalog only | `half_and_half_configs` | New |
| 0025 | `0025_cart_modifier_columns.sql` | UI V9 | Correct and eliminate duplicates | `standard_topping_ids`, `half_and_half_config_id` | New |
| 0026 | `0026_order_modifier_columns.sql` | UI V10 | Retain additive columns; document canonical domains | 11 columns on `order_items` | New |
| 0027 | `0027_modifier_indexes.sql` | UI V11 | Correct and rename | 12 indexes | New |

### 9.2 Quarantined versions

| Version range | Status | Reason |
|---|---|---|
| `0005`–`0011` | Retired | Applied only in local disposable UI QA databases; must never be reassigned |
| `0012`–`0019` | Retired | No canonical migration exists; keeping the whole band free avoids renumbering churn and the worker-lease collision |
| `0020`–`0027` | Reserved by this proposal | Integration sequence |
| `0028+` | Future | Any post-integration schema work, including the Phase 9 worker-lease proposal if approved |

### 9.3 Why start at `0020` instead of `0012`

| Consideration | `0012`–`0019` (UD-05) | `0020`–`0027` (this redesign) |
|---|---|---|
| Reuses a band previously proposed for UI reissue | Yes | No |
| Interacts with `0012_worker_lease_fencing.sql` | Forces that proposal to move | Leaves `0012` free until the worker lease is renumbered to `0028+` |
| Distance from applied UI versions `5`–`11` | Adjacent | Clearly separated |
| SQLx compatibility | Fine | Fine; SQLx supports gaps |
| Auditability | Good | Stronger: one clean post-V4 boundary |
| Cost | Smaller gap | Larger gap, cosmetic only |

**Recommendation:** use `0020`–`0027`. If the owner prefers the UD-05 numbering, `0012`–`0019` remains technically viable, but the worker lease must move to `0020+` and the three duplicate-authority corrections in Sections 9–10 still apply.

### 9.4 Applied-version sets

| Profile | Expected applied versions |
|---|---|
| Fresh database | `1, 2, 3, 4, 20, 21, 22, 23, 24, 25, 26, 27` |
| Nightly V4 upgrade | `1, 2, 3, 4, 20–27` |
| Flyway V1–V3 adoption | Flyway `1–3` retained; SQLx `1, 2, 3, 4, 20–27` |
| UI V4–V11 database | Rejected: version `4` checksum mismatch and/or unknown versions `5–11` |
| Mixed/manual history | Rejected: manual DBA plan required |

---

## 10. Per-migration specification

> These are specifications, not executable migration files. No SQL file is created by this report. Exact SQL must be written and reviewed in a separately authorized implementation phase.

### 10.1 `0020_product_toppings.sql`

**Purpose:** per-product availability of global toppings.

| Column | Type | Constraint |
|---|---|---|
| `product_id` | `UUID` | `NOT NULL REFERENCES products(id) ON DELETE CASCADE` |
| `topping_id` | `UUID` | `NOT NULL REFERENCES toppings(id) ON DELETE CASCADE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |
| Primary key | — | `(product_id, topping_id)` |

**Rules:**

- No local topping identity, no local name, no local `is_veg`.
- No cross-product seed in this migration.
- Availability policy is explicit: either the application treats absence as “all global toppings available” (recommended fallback), or an owner-approved idempotent backfill inserts rows. The migration must not silently do both.
- The `idx_product_toppings_topping` index is created in `0027`.
- `product_included_toppings` remains the nightly inclusion authority.

### 10.2 `0021_product_cheeses.sql`

**Purpose:** per-product availability and price metadata for global cheese options.

| Column | Type | Constraint |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()`; internal overlay row key only |
| `product_id` | `UUID` | `NOT NULL REFERENCES products(id) ON DELETE CASCADE` |
| `cheese_option_id` | `UUID` | `NOT NULL REFERENCES cheese_options(id) ON DELETE CASCADE` |
| `extra_price_paise` | `BIGINT` | `NOT NULL DEFAULT 0 CHECK (extra_price_paise >= 0)` |
| `is_active` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |
| Uniqueness | — | `UNIQUE (product_id, cheese_option_id)` |

**Rules:**

- Public selection identity is `cheese_options.id`; the overlay `id` is not returned as an ingredient identity.
- No `name`, no recipe linkage, no `supports_extra`, no `is_vegan` duplication. Those remain global.
- Extra-cheese pricing remains `cheese_options.extra_cheese_price_paise`.
- Overlay price precedence: if an overlay row exists, its `extra_price_paise` overrides the global cheese price for that product; otherwise the global `cheese_options.extra_price_paise` applies. This is a proposed rule pending UD-03 approval.
- No seeding in this migration.

### 10.3 `0022_product_sauces.sql`

Same shape as `product_cheeses`, with:

- `sauce_option_id UUID NOT NULL REFERENCES sauce_options(id) ON DELETE CASCADE`
- `UNIQUE (product_id, sauce_option_id)`
- Extra-sauce pricing remains `sauce_options.extra_sauce_price_paise`.
- Same price precedence and no-seed rules.

### 10.4 `0023_product_included_toppings_metadata.sql`

**Purpose:** consolidate standard-topping metadata into the existing nightly inclusion table, avoiding a second topping authority.

| Added column | Type | Constraint |
|---|---|---|
| `extra_price_paise` | `BIGINT` | `NOT NULL DEFAULT 0 CHECK (extra_price_paise >= 0)` |
| `is_default` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `is_active` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |

**Rules:**

- Existing rows become default, active, zero-extra-price included toppings.
- `name` and `is_veg` remain in `toppings`; they are not duplicated.
- `product_included_toppings` becomes the single inclusion/standard authority.
- `product_toppings` remains the availability authority. A topping may be available but not included; an included topping must be available.
- The table name remains “included” for historical compatibility; the expanded meaning is documented.
- This is the preferred path and requires UD-04 owner approval because it extends a nightly-owned table.
- **Fallback:** if the owner rejects extending the nightly table, create `product_standard_toppings` keyed to `toppings(id)` with the same metadata columns and an explicit precedence rule: the UI overlay is the standard-topping authority; `product_included_toppings` remains the nightly included set. The fallback raises the target to 57 tables.

### 10.5 `0024_half_and_half_presets.sql`

**Purpose:** named half-and-half presets, not a second cart authority.

| Column | Type | Constraint |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` |
| `product_id` | `UUID` | `NOT NULL REFERENCES products(id) ON DELETE CASCADE` |
| `name` | `TEXT` | `NOT NULL` |
| `left_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; `CHECK (jsonb_typeof(left_topping_ids) = 'array')` |
| `right_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; `CHECK (jsonb_typeof(right_topping_ids) = 'array')` |
| `half_and_half_surcharge_paise` | `BIGINT` | `NOT NULL DEFAULT 0 CHECK (>= 0)` |
| `is_active` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |
| Uniqueness | — | `UNIQUE (product_id, name)` |

**Rules:**

- Presets are a catalog of named combinations. Actual cart composition is stored in nightly `cart_item_toppings` placement rows and the nightly `right_*` columns.
- Do not add duplicate left/right topping arrays to `cart_items`.
- Do not modify nightly `is_half_and_half`, `right_*`, `placement`, or `pizza_size_rules`.
- JSONB topping IDs must resolve to global `toppings.id` and be validated against `product_toppings` by the application.
- Preset surcharge is metadata; whether it stacks with the nightly size-rule multiplier requires UD-02 approval.

### 10.6 `0025_cart_modifier_columns.sql`

**Purpose:** add only the cart columns that nightly does not already own.

| Column | Type | Constraint |
|---|---|---|
| `standard_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb` |
| `half_and_half_config_id` | `UUID` | `NULL REFERENCES half_and_half_configs(id) ON DELETE SET NULL` |

**Explicitly prohibited:**

- `ADD COLUMN cheese_id` — nightly V4 owns it.
- `ADD COLUMN sauce_id` — nightly V4 owns it.
- `ADD COLUMN half_and_half_left_topping_ids` — duplicates nightly placement rows.
- `ADD COLUMN half_and_half_right_topping_ids` — duplicates nightly placement rows.

**Rules:**

- Use `ADD COLUMN IF NOT EXISTS` guards.
- `standard_topping_ids` stores canonical `toppings.id` values for selected optional standard toppings.
- `half_and_half_config_id` is optional provenance for the chosen preset; it is not the cart composition authority.
- Nightly `cart_items.cheese_id` and `sauce_id` remain the canonical selections and retain their foreign keys to `cheese_options` and `sauce_options`.

### 10.7 `0026_order_modifier_columns.sql`

**Purpose:** additive historical-order columns.

| Column | Type | Constraint |
|---|---|---|
| `variant_id` | `UUID` | `NULL`; canonical `product_variants.id` |
| `crust_id` | `UUID` | `NULL`; canonical `crust_options.id` |
| `cheese_id` | `UUID` | `NULL`; canonical `cheese_options.id` |
| `sauce_id` | `UUID` | `NULL`; canonical `sauce_options.id` |
| `topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; canonical `toppings.id` |
| `standard_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; canonical `toppings.id` |
| `standard_topping_removed_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; canonical `toppings.id` |
| `half_and_half_config_id` | `UUID` | `NULL`; preset provenance only |
| `half_and_half_left_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; snapshot only |
| `half_and_half_right_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb`; snapshot only |
| `modifiers_snapshot` | `JSONB` | `NOT NULL DEFAULT '{}'::jsonb` |

**Rules:**

- No foreign keys on modifier IDs; historical orders must survive catalog deletion or deactivation.
- `customization_snapshot` and `price_breakdown_snapshot` remain authoritative for historical display.
- Do not alter `toppings_snapshot`, `variant_size_snapshot`, or `crust_name_snapshot`.
- Left/right arrays on `order_items` are historical snapshots, not live cart authority.

### 10.8 `0027_modifier_indexes.sql`

| Index | Target | Predicate / method |
|---|---|---|
| `idx_product_toppings_topping` | `product_toppings (topping_id)` | B-tree |
| `idx_product_cheeses_product_active` | `product_cheeses (product_id, sort_order)` | `WHERE is_active = TRUE` |
| `idx_product_sauces_product_active` | `product_sauces (product_id, sort_order)` | `WHERE is_active = TRUE` |
| `idx_product_included_toppings_product_active` | `product_included_toppings (product_id, sort_order)` | `WHERE is_active = TRUE` |
| `idx_half_and_half_configs_product_active` | `half_and_half_configs (product_id, sort_order)` | `WHERE is_active = TRUE` |
| `idx_cart_items_cheese` | `cart_items (cheese_id)` | `WHERE cheese_id IS NOT NULL`; nightly column |
| `idx_cart_items_sauce` | `cart_items (sauce_id)` | `WHERE sauce_id IS NOT NULL`; nightly column |
| `idx_cart_items_half_and_half` | `cart_items (half_and_half_config_id)` | `WHERE half_and_half_config_id IS NOT NULL` |
| `idx_cart_items_standard_toppings_gin` | `cart_items USING GIN (standard_topping_ids)` | GIN |
| `idx_order_items_cheese` | `order_items (cheese_id)` | `WHERE cheese_id IS NOT NULL` |
| `idx_order_items_sauce` | `order_items (sauce_id)` | `WHERE sauce_id IS NOT NULL` |
| `idx_order_items_modifiers_gin` | `order_items` multi-column GIN over the five JSONB arrays | GIN |

**Rules:**

- Use `CREATE INDEX IF NOT EXISTS`.
- No index may target an eliminated identity table.
- Total remains 12 Phase 8 indexes; with V3’s 13 indexes, the total remains 25.
- The fallback standard-topping overlay would rename `idx_product_included_toppings_product_active` to `idx_product_standard_toppings_product_active`; the count remains 12.

---

## 11. Schema inventory and ownership map

### 11.1 Object ownership

| Object | Owner | Introduced by | Identity / meaning |
|---|---|---|---|
| `cheese_options` | Nightly canonical | V4 | Global cheese identity and prices |
| `cheese_recipes` | Nightly canonical | V4 | Ingredient recipes for global cheese |
| `sauce_options` | Nightly canonical | V4 | Global sauce identity and prices |
| `sauce_recipes` | Nightly canonical | V4 | Ingredient recipes for global sauce |
| `toppings` | Shared baseline | V1 | Global topping identity, name, veg flag, price |
| `product_included_toppings` | Nightly canonical; extended by `0023` | V4 + `0023` | Included topping plus standard-topping metadata |
| `product_toppings` | New integration | `0020` | Per-product availability of global toppings |
| `product_cheeses` | New integration | `0021` | Per-product availability/price overlay for global cheese |
| `product_sauces` | New integration | `0022` | Per-product availability/price overlay for global sauce |
| `half_and_half_configs` | New integration | `0024` | Named preset catalog |
| `cart_items.cheese_id` / `sauce_id` | Nightly canonical | V4 | Global selections with canonical FKs |
| `cart_items.standard_topping_ids` | New integration | `0025` | Selected optional standard toppings |
| `cart_items.half_and_half_config_id` | New integration | `0025` | Preset provenance |
| `order_items` modifier columns | New integration | `0026` | Historical snapshots and query conveniences |

### 11.2 Table count

| Component | Tables |
|---|---:|
| V1–V3 baseline | 46 |
| Nightly V4 | +6 |
| `product_toppings` | +1 |
| `product_cheeses` | +1 |
| `product_sauces` | +1 |
| `half_and_half_configs` | +1 |
| **Preferred total** | **56** |
| Fallback `product_standard_toppings` | +1 |
| **Fallback total** | **57** |

### 11.3 Index count

| Component | Indexes |
|---|---:|
| V3 baseline | 13 |
| New integration `0027` | 12 |
| **Total** | **25** |

---

## 12. Data, seeding, and backfill policy

### 12.1 What is seeded by existing migrations

- V2 seeds roles, permissions, restaurant settings, and the event stream cursor.
- Nightly V4 seeds four global cheese options and four global sauce options.
- No migration seeds products, toppings, or product-specific availability.

### 12.2 What the redesign refuses to seed

`0020_product_toppings.sql` must not contain the UI V4 cross-product seed. That seed is non-deterministic across fresh and upgraded databases and can create a large, unintended availability matrix.

### 12.3 Availability policy options

| Option | Behavior | Advantages | Disadvantages | Status |
|---|---|---|---|---|
| A. Absence = all available | A product with no `product_toppings` rows uses all global toppings | Deterministic fresh/upgrade behavior; no backfill | Requires resolver code change; explicit restrictions are opt-in | Recommended, pending UD-03/UD-04 |
| B. Explicit rows only | A product with no rows has no available toppings | Strict administrative control | Fresh products have no toppings until configured; upgrade data loss risk without backfill | Not recommended without a product-creation workflow |
| C. Owner-approved backfill | Insert all product × topping rows after migration | Preserves current “all available” behavior | Large table; must be idempotent; must be separately approved | Acceptable as a one-off, not as schema DDL |

### 12.4 No automatic conversion of UI identity tables

The redesign does not convert `cheeses`, `sauces`, or `standard_toppings` rows into overlays. Those tables exist only in the UI lineage and in local disposable QA databases. There is no attested shared database containing them. If a shared UI-applied database is later found, a DBA mapping plan is required; the migrator must not guess a mapping.

### 12.5 Price mapping

- Global cheese/sauce prices come from nightly V4.
- Overlay prices are per-product overrides only.
- A missing overlay row means “use the global price,” not “free.”
- Extra-cheese and extra-sauce prices remain global.
- No price value is invented by this report.

---

## 13. Environment compatibility matrix

| # | Environment class | Starting state | Expected history | Mode | Expected result | Required action |
|---|---|---|---|---|---|---|
| 1 | Fresh Rust staging database | Empty `public`; no history tables | None | `FreshBootstrap` | Apply `1–4, 20–27`; 56 tables / 25 indexes | Owner-authorized provisioning and validation |
| 2 | Historical Flyway V1–V3 | `flyway_schema_history` V1–V3 with pinned CRC-32; 46 tables | Flyway `1–3` | `AdoptedExistingFlyway` | Verify, baseline `1–3`, apply `4, 20–27`; Flyway history preserved | Owner authorization and backup |
| 3 | Nightly V4 | `_sqlx_migrations` `1–4` with nightly checksums | SQLx `1–4` | `ResumedSqlx` | Verify `1–4`, apply `20–27`; 56 / 25 | Owner authorization and backup |
| 4 | Local disposable UI V1–V11 QA database | `_sqlx_migrations` `1–11` with UI checksums | UI `1–11` | Rejected | Do not migrate; archive evidence, then dispose or quarantine | Owner confirmation of disposable status |
| 5 | Shared UI V4–V11 database (if one exists) | Unknown; may have UI versions | UI `1–11` | Rejected | No automatic repair | Mandatory DBA reconciliation plan; no history rewrite |
| 6 | Mixed/manual history | Any combination of Flyway/SQLx rows, failed rows, unknown versions, manual DDL | Inconsistent | Rejected | Halt on first preflight failure | Mandatory DBA plan |
| 7 | Empty database with no history table | Zero application tables | None | `FreshBootstrap` | Apply `1–4, 20–27` | Normal provisioning |
| 8 | Non-empty database with no history table | Unknown tables, no history | Unknown | Rejected | `UnsafeDatabaseState` | DBA inspection; do not adopt blindly |
| 9 | Railway staging | Unknown | Unknown | Not eligible | Cannot predict | UD-06 read-only evidence before any run |
| 10 | Railway production `bubbly-peace` | Unknown; repository expectation is Flyway V1–V3 or nightly V4 | Unknown | Not eligible | Cannot predict | Owner/DBA evidence and separate cutover approval |
| 11 | Ktor production Flyway V1–V3 | V1–V3 history | Flyway `1–3` | Adoption possible only after approval | Apply `4, 20–27` | Backup, owner approval, expand/contract review |
| 12 | Proposed fresh Rust production | Not provisioned | None | Future | Fresh `1–4, 20–27` | Separate production approval |

### 13.1 Non-negotiable environment rules

- Renumbering is not a repair for a UI-applied database.
- No migration-history row may be deleted, reordered, or re-checksummed.
- No historical migration SQL may be edited.
- A failed run requires inspection, not an automatic retry against altered history.
- The advisory lock coordinates migrators, not application writers; application traffic must be stopped before migration.
- No production or staging database may be contacted under this report.

---

## 14. Pricing, topping, and half-and-half precedence

### 14.1 Three distinct topping concepts

| Concept | Authority | Meaning |
|---|---|---|
| Availability | `product_toppings` | The topping can be selected for the product |
| Inclusion | `product_included_toppings.is_default` | The topping is included in the base variant price |
| Selection | `cart_items.standard_topping_ids` / `removed_included_topping_ids` | The customer selected or removed the topping |

A topping may be available without being included. An included topping must be available. The application must enforce this invariant.

### 14.2 Cheese and sauce price precedence

| Price source | Authority | Rule |
|---|---|---|
| Global catalog price | `cheese_options.extra_price_paise` / `sauce_options.extra_price_paise` | Default when no overlay row exists |
| Product overlay price | `product_cheeses.extra_price_paise` / `product_sauces.extra_price_paise` | Overrides global price for that product |
| Extra cheese/sauce | `cheese_options.extra_cheese_price_paise` / `sauce_options.extra_sauce_price_paise` | Remains global; not duplicated in overlays |

This rule is proposed. UD-03 owner approval is required before implementation.

### 14.3 Half-and-half precedence

| Aspect | Authority | Rule |
|---|---|---|
| Cart composition | Nightly `cart_item_toppings.placement` and `cart_items.right_*` | Sole live cart authority |
| Named preset | `half_and_half_configs` | Catalog of reusable combinations |
| Preset provenance | `cart_items.half_and_half_config_id` | Optional reference; not composition authority |
| Surcharge | `half_and_half_configs.half_and_half_surcharge_paise` | Metadata; stacking with nightly size-rule multiplier requires UD-02 approval |
| Historical display | `order_items.customization_snapshot` / `modifiers_snapshot` | Authoritative snapshot |

Do not add duplicate left/right arrays to the live cart. Do not let the preset surcharge silently double-count the nightly ingredient multiplier.

---

## 15. Migrator and verifier changes required later

> All items below are future implementation specifications. None was performed.

| Location | Required change | Reason |
|---|---|---|
| `rust/crates/pizzora-db/migrations/` | Add `0004_custom_pizza_builder.sql`; add `0020`–`0027`; exclude UI `0004`–`0011` from the canonical set | One V4 and a clean post-V4 boundary |
| `MIGRATOR = sqlx::migrate!("./migrations")` | No source change; the macro sees the new file set at build time | Automatic version/checksum derivation |
| `ALL_APPLIED_VERSIONS` test constant | `[1, 2, 3, 4, 20, 21, 22, 23, 24, 25, 26, 27]` | Reflect the unified sequence |
| `EXPECTED_TABLES` | 56 names on the preferred path; 57 on the fallback | Remove `cheeses`, `sauces`, `standard_toppings`; add nightly V4 and new integration tables |
| `EXPECTED_BASELINE_TABLES` | Unchanged, 46 names | Flyway adoption baseline is immutable |
| `EXPECTED_V3_INDEXES` | Unchanged, 13 names | V3 is immutable |
| `EXPECTED_PHASE8_INDEXES` | 12 names, with the overlay/inclusion renames | Match `0027` |
| `verify_invariants_inner()` | Replace Phase 8 constraints for eliminated tables; add constraints for `product_cheeses`, `product_sauces`, `product_included_toppings` metadata, `half_and_half_configs`, `product_toppings` | Enforce the new schema |
| Nightly V4 invariants | Check `EXTRA_LARGE` size code, four seeded cheese options, four seeded sauce options, recipe FK targets, canonical cart FKs, `cart_item_toppings` placement PK, `pizza_size_rules` rows | Prevent silent loss of nightly semantics |
| `verify_flyway_history()` | No change | Already restricts to V1–V3 with pinned CRC-32 |
| `verify_existing_sqlx_migrations()` | No semantic change; add regression tests for UI V4 checksum rejection and unknown versions 5–11 | Already rejects failed, mismatched, and unknown rows |
| `verify_migration_readiness_readonly()` | Extend table/index/constraint checks to the new inventory | Read-only preflight must match the new target |
| `ensure_sqlx_baseline_1_to_3()` | No change | Adoption path remains valid |
| Test fixtures / golden evidence | Generate new evidence for `0020`–`0027`; preserve Phase 8 logs as historical artifacts | Do not rewrite historical QA evidence |

### 15.1 Required rejection tests

| Scenario | Expected failure |
|---|---|
| Applied version `4` with UI V4 checksum | `SqlxChecksumMismatch` |
| Applied versions `5`–`11` | `UnsafeDatabaseState` unknown-version error |
| Duplicate version `4` row in a restored copy | Treated as corrupt; halt |
| Flyway version above `3` | `FlywayHistoryInvalid` |
| Failed Flyway row | `FlywayHistoryInvalid` |
| Mismatched Flyway CRC-32 | `MigrationChecksumMismatch` |
| Non-empty database with neither history table | `UnsafeDatabaseState` |
| Missing canonical catalog table, wrong FK target, or missing index | `CatalogInvariantViolation` |

---

## 16. CI and release governance preservation

### 16.1 What remains unchanged

- No CI workflow, publish workflow, Railway definition, Compose file, systemd unit, or runbook was edited.
- No secret, endpoint, or deployment variable was read or changed.
- No release tag, image, or deployment was created.
- SQLx remains the Rust migration authority; Flyway V1–V3 remains the Ktor adoption path.
- The advisory lock key `884210001` and the single-connection handoff model remain unchanged.

### 16.2 What a future implementation must update under separate authorization

| Area | Future requirement |
|---|---|
| CI Stage 4 | Run the unified migration suite against PostgreSQL 18 with the new expected versions and inventory |
| Publish smoke | Ensure the image’s embedded migration set is the canonical set; `RUN_MIGRATIONS_ON_STARTUP=true` must not apply a stale UI lineage |
| Railway pre-deploy | Reconcile the `--migrate-only` path with the approved sequence and the runbook’s `V1`–`V3` parity statement |
| Runbook | Update migration-history expectations, rejection behavior, and rollback steps only after owner approval |
| Release evidence | Record migration command, commit SHA, image digest, database identifier, exit code, logs, and invariant output |

No CI or release change is authorized by this report.

---

## 17. Validation strategy and evidence status

### 17.1 Static checks executed in this review

| Check | Result |
|---|---|
| Current branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Refs for nightly, integration, main | Verified at the SHAs in Section 2 |
| Working-tree tracked changes | None |
| Untracked documentation count at review start | 13 |
| V1–V3 Flyway/SQLx byte identity | Verified with `cmp` |
| V1–V3 SHA-256 | Reproduced |
| Nightly V4 SHA-256 and line count | Reproduced |
| UI V4–V11 SHA-256 | Reproduced |
| Migration inventory | `0001`–`0011` on UI; `0001`–`0004` on nightly/main |
| `0012`–`0027` presence | None |
| V1 `CREATE TABLE` count | 46 |
| V3 `CREATE INDEX` count | 13 |
| Nightly V4 `CREATE TABLE` count | 6 |
| UI V4–V8 `CREATE TABLE` count | 5 |
| UI V11 `CREATE INDEX` count | 12 |
| `EXPECTED_TABLES` / baseline / V3 / Phase 8 lengths | 51 / 46 / 13 / 12 |
| Migrator rejection logic | Read and confirmed |
| CI PostgreSQL 18 and publish smoke definitions | Read and confirmed |
| Railway pre-deploy definition and runbook parity statement | Read and confirmed |

### 17.2 Design-level checks (static, not executed)

| Check | Result |
|---|---|
| Duplicate column names in the proposed cart migration | None; `cheese_id` and `sauce_id` are prohibited |
| Duplicate identity tables | None on the preferred path; `cheeses`, `sauces`, `standard_toppings` are eliminated |
| FK targets | Global `cheese_options`, `sauce_options`, `toppings`; nightly cart FKs preserved |
| Order-history FKs | None; historical orders survive catalog changes |
| Index targets | All 12 indexes target surviving tables/columns |
| Table count | 56 preferred; 57 fallback |
| Index count | 25 |
| Version collisions | None; `0020`–`0027` are free |
| Historical file edits | None |

### 17.3 Database-backed validation: not executed

No database-backed test was performed. No database was connected to. The following matrix is a future validation plan, not evidence of success.

| Scenario | Starting state | Expected outcome | Status |
|---|---|---|---|
| Fresh migration | Empty PostgreSQL 18 database | `1–4, 20–27`; 56 tables / 25 indexes | Not executed |
| Idempotent rerun | Result of fresh migration | No DDL changes; checksums match; lock released | Not executed |
| Flyway V1–V3 adoption | Pinned Flyway history | Baseline `1–3`; Flyway history preserved; apply `4, 20–27` | Not executed |
| Nightly V4 upgrade | Nightly V4 history | Verify `1–4`; apply `20–27` | Not executed |
| UI V4–V11 rejection | UI history | Checksum mismatch and/or unknown-version failure before DDL | Not executed |
| Duplicate V4 rejection | Two V4 files or rows | Checksum or primary-key failure; no history rewrite | Not executed |
| Checksum tamper | Modified V2 or V4 | `MigrationChecksumMismatch`; lock released | Not executed |
| Unknown version | Injected version `9` | `UnsafeDatabaseState` | Not executed |
| Missing index/column | Dropped object | `CatalogInvariantViolation` | Not executed |
| Non-empty untracked DB | Tables without history | `UnsafeDatabaseState` | Not executed |
| FK integrity | After migration | All overlay FKs resolve; no orphans | Not executed |
| PG18 compatibility | Full matrix | No version-specific failure | Not executed |
| Backup/restore | Verified snapshot | History rows and invariants intact after restore | Not executed |

### 17.4 Existing Phase 8 evidence

The repository contains committed local QA evidence that `pizzora_p8_check`, `pizzora_p8cli_fresh`, and `pizzora_p8cli_adopt` reached UI V1–V11 with 51 application tables. That evidence:

- proves those **local, disposable** databases applied the UI lineage;
- does not prove any shared environment applied it;
- does not validate the proposed `0020`–`0027` sequence;
- was not re-executed in this review.

### 17.5 Claims not made

- No migration test passed.
- No fresh install passed.
- No adoption test passed.
- No upgrade test passed.
- No rejection test passed.
- No build or CI run passed.
- No production or staging state was verified.

---

## 18. Risk register and rollback

| Risk | Trigger | Impact | Mitigation |
|---|---|---|---|
| UI-applied database receives the unified binary | A shared DB has UI V4–V11 | Startup fails on V4 checksum or unknown versions | UD-06 evidence first; DBA plan; never renumber as repair |
| Nightly V4 checksum mismatch | Any edit to nightly V4 or a mixed lineage | Startup fails | Keep nightly V4 immutable; verify hashes |
| Availability rows missing after upgrade | `0020` DDL applied without a resolver policy or backfill | Products show no toppings | Approve absence semantics or run idempotent backfill before deployment |
| Overlay price diverges from global price | Overlay and global prices edited independently | Wrong customer price | Define overlay override rule; admin validation; tests |
| Standard-topping authority split | Fallback overlay plus `product_included_toppings` | Duplicate/default inconsistencies | Prefer consolidation; if fallback, enforce one precedence rule |
| Half-and-half double authority | Preset arrays and nightly placement rows disagree | Wrong cart composition or price | Keep placement rows authoritative; presets are catalog only |
| Preset surcharge double-counts size multiplier | Surcharge applied on top of ingredient multiplier | Overcharge | UD-02 pricing decision; explicit calculation tests |
| Production pre-deploy applies an unexpected image | Railway deploys a stale UI-lineage image | Production history changes unexpectedly | Reconcile Railway config and runbook; owner evidence; no deploy |
| Backup restored into the wrong lineage | UI backup restored under nightly binary | Startup failure or schema mismatch | Record backup lineage and checksums; restore drill |
| Manual history repair | Operator deletes or edits `_sqlx_migrations` | Lost auditability | Forbid manual repair; DBA plan |
| Documentation treated as database evidence | Runbook says V1–V3 or V1–V11 | Wrong migration decision | Require history rows and checksums |

### 18.1 Rollback

- The design is additive; no down-migration is proposed.
- Rollback is redeployment of the previous binary plus restore of a verified pre-migration snapshot.
- A failed migration must not be “fixed” by deleting `_sqlx_migrations` rows, editing historical SQL, changing checksums, or re-running altered files.
- Advisory-lock release on failure is already implemented and must remain tested.
- Backup/restore evidence must include checksum verification and post-restore invariant checks.

---

## 19. Git preservation and change boundary

### 19.1 Baseline

| Item | Value |
|---|---|
| Branch | `ui-ux-changes` |
| HEAD | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Tracked unstaged changes at review start | None |
| Staged changes at review start | None |
| Untracked files at review start | 13 documentation files |
| Migration files changed | None |
| Application/CI/deployment files changed | None |
| Commits / pushes / PRs | None |

### 19.2 Historical file integrity

The review re-read V1–V3 and nightly V4 but did not modify them. Their SHA-256 values remain:

- V1: `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9`
- V2: `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c`
- V3: `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a`
- Nightly V4: `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1`

The Flyway copies of V1–V3 remain byte-identical to the SQLx copies.

### 19.3 Change boundary

Only this report is added. No migration, source, CI, deployment, or generated file is created or edited. The report is an untracked working-tree document; its provenance is not commit-backed unless a separate authorization commits it.

### 19.4 Final Git state

The final Git status is recorded in the verification footer. It shows the 13 pre-existing untracked documents plus this report, with no tracked modifications.

---

## 20. Remaining gates and recommended next actions

### 20.1 Gates

| Gate | Current status | Required evidence / decision |
|---|---|---|
| UD-05 owner approval | `RECOMMENDED — OWNER APPROVAL REQUIRED` | Owner decision on the corrected sequence and scope |
| UD-06 applied history | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Read-only evidence for every shared environment |
| UD-03 global catalog mapping | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Mapping inventory, overlay pricing/availability, recipe preservation |
| UD-04 topping precedence | Unresolved | Included vs standard vs available vs removed |
| UD-02 half-and-half pricing | Unresolved | Preset surcharge vs size-rule multiplier |
| Standard-topping consolidation | Proposed | Owner decision on extending `product_included_toppings` vs fallback overlay |
| Half-and-half cart authority | Proposed | Owner decision on preset-only + nightly placement |
| Fresh staging provisioning | Not authorized | Owner authorization and environment ownership |
| Validation execution | Not executed | Fresh, adoption, upgrade, rejection, PG18, backup/restore |
| DBA plan for any UI-applied shared DB | Not available | Database-specific reconciliation plan |
| CI/release update | Not authorized | Workflow, runbook, and deployment review |
| Implementation authorization | Not granted | Separate written approval |

### 20.2 Recommended order

1. Collect UD-06 read-only evidence for every non-local environment.
2. Complete UD-03 mapping and overlay pricing/availability evidence.
3. Resolve UD-04 topping precedence and UD-02 half-and-half pricing.
4. Owner decides the preferred standard-topping consolidation and half-and-half authority.
5. Owner approves or rejects the `0020`–`0027` sequence (UD-05).
6. Only then create the corrected migration files and update the migrator/tests.
7. Validate on a fresh, isolated, Rust-owned PostgreSQL 18 staging database.
8. Produce a database-specific plan for any conflicting history.
9. Obtain separate cutover and release approval.

### 20.3 Final Git and report identity

The final status is recorded in the verification footer. It shows the 13 pre-existing untracked documents plus this report, and confirms that no tracked or migration file changed.

---

# Part II — Final Report (Sections A–H)

## Section A — Verdict

**`NIGHTLY LINEAGE PRESERVABLE — UI V4–V11 NOT MERGEABLE AS-IS — CORRECTED POST-V4 SEQUENCE PROPOSED — IMPLEMENTATION BLOCKED`**

- Nightly V4 is the only canonical V4 and must remain byte-identical.
- UI V4–V11 cannot be merged at their current versions because of the V4 collision, the `cart_items.cheese_id`/`sauce_id` FK collision, and the competing product-scoped identity tables.
- The corrected design is feasible on paper: a `0020`–`0027` sequence that preserves global identity, removes duplicate cart authority, and targets 56 tables / 25 indexes on the preferred path.
- The design is not approved, not implemented, and not validated against any database.
- UD-05 remains `RECOMMENDED — OWNER APPROVAL REQUIRED`.
- UD-06 remains `UNRESOLVED — MORE EVIDENCE REQUIRED`.

## Section B — Historical preservation

| Historical asset | Preservation result |
|---|---|
| Flyway V1–V3 | Byte-identical; no edit, rename, renumber, or checksum change |
| SQLx `0001`–`0003` | Byte-identical to Flyway V1–V3 |
| Nightly SQLx V4 | Byte-identical; canonical; no edit, rename, renumber, or replacement |
| `_sqlx_migrations` history | No row deleted, reordered, rewritten, or re-checksummed |
| `flyway_schema_history` | V1–V3 preserved on adoption |
| V2 seeds | Roles, permissions, settings, event cursor preserved |
| Nightly builder objects | `cheese_options`, `sauce_options`, recipes, product defaults, cart FKs, placement PK, order snapshots preserved |
| Rust migration authority | SQLx remains the Rust migrator |
| CI/release governance | No workflow or deployment change |
| UI V4–V11 files | Retained in Git history; not edited; not canonical at their current versions |

No historical migration was edited, renamed, renumbered, deleted, or replaced. The redesign adds only future versions after V4.

## Section C — Proposed sequence table

| Version | Proposed file | Supersedes | Action | Result |
|---|---|---|---|---|
| 0001 | `0001_core_schema.sql` | Shared | Immutable | 46 baseline tables |
| 0002 | `0002_seed_rbac_and_settings.sql` | Shared | Immutable | RBAC/settings seeds |
| 0003 | `0003_hot_path_indexes.sql` | Shared | Immutable | 13 indexes |
| 0004 | `0004_custom_pizza_builder.sql` | Nightly | Immutable | 6 tables, builder columns, seeds |
| 0020 | `0020_product_toppings.sql` | UI V4 | DDL only; no cross-product seed | `product_toppings` |
| 0021 | `0021_product_cheeses.sql` | UI V5 | Non-identity overlay | `product_cheeses` |
| 0022 | `0022_product_sauces.sql` | UI V6 | Non-identity overlay | `product_sauces` |
| 0023 | `0023_product_included_toppings_metadata.sql` | UI V7 | Consolidate metadata | Extended `product_included_toppings` |
| 0024 | `0024_half_and_half_presets.sql` | UI V8 | Preset catalog only | `half_and_half_configs` |
| 0025 | `0025_cart_modifier_columns.sql` | UI V9 | Correct and eliminate duplicates | 2 cart columns |
| 0026 | `0026_order_modifier_columns.sql` | UI V10 | Additive, FK-free | 11 order columns |
| 0027 | `0027_modifier_indexes.sql` | UI V11 | Correct and rename | 12 indexes |

Versions `0005`–`0019` are retired and never reassigned. `0028+` is reserved for future work, including the Phase 9 worker-lease proposal if approved.

**Preferred target:** 56 application tables and 25 indexes.
**Fallback target:** 57 tables and 25 indexes if `product_standard_toppings` is kept as a separate overlay.

## Section D — Conflict resolution

| Conflict | Resolution |
|---|---|
| Version `4` collision | Nightly V4 stays canonical; no UI migration at version `4` |
| `cart_items.cheese_id` collision | Keep nightly column and FK to `cheese_options`; prohibit the column in `0025` |
| `cart_items.sauce_id` collision | Keep nightly column and FK to `sauce_options`; prohibit the column in `0025` |
| Product-scoped `cheeses` | Eliminate; use `product_cheeses` keyed to `cheese_options.id` |
| Product-scoped `sauces` | Eliminate; use `product_sauces` keyed to `sauce_options.id` |
| Product-scoped `standard_toppings` | Eliminate; preferred consolidation into `product_included_toppings` keyed to `toppings.id`; fallback overlay |
| Duplicate half-and-half cart arrays | Remove from cart; nightly placement rows and `right_*` remain authoritative; presets are catalog only |
| Non-deterministic availability seed | Remove from schema DDL; approve absence semantics or run an idempotent backfill |
| Order snapshots vs explicit columns | Keep explicit columns additive and FK-free; snapshots remain authoritative |
| Index references to eliminated tables | Retarget and rename; keep 12 indexes |
| Worker-lease `0012` proposal | Quarantine `0005`–`0019`; use `0028+` for the worker lease if approved |

## Section E — Environment compatibility

| Environment | Compatibility | Required action |
|---|---|---|
| Fresh database | Compatible | Apply `1–4, 20–27` after approval |
| Flyway V1–V3 | Compatible via adoption | Verify pinned history, baseline `1–3`, apply `4, 20–27` |
| Nightly V4 | Compatible via resume | Verify `1–4`, apply `20–27` |
| Local disposable UI V1–V11 | Incompatible | Do not migrate; archive evidence, dispose or quarantine |
| Shared UI V4–V11 | Incompatible | DBA reconciliation plan; no automatic repair |
| Mixed/manual history | Incompatible | DBA plan; halt on first failed preflight |
| Empty/no history | Compatible as fresh | Provision and migrate |
| Non-empty/no history | Incompatible | DBA inspection |
| Railway staging | Unknown | UD-06 evidence before any run |
| Railway production | Unknown | Owner/DBA evidence and separate cutover approval |
| Ktor production Flyway V1–V3 | Conditionally compatible | Backup, approval, expand/contract review |
| Proposed fresh Rust production | Compatible by design | Separate production approval |

Renumbering never repairs a database that already applied UI V4–V11.

## Section F — Validation evidence

| Validation class | Status |
|---|---|
| Repository static checks (refs, hashes, inventory, counts) | Executed; results in Section 17.1 |
| Static schema design checks | Executed; results in Section 17.2 |
| Fresh migration test | Not executed |
| Flyway adoption test | Not executed |
| Nightly upgrade test | Not executed |
| UI V4–V11 rejection test | Not executed |
| Checksum tamper test | Not executed |
| Unknown-version test | Not executed |
| Missing-object test | Not executed |
| PG18 compatibility test | Not executed |
| Backup/restore test | Not executed |
| Build / CI run | Not executed |
| Database connection / query | Not executed |
| Railway/staging/production inspection | Not executed |

The only database-level evidence cited is the historical committed Phase 8 local QA evidence for disposable UI-lineage databases. It does not validate the proposed sequence and was not re-executed.

## Section G — Git preservation

| Item | Result |
|---|---|
| Branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Tracked modifications | None |
| Staged changes | None |
| Migration files added or modified | None |
| Historical V1–V4 bytes changed | None |
| Application/CI/deployment changes | None |
| Commit / push / merge / PR | None |
| New file | `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` only |

The report is an untracked documentation file. Its SHA-256 and line count are recorded in the verification footer.

## Section H — Remaining gates

1. UD-05 owner approval remains required.
2. UD-06 shared-environment applied-history evidence remains required.
3. UD-03 global-catalog mapping and overlay pricing/availability evidence remains required.
4. UD-04 topping precedence remains unresolved.
5. UD-02 half-and-half pricing remains unresolved.
6. Owner decision on standard-topping consolidation vs fallback overlay remains open.
7. Owner decision on preset-only half-and-half vs duplicate cart arrays remains open.
8. Fresh staging provisioning requires separate authorization.
9. Database validation has not been executed.
10. A DBA plan is required for any shared UI-applied database.
11. CI, runbook, and release changes require separate authorization.
12. Implementation requires separate written approval.

**Stop point:** this report is a design and verification artifact. It does not authorize implementation, migration creation, database access, deployment, cutover, or Ktor retirement.

---

## Verification footer

| Field | Value |
|---|---|
| Report path | `docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` |
| Report status | `PROPOSED — OWNER APPROVAL REQUIRED` |
| UD-05 status | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Database-backed validation | Not executed |
| Database access | None |
| Migration / DDL executed | None |
| Historical migration modified | None |
| Commit / push / PR | None |
| Final `git status` | 14 untracked documentation files; no tracked modifications |
| Line count | `1171` |
| Report SHA-256 | Computed after the final write and reported in the delivery message; embedding it in the file would change the hash |

Final `git status --porcelain=v1 --untracked-files=all`:

```text
?? docs/BRANCH_INTEGRATION_AUDIT.md
?? docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md
?? docs/INTEGRATION_PHASE0_BASELINE.md
?? docs/MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md
?? docs/OWNER_ARCHITECTURE_DECISIONS.md
?? docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md
?? docs/UD05_OWNER_APPROVAL_REVIEW.md
?? docs/UD05_OWNER_REVIEW_VERIFICATION_REPORT.md
?? docs/UD06_MIGRATION_HISTORY_AUDIT.md
?? docs/UD06_OWNER_EVIDENCE_PACKAGE.md
?? docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md
?? docs/UI_INTEGRATION_FEATURE_MATRIX.md
?? docs/UI_INTEGRATION_FILE_OWNERSHIP.md
?? docs/interactive/ui-architecture-review.html
```

No tracked file is modified, staged, or deleted. No migration, source, CI, or deployment file appears in the status.
