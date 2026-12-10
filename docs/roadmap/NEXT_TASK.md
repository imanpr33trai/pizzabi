# Next Recommended Task

## M5-T07 — Checkout and Order Creation (remaining CHK-03/06 live continuation)

**Status:** `IN_PROGRESS` — CHK-01/02/04/05 are independently **ACCEPT** and final combined verification passed on 2026-12-10. CHK-03/06 remain for the next cycle. T07-R-F01 is an open zero-total contract/owner question; Q dispositions, VAL-05/B-20, and UD-10 remain gated.
**Priority:** `HIGH` · **Milestone:** [M5](milestones/M5.md) · **Task document:** [tasks/M5-T07.md](tasks/M5-T07.md)

## State at this handoff

- **[M5-T08.1](tasks/M5-T08.1.md) `COMPLETED`** — independently verified baseline (48-route inventory, deterministic fixtures, offline harness) under `rust/crates/pizzora-api/tests/common/m5/`.
- **[M5-T01](tasks/M5-T01.md) `COMPLETED`** (2026-12-07) — hermetic slice (`tests/m5_catalog_contracts.rs`, 6 tests) plus live verification (`tests/pg18_m5_catalog.rs`, 5 tests, 5/0 passed serially).
- **[M5-T06](tasks/M5-T06.md) `IN_PROGRESS`** — reviewed live scope is independently **ACCEPT** with final combined verification passed on 2026-12-08 (hermetic **155/0/59**, selected live **38/0**); its T07-dependent reservation lifecycle remains open.
- **[M5-T05](tasks/M5-T05.md) `IN_PROGRESS`** — live evidence complete for CPN-01/02/03/04 (`tests/pg18_m5_coupons.rs`, **4/0 passed in two serial runs** on the disposable PG 18.7 environment on 2026-12-08; report: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md)). **CPN-05 reservation lifecycle remains T07-gated; Q-1 untouched. Independent review is ACCEPT (2026-12-08) and final combined verification passed (hermetic 155/0/63, selected live 42/0); owner acceptance remains unrecorded.**
- **[M5-T02](tasks/M5-T02.md) `COMPLETED` (current contract only)** — split CART-01/02 (`tests/pg18_m5_cart_core.rs`) and CART-03/04 (`tests/pg18_m5_cart_persistence_concurrency.rs`) independently **ACCEPT** on 2026-12-08. Final combined verification: hermetic **155/0/67 across 41 groups**, selected live **46/0**. Regenerated IDs and last-writer-wins are observed only; UD-11 remains open. Evidence: [reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T03](tasks/M5-T03.md) `IN_PROGRESS`** — VAL-01–04 independently **ACCEPT** on 2026-12-08; final combined verification on 2026-12-09: hermetic **155/0/73 across 43 groups**, selected live **55/0**. VAL-05 B-20 parity remains gated and no divergence was changed. Evidence: [reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T04](tasks/M5-T04.md) `IN_PROGRESS`** — QUOTE-01–03 independently **ACCEPT** on 2026-12-09; final combined verification: hermetic **155/0/78 across 45 groups**, selected live **60/0**. Q-1/Q-2/Q-3 production changes, VAL-05/B-20, and UD-10 remain gated. Evidence: [reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T07](tasks/M5-T07.md) `IN_PROGRESS`** — CHK-01/02/04/05 independently **ACCEPT** on 2026-12-10; final combined verification: stable workspace **155/0/85 across 47 groups**, selected live **67/0**. CHK-03/06 remain; full-discount delivery `ZERO_ORDER_TOTAL` is open as T07-R-F01. Evidence: [reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains.** The pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete — do not pull them forward.
- **Hermetic workspace state:** **155 passed / 0 failed / 85 ignored across 47 groups** under the owner-authorized stable toolchain (the T07 checkout suites add 3+4 ignored live tests; no live test executes in the hermetic run).

## Why T07 CHK-03/06 are next

M5 plan §11 order remains T07 → T08.2. CHK-01/02/04/05 are independently accepted, so the remaining T07 work is inventory concurrency/rollback (CHK-03) and payment/cancel/expiry release/restoration (CHK-06). Current checkout behavior may be tested while **Q-3/B-20 reconciliation remains separate**, **UD-10 does not authorize quote verification**, and **no real-money payment action is used**. T07 cannot be completed until CHK-03/06 and the gated parity criteria are resolved.

## Disposable PostgreSQL environment (authorized by the owner on 2026-12-07)

The owner instructed "proceed to next task", authorizing the M5 disposable live phase. Boundary stays strict: loopback-only, disposable, `pizzora_it_%` create/drop only, fresh fixtures, serial execution, environment identity captured per run, **never production or a production clone**. Session 2 (w1:p2, independent reviewer) must not run live DB tests until the orchestrator grants a review slot after the current implementation session reports back.

- **Identity:** PostgreSQL **18.7** (PGDG `18.7-1.pgdg24.04+5`), cluster `18/main`, 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Version delta: the historical M2/M4 environment was 18.6; 18.7 is the current minor of the same major — recorded, not silent.
- **Connection for tests:** `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'` plus `JWT_SECRET` (any ≥32-char value; dev default otherwise).
- **Pre-flight before every live run:** `pg_lsclusters` online, zero `pizzora_it_%` databases, zero active non-idle DB sessions (`SELECT datname, pid, state FROM pg_stat_activity WHERE state <> 'idle' AND pid <> pg_backend_pid();`). If the sandbox reset removed PostgreSQL again or another session is active, report BLOCKED to the orchestrator (current pane **w1:p3**; the former w1:pV is stale) instead of reprovisioning or interfering yourself. On 2026-12-08 the sandbox reset wiped the instance once and the orchestrator restored it using the recipe below.
- **Bootstrap recipe (needed again if the sandbox resets):**
  1. `sudo install -d /usr/share/postgresql-common/pgdg && sudo curl -fsS -o /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc https://www.postgresql.org/media/keys/ACCC4CF8.asc`
  2. `echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] http://apt.postgresql.org/pub/repos/apt noble-pgdg main" | sudo tee /etc/apt/sources.list.d/pgdg.list`
  3. `sudo apt-get update && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y postgresql-18`
  4. `sudo pg_ctlcluster 18 main start`
  5. `sudo -u postgres psql -c "CREATE ROLE pizzora_it_admin LOGIN PASSWORD 'pizzora_it_local_disposable' SUPERUSER;" -c "CREATE DATABASE pizzora_admin OWNER pizzora_it_admin;"`
  6. Verify: `PGPASSWORD='pizzora_it_local_disposable' psql -h 127.0.0.1 -U pizzora_it_admin -d pizzora_admin -tAc "SELECT version();"`
- **Test invocation pattern (established):** `cargo test -p pizzora-api --test <suite> --all-features --locked -- --ignored --test-threads=1` — each test gets a fresh migrated `pizzora_it_<12hex>` database via `setup_pool()`; leftovers are dropped at the start of each test, and drop any remaining `pizzora_it_%` databases by exact name after the run for hygiene (no broad cleanup; never drop `pizzora_admin` or any role).
- Run from `rust/` with the repository-selected **stable** toolchain (`rust/rust-toolchain.toml`, owner-authorized on 2026-12-09; stable 1.100.1 with rustfmt/clippy installed). Historical evidence recorded under 1.88.0 remains valid for those runs; do not rewrite it.

## Remaining T07 scope (next cycle)

- **Accepted:** CHK-01, CHK-02 current-contract matrix, CHK-04 rollback/residue, and CHK-05 statuses/snapshots/clear-cart. Full-discount delivery zero-total semantics remain open as T07-R-F01.
- **CHK-03:** stock reservation/decrement, insufficient-stock rollback, and deterministic concurrent final-unit race with direct inventory/ledger assertions.
- **CHK-06:** payment failure, cancellation, and expiry release/commit semantics; stock/slot/coupon restoration; stable replay after terminal events. Use only authorized in-memory/test infrastructure; no real money or external provider.
- **Gates:** Q-3/B-20 parity through separate gated tasks; no quote verification unless UD-10 approves it.
- Reuse `seed_full_storefront_via_owner_api`, the T08.1 fixtures, and the existing `pg18_m5_checkout_*` patterns for races and DB assertions. Exact-HEAD evidence with environment identity and cleanup inventory.

## Verification record (2026-12-10, M5-T07 split packages + independent review)

- Independent review: checkout idempotency **3/0 twice**, checkout validation/snapshots **4/0**, commerce regression **1/0**, hermetic baseline **17/0**, workspace **155/0/85 across 47 groups** under stable 1.100.1; fmt/Clippy/`git diff --check` exit 0.
- Stable-toolchain migration and mechanical Clippy cleanup independently reviewed; `/metrics` remains self-contained and behavior-preserving.
- Orchestrator final combined verification: workspace **155/0/85**, selected live **67/0** (quotes 2+3, cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, checkout idempotency 3, checkout snapshots 4, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_bdcc92457901` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Open question: **T07-R-F01** full-discount delivery zero-total semantics; no production change made.
- Evidence: [M5_T07_INDEPENDENT_REVIEW.md](../reviews/M5_T07_INDEPENDENT_REVIEW.md) and [M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T04 split implementation + independent review)

- Independent review: quote core **2/0 twice**, checkout consistency **3/0 twice**, commerce regression **1/0**, hermetic baseline **17/0**, workspace **155/0/78 across 45 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/78**, selected live **60/0** (quotes 2+3, cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_740e6ecda9ea` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T04_INDEPENDENT_REVIEW.md](../reviews/M5_T04_INDEPENDENT_REVIEW.md) and [M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T03 split implementation + independent review)

- Independent review: validation **3/0**, VAL-03 **2/0**, four dedicated VAL-04 processes **1/0 each**, related cart regression **1/0**, hermetic baseline **17/0**, workspace **155/0/73 across 43 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/73**, selected live **55/0** (cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_5b92eada94ee` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T03_INDEPENDENT_REVIEW.md](../reviews/M5_T03_INDEPENDENT_REVIEW.md) and [M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-08, M5-T02 split implementation + independent review)

- Independent review: `pg18_m5_cart_core` **2/0** twice and `pg18_m5_cart_persistence_concurrency` **2/0** twice; related cart regression **1/0**; hermetic `m5_commerce_contracts` **17/0**; workspace **155/0/67 across 41 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/67**, selected live **46/0** (cart 2+2, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17).
- Final-run leftover `pizzora_it_32d543601f57` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T02_INDEPENDENT_REVIEW.md](../reviews/M5_T02_INDEPENDENT_REVIEW.md) and [M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).

## Historical verification record (2026-12-08, M5-T05 session)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_coupons --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **4 passed / 0 failed / 0 ignored**, exit 0 — two serial runs, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** — related regression green |
| `cargo test -p pizzora-api --test m5_coupons_contracts --all-features --locked` | **3 passed / 0 failed** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 63 ignored across 39 groups**, exit 0 |
| `git diff --check` | exit 0 |

Cleanup evidence: leftover `pizzora_it_0731dbecc0d7` dropped by exact name; final inventory zero `pizzora_it_%` databases, zero active non-idle sessions; `pizzora_admin` and `pizzora_it_admin` untouched.

## Outstanding gates (current)

- **UD-10 / UD-11:** owner decisions; Options D/B are proposals, not approvals.
- **M5 plan review:** required before any B-20.1/B-20.2 or Q-1/Q-2/Q-3 behavior change.
- **T07-R-F01:** owner/accepted-contract disposition required for full-discount delivery zero-total semantics.
- **UD-06:** shared environments remain off limits.
- **T05/T06 lifecycle items (CPN-05, SLOT-04)** need M5-T07 paths; T07 itself still needs CHK-03/06.

## Repository state at handoff

- Branch `rust-m4-auth`; latest pushed integration commit `d3480a878bf8f59cbaed7c8c9f490193ffc6e694` (`feat(rust): verify checkout idempotency and migrate to stable toolchain`).
- Current reviewed working-tree changes cover the stable-toolchain migration, stable-Clippy compatibility fixes, T07 CHK-01/02/04/05 suites, review/acceptance reports, and roadmap synchronization; they are ready for the next integration commit.
- The unrelated Android Room schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remains intentionally excluded.
- No production/shared database was touched; all disposable test databases were cleaned by exact name.
