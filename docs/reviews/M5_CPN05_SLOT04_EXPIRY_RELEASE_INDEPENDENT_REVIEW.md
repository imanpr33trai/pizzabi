# M5 CPN-05/SLOT-04 Expiry-Release Independent Review

**Verdict: REJECT**  
**Date:** 2026-12-15  
**Branch:** `rust-m4-auth`  
**HEAD:** `d0662355e06857148024a9354a96a49e23369019`  
**Review scope:** Exactly 48 added test-only lines in `rust/crates/pizzora-workers/tests/pg18_workers.rs` plus `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md`.

The assertion change itself is correct, strongly scoped, and independently passed the focused and full workers live tests. Rejection is solely for a required documentation/security correction in the new implementation report. No production or test-code correction is requested.

## 1. Finding requiring correction

### P2 — Disposable credentials and connection strings are persisted in the implementation report

**References:** `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md:31-34`, `:49`, `:107`, `:125`, `:133`, `:150`, and `:158`; current `AGENTS.md` §§H.4 and I.

The report embeds the disposable database password/connection URI and test JWT in a permanent evidence document and repeats the connection URI in command blocks. Current governance expressly prohibits storing a disposable password in permanent files or reports and prohibits printing credentials or connection strings in reports and review evidence. The values are test-only and assignment-supplied, but the durable-storage prohibition is explicit.

**Required correction:** Redact every database password, complete connection URI, and JWT value from the implementation report. Preserve the exact non-secret command arguments, environment identity, results, and cleanup evidence using variable names or clearly marked redactions. Do not change the 48-line assertion diff for this correction.

**Re-review status:** PENDING. Independent re-review must verify complete redaction and that the test diff remains unchanged. Any test-code change would require fresh scoped verification rather than a documentation-only re-review.

No P0/P1 findings and no other P2/P3 findings were identified in the scoped assertion implementation.

## 2. Independent assertion and source review

| Required evidence | Independent result |
|---|---|
| Assertions occur after the existing worker run | PASS — `runtime.run_all_once()` remains at `rust/crates/pizzora-workers/tests/pg18_workers.rs:790`; the new queries begin at `:810`, before later reconciler/background-loop steps. Existing summary assertions at `:791-792` remain intact. |
| Coupon reservation becomes `EXPIRED`, `expires_at NULL` | PASS — the query and assertions at `pg18_workers.rs:810-820` bind the seeded `order_id`, decode both fields, and assert both values. This matches `expiry_sweep.rs:153-154` and `coupons.rs:651-668`. `coupon_reservations.order_id` is unique in `0001_core_schema.sql:392-401`, so `fetch_one` addresses the seeded reservation. |
| Coupon `usage_count` remains zero | PASS — `pg18_workers.rs:822-828` binds the seeded `coupon_id` and asserts zero. The seed uses the schema default zero (`0001_core_schema.sql:249-262`); expiry calls release, not the commit/redemption path (`coupons.rs:621-668`). |
| Scheduled-slot reservation becomes `EXPIRED`, `expires_at NULL` | PASS — `pg18_workers.rs:830-841` asserts both values for the seeded order. The production guarded transition and count decrement are at `expiry_sweep.rs:156-175`; the order reservation is unique at `0001_core_schema.sql:413-422`. |
| Existing slot decrement assertion is unchanged | PASS — `assert_eq!(slot_reserved_after, initial_reserved - 1);` remains at `pg18_workers.rs:858-864`, immediately after the inserted block, with no diff modification. |
| Exactly one scoped `EXPIRE_RELEASE` ledger row with deltas `0/-200` | PASS — `pg18_workers.rs:843-856` fetches all rows matching all three required keys (`order_id`, `ingredient_id`, and `reason`), asserts length one, then asserts both `BIGINT` values. This directly exercises `inventory.rs:746-806` and its idempotent ledger insertion at `:951-981`; the ledger schema is at `0001_core_schema.sql:377-390`. |
| Existing evidence not weakened | PASS — the diff has 48 additions and zero deletions. Existing order expiry, inventory quantity, slot decrement, outbox, notification, reconciler, health, metrics, and shutdown assertions remain in place. |
| Test reliability | PASS for the executed scope — the harness creates a fresh migrated `pizzora_it_<12 hex>` database per test (`pg18_workers.rs:31-100`), and both live commands ran serially. The expiry test passed once in the focused run and again in a fresh database during the full workers run. |

## 3. Scope and Git inspection

Independent read-only commands included:

```bash
git status --short --branch
git rev-parse HEAD
git rev-parse --show-toplevel
git worktree list --porcelain
git diff -- rust/crates/pizzora-workers/tests/pg18_workers.rs
git diff --check
git diff --numstat
git diff --name-only
git ls-files --others --exclude-standard
```

Results:

- Repository root is `/workspace/pizzabi`; branch/HEAD match the assignment.
- `git diff --numstat` reports `48 0` for only `rust/crates/pizzora-workers/tests/pg18_workers.rs`.
- `git diff --name-only` reports no production, schema, API, roadmap, or other tracked file.
- `git diff --check` passed with exit 0 before this review file was created.
- The implementation report is untracked and was read completely.
- Concurrent untracked `AGENTS.md`/`CLAUDE.md` governance work is outside this review and was not modified.
- The untracked Android schema and all existing worktrees were preserved. No Android/Kotlin/Ktor/Gradle/client implementation was inspected or modified.
- This reviewer created only `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md`.
- No commit, push, staging, worktree operation, or other Git mutation was performed.

## 4. Independent verification evidence

### Toolchain and command notation

Local `rust/rust-toolchain.toml` selects `stable` with rustfmt and Clippy. The actual local tools were `cargo 1.100.1 (3acc79c0c 2026-11-05)` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. The separately pinned CI 1.88.0 toolchain in `.github/workflows/security-and-ci.yml` was inspected but not executed.

All Cargo commands ran from `/workspace/pizzabi/rust`. The environment prefix `PATH="/home/remote/.cargo/bin:$PATH"` was required in this shell. For live commands, the authorized loopback disposable `DATABASE_URL` and a test-only `JWT_SECRET` longer than 32 characters were injected. Their values are intentionally redacted below; every other argument is exact. No credential or full connection string is reproduced in this review.

### Static and hermetic commands

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **BLOCKED BY ENVIRONMENT on first attempt:** exit 127, `cargo: command not found`; no formatting check or test executed. This was a shell PATH issue, not a source failure. |
| `PATH="/home/remote/.cargo/bin:$PATH" cargo fmt --all -- --check` | **PASSED**, exit 0. The first PATH-corrected invocation also allowed rustup to synchronize the repository-selected stable toolchain/components; an immediate repeat was clean with no output. |
| `PATH="/home/remote/.cargo/bin:$PATH" cargo clippy -p pizzora-workers --all-targets --all-features --locked -- -D warnings` | **PASSED**, exit 0; finished in 37.53s with no warnings or errors. |
| `PATH="/home/remote/.cargo/bin:$PATH" cargo test -p pizzora-workers --all-features --locked` | **PASSED**, exit 0. Library: 4 passed/0 failed/0 ignored. Main binary: 0 tests. `pg18_workers`: 0 passed/0 failed/4 ignored. Doc tests: 0 tests. |
| `PATH="/home/remote/.cargo/bin:$PATH" cargo --version` and `rustc --version` with the same PATH | **PASSED**, versions recorded above. |

The implementor's report records one initial rustfmt-only correction before its final formatting pass. This review found the final tree formatted. The implementor also reported an initial malformed `psql` environment invocation that failed with role `remote` does not exist before any connection, followed by a corrected preflight; that malformed invocation was not reproduced.

### Live preflight

`pg_lsclusters` showed cluster `18/main`, port `5432`, online. Before the focused run and again before the full run, the following query was executed through `psql -X -v ON_ERROR_STOP=1` using only the authorized loopback disposable admin connection (value redacted):

```sql
SELECT current_setting('server_version') AS server_version,
       current_database() AS admin_db,
       current_user AS admin_user,
       inet_server_addr() AS server_addr,
       inet_server_port() AS server_port,
       (SELECT count(*) FROM pg_database WHERE datname LIKE 'pizzora_it_%') AS test_db_count,
       (SELECT count(*) FROM pg_stat_activity
        WHERE backend_type = 'client backend'
          AND pid <> pg_backend_pid()
          AND state IS DISTINCT FROM 'idle') AS non_idle_client_sessions;
SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;
```

Both preflights passed: PostgreSQL `18.7 (Ubuntu 18.7-1.pgdg24.04+5)`, `127.0.0.1:5432`, role `pizzora_it_admin`, admin DB `pizzora_admin`, zero `pizzora_it_%` databases, zero listed database names, and zero other non-idle client sessions.

### Focused live expiry test

```bash
PATH="/home/remote/.cargo/bin:$PATH" \
DATABASE_URL=<redacted-authorized-value> JWT_SECRET=<redacted-test-value> \
cargo test -p pizzora-workers --test pg18_workers \
  pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown \
  --all-features --locked -- --ignored --exact --test-threads=1
```

**PASSED**, exit 0: **1 passed / 0 failed / 0 ignored / 3 filtered out**, finished in 0.50s. This directly executed every new assertion.

### Full workers live regression

```bash
PATH="/home/remote/.cargo/bin:$PATH" \
DATABASE_URL=<redacted-authorized-value> JWT_SECRET=<redacted-test-value> \
cargo test -p pizzora-workers --test pg18_workers \
  --all-features --locked -- --ignored --test-threads=1
```

**PASSED**, exit 0: **4 passed / 0 failed / 0 ignored / 0 filtered out**, finished in 1.20s:

1. `pg18_email_post_smtp_crash_window_recovers_and_keeps_single_use_tokens`
2. `pg18_email_security_key_rotation_aad_tamper_dead_letter_scrub_purge_and_zero_log_leakage`
3. `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown`
4. `pg18_sequencer_advisory_lock_assigns_monotonic_gap_free_sequences`

## 5. Failed, ignored, skipped, and unexecuted checks

- **Executed test failures:** 0.
- **Hermetic ignored tests:** the four live `pg18_workers` tests listed above were **IGNORED**, not passing, in the ordinary hermetic run. All four subsequently **PASSED** in the full live run.
- **Focused filtered tests:** the three non-expiry workers tests were **SKIPPED** by the exact-name selector in the focused command; all three subsequently **PASSED** in the full live run.
- **Unexpected skips:** none.
- **Workspace-wide Clippy/check/tests and the full workspace live matrix:** **NOT EXECUTED** because the assignment authorized targeted workers verification, not a broader workspace/live scope. No workspace-wide result is claimed.
- **CI-pinned 1.88.0 execution:** **NOT EXECUTED**; only the repository-selected local stable 1.100.1 toolchain was used.
- **Command failures:** the initial no-PATH Cargo attempt and one cleanup-wrapper invocation failed as recorded here. Neither was a test failure, and neither connected to or mutated a database before correction.

## 6. Current-run database resource ledger and cleanup

After each live run, `psql -X -v ON_ERROR_STOP=1` listed `pg_database` entries matching `pizzora_it_%`. Because each pre-run baseline was zero and only the assigned serial test ran, each single listed database was verified as current-run residue.

| Run | Verified current-run leftover | Exact-name cleanup and result |
|---|---|---|
| Focused expiry | `pizzora_it_3773e80f5f63` | `DROP DATABASE "pizzora_it_3773e80f5f63";` succeeded; immediate listing returned zero rows. |
| Full workers | `pizzora_it_8dbcd5a47be8` | `DROP DATABASE "pizzora_it_8dbcd5a47be8";` succeeded after correction of the local connection-wrapper invocation; immediate listing returned zero rows. |

For the full-run cleanup, the first wrapper incorrectly supplied the whole environment assignment instead of the raw authorized URI. `psql` exited 2 with `invalid connection option "DATABASE_URL"` before connecting or mutating anything. Correcting only the local URI extraction produced `DROP DATABASE` success. This failure is retained for complete evidence and is not relabeled as a test failure.

The final query repeated the version/host/database/role/session preflight and returned:

- `remaining_test_dbs = 0` and zero `pizzora_it_%` rows;
- `non_idle_client_sessions = 0`;
- PostgreSQL 18.7 on `127.0.0.1:5432`, current database `pizzora_admin`, current user `pizzora_it_admin`.

Only the two verified current-run databases were dropped. No other database, role, schema, table, or data was altered or cleaned.

## 7. Remaining limitations and out-of-scope work

This review covers only the explicitly assigned coupon reservation, coupon usage-count, scheduled-slot reservation, inventory-ledger, and unchanged slot-count assertions. It does not claim coverage for order version/status-history/audit, committed-COD behavior, multi-worker contention, paging, any other Worker Phase 2 item, production/schema/API changes, or broader refactoring. Those exclusions remain unchanged and require their own authorization.

The sole required correction is the implementation-report redaction in §1. The independent test evidence is green, but integration should wait for that correction and independent re-review.

## 8. Independent re-review — redaction correction

**Re-review verdict: ACCEPT**  
**Date:** 2026-12-15  
**Branch/HEAD:** `rust-m4-auth` at `d0662355e06857148024a9354a96a49e23369019`

The original P2 finding is resolved. No new P0/P1/P2/P3 finding was identified. The original REJECT record above is retained as history; this section is the current verdict.

### Correction verification

- **Complete redaction:** PASS. The implementation report now contains only redacted exported placeholders at `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md:29-34`. Its `psql` commands at `:49`, `:117`, `:125`, `:150`, and `:158` use `"$DATABASE_URL"`; the Cargo commands at `:107` and `:133` contain no inline environment secrets. Independent scans found no PostgreSQL URI markers, disposable-password markers, or previous review/implementor JWT markers in either the implementation report or this review.
- **Documented shell mechanics:** PASS. Exporting `DATABASE_URL` and `JWT_SECRET` once before the documented commands makes them available to both `psql "$DATABASE_URL"` and Cargo. This also avoids the preserved initial temporary-assignment expansion error described at `:46`. The redacted placeholders are documentation markers, not values to execute literally.
- **Non-secret evidence preserved:** PASS. Complete reread confirmed the initial role-`remote` failure and corrected preflight (`:44-54`), initial rustfmt correction and final PASS (`:58-72`), Clippy result (`:74-80`), hermetic/ignored accounting (`:82-102`), focused and full live results (`:104-110`, `:130-141`), both exact-name implementor-run cleanups and final zero (`:112-128`, `:143-161`), Git evidence (`:163-184`), and limitations (`:186-194`).
- **Assertion diff unchanged:** PASS. `git diff --numstat -- rust/crates/pizzora-workers/tests/pg18_workers.rs` remains `48 0`. The full patch retains the same blob transition `07632f1..736cb83` observed in the original review, including unchanged slot assertion `assert_eq!(slot_reserved_after, initial_reserved - 1);`.
- **Own-report secret hygiene:** PASS. This review continues to contain no persisted URI, disposable password, or test JWT value. The original review's commands and this re-review's evidence use redactions or non-sensitive marker patterns only.

### Exact validation commands and results

Read-only validation from `/workspace/pizzabi`:

```bash
git diff --check
```

PASS, exit 0, no output.

```bash
git diff --numstat -- rust/crates/pizzora-workers/tests/pg18_workers.rs
```

PASS, exit 0, output `48 0 rust/crates/pizzora-workers/tests/pg18_workers.rs`.

```bash
git diff -- rust/crates/pizzora-workers/tests/pg18_workers.rs
```

PASS, exit 0; complete patch matched the originally reviewed 48-line addition and blob transition `07632f1..736cb83`.

```bash
git status --short --branch
git rev-parse HEAD
```

Branch remained `rust-m4-auth...origin/rust-m4-auth`; HEAD remained `d0662355e06857148024a9354a96a49e23369019`. Status contained only the previously observed scoped test/report/review files and unrelated preserved untracked work.

```bash
! grep -En 'postgres(ql)?://|pizzora_it_local_[A-Za-z]+|cpn05-slot04-(test|independent-review)-jwt' docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md
```

PASS, exit 0 with no matches/output; the leading `!` converts grep's no-match status into a successful validation.

```bash
! grep -En "DATABASE_URL='[^<]|JWT_SECRET='[^<]" docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md
```

PASS, exit 0 with no matches/output; no non-placeholder single-quoted environment secret assignment remained in the corrected implementation report.

### Checks not rerun and rationale

No builds, Cargo tests, formatting commands, Clippy, live tests, `psql`, or other database commands were rerun. The correction is documentation-only, the complete assertion patch and its blob transition are unchanged, and no concrete runtime concern emerged. The original independent focused 1/0 and full workers 4/0 live evidence therefore stands without creating new disposable resources. Roadmap and governance files were not reviewed in this assignment.

### Files, limitations, and integration recommendation

This re-review changed only `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md` by appending this section. No implementation, implementation report, governance, roadmap, Android/client, Git index, branch, commit, or push operation was performed.

The scoped exclusions recorded in §7 remain: no claim for order version/status-history/audit, committed-COD behavior, contention, paging, other Worker Phase 2 work, production/schema/API changes, or broader workspace coverage. These are unchanged boundaries, not unresolved findings in the reviewed change.

**Integration recommendation:** Proceed with orchestrator-owned final verification and integration of the unchanged 48-line assertion diff plus the redacted implementation report and this review record. No further correction or re-review is required for the original P2.
