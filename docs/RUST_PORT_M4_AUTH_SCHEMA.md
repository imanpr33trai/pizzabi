# PIZZORA — M4 Target Authentication Schema & Migration Design (RustAuth + SQLx-only)

| Field | Value |
|---|---|
| Document type | **Authoritative target database schema and migration design** — planning only; no executable migrations, no database operations |
| Date | 2026-12-03 (revision 3 — supersedes revisions 1 and 2) |
| Branch | `rust-m4-auth` |
| Authentication framework | **RustAuth** — https://www.rustauth.dev / source `github.com/salasebas/rustauth` (MIT) — pinned below |
| ORM / database access | **SQLx only** — authentication (via RustAuth's SQLx adapter) **and** all application/business persistence; no SeaORM, no Diesel, no second data-access layer |
| Database | Existing PostgreSQL instance; **existing database and all business data preserved** (migration-history recreation ≠ database reset) |
| Canonical identity | **RustAuth's `users` table — the single user identity table** (RustAuth's default core table name is `users`, verified — the same name as the existing Pizzora identity table, so the existing table is converted in place and **no FK re-pointing of values is required**) |
| Supersedes | Revision 2 (Better Auth RS + SeaORM — **superseded**); revision 1 (user_identity_links design — superseded) |
| Status | **PLANNING ONLY — owner review required before implementation; no database operations authorized** |

> **Framework identity note:** RustAuth is an independent project (not affiliated with Better Auth); its documentation was adapted from the Better Auth docs (MIT). All findings below are **VERIFIED** from RustAuth's official documentation (v0.3.x, docs generated from source), the pinned crates.io releases, and the `salasebas/rustauth` workspace manifests — or marked **UNVERIFIED**.

---

## 1. Purpose and scope

Define the **target** PostgreSQL schema and migration architecture for the RustAuth adoption:

1. The exact RustAuth core tables (`users`, `sessions`, `accounts`, `verifications`) with verified columns.
2. Plugin tables — classified; **none beyond the core are in initial M4 scope**.
3. The conversion of the existing Pizzora `users` table **in place** into the RustAuth identity shape (single identity, no new identity table).
4. The SQLx-only migration architecture (one runner + RustAuth's required CLI mechanism, investigated per the mandate) and the reconciliation with the existing populated database.
5. Password-hash handling (existing Argon2id hashes), integrity verification, backup/recovery and retirement conditions.

Out of scope: implementation, dependencies, executable migrations, database operations, Android/Ktor/source changes.

## 2. Schema ownership principles (target architecture)

| Owner | Owns | Notes |
|---|---|---|
| **RustAuth (SQLx adapter)** | `users`, `sessions`, `accounts`, `verifications` core tables; enabled-plugin tables; authentication/session/verification lifecycle | Single authentication authority (owner decision) |
| **Pizzora (SQLx)** | All application-domain tables: `orders*`, `carts*`, catalog/products/categories, `inventory*`, `payments*`/`refunds`, `coupons*`, delivery zones/slots, `restaurant_settings`, `audit_logs`, `outbox_events`, `notification*`, `ws_tickets`, `staff`, `roles`/`permissions`/`role_permissions`; the **profile columns on `users`** (`phone`, `is_active`, `email_verified_at` — registered as RustAuth additional fields) | Business authorization (roles/permissions/staff) stays Pizzora-owned |
| **Retired (no owner in target)** | `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`; the `users.password_hash` column (moves to `accounts.password`) | Data preserved/migrated first; retirement only after §10 conditions |

**Rules:** one ORM (SQLx), one database, one coherent SQLx migration history for Pizzora-owned DDL **plus** RustAuth's own CLI migration directory for RustAuth-managed DDL (the framework's documented mechanism — investigated carefully in §12); every application user reference resolves to **`users(id)`** (unchanged table name — no value or FK re-pointing required); one identity record per person.

## 3. RustAuth reference (pinned; verified)

| Item | Value | Evidence |
|---|---|---|
| Project | RustAuth — "server-first authentication and authorization framework for Rust"; **independent project, not affiliated with Better Auth**; docs adapted from the Better Auth docs (MIT) | rustauth.dev introduction — VERIFIED |
| Source repository | `github.com/salasebas/rustauth` (MIT; workspace `unsafe_code = "forbid"`) | crates.io + workspace Cargo.toml — VERIFIED |
| Crates (workspace, 25 members) | `rustauth` (facade), `-core`, `-sqlx`, `-axum`, `-actix-web`, `-cli`, `-tokio-postgres`, `-deadpool-postgres`, `-diesel`, `-redis`, `-fred`, `-oauth`, `-oauth-provider`, `-oidc`, `-passkey`, `-plugins`, `-redis`, `-saml`, `-scim`, `-social-providers`, `-sso`, `-stripe`, `-telemetry`, `-i18n` | workspace Cargo.toml — VERIFIED |
| Published versions | `rustauth` **0.3.0** (crates.io, published **2026-06-15**; versions 0.0.1 yanked, 0.0.2, 0.2.0, 0.3.0; 4 versions, ~2.6k downloads); `rustauth-sqlx` **0.3.0** (72 KB, 25 files); workspace `main` is at **0.3.2** (unreleased on crates.io) | crates.io API — VERIFIED |
| Docs version | **v0.3.x (Latest)** | rustauth.dev footer — VERIFIED |
| Edition / MSRV | edition **2021**; **no MSRV declared** (`rust_version: null`) | crates.io — VERIFIED / MSRV UNVERIFIED |
| SQLx compatibility | Workspace pins **`sqlx = "0.8"`** (`default-features = false`, features `runtime-tokio`, `time`, `json`); the SQLx adapter's `postgres` feature enables `sqlx/postgres` + `sqlx/uuid` + `uuid` | `salasebas/rustauth` workspace + `crates/rustauth-sqlx/Cargo.toml` — VERIFIED. **Compatible with Pizzora's `sqlx 0.8.6`** (same 0.8 line) — compatibility of the exact 0.8.x patch is expected but must be confirmed in `Cargo.lock` during implementation (UNVERIFIED detail) |
| Axum compatibility | **`axum = "0.8"`** (matches Pizzora's `axum 0.8.4`) | workspace Cargo.toml — VERIFIED |
| Password hashing | **scrypt by default** ("Better Auth–compatible `salt:hash` format"); workspace dependency **`scrypt = "0.11"`**; **no argon2 dependency exists in the workspace** — custom hashing is via `PasswordOptions::new().hash_password(fn).verify_password(fn)` callbacks (docs.rs `rustauth_core::options::PasswordOptions`) | security reference + workspace Cargo.toml — VERIFIED. Exact scrypt parameters in source: UNVERIFIED (read `rustauth-core` source during implementation) |
| Sessions | DB-stored (`sessions` table) with signed cookies; expiry default **7 days**, `update_age` 1 day; server-side revocation; secondary storage (Redis/Valkey via `rustauth-redis`/`-fred`) | security + session-management docs — VERIFIED |
| Bearer | **Bearer plugin**: `Authorization: Bearer <session-token>`; `BearerOptions { require_signature: bool }` (default false = raw session token accepted); no routes; no schema changes | bearer plugin doc — VERIFIED |
| Migrations | **CLI-only**: `rustauth init --framework axum`; `rustauth db status` / `db generate` / `db migrate --yes` driven by `rustauth.toml` (`[database] adapter="sqlx" provider="postgres"`, `migrations_dir = "migrations/rustauth"`, `[plugins].enabled`); **additive-only; no rollback command**; `db status --check` for CI; mismatch/failure guards | database-migrations doc — VERIFIED |
| Rate limiting | Built-in; memory / Redis / database (`rate_limits` table); custom rules; HTTP 429 | rate-limit doc + llms.txt — VERIFIED |
| CSRF/cookies | Origin validation, Fetch Metadata, SameSite=Lax default, `trusted_origins` (incl. custom schemes for mobile), cookie prefix/cross-subdomain options | security doc — VERIFIED |
| Email | Verification/resend/reset via **outbound hooks** ("never block the HTTP response on send"); `EmailProvider`-style delivery is application-implemented; managed email/SMS exists only in the commercial RustAuth Infrastructure offering (not adopted) | email-password + email concepts + infrastructure docs — VERIFIED |
| Maturity assessment | **Young project**: first public release 2026-06 (as `openauth-rs` rename → `rustauth`), 4 published versions, single maintainer (salasebas), ~2.6k downloads, crates.io `rustauth` facade is 60 KB/425 lines (thin facade over `-core`/`-sqlx`), docs adapted from Better Auth, **no 1.0**, API breaking changes between 0.2→0.3 (CLI), docs-generated schema reference. Risk: **HIGH (evolving young framework)** — pin by version, review diffs per upgrade, and plan a verification-heavy integration | crates.io + docs — VERIFIED |

**Recommended pin:** `rustauth = "0.3"` (crates.io `0.3.0`, the latest published) + `rustauth-axum = "0.3"` + `rustauth-cli = "0.3"` (installed via `cargo install rustauth-cli --features sqlx,plugins`), with `features = ["sqlx-postgres", "plugins"]`. Track `main` (0.3.2 unreleased) for fixes via a reviewed upgrade task; consider a `[patch]`/rev pin if API fixes are needed before release.

## 4. Canonical identity — the `users` table (single identity)

**RustAuth's default core table name is `users`** (VERIFIED — Database concepts doc) — identical to the existing Pizzora identity table name. The target design therefore **converts the existing `users` table in place** to the RustAuth shape and keeps it as the canonical identity:

- **No new identity table** is created; **no `user_identity_links`**; **no duplicate records**; **no synchronization**.
- All 19 existing user FKs continue to reference `users(id)` — **unchanged values, unchanged FK definitions** (only the table's column set changes, §9).
- Profile/business columns (`phone`, `is_active`, `email_verified_at`) remain on the same row as **RustAuth additional fields** (registered via `UserOptions::additional_field` with `DbFieldType`; the CLI does **not** create additional-field columns — Pizzora's own SQLx migration adds them, VERIFIED from database-migrations doc).

### 4.1 Target `users` table (VERIFIED core fields + Pizzora additional fields)

| Column | Type | Status | Notes |
|---|---|---|---|
| `id` | UUID | **KEEP** (PK) | RustAuth `id` is logically a string; **UNVERIFIED whether the PostgresAdapter accepts a UUID-typed id column** — proof required (`rustauth schema print --format sql --dialect postgres` vs the existing table; `ModelSchemaOptions` may map types; if TEXT is mandatory, the conversion changes the column type and **every FK** — a major, gated step) |
| `email` | TEXT NOT NULL UNIQUE | **KEEP** | RustAuth: UNIQUE |
| `email_verified` | BOOLEAN NOT NULL DEFAULT FALSE | **ADD** | Converted from `email_verified_at IS NOT NULL`; keep `email_verified_at` as an additional audit column |
| `name` | TEXT NULL/NOT NULL | **ADD (from `full_name`)** | RustAuth `name` = display name; convert or rename `full_name` |
| `image` | TEXT NULL | **ADD** | RustAuth optional avatar |
| `created_at` / `updated_at` | TIMESTAMPTZ | **KEEP** | RustAuth requires both |
| `phone` | TEXT NOT NULL | **KEEP as additional field** (`DbFieldType::String`, registered) | Business field; PhoneNumber plugin not required |
| `is_active` | BOOLEAN NOT NULL DEFAULT TRUE | **KEEP as additional field** | Business deactivation flag (distinct from any ban semantics) |
| `email_verified_at` | TIMESTAMPTZ NULL | **KEEP as additional field** (audit) | Original verification timestamp |
| `password_hash` | TEXT NOT NULL | **DROP after conversion** | Moves to `accounts.password` (credential account) — drop only after §13 proof + cutover |

**Prohibited in the target:** any second identity table, `user_identity_links`, identity-sync mechanisms, duplicate user records.

## 5. RustAuth core tables (target — VERIFIED columns)

### 5.1 `users` (see §4.1 — existing table converted in place)

### 5.2 `sessions` (new table — VERIFIED)

| Column | Type | Constraints |
|---|---|---|
| `id` | string (TEXT/UUID) | PK |
| `user_id` | string/UUID | NOT NULL; **FK → `users(id)` ON DELETE CASCADE** |
| `token` | string | NOT NULL, **UNIQUE** (session credential) |
| `expires_at` | TIMESTAMPTZ | NOT NULL (default 7 days) |
| `ip_address` / `user_agent` | TEXT NULL | — |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |

### 5.3 `accounts` (new table — VERIFIED)

| Column | Type | Constraints |
|---|---|---|
| `id` | string (TEXT/UUID) | PK |
| `user_id` | string/UUID | NOT NULL; FK → `users(id)` ON DELETE CASCADE |
| `account_id` | string | NOT NULL (provider account id; `= user_id` for credential) |
| `provider_id` | string | NOT NULL (`'credential'` for password) |
| `access_token` / `refresh_token` / `id_token` | TEXT NULL | OAuth tokens (NULL for credential) |
| `access_token_expires_at` / `refresh_token_expires_at` | TIMESTAMPTZ NULL | — |
| `scope` | TEXT NULL | — |
| `password` | TEXT NULL | **credential hash** (converted from `users.password_hash`) |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |

### 5.4 `verifications` (new table — VERIFIED)

| Column | Type | Constraints |
|---|---|---|
| `id` | string (TEXT/UUID) | PK |
| `identifier` | string | NOT NULL (target email) |
| `value` | string | NOT NULL |
| `expires_at` | TIMESTAMPTZ | NOT NULL |
| `created_at` / `updated_at` | TIMESTAMPTZ | NOT NULL |

## 6. Plugin tables — classification

RustAuth's plugin schema is generated from `[plugins].enabled` in `rustauth.toml` (VERIFIED). **Initial M4 enables none of the schema-adding plugins.**

| Plugin | Tables/columns added | Classification |
|---|---|---|
| Organization | organization/member/invitation/team tables | **Explicitly deferred** (Pizzora RBAC covers staff authorization; single-tenant) |
| Admin | user management fields/routes | **Explicitly deferred** (Pizzora OWNER role + RBAC cover administration) |
| Two-Factor (`two_factor` tables) | TOTP/backup codes | **Explicitly deferred** |
| Passkey (`passkeys`) | WebAuthn credentials | **Explicitly deferred** |
| API Key (`api_keys`) | API keys | **Explicitly deferred** |
| Username | username columns | **Explicitly deferred** |
| PhoneNumber (`phone_number` columns + routes) | phone verification | **Explicitly deferred** — Pizzora keeps `phone` as a plain additional field |
| Bearer | none | **Required for Android** (no schema) |
| EmailOTP / MagicLink / MultiSession / OneTimeToken / Anonymous / SIWE / Captcha / HIBP / LastLoginMethod / OpenApi / SCIM / SSO / SAML / Stripe / OAuthProvider / i18n | various | **Not applicable / deferred** |
| Rate limit (database storage) | `rate_limits` table | **Optional** — default memory storage; database storage is an implementation decision |
| additional-fields | custom columns on `users`/`sessions` | **Required** — Pizzora adds `phone`, `is_active`, `email_verified_at` columns via its own migration and registers them in Rust (VERIFIED: the CLI does not create additional-field columns) |

## 7. Existing Pizzora tables — conversion inventory

Verified against `0001_core_schema.sql` (+ `0004`–`0011`, which contain no user references). The conversion is **in-place** on `users`; business FKs are unchanged (§9).

| Table | Purpose | PK | User reference (current) | Target | Change |
|---|---|---|---|---|---|
| `users` | Identity | `id UUID` | — (is the identity) | `users` (RustAuth shape) | ALTER: add `email_verified`, `name`, `image`; move `password_hash` → `accounts.password`; register additional fields; drop `password_hash` at retirement |
| `staff` | Staff profile | `user_id` | PK FK→users (+ `created_by`) | unchanged FK→`users(id)` | **None** (same table) |
| `roles` / `permissions` / `role_permissions` | RBAC | `id` | none | unchanged | **None** |
| `user_sessions` | Legacy sessions | `id` | `user_id` FK→users | — (legacy, §10) | Freeze writes at cutover |
| `refresh_tokens` | Legacy refresh | `id` | `user_id` FK→users | — (legacy, §10) | Freeze |
| `email_verification_tokens` | Legacy verification | `id` | `user_id` FK→users | — (superseded by `verifications`) | Freeze |
| `password_reset_tokens` | Legacy reset | `id` | `user_id` FK→users | — (superseded by `verifications`) | Freeze |
| `ws_tickets` | One-time WS tickets | `id` | `user_id` FK→users | unchanged FK→`users(id)` | **None** |
| `addresses` | Addresses | `id` | `user_id` FK→users | unchanged | **None** |
| `product_images` | Image audit | composite | `uploaded_by` FK→users | unchanged | **None** |
| `carts` | Carts | `id` | `user_id` UNIQUE FK→users | unchanged | **None** |
| `orders` | Orders | `id` | `customer_id` FK→users | unchanged | **None** |
| `order_status_history` | Status audit | composite | `changed_by` FK→users | unchanged | **None** |
| `inventory_ledger` | Inventory movements | composite | `actor_user_id` FK→users | unchanged | **None** |
| `coupon_reservations` / `coupon_redemptions` | Coupon usage | composite | `user_id` FK→users | unchanged | **None** |
| `payment_attempts` | Payment attempts | `id` | `collected_by_user_id` FK→users | unchanged | **None** |
| `refunds` | Refunds | `id` | `initiated_by` FK→users | unchanged | **None** |
| `notification_inbox` / `notification_preferences` | Notifications | `id` / `user_id` | `user_id` FK→users | unchanged | **None** |
| `audit_logs` | Audit trail | `id` | `actor_user_id` FK→users | unchanged | **None** |
| `roles` / `permissions` / `role_permissions` | RBAC | `id` | none | unchanged | **None** |
| `restaurant_settings` | Owner/restaurant config | `id` | none | unchanged | **None** |
| Phase 8 commerce tables | Extended commerce | various | none | unchanged | **None** |

## 8. Legacy authentication tables — inventory and retirement

All four verified in `0001_core_schema.sql`:

| Table | Purpose | Data migration? | Active-record compatibility | Retirement condition | Deletion safe when |
|---|---|---|---|---|---|
| `user_sessions` | Custom session rows | **No** (users re-login) | Valid legacy JWT sessions honored only during the compatibility window by the legacy verifier; RustAuth never reads them | All legacy sessions expired (bounded by legacy access-token TTL) AND zero code references AND window closed | Owner-approved retirement migration after the proofs below |
| `refresh_tokens` | Refresh rotation/family | **No** | Same window semantics | Same | Same |
| `email_verification_tokens` | Verification tokens | Optional: unexpired tokens honored by the legacy flow during the window, or invalidated (users re-request) | Same | Zero unexpired rows AND cutover complete | Same |
| `password_reset_tokens` | Reset tokens | Optional (same policy) | Same | Zero unexpired rows AND cutover complete | Same |
| `users.password_hash` (column) | Credential storage | **Yes** — copied to `accounts.password` (verbatim) | Legacy verifier reads it during the window (read-only) | Conversion verified + compatibility window closed | Owner-approved drop after proofs |

**No deletion without:** (1) pre/post count + integrity proof, (2) code-search proof of zero references, (3) compatibility window expired, (4) owner approval (UD-13 protected-data rules apply to all rows).

## 9. Foreign-key and relationship design

**Because RustAuth's identity table is also named `users`, the conversion is in-place:** business FKs (`staff.user_id`, `orders.customer_id`, `addresses.user_id`, `carts.user_id`, `audit_logs.actor_user_id`, … — all 19) **continue to reference `users(id)` with zero changes**. Staff, roles, permissions, order, audit and customer relationships are preserved exactly.

- `staff.user_id` (PK/FK CASCADE) + `staff.role_id` → roles: preserved; staff authorization unchanged.
- `roles`/`permissions`/`role_permissions`: preserved (3 roles/22 permissions seed); enforcement stays in Pizzora handlers.
- `ws_tickets.user_id`: preserved.
- Deletion semantics: unchanged (existing ON DELETE behaviors preserved — the table is altered, not recreated).

## 10. Legacy authentication retirement

Covered by §8. Summary of the ordered conditions: freeze writes at cutover → compatibility window (legacy sessions/verifications expire naturally, bounded by legacy token TTLs) → zero-usage code-search proof → integrity proofs (§11) → **owner-approved** retirement migration (drops the four legacy tables and the `users.password_hash` column). RustAuth never reads the legacy tables.

## 11. Data integrity and verification (expected invariants — none fabricated)

| # | Invariant | Verification sketch |
|---|---|---|
| V1 | User count preserved | `count(users)` pre-conversion == post-conversion; zero rows lost |
| V2 | ID preservation | Every legacy `users.id` present post-conversion (PK-based; trivially preserved by in-place ALTER) |
| V3 | Duplicate emails | `SELECT email, count(*) … GROUP BY email HAVING count(*)>1` → zero |
| V4 | Email normalization collisions | Compare `lower(email)` groups pre/post (Q: RustAuth normalization rules UNVERIFIED) |
| V5 | Orphaned FKs | For each of the 16 tables: left-anti-join vs `users` → zero rows |
| V6 | Staff/RBAC integrity | staff count unchanged; `role_id` joins resolve; roles/permissions/role_permissions row counts unchanged |
| V7 | Orders/customer integrity | Every `orders.customer_id` resolves; order count unchanged |
| V8 | Credential accounts | Exactly one `accounts` row per user with `provider_id='credential'` and non-null `password` |
| V9 | Password verification | Sampled + full verification of converted hashes through the configured hasher — zero false negatives |
| V10 | Session lifecycle | Create/refresh/revoke/expiry verified via RustAuth endpoints; `active`/revocation semantics verified |
| V11 | Migration idempotency | `rustauth db migrate` twice → "No migrations needed."; Pizzora SQLx migration re-run behavior verified |
| V12 | Backup restoration | `pg_dump` restore into scratch passes V1–V11 |
| V13 | WS tickets | Ticket issue/consume flow unchanged post-conversion |

## 12. SQLx-only migration architecture

**One Pizzora migration runner (SQLx, the existing `pizzora-db` migrator) + RustAuth's required CLI mechanism — investigated carefully (mandate §4.E):**

1. **RustAuth explicitly requires its own migration mechanism** (VERIFIED): "Database schema is applied with the CLI, not at application startup"; "Migrations are CLI-only — do not call a runtime migrate helper from your server"; `rustauth db migrate` plans from `rustauth.toml` and writes to `migrations_dir = "migrations/rustauth"`. There is no supported way to fold RustAuth's DDL into Pizzora's SQLx migration files.
2. **Resolution:** a **two-directory, single-database, documented-order** design:
   - `migrations/` (existing SQLx runner, Pizzora-owned DDL): the `users` conversion (ALTER to RustAuth shape, additional columns) and any business DDL. Pizzora's migrator keeps its advisory lock and history table.
   - `migrations/rustauth/` (RustAuth CLI, RustAuth-owned DDL): `sessions`, `accounts`, `verifications`, plugin tables — generated/applied by `rustauth db generate`/`db migrate --yes`, additive-only, with `rustauth db status --check` as a CI gate.
   - **Ordering contract:** Pizzora's `users` conversion runs **before** `rustauth db migrate` (the planner must see the converted `users` shape); both runners' steps are documented in one deployment runbook with a fixed order; no runtime migration at server startup (RustAuth requirement) — migrations run in CI/release jobs.
3. **Tracking:** Pizzora SQLx history remains `_sqlx_migrations`; the RustAuth CLI tracks its own applied state (tracking table name **UNVERIFIED** — identify from `rustauth-cli` source during implementation). Neither deletes the other's history.
4. **No SeaORM migrations, no Diesel migrations** (`rustauth-diesel` exists but is not used). The legacy SQLx migration history (`0001`–`0011`) is preserved as applied state; the new architecture's target DDL lives in the two directories above.

## 13. Existing database preservation (design; **no operations authorized**)

1. **Inventory:** full schema/data snapshot (table counts, FK graph, user counts) — scripted, reviewed.
2. **Backup + restore drill:** `pg_dump` custom format; restore into a scratch instance; verify V1–V12 there first.
3. **Schema fingerprint:** record the exact `users` DDL and the 19 FK definitions pre-conversion (rollback reference).
4. **Baseline reconciliation:** the SQLx migrator state (`_sqlx_migrations` = `0001`–`0011`) is the truth for the existing schema; the conversion migration is authored against the fingerprinted schema.
5. **RustAuth schema introduction:** after the `users` conversion, `rustauth db generate` + `db migrate --yes` creates `sessions`/`accounts`/`verifications` (+ plugin tables only if enabled) — additive-only; the planner refuses on type/FK mismatches (VERIFIED guard behavior).
6. **User conversion:** in-place ALTER (§4.1) + credential `accounts` rows with verbatim password hashes.
7. **FK conversion:** none required (same table name) — constraints untouched.
8. **Password handling:** §14 (compatibility adapter + proofs).
9. **Session compatibility:** legacy verifier read-only window; RustAuth sessions begin at cutover; Android re-login on legacy 401s.
10. **Business integrity checks:** §11 V5–V7, V12.
11. **Legacy retirement:** §10 gated sequence.
12. **Recovery/rollback:** pre-migration backup restore (scratch-verified); SQLx conversion migration documents its inverse (re-add `password_hash`, restore columns); RustAuth tables can be dropped additively. **The database is never dropped or reset.**

## 14. Password handling (existing Argon2id hashes → RustAuth)

| Aspect | Detail |
|---|---|
| Existing format | Argon2id v0x13, **m=65,536 KiB, t=3, p=1, 32-byte hash**, PHC string (VERIFIED, `pizzora-auth/src/password.rs`) |
| RustAuth configured hashing | **scrypt** default ("Better Auth–compatible `salt:hash` format", VERIFIED); exact scrypt params in source **UNVERIFIED**; custom verification via `PasswordOptions { hash_password, verify_password }` callbacks (VERIFIED) |
| Built-in Argon2 support | **None** — no `argon2` dependency in the RustAuth workspace (VERIFIED from workspace Cargo.toml); existing Argon2id verification **requires the custom callbacks** |
| Compatibility approach | Custom callbacks dispatching on hash prefix: `$argon2id$` → verify with an Argon2id implementation replicating pizzora-auth's exact parameters (m=65536, t=3, p=1, 32-byte, no NFKC) — Pizzora's existing `pizzora-auth/src/password.rs` verification logic is the reference; new hashes → RustAuth scrypt. **Not a second password authority** — it is the configured RustAuth hasher implementation |
| Upgrade-on-login | After a successful legacy verification, optionally re-hash with RustAuth's scrypt and update `accounts.password` (lazy migration; recommended) |
| Reset fallback | `/request-password-reset` + `/reset-password/:token` (RustAuth password-management flow) writes a new-format hash; available to every account with a deliverable email |
| Lockout prevention | Callbacks never hard-fail on legacy hashes — parse failure ⇒ normal failed login; reset recovery always available; no NFKC divergence after the adapter replicates legacy byte behavior |
| Verification tests | (1) Pizzora-generated Argon2id hash verifies through the callbacks; (2) NFKC divergence case; (3) upgrade-on-login; (4) reset path; (5) zero forced resets; (6) zero legacy-format hashes after the stability window |
| Single authority | End state: RustAuth's configured hashing only; the legacy-dispatch adapter is removed when zero `$argon2id$` hashes remain (verified by query after a stability window) |

## 15. JWT and session mapping

| Existing | RustAuth target | Verified? |
|---|---|---|
| HS256 access token (issuer `pizzora-api`, sub/sid/role/jti/iat/exp) | **Session token** (opaque, `sessions.token`, UNIQUE) delivered as a signed cookie or bearer value; JWT plugin available (JWT issuance/JWKS/verification) if token semantics are later required | Session VERIFIED; JWT plugin VERIFIED as a plugin (config details UNVERIFIED) |
| 7-day access TTL | 7-day session expiry default (`SessionOptions`), `update_age` 1 day | VERIFIED |
| Refresh-token rotation + family revocation | **No separate refresh token** — session expiry extension (`update_age`) + `/refresh-token`-style session continuation; **reuse-detection semantics UNVERIFIED** | Partially verified |
| Session revocation (server-side) | Server-side session revocation; user self-revocation | VERIFIED |
| Android `{access_token, refresh_token}` | Bearer session token (`BearerOptions`); exact response shape UNVERIFIED (pin from basic-usage/compat evidence during implementation) | Partially verified |

## 16. Android compatibility and rollout

- **Preserved:** Keystore AES-GCM storage, single-flight refresh guard, `SessionTransitionCoordinator` clearing, no-logging, HTTPS-only (`TransportSecurityPolicy`).
- **Changed:** endpoints move to RustAuth's upstream-compatible routes (`/sign-up/email`, `/sign-in/email`, `/sign-out`, `/get-session` under the configured base path, e.g. `/api/auth`); bearer plugin supplies `Authorization: Bearer <session-token>`; error bodies follow RustAuth's documented error codes (not the nested `ApiErrorEnvelope` — parser adapts); email verification/reset flows use RustAuth routes with outbound email hooks.
- **Rollout:** ship the Android update against a compatibility environment; legacy sessions expire (re-login) at cutover; staged rollout after integration tests.

## 17. WebSocket authentication integration

Unchanged one-time ticket flow: `ws_tickets` table + Redis single-use tickets, user references preserved (`ws_tickets.user_id` → `users.id`, unchanged table). RustAuth has no WS-ticket equivalent — the Pizzora flow remains, now resolving the user from the RustAuth session before minting a ticket. (Implementation detail: the ticket-minting route's session resolution switches to RustAuth's session extraction; the ticket mechanism itself is preserved.)

## 18. Email verification and password reset

- Routes (RustAuth): `/sign-up/email` (+ `require_email_verification` option), verification and reset flows per the email-password/email concepts docs; outbound delivery via hooks ("never block the HTTP response on send").
- Delivery: port the existing SMTP provider logic into RustAuth's outbound email hook (OD-15 resolution; SMTP infra preserved). The commercial RustAuth Infrastructure email/SMS services are **not adopted**.
- Tokens: stored in `verifications` (replacing `email_verification_tokens`/`password_reset_tokens`).

## 19. Testing and compatibility proof requirements

1. **Password proof (blocking):** Pizzora-generated Argon2id hash verifies through the custom callbacks (exact pizzora-auth parameters); NFKC divergence case; upgrade-on-login; reset fallback.
2. **Schema proof (blocking):** `rustauth schema print --format sql --dialect postgres --config <toml>` output reconciled with the existing `users` table (id-type question §4.1; column-by-column diff) **before** any migration is authored.
3. **Migration proof:** `rustauth db status`/`db migrate` on a restored-backup scratch instance; idempotency (V11); failure/failure-recovery drill.
4. **Integration suite:** all 9 auth responsibilities exercised through RustAuth endpoints on the disposable PG instance (valid/invalid tokens, expiry, rotation, revocation, login/register/verify/reset/logout, RBAC, WS tickets).
5. **Android:** unit/Robolectric coverage of the new contract; staging run.
6. **No weakening:** every existing assertion preserved; the 21 live-PG tests re-run against the converted schema.

## 20. Risks

| Risk | Assessment |
|---|---|
| **Project maturity** | **HIGH** — first public release 2026-06, 4 versions, single maintainer, ~2.6k downloads, no 1.0, docs adapted from Better Auth, breaking CLI changes between 0.2→0.3. Mitigation: version pin, source-level review of the auth-critical paths (hashing, session tokens), upgrade tasks per release, and the verification-heavy plan above |
| Password compatibility | Legacy Argon2id verification requires custom callbacks (no built-in argon2); proof required |
| Id-type mismatch | `users.id` is UUID; RustAuth docs describe string ids — schema-print proof required before authoring migrations |
| Two migration mechanisms | Managed by the documented ordering contract (§12); `db status --check` in CI |
| Session semantics divergence | Refresh/reuse-detection differ from the custom design (UNVERIFIED) — security review during implementation |
| Ecosystem breadth | OAuth/SSO/SCIM/plugins are unverified beyond docs; do not enable unneeded plugins |

## 21. Open questions

| ID | Question | Recommended default |
|---|---|---|
| Q1 | Does the PostgresAdapter accept a UUID-typed `users.id`? | Prove via `schema print`; if TEXT is required, plan the gated id-type conversion (major) |
| Q2 | Exact scrypt parameters in `rustauth-core` (source) | Read source during implementation |
| Q3 | RustAuth migration tracking table name | Read `rustauth-cli` source during implementation |
| Q4 | Session-reuse detection semantics | Security review during implementation |
| Q5 | Email normalization (case folding) vs legacy `users.email` | Prove; canonicalize in the conversion migration |
| Q6 | Bearer response shape for Android | Pin from basic-usage/compat evidence during implementation |
| Q7 | Ktor-created password hashes in the same database — same Argon2id params as pizzora-auth? | Verify during P1 proof (both hash producers) |
| Q8 | SQLx patch-version alignment (`rustauth-sqlx` 0.3.0 vs Pizzora `0.8.6`) | Confirm in `Cargo.lock` during implementation |

## 22. Acceptance criteria for the future implementation task

1. `rustauth`/`rustauth-axum`/`rustauth-sqlx` pinned and integrated; SQLx remains the only database technology.
2. `users` converted in place to the RustAuth shape (V1–V5 pass); `sessions`/`accounts`/`verifications` created; all 19 FKs intact (V5–V7).
3. Password compatibility proven (§14 tests) with zero forced resets; single password authority (RustAuth callbacks).
4. All 9 auth responsibilities served through RustAuth endpoints with integration tests on the disposable PG instance.
5. Android updated and tested; WS ticket flow unchanged and tested.
6. `rustauth db status --check` green in CI; migration ordering documented and rehearsed.
7. Security review (threat model in the plan) completed; no secrets committed.
8. Documentation updated with actual evidence; legacy retirement gated per §10.

## 23. Historical note (superseded designs — retained for traceability)

Revision 1 proposed a `user_identity_links` bridge; revision 2 proposed Better Auth RS + SeaORM-only. **Both are superseded by the owner's RustAuth + SQLx-only decision.** The verified Pizzora-side facts (user FK inventory, legacy auth tables, hash parameters) carry forward; all Better Auth RS/SeaORM-specific schema content is withdrawn.