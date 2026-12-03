# PIZZORA — M4 Target Authentication Schema & Migration Design (Better Auth RS + SeaORM-only)

| Field | Value |
|---|---|
| Document type | **Authoritative target database schema and migration design** — planning only; no executable migrations, no database operations |
| Date | 2026-12-03 (revision 2 — supersedes revision 1) |
| Branch | `rust-m4-auth` |
| Authentication framework | **`better-auth-rs`** — pinned release `v1.0.0-alpha.5` @ commit `23c89f4e51999fe5767804879c82c60249cf9f84` (compatibility target `better-auth@1.7.6`; edition 2024) |
| ORM | **SeaORM exclusively** — authentication **and** application/business persistence (target architecture; SQLx is removed from the target) |
| Database | Existing PostgreSQL instance; **existing database and all business data preserved** (migration recreation ≠ database reset) |
| Canonical identity | **Better Auth `user` table — the single user identity table.** No `users` table, no `user_identity_links`, no duplicate identities, no identity synchronization |
| Supersedes | Revision 1 of this document (user-identity-links / shared-UUID-with-`users` design — **superseded**); `docs/RUST_PORT_M4_AUTH_PLAN.md` revision-1 Path A/B/C framing |
| Status | **PLANNING ONLY — owner review required before implementation; no database operations authorized** |

> **Framework identity note:** `better-auth-rs` is an independent Rust implementation targeting behavioral compatibility with TypeScript `better-auth@1.7.6` (routes, payloads, cookies, errors). It is an **alpha** release — "public Rust APIs and database schemas can change between alpha releases" (upstream README). Everything below is **VERIFIED** from the pinned source (`23c89f4e…`) or marked **UNVERIFIED**.

---

## 1. Purpose and scope

Define the **target** PostgreSQL schema and the **new SeaORM migration history** for the Better Auth RS adoption:

1. Better Auth RS core tables (`user`, `session`, `account`, `verification`) with exact verified fields.
2. The plugin tables — explicitly classified; **none beyond the core are in initial M4 scope**.
3. The conversion of every existing Pizzora table that references `users` to the canonical `user` identity — with **all business data preserved**.
4. The retirement path of the legacy authentication tables (`user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`) and of the legacy SQLx migration history.
5. Integrity verification, backup/recovery and rollback design.

Out of scope: implementation, dependencies, executable migrations, database operations, Android/Ktor/source changes.

## 2. Schema ownership principles (target architecture)

| Owner | Owns | Notes |
|---|---|---|
| **Better Auth RS (SeaORM)** | `user`, `session`, `account`, `verification`; any enabled plugin tables; all authentication/session/verification lifecycle writes | The single authentication and identity authority (owner decision §1.1 of the plan) |
| **Pizzora (SeaORM)** | All application-domain tables: `orders*`, `carts*`, catalog/products/categories, `inventory*`, `payments*`/`refunds`, `coupons*`, delivery zones/slots, `restaurant_settings`, `audit_logs`, `outbox_events`, `notification*`, `ws_tickets`, `staff`, `roles`/`permissions`/`role_permissions` | Business authorization (roles/permissions/staff) stays Pizzora-owned and integrates with the Better Auth identity |
| **Retired (no owner in target)** | `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, and the legacy `users` table after conversion | Data preserved/migrated first; retirement only after §10 conditions |

**Rules:**
- One ORM (SeaORM), one database, one migration history (SeaORM migrations), one identity table (`user`).
- Every application user reference resolves to **`user(id)`**.
- SQLx does not exist in the target architecture; during the phased transition the legacy SQLx code is frozen (no new SQLx features) and removed domain-by-domain (plan §G, Phase D).

## 3. Better Auth RS reference (pinned; verified from source)

| Item | Value |
|---|---|
| Pinned commit / release | `23c89f4e51999fe5767804879c82c60249cf9f84` = `v1.0.0-alpha.5` (2026-10-21) — VERIFIED |
| Compatibility target | `better-auth@1.7.6` (routes, payloads, cookies, errors) — VERIFIED |
| Crates | `better-auth` (facade), `-core`, `-api`, `-macros` (`AuthEntity`, `PluginConfig`, `database_hooks`), `-seaorm` + `-seaorm-macros`, `-schema-registry`, `-cli` — VERIFIED |
| Edition / MSRV | edition 2024 (⇒ Rust ≥ 1.85); exact MSRV UNVERIFIED |
| Cargo features | `native-tls` (default), `rustls`, `axum`, `seaorm2` (SQLite/PostgreSQL/MySQL), `redis-cache` — VERIFIED |
| Entity model | Core entities are **application-owned** (implement `SeaOrmUserModel/SessionModel/AccountModel/VerificationModel` + `AuthEntity` derive); bundled defaults exist for plugin and organization entities — VERIFIED |
| ID generation | Application-controlled per model via `AdvancedConfig.generate_id` / `AdvancedDatabaseConfig.generate_id`; CLI `--generate-id uuid --database postgres` emits native PostgreSQL UUIDs — VERIFIED |
| Sessions | Signed cookies by default (cookie `better-auth.session_token`, HttpOnly, SameSite=Lax, Secure by scheme, 400-day cap, chunking); **`SessionConfig.bearer = Some(BearerConfig { require_signature })`** enables Authorization-header sessions; expiry default **7 days** (`expires_in`), refresh `update_age` default 1 day; row-presence `active` column; optional cookie cache (Compact/Jwt/Jwe); `store_session_in_database` / `preserve_session_in_database` — VERIFIED (config.rs + tests) |
| Passwords | Default hasher **scrypt** (upstream format: NFKC-normalized, params N=2¹⁴/r=16/p=1, 16-byte hex salt, stored as `hex(salt):hex(key)`); `Argon2PasswordHasher` (Argon2id, `Argon2::default()` PHC) ships for older better-auth-rs hashes; **pluggable `PasswordHasher` trait** (hash/verify/verify_native) overrides per plugin config; `PasswordConfig` defaults: min_length **8**, max_length **128** (UTF-16 units), complexity flags **false**, `argon2_config { memory_cost: 4096, time_cost: 3, parallelism: 1 }`; `revoke_sessions_on_password_reset` + `on_password_reset` callback — VERIFIED (utils/password.rs, config.rs) |
| JWT plugin | `JwtConfig` default expires_in 1 day, algorithm "HS256", issuer/audience optional; 5 upstream algorithms, RSA key sizes, payload/subject callbacks, JWK table (`jwks`), server-only verification; **remote JWKS verification is application-implemented** — VERIFIED (config.rs, plugins.rs, ROADMAP) |
| Verification | `verification` table shared by email verification / password reset / OTP / one-time-token flows; `VerificationConfig.store_in_database`, identifier hashing config — VERIFIED |
| Rate limiting | Middleware with memory / database (`rate_limit` table) / secondary (Redis) / custom storage — VERIFIED |
| Email | `EmailProvider` trait is **application-implemented** (`ConsoleEmailProvider` for dev); verification-email and password-reset delivery callbacks — VERIFIED |
| Plugins | Full list in `src/plugins.rs` — VERIFIED (Admin, Organization, ApiKey, TwoFactor, Passkey, DeviceAuthorization, JWT, OAuth, Anonymous, PhoneNumber, MagicLink, EmailOTP, MultiSession, OneTimeToken, Username, SIWE, Captcha, HaveIBeenPwned, OpenApi, …) |
| Known limitations | Remote JWT verification app-implemented; email delivery app-implemented; alignment backlog (`docs/upstream-alignment-backlog.md` — to review); alpha schema/API churn — VERIFIED |
| SeaORM version | **UNVERIFIED** — `seaorm2` feature implies the SeaORM 2.x line; read the pinned `Cargo.lock` during implementation |

## 4. Canonical identity — the `user` table

**The Better Auth `user` table is the single user identity table.** The legacy `users` table is converted into it and retired. Explicitly prohibited in the target architecture:

- A separate `users` identity table (or any identity table under another name).
- `user_identity_links` or any link/synchronization table.
- Duplicate user records or identity synchronization mechanisms.

**Canonical user identifier:** `user.id` — a **UUID that preserves the existing `users.id` values** (converted data keeps the same UUIDs, so all historical business references remain value-compatible; only constraint definitions are re-pointed, §9). The framework's `advanced.generate_id` hook (VERIFIED) supplies the UUID during user creation.

### 4.1 Target `user` table (fields VERIFIED from `AuthUser` trait + canonical example + config defaults)

| Column | Type (PostgreSQL) | Constraints | Source/notes |
|---|---|---|---|
| `id` | `UUID` | PRIMARY KEY, non-auto-increment | Preserved from `users.id` (conversion §9) |
| `name` | `TEXT` NOT NULL | — | Converted from `users.full_name` (upstream `name` semantic) |
| `email` | `TEXT` NOT NULL | **UNIQUE** (CLI-generated fresh schema emits a native UNIQUE constraint — VERIFIED direction; exact DDL UNVERIFIED) | Converted from `users.email` |
| `email_verified` | `BOOLEAN` NOT NULL, default `false` | — | Converted: `users.email_verified_at IS NOT NULL` |
| `image` | `TEXT NULL` | — | Referenced by `UserView`/`MemberUserView` projections; no Pizzora source (NULL) |
| `created_at` | `TIMESTAMPTZ` NOT NULL | — | Preserved from `users.created_at` |
| `updated_at` | `TIMESTAMPTZ` NOT NULL | — | Preserved from `users.updated_at` |
| `phone` | `TEXT` NOT NULL | **application additional field** (`additionalFields` — app-owned column on the same `user` table) | Converted from `users.phone`; preserves the business phone without the PhoneNumber *plugin* |
| `is_active` | `BOOLEAN` NOT NULL DEFAULT TRUE | **application additional field** | Business deactivation flag (Pizzora semantics preserved; NOT Better Auth `banned`) |
| `email_verified_at` | `TIMESTAMPTZ NULL` | **application additional field** (audit preservation) | Original verification timestamp retained for history |

**Deferred conditional columns (NOT created in initial M4):** `role`, `banned`, `ban_reason`, `ban_expires` (Admin plugin — deferred, §6-C), `username`/`display_username` (Username plugin), `two_factor_enabled` (TwoFactor), `is_anonymous` (Anonymous), `phone_number`/`phone_number_verified` (PhoneNumber plugin — superseded by the `phone` additional field for Pizzora's needs).

**Design rule:** profile fields (`name`, `phone`, `is_active`, `email_verified_at`) live on the **same** `user` row as authentication fields — one identity record, no synchronization. Application code updates them through the framework's user-update path or via SeaORM models that implement the `AuthUser` contract with additional fields (VERIFIED capability: `apply_fields`/`user.fields_mut()`).

### 4.2 Prohibited structures

| Structure | Status |
|---|---|
| `users` table | **Prohibited in target** — converted into `user` and retired (§10) |
| `user_identity_links` | **Prohibited** (revision-1 concept, superseded) |
| Any `*_auth_id` mapping column | **Prohibited** (identity is the shared `user.id`) |
| Identity sync jobs/hooks between two identity tables | **Prohibited** (single identity record) |

## 5. Better Auth core tables (target, VERIFIED field sets)

### 5.1 `session`

| Column | Type | Constraints |
|---|---|---|
| `id` | UUID | PK, non-auto-increment |
| `token` | TEXT | NOT NULL; **UNIQUE index recommended** (session credential / lookup key — exact emitted index UNVERIFIED) |
| `user_id` | UUID | NOT NULL; references `user(id)` |
| `expires_at` | TIMESTAMPTZ | NOT NULL (default expiry 7 days; `update_age` 1 day) |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |
| `ip_address` / `user_agent` | TEXT NULL | — (`IpAddressConfig` controls extraction; IPv6 prefix 64) |
| `active` | BOOLEAN | NOT NULL — row-presence revocation flag (`--session-active-column`) |

Plugin-conditional (deferred): `impersonated_by`, `active_organization_id`, `active_team_id`.

### 5.2 `account`

| Column | Type | Constraints |
|---|---|---|
| `id` | UUID | PK |
| `account_id` | TEXT | NOT NULL (provider-side id; `= user_id` for `credential` accounts) |
| `provider_id` | TEXT | NOT NULL (`'credential'` for password accounts) |
| `user_id` | UUID | NOT NULL; references `user(id)` |
| `access_token` / `refresh_token` / `id_token` | TEXT NULL | OAuth tokens (NULL for credential) |
| `access_token_expires_at` / `refresh_token_expires_at` | TIMESTAMPTZ NULL | — |
| `scope` | TEXT NULL | — |
| `password` | TEXT NULL | **credential hash** (converted from `users.password_hash` — verbatim, §13) |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |

### 5.3 `verification`

| Column | Type | Constraints |
|---|---|---|
| `id` | UUID | PK |
| `identifier` | TEXT | NOT NULL (target email) |
| `value` | TEXT | NOT NULL (opaque verification payload) |
| `expires_at` | TIMESTAMPTZ | NOT NULL |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |

Serves email verification, password reset, email-OTP and one-time-token flows — replacing `email_verification_tokens` and `password_reset_tokens`.

## 6. Plugin tables — classification

| Table | Plugin | Classification | Rationale |
|---|---|---|---|
| `two_factor` (`id, secret, backup_codes, user_id, verified, failed_verification_count, locked_until?, created_at, updated_at`) | TwoFactor | **Explicitly deferred** | No verified Pizzora requirement in initial M4; enable later if 2FA is approved |
| `jwks` (`id, public_key, private_key, created_at, expires_at?, alg?, crv?`) | JWT (asymmetric signing) | **Explicitly deferred** | Session tokens are signed cookies/bearer via the configured secret; JWKS only if asymmetric token verification is later ratified |
| `apikey` (fresh CLI; bundled legacy `api_keys`) | ApiKey | **Explicitly deferred** | No machine-auth requirement recorded |
| `passkeys` (11 standard columns) | Passkey | **Explicitly deferred** | WebAuthn not in Pizzora scope |
| `device_code` | DeviceAuthorization (RFC 8628) | **Explicitly deferred** | No device-flow requirement |
| `wallet_address` | SIWE | **Not applicable** | Crypto wallet sign-in is out of Pizzora scope |
| `rate_limit` (`id, key UNIQUE, count, last_request`) | Rate-limit database storage | **Optional** — decide at implementation (memory storage is the default; database storage survives restarts) | Open question §19-Q7 |
| `organization`, `member`, `invitation`, `team`, `team_member`, `organization_role` | Organization (+ teams, dynamic roles) | **Explicitly deferred** | Pizzora is single-tenant; its own relational RBAC covers staff authorization |
| Admin plugin | Admin | **Explicitly deferred** (requires user columns `role/banned/ban_reason/ban_expires` + admin routes) | Pizzora OWNER role + relational RBAC cover administration |

**Initial M4 requires only the four core tables.** No plugin table is required by Better Auth RS core.

## 7. Pizzora application tables (target references)

Verified from `0001_core_schema.sql` (+ additive `0004`–`0011`, which contain **no user references**). Every table with a user reference is listed; all data is preserved and only the **constraint definitions** change (§9), because the converted `user.id` values equal the old `users.id` values.

| Table | Purpose | Current PK | Current user reference | Target reference | Required change | Data preservation |
|---|---|---|---|---|---|---|
| `staff` | Staff profile + employment | `user_id` (PK, FK→users) | `user_id` (+ `created_by`) | `user_id` FK→`user(id)` (+ `created_by` FK→`user(id)`) | Re-point 2 FK constraints | All rows preserved |
| `user_sessions` | Legacy custom sessions | `id` | `user_id` FK→users | — (legacy; §10) | Freeze writes at cutover; drop after retirement proof | Rows retained until retirement |
| `email_verification_tokens` | Legacy verification tokens | `id` | `user_id` FK→users | — (legacy; superseded by `verification`) | Freeze; migrate unexpired semantics if owner directs (§10) | Rows retained until retirement |
| `password_reset_tokens` | Legacy reset tokens | `id` | `user_id` FK→users | — (legacy; superseded by `verification`) | Freeze | Rows retained until retirement |
| `ws_tickets` | One-time WS tickets | `id` | `user_id` FK→users | `user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `addresses` | Customer addresses | `id` | `user_id` FK→users | `user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `product_images` | Product image audit | composite | `uploaded_by` FK→users | `uploaded_by` FK→`user(id)` | Re-point FK | Rows preserved |
| `carts` | Customer carts | `id` | `user_id` UNIQUE FK→users | `user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `orders` (+ `order_items` etc.) | Orders | `id` | `customer_id` FK→users | `customer_id` FK→`user(id)` | Re-point FK | All order data preserved |
| `order_status_history` | Status audit | composite | `changed_by` FK→users | `changed_by` FK→`user(id)` | Re-point FK | Rows preserved |
| `inventory_ledger` | Inventory movements | composite | `actor_user_id` FK→users | `actor_user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `coupon_reservations` / `coupon_redemptions` | Coupon usage | composite | `user_id` FK→users | `user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `payment_attempts` | Payment attempts | `id` | `collected_by_user_id` FK→users | `collected_by_user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `refunds` | Refunds | `id` | `initiated_by` FK→users | `initiated_by` FK→`user(id)` | Re-point FK | Rows preserved |
| `notification_inbox` / `notification_preferences` | Notifications | `id` / `user_id` PK | `user_id` FK→users | `user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `audit_logs` | Audit trail | `id` | `actor_user_id` FK→users | `actor_user_id` FK→`user(id)` | Re-point FK | Rows preserved |
| `roles` / `permissions` / `role_permissions` | Relational RBAC | `id` | none (role-based) | unchanged | **None** — preserved as-is (staff links roles) | Seed data (3 roles/22 permissions) preserved |
| `restaurant_settings` | Owner/restaurant config | `id` | none | unchanged | None | Preserved |
| Phase 8 tables (`product_toppings`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`, modifier columns, `modifier_indexes`) | Extended commerce | various | none (product-scoped) | unchanged | None | Preserved |

Total: **19 user FKs across 16 tables** re-pointed (verified by scan of `0001`; no user FKs in `0002`–`0011`). The `users` table itself is converted to `user` (§4) and retired (§10).

## 8. Existing-to-target migration flow (Mermaid)

```mermaid
flowchart TD
    A["Existing populated PostgreSQL<br/>(SQLx 0001-0011 applied, 51 tables)"] --> B["0. Backup + schema inventory<br/>(pg_dump + verification snapshot)"]
    B --> C["1. Introduce sea-orm-migration runner<br/>(new seaql_migrations history; baseline = existing schema)"]
    C --> D["2. M1: create Better Auth core tables<br/>user / session / account / verification"]
    D --> E["3. M2: convert users -> user<br/>(same UUIDs, email, name, email_verified, phone, is_active)"]
    E --> F["4. M3: create credential accounts<br/>(account.password = users.password_hash, verbatim)"]
    F --> G["5. M4: re-point 19 user FKs (16 tables)<br/>from users(id) to user(id)"]
    G --> H["6. M5: application code cut over<br/>(Better Auth RS auth + SeaORM repositories)"]
    H --> I["7. Compatibility window<br/>(legacy sessions/verifications expire; Android re-login)"]
    I --> J["8. M6: retire legacy auth tables<br/>(user_sessions, refresh_tokens,<br/>email_verification_tokens, password_reset_tokens, users)"]
    J --> K["Target schema:<br/>Better Auth RS core tables + Pizzora business tables,<br/>SeaORM only, one user identity"]
```

## 9. Foreign-key and relationship design

**Conversion principle:** the canonical `user.id` **preserves the legacy `users.id` UUID values** during conversion (step M2). Therefore every business FK conversion is a **constraint re-definition only** — no data values change:

```sql
-- Design illustration (not executed): per-table constraint re-point
ALTER TABLE staff DROP CONSTRAINT staff_user_id_fkey;
ALTER TABLE staff ADD CONSTRAINT staff_user_id_fkey
    FOREIGN KEY (user_id) REFERENCES "user"(id) ON DELETE CASCADE;
-- (identical pattern for all 19 references; ON DELETE behavior preserved per table)
```

| Existing relationship | Target relationship | Notes |
|---|---|---|
| `staff.user_id` → `users.id` (PK/FK, CASCADE) | `staff.user_id` → `user(id)` (PK/FK, CASCADE) | staff row keeps its UUID; role via `role_id` unchanged |
| `staff.created_by` → `users.id` (NULL) | → `user(id)` | preserved |
| `user_sessions.user_id` / `refresh_tokens.user_id` / `email_verification_tokens.user_id` / `password_reset_tokens.user_id` / `ws_tickets.user_id` | `ws_tickets.user_id` → `user(id)`; the other four are legacy tables (§10) | — |
| `addresses.user_id`, `carts.user_id`, `orders.customer_id`, `coupon_reservations.user_id`, `coupon_redemptions.user_id`, `notification_inbox.user_id`, `notification_preferences.user_id` | → `user(id)` | customer relationships preserved |
| `product_images.uploaded_by`, `order_status_history.changed_by`, `inventory_ledger.actor_user_id`, `payment_attempts.collected_by_user_id`, `refunds.initiated_by`, `audit_logs.actor_user_id` | → `user(id)` | actor references preserved |
| `staff.role_id` → `roles.id`; `role_permissions` joins | unchanged | RBAC preserved as application authorization |

Preserved business concepts: CUSTOMER / KITCHEN_STAFF / OWNER roles (seeded), permission checks, staff access control, WebSocket ticket authorization, audit trail. Better Auth RS identity **never auto-grants** business permissions; role resolution runs server-side from `staff`/`roles`/`role_permissions` per request.

## 10. Legacy authentication tables — inventory and retirement

All four verified to exist in `0001_core_schema.sql`:

| Table | Current purpose | Data migration needed? | Active-record compatibility | Retirement condition | Deletion safe when |
|---|---|---|---|---|---|
| `user_sessions` | Custom session rows | **No** (sessions are not migrated; users re-login) | Valid legacy sessions honored only during the compatibility window by the legacy verifier; Better Auth RS never reads them | All legacy sessions expired (bounded by legacy access-token TTL) AND no code path reads the table AND compatibility window closed | Owner-approved retirement migration, after §10 proofs |
| `refresh_tokens` | Refresh-token rotation/family | **No** | Same window semantics | Same | Same |
| `email_verification_tokens` | Verification single-use tokens | Optional: unexpired tokens can be honored by legacy verification during the window, or invalidated by owner policy (users re-request) | Same | Zero unexpired rows AND cutover complete | Same |
| `password_reset_tokens` | Reset single-use tokens | Optional (same policy) | Same | Zero unexpired rows AND cutover complete | Same |
| `users` (after conversion) | Was: identity + credential | **Yes — converted into `user` + `account`** (same UUIDs, verbatim hashes) | Legacy JWT verifier may need it during the window (read-only) | Conversion verified (§11 invariants) AND compatibility window closed AND no code reads `users` | Owner-approved retirement migration |

**No table is marked safe to delete without:** (1) a pre/post data-count and integrity proof, (2) a code-search proof that no active code path references it, (3) expiry of the compatibility window, (4) explicit owner approval. Deletion of *data* remains subject to UD-13 protected-data rules.

## 11. Data integrity and verification (expected invariants — none fabricated)

Verification queries/tests to be executed during implementation (design statements, not results):

| # | Invariant | Verification (sketch) |
|---|---|---|
| V1 | User count preserved | `SELECT count(*) FROM users` (pre) == `SELECT count(*) FROM "user"` (post); zero rows lost |
| V2 | User ID preservation | `SELECT count(*) FROM users u JOIN "user" a ON a.id = u.id` == user count (every legacy id present) |
| V3 | No duplicate identities | `SELECT email, count(*) FROM "user" GROUP BY email HAVING count(*) > 1` → zero rows |
| V4 | No orphaned user FKs | For each of the 16 tables: left-anti-join against `"user"` → zero rows |
| V5 | Staff-to-user integrity | Every `staff.user_id` exists in `"user"`; staff count unchanged; `role_id` joins resolve |
| V6 | Roles/permissions unchanged | `roles`/`permissions`/`role_permissions` row counts and contents identical pre/post |
| V7 | Orders/customer integrity | Every `orders.customer_id` resolves to `"user"`; order count unchanged |
| V8 | Credential accounts | Exactly one `account` row per user with `provider_id='credential'` and non-null `password`; count == user count |
| V9 | Password verification | Sampled (and full, for small counts) verification of converted hashes through the configured hasher — zero false negatives |
| V10 | Session validity/revocation | New sessions create/refresh/revoke correctly; legacy sessions behave per the compatibility policy |
| V11 | Rollback/recovery | Restore drill from backup into a scratch instance passes the same invariants |
| V12 | Notification/notification-preference/coupon/order FK sweeps | Left-anti-join zero rows for every re-pointed FK |

## 12. SeaORM migration design (new history; **no files created here**)

**Runner:** `sea-orm-migration` (the SeaORM ecosystem standard) becomes the single migration runner for the target architecture. The legacy SQLx migrator (`pizzora-db/src/migrator.rs`, advisory lock `884210001`, `_sqlx_migrations`, Flyway adoption) becomes **legacy infrastructure**: it is not extended, and it is removed only when no code path uses SQLx (plan Phase D).

**Baseline reconciliation against the populated database (no reset):**

1. **Inventory + backup first:** `pg_dump` (custom format) + a schema/data snapshot (table counts, FK listing, user counts); restore drill into a scratch instance before any migration runs.
2. **Introduce the runner:** add the `sea-orm-migration` binary/module; the runner's history table (`seaql_migrations`) starts **empty** against the existing database.
3. **Baseline migration (`m20261204_000001_baseline_existing_schema`):** a no-op *by design* that records "the existing schema (SQLx `0001`–`0011` state) is present" — **it does not create or alter anything**. This is the reconciliation point between the new history and reality. It must include a guard: verify expected tables/columns exist (fail closed if the database does not match the expected baseline) — protecting against running against the wrong database.
4. **Schema-shaping migrations (`m…_000002` onward):** the §5/§7/§9 conversions (auth tables, user conversion, FK re-pointing) — each written against the *actual* inventoried schema, transactional where supported, with the §11 verifications embedded or scripted.
5. **Idempotency:** guard DDL with `IF [NOT] EXISTS` semantics where PostgreSQL supports them and design each step to be safely re-runnable after a failed attempt (documented per-step rollback statements); use advisory locking in the runner to prevent concurrent migrations (replacing the legacy lock's guarantee).
6. **Failure recovery:** every migration documents its inverse; failures stop the runner; recovery = restore from the pre-migration backup (scratch-tested) or apply the documented inverse; no partial-schema commits (single-transaction per migration where DDL permits).
7. **Legacy history:** `_sqlx_migrations` rows are never deleted by the new runner; the legacy table set is retired per §10.

**Proposed filenames (proposals only — no files created):** `m20261204_000001_baseline_existing_schema.rs`, `m20261204_000002_create_better_auth_core_tables.rs`, `m20261204_000003_convert_users_to_canonical_user.rs`, `m20261204_000004_create_credential_accounts.rs`, `m20261204_000005_repoint_user_foreign_keys.rs`, `m20261204_000006_retire_legacy_auth_tables.rs` (final, gated).

## 13. Password compatibility (existing hashes → Better Auth RS)

**Existing format (VERIFIED, `pizzora-auth/src/password.rs`):** Argon2id, version 0x13, **m = 65,536 KiB (64 MiB), t = 3, p = 1, hash length 32 bytes**, random 16-byte salt, stored as a PHC string (`$argon2id$v=19$m=65536,t=3,p=1$…`). The Kotlin side hashes with the same Argon2id family (params to be confirmed during implementation if Kotlin-created hashes exist in shared databases).

**Better Auth RS configured hashing (VERIFIED, pinned source):** default hasher **scrypt** (upstream format: NFKC-normalized password, scrypt N=2¹⁴, r=16, p=1, 16-byte hex salt, stored `hex(salt):hex(key)`); `Argon2PasswordHasher` uses `Argon2::default()` (Argon2id, PHC) and "does not accept scrypt hashes or migrate records"; a **custom `PasswordHasher`** (`hash`/`verify`/`verify_native`) can be supplied in plugin configuration; `PasswordConfig` = min 8 / max 128 / complexity flags off / `Argon2Config { 4096, 3, 1 }`; `revoke_sessions_on_password_reset` + `on_password_reset` callback available.

**Key incompatibility:** the default scrypt verifier cannot verify Argon2id PHC strings, and the built-in `Argon2PasswordHasher` targets Argon2 default params — it must be confirmed whether it verifies Pizzora's m=65536/t=3/p=1 hashes (PHC strings are self-describing, so `Argon2::default().verify_password` on a PHC string *may* honor embedded params — **UNVERIFIED; proof required**). Pizzora also does **not** NFKC-normalize passwords while Better Auth RS does (divergence only for non-ASCII passwords).

**Safe transition strategy (documented; not implemented):**

1. **Temporary compatibility adapter (owner-sanctioned, retirement condition defined):** a custom `PasswordHasher` that dispatches on the hash prefix — `$argon2id$` → verify with a hasher replicating **pizzora-auth's exact parameters** (m=65536, t=3, p=1, 32-byte, no NFKC) — everything else → Better Auth RS scrypt. This avoids forced resets and avoids a second *password authority*: the adapter is verification-only glue inside the single Better Auth RS configuration.
2. **Hash upgrade on successful login:** after a successful legacy verification, re-hash with the Better Auth RS configured hasher and update `account.password` (lazy migration; recommended default). Legacy-format hashes then disappear over time as users log in.
3. **Password-reset fallback:** `/request-password-reset` + `/reset-password/:token` writes a new-format hash; users with unverifiable hashes (should be none — V9) recover via reset.
4. **Account-lockout prevention:** the adapter must never hard-fail on legacy hashes — a failed parse falls back to `InvalidCredentials` (failed login), never an account lock; support retains password-reset recovery.
5. **Verification and acceptance tests:** (a) unit proof: Pizzora-generated Argon2id hash verifies through the adapter; (b) NFKC divergence case documented/tested; (c) upgrade-on-login test; (d) reset-path test; (e) zero-reset-count assertion for migrated users who know their passwords.

**Retirement condition for the adapter:** zero `$argon2id$` hashes remaining in `account.password` (verified by query after a stability window) — then the adapter is removed and Better Auth RS's configured hashing is the single password authority.

## 14. JWT and session mapping

| Existing | Better Auth RS target | Verified? |
|---|---|---|
| HS256 access token, issuer `pizzora-api`, claims sub/sid/role/jti/iat/exp, 7-day access TTL (config-dependent) | Session **signed cookie** (`better-auth.session_token`, HttpOnly, SameSite=Lax, Secure-by-scheme) or **bearer** session token via `SessionConfig.bearer`; session expiry default 7 days, refresh age 1 day | VERIFIED (config.rs + README) |
| Refresh-token rotation + family revocation | `/refresh-token` + session expiry refresh; row-presence `active` revocation; reuse-detection semantics **UNVERIFIED** (≠ custom family design) | Partially verified |
| Session rows (`user_sessions`) | `session` table (`active` flag; `preserve_session_in_database` option) | VERIFIED |
| Logout | `/sign-out` + local wipe (Android) | VERIFIED |
| Android `{access_token, refresh_token}` pair | Bearer session token + `/refresh-token`; exact response shape UNVERIFIED (pin from compat-tests) | Partially verified |
| Optional JWT issuance (role claims) | JWT plugin (HS256 default/1 day; 5 algorithms; JWK; issuer/audience optional) — **deferred** unless a verified requirement exists | VERIFIED capability; deferral decision recorded |

**Do not assume equivalence** between the custom refresh-family revocation and Better Auth RS session handling until the implementation-phase proof (§19-Q4).

## 15. RBAC and authorization integration

- Better Auth RS authenticates identity; **business authorization stays in Pizzora**: `staff` (employment), `roles`/`permissions`/`role_permissions` (relational model, seeded 3 roles/22 permissions), route-level checks (`require_permission`), WebSocket ticket authorization.
- Identity→role resolution: `session.user_id` → `user.id` (== legacy `users.id`) → `staff` → `role_id` → `role_permissions` → permission check. No Better Auth plugin replaces this; Admin/Organization plugins are deferred.
- Owner bootstrap: `--bootstrap-owner`/`BootstrapOwner` logic is re-implemented against the new identity during implementation (creates the `user` row via Better Auth RS + `staff` + OWNER role assignment).
- Privilege-escalation prevention: role/permission checks remain server-side; authentication state never carries authorization decisions; admin/impersonation plugin fields are absent (deferred).

## 16. Android integration (design; no source changes)

Keystore AES-GCM storage, single-flight refresh, `SessionTransitionCoordinator` clearing, no-logging, HTTPS-only — all preserved. Changes: endpoints (`/auth/sign-up/email`, `/auth/sign-in/email`, `/auth/get-session`, `/auth/refresh-token`, `/auth/sign-out`, `/auth/request-password-reset`, `/auth/reset-password/:token`, verification routes), bearer session token replaces the token pair, Better Auth error-body parsing (upstream `better-auth@1.7.6` format, diverging from the nested `ApiErrorEnvelope` — Android parser adapts), expiry = session `expires_at`/`active`. Exact bearer response shape UNVERIFIED (pin from `compat-tests` during implementation).

## 17. Legacy-table retirement + rollback (summary)

Full design in §10/§12; summary: additive conversions with verbatim value preservation; compatibility window bounded by legacy token TTLs; retirement gated on zero-usage code search + integrity proofs + owner approval; rollback via pre-migration backup restore (scratch-verified) plus per-migration inverse documentation; **the existing database is never dropped or reset** — recreating the migration history does not recreate the database.

## 18. Ownership diagram (Mermaid)

```mermaid
flowchart TD
    subgraph Client["Pizzora Android"]
        A[Android app<br/>Keystore storage, single-flight refresh]
    end
    subgraph API["Pizzora Axum API (one process)"]
        BA["Better Auth RS<br/>/auth/** routes, session resolution"]
        AUTHZ["Pizzora authorization<br/>roles/permissions/staff checks"]
        APP["Application services<br/>orders, carts, catalog, payments, ..."]
    end
    subgraph DB["PostgreSQL (existing database, preserved)"]
        direction TB
        subgraph AUTH["Authentication tables — Better Auth RS owned (SeaORM)"]
            U[(user)]
            S[(session)]
            AC[(account)]
            V[(verification)]
        end
        subgraph BIZ["Application tables — Pizzora owned (SeaORM)"]
            ST[(staff)]
            R[(roles / permissions / role_permissions)]
            O[(orders, carts, catalog, products,<br/>inventory, payments, coupons, ...)]
            W[(ws_tickets)]
            AUD[(audit_logs)]
        end
    end
    A -->|HTTPS bearer / cookie| BA
    BA -->|SeaORM| AUTH
    BA -->|session.user_id = user.id| AUTHZ
    AUTHZ -->|SeaORM| R
    AUTHZ -->|role resolution| ST
    APP -->|SeaORM| BIZ
    APP -->|identity read-only| U
    ST -.->|user_id| U
```

## 19. Open technical questions (genuinely unresolved; prior Q-M4 list re-evaluated)

| ID | Question | Implication | Recommended default |
|---|---|---|---|
| Q1 | SeaORM version in the pinned Better Auth RS lockfile (`seaorm2` ⇒ 2.x line) — UNVERIFIED | SeaORM 2.x may differ from the stable 1.x docs; business-repository migration design depends on it | Read the pinned `Cargo.lock` first; design business migrations against that version |
| Q2 | Email normalization rules (case folding) in Better Auth RS sign-up/sign-in | Affects the uniqueness invariant vs legacy `users.email` (Pizzora lowercases) | Prove during implementation; enforce one canonical form in the conversion migration |
| Q3 | Exact bearer-mode response shape + refresh semantics for Android | Android contract design | Pin from `compat-tests/rust-server` during implementation |
| Q4 | Session-reuse detection semantics vs the custom family-revocation design | Security posture for stolen refresh tokens | Prove; add secondary-storage/session telemetry if weaker |
| Q5 | Whether Better Auth RS's `Argon2::default()` verifies Pizzora's m=65536/t=3/p=1 PHC hashes | Determines adapter design (§13) | Implement the prefix-dispatching adapter regardless; unit-proof both cases |
| Q6 | CLI-generated PostgreSQL DDL details (UUID vs TEXT ids; emitted indexes) | Migration DDL review baseline | Generate and review during implementation; adjust the design doc |
| Q7 | Rate-limit storage (memory vs database `rate_limit` table vs Redis) for auth endpoints | Restart-safety of limits | Start with memory; enable database storage if abuse protection needs persistence |
| Q8 | ICann/ICU 78.3 + OpenSSL ≥ 3.0 in `infra/Dockerfile.rust` | Build complexity for the integration | Add build deps in the implementation task; verify image build |
| Q9 | `upstream-alignment-backlog.md` gaps affecting Pizzora flows | Unknown behavioral deltas | Review during implementation; record deltas |
| Q10 | Compatibility-window length (legacy sessions/verifications) | Rollback and UX | Default: legacy access-token TTL + in-flight verification/reset token TTLs; owner confirms |
| Q11 | SQLx→SeaORM business-repository migration ordering (orders/payments/carts/catalog/…) and the legacy SQLx migrator retirement point | Largest workstream; risk of long dual-persistence transition | Domain-by-domain behind tests; legacy migrator removed last, after zero SQLx usage |
| Q12 | Email delivery provider port (existing SMTP logic into `EmailProvider` trait) | Verification/reset delivery | Port the existing SMTP provider; keep credentials in environment config |

## 20. Acceptance criteria for the future implementation task

1. SeaORM is the only ORM in the codebase; SQLx removed (phased plan executed; zero SQLx imports/dependencies at completion).
2. Auth tables match §4–§5 exactly; created by reviewed sea-orm-migrations; legacy SQLx history retired per §12.
3. `user` is the only identity table; V1–V12 integrity verifications pass; zero duplicate/orphaned identities.
4. Better Auth RS configured hashing is the single password authority; §13 proofs pass; zero forced resets; adapter retired per §13.
5. All authentication flows (sign-up, sign-in, verification, refresh, logout, reset, WS tickets) pass integration tests on the disposable PG instance.
6. Android integration passes its tests; legacy tables retired only after §10 conditions.
7. Security review (§ of the plan) completed; no secrets committed; backup/restore drill passes.
8. Documentation updated with actual evidence; no fabricated results.

## 21. Historical note (superseded designs — retained for traceability)

Revision 1 of this document proposed a shared-UUID + `users`-retention + `user_identity_links` design with SeaORM limited to authentication and SQLx retained for business persistence. **Superseded by the owner's 2026-12-03 decisions** (Better Auth RS + SeaORM only; `user` as the single identity table; no `users`/`user_identity_links`; migration history recreated). Revision 1 also documented the framework pinning, entity field sets, plugin inventory and hashing facts — those verified findings carry forward unchanged into this revision.