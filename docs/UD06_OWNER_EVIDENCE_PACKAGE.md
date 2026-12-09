# UD-06 — Owner Evidence Collection Package

| Field | Value |
|---|---|
| Document type | Read-only evidence-collection request and submission form |
| Date | 2026-11-29 |
| Baseline | `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Companion provenance report | `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` |
| Companion audit | `docs/UD06_MIGRATION_HISTORY_AUDIT.md` |
| UD-06 status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Purpose | Collect owner-attested database, Railway, manual-change, and backup lineage evidence without credentials, connection strings, application data, or secrets |

> This package does not authorize any migration, deployment, restore, or configuration change. It requests read-only evidence under a separate owner-approved scope.

---

## 1. What the owner is being asked to establish

The owner or DBA must answer three questions for every non-local environment that could contain PIZZORA schema:

1. **Inventory** — Which PostgreSQL databases, Railway services, backups, and restored copies exist, and who owns each one?
2. **Applied history** — What do `_sqlx_migrations` and `flyway_schema_history` contain, and do the schema objects agree with those rows?
3. **Out-of-band changes** — Was any migration, manual DDL, history-table repair, CLI deployment, or restore performed outside the documented Railway deployment path, especially UI V4–V11?

A “none” answer is acceptable only when it is explicit and signed. Silence is not evidence.

---

## 2. Authorization and safety rules

### 2.1 Required authorization

- A named owner or DBA authorizes read-only collection under a separate written scope.
- The authorization names the environments, the collector, and the collection window.
- Production access, if any, is read-only and separately approved.
- No collection is performed under this document alone.

### 2.2 Collection rules

- Use a read-only transaction: `BEGIN TRANSACTION READ ONLY;` and `SET TRANSACTION READ ONLY;`.
- Run only `SELECT`, `SHOW`, and catalog queries.
- Do not run `--migrate-only`, `--preflight-only`, Flyway, SQLx, `pg_dump`, `pg_restore`, `VACUUM`, `ANALYZE`, or any DDL/DML.
- Do not modify `_sqlx_migrations`, `flyway_schema_history`, or any schema object.
- Do not restore a backup to answer these questions unless a separate restore authorization exists and the target is isolated.
- Do not paste passwords, connection strings, tokens, private hostnames, or secret values into the evidence package.
- Redact hostnames only if required by the owner's security policy; retain a stable environment identifier.
- Attach raw query output, not a summary. If a query fails, attach the exact error.

### 2.3 Data minimization

The queries in this package read metadata only. Do not include application rows, customer data, order data, payment data, email content, or secret values. Table names, column names, constraint definitions, migration versions, checksums, and timestamps are sufficient.

---

## 3. Environment register

Complete one row per environment. Add rows for any database not listed. Use the audit IDs where they apply.

| ID | Environment | Expected location / identifier | Owner | Exists? | Disposable or protected? | Evidence attached? |
|---|---|---|---|---|---|---|
| ENV-10 | Railway staging PostgreSQL | `pizzora-rust-staging-pg18` or the actual staging service name |  | Yes / No / Unknown |  |  |
| ENV-11 | Railway production `bubbly-peace` database | Project `bubbly-peace` (`e2109dd4-e5da-45d3-883f-c9b5dee59c03`), environment `production` (`dc35f81c-363f-4fde-b730-44d2c1f6040e`) |  | Yes / No / Unknown | Protected |  |
| ENV-12 | Proposed fresh Rust production database | Phase 9 `D9-04` target; provide the actual database name if provisioned |  | Yes / No / Unknown |  |  |
| ENV-13 | CI ephemeral PostgreSQL | GitHub Actions service containers; confirm whether any database was retained |  | Yes / No / Unknown | Disposable |  |
| ENV-14 | Backups of ENV-10, ENV-11, ENV-12, or ENV-16 | Backup host, object store, or snapshot identifier (redact secrets) |  | Yes / No / Unknown |  |  |
| ENV-15 | Restored copies and restore-test targets | Isolated restore host or database name |  | Yes / No / Unknown |  |  |
| ENV-16 | Any other shared or owner-operated PostgreSQL | VPS, managed PostgreSQL, Supabase, Neon, RDS, shared developer instance, etc. |  | Yes / No / Unknown |  |  |

### 3.1 Inventory attestation

The owner must state one of the following:

- [ ] The register is complete; no other database, backup, or restored copy can contain PIZZORA schema.
- [ ] The register is incomplete; the missing environments are: ______________________.
- [ ] The owner cannot determine completeness; UD-06 must be treated as `BLOCKED — CRITICAL EVIDENCE MISSING`.

Signed: ______________________  Role: ______________________  UTC date/time: ______________________

---

## 4. Evidence set A — identity and migration history

Run these queries in each environment. Attach raw output.

### 4.1 Database identity

```sql
SELECT
  current_database() AS database_name,
  current_user AS database_role,
  inet_server_addr() AS server_address,
  inet_server_port() AS server_port,
  version() AS server_version,
  now() AS collected_at_utc;
```

### 4.2 History-table existence

```sql
SELECT
  to_regclass('public.flyway_schema_history') AS flyway_history,
  to_regclass('public._sqlx_migrations') AS sqlx_history;
```

### 4.3 Flyway history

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

Expected baseline CRC-32 values:

| Version | Script | Expected CRC-32 |
|---|---|---|
| 1 | `V1__core_schema.sql` | `-1549990012` |
| 2 | `V2__seed_rbac_and_settings.sql` | `-1701246598` |
| 3 | `V3__hot_path_indexes.sql` | `-1177665950` |

Any Flyway version other than `1`, `2`, or `3` is a finding. Any failed row is a finding.

### 4.4 SQLx history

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

Expected SHA-384 checksums:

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

### 4.5 Interpretation

| Observation | Classification |
|---|---|
| No history tables | `FRESH_DATABASE` or pre-migration database; state which |
| Flyway V1–V3 only, checksums match | Ktor baseline; V4+ unknown |
| SQLx V1–V3 only, checksums match | Rust nightly baseline before V4 |
| SQLx V1–V4 with nightly V4 checksum | Nightly V4 lineage |
| SQLx V4 with UI V4 checksum | UI V4–V11 lineage candidate; continue to Section 5 |
| Unknown version, failed row, or checksum mismatch | `MIXED_LINEAGE` or manual history; stop and escalate |

---

## 5. Evidence set B — schema discriminators

### 5.1 Lineage objects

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

### 5.2 Decisive cart foreign-key check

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

- Foreign keys to `cheese_options` / `sauce_options` support nightly V4.
- Foreign keys to `cheeses` / `sauces` support UI V4–V11.
- Both pairs on the same database indicate manual or mixed history and require a DBA plan.

### 5.3 Cart modifier columns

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

### 5.4 Table count and inventory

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

---

## 6. Evidence set C — manual change and UI V4–V11 attestation

Answer each question for every environment. If the answer is “yes”, provide the date, operator, exact command, target database, and any ticket or log reference.

### 6.1 Migration execution outside Railway

- [ ] No migration was ever run outside a Railway deployment.
- [ ] A migration was run manually. Details: ______________________.

Include any use of:

- `pizzora-api --migrate-only`
- Ktor `ApplicationKt --migrate-only`
- Flyway CLI or Gradle Flyway
- SQLx CLI
- `psql -f` or an SQL client
- An ORM or application startup migration
- A platform console SQL editor

### 6.2 UI V4–V11 application

- [ ] UI V4–V11 were never applied to any shared database.
- [ ] UI V4–V11 were applied. Details: ______________________.

If applied, identify:

- Environment and database.
- Versions and file names.
- Date and operator.
- Command or tool.
- Whether `_sqlx_migrations` was updated.
- Whether the schema was later changed or restored.

### 6.3 History-table integrity

- [ ] `_sqlx_migrations` was never edited, repaired, or manually inserted.
- [ ] `flyway_schema_history` was never edited or repaired.
- [ ] No `flyway repair`, checksum override, or version deletion occurred.
- [ ] A history-table change occurred. Details: ______________________.

### 6.4 CLI deployments and image sources

- [ ] No `railway up`, `railway run`, or manual container deploy was used for `ui-ux-changes`.
- [ ] A CLI or manual deploy occurred. Details: ______________________.

State whether any UI-branch image, local binary, or pre-built artifact was ever pointed at a shared database.

### 6.5 Backup restores

- [ ] No backup from a UI-lineage database was restored into a shared database.
- [ ] A restore occurred. Details: ______________________.

### 6.6 Signed attestation

I attest that the answers above are complete and accurate to the best of my knowledge.

Name: ______________________  Role: ______________________  UTC date/time: ______________________

Signature or written approval reference: ______________________

---

## 7. Evidence set D — Railway deployment and pre-deploy provenance

### 7.1 Known production identifiers

- Project: `bubbly-peace` (`e2109dd4-e5da-45d3-883f-c9b5dee59c03`).
- Environment: `production` (`dc35f81c-363f-4fde-b730-44d2c1f6040e`).
- Services named in the repository: `pizzabi` (API, pre-deploy) and `pizzabi-worker` (no pre-deploy).
- Deployment records: thirteen between 2026-11-15 10:22:59 UTC and 2026-11-20 10:48:37 UTC. The latest is `7939680981` for `415c17b`.
- First Rust migration-bearing deployment: `7855240769` for `bb9f30c` on 2026-11-17 13:53:34 UTC.

### 7.2 Configuration evidence

Provide one of:

- [ ] `railway config plan` output tied to the exact commit and environment.
- [ ] `railway config apply` output tied to the exact commit and environment.
- [ ] A dashboard export or screenshot showing the `pizzabi` service pre-deploy command and non-secret environment settings; redact secret values.
- [ ] A written statement that the repository configuration was never applied.

State whether the deprecated `railway.json` Ktor `java ... --migrate-only` pre-deploy (present at commit `00dbad2`, deployment `7802800927`, deleted 2026-11-15 11:59:08 UTC) was ever applied to the live service:

- [ ] No
- [ ] Yes. Date/deployment: ______________________

State the exact pre-deploy command configured on the live service:

```text
____________________________________________________________
```

State whether `RUN_MIGRATIONS_ON_STARTUP` is `false` on both `pizzabi` and `pizzabi-worker`:

- [ ] Yes
- [ ] No. Actual value(s): ______________________

### 7.3 Deployment and pre-deploy logs

For each deployment in the provenance table, provide:

- Service name and service ID.
- Deployment ID.
- Commit SHA.
- Image digest.
- Build result.
- Pre-deploy command and exit code.
- Start result and healthcheck result.

At minimum, provide logs for:

- `7802800927` — first repository pre-deploy (Ktor `railway.json`), with a `success` then `failure` status.
- `7803083798` — first `.railway/railway.ts` deployment, with `success` then two `failure` statuses.
- `7855240769` — first Rust migration-bearing deployment (V1–V3).
- `7939680981` — latest production deployment (nightly V4).
- Any deployment after 2026-11-20.

### 7.4 Manual and staging deployments

- [ ] No Railway deployment exists outside the thirteen records.
- [ ] Additional deployments exist. List them: ______________________.

For staging, state:

- [ ] No Railway staging environment exists.
- [ ] A Railway staging environment exists. Project/environment/service names: ______________________.

If staging exists, provide the same deployment, pre-deploy, and history evidence as production.

State which branch each Railway service tracks. The repository default branch is `ui-ux-changes`; confirm whether any service tracks it: ______________________.

For a non-Railway production stack, state:

- [ ] No VPS/Compose/systemd production stack exists.
- [ ] A VPS/Compose/systemd production stack exists. Host/environment identifier: ______________________.

If it exists, provide the service unit, deploy history, `--migrate-only` logs, and the same database history evidence.

### 7.5 Redaction

Do not include variable values, connection strings, tokens, or secret names that reveal sensitive configuration. Variable names and boolean/enumerated non-secret values are sufficient.

---

## 8. Evidence set E — backup and restore lineage

### 8.1 Backup register

Complete one row per backup that could contain PIZZORA schema.

| Backup ID | Source environment | Source database identity | Created (UTC) | Method | Storage location (redacted) | Checksum | Restore-tested? | Restore target | History rows in restored copy |
|---|---|---|---|---|---|---|---|---|---|
|  |  |  |  |  |  |  |  |  |  |

### 8.2 Restored-copy register

Complete one row per restored copy, including temporary restore tests.

| Restore ID | Source backup | Restore target | Restored (UTC) | Operator | Purpose | Read-only? | History rows observed |
|---|---|---|---|---|---|---|---|
|  |  |  |  |  |  |  |  |

### 8.3 Required statements

- [ ] Every backup has an identified source environment and creation time.
- [ ] Every restored copy has an identified source backup and restore target.
- [ ] No backup or restored copy has an unknown lineage.
- [ ] A backup or restored copy has unknown lineage. Details: ______________________.

### 8.4 Restore safety

Do not restore a backup solely to answer this package. If a restore is separately authorized, restore to an isolated target, keep it read-only, and run Sections 4 and 5 against the restored copy. Record the restore in the register.

---

## 9. Submission checklist and cover sheet

### 9.1 Checklist

- [ ] Environment register complete, including explicit “none” statements.
- [ ] ENV-10 Railway staging: identity, history tables, rows, discriminators, cart foreign keys.
- [ ] ENV-11 `bubbly-peace` production: identity, history tables, rows, discriminators, cart foreign keys.
- [ ] ENV-12 proposed fresh database: state whether it exists; if yes, provide the same evidence.
- [ ] ENV-14 backups: register complete.
- [ ] ENV-15 restored copies: register complete.
- [ ] ENV-16 other shared databases: register complete.
- [ ] Non-Railway Compose/systemd production stack: state whether it exists and provide logs/history if present.
- [ ] UI V4–V11 attestation signed.
- [ ] Manual-change and history-integrity attestation signed.
- [ ] Railway configuration, deployment, and pre-deploy logs attached.
- [ ] Backup and restore lineage attached.
- [ ] Collection metadata attached: collector, role, UTC timestamp, exact command, read-only confirmation, redaction statement.
- [ ] No credentials, connection strings, application rows, customer data, or secret values included.

### 9.2 Acceptance criteria

The package is accepted only when:

1. A named owner or DBA attests to every non-local database that could contain PIZZORA schema.
2. Each database has an identity record and raw history output.
3. Each `_sqlx_migrations` row matches a known lineage checksum, or the table is absent.
4. Each `flyway_schema_history` row is V1–V3 with the pinned checksums, or the table is absent.
5. Schema discriminators and `cart_items` foreign keys agree with the history rows.
6. The owner states whether each environment is disposable or protected.
7. No unexplained database, backup, or restored copy remains outside the inventory.
8. Railway configuration and pre-deploy execution are evidenced or explicitly stated to be absent.

### 9.3 Result routing

| Finding | Routing |
|---|---|
| No UI V4–V11 in any shared database | UD-06 can move toward `RESOLVED — EVIDENCE SUFFICIENT`, subject to the audit criteria |
| UI V4–V11 in one or more shared databases | Stop; produce a database-specific reconciliation or fresh-database plan; do not renumber |
| Mixed or manually edited history | Stop; DBA plan required |
| Incomplete inventory | `UD-06 BLOCKED — CRITICAL EVIDENCE MISSING` |
| Missing Railway logs but complete database evidence | Record as a residual provenance gap; do not infer execution from deployment status |

### 9.4 Cover sheet

| Field | Value |
|---|---|
| Submission title | UD-06 owner evidence submission |
| Submitted by |  |
| Role |  |
| Organization |  |
| UTC date/time |  |
| Environments covered |  |
| Environments explicitly absent |  |
| Collector (if different) |  |
| Read-only transaction confirmed | Yes / No |
| Redaction statement |  |
| Attachments |  |
| Signature or approval reference |  |

### 9.5 Final statement

This package requests evidence only. It does not approve UD-05, does not authorize V12–V19, does not authorize a production or staging migration, and does not authorize a cutover. Any migration decision remains blocked until the owner returns a complete, signed package and the companion audit is updated.
