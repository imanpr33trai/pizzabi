# PIZZORA — M4 Authentication Schema: Existing Implementation (Verified) & Hardening Proposals

| Field | Value |
|---|---|
| Document type | **Verified existing-schema documentation + clearly separated (unexecuted) hardening proposals** — planning only; no migrations created, no database operations |
| Date | 2026-12-03 (revision 4 — supersedes revisions 1–3) |
| Branch | `rust-m4-auth` |
| Architecture | **Pizzora custom authentication (retained)** — Argon2id + custom HS256 JWT + custom sessions/refresh rotation + relational RBAC + WS tickets; **SQLx** is the database layer; **PostgreSQL** |
| Supersedes | Revisions 1–3 (Better Auth RS + SeaORM target schema; RustAuth + SQLx target schema) — **withdrawn as targets**; retained as historical research only |
| Verified against | `rust/crates/pizzora-db/migrations/0001_core_schema.sql` (+ `0004`–`0011`), V2 seed, and the Rust/Kotlin authentication sources at `0b0190c4`/`b51c42e` |
| Status | **PLANNING ONLY — owner review required; the "Proposed" items in §9 are unexecuted and require an owner-approved implementation task** |

> **Framework boundary note:** Better Auth RS (revision 2) and RustAuth/SeaORM (revision 3) were explored alternatives and are **not part of the active architecture**. The owner is independently developing a RustAuth-based, SeaORM-using framework as a **separate project** — a possible future integration candidate only (plan §11). Pizzora's schema below is the authoritative authentication schema.

---

## 1. Purpose and scope

Document the **existing** Pizzora authentication database schema — every table, column, constraint, index and relationship **verified against the SQLx migrations** — plus the identity model, the Ktor/Rust consumers, and clearly separated **future hardening proposals** (unexecuted). Companion to `docs/RUST_PORT_M4_AUTH_PLAN.md` (M4.0–M4.9 hardening roadmap).

Everything in §3–§7 is verified against `rust/crates/pizzora-db/migrations/0001_core_schema.sql` at HEAD unless explicitly marked otherwise. Nothing in this document was executed against a database.

## 2. Ownership principles

| Owner | Tables | Notes |
|---|---|---|
| **Pizzora custom authentication (Rust + Ktor parity)** | `users` (identity + credential), `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, `ws_tickets` | Single identity table: `users`. No second identity table exists or is proposed (the revision-1 `user_identity_links` and revision-2/3 external-framework tables are **withdrawn**) |
| **Pizzora business domain (SQLx)** | `orders*`, `carts*`, catalog/products/categories/crusts/toppings, `inventory*`, `payments*`/`refunds`, `coupons*`, delivery zones/slots, `restaurant_settings`, `audit_logs`, `outbox_events`, `notification*`, `staff`, `roles`/`permissions`/`role_permissions` | `staff` + roles/permissions are **authorization** structures (preserved per owner decision D-7); they are not authentication identity |
| **Migration owner** | The existing SQLx migrator (`pizzora-db/src/migrator.rs`, advisory lock `884210001`, history `_sqlx_migrations`, Flyway V1–V3 adoption) | `0001`–`0011` applied and protected; any hardening DDL would be a new `0012_*` migration (**proposal only**, §9) |

There is **one** identity table (`users`), **one** ORM (SQLx), **one** migration history — matching the owner's active decisions.

## 3. `users` — the single user identity table (VERIFIED)

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    email_verified_at TIMESTAMPTZ NULL,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

| Column | Type | Role | Consumer |
|---|---|---|---|
| `id` | UUID PK | **Canonical user identifier** — all business FKs target it | Both backends; Android receives it as `user.id` |
| `email` | TEXT NOT NULL UNIQUE | Login identifier | Both backends |
| `email_verified_at` | TIMESTAMPTZ NULL | Verification state (NULL = unverified); **blocks refresh while NULL** (VERIFIED, `service.rs:583-585`) | Both backends |
| `password_hash` | TEXT NOT NULL | **Argon2id PHC** (m=65536 KiB, t=3, p=1, 32-byte — VERIFIED `pizzora-auth/src/password.rs:11-14`; Ktor verifies PHC strings with embedded params, `PasswordHasher.kt:55-95`) | Both backends; **target: moves to `accounts`-equivalent ownership is NOT planned — it stays here** |
| `full_name` / `phone` | TEXT NOT NULL | Profile | Both backends; Android profile |
| `is_active` | BOOLEAN | Business deactivation (blocks refresh when false — VERIFIED) | Both backends |
| `created_at` / `updated_at` | TIMESTAMPTZ | Timestamps | — |

**Identity model rule (owner decision):** `users` remains the single identity table. The revision-2/3 proposals (Better Auth RS `user` table, RustAuth adoption, `user_identity_links`) are **withdrawn** — no second identity table, no link table, no synchronization.

## 4. Authentication tables (VERIFIED from `0001_core_schema.sql`)

### 4.1 `user_sessions`

| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | `sid` claim target |
| `user_id` | UUID NOT NULL, FK → `users(id)` ON DELETE CASCADE | |
| `device_name` | TEXT NOT NULL | |
| `ip_address` | TEXT NULL | |
| `revoked_at` | TIMESTAMPTZ NULL | Revocation flag (logout/admin) |
| `created_at` / `last_seen_at` | TIMESTAMPTZ NOT NULL | |
| Index | `(user_id, revoked_at)` | Session listing + validity checks |

### 4.2 `refresh_tokens` — rotation and reuse detection (VERIFIED)

| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | |
| `session_id` | UUID NOT NULL, FK → `user_sessions(id)` ON DELETE CASCADE | Session binding |
| `family_id` | UUID NOT NULL (+ index) | Rotation family |
| `token_hash` | TEXT NOT NULL **UNIQUE** | SHA-256 of the presented token (VERIFIED `service.rs:514`) |
| `expires_at` | TIMESTAMPTZ NOT NULL (+ index) | |
| `rotated_at` | TIMESTAMPTZ NULL | Set on rotation; **set ⇒ presented token is reused** |
| `revoked_at` | TIMESTAMPTZ NULL | Explicit revocation |
| `created_at` | TIMESTAMPTZ | |

**Verified lifecycle** (`service.rs:505-660`): lookup by hash with `FOR UPDATE OF rt, us` in one transaction → reuse (`rotated_at`/`revoked_at` set) ⇒ revoke whole `family_id` + session; revoked-session/inactive/**unverified** ⇒ rejected; expired ⇒ rejected; else rotate + issue new family token. Race-safe by row locking.

### 4.3 `email_verification_tokens` / `password_reset_tokens` (VERIFIED, identical shape)

| Column | Type | Notes |
|---|---|---|
| `id` | UUID PK | |
| `user_id` | UUID NOT NULL, FK → `users(id)` CASCADE | |
| `token_hash` | TEXT NOT NULL UNIQUE | One-time consumption via `used_at` |
| `expires_at` | TIMESTAMPTZ NOT NULL | |
| `used_at` | TIMESTAMPTZ NULL | |
| `created_at` | TIMESTAMPTZ NOT NULL | |

### 4.4 `ws_tickets` (VERIFIED)

| Column | Type | Notes |
|---|---|---|
| `ticket_hash` | TEXT **PK** | Single-use by construction (hash lookup consumption, `ws_ticket.rs:48-57`) |
| `user_id` | UUID NOT NULL, FK → `users(id)` CASCADE | |
| `role_code` | TEXT NOT NULL, **CHECK** `IN ('CUSTOMER','KITCHEN_STAFF','OWNER')` | |
| `session_id` | UUID NOT NULL, FK → `user_sessions(id)` CASCADE | Session binding |
| `expires_at` | TIMESTAMPTZ NOT NULL | |
| `consumed_at` | TIMESTAMPTZ NULL | |
| Index | `(expires_at) WHERE consumed_at IS NULL` | Partial index |

## 5. RBAC tables (VERIFIED — preserved authorization model)

| Table | Columns (verified) | Purpose |
|---|---|---|
| `roles` | seeded 3 roles: CUSTOMER, KITCHEN_STAFF, OWNER | Role semantics preserved (owner decision D-7) |
| `permissions` | 22 seeded permissions | Relational permission model |
| `role_permissions` | role ↔ permission joins | Evaluation via `AuthorizationService.get_permissions(role)` (ephemeral cache) |
| `staff` | `user_id` PK/FK→users CASCADE, `role_id` FK→roles, `employee_code` UNIQUE, `is_active`, `created_by` FK→users, `created_at` | Staff membership + authorization anchor; refresh re-resolves the role from `staff`/`roles` (VERIFIED `service.rs:556-570`) |

Better Auth RS-style admin/organization models are **not present and not planned** (owner decision D-7/D-10).

## 6. User foreign-key inventory (VERIFIED — 19 references, 16 tables, all in `0001`)

`staff.user_id` (PK/FK CASCADE) · `staff.created_by` · `user_sessions.user_id` (CASCADE) · `email_verification_tokens.user_id` (CASCADE) · `password_reset_tokens.user_id` (CASCADE) · `ws_tickets.user_id` (CASCADE) · `addresses.user_id` (CASCADE) · `product_images.uploaded_by` · `carts.user_id` (UNIQUE, CASCADE) · `orders.customer_id` · `order_status_history.changed_by` · `inventory_ledger.actor_user_id` · `coupon_reservations.user_id` · `coupon_redemptions.user_id` · `payment_attempts.collected_by_user_id` · `refunds.initiated_by` · `notification_inbox.user_id` (CASCADE) · `notification_preferences.user_id` (CASCADE) · `audit_logs.actor_user_id`.

**All remain targeting `users(id)`** — the identity table is preserved, so no FK conversion exists in M4.

## 7. Entity relationship diagram (existing auth schema — Mermaid)

```mermaid
erDiagram
    USERS ||--o{ USER_SESSIONS : "user_id (CASCADE)"
    USERS ||--o{ REFRESH_TOKENS : "via user_sessions (CASCADE)"
    USERS ||--o{ EMAIL_VERIFICATION_TOKENS : "user_id (CASCADE)"
    USERS ||--o{ PASSWORD_RESET_TOKENS : "user_id (CASCADE)"
    USERS ||--o{ WS_TICKETS : "user_id (CASCADE)"
    USERS ||--o{ ADDRESSES : "user_id (CASCADE)"
    USERS ||--o{ CARTS : "user_id (CASCADE, UNIQUE)"
    USERS ||--o{ ORDERS : "customer_id"
    USERS ||--o{ NOTIFICATION_INBOX : "user_id (CASCADE)"
    USERS ||--o{ NOTIFICATION_PREFERENCES : "user_id (CASCADE)"
    USERS ||--o{ STAFF : "user_id (PK/FK, CASCADE)"
    ROLES ||--o{ STAFF : "role_id"
    ROLES ||--o{ ROLE_PERMISSIONS : "role_id"
    PERMISSIONS ||--o{ ROLE_PERMISSIONS : "permission_id"
    USER_SESSIONS ||--o{ WS_TICKETS : "session_id (CASCADE)"
    USER_SESSIONS ||--o{ REFRESH_TOKENS : "session_id (CASCADE), family_id rotation"

    USERS {
        uuid id PK
        string email "NOT NULL UNIQUE"
        timestamptz email_verified_at "NULL = unverified"
        string password_hash "Argon2id PHC (m=65536,t=3,p=1,32B)"
        string full_name
        string phone
        boolean is_active
        timestamptz created_at
        timestamptz updated_at
    }
    USER_SESSIONS {
        uuid id PK
        uuid user_id FK
        string device_name
        string ip_address "nullable"
        timestamptz revoked_at "nullable = active"
        timestamptz last_seen_at
    }
    REFRESH_TOKENS {
        uuid id PK
        uuid session_id FK
        uuid family_id "rotation family"
        string token_hash "UNIQUE, SHA-256"
        timestamptz expires_at
        timestamptz rotated_at "nullable - reuse marker"
        timestamptz revoked_at "nullable"
    }
    WS_TICKETS {
        string ticket_hash PK "single-use"
        uuid user_id FK
        string role_code "CHECK constraint"
        uuid session_id FK
        timestamptz expires_at
        timestamptz consumed_at "nullable"
    }
```

## 8. Authentication request flow (Mermaid — Rust path; Ktor parity per §5 of the plan)

```mermaid
sequenceDiagram
    participant AN as Android
    participant API as Axum API (RustAuth-free custom)
    participant DB as PostgreSQL
    AN->>API: POST /api/v1/auth/login {email, password}
    API->>DB: SELECT user (Argon2id verify, PHC)
    API->>DB: INSERT user_sessions + refresh_tokens (family)
    API-->>AN: {access_token (HS256), refresh_token, expires_in, user}
    AN->>API: GET /api/v1/... Authorization: Bearer <JWT>
    API->>API: verify (HS256, iss, exp, sub/sid/role/jti; leeway=0)
    API->>DB: permission check (RBAC cache)
    API-->>AN: response
    AN->>API: POST /api/v1/auth/refresh {refresh_token}
    API->>DB: SELECT refresh_tokens FOR UPDATE (hash)
    alt reused/revoked token
        API->>DB: revoke family + session
        API-->>AN: 401 (re-login required)
    else valid
        API->>DB: rotate (rotated_at) + INSERT new family token
        API-->>AN: new token pair
    end
```

## 9. Existing schema vs proposed hardening changes (clearly separated)

**Existing (verified, unchanged by M4 planning):** everything in §3–§8.

**Proposed hardening changes (UNEXECUTED proposals — each requires an owner-approved implementation task; none is a schema *requirement* for the current code):**

| # | Proposal | Type | Rationale | Status |
|---|---|---|---|---|
| P-1 | Retention/cleanup job for expired `refresh_tokens` / verification / reset / WS-ticket rows | Operational (no DDL; indexes already exist) | G-7 (plan §1.3) | Proposed |
| P-2 | Partial index on `refresh_tokens (family_id) WHERE revoked_at IS NULL` | Optional DDL (`0012_*` via the existing SQLx migrator) | Speeds family-revocation scans | Proposed |
| P-3 | Rehash-on-login (code-level; **no schema change** — PHC is self-describing) | Code-level | G-4 | Proposed |
| P-4 | JWT `aud` claim / clock-skew leeway | Code-level (breaking for clients — needs the documented compatibility plan) | G-3 | Proposed, default = keep as-is |
| P-5 | Enumeration-hardening response alignment (code-level) | Code-level | G-6 | Proposed |

**No RustAuth, Better Auth RS, or SeaORM structures are proposed.** The revision-3 RustAuth tables (`users`-reshape, `sessions`, `accounts`, `verifications`, `migrations/rustauth` directory) are **withdrawn**.

## 10. Migration ownership and protections (VERIFIED)

- Runner: `pizzora-db/src/migrator.rs` — advisory lock `884210001`, `_sqlx_migrations` history, Flyway V1–V3 byte-identity + adoption, applied versions `0001`–`0011` (51 tables / 25 indexes — M2-verified).
- **Future hardening DDL** (if P-2 is approved) would be `0012_*` through the same runner — designed, reviewed, and executed only in the owner-approved implementation task.
- **No migration was created, executed, or modified in this task.** The legacy SQLx migration files are protected.

## 11. Integrity verification queries (expected invariants — none executed)

| # | Invariant | Query sketch |
|---|---|---|
| V1 | Every session has a user | `user_sessions` left-anti-join `users` → 0 rows |
| V2 | Every refresh token has a session | `refresh_tokens` anti-join `user_sessions` → 0 |
| V3 | Families are single-lineage | no `refresh_tokens` rows with `rotated_at IS NULL` count > 1 per `family_id` |
| V4 | Tokens are hashed at rest | no plaintext tokens in `token_hash` (format check) |
| V5 | WS tickets reference valid sessions | `ws_tickets` anti-join `user_sessions` → 0 |
| V6 | RBAC seed intact | 3 roles / 22 permissions / role_permissions join count stable |
| V7 | Verification/reset single-use | no token consumed twice (`used_at` set once) |
| V8 | Orphan sweep | all 19 user FKs resolve (V-series, schema doc of rev 3 retained as query templates) |

## 12. Android and Ktor compatibility (VERIFIED contract surface)

- Android: `POST /api/v1/auth/{register,verify-email,resend-verification,login,refresh,forgot-password,reset-password,logout,ws-ticket}` with the nested error envelope; Keystore AES-GCM storage; single-flight refresh (`PizzoraApiClient.kt:181-216`); session-transition clearing. **Unchanged by M4 planning.**
- Ktor: the identical auth route surface (frozen parity source, UD-08). Verified shared behaviors: Argon2id PHC cross-verification, shared session/refresh tables, identical claim family. Verified divergence: email delivery transport (§ plan G-1).

## 13. Future integration boundary — independent RustAuth-based framework (deferred)

Unchanged from the plan §11: the owner's independently developed RustAuth-based, SeaORM-using framework is a **separate project** and a possible **future** integration candidate. Pizzora adopts **no** dependency on it, on `rustauth*` crates, or on SeaORM. The 13 acceptance criteria (plan §11) must all pass before any integration decision; the existing custom authentication remains authoritative until then.

## 14. Open questions

| ID | Question | Where |
|---|---|---|
| Q1 | `sid`-vs-`user_sessions.revoked_at` enforcement on every protected route (locate + close gaps) | M4.1 implementation |
| Q2 | Enumeration posture (response-shape diff Rust vs Ktor) | M4.4 tests |
| Q3 | Auth-route rate-limit coverage verification | M4.4 tests |
| Q4 | WS ticket consumption vs session-revocation check | M4.7 implementation |
| Q5 | Expired-token retention job | Owner decision (P-1) |
| Q6 | Argon2 parameter changes | Owner decision (P-3 context) |

## 15. Historical note (superseded — retained for traceability)

Revision 1 (Path A/B), revision 2 (Better Auth RS + SeaORM: `user/session/account/verification` target tables, `user_identity_links`), and revision 3 (RustAuth + SQLx: RustAuth `users`-shape conversion, `migrations/rustauth`) are **superseded**. Their verified Pizzora-side facts (user FK inventory, legacy table definitions, Argon2id parameters, JWT validation semantics) carry forward into this revision; their external-framework target schemas are withdrawn. The pinned upstream research (Better Auth RS `v1.0.0-alpha.5` @ `23c89f4e…`; RustAuth 0.3.0 / workspace 0.3.2) remains available in git history for the owner's separate framework project.