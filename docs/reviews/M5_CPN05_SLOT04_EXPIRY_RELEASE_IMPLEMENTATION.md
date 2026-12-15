# M5 CPN-05/SLOT-04 Expiry-Release Implementation Evidence

**Status:** PASS  
**Date:** 2026-12-15  
**Scope:** Assertions-only worker expiry-release evidence; no production implementation changes.  
**Branch:** `rust-m4-auth`  
**HEAD:** `d0662355e06857148024a9354a96a49e23369019` (`d066235`)

## 1. Implementation summary

Extended only `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` after `runtime.run_all_once()` to assert:

- The order's `coupon_reservations` row has `status = 'EXPIRED'` and `expires_at IS NULL`.
- `coupons.usage_count` for the seeded `coupon_id` remains `0`.
- The order's `scheduled_slot_reservations` row has `status = 'EXPIRED'` and `expires_at IS NULL`.
- Exactly one `inventory_ledger` row matches the seeded `order_id`, `ing_id`, and `reason = 'EXPIRE_RELEASE'`, with `delta_on_hand = 0` and `delta_reserved = -200`.

The existing assertion `assert_eq!(slot_reserved_after, initial_reserved - 1);` remains unchanged. No other existing assertions were changed.

### Files changed

1. `rust/crates/pizzora-workers/tests/pg18_workers.rs` — 48 lines of test-only assertions added.
2. `docs/reviews/M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md` — this new evidence report.

No roadmap, production, schema, API, committed-COD, order version/status-history/audit, contention/paging, or other Worker Phase 2 files were changed. No commit, push, worktree, or other Git mutation was performed. The pre-existing untracked Room schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json` was preserved and not inspected or modified. No Android/Kotlin/Ktor/Gradle/client code was inspected or modified.

## 2. Disposable environment and preflight

All Rust commands ran from `/workspace/pizzabi/rust`. Live commands used the following environment, exported once before preflight and live execution; secret values are permanently redacted:

```bash
export DATABASE_URL='<redacted: authorized loopback disposable PostgreSQL URI for pizzora_admin>'
export JWT_SECRET='<redacted: test-only value; length >=32 characters>'
```

The JWT secret is a test-only value longer than 32 characters. Live tests ran serially with `--test-threads=1`. No other database or shared environment was used.

Cluster check:

```bash
pg_lsclusters
```

Result: PASS — cluster `18/main`, port `5432`, status `online`, data directory `/var/lib/postgresql/18/main`.

Initial preflight combined a temporary `DATABASE_URL` assignment with `psql "$DATABASE_URL"`; shell expansion occurred before the temporary assignment, so `psql` attempted its default local socket and failed with `FATAL: role "remote" does not exist` (exit 2). It did not connect to or mutate any database. The corrected sequence exported `DATABASE_URL` once using the redacted setup above and then invoked `psql "$DATABASE_URL"`, avoiding the temporary-assignment expansion mistake:

```bash
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -c "SELECT current_setting('server_version') AS server_version, current_database() AS admin_db, (SELECT count(*) FROM pg_database WHERE datname LIKE 'pizzora_it_%') AS test_db_count, (SELECT count(*) FROM pg_stat_activity WHERE backend_type = 'client backend' AND pid <> pg_backend_pid() AND state IS DISTINCT FROM 'idle') AS non_idle_client_sessions;" -c "SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;"
```

Result: PASS — PostgreSQL `18.7 (Ubuntu 18.7-1.pgdg24.04+5)`, admin DB `pizzora_admin`, `test_db_count = 0`, `non_idle_client_sessions = 0`, and zero `pizzora_it_%` rows.

Before the full live regression, the same preflight SELECT was rerun (without the redundant database-list query). Result: PASS — PostgreSQL 18.7, `pizzora_admin`, zero test databases, and zero non-idle client sessions.

## 3. Commands and results

### 3.1 Formatting

```bash
cargo fmt --all -- --check
```

Initial result: exit 1; one rustfmt-only difference in the newly added `coupon_reservation` query formatting. The owned test file was manually adjusted to rustfmt's expected layout; no formatter command rewrote any file.

Rerun:

```bash
cargo fmt --all -- --check
```

Final result: **PASS**, exit 0, no output.

### 3.2 Clippy

```bash
cargo clippy -p pizzora-workers --all-targets --all-features --locked -- -D warnings
```

Result: **PASS**, exit 0; finished in 10.55s with no warnings or errors.

### 3.3 Hermetic workers tests

```bash
cargo test -p pizzora-workers --all-features --locked
```

Result: **PASS**, exit 0.

- Library unit tests: 4 passed, 0 failed, 0 ignored.
- Main binary tests: 0 tests.
- `pg18_workers` integration binary: 0 passed, 0 failed, 4 ignored.
- Doc tests: 0 tests.

The four ignored live tests were:

1. `pg18_email_post_smtp_crash_window_recovers_and_keeps_single_use_tokens`
2. `pg18_email_security_key_rotation_aad_tamper_dead_letter_scrub_purge_and_zero_log_leakage`
3. `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown`
4. `pg18_sequencer_advisory_lock_assigns_monotonic_gap_free_sequences`

No tests failed or were unexpectedly skipped.

### 3.4 Focused live expiry test

```bash
cargo test -p pizzora-workers --test pg18_workers pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown --all-features --locked -- --ignored --exact --test-threads=1
```

Result: **PASS**, exit 0 — 1 passed, 0 failed, 0 ignored, 3 filtered out; finished in 0.50s. This directly executed and passed all new expiry-release assertions.

### 3.5 Focused-test exact-name cleanup

Post-test listing:

```bash
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -c "SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;"
```

Result: exactly `pizzora_it_4c48227375be`. Because the pre-run baseline was zero and no other suite ran, this was verified as this run's disposable leftover and matched `pizzora_it_%`.

Cleanup and verification:

```bash
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -c 'DROP DATABASE "pizzora_it_4c48227375be";' -c "SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;"
```

Result: **PASS** — `DROP DATABASE` succeeded; zero `pizzora_it_%` databases remained.

### 3.6 Full workers live regression

```bash
cargo test -p pizzora-workers --test pg18_workers --all-features --locked -- --ignored --test-threads=1
```

Result: **PASS**, exit 0 — 4 passed, 0 failed, 0 ignored, 0 filtered out; finished in 1.26s:

1. `pg18_email_post_smtp_crash_window_recovers_and_keeps_single_use_tokens` — PASS
2. `pg18_email_security_key_rotation_aad_tamper_dead_letter_scrub_purge_and_zero_log_leakage` — PASS
3. `pg18_expiry_sweep_reconciler_broadcast_health_metrics_and_graceful_shutdown` — PASS
4. `pg18_sequencer_advisory_lock_assigns_monotonic_gap_free_sequences` — PASS

### 3.7 Full-suite exact-name cleanup

Post-suite listing used the same exact `psql ... SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;` command above. Result: exactly `pizzora_it_c0426cd99cd9`. The full-suite preflight baseline was zero, so this was verified as this run's disposable leftover and matched `pizzora_it_%`.

Cleanup and verification:

```bash
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -c 'DROP DATABASE "pizzora_it_c0426cd99cd9";' -c "SELECT datname FROM pg_database WHERE datname LIKE 'pizzora_it_%' ORDER BY datname;"
```

Result: **PASS** — `DROP DATABASE` succeeded; zero `pizzora_it_%` databases remained. `pizzora_admin` and all roles were preserved; neither was dropped or altered.

Final independent cleanup confirmation:

```bash
psql "$DATABASE_URL" -X -v ON_ERROR_STOP=1 -c "SELECT count(*) AS remaining_test_dbs FROM pg_database WHERE datname LIKE 'pizzora_it_%';"
```

Result: **PASS** — `remaining_test_dbs = 0`.

### 3.8 Final Git checks

```bash
git diff --check
```

Result: **PASS**, exit 0, no output.

```bash
git status --short --branch && git rev-parse HEAD
```

Result before writing this report:

```text
## rust-m4-auth...origin/rust-m4-auth
 M rust/crates/pizzora-workers/tests/pg18_workers.rs
?? app/schemas/com.example.core.database.PizzoraDatabase/4.json
d0662355e06857148024a9354a96a49e23369019
```

The report was then added as the second and final authorized changed file. `git diff --check` was rerun after report creation with the same PASS result.

## 4. Final test accounting and limitations

- Final failed tests: **0**.
- Final unexpectedly skipped tests: **0**.
- Hermetic-only ignored live tests: **4**, all subsequently executed in the focused/full live runs.
- Focused live filtered tests: **3**, all subsequently executed in the full live regression.
- Full live regression ignored/skipped tests: **0**.
- Remaining limitation: this assignment closes only the explicitly requested coupon/slot reservation and inventory-ledger expiry-release assertions. It does not claim coverage for order version/status-history/audit, multi-worker contention, paging, committed-COD behavior, or other excluded scope.
- Out-of-scope implementation work: **none**.
