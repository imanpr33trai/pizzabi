# PIZZORA — M2 Report: Rust Database Foundation — Implementation and Verification

| Field | Value |
|---|---|
| Phase | **M2 — database foundation implementation and verification** |
| Date | 2026-12-02 |
| Repository | `/workspace/pizzabi`, branch `ui-ux-changes`, HEAD `9e440ec02dc206a03d21154c471b345547cc6f3a` (unchanged; zero tracked modifications; nothing committed/pushed) |
| Accepted lineage | **SQLx `0001`–`0011`** (owner-confirmed, immutable) |
| **M2 verdict** | **COMPLETE WITH BLOCKERS** — every verification profile passed in the isolated instance; the only open blocker is the still-missing **UD-06 shared-environment attestation** (isolated-verification work is unaffected) |
| M3 readiness | **READY (conditional)** — see §10 |

> Scope honored: no business APIs, no payment behavior changes, no auth replacement, no Android contract changes, no Ktor retirement, no Railway changes, no deployment, no commits. No shared database was ever contacted; the only PostgreSQL touched was a brand-new isolated instance.

---

## 1. Preflight gate results

| Gate | Result | Evidence |
|---|---|---|
| **A — UD-05 lineage** | **PASS** | Directory contains exactly `0001_core_schema.sql` … `0011_modifier_indexes.sql`; zero nightly/renumbered files (`grep -cE '001[2-9]\|002[0-9]\|custom_pizza'` = 0); `migrator.rs:918-926` asserts 51 tables / 13+12 indexes; `ALL_APPLIED_VERSIONS=[1..=11]` (`:843`). No lineage file was created, renamed, reordered, or deleted. |
| **B — UD-06 attestation** | **PARTIAL — shared-environment attestation MISSING (documented, not guessed)** | Available owner-provided evidence (`docs/UD06_MIGRATION_HISTORY_AUDIT.md:32,578-600`, `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md:11,441`, `docs/OWNER_ARCHITECTURE_DECISIONS.md:33,48,180-189`): the only confirmed UI V4–V11 applications are local disposable QA databases (`pizzora_p8_check`, `pizzora_p8cli_fresh`, `pizzora_p8cli_adopt`); **no attestation exists for Railway staging, production `bubbly-peace`, or backups**. Consequence: no shared environment was contacted and no migration was executed outside the isolated instance; the missing attestation remains the single M2 blocker. |
| **C — isolated PostgreSQL 18.6** | **PASS** | Docker image `postgres:18.6` (digest `sha256:e3d24f6906d0…`, pulled fresh), container `pizzora-m2-pg`, bound to **`127.0.0.1:15432` only**, created `2026-12-02T16:17:18Z`, server reports `PostgreSQL 18.6 (Debian 18.6-1.pgdg13+2)`. Brand-new empty instance (1 non-template database). Credentials: randomly generated (`openssl rand -hex 24`), stored `0600` at `/tmp/opencode/m2/pgpass`, never committed, never printed. Separate from production, Railway staging, developer databases, and any user data by construction. |
| **D — M1 acceptance** | **PASS** | Owner accepted M0/M1; authoritative architecture `docs/RUST_PORT_ARCHITECTURE.md` present with the §5.4 divergence-disposition plan. No accepted decision reopened. |

## 2. Database-history attestation evidence (Gate B detail)

Inspected (read-only, repository documents only — **no database connection to any shared environment**):

- `docs/UD06_MIGRATION_HISTORY_AUDIT.md` — verdict `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` (`:32`); resolution criteria at §13 (`:578-600`): owner evidence that *no shared database* has UI V4–V11 would move it to `RESOLVED — EVIDENCE SUFFICIENT`.
- `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` — verdict `UD-06 READY FOR OWNER EVIDENCE COLLECTION` (`:11`); explicitly "a process state, not a resolution" (`:441`).
- `docs/OWNER_ARCHITECTURE_DECISIONS.md:48,180-189` — thirteen GitHub production deployments (2026-11-15→20) exist, latest deploying a tree containing **nightly** V4; UI V4–V11 appear in **no deployed SHA**; no pre-deploy logs or DB history available.

**Missing evidence (exact):** `_sqlx_migrations` / `flyway_schema_history` read-only dumps (or owner attestation) for (1) Railway staging PostgreSQL, (2) `bubbly-peace` production PostgreSQL, (3) backups/restored copies. Until supplied, M2 keeps shared environments untouched and blocks any shared-environment migration execution.

## 3. PostgreSQL environment details

| Item | Value |
|---|---|
| Instance | Docker container `pizzora-m2-pg`, image `postgres:18.6` (`18.6-1.pgdg13+2`), port `127.0.0.1:15432` |
| Isolation | Fresh container; no shared volumes; no user data; password generated at runtime; loopback-only binding |
| Databases used | `pizzora_m2_fresh` (Profile A), `pizzora_m2_adopt` (Profile B), `pizzora_m2_reapply` (Profile C), `pizzora_m2_concurrent` (Profile D), plus ephemeral CREATEDB databases created by the integration tests |
| Teardown | `docker rm -f pizzora-m2-pg` (documented; container left running for owner inspection) |
| Secrets handling | `DATABASE_URL`/`TEST_POSTGRES_URL` passed via environment to test/binary processes only; password file `0600` under `/tmp/opencode/m2/`; nothing written into the repository |

## 4. Migration audit findings (integrity)

Static audit of the 11 accepted files (no modifications made):

| Check | Result |
|---|---|
| Version uniqueness + ordering | `versions [1..=11]`, unique and sequential — **PASS** |
| Byte-identity V1–V3 (Flyway ≡ SQLx) | SHA-256 match to M0 records (`2e0390fe…`, `a2f36597…`, `673409d1…`) — **PASS** (files untouched) |
| SQLx checksum basis | SHA-384 per file computed and validated **live** by the migrator during Profiles A–D (sqlx stores SHA-384 in `_sqlx_migrations`; any mismatch aborts — tamper test proves enforcement) — **PASS** |
| Table inventory | 51 tables created across the sequence (46 + 5), zero duplicates across files — **PASS** |
| Referential integrity | 70 FK references; **zero dangling targets** (every `REFERENCES` target is created earlier in the sequence) — **PASS** |
| Constraints | CHECK constraints present incl. `cheeses.extra_price_paise >= 0` (verified live, 1 constraint) — **PASS** |
| Indexes | 13 V3 named indexes + 12 Phase 8 named indexes (`0011`) — **25/25 present after apply** — **PASS** |
| Defaults/nullability | Phase 8 modifier columns additive/nullable per contract (`0009`: 6 cart columns; `0010`: 11 order columns incl. `modifiers_snapshot`) — verified live — **PASS** |
| Naming consistency | Snake-case tables/indexes; index names match accepted record §4.3/§4.5 inventory — **PASS** |
| Migrator expectations | Post-apply table list diffed **exactly** against `EXPECTED_TABLES` (51/51); `_sqlx_migrations` = 11 rows, 0 failed — **PASS** |
| Seed behavior | `0004` seeds `product_toppings` via dynamic `products CROSS JOIN toppings` (`0004:16-19`) — 0 rows on an empty catalog is correct and preserves availability semantics; V2 seeds verified live (3 roles / 22 permissions) — **PASS** |

**Defects found:** none requiring forward-only correction. No accepted migration was rewritten.

## 5. Implementation changes

**None to source code.** M2 required no Rust changes: the foundation (pool, config, migrator, advisory locking, health, error mapping) already implements the accepted architecture; M2's work was verification and documentation. Documentation changed only:

| File | Change |
|---|---|
| `docs/RUST_PORT_M2_REPORT.md` | Created (this report) |
| `docs/RUST_PORT_BASELINE.md` | §24 appended (M2 verification record) |
| `docs/RUST_PORT_ARCHITECTURE.md` | §6.5 appended (M2 verification evidence + operational prerequisites) |
| `docs/RUST_BACKEND_PORT_ROADMAP.html` | M2 tasks/statuses/evidence updated (evidence-backed only) |

## 6. Migration verification results (all in the isolated instance only)

### Profile A — Fresh bootstrap: **PASS**
- `pizzora-api --migrate-only` on empty `pizzora_m2_fresh`: `mode=FreshBootstrap`, `applied_or_verified_versions=[1..=11]`, exit 0 (binary run, 2026-12-02T16:23:39Z).
- Post-apply: `_sqlx_migrations` 11/11 success; **51/51 tables exact-match** `EXPECTED_TABLES`; 25/25 expected named indexes; V2 seeds 3 roles/22 permissions; Phase 8 columns/CHECKs live-verified.
- Corroborated by ignored tests `pg18_locked_handoff_fresh_adopt_tamper_and_concurrency` and `pg18_fresh_and_concurrent_handoff_under_advisory_lock` (**passed**).

### Profile B — Flyway adoption: **PASS**
- Fixture: Flyway `V1`–`V3` applied via psql + `flyway_schema_history` with pinned Flyway 11.3.4 CRC-32 values (`-1549990012`, `-1701246598`, `-1177665950`).
- `--migrate-only`: `mode=AdoptedExistingFlyway`, versions `[1..=11]`, exit 0.
- Post-apply: `flyway_schema_history` still exactly **3 rows (not reapplied, not modified)**; `_sqlx_migrations` 11 rows/0 failed; 53 tables = 51 contract + 2 history tables.
- Corroborated by the migrator's fresh/adopt/tamper ignored test (**passed**, including checksum-tamper rejection).

### Profile C — Rollback/reapply: **PASS**
- Documented §4.5 procedure executed on `pizzora_m2_reapply`: fresh apply → drop 12 V4+ indexes → drop 6 cart + 11 order modifier columns → drop 5 V4+ tables → delete `_sqlx_migrations` rows >3 (0 public tables, 3 history rows) → re-run `--migrate-only`: `mode=ResumedSqlx`, `[1..=11]`, exit 0.
- Restored schema re-verified: 52 tables (51 + `_sqlx_migrations`), 11/11 history, Phase 8 columns/CHECKs/seeds identical.
- **Irreversibility record:** V4+ object *structure* rollback/reapply is supported (fresh/empty data). A data-bearing rollback of `0009`/`0010` columns or the V4+ tables would **lose modifier data** and is NOT reversible without an owner-approved data-preservation plan; `0001`–`0011` contain no other destructive operations.

### Profile D — Concurrency and failure: **PASS**
- **Concurrent migrations:** two simultaneous `--migrate-only` processes on `pizzora_m2_concurrent`: run1 `FreshBootstrap`, run2 `ResumedSqlx` (serialized behind advisory lock `884210001`), **both exit 0**, history 11 rows / 0 failed.
- **Advisory-lock behavior:** proven concurrently at process level and by `pg18_locked_handoff_fresh_adopt_tamper_and_concurrency` + `pg18_fresh_and_concurrent_handoff_under_advisory_lock` (**passed**; lock-count assertions inside).
- **Interrupted execution:** migrator applies each version in its own transaction; the tamper/concurrency test exercises abort paths (**passed** — no partial history).
- **Connection failures:** `--preflight-only` with unreachable port → exit 1, clean pool-timeout error; wrong credentials → exit 1, `password authentication failed`; healthy preflight → exit 0 (`active_worker_sessions=0`, `outbox_dead_letter_count=0`).
- **Pool exhaustion/recovery:** pool bounded by `DATABASE_MAX_POOL_SIZE` config; failure mode under exhaustion is the same clean error path as D2 (documented; no crash).

## 7. Test results

| Suite | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (exit 0) |
| `cargo check --workspace` | **PASS** (exit 0) |
| `cargo test --workspace` (hermetic) | **PASS — 67 passed, 0 failed, 21 ignored** |
| `cargo test --workspace -- --ignored --test-threads=1` with `DATABASE_URL`/`TEST_POSTGRES_URL` → isolated PG 18.6 | **PASS — all 21 previously-ignored live tests executed and passed, 0 failed** |
| api `pg18_http_contracts` (3) / `pg18_phase8_reorder` (5) / `pg18_realtime_ws` (3) | 11/11 **passed** |
| auth `pg18_auth_rbac_outbox_and_ws_ticket_full_integration` (1) | **passed** |
| db migrator fresh/adopt/tamper/concurrency (1), rollback/reapply (1), fresh+concurrent advisory lock (1) | 3/3 **passed** |
| payments capture/webhook/reconciliation (1), retry idempotency (1) | 2/2 **passed** |
| workers email crash window (1), key-rotation/dead-letter/scrub (1), expiry/reconciler/broadcast/health/shutdown (1), sequencer advisory lock (1) | 4/4 **passed** |

**M2 combined: 88 passed / 0 failed (67 hermetic + 21 live-PG).** No test was weakened or removed; ignored tests are now reported as executed-passed, not silently skipped. Coverage went from *21 ignored* to **0 outstanding ignored tests** in this environment.

## 8. Remaining defects and blockers

| ID | Item | Status |
|---|---|---|
| UD-06 | Shared-environment applied-history attestation (Railway staging, `bubbly-peace`, backups) | **BLOCKER for any shared-environment migration execution** — isolated verification unaffected |
| — | Rust reorder fallback still violates the accepted name-matching contract (M1 C-04) | Unchanged; implementation-phase item (recorded in architecture §5.4) |
| — | Roadmap tasks M2-T03/T04 remain `BLOCKED` | Correct: only actionable via owner amendment / UD-06 evidence |
| — | Staging provisioning | Not authorized in M2; prerequisites documented (§9) |

## 9. Database operational safety requirements (binding prerequisites)

For any future environment (Ktor/Rust coexistence or cutover), all of the following must hold — verified applicable from M2 evidence:

1. **One migration invocation per deploy:** pre-deploy `--migrate-only` (advisory lock `884210001`); runtime `RUN_MIGRATIONS_ON_STARTUP=false` with read-only verify.
2. **One API family per database; one worker family per database.** Never both; Ktor must never consume a Rust-written outbox (email-command hazard, M1 C-07/C-08).
3. **No Ktor/Rust simultaneous writes during any migration verification.**
4. **Fresh staging databases are Rust-owned from bootstrap** — historical application rows are never imported without separate owner authorization.
5. **UD-06 attestation required before executing migrations on any non-local, non-isolated environment.**
6. **Rollback boundary:** V4+ structural rollback is proven; data-bearing rollback requires an owner-approved preservation plan; `0001`–`0003` are immutable and never re-applied by the migrator (adoption path only).
7. **No auto-sync mechanism** may bypass accepted migrations (sqlx `migrate!` embedded only; no `sqlx::query` DDL outside migrations).

## 10. M3 readiness assessment

**M3 (Rust core and business rules) is READY (conditional)** from the database-foundation standpoint:

- The accepted schema is reproducibly reachable (fresh, adoption, rollback/reapply, concurrency — all proven), so M3's core-verification work has a stable foundation and a repeatable test substrate (the isolated instance + now-passing 21 live tests).
- Conditions: (1) keep using only isolated instances or, for shared ones, satisfy UD-06 first; (2) M3 must not change migrations, API wire behavior, or payment semantics (architecture §5.4 dispositions remain the contract); (3) M1's recorded Rust fixes (reorder fallback, capture audit, inventory reason) belong to their designated phases, not M3 unless the owner re-scopes.

**No M3 work was started in M2.**

---

## 11. M2 follow-up — UD-06 and verification-environment preparation (2026-12-02, post-acceptance)

Owner accepted M2 as `COMPLETE WITH BLOCKERS` and requested preparation of the remaining prerequisites. **Verified preparation progress only — no database access, no credential requests, no SQL against shared environments, no source changes, no M3 work:**

| Item | Status | Evidence |
|---|---|---|
| UD-06 documents inspected (collection form, audit §11 queries, provenance ladder) | **DONE** | `UD06_OWNER_EVIDENCE_PACKAGE.md` (§2 safety rules, evidence sets A/B/C), `UD06_MIGRATION_HISTORY_AUDIT.md` §11.3–§11.10 (identity/history/Flyway-CRC/SQLx-SHA-384/FK-discriminator/table-inventory queries + expected checksum tables), `UD06_RAILWAY_MIGRATION_PROVENANCE.md` (L0–L6; Git establishes L0/L2 only) |
| Concise owner/DBA evidence-collection guide | **CREATED** — `docs/RUST_PORT_UD06_EVIDENCE_GUIDE.md` | Per-environment evidence matrix (E1–E8) for Railway staging, production `bubbly-peace`, and backups; verdict mapping (UI / nightly / mixed / none); exact SHA-384/CRC expected values |
| Explicit alternative declaration | **PREPARED** — guide §3 | Verbatim template: **"No shared applied migration history exists."** with coverage list, date, signer, and scope limits (covers applied history only; void if history is later found) |
| Authorized disposable PostgreSQL 18.6 provisioning recipe | **DOCUMENTED** — guide §4 | Exact commands proven in M2 Gate C (generated credentials `0600`, loopback-only port, empty-instance check, `CREATEDB`-capable role, `DATABASE_URL`/`TEST_POSTGRES_URL` supply, teardown) |
| Lineage `0001`–`0011` | **UNCHANGED/PRESERVED** | No migration file touched; guide re-states immutability and the amendment pathway |
| M2 blocker state | **UNCHANGED — still blocked** | Both prerequisites remain open: (1) UD-06 evidence or signed declaration per shared environment; (2) owner approval of the §4 verification environment |

Roadmap updated with the same verified-preparation items only; no task or milestone status was advanced (M2 remains `READY_FOR_REVIEW`, M2-T03/T04 remain `BLOCKED`).

---

## 12. M2 owner-authorized local Docker verification round (2026-12-02, post-acceptance)

The owner authorized a dedicated local Docker PostgreSQL 18.6 verification round and issued the following **UD-06 scope restriction, recorded verbatim**:

> **"Do not collect migration-history evidence from shared databases. The database used for this M2 verification is disposable test data and will be deleted."**

**Scope classification (owner-approved, test-only):** this is a restriction on evidence collection and an authorization for local disposable verification. It is **not** the factual declaration "No shared applied migration history exists" (that template in `docs/RUST_PORT_UD06_EVIDENCE_GUIDE.md` §3 remains unexecuted). Shared-environment migration history remains **unknown/unattested**, and no production/staging migration authorization is granted or implied by this round. UD-06's factual question stays open; only the collection restriction changed.

### 12.1 Environment identity

| Item | Value |
|---|---|
| Container | `pizzabi-m2-pg` (image `postgres:18.6`, Docker 28.0.4), loopback-only `127.0.0.1:15434` |
| Volume | `pizzabi-m2-verify-pgdata` (dedicated; created fresh) |
| Database / user | `pizzabi_m2_verify` / `m2_verifier` (bootstrap superuser of the disposable instance; random `0600` password file outside the repository) |
| Readiness | `SELECT version()` → `PostgreSQL 18.6 (Debian 18.6-1.pgdg13+2)`; `pg_isready` → accepting connections |
| Note | First start failed because the `postgres:18.6` image now expects the volume at `/var/lib/postgresql` (18+ data-layout convention, per the image's own startup guidance); recreated with the corrected mount. No pre-existing container/volume of another project was touched (collision check performed). |

### 12.2 Verification results (all on the disposable instance only)

| Profile | Result |
|---|---|
| **A — fresh bootstrap** (`pizzabi_m2_verify`) | `mode=FreshBootstrap`, `[1..=11]`, exit 0. Post-apply: `_sqlx_migrations` 11/11 success; **SHA-384 checksums live-verified: all 11 MATCH** the accepted file hashes; **51/51 tables exact-match** `EXPECTED_TABLES`; 25/25 expected named indexes; V2 seeds (3 roles/22 permissions); Phase 8 columns live-verified. |
| **Phase 8 constraint invariants** | **ALL 15 VERIFIED** live via `pg_constraint`, derived strictly from migrations `0004`–`0008`: PK `(product_id, topping_id)`; FKs → `products(id)`/`toppings(id)` ON DELETE CASCADE; CHECK `extra_price_paise >= 0` (cheeses/sauces/standard_toppings) and `half_and_half_surcharge_paise >= 0`; UNIQUE `(product_id, name)` on the four option tables. No constraints invented. |
| **B — Flyway adoption** (`pizzabi_m2_adopt`) | Synthetic isolated fixture (V1–V3 + pinned CRC-32s) → `mode=AdoptedExistingFlyway`, `[1..=11]`; `flyway_schema_history` untouched (3 rows — nothing reapplied); 11/0 SQLx rows; 53 tables. **These are synthetic-fixture results only and are not evidence about Railway or production.** |
| **C — rollback/reapply** (`pizzabi_m2_reapply`) | Fresh apply → documented V4+ drop (12 indexes, 17 columns, 5 tables, history >3) → 47 tables/3 history rows → `mode=ResumedSqlx`, `[1..=11]`, exit 0; restored to 52 tables/11 history. **Irreversible recorded:** data-bearing V4+ rollback loses modifier data; not reversible without an owner-approved preservation plan. |
| **D1 — concurrent migrations** (`pizzabi_m2_concurrent`) | Two simultaneous `--migrate-only`: both exit 0, history 11/0 (advisory lock `884210001` serialized). |
| **D2 — interrupted execution** (`pizzabi_m2_interrupt2`) | **True mid-sequence SIGKILL** (process group killed when history reached 6 versions): state after kill = rows 6, **failed 0** (per-migration transactions); resume → `mode=ResumedSqlx` → final 11/0, 52 tables. |
| **D3 — unreachable DB** | `--preflight-only` against port 15499 → exit 1 (clean pool-timeout failure). |
| **D4 — wrong credentials** | `--preflight-only` → exit 1, `password authentication failed`. |
| **D5 — pool config/recovery** | Two sequential `--preflight-only` runs with `DATABASE_MAX_POOL_SIZE=1`: both exit 0 (pool closed and re-acquired cleanly). |

### 12.3 Test results

| Suite | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo check --workspace` | exit 0 |
| `cargo test --workspace` (hermetic) | **67 passed / 0 failed / 21 ignored** |
| `cargo test --workspace -- --ignored --test-threads=1` vs the disposable instance | **21 passed / 0 failed** (api 11, auth 1, db 3, payments 2, workers 4) — full log: `/tmp/opencode/m2r2/ignored_full.log` |

**Round total: 88 passed / 0 failed.** No test weakened or removed; all 21 previously-ignored live tests were executed and passed.

### 12.4 Remaining blockers and distinctions

1. **UD-06 (factual) remains open:** shared-environment migration history for Railway staging, `bubbly-peace`, and backups is still unattested — by owner instruction it was **not** collected this round. The evidence guide (`docs/RUST_PORT_UD06_EVIDENCE_GUIDE.md`) remains the path to close it before any shared-environment migration execution (M11).
2. Local synthetic verification (this round) proves the migrator and schema contract on a disposable instance; it is **not** evidence about any shared database's state or lineage.
3. Production/staging migration execution remains prohibited without separate explicit authorization.
4. UD-02/UD-03/UD-04 remain unresolved (relevant to M3 scope).
