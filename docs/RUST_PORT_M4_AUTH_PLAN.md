# PIZZORA — M4 Authentication & Authorization: Revised Architecture Plan (RustAuth + SQLx-only)

| Field | Value |
|---|---|
| Phase | **M4 — authentication and authorization** |
| Date | 2026-12-03 (revision 3 — supersedes revisions 1 and 2) |
| Branch | `rust-m4-auth` @ base `0b0190c407e02efbc29621b694cece9fea6f9ce3` (merged tip of `ui-ux-changes`, including M3 PR #43 and CI-repair PR #44) |
| Deliverables | Revised architecture plan (this document) + authoritative schema/migration design (`docs/RUST_PORT_M4_AUTH_SCHEMA.md`) |
| Status | **PLANNING ONLY — owner review required before implementation; no code, dependency, migration, or database change made** |
| Supersedes | Revisions 1 and 2 — historical designs (Path A/B, Better Auth RS + SeaORM, `user_identity_links`, SeaORM/SQLx split) are withdrawn; superseded content appears only where marked historical |

---

## 0. Owner decision record (authoritative; supersedes all previous M4 decisions)

| # | Decision (owner, 2026-12-03) |
|---|---|
| D-1 | **RustAuth is the sole authentication authority** (https://www.rustauth.dev; source `github.com/salasebas/rustauth`). Better Auth RS is **not** used. The existing custom authentication implementation is **not** retained as a parallel or fallback authority. |
| D-2 | **SQLx is the only database access technology** throughout the Rust backend. RustAuth's **official SQLx integration and PostgreSQL adapter** is used; SQLx continues for all Pizzora business repositories. **No SeaORM, no Diesel, no second data-access layer.** |
| D-3 | **Exactly one canonical user identity model/table** — RustAuth's actual identity schema (its `users` table, verified) is the source of truth. No second application identity table, no identity-link table. Application-specific profile, staff, roles and permissions data is preserved without duplicate identities. |
| D-4 | **RustAuth owns password hashing, verification, sessions and the authentication lifecycle.** The custom implementations are removed after a safe migration; existing Argon2id hashes are handled per §9/§10 of the schema doc (no silent lockouts; verification proof required). |
| D-5 | **The existing PostgreSQL database and all business data are preserved.** Migration history is **redesigned and recreated** for the new architecture; recreating migration history does **not** authorize dropping, resetting or recreating the database. |
| D-6 | **Actual RustAuth table names are the source of truth** — verified: the core identity table is named **`users`** (not `user`), alongside `sessions`, `accounts`, `verifications`. |
| D-7 | **Current task scope: documentation only.** No implementation, dependencies, migrations, or database operations. |

Historical context (superseded): revision 1 evaluated external TypeScript Better Auth (Path A) and ratified-custom-auth (Path B); revision 2 adopted Better Auth RS + SeaORM. Both are **withdrawn** — the owner selected RustAuth with the existing SQLx stack. The revision-2 designs for SeaORM-only persistence, Better Auth RS entity tables, and the SeaORM migration history are withdrawn.

---

## 1. Current-state authentication audit (verified at `0b0190c4`; unchanged by M2/M3)

| # | Responsibility | Ktor (Kotlin) | Rust (`pizzora-auth`) | Parity |
|---|---|---|---|---|
| 1 | Registration / email verification / resend | `AuthService.kt:40/101/142` (sync SMTP) | `service.rs:121/236/287` (sealed outbox) | Divergent transport |
| 2 | Login / logout | `:183` / `:454` | `service.rs:375/666` | Aligned |
| 3 | Refresh rotation + reuse revocation | `:304` | `service.rs:505` | Aligned |
| 4 | Password recovery | `:472/507` | `service.rs:687/771` | Aligned |
| 5 | JWT (HS256, sub/sid/role/jti/iat/exp) | `JwtTokenProvider.kt` | `jwt.rs:85/97` | Aligned |
| 6 | Argon2id hashing | Ktor Argon2id | `password.rs` — Argon2id v0x13, **m=65,536 KiB, t=3, p=1, 32-byte**, PHC | Aligned |
| 7 | WS one-time tickets | `WsTicketService.kt` | `ws_ticket.rs` | Aligned |
| 8 | RBAC (CUSTOMER/KITCHEN_STAFF/OWNER) | `AuthorizationService.kt` | `rbac.rs` | Aligned |
| 9 | Owner bootstrap | `BootstrapOwner.kt` | `bootstrap.rs` | Aligned |
| 10 | Email delivery | `SmtpEmailDeliveryProvider` (sync) | `email.rs` + outbox (queued) | Divergent |
| 11 | Android | `TokenManager.kt:121` (Keystore AES-GCM), single-flight refresh | — | Matches the custom contract |

Legacy identity schema (SQLx `0001`): `users`, `staff`, `roles`/`permissions`/`role_permissions` (3 roles/22 permissions), `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens`, `ws_tickets`. **19 user FKs across 16 tables** (verified scan; none in `0002`–`0011`).

## 2. RustAuth technical evaluation and version pin

| Item | Finding | Evidence |
|---|---|---|
| Project | RustAuth — "server-first authentication and authorization framework for Rust"; **independent, not affiliated with Better Auth**; docs adapted from the Better Auth docs (MIT) | rustauth.dev introduction — VERIFIED |
| Source repository | `github.com/salasebas/rustauth` (MIT; workspace lint `unsafe_code = "forbid"`; 25 workspace crates) | crates.io + workspace Cargo.toml — VERIFIED |
| Crates | `rustauth` (facade), `rustauth-core`, `rustauth-sqlx` (SQLite/Postgres/MySQL adapters), `rustauth-axum`, `rustauth-actix-web`, `rustauth-cli`, `rustauth-tokio-postgres`, `rustauth-deadpool-postgres`, `rustauth-diesel`, `rustauth-redis`/`-fred` (secondary storage/rate limits), `rustauth-plugins`, `rustauth-social-providers`, `-oauth*`, `-oidc`, `-sso`, `-saml`, `-scim`, `-passkey`, `-stripe`, `-telemetry`, `-i18n` | workspace Cargo.toml — VERIFIED |
| Published versions | `rustauth` **0.3.0** (crates.io, **2026-06-15**; 0.0.1 yanked, 0.0.2, 0.2.0, 0.3.0; ~2.6k downloads); `rustauth-sqlx` **0.3.0**; workspace `main` at **0.3.2** (unreleased); docs **v0.3.x (Latest)**; changelog: 0.2.0 initial public, 0.3.0 Actix + Diesel + **CLI breaking changes** | crates.io API + docs — VERIFIED |
| Edition / MSRV | edition **2021**; **no MSRV declared** | crates.io — VERIFIED / UNVERIFIED |
| SQLx | Workspace pins **`sqlx = "0.8"`**; adapter `postgres` feature enables `sqlx/postgres` + `sqlx/uuid`; **compatible with Pizzora's `sqlx 0.8.6`** (exact patch alignment confirmed in `Cargo.lock` during implementation — UNVERIFIED detail) | workspace + `rustauth-sqlx/Cargo.toml` — VERIFIED |
| Axum | **`axum = "0.8"`** (matches Pizzora's `axum 0.8.4`); official `rustauth-axum` adapter (`mount_at_base_path`, body limit, base-URL inference/proxy trust) | VERIFIED |
| Core tables | **`users`, `sessions`, `accounts`, `verifications`** (plural; exact columns in the schema doc §4–§5; generated from the CLI schema planner) | Database concepts doc — VERIFIED |
| Sessions | DB-stored, signed cookies; expiry default **7 days**, `update_age` 1 day; server-side + self revocation; secondary storage (Redis/Valkey) | security + session-management docs — VERIFIED |
| Bearer | **Bearer plugin**: `Authorization: Bearer <session-token>`; `BearerOptions { require_signature }`; no schema changes | bearer doc — VERIFIED |
| Passwords | **scrypt by default** ("Better Auth–compatible `salt:hash` format"); custom hashing via `PasswordOptions { hash_password, verify_password }` callbacks; **no argon2 dependency in the workspace**; password policy via `EmailPasswordOptions` min/max length | security doc + workspace Cargo.toml — VERIFIED; exact scrypt params UNVERIFIED (source) |
| Migrations | **CLI-only** (`rustauth init`, `db status/generate/migrate --yes`), driven by `rustauth.toml` (`migrations_dir = "migrations/rustauth"`), **additive-only**, **no rollback command**, `db status --check` CI gate; `DbAdapter::run_migrations` for integration tests only | database-migrations doc — VERIFIED |
| Plugins | Admin, Organization, TwoFactor, Passkey, ApiKey, Bearer, JWT, OAuth (+ many providers, generic OIDC, OAuth Provider/Proxy), Username, PhoneNumber, EmailOTP, MagicLink, MultiSession, OneTimeToken, Anonymous, SIWE, Captcha, HaveIBeenPwned, LastLoginMethod, OpenApi, CustomSession, SCIM, SSO, SAML, Stripe, i18n, Access, TestUtils | llms.txt plugins list — VERIFIED |
| Rate limiting | Built-in; memory / Redis / database (`rate_limits`) storage; custom rules; 429 handling | rate-limit doc — VERIFIED |
| Email | Verification/resend/reset via **outbound hooks**; delivery application-implemented; managed email/SMS exists only in the commercial Infrastructure offering (**not adopted**) | email-password + infrastructure docs — VERIFIED |
| Maturity | **HIGH RISK (young)**: first public release 2026-06; 4 versions; single maintainer (salasebas); ~2.6k downloads; no 1.0; breaking CLI changes 0.2→0.3; formerly `openauth-rs`; docs adapted from Better Auth | crates.io — VERIFIED |

**Recommended pin:** `rustauth = "0.3"` (crates.io `0.3.0`), `rustauth-axum = "0.3"`, features `["sqlx-postgres", "plugins"]`; `rustauth-cli` installed with `--features sqlx,plugins`. Re-pin to newer releases only through reviewed upgrade tasks. `Cargo.lock` commit is mandatory.

## 3. Target architecture (RustAuth + SQLx-only)

```mermaid
flowchart TD
    subgraph Client["Pizzora Android"]
        A[Android app<br/>Keystore storage, single-flight refresh]
    end
    subgraph API["Pizzora Axum API (one process, one ORM: SQLx)"]
        RA["RustAuth<br/>/api/auth/** routes · sessions · accounts · verifications<br/>password hashing (configured callbacks)"]
        AUTHZ["Authorization layer (Pizzora)<br/>roles / permissions / staff"]
        APP["Application services (SQLx)<br/>orders · carts · catalog · payments · ..."]
    end
    DB[(PostgreSQL<br/>existing database, preserved)]
    A -->|HTTPS · bearer session token / cookie| RA
    RA -->|SQLx PostgresAdapter| DB
    RA -->|sessions.user_id = users.id| AUTHZ
    AUTHZ -->|SQLx| DB
    APP -->|SQLx| DB
```

- **One ORM (SQLx), one database, one coherent SQLx migration history for Pizzora-owned DDL + RustAuth's required CLI migrations for RustAuth-owned DDL (§12 of the schema doc).** No SeaORM, no Diesel, no second data-access layer.
- **RustAuth integration:** `RustAuth::builder().secret(..).base_url(..).email_password(EmailPasswordOptions::new().enabled(true)).adapter(PostgresAdapter::new(pool)).plugin(bearer(BearerOptions::default())).build()`; routes mounted via `rustauth-axum` (`mount_at_base_path`) under the configured base path (default `/api/auth`).
- **Connection-pool integration (VERIFIED pattern):** `PostgresAdapter::new(pool)` accepts an **application-provided `sqlx::postgres::PgPool`** — RustAuth shares Pizzora's SQLx pool (single pool architecture; pool sizing re-budgeted).
- **Canonical identity:** RustAuth's `users` table — converted in place from the existing `users` table (same name, same `id` UUIDs) — so all 19 business FKs remain untouched.
- **Authorization separation:** RustAuth authenticates identity; Pizzora's `staff`/`roles`/`permissions`/`role_permissions` remain the sole business-authorization model, resolved server-side per request from the RustAuth session user.
- **Existing API contract:** business routes (`/api/v1/**`) unchanged; auth endpoints adopt RustAuth's upstream-compatible contract (an explicit, owner-approved breaking change for the auth surface; Android adapts).

## 4. SQLx-only database architecture

- `rustauth-sqlx` `PostgresAdapter::new(sqlx::postgres::PgPool)` — the **same SQLx pool** as Pizzora's repositories (VERIFIED pattern from the installation docs). Pool sizing re-budgeted for auth + business load.
- Transaction ownership: RustAuth owns auth-table transactions internally (adapter); Pizzora repositories own business transactions. The `users` row is shared: profile columns written by Pizzora, authentication columns (`email_verified`, credential via `accounts`) by RustAuth — write-path separation documented in the schema doc (§2/§5) and enforced in code review + integration tests.
- The legacy `pizzora-db` SQLx **migrator** (advisory lock `884210001`, `_sqlx_migrations`, Flyway adoption) remains the runner for Pizzora-owned DDL during the transition and is retired with SQLx-legacy code at the end (plan Phase D).

## 5. RustAuth authentication responsibilities (target)

Sign-up/sign-in (`/sign-up/email`, `/sign-in/email`), sessions (`/get-session`, `/list-sessions` style lifecycle), sign-out, password management (request-reset/reset via the password flows), email verification (`require_email_verification` option + verification routes), bearer sessions (Android), rate limiting (built-in, global + high-risk rules), CSRF/origin protections (VERIFIED — origin validation, Fetch Metadata, SameSite=Lax, trusted origins incl. mobile schemes). **Out of RustAuth scope (Pizzora retains):** business RBAC (roles/permissions), WS one-time tickets, staff/owner bootstrap mapping, audit logging.

## 6. Canonical identity ownership

- **`users` is the single identity table** — converted in place to the RustAuth schema (§4 of the schema doc): add `email_verified` (from `email_verified_at`), `name` (from `full_name`), `image`; keep `phone`, `is_active`, `email_verified_at` as **registered additional fields**; move `password_hash` to `accounts.password`; drop `password_hash` at retirement.
- **No second identity table, no link table, no synchronization** (explicitly prohibited).
- Application entities (`staff`, `orders.customer_id`, `addresses.user_id`, `carts.user_id`, `audit_logs.actor_user_id`, …) keep referencing `users(id)` — unchanged (same table, same UUIDs).

## 7. Existing Pizzora application profile and authorization model

- `staff` (user_id PK/FK, role_id → roles, employee_code) — preserved.
- `roles`/`permissions`/`role_permissions` (3 roles/22 permissions) — preserved; enforcement in handlers unchanged.
- Identity→role resolution: RustAuth session `user_id` → `users.id` → `staff`/`roles` → permissions. Server-side only; authentication never grants business permissions.
- Profile fields (`full_name`→`name`, `phone`, `is_active`) live on the identity row; updates go through the RustAuth user-update path or Pizzora's profile service against the additional fields (boundary documented in the schema doc).

## 8. Custom authentication retirement matrix

| Existing component | Current responsibility | RustAuth replacement | Retirement condition |
|---|---|---|---|
| `pizzora-auth/src/jwt.rs` (HS256 issue/validate) | Access-token issuance/verification | RustAuth sessions (cookie/bearer) + optional JWT plugin | All handlers resolve sessions via RustAuth; zero `jwt.rs` call sites; legacy-token window closed |
| `pizzora-auth/src/password.rs` (Argon2id) | Password hash/verify | RustAuth configured hashing (+ temporary compatibility callbacks for legacy Argon2id hashes) | §5 strategy complete; zero `$argon2id$` hashes after the stability window; adapter removed |
| Refresh-token handling (`service.rs:505`, `refresh_tokens` table) | Rotation + family revocation | RustAuth session lifecycle (expiry extension, revocation) | Clients on RustAuth sessions; `refresh_tokens` retired per schema doc §10 |
| Session management (`service.rs:375/454`, `user_sessions`) | Login sessions | RustAuth `sessions` table + lifecycle routes | Compatibility window closed; `user_sessions` retired |
| Email verification tokens (`email_verification_tokens`) | Single-use verification | RustAuth `verifications` + verification routes | Zero unexpired legacy tokens; cutover complete |
| Password-reset tokens (`password_reset_tokens`) | Single-use reset | RustAuth password-management flows + `verifications` | Zero unexpired legacy tokens; cutover complete |
| Auth middleware/extractors (`AuthPrincipal`, `require_permission` resolution) | Bearer JWT resolution | RustAuth session extraction + Pizzora authorization layer | All routes resolve via RustAuth sessions; extractors removed |
| Auth DB models/services in `pizzora-db` (`user_sessions`, `refresh_tokens` repositories) | Session/refresh persistence | RustAuth SQLx adapter (`sessions`) | Repositories deleted with the legacy tables (retirement migration) |
| `BootstrapOwner` (Rust) + `BootstrapOwner.kt` (Ktor) | Initial owner creation | RustAuth user creation + Pizzora staff/OWNER-role assignment | Owner bootstrap proven on the new identity; Ktor retired (UD-08) |
| Ktor `AuthService`/`AuthRoutes` (entire Kotlin auth surface) | Legacy parity authority | RustAuth (Rust) | Ktor retirement itself is the M1/M5 coexistence decision (UD-08) |
| Android `TokenManager` access/refresh pair handling | Token pair lifecycle | RustAuth bearer session + refresh flow | Android update shipped and verified |

**Preserved (not retired):** `roles`, `permissions`, `role_permissions`, `staff`, `ws_tickets`, audit logging, IDOR/permission checks, owner bootstrap *concept* (re-implemented).

## 9. Existing password-hash migration strategy

Full detail: schema doc §14. Summary — existing format: **Argon2id v0x13, m=65,536 KiB, t=3, p=1, 32-byte, PHC** (VERIFIED). RustAuth: **scrypt default, no built-in Argon2, custom `PasswordOptions` callbacks** (VERIFIED). Strategy: a **temporary compatibility hasher** (configured inside RustAuth) dispatching on hash prefix — `$argon2id$` verifies with an Argon2id implementation replicating pizzora-auth's exact parameters (no NFKC divergence), new hashes use RustAuth's configured hashing; **upgrade-on-login** (lazy re-hash); **reset fallback**; **lockout prevention** (parse failure ⇒ normal failed login, never a lock). **Verification proofs required before cutover** (hash-format proof, NFKC case, upgrade case, reset case, zero-forced-reset assertion). Retirement condition: zero `$argon2id$` hashes remaining in `accounts.password` after a stability window. Hashes are copied verbatim to `accounts.password` during conversion (no transformation).

## 10. Session and refresh-token transition

Legacy sessions/refresh tokens are **not migrated**; they remain valid only for the legacy verifier during a signed **compatibility window** bounded by the legacy access-token TTL (Android re-logins on expiry). RustAuth sessions begin at cutover (`SessionOptions` expiry 7 days default, `update_age` 1 day). Reuse-detection semantics differ from the custom family-revocation design — **security review during implementation** (schema doc Q4). Legacy tables freeze at cutover and retire per the schema doc §10.

## 11. Android API compatibility and rollout

Keystore AES-GCM storage, single-flight refresh guard, session-transition clearing, HTTPS-only — preserved. Changes: endpoints (`/sign-up/email`, `/sign-in/email`, `/get-session`, `/sign-out`, password-reset/verification routes under the RustAuth base path), **bearer** session token via the Bearer plugin (`BearerOptions`), RustAuth error-code bodies (parser adapts), session expiry semantics. Rollout: compatibility environment → integration tests → staged release; legacy sessions expire at cutover (re-login). Exact bearer response shape UNVERIFIED — pinned during implementation.

## 12. WebSocket authentication integration

Unchanged one-time ticket flow (`ws_tickets` + Redis single-use tickets; user FK preserved). The ticket-minting route switches its session resolution to RustAuth; the ticket mechanism itself is preserved (no RustAuth equivalent — audited).

## 13. Email verification and password reset

RustAuth verification/password-management flows + `verifications` table replace the custom token tables. Delivery moves into RustAuth's outbound hooks ("never block the HTTP response on send") — the existing SMTP provider logic is ported (OD-15 resolution; SMTP infra preserved; the commercial RustAuth Infrastructure email/SMS services are not adopted). `require_email_verification` policy = owner decision (recommended: preserve current behavior).

## 14. Database migration and preservation strategy

Full design: schema doc §12 (SQLx-only migration architecture + RustAuth CLI mechanism), §9 (FK design), §10 (retirement), §11 (invariants V1–V12), §13 (preservation). Summary:

1. **Inventory + backup + restore drill** (scratch-verified) before anything runs.
2. **Two documented migration mechanisms** (investigated per the mandate): Pizzora's SQLx migrator owns Pizzora DDL (the `users` conversion + additional columns — in-place ALTER, no FK changes); **RustAuth's CLI** (`rustauth db migrate --yes`, `migrations/rustauth`) owns RustAuth DDL (`sessions`/`accounts`/`verifications` + plugin tables) — VERIFIED as required ("Migrations are CLI-only"; the CLI cannot fold into Pizzora's SQLx files).
3. **Fixed ordering contract:** Pizzora `users` conversion first, then `rustauth db migrate`; `rustauth db status --check` in CI; no runtime migration at server startup (RustAuth requirement).
4. **Data preservation:** verbatim hash copies to `accounts.password`; no legacy row deletion; retirement migrations gated on zero-usage + integrity proofs + owner approval; the database is never dropped or reset.

## 15. Testing and compatibility proof requirements

1. **Password proof (blocking):** legacy Argon2id verification through the compatibility callbacks (exact pizzora-auth params, NFKC case), upgrade-on-login, reset fallback, zero forced resets.
2. **Schema proof (blocking):** `rustauth schema print --format sql --dialect postgres` reconciled with the existing `users` table (id-type question) before authoring migrations.
3. **Migration proof:** `rustauth db status/migrate` on a restored-backup scratch instance; idempotency; failure-recovery drill; SQLx conversion re-run behavior.
4. **Integration suite:** all 9 auth responsibilities through RustAuth endpoints on the disposable PG instance (valid/invalid sessions, expiry, revocation, login/register/verify/reset/logout, RBAC, WS tickets unchanged).
5. **Android:** unit/Robolectric coverage of the new contract; staging run.
6. **No weakening:** every existing assertion preserved; the 21 live-PG tests re-run against the converted schema.

## 16. Phased implementation roadmap (nothing implemented in this task)

| Phase | Scope | Prerequisites | Acceptance criteria | Risks/blockers |
|---|---|---|---|---|
| **P0 — Planning (this task)** | Audit, architecture, schema, migration design | — | Owner approves plan + schema + open-decision defaults | RustAuth maturity risk accepted (Q-M4: young project) |
| **P1 — Proofs & pinning** | Pin `rustauth 0.3`; password-compatibility proof; `schema print` id-type/column proof; SQLx patch alignment | P0 approved | All §15.1/§15.2 proofs pass; exact versions recorded | Young-framework API changes; scrypt params UNVERIFIED |
| **P2 — Database transition** | Backup/restore drill; `users` in-place conversion migration (SQLx); `rustauth db migrate` (sessions/accounts/verifications); integrity V1–V13 | P1; backup drill green; owner sign-off on the migration run | All invariants pass on a restored copy, then on the real database in an approved maintenance window | Id-type conversion (if TEXT required — major, gated); planner mismatch guards |
| **P3 — RustAuth integration (auth)** | RustAuth builder + adapters + bearer plugin; email hooks (SMTP port); session extraction middleware; owner bootstrap re-implementation; WS ticket re-point | P2 | All auth flows integration-tested; single-authority invariant holds | Young-framework behavior gaps; CSRF/origin config for Android |
| **P4 — Legacy auth removal** | Delete `jwt.rs`/`password.rs`/refresh/session/verification code + extractors + models per the retirement matrix | P3 green; compatibility window expired; owner approval | Zero references; suites green | Irreversible after this point (backup mandatory) |
| **P5 — Android** | Contract update (endpoints, bearer, error codes) | P3 frozen contract | Android auth flows tested (unit/Robolectric + staging) | Error-body divergence |
| **P6 — Testing & security review** | Full matrix + security review vs the threat model | P3–P5 | Zero P0/P1 findings; review signed | Flaky Android tests (known) |
| **P7 — SQLx-legacy cleanup** | Remove legacy auth repositories/tables (final gated step; the wider SQLx→"SQLx everywhere" business migration is already satisfied — SQLx remains) | P4–P6 | Legacy tables dropped; no references | Irreversible (backup mandatory) |

## 17. Risks and unresolved owner decisions

**Resolved by the owner:** framework (RustAuth), ORM (SQLx-only), identity (canonical `users`), password authority (RustAuth configured hashing), migration-history recreation (authorized with preservation), custom-auth retirement (scheduled).

**Genuinely unresolved (implications + recommended defaults):**

| ID | Decision | Implication | Recommended default |
|---|---|---|---|
| Q-A | Accept RustAuth's maturity (0.3.0, young single-maintainer project, no 1.0) | Breaking changes; security-review depth | Pin 0.3; source-review the auth-critical paths; upgrade via reviewed tasks |
| Q-B | Password transition mode (compatibility callbacks + lazy upgrade vs bulk re-hash vs forced reset) | UX vs complexity | Compatibility callbacks + upgrade-on-login; no forced resets |
| Q-C | Compatibility-window length (legacy sessions/verifications) | Rollback posture; UX | Legacy access-token TTL + in-flight verification/reset TTLs |
| Q-D | RustAuth rate-limit storage (memory vs database `rate_limits` vs Redis) | Restart-safe abuse protection | Start memory; database storage if persistence needed |
| Q-E | `require_email_verification` policy for existing/new users | Sign-in behavior at cutover | Preserve current behavior (verification encouraged, not blocking — confirm) |
| Q-F | Password-strength policy (`min_password_length`/`max_password_length`) | New-account rules | Keep parity: min 8 |
| Q-G | `users.id` type proof outcome (UUID vs TEXT) | Major conversion scope if TEXT is required | Prove in P1 before P2; fallback design documented if TEXT |
| Q-H | Email normalization rules (case folding) vs legacy `users.email` | Uniqueness invariant | Prove; canonicalize in the conversion migration |
| Q-I | RustAuth migration tracking-table name + interplay with `_sqlx_migrations` | Deployment runbook correctness | Read `rustauth-cli` source during implementation |

## 18. Consistency statement

This plan and `docs/RUST_PORT_M4_AUTH_SCHEMA.md` describe **one** architecture: RustAuth as the sole authentication authority, SQLx as the sole database technology (RustAuth's SQLx Postgres adapter + Pizzora's SQLx repositories and migrator), the existing `users` table converted in place as the single identity, RustAuth's configured password hashing as the sole password authority (with a temporary, retirement-conditioned compatibility hasher for legacy Argon2id hashes), and explicit retirement of every custom authentication component. Better Auth RS, SeaORM, Diesel, `user_identity_links`, and any second identity table appear **only** in superseded/historical context.