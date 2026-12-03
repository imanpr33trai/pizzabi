# PIZZORA — M4 Authentication & Authorization: Architecture Audit, Better Auth Feasibility Gate and Decision-Ready Plan

| Field | Value |
|---|---|
| Phase | **M4 — authentication and authorization** |
| Date | 2026-12-03 |
| Branch | `rust-m4-auth` @ `0b0190c407e02efbc29621b694cece9fea6f9ce3` (= tip of `ui-ux-changes`; includes merged M3 PR #43 and CI-repair PR #44) |
| Deliverable | Architecture audit + responsibility matrix + Better Auth feasibility + decision-ready implementation plan |
| **Implementation authorization gate** | **STOPPED — Q-04 (Better Auth Path A vs B) is unresolved. No authentication-authority change was made.** See §9 |
| Governing decisions | D9-11 (Better Auth mandatory, no competing custom authority), P9-AR-11 (path-neutral, no silent relabeling), Q-04 (blocking, unsigned), UD-09 (owner decision required), M1 §7 (custom authority preserved meanwhile), M1 §5.4 (compatibility dispositions) |
| Inputs verified at this HEAD | Rust `pizzora-auth` (9 modules), Ktor `AuthService.kt`/`JwtTokenProvider.kt`/`WsTicketService.kt`/`BootstrapOwner.kt`/`EmailDeliveryProvider.kt`, Android `TokenManager.kt`/`PizzoraApiClient.kt`, V1 identity tables, CI/logs (no Better Auth references in code) |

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

## 3. Decision-ready implementation plan (per signed outcome)

### 3.1 If Path A is signed (owner supplies the deployment contract)

1. Integrate a verifier in `pizzora-auth` (`jwt.rs` extension): JWKS fetch + cache + `kid` selection, issuer/audience/exp/typ validation; introspection fallback only if JWKS is unavailable in the contract.
2. Ktor + Rust become resource servers; token issuance moves to the external authority; local session tables become mapping/cache rows (no new identities created locally).
3. Android: token storage stays Keystore-encrypted; refresh/revocation calls re-point to the external endpoints; logout clears local state and calls the authority's revocation.
4. RBAC: role claims mapped from the authority's role/group claims via an explicit mapping table; DB-backed permission checks retained as the enforcement point.
5. Email/verification/reset: delegated to the authority if the contract covers them; otherwise retained locally behind the existing routes with the owner's explicit transport decision.
6. Owner bootstrap: mapped to an authority admin flow (no local password issuance).
7. Migration/rollback: dual-verify window (accept old issuer only during the signed cutover window, never two active issuers), rollback = re-point verifiers only; no identity data migration without separate authorization.
8. Tests: contract vectors from the authority's JWKS (rotation, `kid` miss, alg confusion, expired/audience/issuer mismatches), revocation introspection cases, Android refresh/logout flows.

### 3.2 If Path B is signed (custom authority ratified)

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

- **No migration required** for either path in M4: Path A adds no local identity tables (mapping/cache columns only if the contract demands — a migration would need explicit approval); Path B changes nothing.
- Existing identity/session/provider records are preserved (no deletion/migration without explicit authorization).
- The accepted SQLx lineage `0001`–`0011` remains immutable.

## 8. Migration and rollback considerations

- Path A: staged verifier swap (old issuer accepted only during the signed window), rollback = revert verifier configuration; Ktor and Rust must never both mint tokens in any active topology (M1 §9.3 coexistence rules).
- Path B: rollback = revert any hardening commit; the authority itself is unchanged.
- Rollback authority statement must match the signed Q-04 outcome (Phase 9 §12.4).

## 9. Implementation authorization gate — **STOPPED**

**Q-04 is unsigned.** The audit found **no evidence of any external Better Auth deployment** (§2.1), and no owner decision ratifies Path B (§2.2). Therefore, per this phase's own gate:

1. The custom JWT/Argon2id authority is **unchanged** — no replacement, no Better Auth placeholder, no mock integration.
2. No identity/session/provider data was touched.
3. No authentication behavior changed on this branch; the only artifact is this plan.
4. No database migration was created.

**Exact owner decision required (UD-09 / Q-04 / P9-B-01):**

> Select and sign one:
> - **Path A — external Better Auth deployment exists:** supply the §2.1 evidence contract (base URL, issuer, endpoints, JWKS/introspection, algorithms, `kid` rotation, audience, token-type claims, mobile flow, verification/SMTP handling, owner bootstrap, role mapping, signing keys, identity data boundary, Android flow proof). M4 implementation then proceeds per §3.1 within the contract's scope.
> - **Path B — no external deployment:** sign the explicit amendment of D9-11 ratifying the custom HS256/Argon2id authority as the single identity authority (with the §2.2 hardening list accepted, amended, or extended). M4 then proceeds per §3.2.
>
> Additionally decide (either path): OD-15 email transport (synchronous vs queued) and any §6 hardening parameter choices (Argon2 costs, lockout policy, session-concurrency limits).

## 10. Explicitly unresolved owner decisions (unchanged by this audit)

| ID | Decision | Status |
|---|---|---|
| UD-09 / Q-04 / P9-B-01 | Better Auth Path A vs B | **BLOCKED — owner decision required** (this document supplies the decision package) |
| OD-15 | Email transport + retention/DLQ | Owner decision required |
| UD-08 | Ktor retirement timing | BLOCKED (separate approval) |
| UD-13 | Protected-data disposition / cutover | BLOCKED (separate approval) |
| §2.2 hardening parameters | Argon2 costs, lockout, concurrency, clock skew | Owner decision (only if Path B) |

## 11. What this branch contains

- `docs/RUST_PORT_M4_AUTH_PLAN.md` (this document) — the only artifact. **No authentication code, tests, migrations, or contracts were changed.** The 8-crate architecture, migration lineage `0001`–`0011`, and all prior phase work are untouched.
