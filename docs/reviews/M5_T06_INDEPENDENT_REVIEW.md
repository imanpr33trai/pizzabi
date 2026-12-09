# Independent Review — M5-T06 Live Continuation (Session 1 deliverable)

- **Reviewer:** Session 2 (w1:pT), sole independent reviewer for this deliverable
- **Review date:** 2026-12-07 (source/diff review + hermetic reproduction + live verification on the exclusive reviewer DB slot)
- **Repository:** `/workspace/pizzabi`, branch `rust-m4-auth`, HEAD `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; reviewer made no commits)
- **Subject under review:** `rust/crates/pizzora-api/tests/pg18_m5_delivery.rs` (5 live `#[ignore]`d tests, untracked), `docs/reviews/M5_T06_IMPLEMENTATION_REPORT.md`, the M5-T06-related roadmap updates, and the actual zone/slot/checkout router/handlers/services/SQL they assert against.
- **Prior verdicts preserved:** M5-T01 ACCEPT; RT-01/API-01/API-02 remediation ACCEPT; M5-T05 ACCEPT WITH LIMITATIONS. No roadmap task started; no implementation or roadmap file modified by this review.

## Verdict

**ACCEPT (scoped to the reviewed deliverable: ZONE-01, SLOT-01, SLOT-02, SLOT-03, and the SLOT-04 in-use delete-guard boundary).** All five live tests were independently executed twice by this reviewer (5/0 both runs), the image/catalog regression passed 1/0, all hermetic checks passed, and every asserted behavior was verified line-by-line against the production services — including the final-seat race, whose determinism comes from a real `SELECT ... FOR UPDATE` row lock in the checkout transaction, not from timing or test-side expected-value duplication. No defects found.

**This verdict does not complete M5-T06.** The task must remain `IN_PROGRESS`: the SLOT-04 reservation lifecycle (COD commit semantics, Razorpay-pending active reservation, failure/expiry/cancel release) remains **M5-T07-gated**, and **Q-1** (quote delivery-minimum parity) remains **open and untouched** (confirmed in `BLOCKED.md`: `OPEN — PROPOSED FIX NOT APPLIED`). Independent review acceptance ≠ owner acceptance (pending with the orchestrator).

## Commands and results (all executed by this reviewer; hermetic runs touched no database)

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | **4 passed / 0 failed / 0 ignored** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 59 ignored across 38 groups**, exit 0 (reviewer tallied: 38 result groups; passes sum to 155; ignored sum to 59 = 54 prior + 5 new delivery live tests, none executed hermetically) |
| `git diff --check` | exit 0 |
| Live 1: `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_delivery --all-features --locked -- --ignored --test-threads=1` | **5 passed / 0 failed / 0 ignored**, exit 0, 4.47s — all five tests individually `ok` |
| Live regression: `... cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed** (16 filtered), exit 0, 0.93s |
| Live 2 (repeat of the delivery suite for race flake evidence): same command as Live 1 | **5 passed / 0 failed / 0 ignored**, exit 0, 4.20s — the final-seat race passed again; two independent green runs |

Environment identity captured live: **PostgreSQL 18.7 (Ubuntu 18.7-1.pgdg24.04+5), 127.0.0.1:5432**, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`. Pre-flight confirmed the granted baseline: no other active test process, zero `pizzora_it_%` databases, no other DB session. HEAD `920f9418` unchanged.

## Item-by-item verification (each independently executed live and source-checked)

1. **ZONE-01** (`pg18_m5_zone01_serviceability_and_owner_crud`): serviceability hit returns zone payload (min order 20,000 / fee 4,000 / ETA 30) and miss returns `zone=null` — matches `zones.rs:30` (`WHERE pincode = $1 AND is_active = TRUE`). Owner CRUD verified: duplicate pincode → 409 `DELIVERY_ZONE_EXISTS` (`zones.rs:130`), unknown id → 404 `ZONE_NOT_FOUND` (`:176/:279`), zero min-order/fee boundary accepted (validation only rejects negatives: `:89-97`), deactivation hides the zone publicly while the owner list retains it inactive, DELETE → 204 + miss + absent. **VERIFIED.**
2. **SLOT-01** (`pg18_m5_slot01_listing_bookability_owner_crud_and_capacity_guards`): public listing filtered by type/date with `Asia/Kolkata` and bookability reasons exactly matching `slots.rs:429-435` (`"Slot deactivated"`, `"Booking cutoff passed"`, `"Slot full"`; `remaining_capacity = max(0, max-reserved)`). Duplicate → 409 `SLOT_ALREADY_EXISTS` (`:167`); capacity 0 → 400 `INVALID_SLOT_CAPACITY` (`:130/:230`); capacity below reserved → 409 `SLOT_CAPACITY_BELOW_RESERVED` (`:236`); capacity == reserved(2) allowed → publicly full with remaining 0; unknown id → 404 `SLOT_NOT_FOUND`. Reserved-count setup uses **two real checkouts** (DB `reserved_count=2`, 2 reservation rows) — real state, not seeded counters. **VERIFIED.**
3. **SLOT-02** (`pg18_m5_slot02_scheduled_checkout_validation_matrix`): every negative maps to production code — `SCHEDULED_SLOT_REQUIRED` 400 (`checkout.rs:242`), `UNEXPECTED_SCHEDULED_SLOT` 400 (`:306`), `SLOT_NOT_FOUND` 404 (`:260`), `SLOT_UNAVAILABLE` 422 for fulfillment mismatch and inactive (`:273`), `SLOT_CUTOFF_PASSED` 422 (`:279`), `SLOT_FULL` 409 after a real first reservation (`:285`). Valid scheduled COD → 201, `idempotent_replay=false`, order `PLACED`, DB reserved=1; valid ASAP without slot id → 201. **VERIFIED.**
4. **SLOT-03** (`pg18_m5_slot03_concurrent_final_seat_race`): three independent capacity-1 races, each two checkouts released through `tokio::sync::Barrier(2)` with **distinct idempotency keys**; exactly one 201 and one 409 `SLOT_FULL` per race; per-slot DB invariants `reserved_count=1`, exactly one `scheduled_slot_reservations` row, exactly one order. **Determinism is real:** the checkout transaction selects the slot row `FOR UPDATE` (`checkout.rs:247-254`), checks `reserved_count >= max_capacity` under that lock, increments it, and inserts the reservation in the same transaction (`:292-296`, `:452`). The second transaction blocks on the row lock until the first commits, then observes `reserved_count=1` and fails with `SLOT_FULL` — a transactional-locking outcome, not a timing outcome. Assertions compare live HTTP statuses and actual DB rows, not test-duplicated expected values. **VERIFIED twice (both independent runs green).**
5. **SLOT-04** (`pg18_m5_slot04_boundary_in_use_delete_guard`): in-use slot → 409 `SLOT_IN_USE` (`slots.rs:294-345`: `FOR UPDATE` + existence check across `scheduled_slot_reservations` OR `orders`); unused slot → 204 and absent from owner list. **Scope check passed:** neither the test nor the report claims COD commit semantics, Razorpay-pending reservations, failure/expiry/cancel release, or any other T07 lifecycle behavior; Q-1 is not implemented or asserted anywhere in the suite. **VERIFIED.**
6. **Fixtures/isolation:** deterministic pincode `560001`, slot date `2099-01-01`, past date/cutoff `2020-01-01`, fixed IST times and capacities; wall-clock-derived fields (`server_now`, `cutoff_at`) deliberately not asserted exactly (implementation report §7). Real HTTP router + real migrated DB per test via the existing `setup_pool()` harness; relationship with `tests/m5_delivery_contracts.rs` (4 hermetic tests) is complementary and both pass. **No unrelated DB or role was touched:** cleanup dropped only the explicitly identified new leftover by exact name (below); no `DROP ROLE`/`ALTER ROLE` of any kind.

## Findings

| ID | Severity | Finding | Evidence |
|---|---|---|---|
| T06-R-F01 | P3 | Inherited harness observations (pre-existing `tests/common/mod.rs`, unchanged by this task): `setup_pool()` has no in-code loopback/disposable guard on `DATABASE_URL` (procedural boundary + `pizzora_it_%` pattern only), requires serial `--test-threads=1` (not code-enforced), and tears down lazily (last test's DB persists until the next run or explicit cleanup). Same substance as findings T01-R-F01..F03 in `M5_T01_INDEPENDENT_REVIEW.md`; not introduced or worsened by this suite. | `tests/common/mod.rs:153-216`; this run's cleanup below |
| T06-R-F02 | info | The race evidence is single-node by design (one database, two tasks on one process). It proves the row-lock invariant; it does not exercise multi-instance races — acceptable for M5-T06 scope, and no multi-instance claim is made in the report. | `pg18_m5_delivery.rs:913-1003`; implementation report §5 |

No P0/P1/P2 findings; no required fixes. Session 1 does not need to change anything for this deliverable.

## Roadmap consistency (read, not modified)

`tasks/M5-T06.md` (status `IN_PROGRESS`, §15 fifth-session entry with exact counts), `NEXT_TASK.md` (next = M5-T05 live continuation; T06 lifecycle explicitly T07-gated), `TASK_INDEX.md`, `PROJECT_STATUS.md`, `BLOCKED.md` (M5-LIVE-PG `PARTIALLY RESOLVED`; Q-1 still `OPEN — PROPOSED FIX NOT APPLIED`), and `milestones/M5.md` are mutually consistent with the implementation report and with this review's independent results. The report's provenance note is accurate: this suite adds exactly +5 ignored live tests and +1 group over the 155/0/54 state this reviewer measured for the remediation review; hermetic pass count unchanged at 155.

## Cleanup evidence (exact names, no broad cleanup, no role changes)

- After the three live invocations, the only leftover `pizzora_it_%` database was **`pizzora_it_a98aebc85ff0`** (created by this review's final run).
- Dropped by exact name: `DROP DATABASE "pizzora_it_a98aebc85ff0"` (0 backends terminated). No other database was touched.
- Final inventory: `pg_database` = `pizzora_admin`, `postgres`, `template0`, `template1`; leftover `pizzora_it_%` count = **0**; `pizzora_it_admin` present, `rolsuper=t`.

## Acceptance layers

Implementation completion (Session 1, `M5_T06_IMPLEMENTATION_REPORT.md`) ≠ independent review acceptance (this document) ≠ owner acceptance (pending with the orchestrator). M5-T06 remains `IN_PROGRESS` with the T07 lifecycle and Q-1 visibly pending, exactly as its task document records.
