# Next Recommended Task

## M5-T07 — Checkout and Order Creation (live continuation on the provisioned disposable environment)

**Status:** `IN_PROGRESS` — split live implementation started on 2026-12-09: Session 1 owns CHK-01/04 and Session 4 owns CHK-02/05. T04 QUOTE-01–03 are independently **ACCEPT** with final combined verification passed; Q dispositions, VAL-05/B-20, and UD-10 remain gated. CHK-03/06 and full T07 completion remain in later work.
**Priority:** `HIGH` · **Milestone:** [M5](milestones/M5.md) · **Task document:** [tasks/M5-T04.md](tasks/M5-T04.md)

## State at this handoff

- **[M5-T08.1](tasks/M5-T08.1.md) `COMPLETED`** — independently verified baseline (48-route inventory, deterministic fixtures, offline harness) under `rust/crates/pizzora-api/tests/common/m5/`.
- **[M5-T01](tasks/M5-T01.md) `COMPLETED`** (2026-12-07) — hermetic slice (`tests/m5_catalog_contracts.rs`, 6 tests) plus live verification (`tests/pg18_m5_catalog.rs`, 5 tests, 5/0 passed serially).
- **[M5-T06](tasks/M5-T06.md) `IN_PROGRESS`** — reviewed live scope is independently **ACCEPT** with final combined verification passed on 2026-12-08 (hermetic **155/0/59**, selected live **38/0**); its T07-dependent reservation lifecycle remains open.
- **[M5-T05](tasks/M5-T05.md) `IN_PROGRESS`** — live evidence complete for CPN-01/02/03/04 (`tests/pg18_m5_coupons.rs`, **4/0 passed in two serial runs** on the disposable PG 18.7 environment on 2026-12-08; report: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md)). **CPN-05 reservation lifecycle remains T07-gated; Q-1 untouched. Independent review is ACCEPT (2026-12-08) and final combined verification passed (hermetic 155/0/63, selected live 42/0); owner acceptance remains unrecorded.**
- **[M5-T02](tasks/M5-T02.md) `COMPLETED` (current contract only)** — split CART-01/02 (`tests/pg18_m5_cart_core.rs`) and CART-03/04 (`tests/pg18_m5_cart_persistence_concurrency.rs`) independently **ACCEPT** on 2026-12-08. Final combined verification: hermetic **155/0/67 across 41 groups**, selected live **46/0**. Regenerated IDs and last-writer-wins are observed only; UD-11 remains open. Evidence: [reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T03](tasks/M5-T03.md) `IN_PROGRESS`** — VAL-01–04 independently **ACCEPT** on 2026-12-08; final combined verification on 2026-12-09: hermetic **155/0/73 across 43 groups**, selected live **55/0**. VAL-05 B-20 parity remains gated and no divergence was changed. Evidence: [reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T04](tasks/M5-T04.md) `IN_PROGRESS`** — QUOTE-01–03 independently **ACCEPT** on 2026-12-09; final combined verification: hermetic **155/0/78 across 45 groups**, selected live **60/0**. Q-1/Q-2/Q-3 production changes, VAL-05/B-20, and UD-10 remain gated. Evidence: [reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains.** The pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete — do not pull them forward.
- **Hermetic workspace state:** **155 passed / 0 failed / 78 ignored across 45 groups** (the T03 validation/persistence suites add 3+3 ignored live tests and the T04 quote suites add 2+3; no live test executes in the hermetic run).

## Why T07 is next

M5 plan §11 order after T04 is T07 → T08.2. T01–T04 dependencies are satisfied through the accepted current-contract evidence, and the disposable live environment is proven. T07 may proceed on current checkout behavior while **Q-3/B-20 reconciliation remains separate**, **UD-10 does not authorize quote verification**, and **no real-money payment action is used**. CHK-03/06 and T07 completion require later cycles after these two packages.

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
- Run from `rust/` with the pinned 1.88.0 toolchain (`RUSTUP_TOOLCHAIN=1.88.0`; auto-installs on first use — if `cargo-fmt` is missing from the auto-installed toolchain, repair with `rustup toolchain uninstall 1.88.0 && rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy`).

## Remaining T07 split scope (current cycle)

- **T04 is accepted for QUOTE-01–03 only:** Q dispositions, VAL-05/B-20, and UD-10 remain gated.
- **Session 1 — CHK-01/04:** missing/blank/overlong idempotency keys, modifier-sensitive hashing, same-hash replay, different-hash conflict, concurrent identical-key exactly-one-order behavior; coupon/slot failures must not leak reservations or counts.
- **Session 4 — CHK-02/05:** empty/store-closed/zero-total/invalid payment or schedule/address IDOR/zone/unavailable/coupon/slot validation; COD/Razorpay statuses, address/total/GST/coupon/modifier snapshots, clear-cart true/false.
- **Later cycles:** CHK-03 inventory reservation/decrement/rollback/final-unit race; CHK-06 payment failure/cancel/expiry release and stock/slot restoration; Q-3/B-20 parity through their separate gated tasks; no quote verification unless UD-10 approves it.
- Reuse `seed_full_storefront_via_owner_api`, the T08.1 fixtures, and the `pg18_m5_delivery.rs`/`pg18_m5_coupons.rs` patterns for races and DB assertions. Exact-HEAD evidence with environment identity and cleanup inventory.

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

## Outstanding gates (unchanged)

- **UD-10 / UD-11:** owner decisions; Options D/B are proposals, not approvals.
- **M5 plan review:** required before any B-20.1/B-20.2 or Q-1/Q-2/Q-3 behavior change.
- **UD-06:** shared environments remain off limits.
- **T05/T06 lifecycle items (CPN-05, SLOT-04)** additionally need M5-T07 paths — keep them explicitly pending rather than partially claimed.

## Repository state at handoff

- Branch `rust-m4-auth`; HEAD `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged across all M5 sessions).
- Tracked diff (all pre-existing/external, preserved): `tests/common/mod.rs` (+2, `pub mod m5;`), the RT-01/API-01/API-02 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`).
- Untracked (all preserved, none committed): `tests/common/m5/`, `tests/m5_commerce_contracts.rs`, `tests/m5_catalog_contracts.rs`, `tests/m5_coupons_contracts.rs`, `tests/m5_delivery_contracts.rs`, `tests/pg18_m5_catalog.rs`, `tests/pg18_m5_delivery.rs`, `tests/pg18_m5_coupons.rs`, `tests/pg18_m5_cart_core.rs`, `tests/pg18_m5_cart_persistence_concurrency.rs`, `tests/pg18_m5_cart_validation.rs`, `tests/pg18_m5_validation_persistence_flags.rs`, `docs/reviews/M5_T06_IMPLEMENTATION_REPORT.md`, `docs/reviews/M5_T05_IMPLEMENTATION_REPORT.md`, the roadmap documents, `docs/RUST_PORT_M5_COMMERCE_PLAN.md`, `docs/RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md`, `docs/RUST_BEST_PRACTICES_ISSUES.md` (stray external audit), and the independent review reports.
- No staged changes, commits, or pushes for any M5 work.
