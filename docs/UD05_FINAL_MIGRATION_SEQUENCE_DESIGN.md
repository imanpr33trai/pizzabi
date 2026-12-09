# UD-05 — Final Migration Sequence Design and Reconciliation Plan

| Field | Value |
|---|---|
| Document type | Read-only design specification; no migration executed or created |
| Design date | 2026-11-29 |
| Baseline | `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Companion decision | `docs/OWNER_ARCHITECTURE_DECISIONS.md`; UD-05 remains pending owner approval |
| Companion architecture input | `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` |
| UD-06 companion evidence | `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` |
| UD-05 status | `RECOMMENDED — OWNER APPROVAL REQUIRED`; **not approved** |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED`; owner evidence outstanding |
| Database access | None |
| Migration/DDL executed | None |

> This document finalizes a **proposed** design. It does not authorize, create, rename, edit, or deploy `0012`–`0019`. It does not change application code, APIs, DTOs, Android, Kotlin, Rust runtime behavior, UniFFI, workflows, or deployment configuration.

---

## 1. Executive decision

`RECOMMENDED — OWNER APPROVAL REQUIRED`: Adopt **Option A with mandatory corrections**.

1. `0001_core_schema.sql`, `0002_seed_rbac_and_settings.sql`, and `0003_hot_path_indexes.sql` remain byte-identical and immutable on every branch. The Flyway `V1__`/`V2__`/`V3__` copies remain byte-identical to them.
2. Nightly `0004_custom_pizza_builder.sql` remains the single canonical V4 and remains byte-identical and immutable.
3. UI V4–V11 are **reissued as V12–V19** in their original dependency order. Versions `5`–`11` are deliberately retired in the unified migrator; they are never assigned to another migration.
4. UI V5 (`cheeses`) and UI V6 (`sauces`) are **redesigned as non-identity product overlays** referencing canonical `cheese_options`/`sauce_options`. UI V7 (`standard_toppings`) is likewise redesigned as an overlay referencing canonical `toppings`. No competing ingredient identity is introduced.
5. Renumbered V17 (from UI V9) is **corrected** so it does not add `cart_items.cheese_id` or `cart_items.sauce_id`. Nightly V4's canonical columns and foreign-key targets are preserved.
6. The corrected sequence supports exactly three safe starting profiles—fresh database, Flyway V1–V3 adoption, and nightly V4 upgrade—and rejects any database carrying an incompatible UI V4–V11 history.
7. Renumbering **never repairs** an already-applied UI V4–V11 database. Such databases require a database-specific DBA reconciliation plan after owner evidence is supplied.
8. All validation is deferred to a separately authorized fresh, Rust-owned staging database. No production or Ktor staging database is reused.

The design is implementation-ready **as a specification** but not approved. It remains dependent on the outstanding UD-03 mapping evidence and UD-06 owner evidence listed in Section 11.

---

## 2. Migration lineage

### 2.1 Verified source inventory

All checksums below were recomputed from repository files or exact-SHA Git objects during this task.

| Version | Source file | File SHA-256 | SQLx SHA-384 / Flyway CRC-32 | Status |
|---|---|---|---|---|
| Flyway V1 | `backend/src/main/resources/db/migration/V1__core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | CRC-32 `-1549990012`; SHA-384 `45b56ecf90fbe9725f1889ffdd69468e267a751046343fd044f02ad5e08ce56be8e109bde02ec7be585421d331513083` | Immutable |
| Flyway V2 | `backend/src/main/resources/db/migration/V2__seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | CRC-32 `-1701246598`; SHA-384 `5f0b171563f02fb94b15538e245ed3cfe22da95fe9d8ceeb166b9f84b0a5c3aa8cf5358a342c520f52b8d05af4767735` | Immutable |
| Flyway V3 | `backend/src/main/resources/db/migration/V3__hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | CRC-32 `-1177665950`; SHA-384 `c9a182143a2b52f02b7d424ebf5f039e2bef1001fbef45060fe86edd520ed2333648ba249337f4f5986a2e8debd04d63` | Immutable |
| SQLx 0001 | `rust/crates/pizzora-db/migrations/0001_core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | SHA-384 `45b56ecf90fbe9725f1889ffdd69468e267a751046343fd044f02ad5e08ce56be8e109bde02ec7be585421d331513083` | Immutable |
| SQLx 0002 | `rust/crates/pizzora-db/migrations/0002_seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | SHA-384 `5f0b171563f02fb94b15538e245ed3cfe22da95fe9d8ceeb166b9f84b0a5c3aa8cf5358a342c520f52b8d05af4767735` | Immutable |
| SQLx 0003 | `rust/crates/pizzora-db/migrations/0003_hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | SHA-384 `c9a182143a2b52f02b7d424ebf5f039e2bef1001fbef45060fe86edd520ed2333648ba249337f4f5986a2e8debd04d63` | Immutable |
| Nightly V4 | `0004_custom_pizza_builder.sql` on `origin/nightly` and `origin/main` | `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | SHA-384 `614ce24c4a033998c4feba7928230047f7e66bcd0924667d0311b9003e1170d6c60bebf00ab394e8adbb8bb459e25557` | Immutable |
| UI V4 | `rust/crates/pizzora-db/migrations/0004_product_toppings.sql` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | SHA-384 `db6a990ccd42494e94508d1304b3d2728cbabd19c1f457475b58921994fc21dc9a1388770e2f6704fe080ce94d4eba61` | Historical UI lineage |
| UI V5 | `rust/crates/pizzora-db/migrations/0005_cheeses.sql` | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | SHA-384 `7fb8e6dc6e9a5e384abe5f614650e8f5585b58088ea779f08bfb4480680d15dc3c4a70094087daba5584906eff443196` | Historical UI lineage |
| UI V6 | `rust/crates/pizzora-db/migrations/0006_sauces.sql` | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | SHA-384 `e1526561e17b0d28669f210ba2ce717de4ee716ed02ae9b8128327e14b008385442621403da5fa7d8a30a097704a4a4b` | Historical UI lineage |
| UI V7 | `rust/crates/pizzora-db/migrations/0007_standard_toppings.sql` | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | SHA-384 `bc82ed72bf858bbc3f711d908a932f9b41163a2f6f8c2aad86bb0e11b688d60cd6cbd2956342d89294774b23299cbc54` | Historical UI lineage |
| UI V8 | `rust/crates/pizzora-db/migrations/0008_half_and_half.sql` | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | SHA-384 `cc6e98bc4fbd6e81f48dcfe49da79e134f86a1043670455cc6c471f12c2568f07fedd96622bc8e4995bcc23f3b32237f` | Historical UI lineage |
| UI V9 | `rust/crates/pizzora-db/migrations/0009_cart_modifier_columns.sql` | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | SHA-384 `3922aeb1ebd1b9608084b3ef4eb271e8a10d01870844ae7b16512be413bbab4176d07ff1be756ddf42c37a6482bbf418` | Historical UI lineage |
| UI V10 | `rust/crates/pizzora-db/migrations/0010_order_modifier_columns.sql` | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | SHA-384 `b825bafb1d28b56b292840d4751e49259bd38662573845f78314d38c9b22f024f656ca5f7bab2aa2a864d46bf32a5053` | Historical UI lineage |
| UI V11 | `rust/crates/pizzora-db/migrations/0011_modifier_indexes.sql` | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | SHA-384 `c35ab437695c4be1a2e62839ff5903a51d0034160905adcd0dc87db43316e5499f7a2e05335381517762062338f61d89` | Historical UI lineage |

`DECIDED — EVIDENCE SUPPORTED`: Flyway V1–V3 and SQLx 0001–0003 are byte-identical (matching SHA-256 values). The pinned CRC-32 values are asserted by `rust/crates/pizzora-db/src/migrator.rs` unit tests and `canonical_v1_v3_specs()`.

`DECIDED — EVIDENCE SUPPORTED`: No `0012`–`0019` migration file exists anywhere in Git history. The only proposal for version `12` outside this design is `0012_worker_lease_fencing.sql` in `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md`; because V12–V19 are reserved for the UI reissue, that future migration must be renumbered to `0020` or later if it is ever approved.

### 2.2 Lineage facts

- `origin/main` and `origin/nightly` contain only `0001`–`0004` (nightly V4 = `0004_custom_pizza_builder.sql`).
- `ui-ux-changes` contains only `0001`–`0011` (UI V4 = `0004_product_toppings.sql`).
- `integration/nightly-ui-ux-phased` contains the nightly `0001`–`0004` set.
- `git merge-base origin/main origin/ui-ux-changes` is `f0da67a` (V1–V3 only). The UI branch does not contain `415c17b` (nightly V4 deployment commit).
- `MIGRATOR` is embedded by `sqlx::migrate!("./migrations")`; SQLx derives each version and description from the file name and computes the stored `_sqlx_migrations.checksum` as SHA-384 of the file bytes at compile time. The SHA-256 values in this document are file fingerprints, not the SQLx checksum algorithm.
- `verify_existing_sqlx_migrations()` rejects `success = FALSE`, checksum mismatch, and any applied version absent from the embedded migrator.
- `verify_flyway_history()` accepts only versions `1`, `2`, `3`, with exact script names and pinned CRC-32 values; failed, duplicate, missing, or unexpected rows abort the handoff.
- The advisory lock `pg_advisory_lock(884210001)` is held on a dedicated connection for the whole handoff and released on success and on failure.

---

## 3. Canonical sequence

### 3.1 Proposed unified file set

| Version | Proposed file name | Origin | Content action | Byte/checksum effect |
|---|---|---|---|---|
| 0001 | `0001_core_schema.sql` | Shared | None | Unchanged |
| 0002 | `0002_seed_rbac_and_settings.sql` | Shared | None | Unchanged |
| 0003 | `0003_hot_path_indexes.sql` | Shared | None | Unchanged |
| 0004 | `0004_custom_pizza_builder.sql` | Nightly | None | Unchanged; canonical |
| 0012 | `0012_product_toppings.sql` | UI V4 | Rename only | Bytes unchanged; checksum unchanged |
| 0013 | `0013_product_cheeses.sql` | UI V5 | Redesign as non-identity overlay | New file content and checksum |
| 0014 | `0014_product_sauces.sql` | UI V6 | Redesign as non-identity overlay | New file content and checksum |
| 0015 | `0015_product_standard_toppings.sql` | UI V7 | Redesign as non-identity overlay | New file content and checksum |
| 0016 | `0016_half_and_half_configs.sql` | UI V8 | Rename plus dependency/validation comments | New file content and checksum |
| 0017 | `0017_cart_modifier_columns.sql` | UI V9 | Correct duplicate cheese/sauce DDL | New file content and checksum |
| 0018 | `0018_order_modifier_columns.sql` | UI V10 | Rename plus canonical-ID documentation | New file content and checksum |
| 0019 | `0019_modifier_indexes.sql` | UI V11 | Rename overlay index names | New file content and checksum |

Versions `0005`–`0011` are intentionally absent. A future `0020_worker_lease_fencing.sql` or later version must be used for any post-integration schema work.

### 3.2 Why nightly V4 remains canonical

- It is the only V4 present on `origin/main`, `origin/nightly`, `integration/nightly-ui-ux-phased`, and in the inspected production deployment SHA `415c17b`.
- It is strictly additive to V1–V3, uses `CREATE TABLE IF NOT EXISTS` and `ADD COLUMN IF NOT EXISTS`, and preserves Flyway adoption compatibility.
- It owns the global canonical model required by the preserved UD-03 scope: `cheese_options`, `sauce_options`, `cheese_recipes`, `sauce_recipes`, product defaults, and `cart_items.cheese_id`/`sauce_id` foreign keys.
- Its `0004_custom_pizza_builder.sql` checksum is already the deployed automated-path payload; changing it would invalidate that history.

### 3.3 Why UI V4–V11 cannot retain their original numbers

- SQLx enforces one migration row per numeric version in `_sqlx_migrations` (primary key on `version`).
- Two files named `0004_*.sql` with different bytes are not distinguishable by version; whichever is embedded determines the expected checksum for version `4`.
- A nightly V4 database has `_sqlx_migrations` version `4` with the nightly checksum. Embedding UI V4 at version `4` fails with `SqlxChecksumMismatch`.
- A UI V4 database has version `4` with the UI checksum. Embedding nightly V4 at version `4` also fails with `SqlxChecksumMismatch`.
- UI V5–V11 would additionally collide with any future migration assigned those versions and would keep two incompatible meanings for version `4`.

### 3.4 Renumbering, descriptions, and checksum validation

- SQLx descriptions are derived from the part of the file name after the version prefix. `0004_product_toppings.sql` and `0012_product_toppings.sql` both produce description `product toppings`; the human-readable description is unchanged by renumbering.
- The stored SQLx checksum is SHA-384 of the file bytes. Renaming a file does **not** change its checksum. Therefore V12 retains UI V4's SHA-384 checksum, while V13–V19 acquire new checksums because their content must be corrected.
- `verify_existing_sqlx_migrations()` compares stored checksums to the embedded migrator. On a nightly V4 database, versions `1`–`4` match and versions `12`–`19` are applied for the first time. On a UI V4–V11 database, version `4` fails checksum comparison before versions `5`–`11` are even examined as unknown versions.
- No migration-history row may be deleted, rewritten, or re-checksummed. A failed or mismatched row is a hard stop requiring a database-specific DBA plan.

### 3.5 How each database class reaches the unified schema

- **Fresh database**: the embedded migrator applies `1, 2, 3, 4, 12, 13, 14, 15, 16, 17, 18, 19` in that order under the advisory lock, then verifies the full 57-table/25-index inventory.
- **Nightly V4 database**: `ResumedSqlx` mode verifies `1`–`4`, applies `12`–`19`, then verifies the full inventory.
- **Flyway V1–V3 database**: `AdoptedExistingFlyway` mode verifies pinned Flyway rows, verifies the 46-table/13-index baseline, creates `_sqlx_migrations` rows for `1`–`3` with `execution_time = 0` without re-running DDL, applies `4` and `12`–`19`, then verifies the full inventory.
- **Any database with UI V4–V11 history**: rejected. Renumbering is not a repair mechanism.

---

## 4. Full migration conflict matrix

### 4.1 Nightly V4 objects relevant to the conflict analysis

Nightly `0004_custom_pizza_builder.sql` creates or alters:

- `product_variants.size_code` CHECK extended to `EXTRA_LARGE`.
- `pizza_size_rules` (global size rules and ingredient multiplier).
- `cheese_options`, `cheese_recipes`, `sauce_options`, `sauce_recipes` (global catalog and recipes).
- `products.is_customizable`, `supports_half_and_half`, `default_cheese_id` → `cheese_options`, `default_sauce_id` → `sauce_options`, `max_toppings_override`.
- `product_included_toppings` (product × canonical topping inclusion).
- `crust_options.supports_half_and_half`; `toppings.max_quantity`, `toppings.supports_half_and_half`.
- `cart_items.cheese_id` → `cheese_options`, `sauce_id` → `sauce_options`, `extra_cheese`, `extra_sauce`, `is_half_and_half`, `right_product_id`, `right_variant_id`, `right_sauce_id` → `sauce_options`, `removed_included_topping_ids`, `configuration_signature`.
- `cart_item_toppings.placement` and composite primary key `(cart_item_id, topping_id, placement)`.
- `order_items.customization_snapshot`, `price_breakdown_snapshot`.
- Four seeded global cheese options and four seeded global sauce options.

### 4.2 Conflict matrix by UI migration

| UI source | Reissued as | Conflict found | Classification | Correction in proposed design |
|---|---|---|---|---|
| UI V4 `product_toppings` | V12 | No duplicate table or column versus nightly V4; `product_included_toppings` has a different meaning (included vs available) | Safe additive, with seed policy review | Rename only in the proposed sequence. The cross-product seed inserts zero rows when the catalog is empty but all pairs on a populated nightly-upgrade database; flag it for UD-03 availability-policy review before implementation |
| UI V5 `cheeses` | V13 | Creates a second per-product identity (`cheeses.id`) while nightly V4 owns canonical `cheese_options.id` and `cheese_recipes`; UI V9 would point `cart_items.cheese_id` at this second identity | Blocking under UD-03 | Do not create `cheeses`. Create `product_cheeses` overlay with `cheese_option_id` FK to `cheese_options(id)`; canonical ID remains `cheese_options.id` |
| UI V6 `sauces` | V14 | Creates a second per-product identity (`sauces.id`) while nightly V4 owns canonical `sauce_options.id` and `sauce_recipes`; UI V9 would point `cart_items.sauce_id` at this second identity | Blocking under UD-03 | Do not create `sauces`. Create `product_sauces` overlay with `sauce_option_id` FK to `sauce_options(id)` |
| UI V7 `standard_toppings` | V15 | Creates per-product topping identities with local `id` and `name`, duplicating canonical `toppings.id`/`name`; no recipe linkage | Blocking duplicate identity | Create `product_standard_toppings` overlay keyed to `toppings(id)`; carry only per-product price/default/sort/active metadata; no local name or topping identity |
| UI V8 `half_and_half_configs` | V16 | Overlaps nightly half-and-half fields (`is_half_and_half`, `right_*`, `cart_item_toppings.placement`, `pizza_size_rules.supports_half_and_half`) but stores named presets, not a competing ingredient identity | Additive with unresolved precedence | Keep the config table; add dependency comments and JSONB array checks; require application-side subset validation against `product_toppings`; do not alter nightly fields |
| UI V9 `cart_modifier_columns` | V17 | Bare `ADD COLUMN cheese_id ... REFERENCES cheeses(id)` and `sauce_id ... REFERENCES sauces(id)` duplicate nightly V4 columns with different FK targets; DDL fails on a nightly V4 database and would create two catalog authorities if guarded | Blocking | Remove both columns from corrected V17. Add only `standard_topping_ids`, `half_and_half_config_id`, `half_and_half_left_topping_ids`, `half_and_half_right_topping_ids`. Use nightly's canonical cheese/sauce columns |
| UI V10 `order_modifier_columns` | V18 | No duplicate columns: V1 `order_items` has no `variant_id`/`crust_id`/`cheese_id`/`sauce_id`, and nightly V4 adds only two JSONB snapshots. Risk is semantic: modifier IDs must be canonical, not UI overlay row IDs | Conditional | Keep additive DDL with no FKs (historical orders). Document that `cheese_id`/`sauce_id` hold `cheese_options`/`sauce_options` IDs, `variant_id`/`crust_id` hold `product_variants`/`crust_options` IDs, and JSONB topping IDs hold `toppings` IDs |
| UI V11 `modifier_indexes` | V19 | Index names `idx_cheeses_product_active`, `idx_sauces_product_active`, `idx_standard_toppings_product_active` would reference tables removed by the V13–V15 redesign; `idx_cart_items_cheese`/`sauce` would index canonical columns after V17 correction | Correctable | Rename three overlay indexes to `idx_product_cheeses_product_active`, `idx_product_sauces_product_active`, `idx_product_standard_toppings_product_active`; retain the other nine names; keep total at 12 |

### 4.3 Additional checks for V17 and later

| Check | Result | Notes |
|---|---|---|
| Duplicate columns | V17 only | `cart_items.cheese_id`/`sauce_id` are the only true duplicate-column defect; removed in corrected V17 |
| Duplicate constraints | None found | Baseline PK/UNIQUE names are unchanged; renamed overlay tables use new constraint names derived from their own definitions |
| Conflicting foreign keys | V17 only | `cheeses`/`sauces` vs `cheese_options`/`sauce_options`; resolved by canonical columns and overlay FKs |
| Missing dependencies | V13–V15 overlays depend on V4 catalog tables | The V12–V19 order places V4 before all overlays; no forward reference |
| Invalid indexes | V19 rename required | Multicolumn GIN on JSONB is valid in PostgreSQL 18; partial-index predicates remain valid |
| Incompatible types | None found | All modifier IDs are `UUID`; prices are `BIGINT` with non-negative CHECKs; JSONB arrays remain untyped |
| Destructive data changes | None proposed | All reissued migrations are additive; no `DROP COLUMN`, `TRUNCATE`, or history-row mutation |
| UD-03 excluded tables | `cheeses`, `sauces`, `standard_toppings` as identity tables | Removed from the canonical schema and replaced by non-identity overlays |
| Version collisions with other plans | `0012_worker_lease_fencing.sql` | Must become `0020` or later if approved; V12–V19 are reserved |

### 4.4 Standing unresolved semantics

These are not resolved by DDL alone and remain explicit dependencies:

- UI `extra_price_paise` on a cheese/sauce selection versus nightly `cheese_options.extra_price_paise` and `extra_cheese_price_paise` / `sauce_options.extra_price_paise` and `extra_sauce_price_paise`.
- UI `standard_toppings.is_default` inclusion versus nightly `product_included_toppings` and `removed_included_topping_ids`.
- UI named half-and-half presets versus nightly placement and `right_*` columns.
- `product_toppings` availability versus `product_included_toppings` inclusion.
- No inventory-consumption parity is claimed; full ingredient/recipe redesign is deferred.

---

## 5. Proposed V12–V19 corrections

> These are **specifications only**. No SQL file is created or edited by this document. Exact SQL must be written and reviewed in a separately authorized implementation phase.

### 5.1 V12 — `0012_product_toppings.sql`

- Source: UI `0004_product_toppings.sql`, unchanged bytes.
- Creates `product_toppings(product_id, topping_id, sort_order)` with PK `(product_id, topping_id)` and FKs to `products` and canonical `toppings`.
- Seed: `INSERT ... SELECT p.id, t.id, 0 FROM products p CROSS JOIN toppings t`. On a fresh or Flyway-adopted database the catalog tables are empty at migration time, so this inserts zero rows; on an existing nightly-upgrade database with populated products/toppings it inserts every pair. The seed is retained byte-for-byte in this proposed rename, but the availability policy and row-level result require UD-03 review and explicit approval before implementation (Section 8).
- No index is created here; `idx_product_toppings_topping` remains in V19.
- No change to nightly `product_included_toppings`.

### 5.2 V13 — `0013_product_cheeses.sql`

- Supersedes UI `0005_cheeses.sql`; **must not create a `cheeses` identity table**.
- Proposed table `product_cheeses`:

| Column | Type | Constraint |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` (overlay row key only) |
| `product_id` | `UUID` | `NOT NULL REFERENCES products(id) ON DELETE CASCADE` |
| `cheese_option_id` | `UUID` | `NOT NULL REFERENCES cheese_options(id) ON DELETE CASCADE` |
| `extra_price_paise` | `BIGINT` | `NOT NULL DEFAULT 0 CHECK (>= 0)` |
| `is_active` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |
| uniqueness | — | `UNIQUE (product_id, cheese_option_id)` |

- The public selection ID must be `cheese_options.id`. The overlay `id` is an internal row key and must not be returned as an ingredient identity.
- Seed policy: one overlay row per product × seeded `cheese_options`, with `extra_price_paise` copied from `cheese_options.extra_price_paise`. This preserves availability while keeping canonical identity and recipes in V4.
- Extra-cheese pricing stays in `cheese_options.extra_cheese_price_paise`; don't duplicate it in the overlay.

### 5.3 V14 — `0014_product_sauces.sql`

- Supersedes UI `0006_sauces.sql`; **must not create a `sauces` identity table**.
- Proposed table `product_sauces` with the same shape as `product_cheeses`, but `sauce_option_id UUID NOT NULL REFERENCES sauce_options(id) ON DELETE CASCADE`, `UNIQUE (product_id, sauce_option_id)`, and price default copied from `sauce_options.extra_price_paise`.
- Extra-sauce pricing stays in `sauce_options.extra_sauce_price_paise`.

### 5.4 V15 — `0015_product_standard_toppings.sql`

- Supersedes UI `0007_standard_toppings.sql`; **must not create a competing topping identity**.
- Proposed table `product_standard_toppings`:

| Column | Type | Constraint |
|---|---|---|
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` (overlay row key only) |
| `product_id` | `UUID` | `NOT NULL REFERENCES products(id) ON DELETE CASCADE` |
| `topping_id` | `UUID` | `NOT NULL REFERENCES toppings(id) ON DELETE CASCADE` |
| `extra_price_paise` | `BIGINT` | `NOT NULL DEFAULT 0 CHECK (>= 0)` |
| `is_default` | `BOOLEAN` | `NOT NULL DEFAULT FALSE` |
| `is_active` | `BOOLEAN` | `NOT NULL DEFAULT TRUE` |
| `sort_order` | `INT` | `NOT NULL DEFAULT 0` |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT now()` |
| uniqueness | — | `UNIQUE (product_id, topping_id)` |

- `name` and `is_veg` come from canonical `toppings`; they are not duplicated in the overlay.
- Precedence between `is_default` and nightly `product_included_toppings` is an unresolved application decision; no DDL may silently choose one.

### 5.5 V16 — `0016_half_and_half_configs.sql`

- Source: UI `0008_half_and_half.sql`.
- Keep `half_and_half_configs(id, product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise, is_active, sort_order, created_at, UNIQUE(product_id, name))`.
- Add `CHECK (jsonb_typeof(left_topping_ids) = 'array')` and the same for `right_topping_ids`.
- Add comments requiring: `products.supports_half_and_half = TRUE`, size rule `supports_half_and_half`, and all JSONB topping IDs present in `product_toppings` for the config's product. PostgreSQL cannot express the last rule as a foreign key on JSONB elements, so it remains an application-side validation requirement.
- Do not modify nightly `is_half_and_half`, `right_*`, `placement`, or `pizza_size_rules`.

### 5.6 V17 — `0017_cart_modifier_columns.sql` (critical correction)

- Supersedes UI `0009_cart_modifier_columns.sql`.
- **Forbidden**: `ADD COLUMN cheese_id`, `ADD COLUMN sauce_id`, or any reference to removed `cheeses`/`sauces` tables.
- Proposed additive columns on `cart_items`:

| Column | Type | Constraint |
|---|---|---|
| `standard_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb` |
| `half_and_half_config_id` | `UUID` | `NULL REFERENCES half_and_half_configs(id) ON DELETE SET NULL` |
| `half_and_half_left_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb` |
| `half_and_half_right_topping_ids` | `JSONB` | `NOT NULL DEFAULT '[]'::jsonb` |

- Use guarded `ADD COLUMN IF NOT EXISTS` so a partially completed earlier attempt is not worsened; a failed `success = FALSE` row still requires explicit DBA handling, not history deletion.
- `cart_items.cheese_id`/`sauce_id` are exclusively nightly V4's canonical columns referencing `cheese_options`/`sauce_options`.
- Nightly `removed_included_topping_ids` and UI `standard_topping_ids` coexist with distinct meanings; application precedence must be decided separately.

### 5.7 V18 — `0018_order_modifier_columns.sql`

- Source: UI `0010_order_modifier_columns.sql`; no duplicate columns on either baseline or nightly V4.
- Retain all eleven additive `order_items` columns and no foreign keys, so historical orders survive catalog deletion/deactivation.
- Add comments pinning ID domains: `cheese_id` → `cheese_options.id`, `sauce_id` → `sauce_options.id`, `variant_id` → `product_variants.id`, `crust_id` → `crust_options.id`, JSONB topping IDs → `toppings.id`.
- Do not alter `toppings_snapshot`, `variant_size_snapshot`, `crust_name_snapshot`, `customization_snapshot`, or `price_breakdown_snapshot`.

### 5.8 V19 — `0019_modifier_indexes.sql`

- Source: UI `0011_modifier_indexes.sql` with three name corrections.
- Keep: `idx_product_toppings_topping`, `idx_half_and_half_configs_product_active`, `idx_cart_items_cheese`, `idx_cart_items_sauce`, `idx_cart_items_half_and_half`, `idx_cart_items_standard_toppings_gin`, `idx_order_items_cheese`, `idx_order_items_sauce`, `idx_order_items_modifiers_gin`.
- Rename: `idx_cheeses_product_active` → `idx_product_cheeses_product_active`; `idx_sauces_product_active` → `idx_product_sauces_product_active`; `idx_standard_toppings_product_active` → `idx_product_standard_toppings_product_active`.
- Total remains 12 Phase 8 indexes; with the 13 V3 indexes the expected total remains 25.
- `idx_cart_items_cheese`/`sauce` now index the canonical nightly columns; this is intentional.

---

## 6. Database-specific reconciliation matrix

| # | Database class | Required starting state | Expected history | Proposed sequence | Preflight checks | Expected resulting schema | Special reconciliation plan | Owner/DBA approval |
|---|---|---|---|---|---|---|---|---|
| 1 | Fresh Rust staging database | Empty `public` schema, no `flyway_schema_history`, no `_sqlx_migrations`, PostgreSQL 18 | None | `1, 2, 3, 4, 12–19` | `FreshBootstrap` mode; zero existing base tables; advisory lock acquired; PG18 version and connection budget | 57 tables, 25 indexes, canonical catalog and overlays, V2 seeds | No | Required for provisioning, not for read-only checks |
| 2 | Existing nightly V4 lineage | `_sqlx_migrations` `1–4` with nightly V4 checksum; no UI versions | `1,2,3,4` | Resume `4`; apply `12–19` | `ResumedSqlx`; V1–V4 checksum match; no `success = FALSE`; canonical catalog rows and FKs present | 57 tables, 25 indexes; nightly columns untouched | No, if all checks pass | Required before any shared-environment run |
| 3 | Historical Flyway V1–V3 | `flyway_schema_history` with exact V1–V3 scripts and pinned CRC-32; 46-table baseline; no UI versions | Flyway `1,2,3` only | Verify, adopt baseline `1–3` with `execution_time = 0`, apply `4` and `12–19` | `AdoptedExistingFlyway`; no duplicate/missing/failed Flyway rows; 46 tables and 13 V3 indexes before adoption | 57 tables, 25 indexes; Flyway history preserved | No, if all checks pass | Required |
| 4 | Local disposable UI V1–V11 QA databases | `_sqlx_migrations` `1–11` with UI checksums | UI `1–11` | **Do not renumber or re-run.** Leave on the historical binary or dispose after evidence is archived | Identify as disposable per committed QA evidence; confirm no shared use | Stays at 51 tables/25 indexes on the UI lineage | Yes — archive evidence, then dispose or quarantine; never rewrite history | Owner confirmation of disposable status |
| 5 | Shared environment with unknown history | Any | Unknown | **Do not migrate.** Collect read-only evidence first | Full `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`: version rows, checksums, scripts, success flags, manual changes, restores, service config, branch tracking | Cannot be predicted | Yes | Mandatory |
| 6 | Mixed or inconsistent history | Any combination of Flyway/SQLx rows, duplicate versions, failed rows, unknown versions, or manual DDL | Inconsistent | **Do not migrate.** Halt on first failed preflight | `verify_flyway_history()`, `verify_existing_sqlx_migrations()`, catalog invariants, FK/duplicate-column inspection | Cannot be predicted | Yes — database-specific DBA plan; no history deletion, no checksum rewrite, no re-application of historical DDL | Mandatory |

### 6.1 Non-negotiable rules

- Renumbering is not a repair for a database that already applied UI V4–V11.
- No migration-history row may be deleted, reordered, or re-checksummed.
- No historical migration SQL may be edited.
- No down-migration is proposed; rollback is binary redeploy plus verified snapshot restore.
- A failed run leaves the advisory lock released but the database in a state requiring inspection, not an automatic retry against altered history.

---

## 7. Migrator changes required in a future implementation

All changes in this section are **specifications for a future authorized phase**. None is performed here.

| Location | Required change | Reason |
|---|---|---|
| `rust/crates/pizzora-db/migrations/` | Replace the UI `0004`–`0011` set with `0004_custom_pizza_builder.sql` plus corrected `0012`–`0019` files | Single V4 and deterministic lineage |
| `MIGRATOR = sqlx::migrate!("./migrations")` | No source change; the macro will see the new file set at build time | Version/description/checksum derivation stays automatic |
| `ALL_APPLIED_VERSIONS` test constant | `[1, 2, 3, 4, 12, 13, 14, 15, 16, 17, 18, 19]` (16 versions) | Reflect unified sequence |
| `EXPECTED_TABLES` | 57 names: 46 baseline + 6 nightly V4 + 5 overlay tables | Replace `cheeses`, `sauces`, `standard_toppings` with `product_cheeses`, `product_sauces`, `product_standard_toppings`; add nightly V4 tables |
| `EXPECTED_BASELINE_TABLES` | Unchanged, 46 names | Flyway adoption baseline is immutable |
| `EXPECTED_V3_INDEXES` | Unchanged, 13 names | V3 is immutable |
| `EXPECTED_PHASE8_INDEXES` | 12 names with three overlay renames | Match V19 index names |
| `verify_invariants_inner()` phase 8 constraints | Add PK/UNIQUE/FK/CHECK expectations for `product_cheeses`, `product_sauces`, `product_standard_toppings`; keep `half_and_half_configs` and `product_toppings` checks | Enforce new overlay schema |
| Add nightly V4 invariant checks | `EXTRA_LARGE` in `product_variants` CHECK; four seeded cheese options and four sauce options; recipe FK targets; `cart_items.cheese_id`/`sauce_id` point to canonical catalogs; `cart_item_toppings` PK includes `placement`; `pizza_size_rules` rows | Prevent silent loss of nightly semantics |
| `verify_flyway_history()` | No change | Already restricts to V1–V3 with pinned CRC-32 |
| `verify_existing_sqlx_migrations()` | No semantic change; add test coverage for UI V4 checksum rejection and versions `5`–`11` unknown-version rejection | Already rejects failed, mismatched, and unknown rows |
| `verify_migration_readiness_readonly()` | Keep `phase8_applied = any(v >= 4)`; extend table/index/constraint checks to the 57-table inventory | Unified sequence still has versions above 4 |
| `ensure_sqlx_baseline_1_to_3()` | No change | Adoption path remains valid |
| Test fixtures and golden evidence | Generate **new** evidence for the unified sequence; preserve committed Phase 8 logs as historical artifacts | Do not rewrite historical QA evidence |

### 7.1 Explicit rejection rules to verify

- Applied version `4` with UI V4 checksum → `SqlxChecksumMismatch`.
- Applied versions `5`–`11` → `UnsafeDatabaseState` unknown-version error.
- Duplicate version `4` → impossible in `_sqlx_migrations` primary key; if found in a restored copy, treat as corrupt and halt.
- Flyway version above `3`, failed Flyway row, or mismatched CRC-32 → `FlywayHistoryInvalid` / `MigrationChecksumMismatch`.
- Non-empty database without either history table → `UnsafeDatabaseState`.
- Missing canonical catalog table, wrong FK target, or missing index → `CatalogInvariantViolation`.

---

## 8. Expected-table inventory changes

| Inventory | Current UI tree | Proposed unified | Change |
|---|---|---|---|
| Baseline tables after V1–V3 | 46 | 46 | None |
| Nightly V4 tables | Not present in UI registry | 6 | Add `pizza_size_rules`, `cheese_options`, `cheese_recipes`, `sauce_options`, `sauce_recipes`, `product_included_toppings` |
| Phase 8 overlay tables | 5 | 5 | Replace `cheeses`, `sauces`, `standard_toppings` with `product_cheeses`, `product_sauces`, `product_standard_toppings`; keep `product_toppings`, `half_and_half_configs` |
| Total expected tables | 51 | 57 | +6 nightly tables; identities replaced by overlays |
| V3 indexes | 13 | 13 | None |
| Phase 8 indexes | 12 | 12 | Three renamed |
| Total expected indexes | 25 | 25 | Names changed only |

`DECIDED — EVIDENCE SUPPORTED`: The prior `57`-table estimate is now decomposed into an exact list and is no longer an assumption that UI product-scoped catalog tables are imported as competing authorities.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The exact set of per-product availability rows and price values requires the UD-03 mapping inventory; the table inventory is final, but row-level seeding policy must be reviewed before implementation.

---

## 9. Fresh staging strategy

### 9.1 Environment

- Use a **new, empty, Rust-owned PostgreSQL 18 database** dedicated to staging validation.
- Do not reuse Railway `bubbly-peace` production, Ktor staging, any restored copy, or any owner-operated database.
- Provisioning and teardown require owner authorization; no environment is created or contacted by this document.

### 9.2 Validation matrix to execute later

| Scenario | Starting state | Expected mode | Expected versions | Expected outcome |
|---|---|---|---|---|
| Fresh migration | Empty database | `FreshBootstrap` | `1,2,3,4,12–19` | 57 tables, 25 indexes, seeds and invariants pass |
| Idempotent rerun | Result of fresh migration | `ResumedSqlx` | `1,2,3,4,12–19` | No DDL changes, checksums match, lock released |
| Flyway adoption | V1–V3 Flyway schema with pinned CRC-32 | `AdoptedExistingFlyway` | `1,2,3,4,12–19` | Baseline rows have `execution_time = 0`; Flyway history unchanged |
| Nightly upgrade | Nightly V4 schema | `ResumedSqlx` | `1,2,3,4,12–19` | V1–V4 untouched; overlays applied |
| UI lineage rejection | UI V1–V11 history | Failure before DDL | None applied | `SqlxChecksumMismatch` at V4 and/or unknown-version error for 5–11 |
| Duplicate V4 rejection | Two V4 files or two V4 rows | Failure before DDL | None applied | Checksum or primary-key conflict; no history rewrite |
| Checksum tamper | Modified V2 or V4 row | Failure | None applied | `MigrationChecksumMismatch`, lock released |
| Unknown version rejection | Injected version `9` | Failure | None applied | `UnsafeDatabaseState`, manual DBA intervention required |
| Missing index/column | Dropped canonical index or FK target | Failure | None applied | `CatalogInvariantViolation` |
| Non-empty untracked DB | Table without history tables | Failure | None applied | `UnsafeDatabaseState` |
| FK integrity | After successful migration | `ResumedSqlx` | `1,2,3,4,12–19` | All overlay FKs resolve to canonical IDs; no orphan rows |
| Builder and modifier integration | After successful migration | Application smoke test | Not applicable | Nightly builder inputs resolve canonical cheese/sauce IDs; supported UI selections map through the resolver; unsupported selections are explicitly deferred |
| PG18 compatibility | Entire matrix on PostgreSQL 18 | All above | All above | No PostgreSQL version-specific failures |
| Backup/restore | Verified snapshot of staging database | Restore drill | `1,2,3,4,12–19` | Checksum-verified `pg_dump` restore, history rows and invariants intact |

### 9.3 Backup and recovery expectations

- Follow `infra/scripts/backup-postgres.sh`, `infra/scripts/restore-postgres.sh`, and `infra/scripts/verify-backup-restore.sh`; verify dump checksum before restore and run a single-transaction restore.
- Coarse restore counts are not sufficient; re-run the full 57-table/25-index invariant check after restore.
- Record migration command, SHA, commit, timestamp, exit code, database identifier, log, and invariant report for every validation run.
- Stop application and worker traffic before migration; the advisory lock coordinates migrators, not application writers.

---

## 10. Validation and rollback strategy

### 10.1 Validation gates

1. Static verification of every migration file name, version, checksum, dependency, and expected object.
2. Unit tests for version lists, table/index counts, Flyway CRC-32 vectors, checksum mismatch, unknown-version rejection, and lock release.
3. Ignored PostgreSQL 18 integration tests extended from the current 11-version fixtures to the 16-version unified sequence.
4. Fresh, Flyway-adoption, and nightly-upgrade scenarios executed only on the dedicated staging database after owner authorization.
5. Read-only preflight report reviewed and archived for every shared environment before any decision.
6. Independent review of migration logs and invariant output before owner sign-off.

### 10.2 Rollback

- Additive-only design: no down-migrations are proposed.
- Rollback is redeploy of the previous binary plus restore of a verified pre-migration snapshot.
- A failed migration must not be "fixed" by deleting `_sqlx_migrations` rows, editing historical SQL, changing checksums, or re-running with altered files.
- Advisory lock release on failure is already implemented and must remain covered by tests.
- Backup/restore evidence must include checksum verification and post-restore invariant checks; current scripts alone are not full invariant proof.

---

## 11. Unresolved owner evidence

From `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` and the preserved UD-03 scope:

- Complete inventory of every non-local database, Railway service, backup, restored copy, and VPS/Compose/systemd stack.
- `_sqlx_migrations` and `flyway_schema_history` rows with version, description, script, checksum, success flag, and installed time for each environment.
- Attestation of manual DDL, `railway run`/`railway up`, direct SQL, and any UI V4–V11 image run against a shared database.
- Railway config-apply output, service-level deploy records, build/pre-deploy logs with exit codes, image digests, branch tracking, and staging sign-off.
- Backup and restore lineage for every candidate database.
- Confirmation that the three local Phase 8 QA databases are disposable and never shared.
- UD-03 mapping inventory: whether every required UI cheese/sauce/topping selection resolves to a canonical global ID.
- Approved representation for product-specific price and availability without competing identity.
- Precedence decisions for included versus standard toppings and named versus placement-based half-and-half.
- Recipe-preservation requirements and evidence of what inventory consumption is actually implemented.
- Data/API compatibility review for the required application query changes described in Section 5.
- Owner/DBA approval for the sequence, fresh staging provisioning, and any future shared-environment migration.

Until these are supplied, UD-06 remains `UNRESOLVED — MORE EVIDENCE REQUIRED` and UD-05 remains unapproved.

---

## 12. Implementation phases

| Phase | Scope | Authorization | Exit criterion |
|---|---|---|---|
| P0 | Collect UD-06 owner evidence and close shared-history uncertainty | Owner/DBA read-only scope | Completed signed evidence package |
| P1 | Complete UD-03 canonical mapping overlay and precedence decisions | Separate technical plan | Approved mapping inventory |
| P2 | Freeze this design; resolve any mapping-driven corrections on paper | Design review | Owner design approval |
| P3 | Create corrected `0012`–`0019` files in a new branch | Explicit UD-05 implementation authorization | Files reviewed; historical files untouched |
| P4 | Update migrator constants, inventory, invariant checks, and tests | Same authorization | Unit tests pass; no app behavior change |
| P5 | Execute staging validation matrix on fresh Rust-owned PostgreSQL 18 | Staging authorization | All scenarios pass; evidence archived |
| P6 | Dry-run on disposable copies only; database-specific plans for any conflicting history | Owner/DBA authorization | No unresolved failures |
| P7 | Cutover, service deployment, and rollback drills | Separate cutover approval | Not authorized by this document |
| P8 | Ktor retirement after stability window | Separate retirement approval | Not authorized by this document |

---

## 13. Explicit authorization boundary

`DECIDED — EVIDENCE SUPPORTED`: This document is a design and reconciliation specification only.

- No migration was executed, and no database was connected to or queried.
- No secret, credential, or connection string was accessed.
- No existing historical migration SQL was modified.
- No `0012`–`0019` file was created, renamed, edited, or deployed.
- No application API, DTO, Android, Kotlin, Rust runtime, or UniFFI behavior was changed.
- No workflow, Railway, Compose, systemd, or deployment configuration was changed.
- No commit, push, merge, rebase, cherry-pick, reset, or pull request was created.
- No production cutover, staging run, or Ktor retirement was approved.
- UD-03 scope direction and all prior historical analysis are preserved.
- UD-06 remains unresolved pending owner evidence; UD-05 remains pending owner approval.

`UD-05 DESIGN READY FOR OWNER REVIEW`
