# PIZZORA — Database Ownership & Migration Specification (`M1-07`)

> **Status:** `COMPLETED` *(Policy Requirement Closed via `M1-09`: `UD-05` Option A `APPROVED` & `UD-06` Option B `APPROVED` for disposable PG 18.6 only; actual shared/prod DBA history attestation remains **`OWNER_EVIDENCE_REQUIRED`** prior to `M11`/`M12`; `M2`–`M12` runtime tests **`NOT_EXECUTED`** per `BL-01`)*  
> **Task:** `M1-07` (Resolve and document database ownership)  
> **Architecture Basis:** [`docs/adr/0001-rust-backend-and-custom-authentication.md`](adr/0001-rust-backend-and-custom-authentication.md) (`AD-01`, `AD-05`, `AD-06`), [`docs/RUST_PORT_BASELINE.md`](RUST_PORT_BASELINE.md) §7, [`docs/RUST_PORT_OWNER_DECISION_REGISTER.md`](RUST_PORT_OWNER_DECISION_REGISTER.md), [`/PROGRESS.md`](/PROGRESS.md)  
> **Last Verified Against Code:** `2026-12-08` *(Policy synchronized `2026-12-08`; zero live PostgreSQL/Cargo executions — runtime tests marked `NOT_EXECUTED` per `BL-01`)*

---

## Document Control & Scope

- **Purpose:** Establish PostgreSQL schema ownership, immutable migration lineage, Flyway-to-SQLx handoff architecture, advisory-locked migration execution rules, domain-by-domain table ownership, unresolved owner decisions (`UD-05`, `UD-06`), disposable staging database specifications, and the M2/M11 verification plan.
- **Evidence Discipline:** Every file path, SHA-256 hash, Flyway CRC32 checksum, lock key, table name, index name, and line reference below was verified directly from disk inspection of `rust/crates/pizzora-db/`, `backend/src/main/resources/db/migration/`, `backend/src/main/kotlin/com/pizzora/backend/core/db/DatabaseFactory.kt`, `rust/crates/pizzora-api/src/main.rs`, `rust/crates/pizzora-workers/src/main.rs`, `rust/crates/pizzora-config/src/lib.rs`, `tools/golden-vectors/flyway_11_3_4_checksums.json`, `infra/`, `.railway/`, and `/PROGRESS.md`.
- **Superseded Prior Artifact Corrections:** This specification supersedes incorrect or unsubstantiated claims in prior repository planning docs where directly contradicted by code on disk:
  1. `docs/RUST_PORT_ARCHITECTURE.md` §6.2 claims `UD-05` was closed in M2, claims `EXPECTED_PHASE8_CONSTRAINTS` (`19` constraints) is implemented in `migrator.rs`, cites absent `docs/RUST_PORT_M2_REPORT.md` (`BL-02`), and references a `realtime_events` table. **On-disk reality:** `RUST_PORT_M2_REPORT.md` does not exist (`BL-02`), `migrator.rs:628-658` checks `5` base + `18` inline Phase 8 constraint rows with no `EXPECTED_PHASE8_CONSTRAINTS` constant (`BL-03`), no `realtime_events` table exists (`outbox_events` + `event_stream_cursor` hold the sequenced stream), and **`UD-05` + `UD-06` remain `OWNER_DECISION_REQUIRED`**.
  2. `infra/RUNBOOK.md` §12.1 #4 (line 250) and §12.2 Step 5 (line 280) claim initial Rust production cutover remains `V1`–`V3` parity with `mode: AdoptExistingFlywayV1ToV3` and `applied_or_verified_versions: [1, 2, 3]`. **On-disk reality:** `migrator.rs:14, 160-164, 338-350` embeds all 11 migrations (`0001`–`0011`), logs `HandoffMode::AdoptedExistingFlyway`, applies `0004`–`0011` immediately via `MIGRATOR.run_direct`, and returns `applied_or_verified_versions: [1..=11]`.
  3. `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md:344` misattributes lock key `884_210_001` to the event sequencer (`docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` §3 already corrected this: `884_210_001` is `MIGRATION_ADVISORY_LOCK_KEY` in `migrator.rs:12`; `748_291_041` is `EVENT_SEQUENCER_LOCK_KEY` in `sequencer.rs:12`).

---

## 1. Database Ownership Model

### 1.1 Single Source of Truth vs. Ephemeral State

| Store | Engine / Image | Ownership & Durability Role | Allowed Data | Prohibited Use |
|---|---|---|---|---|
| **Primary Relational DB** | **PostgreSQL 18.6** (`postgres:18-alpine` in `infra/docker-compose.prod.yml` & `infra/docker-compose.rust-staging.yml`; `postgres:16-alpine` in local dev `infra/docker-compose.yml`) | **Single authoritative durable store** for all business state, auth/sessions, catalog, inventory/recipes, carts, orders, payments/refunds, outbox/sequenced events, notifications, and audit logs. Owned exclusively by Rust `pizzora-db` migrations. | All 51 canonical domain tables + SQLx `_sqlx_migrations` (and read-only verified legacy `flyway_schema_history` during adoption). | Direct DDL outside `pizzora-db/migrations/`; concurrent Ktor + Rust worker writes; ad-hoc production mutation without migration/approval. |
| **Cache & Realtime Broker** | **Redis 7** (`redis:7-alpine`, `--appendonly yes`) | **Ephemeral acceleration & fan-out only** (`EphemeralCacheStore` / `RedisStore` in `pizzora-db/src/redis.rs`). | Catalog menu cache, single-use WS tickets (`ws_ticket:*`, 30s TTL), rate-limit counters, and realtime Pub/Sub channel `pizzora:realtime:events`. | Durable source of truth. When `REDIS_REQUIRED=false`, `pizzora-db` falls back to PostgreSQL (`ws_tickets`) and in-memory token/rate stores (`InMemoryCacheStore`). |
| **Object Storage** | **S3 / MinIO / Railway Bucket** (`S3_ENABLED` in `pizzora-config`) | Binary product image blobs (`object_key` metadata stored durably in PostgreSQL `product_images`). | JPEG/PNG/WebP product image bytes uploaded via presigned PUT URLs. | Authoritative catalog metadata without PostgreSQL `product_images` row state (`PENDING` / `ACTIVE` / `DELETED`). |

### 1.2 Rust Crate & Process Ownership Matrix

Under **AD-01** and **AD-06**, `rust/crates/pizzora-db` is the **sole migration and persistence infrastructure crate**. TypeScript/Node.js backend processes and ORMs are prohibited (**AD-03**).

| Binary / Crate / Stack | Role in Database Topology | Schema DDL Authority | Pool / Connection Profile (Current Implemented) | Notes / Open Topology Decision |
|---|---|---|---|---|
| **`pizzora-db`** (library crate) | Owns SQLx connection builder (`pool.rs`), embedded `MIGRATOR` (`0001`–`0011`), advisory-locked handoff (`migrator.rs`), and repository/domain services (`audit`, `coupons`, `inventory`, `notifications`, `orders`, `outbox`, `users`, `ws_tickets`). | **SOLE DDL AUTHORITY** (via embedded `sqlx::migrate!("./migrations")` and explicit CLI invocation). | Builds `PgPoolOptions` with `max_connections` / `min_connections` / `acquire_timeout`. | Zero outbox encryption keys or AEAD decryption logic (`pizzora-db/src/lib.rs:2`). |
| **`pizzora-api --migrate-only`** (CLI job / Railway `preDeploy`) | Acquires `pg_advisory_lock(884_210_001)`, validates Flyway/SQLx state, applies pending `0001`–`0011`, checks 51-table invariants, releases lock, and exits. | **Authorized Migration Runner** (single-shot pre-deploy). | Dedicated short-lived pool (`DATABASE_MAX_POOL_SIZE=4`, `min_connections=1` in Compose `rust-migrate` / `migrate`; `run_locked_handoff` uses 1 connection from pool). | Must complete **before** `pizzora-api` and `pizzora-workers` start (`RUN_MIGRATIONS_ON_STARTUP=false` in staging/prod). |
| **`pizzora-api --preflight-only`** (CLI read-only probe) | Executes zero-DDL `verify_migration_readiness_readonly`; optionally asserts `active_worker_sessions == 0` (`--require-zero-workers`) and `outbox_dead_letter_count == 0` (`--require-zero-dead-letters`). | **Read-Only** (zero writes, zero DDL). | Short-lived inspection pool; exits non-zero on unsafe state or assertion failure. | Fails with `UnsafeDatabaseState` on an uninitialized empty DB (`migrator.rs:415-420`) — must run `--migrate-only` first on fresh DBs. |
| **`pizzora-api`** (HTTP + WS runtime, `:8080`) | Serves all 103 HTTP/WS operations across auth (`pizzora-auth`), catalog, cart, checkout, orders, payments (`pizzora-payments`), KDS, owner, reporting, audit, and notifications. | **Forbidden in Production** (`RUN_MIGRATIONS_ON_STARTUP=false`); runs read-only `verify_catalog_invariants` at boot (`pizzora-api/src/main.rs:81-84`). | `DATABASE_MAX_POOL_SIZE=15`, `DATABASE_MIN_CONNECTIONS=2` (in `.railway/railway.ts`, `.railway/railway.template.ts`, `docker-compose.*.yml`). | Default in `pizzora-config/src/lib.rs:95,100`: `max_pool_size=20`, `run_migrations_on_startup = !is_production`. |
| **`pizzora-workers`** (Worker runtime, `:8081`) | Executes 4 background loops: `EventSequencerWorker`, `OutboxDispatcherWorker`, `ExpirySweepWorker`, `RazorpayReconciliationWorker`. | **Forbidden in Production** (`RUN_MIGRATIONS_ON_STARTUP=false`); runs read-only `verify_catalog_invariants` at boot (`pizzora-workers/src/main.rs:50-53`). Also supports `--migrate-only` (`lines 30-40`). | `DATABASE_MAX_POOL_SIZE=5`, `DATABASE_MIN_CONNECTIONS=1` (in `.railway/railway.ts`, `docker-compose.*.yml`). Shares one PostgreSQL instance with `pizzora-api`. | **`OD-ARCH-01` (`OWNER_DECISION_REQUIRED`):** Current IaC deploys separate `pizzabi-worker` service vs. Phase 9 `D9-05`/`D9-07` plan to embed `WorkerSupervisor` with split `api_pool` + `worker_pool` inside unified `pizzora-api`. |
| **Ktor `backend/` (`Application.kt` + `WorkerMain.kt`)** (`AD-05`) | Retained reference and rollback backend only. Uses `DatabaseFactory.kt` (HikariCP + Exposed + JDBC + Flyway `V1`–`V3`). | **Frozen Reference** (cannot add `V4+` competing with Rust `0004`–`0011`; rollback sets `RUN_MIGRATIONS_ON_STARTUP=false` & `verifyMigrated=true`). | `pizzora-hikari` (`DatabaseFactory.kt:44`). | **Critical Coexistence Hazard (`BL-09`):** Never run Ktor `WorkerMain` concurrently with `pizzora-workers`, and never point Ktor `WorkerMain` at a DB containing Rust `EMAIL_DELIVERY_REQUESTED` rows (`OutboxDispatcherWorker.kt:658-715`). Also `.railway/railway.ktor-rollback.ts` currently omits Ktor worker (`BL-12`). |

### 1.3 Connection Budget & Single-Writer Rules

1. **PostgreSQL `max_connections` Budget:**
   - Staging (`infra/docker-compose.rust-staging.yml:19`): `max_connections=100` vs configured pools (`api=15` + `worker=5` + `migrate=4` = `24`).
   - Production (`infra/docker-compose.prod.yml:15`): `max_connections=150` vs configured pools (`api=15` + `worker=5` + `migrate=4` = `24`, allowing scale-out without exhausting PG superuser/admin slots).
2. **Sequencer Single-Writer Concurrency Control (`sequencer.rs:12, 31-45`):**
   - `EventSequencerWorker` acquires transaction-scoped `pg_advisory_xact_lock(748_291_041)` and `SELECT ... FOR UPDATE` on singleton row `event_stream_cursor (id = 1)` so `outbox_events.stream_seq` remains strictly monotonic without gaps across multi-replica bursts.
3. **Outbox Row-Level Claiming (`outbox.rs:90-179, 348-392`):**
   - Payment/refund, email, and broadcast lanes claim rows using `FOR UPDATE SKIP LOCKED` and lease them (`dispatch_status = 'PROCESSING'`, `attempts = attempts + 1`, `next_attempt_at = NOW() + make_interval(secs => $2)`).
   - *Gap Noted (`BL-10` / Phase 9 §10):* Current SQLx leases use timestamps without a worker instance UUID / fencing generation column.
4. **Mixed-Worker Prohibition (`BL-09`):**
   - Ktor's `OutboxDispatcherWorker.kt:658-715` calls `RealtimeEventMapper.mapOutboxRow(...)` for all `stream_seq IS NOT NULL` rows outside `PAYMENT_GATEWAY_ORDER_REQUESTED` / `REFUND_REQUESTED`. Because `RealtimeEventMapper` does not recognize `EMAIL_DELIVERY_REQUESTED`, Ktor treats `mapped == null` and immediately executes `markDispatched(entry.base.id)`, **silently discarding encrypted Rust auth emails without SMTP delivery**.

---

## 2. Complete Migration Inventory

### 2.1 Historical Flyway Baseline (`backend/src/main/resources/db/migration/`)

Immutable baseline authored for Ktor (`org.flywaydb:flyway-core:11.3.4`), byte-for-byte identical to SQLx `0001`–`0003`:

| Flyway File | Version | Bytes | SHA-256 (Verified via `sha256sum`) | Flyway 11.3.4 CRC32 (`flyway_11_3_4_checksums.json`) | Summary of Contents |
|---|---|---|---|---:|---|
| `backend/src/main/resources/db/migration/V1__core_schema.sql` | `1` | `23,204` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | `-1549990012` | Core schema: **46 tables** across Groups A–I (`roles` .. `audit_logs`), foreign keys, `CHECK` constraints, and 11 inline indexes. |
| `backend/src/main/resources/db/migration/V2__seed_rbac_and_settings.sql` | `2` | `3,203` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | `-1701246598` | Seeds 3 fixed `roles` (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`), 22 `permissions`, `role_permissions` mappings, `restaurant_settings (id=1)`, and `event_stream_cursor (id=1, last_seq=0)`. |
| `backend/src/main/resources/db/migration/V3__hot_path_indexes.sql` | `3` | `1,655` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | `-1177665950` | Creates **13** named performance/partial indexes across `order_items`, `orders`, `refunds`, `inventory_ledger`, `outbox_events`, `product_variants`, `product_images`, `cart_items`, and `scheduled_slot_reservations`. |

### 2.2 Canonical SQLx Migrations (`rust/crates/pizzora-db/migrations/`)

Embedded at compile time via `sqlx::migrate!("./migrations")` (`migrator.rs:14`). Total active migrations on disk: **11 files** (`0001`–`0011`), producing **51 application tables** and **25 named invariant indexes** (`13` V3 + `12` Phase 8, alongside `11` inline V1 indexes).

| Version | File | Bytes | SHA-256 (Verified via `sha256sum`) | Status & Lineage | Objects Created / Altered |
|---:|---|---:|---|---|---|
| `1` | `0001_core_schema.sql` | `23,204` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` | Byte-identical mirror of `V1__core_schema.sql` (`IMMUTABLE`) | Creates **46 tables** + 11 inline indexes (`idx_user_sessions_user_revoked`, `idx_refresh_tokens_family`, `idx_refresh_tokens_expires`, `idx_ws_tickets_unconsumed_expires`, `idx_addresses_user`, `idx_products_category_active`, `idx_orders_status_created`, `idx_orders_customer_created`, `idx_order_status_history_order`, `idx_inventory_reservations_active_expires`, `idx_inventory_ledger_ingredient_created`, `idx_coupon_reservations_lookup`, `idx_scheduled_slot_reservations_active_expires`, `idx_payment_attempts_open_expires`, `idx_outbox_unsequenced`, `idx_outbox_stream_seq`, `idx_outbox_dispatch_queue`, `idx_notification_inbox_user_unread`, `idx_audit_logs_created`, `idx_audit_logs_entity` — *20 inline `CREATE INDEX` statements inside V1/0001*). |
| `2` | `0002_seed_rbac_and_settings.sql` | `3,203` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` | Byte-identical mirror of `V2__seed_rbac_and_settings.sql` (`IMMUTABLE`) | Seeds 3 roles, 22 permissions, role-permission grants, `restaurant_settings` (`id=1`, `gst_bps=500`, `Asia/Kolkata`), `event_stream_cursor` (`id=1`, `last_seq=0`). |
| `3` | `0003_hot_path_indexes.sql` | `1,655` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` | Byte-identical mirror of `V3__hot_path_indexes.sql` (`IMMUTABLE`) | Creates **13** named indexes (`EXPECTED_V3_INDEXES`): `idx_order_items_order_id` .. `idx_scheduled_slot_res_slot_status`. |
| `4` | `0004_product_toppings.sql` | `898` | `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263` | Phase 8 (`UD-05` pending formal sign-off) | Creates table `product_toppings(product_id, topping_id, sort_order, PK)` with `ON DELETE CASCADE` FKs to `products` & `toppings`; seeds `products CROSS JOIN toppings`. |
| `5` | `0005_cheeses.sql` | `467` | `f8a5c52fe22f9a80c96c3a10e51ea655aaab8b1b08876ae4ed6405e4826d8999` | Phase 8 (`UD-05` pending formal sign-off) | Creates table `cheeses(id, product_id, name, extra_price_paise >= 0, is_active, sort_order, created_at, UNIQUE(product_id, name))`. |
| `6` | `0006_sauces.sql` | `465` | `b8ad89b395a82a071894ad139bfc5b6084a2fd74c38f8942311f73ee8611489b` | Phase 8 (`UD-05` pending formal sign-off) | Creates table `sauces(id, product_id, name, extra_price_paise >= 0, is_active, sort_order, created_at, UNIQUE(product_id, name))`. |
| `7` | `0007_standard_toppings.sql` | `795` | `3ab151902a70816faa507e21c6de0a5470f349226314e0fa8318c0f97d8c034c` | Phase 8 (`UD-05` pending formal sign-off) | Creates table `standard_toppings(id, product_id, name, is_veg, extra_price_paise >= 0, is_default, is_active, sort_order, created_at, UNIQUE(product_id, name))`. |
| `8` | `0008_half_and_half.sql` | `815` | `87e83eade5280147ed744f07e43d8df04863f6974604a7065f1ba6429078949b` | Phase 8 (`UD-05` pending formal sign-off) | Creates table `half_and_half_configs(id, product_id, name, left_topping_ids, right_topping_ids, half_and_half_surcharge_paise >= 0, is_active, sort_order, created_at, UNIQUE(product_id, name))`. |
| `9` | `0009_cart_modifier_columns.sql` | `680` | `4c614828a12fc5b83785d76cd3117ca43cfc50d1105a139ecfc160da4ba4eb56` | Phase 8 (`UD-05` pending formal sign-off) | `ALTER TABLE cart_items` adds **6** nullable/defaulted columns (`cheese_id` FK `ON DELETE SET NULL`, `sauce_id` FK `ON DELETE SET NULL`, `standard_topping_ids` JSONB `'[]'`, `half_and_half_config_id` FK `ON DELETE SET NULL`, `half_and_half_left_topping_ids` JSONB `'[]'`, `half_and_half_right_topping_ids` JSONB `'[]'`). |
| `10` | `0010_order_modifier_columns.sql` | `992` | `568b836042c389b9180fe15de63d6b077352dcb0e5411e9684966a4a8596f6d6` | Phase 8 (`UD-05` pending formal sign-off) | `ALTER TABLE order_items` adds **11** snapshot/ID columns **with no FKs** (`variant_id`, `crust_id`, `cheese_id`, `sauce_id`, `topping_ids`, `standard_topping_ids`, `standard_topping_removed_ids`, `half_and_half_config_id`, `half_and_half_left_topping_ids`, `half_and_half_right_topping_ids`, `modifiers_snapshot` `'{}'`). |
| `11` | `0011_modifier_indexes.sql` | `1,704` | `ddfa1b089a394e0d10bea49c78d346c012abba951d473112b2e553d8a9aae517` | Phase 8 (`UD-05` pending formal sign-off) | Creates **12** indexes (`EXPECTED_PHASE8_INDEXES`): `idx_product_toppings_topping` .. `idx_order_items_modifiers_gin` (including GIN indexes on `cart_items.standard_topping_ids` and 5 JSONB modifier arrays on `order_items`). |

*(Note: `0001_core_schema.sql` contains 20 `CREATE INDEX` statements inline across Groups A–I, `0003_hot_path_indexes.sql` adds 13 indexes, and `0011_modifier_indexes.sql` adds 12 indexes = **45 explicit `CREATE INDEX` objects** alongside PK/UNIQUE indexes; `migrator.rs` explicitly checks the **25** indexes in `EXPECTED_V3_INDEXES` + `EXPECTED_PHASE8_INDEXES`.)*

### 2.3 Migration Tracking Tables & Explicitly Absent Proposals

- **Metadata / History Tables (2 tables):**
  1. `public.flyway_schema_history`: Created by Flyway `11.3.4` (`DatabaseFactory.kt`) on Ktor-bootstrapped databases. Contains `installed_rank`, `version`, `description`, `type`, `script`, `checksum`, `installed_by`, `installed_on`, `execution_time`, `success`. **Verified read-only** by `pizzora-db` during `AdoptedExistingFlyway` and `--preflight-only`. Not created on fresh Rust bootstraps (`FreshBootstrap`).
  2. `public._sqlx_migrations`: Created by `pizzora-db` (`ensure_sqlx_baseline_1_to_3` or `MIGRATOR.run_direct`). Contains `version BIGINT PRIMARY KEY`, `description TEXT`, `installed_on TIMESTAMPTZ`, `success BOOLEAN`, `checksum BYTEA` (SHA-384), `execution_time BIGINT`.
- **Non-Existent / Rejected Migration Artifacts (Verified `0` files on disk):**
  - `0020`–`0027` proposed migrations referenced in legacy plans: **absent (`0` files)**.
  - `V12`–`V19` Flyway reissue files: **absent (`0` files)**.
  - Nightly branch `0004_custom_pizza_builder.sql` (version-4 collision): **absent (`0` files)**.
  - Proposed `0012_worker_lease_fencing.sql` (Phase 9 §15.4): **absent (`0` files)**, gated behind `OD-ARCH-01` & M7.

---

## 3. Migration Immutability Rules (`AD-06`)

1. **Historical Freeze Rule:** `backend/src/main/resources/db/migration/V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, and `V3__hot_path_indexes.sql`, together with their mirrors `rust/crates/pizzora-db/migrations/0001_core_schema.sql`, `0002_seed_rbac_and_settings.sql`, and `0003_hot_path_indexes.sql`, are **permanently immutable**. Neither whitespace, comments, line endings, nor SQL statements may be altered.
2. **Canonical Lineage Lock (`0001`–`0011`):** Existing files `0001`–`0011` must never be renamed, deleted, reordered, or renumbered without an explicit written owner amendment closing **`UD-05`**. New schema additions (e.g., future worker lease fencing or M4 hardening columns if needed) must be appended strictly as `0012+`.
3. **Dual Checksum Enforcement (Zero Auto-Repair):**
   - **Flyway CRC32 (`migrator.rs:193-233, 500-580`):** Before adopting any Flyway database, `verify_flyway_history` validates every row in `flyway_schema_history`:
     - Any row with `success = FALSE` aborts with `FlywayHistoryInvalid` (*"manual DBA intervention required — auto-repair is forbidden"*).
     - Only `SCHEMA` row (`version IS NULL`) and versions `"1"`, `"2"`, `"3"` are permitted; any version `V4+` or missing `V1`–`V3` aborts adoption.
     - Computed IEEE CRC32 (stripping optional UTF-8 BOM `0xEF 0xBB 0xBF` and splitting lines on `\r\n`, `\n`, or `\r`) must equal the oracle values (`-1549990012`, `-1701246598`, `-1177665950`), otherwise `DbError::MigrationChecksumMismatch`.
   - **SQLx SHA-384 (`migrator.rs:760-827`):** `verify_existing_sqlx_migrations` checks every row in `_sqlx_migrations`: any `success = FALSE`, unknown version not in `MIGRATOR`, or `checksum` mismatch against `migration.checksum` fails closed (`UnsafeDatabaseState` / `SqlxChecksumMismatch`).
4. **Expand-and-Contract Rule While Ktor Rollback Exists (`AD-05`, `RUNBOOK.md` §12.4):**
   - Notice `0004`–`0011` obey expand-and-contract against `V1`–`V3`: all new columns on `cart_items` (`0009`) and `order_items` (`0010`) are either `NULL`able or have `DEFAULT` values (`'[]'::jsonb`, `'{}'::jsonb`), and all new catalog modifier tables (`0004`–`0008`) are strictly additive.
   - Until explicit owner-approved Ktor retirement (`M12-11`), any future `0012+` migration must likewise remain backward-compatible with frozen Ktor queries (no column drops, renames, type changes, or `NOT NULL` columns without `DEFAULT`).
5. **Production & Shared-DB Protection:** Never execute SQLx migrations, test cleanups, or `--bootstrap-owner` against shared staging or production DBs during development or without **`UD-06`** applied-history attestation and explicit cutover authorization (`M12-01`).

---

## 4. Migration Execution Architecture

### 4.1 Verified Implemented Behavior (`pizzora-db`, `pizzora-api`, `pizzora-workers`)

1. **Dedicated Single-Connection Advisory Lock (`migrator.rs:12, 257-315`):**
   - `run_locked_handoff(&pool)` acquires one `PgConnection`, executes `SELECT pg_advisory_lock(884210001)` (`MIGRATION_ADVISORY_LOCK_KEY = 884_210_001`), captures `pg_backend_pid()`, runs `execute_locked_handoff`, and calls `SELECT pg_advisory_unlock(884210001)`.
   - On any work error or unlock failure (`lines 297-314`), `migrator.rs` explicitly calls `conn.close().await` instead of returning a potentially aborted/dirty connection to `PgPool` (which immediately drops PostgreSQL session advisory locks too).
2. **Three Execution Modes (`execute_locked_handoff`, `migrator.rs:317-393`):**
   - **Path A — `AdoptedExistingFlyway` (`flyway_exists == true`):**
     1. Calls `verify_flyway_history` (checks `V1`–`V3` CRC32 checksums).
     2. Calls `verify_baseline_invariants` (46 `EXPECTED_BASELINE_TABLES`, 13 `EXPECTED_V3_INDEXES`, 5 base constraints, V2 seeds).
     3. Calls `ensure_sqlx_baseline_1_to_3`: creates `_sqlx_migrations` if needed and inserts versions `1`, `2`, `3` with `success = TRUE`, `execution_time = 0`, and `MIGRATOR`'s SHA-384 checksums **without re-executing `0001`–`0003` DDL**.
     4. Calls `verify_existing_sqlx_migrations` -> runs `MIGRATOR.run_direct` (which applies `0004`–`0011`) -> runs `verify_catalog_invariants` (51 tables + 25 indexes + 5 base + 18 Phase 8 constraints + V2 seeds).
   - **Path B — `ResumedSqlx` (`!flyway_exists && sqlx_exists`):**
     1. Calls `verify_existing_sqlx_migrations` -> `MIGRATOR.run_direct` -> `verify_catalog_invariants`.
   - **Path C — `FreshBootstrap` (`!flyway_exists && !sqlx_exists`):**
     1. Counts `BASE TABLE`s in `public`; if `existing_table_count > 0`, **aborts** with `DbError::UnsafeDatabaseState` (refuses to mutate an unmanaged schema).
     2. Runs `MIGRATOR.run_direct` (`0001`–`0011`) -> `verify_catalog_invariants`.
3. **CLI & Startup Separation (`pizzora-api/src/main.rs:28-85`, `pizzora-workers/src/main.rs:22-54`):**
   - `--preflight-only`: Zero-DDL read-only probe (`verify_migration_readiness_readonly`); emits JSON `MigrationPreflightReport`; enforces `--require-zero-workers` (fails if `active_worker_sessions > 0`) and `--require-zero-dead-letters` (fails if `outbox_dead_letter_count > 0`).
   - `--migrate-only`: Runs `run_locked_handoff`, logs `mode`, `backend_pid`, `applied_or_verified_versions`, closes pool, exits `0`.
   - Steady-state runtime (`RUN_MIGRATIONS_ON_STARTUP`):
     - Defaults to `!is_production` (`false` when `PIZZORA_ENV=production`, `true` otherwise; `pizzora-config/src/lib.rs:99-100`).
     - When `false`, both `pizzora-api` and `pizzora-workers` acquire one connection and run `verify_catalog_invariants` read-only at startup before opening HTTP/worker listeners.
4. **Catalog Invariant Depth Implemented Today (`migrator.rs:582-739`):**
   - **Tables (`51`):** `46` `EXPECTED_BASELINE_TABLES` + `5` Phase 8 tables (`EXPECTED_TABLES`). Note this checks *presence* of required tables (`missing_tables.is_empty()`), not absence of extra tables.
   - **Indexes (`25`):** `13` `EXPECTED_V3_INDEXES` + `12` `EXPECTED_PHASE8_INDEXES`.
   - **Constraints (`5` base + `18` Phase 8 inline):**
     - Always checked: `users/u`, `orders/u`, `payment_attempts/u`, `notification_inbox/u`, `inventory/c`.
     - When `phase8 == true` (`verify_catalog_invariants`): `product_toppings/{p,f}` + `cheeses, sauces, standard_toppings, half_and_half_configs/{p,u,f,c}` (`18` table/type pairs).
   - **Seeds:** `roles` count == `3` (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`), `permissions` count >= `22`, `restaurant_settings WHERE id = 1` exists, `event_stream_cursor WHERE id = 1` exists.

### 4.2 Documented Target Behavior, Gaps & Drift to Remediate in M2 / M10

| ID | Current Reality vs. Target Requirement | Severity | Target Milestone |
|---|---|---|---|
| **`BL-03`** | `docs/RUST_PORT_ARCHITECTURE.md` §6.2 claims a `19`-constraint constant `EXPECTED_PHASE8_CONSTRAINTS` exists; `migrator.rs` uses inline `18` `(table, contype)` checks in `verify_invariants_inner` (`lines 637-657`, omitting explicit per-constraint name verification or extra base constraints like `cart_items` / `order_items` / `product_toppings`). | Critical | `M2` (`M2-06`..`M2-09`) |
| **`BL-12` (Runbook)** | `infra/RUNBOOK.md` §12.2:280 states `--migrate-only` logs `AdoptExistingFlywayV1ToV3` and `applied_or_verified_versions: [1, 2, 3]`, contradicting `migrator.rs:338-350` (`AdoptedExistingFlyway` and `[1..=11]`). | High | `M2-14` / `M10-14` |
| **`BL-10` / Topology (`OD-ARCH-01`)** | `.railway/railway.ts` runs 2 binaries (`pizzora-api` preDeploy `--migrate-only` + `pizzora-workers` no preDeploy) with `RUN_MIGRATIONS_ON_STARTUP=false`. Phase 9 `D9-05`/`D9-07` proposes 1 unified process with `api_pool`, `worker_pool`, and `0012_worker_lease_fencing.sql`. | Decision-Gated | `M1-09`, `M7`, `M10` |
| **Drain Before Sweep (`outbox.rs:296-345`)** | `ExpirySweepWorker` calls `scrub_expired_email_envelopes` (`payload_json->'sealed_envelope' := null`) and `purge_expired_dispatched_email_rows` (`DELETE ... WHERE dispatch_status IN ('DISPATCHED', 'DEAD_LETTER')`). Cutover/drain procedures require exporting `DEAD_LETTER` and `sealed_envelope` audit rows *before* sweep/purge runs. | High | `M7-07`, `M10`, `M12` |
| **Persistent Auto-Bootstrap (`BL-11`)** | `pizzora-api/src/main.rs:122-146` runs `BootstrapOwner::bootstrap` on every API server boot if `BOOTSTRAP_OWNER_EMAIL` + `BOOTSTRAP_OWNER_PASSWORD` are set, rather than restricting DB owner creation strictly to `--bootstrap-owner`. | High | `M4-08` |

---

## 5. Schema Ownership & Application Data (All 13 Domains + Tracking Tables)

All **51 application tables** (`46` from `0001_core_schema.sql` + `5` from `0004`–`0008`) plus **2 migration metadata tables** (`flyway_schema_history`, `_sqlx_migrations`) = **53 tables total** on an adopted database (`52` on fresh SQLx bootstrap).

| # | Domain | Tables Owned (`Migration Origin`) | Primary Write Owner(s) | Secondary Reader(s) | Integrity / Retention / PII Notes |
|---:|---|---|---|---|---|
| **1** | **Users, Auth, Sessions, Tokens & WS Tickets** | `users`, `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, `ws_tickets` (`0001`) | `pizzora-auth` (`AuthService`, `BootstrapOwner`), `pizzora-db` (`UsersService`, `WsTicketRepository`), `pizzora-workers` (`ExpirySweepWorker` deletes expired `ws_tickets` / `email_verification_tokens` / `password_reset_tokens` / `refresh_tokens`) | `pizzora-api` (`extractors.rs`, `routes/auth.rs`, `routes/realtime.rs`, `routes/orders_payments.rs`) | PII (`email`, `full_name`, `phone`, `ip_address`). Secrets hashed at rest: `password_hash` (Argon2id), `refresh_tokens.token_hash` / `email_verification_tokens.token_hash` / `password_reset_tokens.token_hash` / `ws_tickets.ticket_hash` (SHA-256). Protected data under **`UD-13`**. |
| **2** | **Staff & RBAC** | `roles`, `permissions`, `role_permissions` (`0001` + seeded `0002`), `staff` (`0001`) | `0002` migration seed (`roles`, `permissions`, `role_permissions`); `pizzora-db` (`UsersService` + `BootstrapOwner` write `staff`) | `pizzora-auth` (`AuthorizationService`), `pizzora-api` (`routes/users.rs`, `extractors.rs`) | Fixed 3 roles (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER`) & 22 seeded permissions enforced by `migrator.rs:681-699`. `staff.employee_code` UNIQUE; `staff.created_by` nullable FK `users(id)`. |
| **3** | **Customer Profile & Addresses** | `addresses` (`0001`), customer columns on `users` (`0001`) | `pizzora-db` (`UsersService`: profile update & address CRUD/default toggle) | `pizzora-api` (`routes/users.rs`, `services/checkout.rs` snapshots address into `orders.delivery_address_snapshot`) | PII (`line1`, `line2`, `landmark`, `pincode`, `city`). `addresses.user_id` cascades on user delete. |
| **4** | **Store Settings, Delivery Zones & Scheduled Slots** | `restaurant_settings` (`0001` + seeded `0002`), `delivery_zones` (`0001`), `scheduled_slots` (`0001`), `scheduled_slot_reservations` (`0001`) | `pizzora-api` (`services/config.rs`, `services/zones.rs`, `services/slots.rs`, `services/checkout.rs`), `pizzora-workers` (`ExpirySweepWorker`), `pizzora-payments` (`WebhookService`/`OrderService`) | `pizzora-api` (public catalog/config/zones/slots, pricing quote), `pizzora-db` (`OrderService`) | `restaurant_settings (id=1)` singleton (`CHECK (id = 1)`). `scheduled_slots` enforces `reserved_count <= max_capacity` and `UNIQUE(slot_date, fulfillment_type, start_time_ist)`. `scheduled_slot_reservations` enforces `UNIQUE(order_id)` & active partial expiry index. |
| **5** | **Catalog, Modifiers & Product Images** | `categories`, `products`, `product_variants`, `crust_options`, `toppings`, `product_images` (`0001`); `product_toppings` (`0004`); `cheeses` (`0005`); `sauces` (`0006`); `standard_toppings` (`0007`); `half_and_half_configs` (`0008`) | `pizzora-api` (`services/catalog.rs`, `routes/catalog.rs`, `routes/images.rs`); `0004` seeds `product_toppings` | `pizzora-api` (`services/checkout.rs`, `services/pricing.rs`, `routes/carts.rs`), `pizzora-db` (`OrderService` reorder), `pizzora-workers` (if expiry/image cleanup) | **11 tables total** (6 baseline + 5 Phase 8). `product_variants` prices in `BIGINT` paise (`>= 0`); `product_images.size_bytes <= 5242880` (`5 MiB`) and status `PENDING`/`ACTIVE`/`DELETED`. `product_toppings` FK cascades; Phase 8 `0005`–`0008` all carry `UNIQUE(product_id, name)` & `extra_price_paise >= 0`. |
| **6** | **Ingredients, Inventory, Recipes & Ledger** | `ingredients`, `inventory`, `variant_recipes`, `crust_recipes`, `topping_recipes`, `inventory_reservations`, `inventory_ledger` (`0001`) | `pizzora-db` (`InventoryService` adjustment/reserve/commit/release/restore), `pizzora-api` (`services/recipes.rs`, `services/checkout.rs`), `pizzora-workers` (`ExpirySweepWorker`) | `pizzora-api` (`routes/owner_ops.rs`, `services/reporting.rs`) | **7 tables total**. `inventory.available_qty` is `GENERATED ALWAYS AS (on_hand_qty - reserved_qty) STORED` with `CHECK (reserved_qty <= on_hand_qty)`. `inventory_ledger.operation_id` UNIQUE enforces idempotent ledger appends. Recipe tables enforce `ON DELETE RESTRICT` on `ingredients(id)` and `quantity > 0`. |
| **7** | **Carts & Cart Toppings** | `carts`, `cart_items` (`0001` + 6 cols `0009`), `cart_item_toppings` (`0001`) | `pizzora-api` (`routes/carts.rs`, `services/checkout.rs` clears cart on placement), `pizzora-db` (`OrderService` or cart merge) | `pizzora-api` (`services/pricing.rs`, `routes/carts.rs`) | `carts.user_id` UNIQUE (one cart per user). `cart_item_toppings.topping_id` is `ON DELETE RESTRICT`; `0009` modifier FK columns (`cheese_id`, `sauce_id`, `half_and_half_config_id`) use `ON DELETE SET NULL` for safe catalog retirement. |
| **8** | **Coupons, Reservations & Redemptions** | `coupons`, `coupon_reservations`, `coupon_redemptions` (`0001`) | `pizzora-db` (`CouponService`), `pizzora-api` (`services/checkout.rs`, `routes/coupons_zones_slots.rs`), `pizzora-workers` (`ExpirySweepWorker`) | `pizzora-api` (`services/pricing.rs`, `services/reporting.rs`) | `coupons.code` UNIQUE; `discount_type IN ('PERCENT_BPS', 'FLAT_PAISE')`. `coupon_reservations` & `coupon_redemptions` both enforce `UNIQUE(order_id)` preventing double-redemption per order. |
| **9** | **Orders, Order Items & Status History** | `orders` (`0001`), `order_items` (`0001` + 11 cols `0010`), `order_status_history` (`0001`) | `pizzora-api` (`services/checkout.rs`, `services/kitchen.rs`, `services/orders.rs`), `pizzora-db` (`OrderService`), `pizzora-payments` (`Capture`/`Webhook`/`Reconciler`), `pizzora-workers` (`ExpirySweepWorker`) | `pizzora-api` (`routes/orders_payments.rs`, `services/reporting.rs`, `services/kitchen.rs`), `pizzora-db` (`OrderService`) | `orders` enforces `UNIQUE(customer_id, idempotency_key)`, monotonic optimistic `version >= 1`, `request_hash`, and `order_number` UNIQUE. `order_items` `0010` modifier/ID columns intentionally omit FKs so historical snapshots survive catalog edits/deletions. Protected commercial/audit history (**`UD-13`**). |
| **10** | **Payments, Attempts, Events & Refunds** | `payments`, `payment_attempts`, `payment_events`, `refunds` (`0001`) | `pizzora-payments` (`PaymentService`, `CaptureService`, `RetryAndVerifyService`, `WebhookService`, `RefundService`, `ReconcileService`), `pizzora-api` (`services/checkout.rs`), `pizzora-workers` (`OutboxDispatcherWorker`, `RazorpayReconciliationWorker`, `ExpirySweepWorker`) | `pizzora-api` (`routes/orders_payments.rs`, `services/reporting.rs`), `pizzora-db` (`OrderService` order detail) | Financial ledger invariants: `refunded_paise <= captured_paise`, `UNIQUE(order_id)` on `payments`, `UNIQUE(idempotency_receipt)` & nullable `UNIQUE(gateway_order_id, gateway_payment_id)` on `payment_attempts`, `UNIQUE(gateway_event_id)` on `payment_events`, `UNIQUE(idempotency_key)` & nullable `UNIQUE(gateway_refund_id)` on `refunds`. Protected financial evidence (**`UD-13`**). |
| **11** | **Outbox & Commit-Ordered Event Stream** | `event_stream_cursor` (`0001` + seeded `0002`), `outbox_events` (`0001`) | **Producers:** `pizzora-db`/`pizzora-api`/`pizzora-payments` (`OutboxRepository::insert_outbox_event`), `pizzora-auth` (encrypted `EMAIL_DELIVERY_REQUESTED`); **Consumers:** `pizzora-workers` (`EventSequencerWorker` assigns `stream_seq` + advances `event_stream_cursor(id=1)`; `OutboxDispatcherWorker` leases & marks `DISPATCHED`/`DEAD_LETTER`; `ExpirySweepWorker` scrubs `sealed_envelope` & purges `EMAIL_DELIVERY_REQUESTED`) | `pizzora-api` (`routes/realtime.rs` WebSocket replay `?since_seq=` reads sequenced `outbox_events`), `--preflight-only` | No `realtime_events` table exists; `outbox_events.stream_seq` IS the authoritative replay log. Warning: `ExpirySweepWorker` deletes `DEAD_LETTER` email rows after `WORKER_OUTBOX_RETENTION_DAYS` (`7` days default) (`outbox.rs:326-345`) — export required before purge/cutover. |
| **12** | **Notifications & Preferences** | `notification_inbox`, `notification_preferences` (`0001`) | `pizzora-db` (`NotificationService`), `pizzora-workers` (`OutboxDispatcherWorker` inserts inbox alerts respecting `notification_preferences`; `ExpirySweepWorker` cleanup if any), `pizzora-payments` (owner payment/refund alerts) | `pizzora-api` (`routes/users.rs` inbox & preference endpoints) | `notification_inbox` enforces `UNIQUE(user_id, event_id)` for idempotent at-least-once outbox fan-out. `notification_preferences.user_id` PK FKs `users(id)`. |
| **13** | **Audit Logs** | `audit_logs` (`0001`) | `pizzora-db` (`record_audit_log` / `AuditService`), `pizzora-api` (catalog, coupons, zones, slots, inventory, orders, owner overrides, refunds), `pizzora-workers` (refund permanent failure, expiry/reconciliation audit rows) | `pizzora-api` (`routes/owner_ops.rs` `GET /api/v1/owner/audit-logs` with keyset cursor `(created_at, id)`) | Append-only governance log (`before_json`, `after_json`, `correlation_id`, `ip_address`). Known gaps: `BL-07` (`PAYMENT_AMOUNT_MISMATCH` missing audit row in `pizzora-payments/src/capture.rs`) and `BL-14` #5 (auth events not yet audited). |
| **Meta** | **Migration History (Non-Domain)** | `flyway_schema_history` *(if Ktor-bootstrapped)*, `_sqlx_migrations` *(SQLx)* | Flyway (`backend/`; frozen read-only during cutover) and `pizzora-db::migrator` (`ensure_sqlx_baseline_1_to_3` / `MIGRATOR.run_direct`) | `verify_flyway_history`, `verify_existing_sqlx_migrations`, `--preflight-only` | Not counted in the 51 `EXPECTED_TABLES` domain inventory. Never auto-repaired on checksum/failure mismatch. |

---

## 6. Database Lineage & Owner Policy Dispositions (`UD-05`, `UD-06`)

Per the `2026-12-08` **M1-09 Owner Decision Responses** ([`docs/RUST_PORT_OWNER_DECISION_REGISTER.md`](RUST_PORT_OWNER_DECISION_REGISTER.md)), the **policy requirement for `M1-07` is closed (`APPROVED`)** cleanly for disposable `M2` testing, while external DBA evidence and implementation/runtime verification remain explicitly gated below:

| ID | Policy Status (`2026-12-08`) | Owner Selection & Binding Conditions | Remaining Evidence / Implementation Gate |
|---|---|---|---|
| **`UD-05`** | **`APPROVED`** *(Option A)* | Ratify SQLx `0001`–`0011` (`51` tables, `25` indexes) permanently; preserve `V1`–`V3`/`0001`–`0003` immutability; reject `0020`–`0027`/`V12`–`V19`/nightly builder; future changes strictly `0012+`; preserve Ktor rollback compatibility. | Update `migrator.rs` (`BL-03`) & `infra/RUNBOOK.md` (`BL-12`) in `M2`/`M10` (`NOT_IMPLEMENTED`). |
| **`UD-06` (`B-04`)** | **`APPROVED`** *(Option B — Disposable M2 Only)* | Restrict `M2` strictly to disposable empty PostgreSQL 18.6 local/CI containers; zero shared staging or production DB access/mutations during `M2`. Closes `M1-07` policy gate cleanly. | Actual read-only DBA history (`flyway_schema_history`, `_sqlx_migrations`, active sessions) remains **`OWNER_EVIDENCE_REQUIRED`** prior to `M11`/`M12` shared/prod work. |
| **`OD-ARCH-01`** | **`APPROVED`** *(Option A)* | Retain two separate services (`pizzora-api` `:8080` + `pizzora-workers` `:8081`); preserve Railway/Compose/Dockerfile topology; implement panic supervision & concurrency (`BL-10`), `/metrics` protection (`BL-11`), and reconcile `D9-05`/`D9-07`. | Remediation in `M7`/`M10` (`NOT_IMPLEMENTED`). |
| **`OD-15` (`B-06`)** | **`APPROVED`** *(Option A + Export-and-Retain)* | Retain encrypted async outbox (`EMAIL_DELIVERY_REQUESTED`) + worker SMTP with key rotation & fail-fast SMTP config; prevent Ktor/Rust worker coexistence (`BL-09`); **never auto-purge `DEAD_LETTER` without checksum-verified export** (`fix expiry_sweep.rs`). | `BL-09` quarantine & `expiry_sweep.rs` fix in `M4`/`M7`/`M10` (`NOT_IMPLEMENTED`). |
| **`UD-01`..`UD-04`** | **`APPROVED`** *(Option A across all 4)* | Permanently freeze `ui-ux-changes` Phase 8 builder/modifier schema (`0004`–`0011`), remove Rust-only `ensure_half_and_half_config_matches` (`BL-08`), keep cutover parity only (`51` tables, `ERR-07` Ktor `400 DUPLICATE_RECIPE_INGREDIENT`), and preserve zero-credit removal (`U8-01`..`U8-06`). | `M3` golden run (`NOT_EXECUTED`), `BL-08` & `ERR-07` fixes (`NOT_IMPLEMENTED`). |
| **`B-17` / `UD-13`** | **`APPROVED`** / **`CONDITIONALLY_APPROVED`** | Enforce all `G-01`..`G-12` gates (`B-17` `APPROVED`); empty isolated staging (`APPROVED`); production continuity `C-1` `AdoptExistingFlyway` + additive expand-and-contract (`CONDITIONALLY_APPROVED` on `UD-06` & `BL-09`); off-host checksum export before purge/scrub (`APPROVED`); `14-day` soak (`CONDITIONALLY_APPROVED` — numerical 5xx threshold **`OWNER_EVIDENCE_REQUIRED`**). | `M12-01` production cutover & `M12-11` Ktor retirement remain **NOT AUTHORIZED**. |

**Open Database Blockers Queued for `M2` / `M10`:**
- `BL-02`: Prior `RUST_PORT_M1_REPORT.md` / `RUST_PORT_M2_REPORT.md` missing from repository.
- `BL-03`: Reconcile explicit constraint inventory in `migrator.rs` (Phase 8 `EXPECTED_PHASE8_CONSTRAINTS` / base constraint completeness).
- `BL-04`: Shared environment `UD-06` DB history uncollected.
- `BL-09`: Never co-run Ktor `WorkerMain` and Rust `pizzora-workers` against the same `outbox_events` table.
- `BL-12`: Update `infra/RUNBOOK.md` §12.2 (`[1..=11]` / `AdoptedExistingFlyway`), `.railway/railway.ktor-rollback.ts` (add Ktor worker), and `infra/scripts/verify-production-cutover.sh`.

---

## 7. Disposable Staging DB Specification

An isolated disposable PostgreSQL 18.6 database **must** be used for all M2 live migration tests and M11 staging runs. Production databases, secrets, or user PII must **never** be attached or copied without explicit `UD-13` authorization.

1. **PostgreSQL Engine & Settings (`infra/docker-compose.rust-staging.yml:9-30`):**
   - **Image:** `postgres:18-alpine` (matching production PostgreSQL `18.6`).
   - **Parameters:** `max_connections=100`, `log_min_duration_statement=500`.
   - **Port / Binding (Local Staging Compose):** `127.0.0.1:${STAGING_POSTGRES_PORT:-5433}:5432` (disjoint from local dev port `5432`).
   - **Database / Credentials:** Isolated `STAGING_POSTGRES_DB=pizzora_staging`, `STAGING_DATABASE_USER=pizzora_staging`, strong non-default `STAGING_DATABASE_PASSWORD`.
2. **Service Isolation & Startup Sequence (`infra/docker-compose.rust-staging.yml:53-177`):**
   - **`rust-migrate` (`DATABASE_MAX_POOL_SIZE=4`, `restart: "no"`):** Executes `/usr/local/bin/pizzora-api --migrate-only` holding `pg_advisory_lock(884210001)` after `postgres` passes `pg_isready`.
   - **`rust-api` (`DATABASE_MAX_POOL_SIZE=15`, `RUN_MIGRATIONS_ON_STARTUP=false`):** Starts only after `rust-migrate` (`service_completed_successfully`), `postgres`, and `redis` (`redis:7-alpine`, port `6380`).
   - **`rust-worker` (`DATABASE_MAX_POOL_SIZE=5`, `RUN_MIGRATIONS_ON_STARTUP=false`):** Starts only after `rust-migrate`, `postgres`, and `redis`.
   - **Companion Sandboxes:** `axllent/mailpit:v1.22` (`SMTP_PORT=1026`, `MAILPIT_UI_PORT=8026`) and Razorpay sandbox credentials (`rzp_test_*`).
   - **Outbox & Auth Isolation:** Fresh staging `JWT_SECRET` (>= 32 random chars), fresh staging `OUTBOX_EMAIL_KEY_CURRENT_ID` + `OUTBOX_EMAIL_KEYS`, and `S3_ENABLED=false` (or dedicated staging bucket).
3. **Railway Isolated Staging Template Guardrail (`.railway/railway.template.ts`):**
   - `.railway/railway.template.ts` defines a full isolated `pizzora-stack` (`postgres`, `redis`, `mailpit`, `pizzabi-api` with `preDeploy: ["--migrate-only"]`, `pizzabi-worker` without `preDeploy`).
   - **Guardrail 1:** Never run `railway config apply` with `.railway/railway.template.ts` against production project `bubbly-peace`.
   - **Guardrail 2 (Tracked for `M10`):** `.railway/railway.template.ts:86, 107` currently references `github("imanpr33trai/pizzabi", { branch: "main" })` (mutable branch) rather than a pinned SHA/image digest; M10 must pin candidate commits/digests before staging deploy.

---

## 8. Migration Verification Plan

> **Current Execution Status:** Static file/hash/code and Flyway `11.3.4` CRC32 oracle verification completed (`PASS` for `M2-01`). **All live PostgreSQL 18.6, Cargo (`cargo test -p pizzora-db --locked`), Gradle/EmbeddedPostgres, Docker, and backup/restore tests are `NOT_EXECUTED` (`BL-01` — `cargo`/`rustc` absent in container; no live PostgreSQL 18.6 instance provisioned here).**

### 8.1 Static & Oracle Checksum Verification (Completed in `M0`, `M1-07`, and `M2-01`)

| Check | Result | Verified Evidence |
|---|---|---|
| Byte-for-byte & SHA-256 identity of Flyway `V1`–`V3` vs SQLx `0001`–`0003` (`M2-01`) | `PASS` | `cmp -s` + `sha256sum` exact match (`2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9`, `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c`, `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a`); exact byte lengths `23204`, `3203`, `1655`; LF-only valid UTF-8 with zero BOM; strictly `3` files in `backend/src/main/resources/db/migration/`. |
| Flyway `11.3.4` IEEE CRC32 checksum oracle verification (`tools/golden-vectors/flyway_11_3_4_checksums.json`, `M2-01`) | `PASS` *(independent Python oracle check; `cargo test` & Gradle `NOT_EXECUTED`)* | Computed Flyway `11.3.4` line-by-line CRC32 matches all `3` canonical migrations (`-1549990012`, `-1701246598`, `-1177665950`), all `5` synthetic fixtures (`lf_only` `2027193767`, `crlf_line_endings` `166026996`, `utf8_multibyte` `-683103230`, `utf8_leading_bom` `1730716617`, `no_trailing_newline` `-1061589932`), and `migrator.rs` literals (`lines 895–897`, `937–943`). |
| V1–V3 schema baseline parity vs `migrator.rs` (`M2-01`) | `PASS` *(static SQL/code check)* | `V1` defines the exact `46` `EXPECTED_BASELINE_TABLES`, `V2` seeds `3` roles + `22` permissions + `restaurant_settings (id=1)` + `event_stream_cursor (id=1)`, and `V3` defines the exact `13` `EXPECTED_V3_INDEXES`. |
| Presence of `0004`–`0011` and absence of `0020`–`0027` / `V12`–`V19` | `PASS` | `11` SQL files in `rust/crates/pizzora-db/migrations/`, `3` in `backend/.../db/migration/`, `0` conflicting `0020+`/`V12+` files. |

### 8.2 Live PostgreSQL 18.6 & CLI Execution Plan (Target: `M2` & `M11` — `NOT_EXECUTED`)

Once **`UD-05`/`UD-06`** decisions are resolved and a Rust `1.88.0` + isolated PostgreSQL 18.6 environment is available, execute all checks below sequentially against **disposable test databases only**:

| Step | Milestone | Exact Test / Command / Procedure | Pass Criteria | Status |
|---:|---|---|---|---|
| 1 | `M2-01`..`M2-03` | `cargo test -p pizzora-db --locked` (unit tests: `flyway_crc32_matches_oracle_across_v1_to_v3_and_synthetic_vectors`, `expected_table_and_index_counts_match_canonical_schema`, `sql_migrations_0001_to_0003_are_embedded_in_migrator`, `canonical_v1_v3_specs_and_invalid_utf8_check`) | All unit tests pass; after resolving `BL-03`, named constraint test also passes. | **`NOT_EXECUTED`** (`BL-01`) |
| 2 | `M2-10`..`M2-13` | Run `#[ignore]` integration tests in `migrator.rs` & `lib.rs` against isolated PG 18.6 (`TEST_POSTGRES_URL` with `CREATEDB`): `pg18_fresh_and_concurrent_handoff_under_advisory_lock` and `pg18_locked_handoff_fresh_adopt_tamper_and_concurrency` (covers `FreshBootstrap` -> `ResumedSqlx`, `AdoptedExistingFlyway` from `V1`–`V3`, tamper CRC32/SHA-384 negative rejection, unmanaged non-empty schema rejection, advisory lock serialization, `0` leaked locks in `pg_locks`). | Exit `0`; all 3 `HandoffMode` paths verified; `count_active_migration_advisory_locks == 0`; tampered history fails closed without auto-repair. | **`NOT_EXECUTED`** (`BL-01`) |
| 3 | `M2-13` | Execute V4+ (`0004`–`0011`) rollback/drop & idempotent re-application test (`migrator.rs:1250-1319`) on isolated PG 18.6. | `0004`–`0011` cleanly drop/reapply under `884_210_001` leaving `verify_catalog_invariants` passing (`51` tables, `25` indexes, `23` constraint checks). | **`NOT_EXECUTED`** (`BL-01`) |
| 4 | `M2-11`, `M11-02` | Test CLI flags on isolated staging DB: (a) `--preflight-only` on uninitialized DB (expect failure `UnsafeDatabaseState`), (b) `--migrate-only` once, (c) post-migrate `--preflight-only --require-zero-workers --require-zero-dead-letters` (expect `applied_or_verified_versions: [1..=11]`, `catalog_invariants_ok: true`), (d) steady-state `pizzora-api` + `pizzora-workers` boot with `RUN_MIGRATIONS_ON_STARTUP=false`. | Exact failure on raw DB, exact `[1..=11]` JSON report after `--migrate-only`, and clean read-only invariant startup for both runtimes. | **`NOT_EXECUTED`** (`BL-01`) |
| 5 | `M11-02`, `M12-02` | Execute backup & isolated restore drill using `infra/scripts/backup-postgres.sh`, `infra/scripts/restore-postgres.sh`, and `infra/scripts/verify-backup-restore.sh` against V1–V11 staging DB (updating verification scripts if needed so V4+ modifier tables/rows are included). | Restored DB passes `pizzora-api --preflight-only`, checksums match, and all 51 tables + seeded rows validate cleanly. | **`NOT_EXECUTED`** |
