# PIZZORA — M4 Authentication & Authorization: Architecture Audit, Better Auth Feasibility Gate and Decision-Ready Plan

| Field | Value |
|---|---|
| Phase | **M4 — authentication and authorization** |
| Date | 2026-12-03 |
| Branch | `rust-m4-auth` @ `0b0190c407e02efbc29621b694cece9fea6f9ce3` (= tip of `ui-ux-changes`; includes merged M3 PR #43 and CI-repair PR #44) |
| Deliverable | Architecture audit + responsibility matrix + Better Auth feasibility + **reconciled architecture (Better Auth RS + SeaORM)** + schema plan |
| Schema deliverable | `docs/RUST_PORT_M4_AUTH_SCHEMA.md` (comprehensive authentication schema design) |
| **Implementation authorization gate** | **STOPPED — Q-04 (Better Auth Path A vs B) is unresolved. No authentication-authority change was made.** See §9 |
| Governing decisions | D9-11 (Better Auth mandatory, no competing custom authority), P9-AR-11 (path-neutral, no silent relabeling), Q-04 (blocking, unsigned), UD-09 (owner decision required), M1 §7 (custom authority preserved meanwhile), M1 §5.4 (compatibility dispositions) |
| Inputs verified at this HEAD | Rust `pizzora-auth` (9 modules), Ktor `AuthService.kt`/`JwtTokenProvider.kt`/`WsTicketService.kt`/`BootstrapOwner.kt`/`EmailDeliveryProvider.kt`, Android `TokenManager.kt`/`PizzoraApiClient.kt`, V1 identity tables, CI/logs (no Better Auth references in code) |

---

## 0. Owner decision record (2026-12-03) — Deliverable C

| Area | Decision (owner, 2026-12-03) |
|---|---|
| Authentication framework | **`better-auth-rs`** (https://github.com/better-auth-rs/better-auth-rs) — the native Rust implementation targeting Better Auth compatibility; **not** the official TypeScript Better Auth runtime |
| Authentication database ORM | **SeaORM** (via `better-auth-seaorm`; entities application-owned) |
| Existing application ORM | **SQLx retained** for all application-domain persistence |
| Database | Existing PostgreSQL infrastructure (same database, table-level ownership separation) |
| Authentication authority | **Better Auth RS only** (single authority; D9-11 satisfied by the owner's explicit selection of the Rust implementation) |
| Custom JWT implementation | **Planned retirement** after successful migration |
| Custom Argon2id implementation | **Planned retirement** after successful migration (hash compatibility must be proven first — schema doc §13) |
| Custom refresh-token implementation | **Planned retirement** (Better Auth RS session lifecycle replaces it) |
| Authentication sessions | Better Auth RS (signed cookies; bearer mode for Android) |
| Application RBAC | **Preserved and integrated** (Pizzora relational RBAC remains the enforcement point) |
| Android authentication | **Adapt to the Better Auth RS contract** (Keystore storage, single-flight refresh preserved) |
| Task scope | **PLANNING ONLY — no implementation authorized** (§9 gate updated accordingly) |

**Supersession note:** this decision resolves the former §9 gate (Q-04/D9-11/UD-09) in a direction the earlier plan did not enumerate: a **third path — native Better Auth RS adoption** — replacing both "Path A (external TypeScript deployment)" and "Path B (ratified custom auth)". The earlier Path A/B analyses remain below as historical context; the architecture now proceeds per §2.3 and the schema document.

---

## 1. Phase 1 — Authentication architecture audit (Kotlin ↔ Rust responsibility matrix)

Both backends currently implement **the same custom identity authority** (HS256 JWT + Argon2id + DB sessions). Audit verified at HEAD `0b0190c4`; line references are from this branch.

| # | Responsibility | Ktor (Kotlin) | Rust (`pizzora-auth`) | Parity | Evidence |
|---|---|---|---|---|---|
| 1 | Registration | `AuthService.register` (`AuthService.kt:40`) — user row + verification token + **synchronous** email | `service.rs:121 register` — user row + token + **sealed outbox** command | Divergent transport (wire contract preserved) | §5.4 of accepted architecture; M1 C-07 |
| 2 | Email verification | `verifyEmail` (`:101`) — single-use token | `service.rs:236 verify_email` | Aligned (unverified live) | M0 §7 rows 1–9 |
| 3 | Resend verification | `resendVerification` (`:142`) — sync email | `service.rs:287 resend_verification` — outbox | Divergent transport | M1 C-07 |
| 4 | Login | `login` (`:183`) — Argon2id verify, session + refresh create, JWT issue | `service.rs:375 login` — same semantics | Aligned (cross-runtime continuity untested) | M0 §11.2 |
| 5 | Refresh rotation | `refresh` (`:304`) — hash compare, rotation, reuse ⇒ family/session revocation | `service.rs:505 refresh` — same semantics | Aligned | M0 §11.2 |
| 6 | Logout | `logout` (`:454`) — session revoke | `service.rs:666 logout` | Aligned | M0 §11.2 |
| 7 | Password recovery | `forgotPassword` (`:472`) + `resetPassword` (`:507`) — single-use reset token, sessions revoked | `service.rs:687/771` — same | Aligned | M0 §11.2 |
| 8 | JWT creation | `JwtTokenProvider.kt` — HS256, issuer `pizzora-api`, claims `sub`/`sid`/`role`/`jti`/`iat`/`exp` | `jwt.rs:85 encode(Header::new(Algorithm::HS256)…)`; `:97 Validation::new(HS256)`; strict issuer/exp validation | Aligned claim family | M0 §11.2 |
| 9 | Password hashing | Argon2id (Ktor) | `password.rs` — `Argon2` with explicit Params/Version, OsRng salts | Aligned | `password.rs:1-84` |
| 10 | WS one-time tickets | `WsTicketService.kt` — hashed single-use ticket, Redis + PG fallback | `ws_ticket.rs` + `mint_ws_ticket` route | Aligned | M0 §11.2 |
| 11 | RBAC | `AuthorizationService.kt` — 3 roles, permission checks per route | `rbac.rs` — same 3-role model, DB-backed permission checks (e.g. `orders:read_own`) | Aligned | M0 §11.2 |
| 12 | Owner bootstrap | `BootstrapOwner.kt` (`OWNER_EMAIL`/`OWNER_PASSWORD`) | `bootstrap.rs` (`--bootstrap-owner` mode) | Aligned | M0 §4 |
| 13 | Email delivery | `EmailDeliveryProvider.kt` — `SmtpEmailDeliveryProvider` synchronous | `email.rs` + outbox lane (worker) | **Different architecture** (queued vs sync) — owner decision OD-15 | M1 C-07 |
| 14 | Android integration | n/a | n/a | `TokenManager.kt:121` (Keystore AES-GCM via `AndroidKeystoreTokenCipher:46`), single-flight refresh (`PizzoraApiClient.kt:181 refreshTokens`), session-scope clearing | Preserved contract |
| 15 | Identity/session DB records | Flyway V1 | SQLx `0001` — `users`, `staff`, `user_sessions`, `refresh_tokens`, `email_verification_tokens`, `password_reset_tokens` | Same schema, same lineage | `0001_core_schema.sql` |

**Audit conclusion:** one custom authority implemented twice with aligned semantics; the only behavioral divergences are email transport (recorded, owner-gated) and unproven cross-runtime token continuity. No third authority exists; Android matches the custom contract.

## 2. Phase 2 — Better Auth feasibility gate

### 2.1 Path A — existing external Better Auth deployment

Investigation performed (repo + CI + configuration surface only; **no secret access, no external system probing**):

- Code/config search across `app`, `backend`, `rust`, `shared`, `infra`, `.github`, `.railway` (all file types incl. TOML/YAML/Kotlin/Rust/TS): **zero Better Auth references** (matches Phase 9 §12.1 `[VERIFIED AT HEAD]`).
- No JWKS/introspection endpoint, external issuer URL, `kid` handling, Better Auth webhook secret, or mobile Better Auth callback scheme exists in any configuration or documentation.
- GitHub Actions runs and deployment records contain no Better Auth deployment step.
- The Phase 9 retrieval (§12.2) additionally notes Better Auth's mobile story is JS/Expo-oriented with no native Kotlin SDK, and resource-server verification is described in OAuth-provider terms — both material integration risks for this codebase.

**Path A verdict: NOT EXECUTABLE TODAY.** An external deployment may exist outside the repository, but none is evidenced, and the Phase 9 §12.3 evidence list (base URL, issuer, endpoints, JWKS/introspection, algorithms, `kid` rotation, audience, token-type claims, mobile flow, SMTP/templates, owner bootstrap API, role mapping, signing keys, identity data boundary, Android flow proof) has **never been supplied**. Path A becomes feasible only when the owner provides that contract verbatim.

### 2.2 Path B — no external deployment exists

If the owner signs Path B (or amends D9-11), what must be decided and built before integration approval:

1. **Authority statement:** the custom HS256/Argon2id system is explicitly ratified as *the* authority (single token issuer at all times), with Better Auth either dropped from the mandate or reserved for a separately signed identity-migration project.
2. **Hardening scope to ratify or extend:** issuer/audience/`kid` pinning, token-type claims, clock-skew policy, refresh-token reuse telemetry, rate-limit policy on credential endpoints, password-policy parameters (Argon2 memory/time costs), session-concurrency policy.
3. **Data policy:** no identity/session/provider data deletion or migration without explicit authorization; existing rows (users, staff, sessions, refresh/verification/reset tokens) are preserved as-is.
4. **Email-transport decision (OD-15):** ratify one transport (Ktor-compatible synchronous or Rust queued outbox) with retention/DLQ policy.
5. **What Path B must NOT do:** silently relabel the custom system as "Better Auth"; run two active issuers; migrate identity data as a side effect.

### 2.3 Path C — Better Auth RS native adoption (SELECTED by owner, 2026-12-03)

**What it is:** `better-auth-rs` — an independent Rust implementation targeting strict behavioral compatibility with upstream TypeScript `better-auth@1.7.6` (routes, payloads, cookies, errors). Pinned: release `v1.0.0-alpha.5` at commit `23c89f4e51999fe5767804879c82c60249cf9f84` (edition 2024; crates: facade + core + api + derive + seaorm + schema-registry + cli; features `axum`, `seaorm2`, `rustls`, `redis-cache`).

**Why selected / why not TypeScript Better Auth:** the owner selected the native Rust implementation — it removes the Node.js runtime dependency of TypeScript Better Auth, integrates directly into Pizzora's Axum router (`auth.axum_router()` nested at `/auth`; extractors `CurrentSession`/`OptionalSession`), and keeps the deployment single-process. TypeScript Better Auth would add a separate Node service, an additional deployment/rollback unit, cross-service session verification, and a second configuration surface — rejected by the owner's framework selection.

**Why SeaORM only for authentication:** Better Auth RS's SeaORM adapter is the framework's persistence path; its entities for the four core models are **application-owned** (the crate ships traits + the `AuthEntity` derive; bundled defaults exist only for plugin/organization tables). Introducing SeaORM application-wide would duplicate Pizzora's working SQLx repositories for zero benefit and create two competing data-access layers over business tables. Boundary: **SeaORM writes only authentication tables; SQLx writes only business tables; the single shared identity record is governed by the mapping design in the schema document (§5–§6, §9)**.

**How it integrates with Axum:** `BetterAuth::<AppAuthSchema>::new(AuthConfig::new(secret≥32).base_url(..)).store(SeaOrmStore::<AppAuthSchema>::new(config, db)).plugin(EmailPasswordPlugin::new().enable_signup(true)).plugin(SessionManagementPlugin::new()).build()` then `.nest("/auth", auth.axum_router())`. Sessions use **signed cookies** by default (upstream serialization order, chunking, 400-day cap); **`SessionConfig.bearer = true`** enables Authorization-header authentication for the Android client. `BetterAuth::stateless(config)` exists but does not fit Pizzora (no durable sessions) — VERIFIED from README/source.

**How authentication and business authorization stay separated:** Better Auth RS authenticates identity (sessions/accounts/verification); Pizzora's relational RBAC (`roles`/`permissions`/`role_permissions` + route checks) remains the sole business-authorization enforcement. Authentication never auto-grants business permissions; the session→user mapping resolves the Pizzora role server-side per request (schema doc §14).

**How the existing database and migrations are protected:** SQLx migrations `0001`–`0011` are untouched; the auth schema is introduced by additive migrations (`0012`-series, design-only in the schema doc §12); legacy tables are never modified except non-destructive backfill copies; a single migration runner (SQLx) is preserved.

**How Android integrates:** `SessionConfig.bearer = true`; Keystore storage, single-flight refresh and logout semantics preserved, re-pointed to the Better Auth RS contract (`/sign-up/email`, `/sign-in/email`, `/get-session`, `/refresh-token`, `/sign-out`, `/request-password-reset`, `/reset-password/:token`, verification routes). Endpoint/payload changes and the error-body divergence are recorded in the schema doc (§15/§19-Q3).

**How the existing Ktor authentication contract retires safely:** both backends keep serving the current custom contract until the Better Auth RS cutover; retirement follows the M1 coexistence rules (one API family per database, no second active token issuer, signed compatibility window for legacy sessions, Android re-login on expiry). Ktor's auth authority never runs against Better Auth RS-written session rows.

**Verified capabilities at the pinned commit** (full detail + exact table/field definitions in the schema document): email/password sign-up+sign-in, session lifecycle (create/list/revoke/impersonation-ready), email verification + password management routes, JWT plugin (5 algorithms, JWK table, server-only verification; remote verification is application-implemented), OAuth (Google/GitHub/Apple/Microsoft/generic OIDC with discovery+JWKS), Admin (role/ban/impersonate fields), Organization (teams + dynamic roles), API keys, TwoFactor (TOTP+backup codes+lockout), Passkeys (11-column schema), Device authorization (RFC 8628), Anonymous, PhoneNumber, MagicLink, EmailOTP, MultiSession, OneTimeToken, Username, SIWE, rate limiting (memory/database/secondary/custom), OpenAPI. Password default is **scrypt** (upstream format, NFKC) with a pluggable `PasswordHasher` (an `Argon2PasswordHasher` ships; Pizzora needs a custom prefix-dispatching hasher — compatibility proof required, schema doc §13.1).

**Risks (recorded, not mitigated here):** alpha-stability (schemas/APIs change between alphas — pin by rev, review `docs/upstream-alignment-backlog.md`); exact SeaORM version UNVERIFIED; remote JWT verification is application-implemented; email delivery is application-implemented (`EmailProvider` trait); ICU 78.3 + OpenSSL ≥3.0 build requirements; large refactor velocity (alpha.4→.5: ~870 lines in one day).

---

## 3. Decision-ready implementation plans (historical Path A/B; superseded by §2.3 for execution)

### 3.1 If the owner later selects an external TypeScript deployment (owner supplies the deployment contract)

1. Integrate a verifier in `pizzora-auth` (`jwt.rs` extension): JWKS fetch + cache + `kid` selection, issuer/audience/exp/typ validation; introspection fallback only if JWKS is unavailable in the contract.
2. Ktor + Rust become resource servers; token issuance moves to the external authority; local session tables become mapping/cache rows (no new identities created locally).
3. Android: token storage stays Keystore-encrypted; refresh/revocation calls re-point to the external endpoints; logout clears local state and calls the authority's revocation.
4. RBAC: role claims mapped from the authority's role/group claims via an explicit mapping table; DB-backed permission checks retained as the enforcement point.
5. Email/verification/reset: delegated to the authority if the contract covers them; otherwise retained locally behind the existing routes with the owner's explicit transport decision.
6. Owner bootstrap: mapped to an authority admin flow (no local password issuance).
7. Migration/rollback: dual-verify window (accept old issuer only during the signed cutover window, never two active issuers), rollback = re-point verifiers only; no identity data migration without separate authorization.
8. Tests: contract vectors from the authority's JWKS (rotation, `kid` miss, alg confusion, expired/audience/issuer mismatches), revocation introspection cases, Android refresh/logout flows.

### 3.2 Historical Path B (custom authority ratified) — superseded by §2.3 unless the owner reverts

1. Ratify the existing implementation as authoritative (no rewrite); apply only the ratified §2.2 hardening items as small, tested changes.
2. Keep the accepted compatibility dispositions (M1 §5.4): email transport decision via OD-15; no wire changes.
3. Tests: the existing auth suites (Ktor fixtures verified by Rust tests, AEAD rotation/tamper, JWT claim validation) plus any ratified hardening tests; the 21 live-PG integration tests continue to cover the full auth matrix on the disposable instance.

### 3.3 Shared acceptance criteria (either path)

- Single active issuer provable at all times (configuration assertion + test).
- All 9 auth responsibilities pass their route-level tests on the disposable PG instance.
- Android refresh/logout safety tests pass.
- No identity/session/provider data deleted or migrated.
- Security review (threat list §6) signed off by the owner.

## 4. Token verification design (both paths)

- Current: HS256, strict exp/issuer; claims `sub`/`sid`/`role`/`jti`/`iat`/`exp` (`jwt.rs:85-97`).
- Path A adds: JWKS `kid` selection, `alg` allow-list (reject `none`/confusion), `aud`/`typ` enforcement, key-rotation cache TTL, revocation introspection per contract.
- Path B adds (if ratified): optional `aud`/`typ` claims, documented clock skew, key-id field for future rotation.
- Rate limiting on `/auth/login`, `/auth/register`, `/auth/refresh`, `/auth/forgot-password` remains a route-group concern already present in `router.rs` middleware.

## 5. Android integration requirements (either path)

- Keystore AES-GCM storage unchanged (`TokenManager.kt:46,121`); single-flight refresh unchanged (`PizzoraApiClient.kt:181-216`).
- Authority endpooints/issuer changes flow through `BuildConfig.API_BASE_URL` + `TransportSecurityPolicy` (no cleartext).
- Logout = local wipe + authority revocation call; token refresh must handle the authority's error semantics; no token ever logged.
- Session-scope transitions (`SessionTransitionCoordinator`) unchanged.

## 6. Security threats and mitigations

| Threat | Mitigation (status) |
|---|---|
| Token forgery/alg confusion | HS256 with strict validation; Path A adds JWKS `kid` + alg allow-list (design) |
| Refresh replay | Rotation + family/session revocation implemented both sides; reuse telemetry proposed |
| Credential stuffing | Route-group rate limits present; per-account lockout policy = owner decision |
| Session fixation | New session id per login; sid claim bound to session row |
| Password attacks | Argon2id with explicit params; parameter tuning = owner decision |
| Token leakage in logs | Redaction in `pizzora-config` (tested); Android never logs tokens |
| WS ticket replay | Single-use hashed tickets (Redis + PG fallback) |
| Second-issuer drift | Single-authority rule (B-2-style boundary); dual-verify only inside a signed cutover window |

## 7. Database implications

- **Superseded by the selected Better Auth RS architecture:** the framework **requires new authentication tables** (`user`, `session`, `account`, `verification`, plus enabled-plugin tables) — full design, ownership and migration proposal in `docs/RUST_PORT_M4_AUTH_SCHEMA.md` (§4, §7, §12). Additive only; no executable migration created in this planning task.
- Existing identity/session/provider records are preserved (no deletion/migration without explicit authorization).
- The accepted SQLx lineage `0001`–`0011` remains immutable; the proposed `0012`-series is additive design only.

## 8. Migration and rollback considerations

- Historical Path A: staged verifier swap (old issuer accepted only during the signed window), rollback = revert verifier configuration; Ktor and Rust must never both mint tokens in any active topology (M1 §9.3 coexistence rules).
- Selected Path C (Better Auth RS): additive schema (schema doc §12), rollback = re-point clients to the legacy endpoints and re-enable the legacy verifier for the signed compatibility window; Better Auth RS tables may remain dormant or be dropped by a later owner-approved migration (schema doc §16).
- Path B: rollback = revert any hardening commit; the authority itself is unchanged.
- Rollback authority statement must match the signed Q-04 outcome (Phase 9 §12.4).

## 9. Implementation authorization gate — **RESOLVED (planning only)**

The owner resolved the former gate on 2026-12-03 by selecting **Better Auth RS (native Rust) + SeaORM** (§0/§2.3) — a decision the earlier Path A/B framing did not enumerate. Per the current task's own scope:

1. **No implementation was performed.** The custom JWT/Argon2id/refresh implementations remain in place and authoritative-in-practice until the approved implementation task lands; they are **planned for retirement** after successful migration.
2. No identity/session/provider data was touched; no migration was created; no Cargo dependency was added; no CI/Railway/Android/Ktor change was made.
3. Deliverables on this branch: this reconciled plan and `docs/RUST_PORT_M4_AUTH_SCHEMA.md` (schema design, table inventory, entity fields, ownership, migration proposal, compatibility proofs required, open questions).
4. **Next step requires explicit owner approval** of the plan + schema (including the §10/§19 open decisions: alpha pin acceptance, table-name convention, migration runner, password strategy, plugin enablement, OD-15 email transport, compatibility window).

## 10. Explicitly unresolved owner decisions (unchanged by this audit)

| ID | Decision | Status |
|---|---|---|
| UD-09 / Q-04 / P9-B-01 | Better Auth framework selection | **RESOLVED (2026-12-03): Better Auth RS + SeaORM selected by the owner** (§0/§2.3); implementation authorization now gated on approval of the plan + schema documents (§9) |
| OD-15 | Email transport + retention/DLQ | Owner decision required |
| UD-08 | Ktor retirement timing | BLOCKED (separate approval) |
| UD-13 | Protected-data disposition / cutover | BLOCKED (separate approval) |
| §2.2 hardening parameters | Argon2 costs, lockout, concurrency, clock skew | Owner decision (only if Path B) |

## 11. What this branch contains

- `docs/RUST_PORT_M4_AUTH_PLAN.md` (this document) — the only artifact. **No authentication code, tests, migrations, or contracts were changed.** The 8-crate architecture, migration lineage `0001`–`0011`, and all prior phase work are untouched.
