# PIZZORA — M4 Authentication Database Schema (Better Auth RS + SeaORM)

| Field | Value |
|---|---|
| Document type | **Planning schema design** — no executable migrations are created by this document |
| Date | 2026-12-03 |
| Branch | `rust-m4-auth` |
| Authentication framework | **`better-auth-rs`** (native Rust implementation targeting `better-auth@1.7.6` compatibility) — pinned below |
| Persistence split | **SeaORM: authentication tables only. SQLx: all existing application tables (retained)** |
| Protected baseline | SQLx migrations `0001`–`0011` (accepted, immutable; `0001` = 46 tables incl. identity, `0004`–`0011` = Phase 8 commerce) |
| Status | **PLANNING ONLY — owner review required before any implementation** |

> **Framework identity note (important):** `better-auth-rs` is **not** the official TypeScript Better Auth runtime. It is a separate, independent Rust implementation by the `better-auth-rs` organization targeting **strict behavioral compatibility with upstream TypeScript `better-auth@1.7.6`** (routes, payloads, cookies, errors). It is an **alpha** release (`1.0.0-alpha.5`) whose "public Rust APIs and database schemas can change between alpha releases" (upstream README warning, quoted verbatim in §3). All findings below are marked **VERIFIED** (read from the pinned source) or **UNVERIFIED** (documented but not independently confirmed, or not yet fetched).

---

## 1. Purpose and scope

Establish, before any implementation:

1. Which PostgreSQL tables **Better Auth RS** will own and which existing tables remain **Pizzora/SQLx-owned**.
2. The exact entity fields, keys, constraints and indexes required by the pinned framework source.
3. The user-identity mapping between the authentication authority and Pizzora's business identity.
4. The migration sequence proposal (design only) for introducing the auth schema without touching `0001`–`0011`.
5. Password, JWT and session compatibility mappings from the existing custom implementations.
6. The RBAC integration that keeps business authorization inside Pizzora.
7. Open technical questions and acceptance criteria for the future implementation task.

Out of scope: any code, dependency, migration, or configuration change; Android source changes; authentication behavior changes.

## 2. Schema ownership principles

| Owner | Owns | Must never do |
|---|---|---|
| **Better Auth RS / SeaORM** | `user`, `session`, `account`, `verification` core tables; enabled-plugin tables (e.g. `two_factor`, `jwks`, `apikey`, `passkey`, `rate_limit`); authentication session/token lifecycle; verification records | Write business tables; mutate Pizzora `users` business columns; issue business permissions |
| **Pizzora / SQLx** | All commerce tables (`orders`, `carts`, `catalog*`, `products`, `inventory*`, `payments*`, `coupons*`, `delivery*`, `slots`, `zones`, `audit_logs`, `outbox_events`, …); the relational RBAC model (`roles`, `permissions`, `role_permissions`); `staff`; `ws_tickets`; the business side of identity (`users` business columns, addresses/orders FK targets) | Mutate authentication-owned records (sessions, accounts, verification values, credential passwords) |

**Shared-table rule:** the single shared identity record is governed by §5 (identity mapping). SQLx may read identity fields for business joins but must never update authentication-owned columns (email verification state, credential password, session rows); SeaORM must never update business columns. Both write paths are separated by owner and enforced in code review + integration tests during implementation.

## 3. Better Auth RS source/version reference (pinned)

| Item | Value | Evidence |
|---|---|---|
| Repository | `better-auth-rs/better-auth-rs` (Apache-2.0 OR MIT; homepage https://better-auth.rs) | GitHub repo metadata — VERIFIED |
| Description | "🦀 Rust backend implementation of @better-auth" | repo metadata — VERIFIED |
| Pinned commit | **`23c89f4e51999fe5767804879c82c60249cf9f84`** (master at investigation time) | commits API — VERIFIED |
| Release | **`v1.0.0-alpha.5`** (2026-10-21, release PR #128; previous: alpha.4 2026-10-20, alpha.3, …, v0.10.0, v0.2.0) | tags API — VERIFIED |
| Release cadence/risk | alpha.4→alpha.5 landed one day apart with ~870 changed lines and large refactors; README warns schemas/APIs change between alphas | release commit stat — VERIFIED; **risk: HIGH, pin + upstream-alignment review required per integration task** |
| Compatibility target | **`better-auth@1.7.6`** (TypeScript): "routes, payloads, cookies, and errors follow the upstream TypeScript runtime" | README — VERIFIED |
| Workspace crates | `better-auth` (facade), `better-auth-core`, `better-auth-api`, `better-auth-macros` (derives `AuthEntity`, `PluginConfig`, `database_hooks`), `better-auth-seaorm` + `better-auth-seaorm-macros`, `better-auth-schema-registry`, `better-auth-cli` | workspace Cargo.toml + Cargo.lock — VERIFIED |
| Rust edition | **2024** (⇒ Rust ≥ 1.85; exact MSRV not documented — UNVERIFIED) | workspace Cargo.toml — VERIFIED (edition), MSRV UNVERIFIED |
| Cargo features | `native-tls` (default), `rustls`, `axum` (routes + session extractors), `seaorm2` (SeaORM store + entity derives + SQLite/PostgreSQL/MySQL drivers), `redis-cache` (secondary storage) | README — VERIFIED |
| SeaORM version | **UNVERIFIED** — the `seaorm2` feature name indicates the SeaORM 2.x line; the exact `sea-orm` version must be read from the pinned `Cargo.lock` during implementation | feature name — VERIFIED; version UNVERIFIED |
| External build requirements | ICU 78.3 (Memory collation); OpenSSL ≥ 3.0 (OAuth ID-token signature verification; 3.5 for full ML-DSA) | README — VERIFIED |
| Entities are application-owned | The SeaORM crate ships **traits** (`SeaOrmUserModel/SessionModel/AccountModel/VerificationModel`) + the `AuthEntity` derive; concrete user/session/account/verification entities are **implemented by Pizzora**; bundled defaults exist for plugin + organization entities | `crates/seaorm/src/schema.rs`, `plugin_schema.rs`, `organization_schema.rs` — VERIFIED |
| Plugins (implemented, exported from `src/plugins.rs`) | EmailPassword, SessionManagement, EmailVerification, PasswordManagement, ChangeEmail, DeleteUser, UserManagement, AccountManagement, **Admin**, **ApiKey**, **DeviceAuthorization**, **Organization** (teams + dynamic roles), **Passkey**, **TwoFactor**, **JWT** (5 upstream algorithms, JWK, asymmetric session-cookie caches), **OAuth** (Google/GitHub/Apple/Microsoft/Generic OIDC+discovery/JWKS…), OAuthProxy, OneTap, Anonymous, PhoneNumber, MagicLink, EmailOTP, MultiSession, OneTimeToken, SIWE, Username, LastLoginMethod, Captcha, HaveIBeenPwned, OpenApi, CustomSession, TestUtils | `src/plugins.rs` — VERIFIED exports; per-plugin completeness UNVERIFIED (alpha) |
| Known limitations | Remote JWT verification uses application verifiers (server-only verification ships); email delivery is application-implemented (`EmailProvider` trait; `ConsoleEmailProvider` for dev); remote-alignment backlog exists (`docs/upstream-alignment-backlog.md` — to review during implementation); schema instability between alphas | README + ROADMAP.md — VERIFIED |

**Recommended pin:** `better-auth = { version = "1.0.0-alpha.5", git = "https://github.com/better-auth-rs/better-auth-rs", rev = "23c89f4e51999fe5767804879c82c60249cf9f84", features = ["axum", "seaorm2", "rustls"] }` — pinned by **rev** (not branch) plus version guard; re-pin only through a reviewed upgrade task. TLS: `rustls` (Pizzora already uses `tls-rustls-ring` for SQLx/reqwest; avoids the native-tls default).

## 4. Required core table inventory (Better Auth RS core — application-owned entities)

The framework requires four core models. Pizzora implements these entities (application-owned per §2); the columns below are **verified from the canonical example and the `AuthUser/AuthSession/AuthAccount/AuthVerification` trait contracts** (`crates/core/src/entity.rs`, `examples/axum_server.rs`).

| Table (proposed) | Owner | Required by | Pizzora equivalent today | New table? | Migration |
|---|---|---|---|---|---|
| `user` | Better Auth RS / SeaORM | core | partially `users` | **Yes** (new) | `0012`-series (§12) |
| `session` | Better Auth RS / SeaORM | core | `user_sessions` + `refresh_tokens` | **Yes** (new) | §12 |
| `account` | Better Auth RS / SeaORM | core (credential + OAuth identities; `password` column holds the credential hash) | `users.password_hash` + (no OAuth accounts today) | **Yes** (new) | §12 |
| `verification` | Better Auth RS / SeaORM | core (email verification, password reset, one-time tokens, OTP) | `email_verification_tokens`, `password_reset_tokens` | **Yes** (new) | §12 |

### 4.1 `user` — VERIFIED field set (from `AuthUser` trait + canonical example)

| Column | Type (PostgreSQL) | Constraints | Notes |
|---|---|---|---|
| `id` | `TEXT`/`UUID` | PK, `auto_increment=false` | App-generated — see §5 (UUID recommended) |
| `name` | `TEXT NULL` | — | Example uses `Option<String>`; maps to Pizzora `full_name` |
| `email` | `TEXT NULL` | CLI-generated fresh schema: **required + UNIQUE native constraint** | Example uses `Option<String>`; uniqueness decision §5.2 |
| `email_verified` | `BOOLEAN` | — | CLI default `false` |
| `image` | `TEXT NULL` | — | Referenced by `MemberUserView`/`UserView` wire projections |
| `created_at` | `TIMESTAMPTZ` | — | `DateTimeUtc` |
| `updated_at` | `TIMESTAMPTZ` | — | `DateTimeUtc` |
| `role` | `TEXT NULL` | **conditional** — Admin plugin field | optional mapping mirror (§8) |
| `banned` / `ban_reason` / `ban_expires` | `BOOLEAN` / `TEXT NULL` / `TIMESTAMPTZ NULL` | **conditional** — Admin plugin | defer unless Admin enabled |
| `phone_number` / `phone_number_verified` | `TEXT NULL` / `BOOLEAN NULL` | **conditional** — PhoneNumber plugin | defer (Pizzora keeps `phone` on business identity) |
| `username` / `display_username` | `TEXT NULL` | **conditional** — Username plugin | defer |
| `two_factor_enabled` | `BOOLEAN NULL` | **conditional** — TwoFactor plugin | defer |
| `is_anonymous` | `BOOLEAN NULL` | **conditional** — Anonymous plugin | defer |
| *(additional app fields)* | any | — | `apply_fields`/`user.fields_mut()` supports application columns |

Trait-source note: `email_verified` is core-required; `image` is not an `AuthUser` trait getter but is part of the wire `UserView`/`MemberUserView` projections and the canonical example — classified **required-by-wire, optional-by-trait**.

### 4.2 `session` — VERIFIED field set

| Column | Type | Constraints | Notes |
|---|---|---|---|
| `id` | TEXT/UUID | PK | |
| `token` | TEXT | not null (UNIQUE recommended — it is the session credential; upstream treats it as the lookup key) | signed-cookie or bearer value |
| `user_id` | TEXT/UUID | not null; FK → `user.id` (application-owned relation; framework resolves via join) | |
| `expires_at` | TIMESTAMPTZ | not null | `SessionConfig` freshness window |
| `created_at` / `updated_at` | TIMESTAMPTZ | not null | |
| `ip_address` / `user_agent` | TEXT NULL | — | |
| `active` | BOOLEAN | not null (**row-presence model**; `--session-active-column` on regeneration) | revocation = `active=false` |
| `impersonated_by` | TEXT NULL | **conditional** — Admin impersonation | defer |
| `active_organization_id` / `active_team_id` | TEXT NULL | **conditional** — Organization plugin | defer |

### 4.3 `account` — VERIFIED field set (credential + OAuth)

| Column | Type | Constraints | Notes |
|---|---|---|---|
| `id` | TEXT/UUID | PK | |
| `account_id` | TEXT | not null | provider-side account id (for `credential` provider: mirrors user id) |
| `provider_id` | TEXT | not null | `"credential"` for password accounts |
| `user_id` | TEXT/UUID | not null; FK → `user.id` | |
| `access_token` / `refresh_token` / `id_token` | TEXT NULL | — | OAuth tokens; NULL for credential |
| `access_token_expires_at` / `refresh_token_expires_at` | TIMESTAMPTZ NULL | — | |
| `scope` | TEXT NULL | — | |
| `password` | TEXT NULL | — | **the credential hash lives here** (§13) |
| `created_at` / `updated_at` | TIMESTAMPTZ | not null | |

### 4.4 `verification` — VERIFIED field set

| Column | Type | Constraints | Notes |
|---|---|---|---|
| `id` | TEXT/UUID | PK | |
| `identifier` | TEXT | not null | user email (or target identifier) |
| `value` | TEXT | not null | opaque verification payload |
| `expires_at` | TIMESTAMPTZ | not null | |
| `created_at` / `updated_at` | TIMESTAMPTZ | not null | |

## 5. User identity mapping (canonical identifier)

**Problem:** Pizzora's business identity is `users.id` (UUID; FK target of `staff`, addresses, orders, carts, notifications, audit `actor_user_id`, …). Better Auth RS requires its own `user` table and session `user_id` references.

**Design principles (owner-recorded):**

1. **One identity, one UUID.** The Better Auth RS `user.id` is generated by **Pizzora** via the framework's model-ID generation hook (`--generate-id uuid` + application ID-generator callback evaluated at the ID field's schema position) so that `auth.user.id == users.id` by construction. No independent customer identity is created.
2. **Explicit link row for integrity + audit:** a thin `user_identity_links` table (`auth_user_id` UNIQUE ↔ `users_id` UNIQUE ↔ `created_at`, `linked_via`) written inside the user-creation **database hook** (`database_hooks`; user-creation after-hook) in the same transaction. Registration, seed (owner bootstrap), and OAuth first-login all funnel through one hook path. Direct-ID equality is the primary join key; the link row is the enforcement/audit artifact.
3. **Email uniqueness** is enforced on the auth `user.email` (CLI-generated fresh schema emits a native UNIQUE constraint) **and** remains enforced on `users.email` (existing unique index). The two must be kept identical by the hook (same email written to both in one transaction). Email normalization: Better Auth RS applies NFKC normalization to passwords (verified) — email normalization rules must be pinned in implementation (UNVERIFIED: whether the framework normalizes email case; Pizzora lowercases emails today).
4. **Full name / phone / active state:** business fields remain on `users` (SQLx). The auth `user.name` mirrors `full_name` via the creation/update hooks (single source: Pizzora profile update writes both, or the auth record is the source for `name` — decision recorded in §16; recommendation: `users.full_name` remains business source of truth; `user.name` is a mirrored display value updated by hook).
5. **Staff membership:** `staff.user_id` → `users.id` unchanged; role assignment unchanged (§8).
6. **Account linking:** `account` rows (provider_id `credential` for password; future OAuth providers) all reference the same `user.id`. `AccountLinkingConfig` governs provider linking — config decision at implementation.
7. **Deletion:** Better Auth RS `/delete-user` + `DeleteUserConfig` callback → Pizzora hook performs business-side disposition (existing users are soft-deactivated via `is_active`, never hard-deleted without UD-13 approval).

**Canonical identifiers (proposed):**
- **Auth identity:** `user.id` (Better Auth RS, UUID shared with `users.id`).
- **Business identity:** `users.id` (unchanged; all existing FKs preserved).
- **Integrity:** `user_identity_links` (1:1, both sides UNIQUE) + ID-equality invariant.

## 6. SQLx vs SeaORM ownership boundaries

- **SeaORM** is added **only** for the Better Auth RS integration (`better-auth-seaorm` + `seaorm2` feature bring their own SeaORM dependency). Pizzora's application repositories remain SQLx (orders, carts, catalog, products, inventory, payments, delivery, coupons, RBAC, ws_tickets, outbox).
- The Better Auth RS session/verification/account stores run on their own `DatabaseConnection` **to the same PostgreSQL database** (same instance, same database — schema separated by table, not by database). Connection-pool sizing must be budgeted against the existing pool plan (M0 §4: Railway 15 API + 5 worker).
- **Write boundary:** only the Better Auth RS store mutates auth tables; only SQLx repositories mutate business tables. The only sanctioned cross-write is the Pizzora **database hook** (user creation/update) that mirrors identity into `users`/`user_identity_links` — implemented in the hook, transactional, and integration-tested.
- Pizzora **reads** auth state only through the framework (`CurrentSession`/`OptionalSession` extractors, `require_native_session`), never by hand-writing SQL against `session`/`account`.

## 7. Conditional plugin table inventory (bundled SeaORM entities — VERIFIED columns)

All bundled plugin entities live in `crates/seaorm/src/store/entities/*` (verified). Pizzora enables a plugin **only** if a feature needs it.

| Table (bundled) | Source entity | Classification | Pizzora needs it? | Notes |
|---|---|---|---|---|
| `two_factor` | `two_factor::Model` | Conditional (TwoFactor plugin) | **Deferred** (M4 initial scope: no) | `id, secret, backup_codes, user_id, verified, failed_verification_count i64, locked_until?, created_at, updated_at` |
| `jwks` | `jwk::Model` | Conditional (JWT plugin) | **Deferred** — enable only when asymmetric tokens/JWKS are ratified | `id, public_key, private_key, created_at, expires_at?, alg?, crv?` |
| `apikey` (fresh CLI) / `api_keys` (bundled legacy) | `api_key::Model` | Conditional (ApiKey plugin) | **Deferred** | `id, name?, start?, prefix?, key (UNIQUE hash), reference_id, config_id, refill_interval?, refill_amount?, last_refill_at?, enabled, rate_limit_enabled, rate_limit_time_window?, rate_limit_max?, request_count?, remaining?, last_request?, expires_at?, created_at, updated_at, permissions?, metadata?` |
| `passkeys` | `passkey::Model` | Conditional (Passkey plugin) | **Deferred** | `id, name?, public_key, user_id, credential_id, counter i64, device_type, backed_up, transports?, credential, aaguid?, created_at, updated_at` (11 standard columns; legacy opaque-credential schema available) |
| `device_code` | `device_code::Model` | Conditional (DeviceAuthorization, RFC 8628) | **Deferred** | `id, device_code, user_code, user_id?, expires_at, status, last_polled_at?, polling_interval?, client_id?, scope?` |
| `wallet_address` | `wallet_address::Model` | Conditional (SIWE) | **No** | `id, user_id, address, chain_id i64, is_primary, created_at` |
| `rate_limit` | `rate_limit::Model` | Conditional (database rate-limit storage) | **Optional** — Better Auth RS has built-in rate-limit middleware with memory/database/secondary/custom storage | `id, key UNIQUE, count, last_request i64` |
| `organization` / `member` / `invitation` / `team` / `team_member` / `organization_role` | Organization plugin | Conditional | **No** (Pizzora keeps its own relational RBAC; single-tenant) | `organization(id, name, slug, logo?, metadata?, created_at, updated_at)`; `member(id, organization_id, user_id, role, created_at)`; `invitation(id, organization_id, email, role, status, inviter_id, expires_at, created_at, team_id?)`; `team(id, name, organization_id, created_at, updated_at?, member_count)`; `team_member(id, team_id, user_id, membership_key?, created_at?)`; `organization_role(id, organization_id, role, permission JSON, created_at, updated_at?)` |

**Note on table-name variants:** bundled SeaORM entities use plural snake names (`users/sessions/accounts/verifications/api_keys/passkeys/two_factor/jwks/rate_limit/device_code/wallet_address`, singular `organization`); **fresh CLI generation uses upstream TypeScript native table names** (`user`, `session`, `account`, `verification`, `apikey`, …). Pizzora must pick one convention. **Recommendation:** adopt the **CLI-generated upstream-native names** (`user`, `session`, `account`, `verification`, …) for maximum compatibility with Better Auth ecosystem tooling and the dual-runtime compat tests, generating the schema via `better-auth-rs generate --generate-id uuid --database postgres` reviewed into a Pizzora migration.

## 8. Existing Pizzora identity tables — disposition matrix

Existing tables verified in `0001_core_schema.sql` (+ V2 seed: 3 roles / 22 permissions) and M0/M1 audits:

| Table | Current responsibility | Better Auth RS equivalent | Remains necessary? | Compatibility mapping | Disposition | Evidence before retirement |
|---|---|---|---|---|---|---|
| `users` | Business identity: `id, email, password_hash, full_name, phone, is_active, email_verified_at, created_at, updated_at`; FK target of all commerce data | `user` (auth fields) | **Yes** — all business FKs target `users.id`; staff/roles attach here | `user.id == users.id`; `email` mirrored; `name` ↔ `full_name`; verification state ↔ `email_verified_at` | **Retained** (business side); `password_hash` column deprecated after cutover (moves to `account.password`) | Stable-window proof that no code path reads `users.password_hash`; hook parity tests |
| `staff` | Staff profile + employment linkage (`user_id` → users) | none | **Yes** | role assignment preserved via Pizzora RBAC | **Retained** | n/a |
| `roles` / `permissions` / `role_permissions` | Relational RBAC (CUSTOMER, KITCHEN_STAFF, OWNER; 22 permissions, V2 seed) | Admin plugin `user.role` field + `has-permission` (organization-scoped, not equivalent) | **Yes** — enforcement stays in Pizzora | Optional mirror of role into `user.role` for informational claims | **Retained** | n/a |
| `user_sessions` | Server-side session rows (custom JWT sessions) | `session` | Only during compatibility window | dual-verify window (§13) | **Deprecated candidate** after cutover + stability window | zero active sessions; error-rate proof after cutover |
| `refresh_tokens` | Custom refresh-token rotation/family revocation | `session` token + `/refresh-token` route | Only during compatibility window | Android switches to Better Auth RS refresh | **Deprecated candidate** | same as above |
| `email_verification_tokens` | Verification single-use tokens | `verification` | Only during transition | in-flight tokens honored until expiry or force re-verify | **Deprecated candidate** | zero unexpired rows |
| `password_reset_tokens` | Reset single-use tokens | `verification` (password-management flows) | Only during transition | in-flight tokens honored or invalidated by owner policy | **Deprecated candidate** | zero unexpired rows |
| `ws_tickets` | One-time hashed WS tickets (Redis + PG fallback) | **none** | **Yes** — no proven replacement documented | none; stays as-is | **Retained** | WebSocket authorization design review (M1 §8) |
| `audit_logs` (actor refs) | Audit trail referencing `users.id` | none | **Yes** | none | **Retained** | n/a |

**Never removed without owner authorization:** any row of `users`, `staff`, `user_sessions`, `refresh_tokens`, verification/reset tokens (protected-data disposition is UD-13). "Deprecated candidate" means *stop writing after cutover*; row deletion is a separate, later, owner-approved action.

## 9. Detailed entity field definitions

Verified field sets are in §4 (core), §7 (bundled plugin tables), and §8 (existing tables). Every field above is **VERIFIED** from the pinned source (`crates/core/src/entity.rs`, `crates/seaorm/src/schema.rs`, `crates/seaorm/src/store/entities/*.rs`, `crates/seaorm/src/organization_schema.rs`, `examples/axum_server.rs`). Items **not** verified from source and therefore marked **UNVERIFIED**:

- Exact column types the CLI emits for PostgreSQL fresh generation (native `UUID` vs `TEXT` for ids when `--generate-id uuid --database postgres`; the README confirms "native PostgreSQL UUIDs" — VERIFIED direction, exact DDL UNVERIFIED).
- Exact index definitions emitted by the CLI (beyond the documented unique email and unique rate-limit `key`).
- SeaORM crate version in the pinned lockfile.
- Cookie names/chunking parameters (cookies.mdx not fetched; signed-cookie + 400-day cap + chunking VERIFIED from README).

## 10. Primary/foreign keys, indexes, constraints

From verified source:

- All bundled entities use **`id` as a non-auto-increment primary key** (application-generated).
- `rate_limit.key` is **UNIQUE** (`#[sea_orm(unique)]`).
- CLI-generated fresh `user` schema: **email required + native UNIQUE constraint**.
- Session: `user_id` references the user entity (join executed by the store); recommend UNIQUE index on `session.token` (lookup key) and a `(user_id)` index — the framework executes session-by-user joins; exact emitted indexes UNVERIFIED → confirm from generated DDL during implementation.
- Account: recommend UNIQUE `(provider_id, account_id)` (upstream TS semantics; emission UNVERIFIED) and index `(user_id)`.
- Verification: recommend index `(identifier)` and `(expires_at)` for cleanup sweeps (emission UNVERIFIED).
- FK deletion behavior: application-owned entities default to **no cascades** (relations are explicit `Relation` enums, empty in bundled examples); deletion semantics are implemented by stores/hooks (`/delete-user` keeps user rows with `deleted` semantics via hooks; keep Pizzora `users.is_active` policy). Deletion behavior classification: **application-controlled** (VERIFIED that examples ship no cascade constraints).

## 11. Entity relationship diagram (Mermaid, verified fields)

```mermaid
erDiagram
    USER ||--o{ SESSION : "user_id"
    USER ||--o{ ACCOUNT : "user_id"
    USER ||--o{ VERIFICATION : "identifier (email)"
    USER ||--o{ TWO_FACTOR : "user_id (conditional)"
    USER ||--o{ PASSKEY : "user_id (conditional)"
    USER ||--o{ WALLET_ADDRESS : "user_id (conditional)"
    USER ||--o{ API_KEY : "reference_id (conditional)"

    USERS ||--|| USER : "user_identity_links (auth_user_id == users.id, 1:1)"
    USERS ||--o{ STAFF : "user_id"
    USERS ||--o{ USER_SESSIONS : "legacy (compatibility window)"
    USERS ||--o{ REFRESH_TOKENS : "legacy (compatibility window)"
    USERS ||--o{ ORDERS : "business FKs unchanged"

    USER {
        string id PK
        string name "nullable"
        string email "nullable-or-required, UNIQUE (CLI)"
        boolean email_verified
        string image "nullable"
        timestamptz created_at
        timestamptz updated_at
        string role "nullable, conditional (admin)"
    }
    SESSION {
        string id PK
        string token "credential"
        string user_id FK
        timestamptz expires_at
        timestamptz created_at
        timestamptz updated_at
        string ip_address "nullable"
        string user_agent "nullable"
        boolean active "row-presence"
    }
    ACCOUNT {
        string id PK
        string account_id
        string provider_id "credential | oauth"
        string user_id FK
        string access_token "nullable"
        string refresh_token "nullable"
        string id_token "nullable"
        timestamptz access_token_expires_at "nullable"
        timestamptz refresh_token_expires_at "nullable"
        string scope "nullable"
        string password "nullable, credential hash"
        timestamptz created_at
        timestamptz updated_at
    }
    VERIFICATION {
        string id PK
        string identifier
        string value
        timestamptz expires_at
        timestamptz created_at
        timestamptz updated_at
    }
    USERS {
        uuid id PK "business identity (unchanged)"
        string email "UNIQUE (business side)"
        string full_name
        boolean is_active
    }
    USER_IDENTITY_LINKS {
        uuid auth_user_id "UNIQUE -> user.id"
        uuid users_id "UNIQUE -> users.id"
        timestamptz created_at
        string linked_via
    }
```

Legacy tables are drawn for the compatibility window only; their rows are never migrated into Better Auth RS tables except `users.password_hash` → `account.password` (§13) and in-flight verification semantics (§13).

## 12. Proposed migration sequence (design only — **no executable migrations created**)

Naming proposal: continue the protected SQLx series for the auth DDL so Pizzora keeps **one migration runner** (the accepted design; introducing `sea-orm-migration` would add a second runner — rejected unless the owner prefers framework-aligned migrations; recorded as open question §19-Q4):

| Proposed migration | Contents (design) |
|---|---|
| `0012_auth_better_auth_core.sql` | CREATE `user`, `session`, `account`, `verification`, `user_identity_links` (+ indexes/UNIQUE per §10) |
| `0013_auth_seed_identity_links.sql` | Backfill: one `user` row per active `users` row (id = users.id, email, name, email_verified from `email_verified_at IS NOT NULL`), one `account` row (`provider_id='credential'`, `password = users.password_hash`), one `user_identity_links` row per pair |
| `0014_auth_backfill_verification_state.sql` | (optional) synthesize `verification` rows for unexpired legacy email-verification/reset tokens, or invalidate them per owner policy |
| later `0015+` | plugin tables (`two_factor`, `jwks`, `apikey`, `passkeys`, `rate_limit`, `device_code`, `wallet_address`) only when a plugin is enabled |

- **Creation order:** `user` → `account` → `session` → `verification` → `user_identity_links` (FK dependencies: account/session reference user).
- **Existing user identity mapping:** §5 (shared UUID backfill; uniqueness asserted by the migration with a pre-check that rejects duplicate emails across `users`).
- **Password hash compatibility:** hashes are **copied verbatim** into `account.password` — no re-hash, no forced resets (§13 proves verification compatibility first).
- **Session/refresh transition:** existing `user_sessions`/`refresh_tokens` rows are **not** migrated into `session`; they remain valid only for the legacy verifier during the signed compatibility window (§13), then expire naturally (max access-token TTL bounds the window). Android handles 401 → re-login.
- **OAuth/provider records:** none exist today; future OAuth accounts are created natively in `account`.
- **Rollback:** migrations are additive; rollback = drop the new tables (no legacy data modified) — the only shared mutation is the backfill copy, which is non-destructive. Compatibility window rollback = re-enable the legacy verifier.
- **Data preservation:** no deletion of any legacy row during this sequence; retirement (dropping tables) is a separate owner-approved step after the §8 evidence conditions hold.
- **Compatibility window:** owner-signed duration; recommendation: legacy verifier accepted read-only until all legacy sessions expire (bounded by the old access-token TTL), then removed. `SessionConfig.bearer = true` must be enabled from day one for Android.

## 13. Password, JWT and session architecture review (replacement mapping + compatibility)

| Existing Pizzora implementation | Proposed Better Auth RS responsibility | Verified behavior |
|---|---|---|
| Custom JWT signing (`jwt.rs:85`, HS256, issuer `pizzora-api`) | Better Auth RS session tokens (signed cookies by default; `SessionConfig.bearer` for Authorization-header auth) + optional JWT plugin (5 upstream algorithms, JWK, asymmetric cookie caches) | VERIFIED: sessions use signed cookies; bearer is an explicit config; JWT plugin algorithms/routes documented. **Issuer/audience/claim parity with the current Pizzora JWT is NOT established** — Android/Better Auth RS session contract replaces it (§15) |
| Custom JWT validation (`jwt.rs:97` strict exp/issuer) | Better Auth RS session resolution (`require_native_session`, `CurrentSession` extractor) + JWT plugin "server-only verification" | VERIFIED capability exists; remote JWKS verification is **application-implemented** (documented boundary) |
| Custom Argon2id hashing (`pizzora-auth/src/password.rs`, explicit params) | `PasswordHasher` trait override in the email-password/password-management plugin config | VERIFIED: trait is pluggable (`hash/verify/verify_native`); default is **scrypt** (N=2¹⁴, r=16, p=1, 16-byte hex salt, `hex(salt):hex(key)` format, NFKC-normalized); `Argon2PasswordHasher` (Argon2 default params, PHC strings) ships for older better-auth-rs hashes. **Existing Pizzora Argon2id hashes require a prefix-dispatching custom hasher replicating pizzora-auth's exact parameters — proof required before cutover (§13.1)** |
| Refresh-token rotation + reuse revocation (`refresh_tokens`) | Better Auth RS session lifecycle: signed session token, `expires_at`, `/refresh-token`, `revoke-session(s)`, row-presence `active` flag | VERIFIED routes/fields; **reuse-detection semantics are NOT equivalent to the custom family-revocation design — UNVERIFIED/needs implementation proof** |
| Custom login/register | `EmailPasswordPlugin` (`/sign-up/email`, `/sign-in/email`) | VERIFIED routes; signup flag `enable_signup(true)` |
| Session management | `SessionManagementPlugin` (`/get-session`, `/list-sessions`, `/revoke-*`, bearer config) | VERIFIED routes |
| Email verification tokens | `EmailVerificationPlugin` (`/send-verification-email`, `/verify-email`) + `verification` table; delivery via application `EmailProvider` | VERIFIED; delivery is app-implemented (Ktor SMTP provider logic can be ported) |
| Password reset tokens | `PasswordManagementPlugin` (`/request-password-reset`, `/reset-password/:token`) + `revoke_sessions_on_password_reset` | VERIFIED |
| Logout | `/sign-out` (session revocation) | VERIFIED |
| WS one-time tickets | **No equivalent — retained** (Pizzora `ws_tickets` + Redis) | AUDIT |

### 13.1 Password compatibility (required proofs — not executed here)

1. **Format proof:** generate a Pizzora Argon2id hash (pizzora-auth `password.rs` params) and verify it through a Better Auth RS custom `PasswordHasher` that wraps the same parameters. Pizzora's Argon2id uses explicit parameters (not `Argon2::default()`), so the hasher must replicate them exactly; Better Auth RS's built-in `Argon2PasswordHasher` (`Argon2::default()`) verifies only PHC strings whose embedded params match its defaults — **verification of Pizzora hashes through the built-in hasher is expected to work only if the embedded PHC parameters are self-describing** (PHC strings carry params; `Argon2::default().verify_password` honors the hash's embedded params — VERIFIED from the argon2 crate usage; confirm during implementation with a unit proof).
2. **NFKC difference:** Better Auth RS NFKC-normalizes passwords before hashing/verification (VERIFIED); pizzora-auth does not. For ASCII passwords this is a no-op; for non-ASCII passwords verification could diverge. Mitigation: the custom hasher must **not** apply NFKC when verifying legacy hashes (replicate pizzora-auth byte behavior), and may apply NFKC for new hashes only if the owner accepts the asymmetry.
3. **Re-hash-on-login option:** after successful legacy verification, optionally re-hash to Better Auth RS scrypt and update `account.password` (lazy upgrade; no forced resets). Owner decision.
4. **Backfill safety:** hashes are copied verbatim (`0013`); no transformation.

### 13.2 JWT/session compatibility (open items)

- The Android client currently consumes `{access_token, refresh_token}` from Pizzora's custom endpoints; Better Auth RS sessions return **signed cookies** (web) or bearer session tokens when `SessionConfig.bearer = true`. The exact bearer response shape and refresh endpoint semantics must be pinned from `compat-tests` + source during implementation (UNVERIFIED).
- Role claims: the current JWT embeds `role`; Better Auth RS sessions embed the user record. Pizzora authorization must resolve the role from `users`/`staff`/`role_permissions` server-side per request (or from the mirrored `user.role` field) — **authorization must not trust an unverified claim source** (§8 of the schema doc).

## 14. RBAC integration (authorization stays in Pizzora)

- **Identity authentication** = Better Auth RS (who you are; session validity).
- **Business authorization** = Pizzora relational RBAC (what you may do): `roles/permissions/role_permissions` + route-level checks (`require_permission`, `AuthorizationService`).
- Mapping: `session.user_id` → `user_identity_links.users_id` → `staff`/`users` → role → permissions. Implemented as a Pizzora extractor/middleware step after session resolution; cached per-request, never persisted as an authorization decision.
- `Admin` plugin (user role/ban/impersonate fields) is **deferred**: enabling it adds `role/banned/ban_reason/ban_expires` columns and admin routes; Pizzora's OWNER role already covers administration. Owner decision if wanted later.
- **Prevention rules preserved:** cross-user access checks (IDOR guards) and permission checks stay in Pizzora handlers; authentication never auto-grants business permissions; owner bootstrap maps to the seeded OWNER role via the creation hook (staff row + role assignment).
- WebSocket authorization: unchanged (`ws_tickets` single-use flow) until a proven replacement exists.

## 15. Android integration plan (design; no source changes)

| Concern | Current | Proposed under Better Auth RS |
|---|---|---|
| Token storage | Keystore AES-GCM (`TokenManager.kt:46,121`) | Unchanged mechanism; stores the Better Auth RS bearer session token (+ metadata) instead of `access_token/refresh_token` pair — exact response shape pinned during implementation (UNVERIFIED) |
| Refresh | single-flight `/auth/refresh` mutex | Better Auth RS `/refresh-token` (bearer mode) with the same single-flight guard; on 401/expiry → re-login |
| Logout | `/auth/logout` | `/auth/sign-out` (revokes session) + local wipe |
| Registration/login | custom `/auth/register`, `/auth/login` | `/auth/sign-up/email`, `/auth/sign-in/email` (Better Auth RS payload contract) |
| Email verification | `/auth/verify-email`, `/auth/resend-verification` | `/auth/verify-email` (verification callback), `/auth/send-verification-email` |
| Password recovery | `/auth/forgot-password`, `/auth/reset-password` | `/auth/request-password-reset`, `/auth/reset-password/:token` (or `/auth/reset-password`) |
| Error handling | nested `ApiErrorEnvelope` | Better Auth RS upstream-compatible error bodies (`better-auth@1.7.6` format) — Android parser adapts; envelope divergence recorded |
| Cookies vs Bearer | bearer | `SessionConfig.bearer = true` (Android uses Authorization header; cookies remain for web) |
| Session expiry | 401 → refresh or login | session `expires_at` + `active` flag semantics; re-login on expiry |

**Preserved:** Keystore storage, no token logging, HTTPS-only (`TransportSecurityPolicy`), session-transition clearing, single-flight refresh.

## 16. Rollback and data preservation

- All auth-schema migrations are additive; legacy tables and rows are never modified except the non-destructive backfill copies.
- Rollback = re-point Android + API to the legacy auth endpoints and re-enable the legacy verifier for the signed compatibility window; the Better Auth RS tables can remain (dormant) or be dropped by a later owner-approved migration.
- No identity/session/provider data deletion at any step of M4 planning or implementation; retirement of legacy tables requires the §8 evidence conditions + explicit owner approval (UD-13).

## 17. Open technical questions (recorded, not invented)

1. **Q-M4-1:** Exact `sea-orm` version in the pinned `Cargo.lock` (feature name `seaorm2` implies the 2.x line) — read during implementation. *(UNVERIFIED)*
2. **Q-M4-2:** Does the framework normalize email case/whitespace on sign-up/sign-in? (affects the `users.email` mirror invariant). *(UNVERIFIED)*
3. **Q-M4-3:** Exact bearer-mode response shape for Android (`/get-session` payload, token header semantics, refresh semantics). *(UNVERIFIED — pin from `compat-tests/rust-server` during implementation)*
4. **Q-M4-4:** Session-reuse detection semantics vs the custom refresh-token family revocation. *(UNVERIFIED)*
5. **Q-M4-5:** Does `Argon2::default().verify_password` verify Pizzora's Argon2id PHC hashes (embedded-parameter verification)? Plus the NFKC divergence for non-ASCII passwords. *(verification proof required)*
6. **Q-M4-6:** CLI-generated PostgreSQL DDL for `--generate-id uuid --database postgres` (native UUID vs TEXT ids) and emitted indexes. *(UNVERIFIED)*
7. **Q-M4-7:** Email-transport decision (OD-15) — Better Auth RS `EmailProvider` trait is app-implemented; port the Ktor SMTP provider logic or keep synchronous SMTP outside the framework. *(owner decision)*
8. **Q-M4-8:** ICann/ICU build requirement (ICU 78.3) impact on the Pizzora Docker image (`infra/Dockerfile.rust`). *(build-engineering decision)*
9. **Q-M4-9:** Whether `upstream-alignment-backlog.md` gaps affect Pizzora's required flows. *(review during implementation)*
10. **Q-M4-10:** Password-strength policy mapping (`PasswordConfig.require_*`) vs current Pizzora rules. *(owner decision)*

## 18. Acceptance criteria for the future implementation task

1. Pinned `better-auth-rs` dependency (rev-locked) compiles into `pizzora-api` (or a new `pizzora-auth-ba` module inside the accepted 8-crate layout) with `axum` + `seaorm2` + `rustls`.
2. Auth tables created by a reviewed migration (`0012`-series) matching this document; `0001`–`0011` untouched; migrator invariants (51 tables/25 indexes) extended per the approved design.
3. Identity mapping proven: registration/seed/OAuth create exactly one `user` row + one `users` row + one link row, with shared UUID and identical email (transactional, integration-tested).
4. Password compatibility proven by unit proof (§13.1) before any cutover; no forced resets.
5. All 9 auth route responsibilities served through Better Auth RS with integration tests on the disposable PG instance (valid/invalid tokens, expiry, issuer, rotation, replay, revocation, login/register/verify/reset/logout, RBAC, WS tickets unchanged).
6. Android contract changes implemented and covered by unit/Robolectric tests (token storage, refresh, logout, expiry).
7. Single-issuer invariant testable at all times; compatibility window (if any) signed by the owner.
8. Security review completed against §6; no secret values committed.
9. Full CI green on the M4 implementation PR; no unrelated changes.

## 19. Explicitly unresolved owner decisions

| ID | Decision |
|---|---|
| UD-09 (superseded by this record) | **RESOLVED-AS-RECORDED:** Better Auth RS selected as the single authentication authority (owner, 2026-12-03) — subject to the alpha-risk acceptance in §3 |
| Q-M4-A | Accept the `v1.0.0-alpha.5` pin (alpha-stability risk) vs wait for beta/stable |
| Q-M4-B | Table-name convention: CLI-generated upstream-native names vs bundled plural names |
| Q-M4-C | Migration runner for auth DDL: SQLx (recommended) vs sea-orm-migration |
| Q-M4-D | Password compatibility strategy: custom hasher (keep Argon2id) + optional lazy scrypt upgrade |
| Q-M4-E | Admin plugin enablement (adds user columns + admin routes) |
| Q-M4-F | TwoFactor/Passkey/Username/PhoneNumber plugin enablement (deferred by default) |
| Q-M4-G | OD-15 email transport port (SMTP provider inside `EmailProvider` trait) |
| Q-M4-H | Compatibility-window duration for legacy sessions and in-flight verification/reset tokens |
| Q-M4-I | Password-strength policy (`PasswordConfig.require_*`) parity with current rules |
| Q-M4-J | Rate-limit storage selection (memory/database/redis) for auth endpoints |
