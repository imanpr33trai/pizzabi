# PIZZORA — UD-06 Evidence Collection Guide (M2 Follow-up)

| Field | Value |
|---|---|
| Purpose | Concise owner/DBA guide to close the **UD-06** applied-migration-history blocker and to authorize a disposable PostgreSQL 18.6 verification environment |
| Date | 2026-12-02 |
| Authority | Owner accepted M2 as `COMPLETE WITH BLOCKERS`; this guide prepares the two remaining M2 prerequisites. **M2 stays blocked until both are satisfied.** |
| Detailed companions | `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` (full form, evidence sets A/B/C), `docs/UD06_MIGRATION_HISTORY_AUDIT.md` §11 (exact queries + expected checksums), `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md` (L0–L6 provenance ladder) |
| Lineage of record | **SQLx `0001`–`0011`** (owner-confirmed, immutable; SHA-384 values in §3 below match the migrator-accepted set) |
| Agent database access | **None.** All collection is owner/DBA-executed. No credentials are requested from or supplied to any agent. No SQL is executed by automation against shared environments. |

---

## 1. Collection rules (binding)

1. **Read-only, owner-executed only.** Wrap sessions in `BEGIN TRANSACTION READ ONLY;`; run only `SELECT`/`SHOW`/catalog queries. Never run `--migrate-only`, `--preflight-only`, Flyway, sqlx, `pg_dump`/`pg_restore`, or any DDL/DML against a shared environment.
2. **Never share secrets.** Do not paste passwords, connection strings, or tokens into evidence. Redact hostnames if policy requires, but keep a stable environment identifier.
3. **Capture raw output** with database identity, timestamp (UTC), executing role, and the exact command text — not a summary.
4. **Name a responsible owner/DBA per environment** and state which environments are disposable vs. must-be-preserved.

## 2. Evidence required per environment

Run the query set below on **each** of: (a) Railway staging PostgreSQL, (b) production project `bubbly-peace` PostgreSQL, (c) every backup/restore copy that could have received a PIZZORA migration. (Full query text: `UD06_MIGRATION_HISTORY_AUDIT.md` §11.3–§11.10.)

| # | Evidence | Query (condensed) | Decisive interpretation |
|---|---|---|---|
| E1 | Identity | `SELECT current_database(), current_user, inet_server_addr(), version(), now();` | Proves which environment the evidence describes |
| E2 | History-table existence | `SELECT to_regclass('public.flyway_schema_history'), to_regclass('public._sqlx_migrations');` | Absent both ⇒ candidate for the **declaration** (§3) |
| E3 | Flyway history | `SELECT installed_rank, version, checksum, success FROM flyway_schema_history ORDER BY installed_rank;` | Only versions 1–3 with CRCs `-1549990012 / -1701246598 / -1177665950` are acceptable; **any other Flyway version row is a finding** |
| E4 | SQLx history | `SELECT version, success, encode(checksum,'hex') FROM _sqlx_migrations ORDER BY version;` | Each row's SHA-384 must match §3's table; a row matching **nightly** `0004_custom_pizza_builder` (`614ce24c…`) vs **UI** `0004_product_toppings` (`db6a990c…`) decides the lineage; unknown hashes are lineage findings |
| E5 | Decisive cart FK check | `SELECT conname, pg_get_constraintdef(oid) FROM pg_constraint WHERE conrelid='public.cart_items'::regclass AND contype='f' AND (pg_get_constraintdef(oid) ILIKE '%cheese%' OR ILIKE '%sauce%');` | FK → `cheese_options`/`sauce_options` = nightly lineage; FK → `cheeses`/`sauces` = UI lineage; **both = mixed/manual history ⇒ DBA plan required** |
| E6 | Column check | `information_schema.columns` for `cart_items` modifier columns (`cheese_id`, `sauce_id`, `standard_topping_ids`, `half_and_half_config_id`, `half_and_half_left/right_topping_ids`) | Presence/absence corroborates E4/E5 |
| E7 | Table count/inventory | `\dt`-equivalent catalog query (count + list) | 51 UI-contract tables vs nightly's different inventory |
| E8 | Railway provenance (staging/production only) | From the Railway dashboard/CLI (owner): deployment list for `pizzabi` (SHAs + dates), whether a pre-deploy command ran, its log excerpt | Per `UD06_RAILWAY_MIGRATION_PROVENANCE.md`, Git establishes L0/L2 only; evidence is needed for **L1–L6** (config applied, command executed, exited 0, rows written, schema matches a lineage) |

**Verdict mapping:** UI-lineage rows only → record and plan coexistence/cutover against `0001`–`0011`. Nightly rows → conflicting lineage: stop, DBA plan + owner decision (UD-05 amendment scope). Mixed → same as nightly plus manual-change finding. No history tables/rows and no deployments carrying V4+ → declaration path (§3).

## 3. Alternative declaration (explicit)

If a shared environment has no applied PIZZORA migration history (E2 absent/empty **and** E8 shows no V4+-carrying deployment wrote rows), the owner may supply this signed declaration **instead of** full dumps — the detailed package remains the preferred evidence:

> **"No shared applied migration history exists."**
>
> I attest that, to the best of my authority and after read-only inspection, none of the following carries an applied PIZZORA SQLx or Flyway migration history — `_sqlx_migrations` or `flyway_schema_history` rows of any version — from any lineage (UI `0001`–`0011`, nightly `0004_custom_pizza_builder`, or any renumbered proposal): Railway staging PostgreSQL, production project `bubbly-peace` PostgreSQL, and all backup/restore copies in scope. Environments covered (identifiers): ___________. Collection date (UTC): ___________. Responsible owner/DBA: ___________. Signature/approval reference: ___________.
>
> Scope: this declaration covers applied **migration history only**; it does not authorize migration execution, data disposition (UD-13), or any M2/M11 activity beyond unblocking planning. If history is later discovered in a covered environment, this declaration is void and a DBA plan is required before any migration decision.

## 4. Authorized disposable PostgreSQL 18.6 verification environment

Requirement (M2 Gate C, made repeatable): an isolated, authorized instance for migrator verification and the 21 live integration tests. Proven recipe (executed successfully in M2):

```bash
# 1. Generate credentials out-of-band; store 0600; never commit or send to an agent.
openssl rand -hex 24 > ~/pizzora-m2-pgpass && chmod 600 ~/pizzora-m2-pgpass

# 2. Run isolated 18.6, loopback-only, no shared volumes.
docker run -d --name pizzora-m2-pg --restart=no \
  -e POSTGRES_PASSWORD="$(cat ~/pizzora-m2-pgpass)" -e POSTGRES_DB=postgres \
  -p 127.0.0.1:15432:5432 postgres:18.6

# 3. Verify: version 18.6, exactly one non-template database (empty).
docker exec pizzora-m2-pg psql -U postgres -tAc "SELECT version();"
docker exec pizzora-m2-pg psql -U postgres -tAc "SELECT count(*) FROM pg_database WHERE datistemplate=false;"

# 4. Supply to the verification harness (role must have CREATEDB — tests create ephemeral DBs).
export DATABASE_URL="postgresql://postgres:<password>@127.0.0.1:15432/postgres"
export TEST_POSTGRES_URL="$DATABASE_URL"

# 5. Teardown after use: docker rm -f pizzora-m2-pg  (and delete the password file)
```

Isolation checklist: loopback-only port; no shared volumes/networks; no production/staging/developer credentials reused; role is a fresh superuser local to the container; data is disposable by definition. **Authorization:** the owner names this instance as the approved verification environment (a one-line approval referencing this section suffices). If Docker is unavailable, an equivalent isolated VM/cloud instance with PostgreSQL 18.6 and identical isolation properties is acceptable.

## 5. Exact owner actions to unblock M2

| # | Action | Unblocks |
|---|---|---|
| 1 | Run §2's E1–E8 (or supply E8 dashboards/logs) for Railway staging **and** `bubbly-peace`, plus any backup copies — **or** sign the §3 declaration | UD-06 → M2 blocker closed (per environment) |
| 2 | Provide the raw outputs/attestation with identity, UTC timestamp, role, and command text (§1.3) | Verification of the evidence itself |
| 3 | Approve the disposable PostgreSQL 18.6 verification environment (§4 recipe or equivalent) | Standing authorized environment for M2-record re-verification and future live suites |
| 4 | (Only if nightly/mixed history is found) commission the DBA plan and record the UD-05 amendment decision | Any migration/coexistence/cutover planning |

Until 1–3 are received: **M2 remains `COMPLETE WITH BLOCKERS`**; shared-environment migration execution stays prohibited; isolated-instance verification remains valid and complete.

## 6. Non-goals

No M3 work; no application source changes; no Railway/migration/deployment changes; accepted lineage `0001`–`0011` untouched; no credentials requested from or provided to any agent; no SQL executed by automation against shared environments.