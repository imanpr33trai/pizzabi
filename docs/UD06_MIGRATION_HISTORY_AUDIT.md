# PIZZORA — UD-06 Migration History Audit

| Field | Value |
|---|---|
| Document type | Read-only migration-history audit and owner-evidence request |
| Audit date | 2026-11-28 |
| Purpose | Establish, from repository evidence and committed execution logs, whether any database applied nightly SQLx V4, UI SQLx V4–V11, or both lineages |
| Working branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a`; branch not switched |
| Integration baseline | `integration/nightly-ui-ux-phased` / `29c79167b571959180b0a3becc9ba99c0aea55f0`; tree-equal to `origin/nightly` (`git diff --exit-code` exit `0`; ancestry check exit `0`) |
| Feature source | `origin/ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Nightly baseline | `origin/nightly` / `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| Production baseline | `origin/main` / `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` |
| Method | Repository inspection, Git object inspection, file hashing, committed QA-log inspection, workflow/runbook inspection |
| Database access | None. No production, staging, CI, local, or backup database was connected to or queried for this audit |
| Secret access | None |
| Migration / schema changes | None |
| Git writes | None. No branch, commit, push, merge, rebase, reset, or tag operation |
| Decision status | UD-06 remains unresolved pending owner-attested database evidence |
| Verdict | `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` |

---

## 1. Executive summary

- `DECIDED — EVIDENCE SUPPORTED`: The repository contains two irreconcilable SQLx V4 lineages. Nightly defines version `4` as `0004_custom_pizza_builder.sql`; the UI branch defines version `4` as `0004_product_toppings.sql`. The files have different sizes and different SHA-256 hashes.
- `DECIDED — EVIDENCE SUPPORTED`: The collision is not limited to the version number. UI V9 (`0009_cart_modifier_columns.sql`) adds `cart_items.cheese_id` and `cart_items.sauce_id` referencing UI tables `cheeses` and `sauces`, while nightly V4 already creates both columns referencing global `cheese_options` and `sauce_options`. Renumbering UI V4–V11 without correcting V9 would still fail on a nightly-V4 database.
- `DECIDED — EVIDENCE SUPPORTED`: The SQLx verifier rejects a checksum mismatch for any applied version and rejects any applied version absent from the embedded migrator. The Flyway verifier accepts only V1–V3 and rejects every other Flyway version. These checks make applied history decisive, not cosmetic.
- `DECIDED — EVIDENCE SUPPORTED`: The only actual database history evidence in the repository is for **local disposable QA databases** in the Phase 8 `pizzora-pg18` container. `pizzora_p8_check`, `pizzora_p8cli_fresh`, and `pizzora_p8cli_adopt` are documented and logged as UI V4–V11 databases. `pizzora_p8cli_adopt` also retains Flyway V1–V3 history.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: No repository artifact establishes the applied migration history of any shared, staging, production, or owner-operated database. In particular, no `_sqlx_migrations` or `flyway_schema_history` rows are recorded for Railway staging, the legacy Ktor production database, or the proposed fresh Rust production database.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: CI and local Compose configurations can produce UI-lineage or nightly-lineage databases depending on the checked-out ref, but configuration is not execution proof and the resulting databases are ephemeral or disposable.
- `DECIDED — EVIDENCE SUPPORTED`: A repository configuration risk exists: `.railway/railway.ts` defines a production pre-deploy `pizzora-api --migrate-only`, while `infra/RUNBOOK.md` says production remains Flyway V1–V3 parity and expects `applied_or_verified_versions: [1, 2, 3]`. Applying that configuration would make the production database's V4 lineage depend on the deployed image. No evidence shows that it was applied.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: UD-06 cannot be marked `RESOLVED — EVIDENCE SUFFICIENT` on repository evidence alone. The correct verdict is `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`.
- `DECIDED — EVIDENCE SUPPORTED`: UD-05 remains conditional and unapproved. No V12–V19 migration may be created, renamed, edited, or deployed on the strength of this audit.

---

## 2. Scope, constraints, and non-authorization

### 2.1 In scope

1. Identify the SQLx and Flyway migration files present at the reviewed refs.
2. Hash and compare the shared V1–V3 baseline and the conflicting V4–V11 files.
3. Inspect the migrator's applied-history enforcement and failure behavior.
4. Inventory every environment category evidenced by the repository.
5. Classify each environment's V4+ lineage only where evidence supports a classification.
6. Distinguish repository evidence from actual database evidence.
7. Provide a safe, read-only owner evidence request.
8. State the effect on UD-05 and the V12–V19 proposal.

### 2.2 Out of scope and prohibited actions

- No connection to production, staging, CI, local, or backup PostgreSQL.
- No `psql`, `pg_dump`, `pg_restore`, migration runner, preflight command, or SQL execution.
- No secret, credential, connection-string, or environment-variable value access.
- No migration creation, edit, renumber, repair, rollback, or deployment.
- No schema, code, workflow, runbook, or configuration edit.
- No branch switch, commit, push, merge, rebase, reset, tag, or pull request.
- No claim that repository presence proves application.
- No claim that a documented environment exists or has a particular history without evidence.

### 2.3 Authorization boundary

This document is an audit artifact. It does not authorize implementation, database access, migration renumbering, staging deployment, production cutover, or Ktor retirement. A separate owner authorization is required before any read-only database collection or migration work.

---

## 3. Evidence method and confidence levels

### 3.1 Sources inspected

| Source class | Examples | Use in this audit |
|---|---|---|
| Git refs and commit metadata | `origin/nightly`, `origin/ui-ux-changes`, `integration/nightly-ui-ux-phased`, `origin/main` | Establish the exact baseline and ancestry |
| Migration files | `rust/crates/pizzora-db/migrations/`, `backend/src/main/resources/db/migration/` | Inventory, hashes, table/column/constraint analysis |
| Migrator source | `rust/crates/pizzora-db/src/migrator.rs` | Applied-history enforcement, adoption rules, invariant checks |
| Committed QA logs | `qa-artifacts/phase8/migrations/` | Actual local database history evidence |
| CI workflow definitions | `.github/workflows/security-and-ci.yml`, `.github/workflows/publish-rust-backend.yml`, `.github/workflows/publish-backend.yml` | Ephemeral environment intent and commands |
| Infrastructure definitions | `infra/docker-compose*.yml`, `.railway/railway.ts`, `.railway/railway.template.ts` | Environment inventory and deployment intent |
| Runbooks and phase documents | `infra/RUNBOOK.md`, `docs/PHASE8_*.md`, `docs/PHASE9_*.md` | Environment names, cutover assumptions, known gaps |

### 3.2 Confidence levels

| Level | Meaning | Examples in this audit |
|---|---|---|
| E1 — Verified source | File content, hash, Git object, or source logic inspected directly | Migration hashes; `verify_existing_sqlx_migrations()` logic |
| E2 — Committed execution evidence | A committed log records a real command, timestamp, database name, and output | `p8cli_fresh_verify.log`; `p8cli_adopt_verify.log` |
| E3 — Configuration intent | A workflow or Compose/Railway file says what would run, but no run artifact exists | CI Stage 4 service; `.railway/railway.ts` pre-deploy |
| E4 — Owner attestation | A named owner or DBA states the database identity and applied history | **Missing for every shared environment** |

### 3.3 Rules applied

- Repository presence of a migration is not evidence that it was applied.
- A workflow definition is not evidence that a workflow ran successfully.
- A documented environment name is not evidence that the environment exists.
- A local QA database is not evidence about a shared staging or production database.
- A table name or table count is supporting evidence, not a substitute for history rows and checksums.
- Where evidence is absent, the classification is `UNKNOWN`, not an optimistic guess.

---

## 4. Repository baseline

### 4.1 Exact refs

| Ref | Commit | Role |
|---|---|---|
| `origin/nightly` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Nightly builder lineage |
| `integration/nightly-ui-ux-phased` | `29c79167b571959180b0a3becc9ba99c0aea55f0` | Integration baseline; tree-equal to `origin/nightly` |
| `origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` | UI modifier lineage |
| `origin/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` | Production-promotion baseline |

### 4.2 Migration locations

| Location | Owner | Versions present at reviewed refs |
|---|---|---|
| `backend/src/main/resources/db/migration/` | Legacy Ktor / Flyway | `V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, `V3__hot_path_indexes.sql` |
| `rust/crates/pizzora-db/migrations/` on nightly | Rust / SQLx | `0001`–`0003` plus `0004_custom_pizza_builder.sql` |
| `rust/crates/pizzora-db/migrations/` on UI | Rust / SQLx | `0001`–`0003` plus `0004_product_toppings.sql` through `0011_modifier_indexes.sql` |

### 4.3 Baseline facts

- `DECIDED — EVIDENCE SUPPORTED`: Flyway V1–V3 and SQLx `0001`–`0003` are byte-identical across nightly, UI, integration, and main. The shared hashes are recorded in Section 5.1.
- `DECIDED — EVIDENCE SUPPORTED`: The UI branch deletes nightly `0004_custom_pizza_builder.sql` and adds `0004_product_toppings.sql` plus `0005`–`0011`. The diff is not additive at the version level.
- `DECIDED — EVIDENCE SUPPORTED`: Before this audit, the working tree contained only the three pre-existing untracked architecture documents. This audit adds `docs/UD06_MIGRATION_HISTORY_AUDIT.md`; no source, migration, workflow, or infrastructure file is modified.

---

## 5. Migration lineage inventory

### 5.1 Shared V1–V3 baseline

| Version | SQLx file | Flyway file | SHA-256 | Flyway CRC-32 |
|---|---|---|---|---|
| V1 | `rust/crates/pizzora-db/migrations/0001_core_schema.sql` | `backend/src/main/resources/db/migration/V1__core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | `-1549990012` |
| V2 | `rust/crates/pizzora-db/migrations/0002_seed_rbac_and_settings.sql` | `backend/src/main/resources/db/migration/V2__seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | `-1701246598` |
| V3 | `rust/crates/pizzora-db/migrations/0003_hot_path_indexes.sql` | `backend/src/main/resources/db/migration/V3__hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | `-1177665950` |

`DECIDED — EVIDENCE SUPPORTED`: V1 creates 46 core tables. V2 seeds RBAC and settings. V3 creates 13 hot-path indexes. These files are immutable under the current architecture recommendation.

### 5.2 Nightly V4 lineage

| Version | File | SHA-256 | Tables / objects added |
|---|---|---|---|
| V4 | `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql` | `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | `pizza_size_rules`, `cheese_options`, `cheese_recipes`, `sauce_options`, `sauce_recipes`, `product_included_toppings`; builder columns on `products`, `crust_options`, `toppings`, `cart_items`, `cart_item_toppings`, `order_items` |

Key nightly V4 facts:

- `DECIDED — EVIDENCE SUPPORTED`: Adds `cart_items.cheese_id UUID REFERENCES cheese_options(id)` and `cart_items.sauce_id UUID REFERENCES sauce_options(id)`.
- `DECIDED — EVIDENCE SUPPORTED`: Adds `cart_items.extra_cheese`, `extra_sauce`, `is_half_and_half`, right-side product/variant/sauce columns, `removed_included_topping_ids`, and `configuration_signature`.
- `DECIDED — EVIDENCE SUPPORTED`: Adds placement and quantity to `cart_item_toppings` and changes its primary key to `(cart_item_id, topping_id, placement)`.
- `DECIDED — EVIDENCE SUPPORTED`: Adds `order_items.customization_snapshot` and `price_breakdown_snapshot`; it does not add `order_items.cheese_id` or `order_items.sauce_id`.
- `DECIDED — EVIDENCE SUPPORTED`: The nightly V4 file is documented in `docs/CUSTOM_PIZZA_BUILDER.md` as statically reviewed, but that document explicitly says `cargo`, `rustc`, `psql`, and `git` were not available in that environment. No committed nightly database history log was found.

### 5.3 UI V4–V11 lineage

| Version | File | SHA-256 | Tables / objects added |
|---|---|---|---|
| V4 | `rust/crates/pizzora-db/migrations/0004_product_toppings.sql` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | `product_toppings` join table plus cross-product seed |
| V5 | `rust/crates/pizzora-db/migrations/0005_cheeses.sql` | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | `cheeses` (product-scoped) |
| V6 | `rust/crates/pizzora-db/migrations/0006_sauces.sql` | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | `sauces` (product-scoped) |
| V7 | `rust/crates/pizzora-db/migrations/0007_standard_toppings.sql` | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | `standard_toppings` (product-scoped) |
| V8 | `rust/crates/pizzora-db/migrations/0008_half_and_half.sql` | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | `half_and_half_configs` (product-scoped) |
| V9 | `rust/crates/pizzora-db/migrations/0009_cart_modifier_columns.sql` | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | 6 columns on `cart_items` |
| V10 | `rust/crates/pizzora-db/migrations/0010_order_modifier_columns.sql` | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | 11 columns on `order_items`; no FKs |
| V11 | `rust/crates/pizzora-db/migrations/0011_modifier_indexes.sql` | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | 12 lookup/partial/GIN indexes |

Key UI facts:

- `DECIDED — EVIDENCE SUPPORTED`: UI V9 adds `cart_items.cheese_id UUID REFERENCES cheeses(id)` and `cart_items.sauce_id UUID REFERENCES sauces(id)`.
- `DECIDED — EVIDENCE SUPPORTED`: UI V9 also adds `standard_topping_ids`, `half_and_half_config_id`, `half_and_half_left_topping_ids`, and `half_and_half_right_topping_ids` to `cart_items`.
- `DECIDED — EVIDENCE SUPPORTED`: UI V10 adds `order_items.variant_id`, `crust_id`, `cheese_id`, `sauce_id`, `topping_ids`, `standard_topping_ids`, `standard_topping_removed_ids`, `half_and_half_config_id`, left/right topping arrays, and `modifiers_snapshot`. It deliberately adds no foreign keys on modifier IDs.
- `DECIDED — EVIDENCE SUPPORTED`: UI V11 creates indexes including `idx_cart_items_cheese`, `idx_cart_items_sauce`, `idx_cart_items_half_and_half`, `idx_cart_items_standard_toppings_gin`, `idx_order_items_cheese`, `idx_order_items_sauce`, and `idx_order_items_modifiers_gin`.
- `DECIDED — EVIDENCE SUPPORTED`: UI V4–V8 create five new tables. With the 46-table baseline, a fully applied UI database has 51 application tables. A fully applied nightly database has 52. A database containing both catalogs would have 57, but the migrator cannot reach that state through normal version ordering because of the V4 collision.

### 5.4 Applied-version profile implied by each lineage

| Profile | `flyway_schema_history` | `_sqlx_migrations` | Application tables |
|---|---|---|---|
| Flyway V1–V3 only (legacy Ktor) | V1–V3 plus optional `SCHEMA` row | Absent | 46 |
| Nightly SQLx fresh | Absent | V1–V4 | 52 |
| Nightly SQLx adopted from Flyway | V1–V3 retained | V1–V4 | 52 |
| UI SQLx fresh | Absent | V1–V11 | 51 |
| UI SQLx adopted from Flyway | V1–V3 retained | V1–V11 | 51 |
| Proposed renumbered fresh | Absent | V1–V19 (if approved) | 57 provisional |
| Proposed renumbered nightly upgrade | Absent or V1–V3 retained | V1–V4 plus V12–V19 (if approved) | 57 provisional |

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The 57-table figure is provisional. It counts both global and product-scoped catalogs and is not an approved schema target. UD-03 still governs whether any product-scoped catalog is retained.

---

## 6. Collision and incompatibility analysis

### 6.1 Version-level collision

| Fact | Evidence | Consequence |
|---|---|---|
| Both lineages use SQLx version `4` | Nightly `0004_custom_pizza_builder.sql`; UI `0004_product_toppings.sql` | A database cannot contain both files as version `4` |
| The files have different SHA-256 hashes | `cf787c71…9149ec1` vs `39a079bd…c92a263` | SQLx checksum validation distinguishes them |
| UI adds V5–V11 after its V4 | UI migration directory | UI V5–V11 are unreachable through the migrator on a nightly-V4 database |
| Nightly has no V5–V11 | Nightly migration directory | A nightly-V4 database has no applied versions 5–11 |

### 6.2 Checksum and unknown-version enforcement

`DECIDED — EVIDENCE SUPPORTED`: `verify_existing_sqlx_migrations()` in `rust/crates/pizzora-db/src/migrator.rs` does all of the following:

1. Reads every `_sqlx_migrations` row.
2. Rejects any row with `success = FALSE`.
3. Rejects a checksum mismatch for a version present in the embedded `MIGRATOR`.
4. Rejects any applied version not present in the embedded `MIGRATOR` with `manual DBA intervention required`.

`DECIDED — EVIDENCE SUPPORTED`: `verify_flyway_history()` accepts only versions `1`, `2`, and `3`, rejects failed rows, rejects duplicate versions, and pins the expected script names and CRC-32 checksums. An applied Flyway V4+ row is not adoptable.

### 6.3 Column-level collision

| Object | Nightly V4 | UI V9 | Compatibility |
|---|---|---|---|
| `cart_items.cheese_id` | Exists, FK to `cheese_options(id)` | `ADD COLUMN cheese_id ... REFERENCES cheeses(id)` | Not compatible; duplicate column or conflicting FK target |
| `cart_items.sauce_id` | Exists, FK to `sauce_options(id)` | `ADD COLUMN sauce_id ... REFERENCES sauces(id)` | Not compatible; duplicate column or conflicting FK target |
| `cart_items.standard_topping_ids` | Absent | Added as JSONB default `[]` | Additive, but semantics depend on UD-03/UD-04 |
| `cart_items.half_and_half_config_id` | Absent | Added, FK to `half_and_half_configs(id)` | Additive, but introduces a product-scoped config identity |
| `order_items.cheese_id` / `sauce_id` | Absent | Added without FKs | Additive; historical-order intent is explicit |
| `order_items.modifiers_snapshot` | Absent | Added JSONB default `{}` | Additive |

### 6.4 Semantic catalog collision

- `DECIDED — EVIDENCE SUPPORTED`: Nightly treats `cheese_options` and `sauce_options` as global catalog identities, with `cheese_recipes` and `sauce_recipes` referencing them.
- `DECIDED — EVIDENCE SUPPORTED`: UI treats `cheeses` and `sauces` as product-scoped identities, with no recipe linkage in V5/V6.
- `DECIDED — EVIDENCE SUPPORTED`: The current UD-03 scope direction preserves the nightly global identity and defers the full inventory/recipe redesign.
- `UNRESOLVED — MORE EVIDENCE REQUIRED`: The UI-to-global mapping inventory and any non-identity product overlay are not complete. Renumbering alone cannot resolve this semantic difference.

### 6.5 Failure modes by starting state

| Starting database state | Deploy nightly-V4 binary | Deploy UI-V4–V11 binary | Deploy renumbered V12–V19 binary (nightly V4 preserved) |
|---|---|---|---|
| Empty | Fresh V1–V4 | Fresh V1–V11 | Fresh V1–V19, if implemented |
| Flyway V1–V3 only | Adopt, then V4 | Adopt, then V4–V11 | Adopt, then V4, V12–V19 |
| Nightly V4 applied | Resume if checksums match | **Fail at V4 checksum** | Resume V4, then V12–V19 |
| UI V4–V11 applied | **Fail at V4 checksum** | Resume if checksums match | **Fail on unknown versions 4–11** |
| Mixed/manual history | **Fail** | **Fail** | **Fail** |
| Unknown/no history table | Unsafe unless empty | Unsafe unless empty | Unsafe unless empty |

`DECIDED — EVIDENCE SUPPORTED`: Renumbering UI V4–V11 to V12–V19 is safe only for databases that never applied UI V4–V11. It is not a repair for a UI-applied database.

---

## 7. Environment inventory

The repository evidences the following environment categories. This is an inventory of **possible** environments, not proof that each exists or has the stated history.

| ID | Environment | Repository evidence | Expected V4+ profile | Actual applied-history evidence | Persistence |
|---|---|---|---|---|---|
| ENV-01 | GitHub Actions ephemeral PostgreSQL, Stage 4 integration | `.github/workflows/security-and-ci.yml` service `postgres:18-alpine`; `cargo test ... --ignored` | Ref-dependent: nightly V4 on nightly; UI V4–V11 on UI | No committed CI run log or retained database | Ephemeral; destroyed with runner |
| ENV-02 | GitHub Actions publish-workflow smoke PostgreSQL, Rust | `.github/workflows/publish-rust-backend.yml` service; `RUN_MIGRATIONS_ON_STARTUP=true` | Ref-dependent; current UI image would apply UI V4–V11 | No committed smoke log or retained database | Ephemeral |
| ENV-03 | GitHub Actions publish-workflow smoke PostgreSQL, Ktor | `.github/workflows/publish-backend.yml` service; `RUN_MIGRATIONS_ON_STARTUP=true` | Flyway V1–V3 | No committed smoke log or retained database | Ephemeral |
| ENV-04 | Local Compose Ktor development database | `infra/docker-compose.yml` service `postgres:16-alpine`, volume `pizzora_pgdata` | Flyway V1–V3 if Ktor starts | None | Local; per-developer; disposable |
| ENV-05 | Local Compose Rust staging database | `infra/docker-compose.rust-staging.yml` service `pizzora-rust-staging-pg18`, volume `pizzora_rust_staging_pg18` | UI V4–V11 if started from the UI branch; nightly V4 from nightly | None | Local; disposable |
| ENV-06 | Phase 8 local QA database `pizzora_p8_check` | `qa-artifacts/phase8/migrations/FRESH_SCHEMA_REPORT.md` | UI V4–V11 | **Confirmed UI V1–V11, 51 tables** | Local container `pizzora-pg18`; disposable |
| ENV-07 | Phase 8 local CLI fresh database `pizzora_p8cli_fresh` | `qa-artifacts/phase8/migrations/PHASE8_MIGRATION_CLI_EVIDENCE.md`; `p8cli_fresh_verify.log` | UI V4–V11 | **Confirmed `_sqlx_migrations` 1–11, all `success = t`** | Local container; disposable |
| ENV-08 | Phase 8 local CLI adoption database `pizzora_p8cli_adopt` | Same evidence; `p8cli_adopt_verify.log` | UI V4–V11 over Flyway V1–V3 | **Confirmed `_sqlx_migrations` 1–11 and retained `flyway_schema_history`** | Local container; disposable |
| ENV-09 | Phase 8 local runtime QA database `pizzora` | `PHASE8_MIGRATION_CLI_EVIDENCE.md` says the running API used it and the CLI did not touch it | Likely UI V4–V11 | None; not queried in the committed logs | Local container; disposable |
| ENV-10 | Railway staging PostgreSQL `pizzora-rust-staging-pg18` | `infra/RUNBOOK.md` Section 9; `infra/.env.rust-staging.example`; Phase 9 staging sequence | UI V4–V11 if the Phase 8 candidate was migrated there | **None** | Shared staging; must be attested |
| ENV-11 | Railway production legacy Ktor PostgreSQL, project `bubbly-peace` | `infra/RUNBOOK.md`; `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`; `.railway/railway.ts` | Repository expectation: Flyway V1–V3 only. `.railway/railway.ts` pre-deploy could apply the deployed image's V4 lineage | **None** | Shared production; must be attested |
| ENV-12 | Proposed fresh Rust production database | Phase 9 decision `D9-04`; Section 11.1 of the retirement plan | Fresh V1–V11 or V1–V19, depending on the approved sequence | None; no database is evidenced as provisioned | Target only; not created |
| ENV-13 | Legacy Ktor backend unit-test databases | `qa-artifacts/phase8/unit-test-xml/backend/*.xml` show Flyway creating schema history | Flyway V1–V3 | Test-local logs only | Ephemeral |

`DECIDED — EVIDENCE SUPPORTED`: ENV-06, ENV-07, and ENV-08 are the only environments with committed, database-level applied-history evidence. All three are local and disposable.

---

## 8. Environment classification and applied-history matrix

### 8.1 Classification rules

| Classification | Meaning |
|---|---|
| `NIGHTLY_V4_LINEAGE` | Evidence shows nightly V4 applied and no UI V4–V11 |
| `UI_V4_V11_LINEAGE` | Evidence shows UI V4–V11 applied |
| `FRESH_DATABASE` | Empty database or target with no applied history |
| `MIXED_LINEAGE` | Evidence shows both lineages, manual history, or an unresolved combination |
| `UNKNOWN` | No evidence sufficient to classify |

A Flyway V1–V3-only database is recorded as `UNKNOWN` for V4+ purposes because the five classifications describe V4+ lineage. Its expected profile is stated separately.

### 8.2 Classification table

| ID | Environment | Classification | Basis | Does it constrain V12–V19? |
|---|---|---|---|---|
| ENV-01 | CI Stage 4 ephemeral PostgreSQL | `UNKNOWN` | Configuration only; ref-dependent; no retained history | No; ephemeral |
| ENV-02 | CI Rust publish smoke PostgreSQL | `UNKNOWN` | Configuration only; no retained history | No; ephemeral |
| ENV-03 | CI Ktor publish smoke PostgreSQL | `UNKNOWN` | Configuration only; Flyway V1–V3 expected | No; ephemeral |
| ENV-04 | Local Compose Ktor DB | `UNKNOWN` | Per-developer; no history | No; disposable |
| ENV-05 | Local Compose Rust staging DB | `UNKNOWN` | No run evidence | No; disposable |
| ENV-06 | Local `pizzora_p8_check` | `UI_V4_V11_LINEAGE` | Committed report: UI V1–V11, 51 tables | No; disposable |
| ENV-07 | Local `pizzora_p8cli_fresh` | `UI_V4_V11_LINEAGE` | Committed `_sqlx_migrations` 1–11 query | No; disposable |
| ENV-08 | Local `pizzora_p8cli_adopt` | `UI_V4_V11_LINEAGE` | Committed `_sqlx_migrations` 1–11 and Flyway V1–V3 query | No; disposable |
| ENV-09 | Local runtime QA `pizzora` | `UNKNOWN` | Not queried | No; disposable |
| ENV-10 | Railway staging | `UNKNOWN` | No applied-history artifact; no staging sign-off | **Yes; must be attested** |
| ENV-11 | Railway production legacy Ktor DB | `UNKNOWN` | No applied-history artifact; repository expectation is Flyway V1–V3 only | **Yes; highest risk** |
| ENV-12 | Proposed fresh Rust production DB | `FRESH_DATABASE` | Target only; no provisioned database evidenced | Yes, as the clean path |
| ENV-13 | Ktor unit-test databases | `UNKNOWN` | Test-local; Flyway V1–V3 expected | No; ephemeral |

### 8.3 Applied-history evidence matrix

| Environment | Migration files | CI/Compose config | Committed execution log | `_sqlx_migrations` rows | `flyway_schema_history` rows | Owner attestation |
|---|---|---|---|---|---|---|
| ENV-01 CI Stage 4 | Yes | Yes | No | No | No | No |
| ENV-02 CI Rust smoke | Yes | Yes | No | No | No | No |
| ENV-03 CI Ktor smoke | Yes | Yes | No | No | No | No |
| ENV-04 local Ktor Compose | Yes | Yes | No | No | No | No |
| ENV-05 local Rust staging | Yes | Yes | No | No | No | No |
| ENV-06 `pizzora_p8_check` | Yes | Yes | Yes | Report only | N/A | No |
| ENV-07 `pizzora_p8cli_fresh` | Yes | Yes | Yes | **Yes** | N/A | No |
| ENV-08 `pizzora_p8cli_adopt` | Yes | Yes | Yes | **Yes** | **Yes** | No |
| ENV-09 local runtime `pizzora` | Yes | Yes | No | No | No | No |
| ENV-10 Railway staging | Yes | Yes | No | No | No | **No** |
| ENV-11 Railway production | Yes | Yes | No | No | No | **No** |
| ENV-12 fresh production target | Yes | Yes | No | No | No | No |
| ENV-13 Ktor unit tests | Yes | Yes | Test XML | No | Test-local | No |

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The matrix has no owner attestation column filled for any shared environment. That is the UD-06 blocker.

---

## 9. Findings

| ID | Finding | Classification | Evidence |
|---|---|---|---|
| F-01 | Nightly V4 and UI V4 are different migrations with the same version | `DECIDED — EVIDENCE SUPPORTED` | File hashes in Section 5 |
| F-02 | UI V5–V11 cannot be applied after nightly V4 through the normal migrator | `DECIDED — EVIDENCE SUPPORTED` | V4 checksum mismatch; version uniqueness |
| F-03 | UI V9 duplicates `cart_items.cheese_id` and `sauce_id` with different FK targets | `DECIDED — EVIDENCE SUPPORTED` | Nightly V4 lines 127–137; UI V9 lines 4–10 |
| F-04 | The migrator rejects unknown applied versions and checksum mismatches | `DECIDED — EVIDENCE SUPPORTED` | `migrator.rs` `verify_existing_sqlx_migrations()` |
| F-05 | The Flyway verifier accepts only V1–V3 | `DECIDED — EVIDENCE SUPPORTED` | `migrator.rs` `verify_flyway_history()` |
| F-06 | Local Phase 8 QA databases applied UI V4–V11 | `DECIDED — EVIDENCE SUPPORTED` | `p8cli_fresh_verify.log`; `p8cli_adopt_verify.log`; `FRESH_SCHEMA_REPORT.md` |
| F-07 | No shared environment has committed applied-history rows | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Section 8.3 |
| F-08 | Railway staging history is not evidenced | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No staging log, sign-off, or query output |
| F-09 | Railway production history is not evidenced | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No production query output; Phase 9 says no production evidence |
| F-10 | `.railway/railway.ts` can apply SQLx V4+ in production while the runbook expects V1–V3 parity | `UNRESOLVED — MORE EVIDENCE REQUIRED` | `.railway/railway.ts` lines 27–30; `infra/RUNBOOK.md` lines 250, 280 |
| F-11 | No evidence shows nightly V4 was applied to any real database | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Nightly docs describe static review only |
| F-12 | The proposed fresh production database is a target, not an existing database | `DECIDED — EVIDENCE SUPPORTED` | Phase 9 `D9-04`; no provisioning evidence |
| F-13 | Renumbering UI V4–V11 to V12–V19 would make a UI-applied database fail on unknown versions 4–11 | `DECIDED — EVIDENCE SUPPORTED` | `verify_existing_sqlx_migrations()` unknown-version branch |
| F-14 | Repository presence and documentation claims are not applied-history proof | `DECIDED — EVIDENCE SUPPORTED` | Method in Section 3 |

---

## 10. Decision impact

### 10.1 UD-06 status

`UNRESOLVED — MORE EVIDENCE REQUIRED`: UD-06 asks whether UI V4–V11 were applied to any real database. The audit answers only the repository part: the only confirmed applications are local disposable QA databases. It cannot answer the shared-environment part.

### 10.2 UD-05 status

`RECOMMENDED — OWNER APPROVAL REQUIRED`, still conditional: The V12–V19 reissue remains a viable proposal only if no shared database has UI V4–V11 applied. UD-05 cannot be approved on the current evidence.

### 10.3 Decision table

| Owner evidence outcome | UD-06 result | Effect on V12–V19 |
|---|---|---|
| Every shared database has no `_sqlx_migrations` or has nightly V4 only | `RESOLVED — EVIDENCE SUFFICIENT` | Option A may proceed to design review, subject to UD-03 and V17 correction |
| One or more shared databases have UI V4–V11 | `RESOLVED — EVIDENCE SUFFICIENT` for the fact, but requires a database-specific plan | Renumbering alone is unsafe; stop and design reconciliation or fresh-database cutover |
| A database has mixed/manual history | `RESOLVED — EVIDENCE SUFFICIENT` for the fact, but `MIXED_LINEAGE` | Stop; DBA plan required; do not renumber |
| No owner evidence | `PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` | UD-05 remains blocked |
| Owner cannot identify all databases | `BLOCKED — CRITICAL EVIDENCE MISSING` | UD-05 remains blocked; inventory gap is itself a risk |

### 10.4 What the audit does not decide

- It does not decide whether UI product-scoped catalogs are retained.
- It does not decide the UD-03 resolver mapping.
- It does not approve the corrected V17 DDL.
- It does not approve a fresh production database or a cutover.
- It does not authorize any migration file change.

---

## 11. Read-only owner evidence request

### 11.1 Required owner actions

1. Name a responsible owner or DBA for each non-local environment.
2. Authorize read-only collection under a separate scope.
3. Identify every PostgreSQL database that could receive or has received a PIZZORA migration, including backups and restored copies.
4. State which environments are disposable and which must be preserved.
5. Provide the query output described below, with database identity, timestamp, role, and command.

### 11.2 Safety rules for collection

- Use a read-only transaction: `BEGIN TRANSACTION READ ONLY;` and `SET TRANSACTION READ ONLY;`.
- Run only `SELECT`, `SHOW`, and catalog queries.
- Do not run `--migrate-only`, `--preflight-only`, Flyway, SQLx, `pg_dump`, `pg_restore`, or any DDL/DML.
- Do not paste passwords, connection strings, tokens, or secret values into the evidence package.
- Redact hostnames only if the owner's security policy requires it; retain a stable environment identifier.
- Capture the exact query text and raw output, not a summary.

### 11.3 Identity query

```sql
SELECT
  current_database() AS database_name,
  current_user AS database_role,
  inet_server_addr() AS server_address,
  inet_server_port() AS server_port,
  version() AS server_version,
  now() AS collected_at_utc;
```

### 11.4 History-table existence

```sql
SELECT
  to_regclass('public.flyway_schema_history') AS flyway_history,
  to_regclass('public._sqlx_migrations') AS sqlx_history;
```

### 11.5 Flyway history

```sql
SELECT
  installed_rank,
  version,
  description,
  type,
  script,
  checksum,
  success,
  installed_on
FROM flyway_schema_history
ORDER BY installed_rank;
```

Expected baseline checksums:

| Version | Script | Expected CRC-32 |
|---|---|---|
| 1 | `V1__core_schema.sql` | `-1549990012` |
| 2 | `V2__seed_rbac_and_settings.sql` | `-1701246598` |
| 3 | `V3__hot_path_indexes.sql` | `-1177665950` |

Any Flyway version other than `1`, `2`, or `3` is a finding that must be reported before any migration decision.

### 11.6 SQLx history

```sql
SELECT
  version,
  description,
  success,
  encode(checksum, 'hex') AS checksum_hex,
  installed_on,
  execution_time
FROM _sqlx_migrations
ORDER BY version;
```

Expected SQLx SHA-384 checksums:

| Version | File | Expected SHA-384 |
|---|---|---|
| 1 | `0001_core_schema.sql` | `45b56ecf90fbe9725f1889ffdd69468e267a751046343fd044f02ad5e08ce56be8e109bde02ec7be585421d331513083` |
| 2 | `0002_seed_rbac_and_settings.sql` | `5f0b171563f02fb94b15538e245ed3cfe22da95fe9d8ceeb166b9f84b0a5c3aa8cf5358a342c520f52b8d05af4767735` |
| 3 | `0003_hot_path_indexes.sql` | `c9a182143a2b52f02b7d424ebf5f039e2bef1001fbef45060fe86edd520ed2333648ba249337f4f5986a2e8debd04d63` |
| 4 (nightly) | `0004_custom_pizza_builder.sql` | `614ce24c4a033998c4feba7928230047f7e66bcd0924667d0311b9003e1170d6c60bebf00ab394e8adbb8bb459e25557` |
| 4 (UI) | `0004_product_toppings.sql` | `db6a990ccd42494e94508d1304b3d2728cbabd19c1f457475b58921994fc21dc9a1388770e2f6704fe080ce94d4eba61` |
| 5 (UI) | `0005_cheeses.sql` | `7fb8e6dc6e9a5e384abe5f614650e8f5585b58088ea779f08bfb4480680d15dc3c4a70094087daba5584906eff443196` |
| 6 (UI) | `0006_sauces.sql` | `e1526561e17b0d28669f210ba2ce717de4ee716ed02ae9b8128327e14b008385442621403da5fa7d8a30a097704a4a4b` |
| 7 (UI) | `0007_standard_toppings.sql` | `bc82ed72bf858bbc3f711d908a932f9b41163a2f6f8c2aad86bb0e11b688d60cd6cbd2956342d89294774b23299cbc54` |
| 8 (UI) | `0008_half_and_half.sql` | `cc6e98bc4fbd6e81f48dcfe49da79e134f86a1043670455cc6c471f12c2568f07fedd96622bc8e4995bcc23f3b32237f` |
| 9 (UI) | `0009_cart_modifier_columns.sql` | `3922aeb1ebd1b9608084b3ef4eb271e8a10d01870844ae7b16512be413bbab4176d07ff1be756ddf42c37a6482bbf418` |
| 10 (UI) | `0010_order_modifier_columns.sql` | `b825bafb1d28b56b292840d4751e49259bd38662573845f78314d38c9b22f024f656ca5f7bab2aa2a864d46bf32a5053` |
| 11 (UI) | `0011_modifier_indexes.sql` | `c35ab437695c4be1a2e62839ff5903a51d0034160905adcd0dc87db43316e5499f7a2e05335381517762062338f61d89` |

A version row that matches none of these hashes is a lineage finding, not a formatting issue.

### 11.7 Schema discriminators

```sql
SELECT
  to_regclass('public.pizza_size_rules') AS nightly_v4_size_rules,
  to_regclass('public.cheese_options') AS nightly_v4_cheese_options,
  to_regclass('public.sauce_options') AS nightly_v4_sauce_options,
  to_regclass('public.product_toppings') AS ui_v4_product_toppings,
  to_regclass('public.cheeses') AS ui_v5_cheeses,
  to_regclass('public.sauces') AS ui_v6_sauces,
  to_regclass('public.standard_toppings') AS ui_v7_standard_toppings,
  to_regclass('public.half_and_half_configs') AS ui_v8_half_and_half;
```

### 11.8 Decisive cart foreign-key check

```sql
SELECT
  conname,
  pg_get_constraintdef(oid) AS definition
FROM pg_constraint
WHERE conrelid = 'public.cart_items'::regclass
  AND contype = 'f'
  AND (
    pg_get_constraintdef(oid) ILIKE '%cheese%'
    OR pg_get_constraintdef(oid) ILIKE '%sauce%'
  )
ORDER BY conname;
```

Interpretation:

- FK to `cheese_options` / `sauce_options` supports nightly V4.
- FK to `cheeses` / `sauces` supports UI V4–V9.
- Both pairs on the same database indicate manual or mixed history and require a DBA plan.

### 11.9 Column check

```sql
SELECT
  column_name,
  data_type,
  is_nullable,
  column_default
FROM information_schema.columns
WHERE table_schema = 'public'
  AND table_name = 'cart_items'
  AND column_name IN (
    'cheese_id',
    'sauce_id',
    'standard_topping_ids',
    'half_and_half_config_id',
    'half_and_half_left_topping_ids',
    'half_and_half_right_topping_ids'
  )
ORDER BY column_name;
```

### 11.10 Table count and table inventory

```sql
SELECT COUNT(*) AS public_base_tables
FROM information_schema.tables
WHERE table_schema = 'public'
  AND table_type = 'BASE TABLE';

SELECT table_name
FROM information_schema.tables
WHERE table_schema = 'public'
  AND table_type = 'BASE TABLE'
ORDER BY table_name;
```

Expected counts are supporting evidence only: 46 baseline, 51 UI, 52 nightly, 57 provisional combined. A count alone does not prove lineage.

### 11.11 Evidence package format

For each environment, provide:

1. Environment identifier and owner.
2. Database identity from Section 11.3.
3. Raw output of Sections 11.4–11.10.
4. The exact command used and whether the transaction was read-only.
5. A statement of whether the database is disposable, restorable, or production-protected.
6. The name and role of the person who collected the evidence.
7. The date and time in UTC.

---

## 12. Risks and failure modes

| Risk | Trigger | Impact | Mitigation |
|---|---|---|---|
| Renumbered binary deployed to a UI-applied database | UI V4–V11 applied, then V12–V19 binary starts | `_sqlx_migrations` contains unknown versions 4–11; startup fails with manual-intervention error | Attest history first; if UI lineage exists, design a database-specific plan |
| Nightly binary deployed to a UI-applied database | UI V4–V11 applied, nightly V4 binary starts | V4 checksum mismatch; startup fails | Attest history first; never mix binaries |
| UI binary deployed to a nightly-V4 database | Nightly V4 applied, UI binary starts | V4 checksum mismatch; startup fails | Attest history first; keep nightly V4 immutable |
| UI V9 applied to a nightly-V4 database after renumbering | V9 duplicate columns not corrected | Duplicate column or conflicting FK target; migration aborts | Correct or omit V17; preserve global FK model |
| Production pre-deploy applies SQLx V4+ unexpectedly | `.railway/railway.ts` applied without reconciling the runbook | Production leaves Flyway V1–V3 parity; rollback assumptions change | Reconcile runbook and Railway config before any deploy; require owner approval |
| Staging treated as disposable without attestation | Staging database reused or restored into production | Unknown lineage propagates | Attest staging; keep staging and production isolated |
| Backup restored into the wrong lineage | Backup from UI lineage restored under nightly binary, or vice versa | Startup failure or silent schema mismatch | Record backup lineage and checksums with every backup |
| Manual `flyway repair` or `_sqlx_migrations` edit | Operator tries to bypass checksum failure | Corrupts history; destroys auditability | Forbid manual repair; require DBA plan and owner approval |
| Documentation treated as database evidence | A runbook or phase report says V1–V3 or V1–V11 | Wrong migration decision | Require history rows and checksums, not prose |

---

## 13. Resolution criteria and verdict

### 13.1 Criteria for `UD-06 RESOLVED — EVIDENCE SUFFICIENT`

All of the following must be true:

1. A named owner or DBA attests to every non-local PostgreSQL database that could contain PIZZORA schema.
2. Each database has an identity record and read-only history output.
3. Each `_sqlx_migrations` row matches a known lineage checksum, or the table is absent.
4. Each `flyway_schema_history` row is V1–V3 with the pinned checksums, or the table is absent.
5. Schema discriminators and the `cart_items` FK target agree with the history rows.
6. The owner states whether any environment is disposable or must be preserved.
7. No unexplained database, backup, or restored copy remains outside the inventory.

### 13.2 Verdict

`UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`

Reason: The repository evidence is sufficient to establish the collision, the local UI-lineage QA databases, and the absence of shared-environment history artifacts. It is not sufficient to establish the applied history of Railway staging, the legacy Ktor production database, or any owner-operated database. Without that evidence, UD-05 cannot be approved and V12–V19 cannot be authorized.

### 13.3 What would change the verdict

- If the owner provides complete evidence that no shared database has UI V4–V11, the verdict can move to `UD-06 RESOLVED — EVIDENCE SUFFICIENT`, and Option A can proceed to design review.
- If the owner provides evidence that a shared database has UI V4–V11, the verdict can still be `RESOLVED — EVIDENCE SUFFICIENT` for the fact, but UD-05 must stop and a database-specific reconciliation or fresh-database plan is required.
- If the owner cannot identify all databases, the verdict must move to `UD-06 BLOCKED — CRITICAL EVIDENCE MISSING`.

---

## 14. Owner actions and audit limitations

### 14.1 Owner actions

- [ ] Name the evidence provider and backup provider.
- [ ] Authorize read-only collection under a separate scope.
- [ ] List every non-local PostgreSQL database, including staging, production, backups, and restored copies.
- [ ] Run the Section 11 queries and attach raw output.
- [ ] State which environments are disposable and which are protected.
- [ ] Record whether `.railway/railway.ts` has ever been applied to `bubbly-peace`.
- [ ] Record whether any Railway staging database was migrated with a Phase 8 UI image.
- [ ] Record whether any nightly-V4 database exists outside the repository.
- [ ] Decide whether the fresh Rust production database is the only production target.

### 14.2 Audit limitations

- No database was connected to or queried.
- No secret or connection string was read.
- No CI run artifact was available; workflow definitions prove intent, not execution.
- No Railway build/pre-deploy log, service configuration record, or staging sign-off artifact was found. GitHub deployment records were subsequently located and are analyzed in Section 15; they establish deployment records, not command execution or database state.
- No nightly database execution log was found.
- Local QA logs are historical and were not re-executed.
- Table counts and schema names are supporting evidence, not a substitute for history rows.
- The audit does not establish that any documented environment currently exists.
- The audit does not authorize any migration, deployment, or cutover.

### 14.3 Non-authorization statement

`DECIDED — EVIDENCE SUPPORTED`: This audit creates no migration, schema, code, workflow, or deployment change. It does not approve UD-05, does not authorize V12–V19, and does not authorize production or staging access. Any read-only evidence collection or migration work requires separate owner authorization.

---

## 15. Addendum — Railway deployment-record provenance (2026-11-29)

**Scope**: Read-only GitHub deployments API and exact-SHA Git inspection. No database, Railway build/pre-deploy log, service configuration record, secret, or deployment mutation was accessed. Companion report: `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`. Collection form: `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`.

### 15.1 New evidence

- Thirteen deployment records exist for environment `bubbly-peace / production`, all created by `railway-app[bot]`, from `2026-11-15T10:22:59Z` through `2026-11-20T10:48:37Z`.
- Eight records predate the first Rust migration-bearing commit. Four records have commit trees with Rust V1–V3 (`bb9f30c`, `4a62003`, `8e04514`, `f0da67a`). The latest record, `7939680981`, deploys `415c17b`, whose tree contains nightly V1–V4.
- The first record with a repository pre-deploy is `7802800927` (`00dbad2`, 2026-11-15 11:32:50 UTC), where the deprecated `railway.json` carried the Ktor `java ... --migrate-only` command (added by `4f51d85` at 11:31:28 UTC, deleted by `99cfaeb` at 11:59:08 UTC). The first record with `.railway/railway.ts` is `7803083798` (`ac50195`, 2026-11-15 11:59:53 UTC), also using the Ktor pre-deploy. Rust `pizzora-api --migrate-only` first appears in the deployed tree at `bb9f30c` (2026-11-17 13:53:34 UTC).
- The latest production deployment was created five seconds after `415c17b` was committed, consistent with Railway GitHub auto-deploy.
- No production deployment record exists after 2026-11-20. No staging deployment record exists.
- UI V4–V11 were first added by `897b8f9` on 2026-11-27 11:20:10 UTC on `ui-ux-changes`. That commit is not an ancestor of any deployed SHA, and no deployed SHA contains `0004_product_toppings.sql`.
- `git merge-base origin/main origin/ui-ux-changes` is `f0da67a` (V1–V3 only). The UI branch does not contain `415c17b` (nightly V4).

### 15.2 Effect on prior findings

| Prior item | Effect of new evidence |
|---|---|
| Section 14.2 “No Railway deployment … artifact” | Corrected: deployment records exist; Railway build/pre-deploy logs, config-apply output, service-level deploy records, and database history still do not |
| F-09 “Railway production history is not evidenced” | Refined, still `UNRESOLVED`: deployment records are now evidenced; applied database history is not |
| F-10 “`.railway/railway.ts` can apply SQLx V4+” | Refined, still `UNRESOLVED`: the deployed automated path carried nightly V1–V4, not UI V4–V11; whether the pre-deploy was applied or executed remains unproven |
| ENV-10 Railway staging | Unchanged: `UNKNOWN`; no deployment record or history artifact |
| ENV-11 Railway production | Unchanged: `UNKNOWN`; automated path narrowed to nightly V1–V4, manual/out-of-band path unresolved |
| Section 13.2 verdict | Unchanged: `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` |

### 15.3 Addendum conclusion

`DECIDED — EVIDENCE SUPPORTED`: The documented automated Railway path could not have applied UI V4–V11, because those migrations postdate the last recorded production deployment and are absent from every deployed SHA.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: Deployment records do not prove that the repository pre-deploy was applied to the live service, that it executed, that it succeeded, or that any migration row was written. Manual `railway up`/`railway run`, direct SQL, backup restores, Railway staging, and any non-Railway shared database remain unattested.

The repository-side investigation is complete for the automated path. The remaining evidence is owner-held. The audit therefore remains `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`, and the repository is ready for the owner collection package. This addendum does not resolve UD-06 or authorize UD-05, V12–V19, or any database operation.
