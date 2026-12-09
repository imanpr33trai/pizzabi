# UD-06 — Railway Migration Execution Provenance

| Field | Value |
|---|---|
| Document type | Read-only repository and GitHub deployment-record provenance audit |
| Audit date | 2026-11-29 |
| Baseline | `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Companion audit | `docs/UD06_MIGRATION_HISTORY_AUDIT.md` |
| Owner collection package | `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` |
| UD-06 decision status | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| Provenance verdict | `UD-06 READY FOR OWNER EVIDENCE COLLECTION` |
| Database access | None |
| Railway mutation or log access | None |

> **Core distinction.** This report separates six states that are routinely conflated: (L0) migration configuration exists in Git; (L1) that configuration was applied to a Railway service; (L2) a deployment occurred; (L3) the pre-deploy command executed; (L4) the command exited successfully; (L5) migration rows were written; and (L6) the resulting schema matches a named lineage. This audit establishes L0 and parts of L2 only. It does not establish L1, L3, L4, L5, or L6 for any shared database.

---

## 1. Purpose, scope, and non-authorization

### 1.1 Question

UD-06 asks whether the UI V4–V11 migration lineage was ever applied outside the local, disposable Phase 8 QA databases. The Railway-specific question is narrower:

1. Did any Railway deployment carry a commit containing UI V4–V11?
2. Did any Railway service have a pre-deploy migration command configured?
3. Is there evidence that the command executed and succeeded?
4. Is there evidence that the target database recorded UI V4–V11 or any other V4+ lineage?

### 1.2 In scope

- Exact-SHA inspection of `.railway/`, `infra/`, `rust/crates/pizzora-db/migrations/`, and `backend/src/main/resources/db/migration/`.
- Git history and ancestry for the production deployment commits.
- Non-Railway Compose/systemd production definitions that could run the same one-shot migration command.
- Read-only GitHub deployment records and statuses created by `railway-app[bot]`.
- GitHub Actions workflow definitions that build images, run smoke databases, or could deploy to Railway.
- Runbook statements about the intended production migration handoff and rollback.

### 1.3 Out of scope and not performed

- No connection to Railway staging, `bubbly-peace` production, the proposed fresh production database, any backup, or any restored copy.
- No `_sqlx_migrations` or `flyway_schema_history` query.
- No Railway CLI, API token, dashboard session, build log, pre-deploy log, or service-level deploy log was available or used.
- GitHub Container Registry package listing was unavailable (HTTP 403; the available token lacks `read:packages`), so published image digests were not enumerated.
- No secret, connection string, environment variable value, or application row was read.
- No deployment, migration, rollback, backup, restore, configuration apply, or Railway mutation was performed.
- No commit, push, merge, rebase, cherry-pick, reset, branch operation, or pull request was performed.

### 1.4 Non-authorization

This report does not approve UD-05, does not authorize V12–V19, does not authorize a production or staging migration, and does not declare UD-06 resolved. It establishes that the repository-side investigation is complete enough to hand the remaining questions to an owner or DBA.

---

## 2. Evidence sources and confidence ladder

### 2.1 Sources inspected

| Source | What it can prove | What it cannot prove | Confidence |
|---|---|---|---|
| Git tree at exact SHAs | Which migration files and Railway configuration existed at a commit | Whether the commit was deployed, or whether its configuration was applied | `VERIFIED` |
| Git ancestry and merge-base | Whether a commit is contained by a branch or deployment SHA | Runtime behavior | `VERIFIED` |
| GitHub deployments API, environment `bubbly-peace / production` | That Railway created deployment records for named SHAs and timestamps | Which service deployed, which image was used, whether pre-deploy ran, or database state | `VERIFIED` for records; `INDIRECT` for execution |
| GitHub deployment statuses | That Railway reported a terminal deployment state | Command-level exit codes or migration results | `INDIRECT` |
| `.railway/*.ts` | Intended service, build, pre-deploy, start, healthcheck, and environment settings | Whether Railway applied the file to the live service | `CONFIGURATION ONLY` |
| `infra/Dockerfile.rust`, `main.rs`, `migrator.rs` | What the image and `--migrate-only` would do if executed | Whether that image ever ran against a shared database | `VERIFIED` code path; `UNVERIFIED` execution |
| GitHub Actions workflows | That no workflow deploys to Railway; that publish smoke tests use ephemeral PostgreSQL | Whether a manual workflow run occurred outside the retained run list | `VERIFIED` definitions |
| `infra/RUNBOOK.md` | The intended handoff, expected versions, and rollback rules | Whether the runbook steps were executed | `DOCUMENTATION ONLY` |
| Railway build/pre-deploy logs | Exact command, target, and exit status | Not accessed | `NOT AVAILABLE` |
| `_sqlx_migrations` / `flyway_schema_history` | Actual applied history | Not accessed | `NOT AVAILABLE` |

### 2.2 Confidence ladder used in this report

| Level | Statement | Required proof |
|---|---|---|
| L0 | Configuration exists in Git | Exact-SHA file content |
| L1 | Configuration was applied to the Railway service | `railway config plan`/`apply` output, dashboard export, or service configuration record |
| L2 | A deployment occurred | Railway/GitHub deployment record with SHA and timestamp |
| L3 | The pre-deploy command executed | Build or pre-deploy log showing the command and target |
| L4 | The command succeeded | Command exit code `0` in the pre-deploy log |
| L5 | Migration rows were written | `_sqlx_migrations` and/or `flyway_schema_history` output |
| L6 | Schema matches a named lineage | History rows plus schema discriminators and cart foreign keys |

A deployment status of `success` is evidence for L2 and, at most, indirect evidence for L4. It is not evidence for L5 or L6.

---

## 3. Repository configuration inventory

### 3.1 Production service definition

`.railway/railway.ts` (71 lines; SHA-256 `a8edfe9730d557147cfd7919a4b2c23d685d2a16266f3536d82c57732d427106`) defines the production `pizzabi` service:

- Build: `infra/Dockerfile.rust` (`L23-L26`).
- Pre-deploy: `/usr/local/bin/pizzora-api --migrate-only` (`L27-L30`).
- Start: `/usr/local/bin/pizzora-api` (`L31`).
- Healthcheck: `/api/v1/health/ready`, timeout 300 (`L32-L33`).
- Environment: `PIZZORA_ENV=production`, `RUN_MIGRATIONS_ON_STARTUP=false`, `DATABASE_MAX_POOL_SIZE=15`, `DATABASE_MIN_CONNECTIONS=2`, `SHUTDOWN_TIMEOUT_SECS=15`, `REDIS_REQUIRED=false`, `S3_ENABLED=false` (`L34-L42`).
- Scope guard: `export const partial = "pizzabi"` (`L19`), intended to leave PostgreSQL, Redis, volumes, domains, and dashboard secrets untouched.
- The worker service has no pre-deploy (`L45+`).

The same file hash is present on `origin/main`, `origin/nightly`, `origin/ui-ux-changes`, and `integration/nightly-ui-ux-phased`. The configuration is therefore not a UI-branch-only variant.

**Historical `railway.json` (deprecated config-as-code).** Before `.railway/railway.ts`, the repository used a deprecated `railway.json`. `2a6a13d` (2026-11-15 11:24:04 UTC) added it with Dockerfile build and healthcheck settings but no pre-deploy; it is present without a pre-deploy at deployed commit `6b3750e` (SHA-256 `7f4487ac49c048e7cde058cd6c76e05eb80f679cd059270e6c5c2949e9767785`). `4f51d85` (2026-11-15 11:31:28 UTC) added `preDeployCommand: java -cp '/app/libs/*' com.pizzora.backend.ApplicationKt --migrate-only`; that version is present at deployed commit `00dbad2` (SHA-256 `598ff5a6528d185837244a353b0d5ac873c41de5c163f9d9361521754ba96c12`). `99cfaeb` deleted the file at 2026-11-15 11:59:08 UTC, four seconds after `1ca8c4b` added `.railway/railway.ts`. This establishes that a repository pre-deploy definition existed at `00dbad2`; it does not establish that Railway applied it or that it executed.

### 3.2 Reusable staging/template definition

`.railway/railway.template.ts` (127 lines; SHA-256 `d4e57776a2a4d748884d04363c47d313c784d29d906e89cd3cb90de5905488ce`) defines a reusable full-stack project for new isolated staging environments or Railway Template provisioning:

- `postgres` and `redis` services (`L42-L43`).
- `pizzabi-api` from `github("imanpr33trai/pizzabi", { branch: "main" })`, `infra/Dockerfile.rust`, pre-deploy `pizzora-api --migrate-only`, start `pizzora-api` (`L85-L104`).
- `pizzabi-worker` with no pre-deploy and no public domain (`L106-L122`).
- `mailpit` only when `ctx.environment !== "production"` (`L45-L56`).
- The file explicitly says never to apply it against `bubbly-peace` (`L14-L17`).

The template is configuration intent. No repository artifact shows it was applied to a staging project.

### 3.3 Rollback definition

`.railway/railway.ktor-rollback.ts` (SHA-256 `b56e5f79c85dc103dc966a0693706e3630107c65e0e3caab9bc4d7c6ac1c9feb`) defines the preserved Ktor rollback service with no pre-deploy and start `java -cp /app/libs/* com.pizzora.backend.ApplicationKt` (`L10-L19`). Its comment requires no Flyway pre-deploy when additive SQLx migrations exist (`L5-L7`).

### 3.4 Runtime command semantics

`rust/crates/pizzora-api/src/main.rs` (`L61-L70`) implements `--migrate-only` as:

1. Open the pool.
2. Call `run_locked_handoff(&pool)`.
3. Log `mode`, `backend_pid`, and `applied_or_verified_versions`.
4. Close the pool and return.

`rust/crates/pizzora-db/src/migrator.rs` (`L256-L385`) implements the handoff under `pg_advisory_lock(884210001)`:

- `AdoptExistingFlywayV1ToV3` when Flyway history is present and valid.
- Fresh SQLx bootstrap when no history exists.
- Verification of existing SQLx history when `_sqlx_migrations` is present.
- Rejection of failed rows, checksum mismatches, and unknown versions.

`infra/Dockerfile.rust` (`L53-L71`) installs both binaries at `/usr/local/bin/`, runs as the non-root `pizzora` user, sets `RUN_MIGRATIONS_ON_STARTUP=false`, and uses `CMD ["/usr/local/bin/pizzora-api"]`.

The Ktor equivalent is `backend/src/main/kotlin/com/pizzora/backend/Application.kt:L121-L126`: `--migrate-only` calls `DatabaseFactory.migrate(dataSource)`, logs the executed count, closes the data source, and returns before the server starts. Production startup migration defaults to disabled via `AppConfig.kt:L44`.

### 3.5 GitHub Actions workflows

No workflow contains a Railway deploy, `railway up`, `railway config apply`, or `--migrate-only` production step. The only migration-related workflow lines are ephemeral publish-smoke databases:

- `.github/workflows/publish-rust-backend.yml:L234` uses `RUN_MIGRATIONS_ON_STARTUP=true` for a disposable smoke PostgreSQL.
- `.github/workflows/publish-backend.yml:L230` does the same for the Ktor smoke database.

The workflows build and optionally push images. They do not deploy those images to Railway.

### 3.6 Runbook expectations

`infra/RUNBOOK.md:L275-L282` expects a one-time locked handoff with `mode: AdoptExistingFlywayV1ToV3` and `applied_or_verified_versions: [1, 2, 3]`. `infra/RUNBOOK.md:L310-L314` requires the Ktor rollback image to run with no Flyway pre-deploy and with `RUN_MIGRATIONS_ON_STARTUP=false`.

The runbook is a plan. It is not an execution record.

### 3.7 What the configuration inventory proves

`DECIDED — EVIDENCE SUPPORTED`: The repository contains a coherent, reviewed migration path: a Railway pre-deploy command, a runtime command that performs an advisory-locked handoff, a migrator that adopts Flyway V1–V3 or bootstraps fresh, and a start command with startup migrations disabled.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The repository does not prove that this path was applied to the live `pizzabi` service, executed on any deployment, or succeeded against any Railway database.

---

## 4. Railway deployment record timeline

### 4.1 Method

Read-only query:

```text
gh api --paginate 'repos/imanpr33trai/pizzabi/deployments?per_page=100'
```

Filtered to `environment == "bubbly-peace / production"`. Each record was created by `railway-app[bot]`. The deployment payload contains only `environmentId`; it does not contain a service name, image digest, build log, or pre-deploy output.

Production identifiers observed in the deployment environment URL:

- Project: `bubbly-peace` (`e2109dd4-e5da-45d3-883f-c9b5dee59c03`).
- Environment: `production` (`dc35f81c-363f-4fde-b730-44d2c1f6040e`).

These are resource identifiers, not credentials.

### 4.2 Deployment records

All times are UTC. “Pre-deploy at commit” is the command present in repository config-as-code at that exact SHA (`.railway/railway.ts`, or the deprecated `railway.json` where noted); it is not proof that Railway used it.

| # | Deployment ID | Created | Commit | Commit time | Rust SQLx migrations at commit | Pre-deploy at commit | Status record |
|---|---|---|---|---|---|---|---|
| 1 | `7802022535` | 2026-11-15 10:22:59 | `6346178` | 2026-11-15 09:55:14 | none | none; no config-as-code at commit | success; later inactive; superseded |
| 2 | `7802725208` | 2026-11-15 11:25:56 | `6b3750e` | 2026-11-15 11:25:50 | none | `railway.json` present without pre-deploy | success after failures, then another failure; inactive |
| 3 | `7802800927` | 2026-11-15 11:32:50 | `00dbad2` | 2026-11-15 11:32:45 | none | Ktor `java ... --migrate-only` in `railway.json` | success then failure; inactive |
| 4 | `7803083798` | 2026-11-15 11:59:53 | `ac50195` | 2026-11-15 11:59:47 | none | Ktor `java ... --migrate-only` in `.railway/railway.ts` | success then two failures; no inactive status |
| 5 | `7804589703` | 2026-11-15 14:08:30 | `4704ce5` | 2026-11-15 14:08:26 | none | Ktor `java ... --migrate-only` | success; superseded |
| 6 | `7805029920` | 2026-11-15 14:44:33 | `7ff4d8b` | 2026-11-15 14:44:28 | none | Ktor `java ... --migrate-only` | success; superseded |
| 7 | `7805316660` | 2026-11-15 15:07:38 | `bcd4af3` | 2026-11-15 15:07:29 | none | Ktor `java ... --migrate-only` | success; superseded |
| 8 | `7817779051` | 2026-11-16 07:10:45 | `c70cf06` | 2026-11-16 07:10:40 | none | Ktor `java ... --migrate-only` | success; superseded |
| 9 | `7855240769` | 2026-11-17 13:53:34 | `bb9f30c` | 2026-11-17 13:53:28 | V1–V3 | Rust `pizzora-api --migrate-only` | success; superseded |
| 10 | `7859484384` | 2026-11-17 16:31:37 | `4a62003` | 2026-11-17 16:31:32 | V1–V3 | Rust `pizzora-api --migrate-only` | success; superseded |
| 11 | `7881259632` | 2026-11-18 10:58:42 | `8e04514` | 2026-11-18 10:58:36 | V1–V3 | Rust `pizzora-api --migrate-only` | success; superseded |
| 12 | `7882281158` | 2026-11-18 11:45:35 | `f0da67a` | 2026-11-18 11:44:39 | V1–V3 | Rust `pizzora-api --migrate-only` | success; superseded |
| 13 | `7939680981` | 2026-11-20 10:48:37 | `415c17b` | 2026-11-20 10:48:32 | V1–V4 nightly | Rust `pizzora-api --migrate-only` | success; latest |

### 4.3 Observations

1. **Thirteen production deployment records exist** for the period 2026-11-15 through 2026-11-20, all attributed to `railway-app[bot]`.
2. **Records 1–3 predate `.railway/railway.ts`**, which `1ca8c4b` added at 2026-11-15 11:59:04 UTC. They are not, however, free of repository pre-deploy definitions: the deprecated `railway.json` carried a Ktor `java ... --migrate-only` preDeployCommand at record 3.
3. **Record 4 is the first deployment with `.railway/railway.ts`**, six seconds after `ac50195`. It is not the first with a repository pre-deploy: record 3 already had one in `railway.json`. Both used the Ktor `java ... --migrate-only` command.
4. **Rust migration-bearing deployments begin at record 9** (`bb9f30c`, 2026-11-17 13:53:34 UTC) with V1–V3.
5. **The latest record is `415c17b` at 2026-11-20 10:48:37 UTC**, five seconds after the commit. Its tree contains nightly V4 (`0004_custom_pizza_builder.sql`).
6. **No production deployment record exists after 2026-11-20.** The UI V4–V11 migration files were first added on 2026-11-27.
7. **No staging deployment record exists.** The only other deployment environment in the repository is `ci-image-validation`, created by GitHub Actions for image validation.
8. **The repository default branch is `ui-ux-changes`**, not `main` (`origin/HEAD -> origin/ui-ux-changes`). The deployment records nevertheless contain main-lineage SHAs through 2026-11-20. The records do not identify the branch each service tracks; the owner must confirm branch configuration.
9. **Generic failure statuses exist on records 2, 3, and 4**, in some cases after an initial `success`. The statuses carry no description, command, exit code, or log URL, so they do not identify which step failed and do not prove whether any migration ran.
10. **`railway.json` was deleted before record 5.** `99cfaeb` removed it at 2026-11-15 11:59:08 UTC, four seconds after `1ca8c4b` added `.railway/railway.ts`. From record 4 onward, `.railway/railway.ts` is the only repository pre-deploy definition in Git.

### 4.4 Limits of the deployment record

- A GitHub deployment record is environment-scoped, not service-scoped. It does not prove whether `pizzabi`, `pizzabi-worker`, or both deployed.
- It does not prove that Railway used `.railway/railway.ts`; the live service could have been configured in the dashboard.
- It does not include `railway up`, `railway run`, or direct database operations initiated outside the GitHub integration.
- It does not include build logs, pre-deploy logs, image digests, or exit codes.
- Retention or integration changes could omit older or manual deployments.
- A `success` status is compatible with “no pre-deploy configured”, “pre-deploy configured and succeeded”, or “pre-deploy not executed for this service”.

---

## 5. Migration payload by deployed commit

### 5.1 Ktor Flyway baseline

All eight pre-Rust-migration deployment commits contain the Ktor Flyway files under `backend/src/main/resources/db/migration/`:

- `V1__core_schema.sql`
- `V2__seed_rbac_and_settings.sql`
- `V3__hot_path_indexes.sql`

The Ktor `--migrate-only` path would apply these if it ran. The Rust migrator adopts them only if the Flyway history rows match the pinned CRC-32 values.

### 5.2 Rust SQLx payload

| Deployed commits | Rust migration files | V4 identity | UI V4 present? |
|---|---|---|---|
| `6346178`, `00dbad2`, `6b3750e`, `ac50195`, `4704ce5`, `7ff4d8b`, `bcd4af3`, `c70cf06` | none | none | No |
| `bb9f30c`, `4a62003`, `8e04514`, `f0da67a` | `0001_core_schema.sql`–`0003_hot_path_indexes.sql` | none | No |
| `415c17b` | `0001_core_schema.sql`–`0004_custom_pizza_builder.sql` | nightly V4, SHA-256 `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1` | No |

UI V4 is `0004_product_toppings.sql`, SHA-256 `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263`. No deployed SHA contains that file. The UI V4–V11 commit `897b8f9` is not an ancestor of any deployed SHA.

### 5.3 What the payload table proves

`DECIDED — EVIDENCE SUPPORTED`: The documented automated production path could have applied Ktor Flyway V1–V3, Rust SQLx V1–V3, and nightly V4. It could not have applied UI V4–V11, because no deployed commit contained those files.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: The payload table does not prove that any of the available migrations were actually applied.

---

## 6. Execution-path analysis

### 6.1 Intended path

For a Rust deployment using the repository configuration:

```text
GitHub push to main
  -> Railway GitHub integration creates a deployment
  -> Railway builds infra/Dockerfile.rust
  -> Railway runs preDeploy: /usr/local/bin/pizzora-api --migrate-only
       -> pg_advisory_lock(884210001)
       -> adopt Flyway V1-V3 or bootstrap fresh
       -> apply embedded SQLx migrations
       -> release lock and exit
  -> Railway runs start: /usr/local/bin/pizzora-api
       -> RUN_MIGRATIONS_ON_STARTUP=false, so no second migration run
```

The Ktor-era path is analogous, with `java ... --migrate-only` invoking Flyway.

### 6.2 State-by-state assessment

| Event | L0 config | L1 applied to service | L2 deployed | L3 command executed | L4 command succeeded | L5 rows written | L6 schema verified |
|---|---|---|---|---|---|---|---|
| Ktor pre-deploy, 2026-11-15/16 | Yes | Unknown | Yes, records 4–8 | Unknown | Indirect only | Unknown | Unknown |
| Rust V1–V3, 2026-11-17/18 | Yes | Unknown | Yes, records 9–12 | Unknown | Indirect only | Unknown | Unknown |
| Rust V1–V4 nightly, 2026-11-20 | Yes | Unknown | Yes, record 13 | Unknown | Indirect only | Unknown | Unknown |
| UI V4–V11, 2026-11-27+ | Yes, branch only | No | No | No | No | No through Railway | No |

### 6.3 Why deployment success is not migration proof

A Railway deployment can report `success` when:

- no pre-deploy command is configured;
- the deployment record belongs to the worker service, which has no pre-deploy;
- the API container starts and passes its healthcheck while the pre-deploy step is absent;
- a pre-deploy command runs but its output is not retained in the GitHub deployment record.

The GitHub record contains no command, target database, exit code, or migration count. It cannot distinguish these cases. The Phase 9 plan itself requires `railway config plan`/apply output, deploy IDs, and pinned image digests before cutover (`docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md:L552-L560`). None of those artifacts is present in the repository or the deployment record.

### 6.4 What the deployment records do establish

`DECIDED — EVIDENCE SUPPORTED`:

- Railway was connected to the repository and created production deployment records for main-lineage commits during 2026-11-15 through 2026-11-20.
- The latest production deployment carried nightly V4, not UI V4.
- No production deployment record exists after UI V4–V11 were added.
- The repository contains a complete, reviewable migration path for the deployed commits.

`UNRESOLVED — MORE EVIDENCE REQUIRED`:

- Whether the live service configuration matched `.railway/railway.ts`.
- Whether the pre-deploy command ran on any of the thirteen deployments.
- Whether it succeeded.
- Which migrations, if any, were recorded in the production database.

---

## 7. UI V4–V11 exposure assessment

### 7.1 Timeline

| UTC time | Event | Evidence |
|---|---|---|
| 2026-11-18 11:44:39 | `f0da67a` committed; last common ancestor of `main` and `ui-ux-changes` | Git ancestry |
| 2026-11-20 10:48:32 | `415c17b` merged to `main` with nightly V4 | Git commit |
| 2026-11-20 10:48:37 | Railway production deployment `7939680981` for `415c17b` | GitHub deployment record |
| 2026-11-27 11:20:10 | `897b8f9` adds UI V4–V11 on `ui-ux-changes` | Git commit |
| 2026-11-28 09:36:50 | `ui-ux-changes` HEAD `9e440ec` | Git commit |
| 2026-11-29 | This audit; no later production deployment record | GitHub deployment query |

### 7.2 Ancestry facts

- `git merge-base origin/main origin/ui-ux-changes` = `f0da67a`.
- `f0da67a` contains Rust V1–V3 only; it does not contain nightly V4.
- `415c17b` is not an ancestor of `ui-ux-changes`.
- `897b8f9` is not an ancestor of `415c17b` or `f0da67a`.
- No deployed SHA contains `rust/crates/pizzora-db/migrations/0004_product_toppings.sql`.
- The UI branch is therefore divergent at V4: its V4 is `0004_product_toppings.sql`, while production's last deployed V4 is `0004_custom_pizza_builder.sql`.

### 7.3 Automated-path conclusion

`DECIDED — EVIDENCE SUPPORTED`: No documented Railway deployment could have applied UI V4–V11. The UI migrations did not exist until seven days after the last recorded production deployment, and no deployed SHA contains them.

This is a negative finding about the documented automated path. It is not a negative finding about the database.

### 7.4 Residual exposure paths that remain unresolved

| Path | Why it remains open | Required evidence |
|---|---|---|
| Manual `railway up` from `ui-ux-changes` after 2026-11-27 | GitHub deployment records do not cover every CLI deploy | Railway deploy list and logs |
| Manual `railway run` or direct binary execution of `--migrate-only` | No command history in the repository | Owner attestation and shell/CI history |
| Direct `psql` or SQLx execution of UI migration files | No database audit log available | Owner attestation and `_sqlx_migrations` rows |
| Restore of a UI-lineage backup into production or staging | No backup inventory or restore lineage | Backup and restore records plus history rows |
| Railway staging migrated from a UI image | No staging deployment record or sign-off | Staging project inventory and history |
| Railway service tracks the default `ui-ux-changes` branch | `origin/HEAD` points to `ui-ux-changes`; records do not identify the tracked branch | Branch configuration and deploy history |
| Non-Railway Compose/systemd production stack | `infra/docker-compose.prod.yml` and `infra/systemd/pizzora-migrate.service` run `--migrate-only`; no runtime evidence exists | Owner inventory and service logs |
| A database outside Railway (VPS, managed PostgreSQL, local shared instance) | No owner inventory | Complete environment register |

---

## 8. Remaining gaps and owner evidence package

### 8.1 Gap register

| ID | Gap | Why repository evidence cannot close it | Owner artifact |
|---|---|---|---|
| G-01 | Was `.railway/railway.ts` ever applied to `bubbly-peace`? | The file is an authoring input, not a service record | `railway config plan`/`apply` output or dashboard export |
| G-02 | Which service deployed in each of the thirteen records? | Deployment records are environment-scoped | Service-level deploy IDs and names |
| G-03 | Did the pre-deploy command execute? | No build or pre-deploy log in Git | Railway pre-deploy log with command and target |
| G-04 | Did it exit successfully? | Deployment status is not command-level proof | Exit code and log line |
| G-05 | Which `_sqlx_migrations` rows exist in production? | No database access | Read-only history query |
| G-06 | Which `flyway_schema_history` rows exist? | No database access | Read-only history query |
| G-07 | Does the schema match nightly V4, UI V4–V11, or neither? | No database access | Discriminator and cart-FK queries |
| G-08 | Does Railway staging exist, and what is its history? | No staging deployment record or sign-off | Staging inventory and history |
| G-09 | Were UI V4–V11 ever applied manually? | Repository history cannot record out-of-band SQL | Signed owner attestation |
| G-10 | Were history tables edited or repaired? | No audit log | Owner attestation and history-row consistency |
| G-11 | What backups and restored copies exist? | No backup inventory in Git | Backup register and restored-copy history |
| G-12 | Are there other shared or owner-operated databases? | No complete environment inventory | Signed environment register |
| G-13 | What image digest and deploy ID were used? | Not in the deployment record | Railway deployment details |
| G-14 | Was `pizzabi-worker` deployed with a migration path? | Worker has no pre-deploy in the file, but service config is unverified | Service configuration record |
| G-15 | Does a non-Railway Compose/systemd production stack exist? | Repository definitions exist but no deployment record | Service inventory and migration logs |

### 8.2 Collection package

The detailed, copy-paste collection form is `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`. It covers:

- Railway staging (`ENV-10`).
- `bubbly-peace` production (`ENV-11`).
- The proposed fresh Rust production database (`ENV-12`), if it exists.
- Every backup (`ENV-14`), restored copy (`ENV-15`), and other shared or owner-operated database (`ENV-16`).
- Migration history rows, checksums, schema discriminators, and cart foreign keys.
- Manual schema-change and UI V4–V11 attestations.
- Railway configuration, deployment, and pre-deploy logs.
- Backup and restore lineage.
- Collection metadata: collector, role, UTC timestamp, exact command, read-only confirmation, and redaction statement.

The package requests no credentials, connection strings, application rows, or secret values.

### 8.3 Stop conditions

The owner collection must stop and escalate if any of the following is found:

- A `_sqlx_migrations` row for UI V4–V11 or any unknown version in a shared database.
- A `flyway_schema_history` row outside V1–V3.
- A `cart_items` foreign key to `cheeses`/`sauces` in a shared database that also has nightly V4 objects.
- Evidence of a manual `_sqlx_migrations` or `flyway_schema_history` edit.
- A backup or restored copy whose lineage cannot be identified.
- An environment that cannot be named or inventoried.

---

## 9. Findings, classification, and verdict

### 9.1 Findings

| ID | Finding | Classification | Evidence |
|---|---|---|---|
| F-P01 | `.railway/railway.ts` defines a Rust `--migrate-only` pre-deploy on `pizzabi` and disables startup migrations | `DECIDED — EVIDENCE SUPPORTED` | `.railway/railway.ts:L27-L42` |
| F-P02 | The production Railway configuration is identical on `main`, `nightly`, `ui-ux-changes`, and the integration branch | `DECIDED — EVIDENCE SUPPORTED` | Equal SHA-256 across refs |
| F-P03 | Railway created thirteen production deployment records from 2026-11-15 through 2026-11-20 | `DECIDED — EVIDENCE SUPPORTED` | GitHub deployments API |
| F-P04 | No deployed SHA contains UI V4–V11 | `DECIDED — EVIDENCE SUPPORTED` | Exact-SHA tree inspection |
| F-P05 | UI V4–V11 were first added on 2026-11-27, after the last recorded production deployment | `DECIDED — EVIDENCE SUPPORTED` | `897b8f9`; deployment record 13 |
| F-P06 | No production deployment record exists after 2026-11-20 | `DECIDED — EVIDENCE SUPPORTED` | GitHub deployments API |
| F-P07 | Deployment records do not prove that the repository pre-deploy was applied or executed | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Environment-scoped records; no logs |
| F-P08 | No `_sqlx_migrations` or `flyway_schema_history` rows exist for any Railway database in the repository | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No database artifact |
| F-P09 | No Railway staging deployment record, sign-off, or history artifact exists | `UNRESOLVED — MORE EVIDENCE REQUIRED` | Deployment query; runbook only |
| F-P10 | Manual or out-of-band UI V4–V11 application cannot be excluded | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No command history or database audit log |
| F-P11 | Railway build/pre-deploy logs and service configuration were not accessible | `UNRESOLVED — MORE EVIDENCE REQUIRED` | No Railway CLI, token, or dashboard session |
| F-P12 | The documented automated Railway path is exhausted as a repository question | `DECIDED — EVIDENCE SUPPORTED` | Sections 4–7 |

### 9.2 Classification

`UD-06 READY FOR OWNER EVIDENCE COLLECTION`

Rationale:

1. The repository-side question is answered: no documented Railway deployment carried UI V4–V11, and the UI migrations postdate the last recorded deployment.
2. The database-side question is not answered: there is no evidence of what the production or staging databases actually recorded.
3. Every remaining gap (G-01 through G-15) requires owner-held configuration, logs, database history, backup lineage, or attestation. No further Git inspection can close them.
4. Therefore the correct next step is owner evidence collection, not another repository audit.

This verdict is a process state, not a resolution. UD-06 remains `UNRESOLVED — MORE EVIDENCE REQUIRED`.

### 9.3 Why a further repository-evidence block is not warranted

The repository has been inspected at the exact baseline, across all branches that contain the relevant commits, with Git ancestry, exact-SHA migration payloads, Railway configuration, workflow definitions, Docker entrypoints, migrator code, runbook expectations, and the available GitHub deployment records. No additional repository artifact can prove what a live database recorded. Continuing repository inspection would repeat the same sources and would not produce `_sqlx_migrations` rows, Railway pre-deploy logs, staging inventory, or backup lineage.

### 9.4 What would change the verdict

- If owner evidence shows no UI V4–V11 in any shared database, UD-06 can move toward `RESOLVED — EVIDENCE SUFFICIENT`, subject to the full Section 13.1 criteria of the companion audit.
- If owner evidence shows UI V4–V11 in any shared database, UD-06 can still be resolved for the fact, but UD-05 must stop and a database-specific reconciliation or fresh-database plan is required.
- If the owner cannot inventory all databases, UD-06 must move to `BLOCKED — CRITICAL EVIDENCE MISSING`.

### 9.5 Non-authorization statement

This report creates no migration, schema, code, workflow, deployment, or database change. It does not approve UD-05, does not authorize V12–V19, does not authorize staging or production access, and does not authorize a cutover. Any read-only collection or migration work requires separate owner authorization.
