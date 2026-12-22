# M6-OPS-T07 — UD-06 Attestation Request Package (for owner/DBA review)

| Field | Value |
|---|---|
| Date | 2026-12-22 |
| Task | [M6-OPS-T07](../roadmap/tasks/M6-OPS-T07.md) — authorized scope: documentation/evidence-package preparation only (M6-OD-08 owner/DBA review path, approved 2026-12-21) |
| Baseline | Branch `rust-m4-auth`, HEAD `30b7eb1f587f8be2f5952536c97347e671c25e49` |
| Package type | **Attestation REQUEST package.** It attests nothing. UD-06 remains unattested until the owner/DBA returns evidence or explicit accepted declarations, which are recorded with provenance and dates |
| Prepared from | Existing repository records only. **No shared-environment access, no environment access of any kind, no migration, and no credential handling occurred or is requested of any agent** |

> **Read this first.** This package asks the **owner/DBA** to establish the applied migration history of shared environments. Agents compile and record; they never access environments. **UD-06 remains unattested until the returns in §6 are recorded. [M1-T07](../roadmap/tasks/M1-T07.md) remains `BLOCKED`, and T07 cannot complete yet.**

## 1. Purpose and scope

UD-06 asks whether any migration lineage was ever applied outside local, disposable databases. [BLOCKED.md](../roadmap/BLOCKED.md) records UD-06 as **OPEN — shared environments off limits**, and M2's owner-authorized disposable round **explicitly did not collect or settle this factual question** — per `RUST_PORT_M2_REPORT.md` §12.4, shared-environment migration history for Railway staging, `bubbly-peace`, and backups is "still unattested — by owner instruction it was not collected this round". Under the owner-approved M6-OD-08 review path ([M6-OD-08_UD06_EVIDENCE_PATH.md](../roadmap/decisions/M6-OD-08_UD06_EVIDENCE_PATH.md)), this package compiles the attestation request for owner/DBA review.

- **In scope:** the lineage reference set (§2), the shared-environment set as named in existing records (§3), the per-environment evidence checklist (§4), provenance/date requirements (§5), disposition options (§6), and return instructions (§7).
- **Out of scope:** any agent access to any environment, any migration anywhere, any production work, any code change, any credential handling, and any production-readiness or cutover authority.

## 2. Lineage of record (reference set)

**SQLx lineage — current and sole migrator.** `pizzora-db` is the **only** migration mechanism (`RUST_PORT_ARCHITECTURE.md`), using advisory lock **`884210001`**, with accepted lineage **`0001`–`0012`** (UD-05 confirmed at owner level; `0012` authorized additively under UD-11). The SQLx verifier rejects a checksum mismatch for any applied version and rejects any applied version absent from the embedded migrator, so applied history is decisive. **No down-migration files exist.**

| # | Migration file (reference set) |
|---|---|
| 0001 | `0001_core_schema.sql` |
| 0002 | `0002_seed_rbac_and_settings.sql` |
| 0003 | `0003_hot_path_indexes.sql` |
| 0004 | `0004_product_toppings.sql` |
| 0005 | `0005_cheeses.sql` |
| 0006 | `0006_sauces.sql` |
| 0007 | `0007_standard_toppings.sql` |
| 0008 | `0008_half_and_half.sql` |
| 0009 | `0009_cart_modifier_columns.sql` |
| 0010 | `0010_order_modifier_columns.sql` |
| 0011 | `0011_modifier_indexes.sql` |
| 0012 | `0012_cart_version_column.sql` |

**Flyway lineage — legacy Ktor baseline.** `V1__core_schema.sql`, `V2__seed_rbac_and_settings.sql`, `V3__hot_path_indexes.sql` are **byte-identical and immutable** (SHA-256-verified at M0); the Flyway verifier accepts only V1–V3 and rejects every other Flyway version.

## 3. Shared environments — owner/DBA-completable set

The relevant shared environments are **only as named in existing repository records**, principally the environment register of [UD06_OWNER_EVIDENCE_PACKAGE.md](../UD06_OWNER_EVIDENCE_PACKAGE.md) §3 (ENV-1…ENV-16), which the owner/DBA must **complete, correct, and confirm**:

- **ENV-10 — Railway staging PostgreSQL** (`pizzora-rust-staging-pg18` or the actual staging service name).
- **ENV-11 — Railway production `bubbly-peace` database** (project `bubbly-peace`, environment `production`; legacy Ktor production database).
- **ENV-12 — proposed fresh Rust production database** (`D9-04` target), if provisioned.
- **ENV-13 — CI ephemeral PostgreSQL** (confirm whether any database was retained).
- **ENV-14 — backups** of ENV-10/11/12/16 (backup host, object store, or snapshot identifier, with secrets redacted).
- **ENV-15 — restored copies and restore-test targets.**
- **ENV-16 — any other shared or owner-operated PostgreSQL** (VPS, managed PostgreSQL, Supabase, Neon, RDS, shared developer instance, etc.).

**This set is owner/DBA-completable.** Agents identified none of these environments by access; the names above come solely from existing repository records, and the owner/DBA completes, corrects, or extends the register (adding or removing environments) as part of the return. For completeness, the only databases with **documented** UI V4–V11 application history are **local disposable QA databases** (`pizzora_p8_check`, `pizzora_p8cli_fresh`, `pizzora_p8cli_adopt` in the Phase 8 container) — these are **not** shared environments and are listed only so the owner/DBA can distinguish them.

## 4. Per-environment evidence checklist (concrete)

For **each environment** in the completed register, the owner/DBA returns the following. Collection queries and safety rules are already provided in [UD06_OWNER_EVIDENCE_PACKAGE.md](../UD06_OWNER_EVIDENCE_PACKAGE.md) §4–§5 (read-only; never modify `_sqlx_migrations`, `flyway_schema_history`, or any schema object):

| # | Evidence item | What to return | Maps to |
|---|---|---|---|
| E-1 | **Database identity record** | Server version, database name/identifier, host class (shared/production/staging), and confirmation it is in the register | Owner package §4.1; audit §13.1(1)–(2) |
| E-2 | **Migration tool and version** | Which migrator applied history: Flyway, SQLx, both, or none/unknown — with tool version if known | Audit §13.1(3)–(4) |
| E-3 | **Applied migration set with versions/checksums as recorded** | Full `flyway_schema_history` rows (version, checksum, success flag) and/or full `_sqlx_migrations` rows (version, checksum, success), exactly as stored | Owner package §4.3–§4.4; audit §13.1(3)–(4) |
| E-4 | **Outbox/worker-family history per B-1/B-2** | Which worker family consumed the environment (Ktor `WorkerMain`, `pizzora-workers`, neither, unknown) and whether outbox/event rows from either family exist | Architecture B-1/B-2; §9.3 |
| E-5 | **Application dates** | When migrations were applied (row timestamps or deployment dates) | Audit §13.1 provenance |
| E-6 | **Operator/administrator identity** | Named by the **owner/DBA** — agents never infer or supply this | M6-OD-08 §4(3) |
| E-7 | **Backup/restore records touching the schema** | Backup host/object store/snapshot identifiers (secrets redacted) and any restore events | Owner package ENV-14/ENV-15; audit §13.1(7) |
| E-8 | **Schema drift** | Schema discriminators, the `cart_items` foreign-key target (UI `cheeses`/`sauces` vs global `cheese_options`/`sauce_options`), and table count/inventory versus the lineage | Owner package §5; audit §13.1(5) |

## 5. Required provenance/date fields for every returned item

Every returned evidence item or accepted declaration must carry, or it is **not accepted** as UD-06 attestation:

1. **Who** produced it (named owner or DBA).
2. **Which environment** it was produced against (register identifier).
3. **When** it was produced (date, and time where relevant).
4. **From what source record** (query output, console session, backup catalog, deployment log — named).

## 6. Per-environment disposition options

For each environment in the completed register, the owner/DBA records exactly one disposition:

| Disposition | Meaning |
|---|---|
| **Returned evidence** | The E-1…E-8 items were collected and returned (read-only), with provenance/date fields complete. |
| **Accepted declaration** | The owner/DBA records an **explicit accepted declaration** for the environment (e.g., "no PIZZORA schema ever existed here" or "history is X, accepted as recorded") — an owner/DBA statement, **not agent work**. |
| **Recorded unknown** | The environment cannot be evidenced; the unknown is recorded explicitly and carried as an open limitation (it cannot be silently dropped). |

## 7. Return instructions and redaction/credential safety

1. **Return path:** provide the completed register, checklist outputs, and dispositions through the orchestrator channel (`w1:p3`), for recording against this package and T07.
2. **Read-only collection only:** use the query templates in [UD06_OWNER_EVIDENCE_PACKAGE.md](../UD06_OWNER_EVIDENCE_PACKAGE.md) §4–§5; **do not modify `_sqlx_migrations`, `flyway_schema_history`, or any schema object**; do not run migrations anywhere.
3. **Redaction and credential safety:** **do not return credentials, connection strings with credentials, or secret values**; redact secrets from any output before returning; data minimization rules in the owner package §2.3 apply. Agents never receive shared-environment credentials.
4. **No environment mutation:** the collection is read-only by design; no pre-deploy command, migration, or maintenance operation should be triggered to produce evidence.

## 8. Explicit non-attestation and gating statement

- **This package does not attest anything.** It is a request for owner/DBA review.
- **UD-06 remains unattested until the §6 returns are recorded** with complete provenance/date fields.
- **[M1-T07](../roadmap/tasks/M1-T07.md) remains `BLOCKED`**, and **T07 cannot complete yet** — its deliverable at this stage is this request package, not a settled UD-06 answer.
- **No shared-environment access, migration, production work, code change, or credential handling** occurred in preparing this package, and **none is authorized** by it.
- **No production-readiness or production-cutover authority** arises from this package. **T08 remains gated** on its full input set, and **M6-OD-09 remains separate and unaffected**.

## 9. Historical evidence preserved by citation

- [UD06_MIGRATION_HISTORY_AUDIT.md](../UD06_MIGRATION_HISTORY_AUDIT.md) — audit dated **2026-11-28** (header field), with its §15 Railway deployment-record provenance **addendum dated 2026-11-29**; verdict **`UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`**; §13.1 resolution criteria (owner/DBA attestation per non-local database, identity records, history-table rows matching known checksums or absent, schema discriminators and `cart_items` FK agreement, disposable/preserve statement, no unexplained database or backup) are the source of this package's checklist mapping.
- [UD06_RAILWAY_MIGRATION_PROVENANCE.md](../UD06_RAILWAY_MIGRATION_PROVENANCE.md) — the L0–L6 state model (configuration/applied/deployment/command/success/history-rows/schema-match); the audit establishes **L0 and parts of L2 only**, not L1 or L3–L6 for any shared database.
- [UD06_OWNER_EVIDENCE_PACKAGE.md](../UD06_OWNER_EVIDENCE_PACKAGE.md) — the existing collection instrument: environment register ENV-1…ENV-16, evidence sets A (identity/history), B (schema discriminators), C (manual change/UI V4–V11 attestation), and safety/data-minimization rules.
- `RUST_PORT_M2_REPORT.md` §B/§12 — UD-06 attestation PARTIAL (shared-environment attestation missing, documented not guessed); no shared database was ever contacted; UD-06 history deliberately uncollected by owner instruction.
- [M1-T07](../roadmap/tasks/M1-T07.md) — `BLOCKED`; disposable M2 completion does not satisfy the broader legacy scope.
- [M6-OD-08_UD06_EVIDENCE_PATH.md](../roadmap/decisions/M6-OD-08_UD06_EVIDENCE_PATH.md) — the approved owner/DBA review path authorizing this package.
- [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md) — sole SQLx migrator with advisory lock `884210001`; Flyway V1–V3 byte-identical and immutable; Railway production `bubbly-peace` untouched by port work; boundary rules B-1/B-2; §9.3/§13 rollback boundaries.

## 10. Scope and exclusions

- **In scope:** this request package only — lineage reference set, environment register pointer, evidence checklist, provenance requirements, disposition options, and return instructions.
- **Out of scope:** any agent access to any environment; any migration execution anywhere; any production work; any code, test, or CI change; any credential handling; any production-readiness or cutover authority; any M6-OD-09 advancement; any task-status edit.
- **Preservation:** all historical evidence is preserved by citation to the named records; nothing is restated as newly performed, and no environment, operator, date, credential, or fact is invented.

## 11. Sources inspected (existing repository records only)

[UD06_OWNER_EVIDENCE_PACKAGE.md](../UD06_OWNER_EVIDENCE_PACKAGE.md) · [UD06_MIGRATION_HISTORY_AUDIT.md](../UD06_MIGRATION_HISTORY_AUDIT.md) · [UD06_RAILWAY_MIGRATION_PROVENANCE.md](../UD06_RAILWAY_MIGRATION_PROVENANCE.md) · `RUST_PORT_M2_REPORT.md` · [M1-T07](../roadmap/tasks/M1-T07.md) · [M6-OPS-T07](../roadmap/tasks/M6-OPS-T07.md) · [M6-OD-08_UD06_EVIDENCE_PATH.md](../roadmap/decisions/M6-OD-08_UD06_EVIDENCE_PATH.md) · [BLOCKED.md](../roadmap/BLOCKED.md) · [RUST_PORT_ARCHITECTURE.md](../RUST_PORT_ARCHITECTURE.md) · migration inventory `rust/crates/pizzora-db/migrations/0001…0012` (existence verified; not executed) · Flyway files `backend/src/main/resources/db/migration/V1–V3` (existence verified; not executed)
