# PIZZORA — M4 Authentication & Authorization: Revised Architecture Plan (Better Auth RS + SeaORM-only)

| Field | Value |
|---|---|
| Phase | **M4 — authentication and authorization** |
| Date | 2026-12-03 (revision 2 — supersedes revision 1) |
| Branch | `rust-m4-auth` @ base `0b0190c407e02efbc29621b694cece9fea6f9ce3` (= merged tip of `ui-ux-changes`, including M3 PR #43 and CI-repair PR #44) |
| Deliverables | Revised architecture plan (this document) + authoritative schema/migration design (`docs/RUST_PORT_M4_AUTH_SCHEMA.md`) |
| Status | **PLANNING ONLY — owner review required before implementation; no code, dependency, migration, or database change made** |
| Supersedes | Revision 1 of this plan (Path A/B framing, SeaORM-auth-only split, `users`-retention + `user_identity_links` design, SQLx-preserving migration runner) — superseded sections are retained only where marked historical |

---

## 0. Owner decision record (authoritative; supersedes all conflicting prior decisions)

| # | Decision (owner, 2026-12-03) |
|---|---|
| D-1 | **`better-auth-rs` is the sole authentication framework** — it owns authentication, identity, password hashing, sessions and related functionality. The existing custom authentication implementation is **not** retained as a parallel or fallback authority. |
| D-2 | **SeaORM is the only ORM** in the Rust backend target architecture. SQLx is **removed from the planned architecture entirely**; no SQLx/SeaORM split. SeaORM handles authentication **and all application/business** database access. |
| D-3 | **Better Auth's canonical `user` table is the single user identity table.** No separate application `users` table, no `user_identity_links`, no duplicate user records, no identity synchronization. |
| D-4 | **Better Auth RS's configured password-hashing mechanism is authoritative.** The custom Pizzora Argon2id implementation is not a second password authority. Existing-hash handling must be proven (no silent lockouts) — §5. |
| D-5 | **Existing custom authentication implementations are scheduled for retirement** (§4 retirement matrix) — after a successful, compatibility-proven migration. |
| D-6 | **The existing PostgreSQL database and all business data are preserved.** The migration system is **redesigned and recreated** (new coherent SeaORM migration history); recreating migration files does **not** mean dropping or resetting the database. |
| D-7 | **Application RBAC concepts are preserved** (CUSTOMER/KITCHEN_STAFF/OWNER, permissions, staff) and integrated with Better Auth RS; authentication never auto-grants business permissions. |
| D-8 | **Android adapts to the Better Auth RS contract** (Keystore storage, single-flight refresh, HTTPS-only preserved). |
| D-9 | **Current task scope: documentation only.** No implementation, dependencies, migrations, or database operations. |

Historical context (superseded): revision 1 evaluated Path A (external TypeScript Better Auth deployment — infeasible without an owner-supplied contract) and Path B (ratified custom auth) before the owner selected the **native Rust implementation with SeaORM**. The revision-1 designs for a `users`-retention bridge, `user_identity_links`, and an SQLx/SeaORM persistence split are **withdrawn**.

---

## 1. Current-state authentication audit (verified at `0b0190c4`; unchanged by M2/M3)

| # | Responsibility | Ktor (Kotlin) | Rust (`pizzora-auth`) | Parity |
|---|---|---|---|---|
| 1 | Registration / email verification / resend | `AuthService.kt:40/101/142` — sync SMTP | `service.rs:121/236/287` — sealed outbox | Divergent transport; wire contract preserved |
| 2 | Login | `:183` | `service.rs:375` | Aligned |
| 3 | Refresh rotation + reuse revocation | `:304` | `service.rs:505` | Aligned |
| 4 | Logout | `:454` | `service.rs:666` | Aligned |
| 5 | Password recovery | `:472/507` | `service.rs:687/771` | Aligned |
| 6 | JWT (HS256, sub/sid/role/jti/iat/exp) | `JwtTokenProvider.kt` | `jwt.rs:85/97` | Aligned |
| 7 | Argon2id hashing | Ktor Argon2id | `password.rs` — **Argon2id, v0x13, m=65,536 KiB, t=3, p=1, 32-byte hash, PHC string** | Aligned params |
| 8 | WS one-time tickets | `WsTicketService.kt` | `ws_ticket.rs` | Aligned |
| 9 | RBAC (CUSTOMER/KITCHEN_STAFF/OWNER) | `AuthorizationService.kt` | `rbac.rs` | Aligned |
| 10 | Owner bootstrap | `BootstrapOwner.kt` | `bootstrap.rs` | Aligned |
| 11 | Email delivery | `SmtpEmailDeliveryProvider` (sync) | `email.rs` + outbox (queued) | Divergent |
| 12 | Android | `TokenManager.kt:121` (Keystore AES-GCM), single-flight refresh (`PizzoraApiClient.kt:181`) | — | Matches the custom contract |

Legacy identity schema (SQLx `0001`): `users` (id/email/email_verified_at/password_hash/full_name/phone/is_active/timestamps), `staff` (user_id PK/FK, role_id, employee_code), `roles`/`permissions`/`role_permissions` (3 roles/22 permissions), `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, `ws_tickets`. **19 user FKs across 16 business/identity tables** (verified scan): staff ×2, user_sessions, email_verification_tokens, password_reset_tokens, ws_tickets, addresses, product_images, carts, orders.customer_id, order_status_history, inventory_ledger, coupon_reservations, coupon_redemptions, payment_attempts, refunds, notification_inbox, notification_preferences, audit_logs.

## 2. Target architecture (Better Auth RS + SeaORM-only)

```mermaid
flowchart TD
    subgraph Client["Pizzora Android"]
        A[Android app<br/>Keystore storage, single-flight refresh]
    end
    subgraph API["Pizzora Axum API (one process, one ORM: SeaORM)"]
        BA["Better Auth RS<br/>/auth/** · sessions · accounts · verification<br/>password hashing (configured)"]
        AUTHZ["Authorization layer (Pizzora)<br/>roles / permissions / staff"]
        APP["Application services (SeaORM)<br/>orders · carts · catalog · payments · ..."]
    end
    DB[(PostgreSQL<br/>existing database, preserved)]
    A -->|HTTPS · bearer/cookie| BA
    BA -->|SeaORM| DB
    BA -->|session.user_id| AUTHZ
    AUTHZ -->|SeaORM| DB
    APP -->|SeaORM| DB
```

- **One ORM (SeaORM), one migration history (sea-orm-migration), one identity table (`user`).** SQLx does not exist in the target architecture; during the phased transition the existing SQLx code is frozen and removed domain-by-domain (§7, Phase D).
- **Better Auth RS integration:** `BetterAuth::<AppAuthSchema>::new(AuthConfig::new(secret≥32).base_url(..).password(..))` + `.store(SeaOrmStore::<AppAuthSchema>::new(config, db))` + `EmailPasswordPlugin` + `SessionManagementPlugin` (initial scope) → `.nest("/auth", auth.axum_router())`. Extractors `CurrentSession`/`OptionalSession` resolve sessions for handlers. All VERIFIED from the pinned source.
- **Database/transaction ownership:** Better Auth RS's SeaORM store owns authentication-table transactions; Pizzora's SeaORM repositories own business-table transactions; the single shared record is the `user` row (§4 of the schema doc) — profile/business fields (`is_active`, `phone`, `email_verified_at`) are **application additional fields on the same row**, written through one SeaORM model (no cross-ORM contention because there is exactly one ORM and one model).
- **Canonical identity:** `user.id` (UUID) — preserves the legacy `users.id` values through conversion, so every business relationship remains value-compatible while constraints re-point to `user(id)` (schema doc §7/§9).
- **Profiles and staff:** `user` carries identity + profile additions (`name`, `phone`, `is_active`, `email_verified_at`); `staff` (user_id → user.id, role_id, employee_code) and `roles`/`permissions`/`role_permissions` remain Pizzora-owned authorization structures.
- **Session/token lifecycle:** Better Auth RS sessions (signed cookie or bearer, 7-day expiry default, `active` revocation flag, `/refresh-token`, `/list-sessions`, `/revoke-*`); refresh-family design retired.
- **Email verification / password reset:** Better Auth RS `verification` table + `EmailVerificationPlugin`/`PasswordManagementPlugin` routes; delivery via the application-implemented `EmailProvider` trait (port the existing SMTP provider logic).
- **WebSocket authentication:** unchanged one-time ticket flow (`ws_tickets` + Redis) — Better Auth RS has no equivalent; tickets reference `user.id` after FK re-pointing.
- **Android:** bearer-mode sessions (`SessionConfig.bearer`), Keystore storage, single-flight refresh against `/refresh-token`, Better Auth error bodies; §16 of the schema doc.
- **Existing API contract compatibility:** the non-auth API surface (`/api/v1/**` business routes) is unchanged in contract; only authentication resolution changes. The auth endpoints themselves adopt the Better Auth RS (upstream `better-auth@1.7.6`) contract — an explicit, owner-approved breaking change for the auth surface (Android adapts, §15/§16 of the schema doc).

## 3. Database architecture (responsibility per table)

Complete inventory with conversion mapping: `docs/RUST_PORT_M4_AUTH_SCHEMA.md` §4–§10. Classification summary:

| Class | Tables |
|---|---|
| **Better Auth-managed (new)** | `user`, `session`, `account`, `verification` |
| **Pizzora-owned application (preserved)** | `orders`, `order_items`, `order_status_history`, `carts`, `cart_items`, `categories`, `products`, `product_variants`, `product_images`, `product_toppings`, `cheeses`, `sauces`, `standard_toppings`, `half_and_half_configs`, `crusts`, `toppings`, `inventory_items`, `inventory_ledger`, `restaurant_settings`, `delivery_zones`, `scheduled_slots`, `coupons`, `coupon_reservations`, `coupon_redemptions`, `payment_attempts`, `payments`, `refunds`, `notification_inbox`, `notification_preferences`, `audit_logs`, `outbox_events`, `addresses`, `staff`, `roles`, `permissions`, `role_permissions`, `ws_tickets` |
| **Requires conversion** | `users` → `user` (+ credential `account`); the 19 user FKs → `user(id)` |
| **Legacy authentication (obsolete after cutover)** | `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens` (+ `users` post-conversion) |
| **Needs verification at implementation** | Emitted indexes/DDL details, SeaORM version, bearer response shape, email normalization, session-reuse semantics (schema doc §19) |

## 4. Custom authentication retirement matrix

| Existing component | Current responsibility | Better Auth RS replacement | Retirement condition |
|---|---|---|---|
| `pizzora-auth/src/jwt.rs` (HS256 issue/validate) | Access-token issuance/verification | Better Auth RS sessions (signed cookie/bearer) + optional JWT plugin | All handlers resolve sessions via Better Auth extractors; zero `jwt.rs` call sites; legacy-token compatibility window closed |
| `pizzora-auth/src/password.rs` (Argon2id m=65536/t=3/p=1) | Password hash/verify | Better Auth RS configured hashing (scrypt default; hasher override during transition) | §5 strategy complete; zero legacy-format hashes; adapter removed |
| Refresh-token handling (`service.rs:505`, `refresh_tokens` table) | Rotation + family revocation | Better Auth RS `/refresh-token` + session lifecycle | Android/clients on Better Auth refresh; `refresh_tokens` retired per schema doc §10 |
| Session management (`service.rs:375/454`, `user_sessions`) | Login sessions | Better Auth RS `session` table + `/get-session`/`/list-sessions`/`/revoke-*` | Compatibility window closed; `user_sessions` retired |
| Email verification tokens (`email_verification_tokens`) | Single-use verification | `verification` table + `EmailVerificationPlugin` | Zero unexpired legacy tokens; cutover complete |
| Password-reset tokens (`password_reset_tokens`) | Single-use reset | `PasswordManagementPlugin` + `verification` | Zero unexpired legacy tokens; cutover complete |
| Auth middleware/extractors (`AuthPrincipal`, `require_permission` auth resolution) | Bearer JWT resolution | Better Auth RS `CurrentSession`/`OptionalSession` + Pizzora authorization layer (roles/permissions preserved) | All routes resolve via Better Auth sessions; extractors removed |
| Auth DB models/services (`user_sessions`, `refresh_tokens` repositories in `pizzora-db`) | Session/refresh persistence | SeaORM `session` entity (Better Auth RS) | Repositories deleted with the legacy tables (retirement migration) |
| `BootstrapOwner` (Rust) + `BootstrapOwner.kt` (Ktor) | Initial owner creation | Better Auth RS user creation + Pizzora OWNER staff/role assignment hook | Owner bootstrap proven on the new identity; Ktor retired entirely (M4/M5 boundary) |
| Ktor `AuthService`/`AuthRoutes` (entire Kotlin auth surface) | Legacy parity authority | Better Auth RS (Rust) | Ktor retirement itself is the M1/M5 coexistence decision — auth parity is no longer required once Ktor retires (UD-08) |
| Android `TokenManager` refresh pair handling | access/refresh pair | Better Auth RS bearer session + `/refresh-token` | Android update shipped and verified |

**Preserved (not retired):** `roles`, `permissions`, `role_permissions`, `staff`, `ws_tickets`, audit logging, IDOR/permission checks — application authorization integrates with Better Auth RS identity (schema doc §15).

## 5. Password transition strategy

| Aspect | Verified detail |
|---|---|
| Existing format | Argon2id v0x13, **m=65,536 KiB, t=3, p=1, 32-byte** hash, PHC string (pizzora-auth `password.rs`; Kotlin side uses the same Argon2id family) |
| Better Auth RS configured hashing | Default **scrypt** (N=2¹⁴, r=16, p=1, NFKC, `hex(salt):hex(key)`); `Argon2PasswordHasher` (Argon2::default(), PHC) ships; **custom `PasswordHasher` trait** overridable per plugin config; `PasswordConfig` min 8 / max 128 / complexity flags off / `Argon2Config{4096,3,1}` |
| Can the configured implementation verify existing hashes? | **Not the default scrypt verifier** (different algorithm/format). The built-in `Argon2PasswordHasher` may verify the PHC strings (self-describing params) — **UNVERIFIED; proof required**. Pizzora's m=65536/t=3/p=1 differs from both Better Auth scrypt and `Argon2::default()` (m=4096 in `Argon2Config`) |
| Compatibility adapter | A **temporary** custom `PasswordHasher` dispatching on hash prefix: `$argon2id$` → verify with a hasher replicating pizzora-auth's exact parameters (no NFKC — legacy fidelity); new hashes → Better Auth RS configured hashing. Verification-only glue inside the single Better Auth RS configuration — **not** a second password authority |
| Upgrade-on-login | After a successful legacy verification, re-hash with Better Auth RS configured hashing and update `account.password` (lazy migration; recommended) |
| Password-reset fallback | `/request-password-reset` + `/reset-password/:token` writes a new-format hash; available to every account (email deliverability permitting) |
| Lockout prevention | Adapter never hard-fails on legacy hashes — parse failure ⇒ `InvalidCredentials` (normal failed login), never a lock; reset recovery always available; no NFKC-induced false negatives after the adapter (legacy verifier replicates byte behavior) |
| Verification & acceptance tests | (1) Pizzora-generated hash verifies through the adapter; (2) NFKC divergence case; (3) upgrade-on-login; (4) reset path; (5) zero forced resets; (6) zero legacy-format hashes after the stability window |
| **Single password authority** | End state: Better Auth RS configured hashing only; the adapter has a defined retirement condition (zero `$argon2id$` rows in `account.password` after a stability window) |

## 6. Database preservation and migration redesign

Full design: `docs/RUST_PORT_M4_AUTH_SCHEMA.md` §9/§12 (FK mapping), §10 (legacy retirement), §12 (SeaORM migration design), §11 (integrity invariants V1–V12). Summary:

1. **Inventory + backup first:** `pg_dump` + schema/data snapshot; restore drill into a scratch instance before any migration.
2. **New migration history:** `sea-orm-migration` becomes the single runner; its history table starts empty; a **baseline migration** records the existing schema as present (guard: fail closed if the database does not match the expected baseline — protects against wrong-database execution). **Recreating migration files does not drop, reset, or re-create the database.**
3. **Conversion migrations:** create the Better Auth core tables → convert `users` into `user` (same UUIDs, email, name, email_verified, phone, is_active) → create credential `account` rows (verbatim password hashes) → re-point the 19 user FKs → freeze legacy writes.
4. **Preservation:** every business row (customers, staff, roles, permissions, orders, products, restaurant settings, payments, coupons, inventory, notifications, audit) is preserved; the conversion touches only the identity structure and constraint definitions.
5. **Legacy handling:** `user_sessions`/`refresh_tokens` expire naturally in the compatibility window; verification/reset semantics move to `verification`; retirement migrations are gated on the schema-doc §10 conditions (zero-usage proof + integrity proofs + owner approval).
6. **Idempotency & failure recovery:** guarded DDL, per-step inverse documentation, transactional migrations where DDL permits, advisory locking in the new runner, backup-restore as the recovery floor.
7. **Rollback limitations:** FK re-pointing is reversible by re-creating the legacy constraints (documented per step); once legacy tables are retired (final gated step), rollback requires the backup — hence the staged, evidence-gated ordering.

## 7. Implementation phases (roadmap; **nothing implemented in this task**)

| Phase | Scope | Prerequisites | Acceptance criteria | Risks/blockers |
|---|---|---|---|---|
| **P0 — Planning (this task)** | Audit, architecture, schema, migration design | — | Owner approves plan + schema + open-decision defaults | Alpha-stability risk accepted (Q-A) |
| **P1 — Proofs & pinning** | Verify Better Auth RS pin compiles in the workspace; password-compatibility proof (§5); bearer-shape proof; SeaORM version read | P0 approved | All §5 tests pass; exact SeaORM version recorded | Alpha churn; ICU/OpenSSL build deps |
| **P2 — Database transition** | Backup/restore drill; sea-orm-migration runner; baseline + conversion migrations (schema doc §12); integrity verifications V1–V12 | P1; backup drill green; owner sign-off on migration run | All invariants pass on a restored copy, then on the real database during an approved maintenance window | Wrong-database guard; FK re-point failures; long lock times on large tables |
| **P3 — Better Auth RS integration (auth)** | `AppAuthSchema` entities; Better Auth RS builder + plugins (EmailPassword, SessionManagement, EmailVerification, PasswordManagement); email provider port; session extractor middleware; owner bootstrap re-implementation; WS tickets re-pointed | P2; bearer-shape proof | All auth flows integration-tested on the disposable PG instance; single-issuer invariant holds | Alpha API changes; session semantics divergences (reuse detection) |
| **P4 — SQLx removal (business persistence)** | Domain-by-domain SeaORM migration of application repositories (orders/payments/carts/catalog/inventory/notifications/audit), legacy migrator + SQLx dependency removed last | P2; per-domain test coverage | Zero SQLx imports; full hermetic + live suites green | Largest workstream; regression risk per domain; dual-persistence transition length |
| **P5 — Android compatibility** | Contract update (endpoints, bearer token, error parsing), Keystore/refresh preserved | P3 frozen contract | Android auth flows tested (unit/Robolectric + staging) | Contract shape UNVERIFIED until P3 |
| **P6 — Testing & security review** | Full matrix (hermetic + live-PG + Android), security review vs the threat model, penetration-style auth checks | P3–P5 | Zero P0/P1 findings; review signed | Flaky Android tests (known) |
| **P7 — Legacy retirement** | Retirement migrations for `user_sessions`/`refresh_tokens`/`email_verification_tokens`/`password_reset_tokens`/`users` | Compatibility window expired; §10 proofs; owner approval | Legacy tables dropped; no code references | Irreversible — backup + owner approval mandatory |

## 8. Risks and unresolved owner decisions

**Resolved by the owner (removed from the open list):** framework selection (Better Auth RS), ORM unification (SeaORM-only), identity unification (canonical `user`), password-authority policy (Better Auth RS configured hashing), migration-history recreation (authorized with data preservation), SQLx target removal.

**Genuinely unresolved (with implications and recommended defaults):**

| ID | Decision | Implication | Recommended default |
|---|---|---|---|
| Q-A | Accept the `v1.0.0-alpha.5` pin (alpha churn) | Schema/API changes between alphas force upgrade work | Pin by rev; upgrade only via reviewed tasks; track the alignment backlog |
| Q-B | Password transition mode: compatibility adapter + lazy upgrade vs bulk re-hash vs forced reset | User experience vs complexity | Adapter + upgrade-on-login (§5); no forced resets |
| Q-C | Compatibility-window length (legacy sessions/tokens) | Rollback posture; UX | Legacy access-token TTL + in-flight verification/reset TTLs; owner confirms |
| Q-D | Rate-limit storage (memory/database/redis) for auth endpoints | Restart-safe abuse protection | Start memory; move to database storage if needed |
| Q-E | Password-strength policy (`PasswordConfig.require_*`) | New-account password rules | Keep Pizzora parity: min 8, no complexity flags |
| Q-F | SQLx→SeaORM business-migration ordering (which domain first) | Transition length/risk | Orders/payments last (highest risk); catalog/config domains first |
| Q-G | Admin plugin enablement (user role/ban columns + admin routes) | Column additions; new routes | Deferred (Pizzora RBAC covers it) |
| Q-H | Email normalization rules (case folding) vs legacy `users.email` | Uniqueness/migration invariant | Prove during P1; canonicalize in the conversion migration |
| Q-I | SeaORM version pin (2.x line) and its API stability | Business-repository design | Read the pinned lockfile; design against that version |

## 9. Consistency statement

This plan and `docs/RUST_PORT_M4_AUTH_SCHEMA.md` describe **one** architecture: Better Auth RS as the sole authentication authority, SeaORM as the sole ORM (authentication + application), the Better Auth `user` table as the sole identity, Better Auth RS configured password hashing as the sole password authority, a recreated SeaORM migration history reconciled against the preserved populated database, and explicit retirement of every custom authentication component. Historical designs (Path A/B, users-retention bridge, `user_identity_links`, SQLx/SeaORM split) appear only where marked superseded/historical.