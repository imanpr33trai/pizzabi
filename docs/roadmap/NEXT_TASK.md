# Next Recommended Task

## M5-T07 — Checkout and Order Creation (remaining gated/lifecycle scope)

**Status:** `IN_PROGRESS` — CHK-01..06 current-contract evidence is independently **ACCEPT** with final combined verification passed on 2026-12-11 (stable hermetic **155/0/90 across 49 groups**, selected live **72/0**). Remaining work is worker-driven expiry lifecycle evidence, Q-3/B-20 parity through gated tasks, and the T07-ZERO-TOTAL owner disposition. UD-10 quote verification remains blocked.
**Priority:** `HIGH` · **Milestone:** [M5](milestones/M5.md) · **Task document:** [tasks/M5-T07.md](tasks/M5-T07.md)

## State at this handoff

- **[M5-T08.1](tasks/M5-T08.1.md) `COMPLETED`** — independently verified baseline (48-route inventory, deterministic fixtures, offline harness) under `rust/crates/pizzora-api/tests/common/m5/`.
- **[M5-T01](tasks/M5-T01.md) `COMPLETED`** (2026-12-07) — hermetic slice (`tests/m5_catalog_contracts.rs`, 6 tests) plus live verification (`tests/pg18_m5_catalog.rs`, 5 tests, 5/0 passed serially).
- **[M5-T06](tasks/M5-T06.md) `IN_PROGRESS`** — reviewed live scope is independently **ACCEPT** with final combined verification passed on 2026-12-08 (hermetic **155/0/59**, selected live **38/0**); its T07-dependent reservation lifecycle remains open.
- **[M5-T05](tasks/M5-T05.md) `IN_PROGRESS`** — live evidence complete for CPN-01/02/03/04 (`tests/pg18_m5_coupons.rs`, **4/0 passed in two serial runs** on the disposable PG 18.7 environment on 2026-12-08; report: [reviews/M5_T05_IMPLEMENTATION_REPORT.md](../reviews/M5_T05_IMPLEMENTATION_REPORT.md)). **CPN-05 reservation lifecycle remains T07-gated; Q-1 untouched. Independent review is ACCEPT (2026-12-08) and final combined verification passed (hermetic 155/0/63, selected live 42/0); owner acceptance remains unrecorded.**
- **[M5-T02](tasks/M5-T02.md) `COMPLETED` (current contract only)** — split CART-01/02 (`tests/pg18_m5_cart_core.rs`) and CART-03/04 (`tests/pg18_m5_cart_persistence_concurrency.rs`) independently **ACCEPT** on 2026-12-08. Final combined verification: hermetic **155/0/67 across 41 groups**, selected live **46/0**. Regenerated IDs and last-writer-wins are observed only; UD-11 remains open. Evidence: [reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T02_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T03](tasks/M5-T03.md) `IN_PROGRESS`** — VAL-01–04 independently **ACCEPT** on 2026-12-08; final combined verification on 2026-12-09: hermetic **155/0/73 across 43 groups**, selected live **55/0**. VAL-05 B-20 parity remains gated and no divergence was changed. Evidence: [reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T03_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T04](tasks/M5-T04.md) `IN_PROGRESS`** — QUOTE-01–03 independently **ACCEPT** on 2026-12-09; final combined verification: hermetic **155/0/78 across 45 groups**, selected live **60/0**. Q-1/Q-2/Q-3 production changes, VAL-05/B-20, and UD-10 remain gated. Evidence: [reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T04_ACCEPTANCE_AND_VERIFICATION.md).
- **[M5-T07](tasks/M5-T07.md) `IN_PROGRESS`** — CHK-01..06 current-contract evidence independently **ACCEPT** on 2026-12-11; final combined verification: stable hermetic **155/0/90 across 49 groups**, selected live **72/0**. Remaining work is worker-driven expiry evidence, Q-3/B-20 parity, UD-10, and T07-ZERO-TOTAL. Evidence: [reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).
- **No hermetic M5 authoring remains.** The pre-DB checkout cart-parse/`EMPTY_CART` and env-flag `FEATURE_DISABLED` paths belong to T07/T02/T03/T04, whose prerequisites are incomplete — do not pull them forward.
- **Hermetic workspace state:** **155 passed / 0 failed / 90 ignored across 49 groups** under the owner-authorized stable toolchain (the T07 checkout suites add 3+4+3+2 ignored live tests; no live test executes in the hermetic run).

## Why remaining T07 scope is next

M5 plan §11 order is T07 → T08.2, and T07 remains the active task. All six current-contract checkout scenario groups are now independently accepted with reproducible live evidence. Remaining T07 work is worker-driven expiry evidence if the owner requires it in this task, while Q-3/B-20 parity remains separate and UD-10 still does not authorize checkout quote verification. No real-money payment action is authorized.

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

## Remaining T07 scope

- **Accepted:** CHK-01..06 current-contract evidence, including idempotency, validation/snapshots, inventory races/rollback, payment-failure and cancellation release/restoration, and stable replay after cancellation.
- **Worker expiry:** cancellation release/restoration is proven; worker-driven expiry was not claimed because `pizzora-workers` is not a dependency of the API test target. Any workers-side expiry suite requires a separate bounded authorization.
- **Gates:** Q-3/B-20 parity through their separate reviewed tasks; no checkout quote verification unless UD-10 explicitly approves it; T07-ZERO-TOTAL requires an owner/accepted-contract disposition.
- Reuse `seed_full_storefront_via_owner_api`, the T08.1 fixtures, and the existing checkout suites for any authorized follow-up. Exact-HEAD evidence with environment identity and cleanup inventory.

## Verification record (2026-12-11, M5-T07 CHK-03/06 + combined T07 verification)

- Independent review: checkout inventory race **3/0 twice**, checkout lifecycle **2/0**, combined idempotency **3/0** and validation/snapshots **4/0**, commerce regression **1/0**, hermetic baseline **17/0**, workspace **155/0/90 across 49 groups**; fmt/Clippy/`git diff --check` exit 0.
- Orchestrator final combined verification: workspace **155/0/90**, selected live **72/0** (quotes 2+3, cart 2+2, validation 3, persistence/flags 2+4, coupons 4, delivery 5, catalog 5, image 1, checkout idempotency 3, snapshots 4, inventory race 3, lifecycle 2, realtime WS 10, HTTP contracts 17).
- Evidence-count correction: the reproduced hermetic state is **155/0/90 across 49 groups**, not Session 4's reported 92/50 (review finding T07B-R-F01).
- Final-run leftover `pizzora_it_bb79d5582a91` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T07_CHK03_06_INDEPENDENT_REVIEW.md](../reviews/M5_T07_CHK03_06_INDEPENDENT_REVIEW.md) and [M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-10, M5-T07 reconciliation + stable compatibility)

- Parallel-history reconciliation merge: `e85be0163208632994dd9dfc7c75ffd6ea3bac04`; post-merge fmt/Clippy, checkout snapshots **4/0**, hardened coupons **4/0**, golden parity **11/0**, UniFFI **13/0**, and workspace **155/0/85 across 47 groups** all passed.
- Finding-ID collision reconciled: `T07-R-F01` remains the reviewer's P3 harness observation; the full-discount delivery zero-total contract question is **T07-ZERO-TOTAL**.
- Post-merge leftover `pizzora_it_3c7a2f627fad` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
- Evidence: [M5_T07_ACCEPTANCE_AND_VERIFICATION.md](../reviews/M5_T07_ACCEPTANCE_AND_VERIFICATION.md).

## Verification record (2026-12-09, M5-T07 cycle 1 + stable compatibility)

- Independent review: checkout idempotency **3/0**, validation/snapshots **4/0**, commerce regression **1/0**, workers **4/0**, golden parity **11/0**, payments units **6/0**, workspace Clippy PASS, workspace **155/0/83 across 47 groups** at review time.
- Orchestrator final verification after CPN-04 race hardening: fmt/Clippy PASS, workspace **155/0/85 across 47 groups**, selected live **71/0**.
- Selected live coverage: quotes 2+3, cart 2+2, validation 3, VAL-03 2, VAL-04 four dedicated processes, coupons 4, delivery 5, catalog 5, image 1, realtime WS 10, HTTP contracts 17, checkout 3+4, workers 4.
- CPN-04 hardening accepts either canonical race-loser outcome (`422` validate-stage or `409` reserve-stage) while preserving one winner and all DB invariants.
- Final-run leftover `pizzora_it_ec9169b886e7` dropped by exact name; zero test DBs; `pizzora_admin` and `pizzora_it_admin` intact.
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
- **T07-ZERO-TOTAL:** owner/accepted-contract disposition required for full-discount delivery zero-total semantics.
- **UD-06:** shared environments remain off limits.
- **T05/T06 lifecycle items (CPN-05, SLOT-04)** need M5-T07 paths; T07 itself still needs CHK-03/06.

## Repository state at handoff

- Branch `rust-m4-auth`; latest pushed integration commit `e85be0163208632994dd9dfc7c75ffd6ea3bac04` (`merge: reconcile M5-T07 cycle and stable-toolchain cleanup`).
- That merge preserves cycle-1 checkout evidence and CPN-04 race-loser hardening, the stable-toolchain selection, stable-Clippy compatibility fixes, confirmed-unused dependency cleanup, and the T07-ZERO-TOTAL contract question.
- The unrelated `app/schemas/com.example.core.database.PizzoraDatabase/4.json` remains untracked and is not part of this work.
- No production/shared database state was changed; all disposable test databases were cleaned.
