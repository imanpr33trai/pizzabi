# M5-T06 Implementation Report — Delivery Zones and Scheduled Slots (Live Continuation)

| Field | Value |
|---|---|
| Task | **M5-T06 — Delivery Zones and Scheduled Slots** (live continuation) |
| Session | Session 1 / implementation agent (w1:p1) — sole implementation owner for M5-T06 live continuation |
| Date | 2026-12-07 |
| Branch | `rust-m4-auth` |
| HEAD (start and end) | `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; no commits/pushes) |
| Status | **IN_PROGRESS** — live evidence complete for ZONE-01, SLOT-01, SLOT-02, SLOT-03, and the SLOT-04 in-use delete-guard boundary. T07-dependent reservation lifecycle and Q-1 remain open. Independent review (Session 2) and orchestrator acceptance are pending; this report is not a self-acceptance. |
| Production changes | **None.** Test suite, documentation, and roadmap evidence only. No schema/migration change (migrations `0001`–`0011` untouched). |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Version delta vs the historical M2/M4 18.6 environment is recorded, not silent.
- Slot pre-flight (before the live runs): cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, slot date `2099-01-01`, past date/cutoff `2020-01-01`, fixed IST times, fixed capacities).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_delivery.rs` — 5 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_T06_IMPLEMENTATION_REPORT.md` (this report).

**Roadmap evidence updated:** `docs/roadmap/tasks/M5-T06.md`, `NEXT_TASK.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `BLOCKED.md`, `milestones/M5.md`.

**Preserved untouched:** all prior M5 artifacts (`tests/common/m5/`, `m5_*_contracts.rs`, `pg18_m5_catalog.rs`), Session 3 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`), the pre-existing `tests/common/mod.rs` +2 edit, and both independent review reports. No other session's work was modified, staged, or reverted.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| M5-ZONE-01 | `pg18_m5_zone01_serviceability_and_owner_crud` | Owner zone create 201; public serviceability **hit** (zone payload with min order/fee/ETA, message); serviceability **miss** on unserviced pincode (zone=null); owner list contains zone; PATCH rename/min-order/fee/ETA 200; duplicate pincode → **409 DELIVERY_ZONE_EXISTS**; unknown id → **404 ZONE_NOT_FOUND**; zero min-order/fee boundary accepted 201; deactivation hides zone from serviceability while owner list keeps it (`is_active=false`); DELETE 204 → miss + absent from owner list | **PASS** |
| M5-SLOT-01 | `pg18_m5_slot01_listing_bookability_owner_crud_and_capacity_guards` | Public listing by type/date with `Asia/Kolkata` timezone, `is_bookable=true`, remaining=3, reserved=0; fulfillment-type and date filters exclude; owner listing with filters includes; duplicate date/type/start → **409 SLOT_ALREADY_EXISTS**; deactivated slot hidden publicly but owner-visible with reason **"Slot deactivated"**; past-cutoff slot reason **"Booking cutoff passed"**; two real reservations → DB `reserved_count=2`, reservation rows=2; PATCH capacity 1 → **409 SLOT_CAPACITY_BELOW_RESERVED**; capacity 0 → **400 INVALID_SLOT_CAPACITY**; capacity=reserved(2) allowed → public **"Slot full"**, remaining=0; unknown id → **404 SLOT_NOT_FOUND** | **PASS** |
| M5-SLOT-02 | `pg18_m5_slot02_scheduled_checkout_validation_matrix` | SCHEDULED without id → **400 SCHEDULED_SLOT_REQUIRED**; ASAP with slot id → **400 UNEXPECTED_SCHEDULED_SLOT**; unknown id → **404 SLOT_NOT_FOUND**; DELIVERY on PICKUP slot → **422 SLOT_UNAVAILABLE**; inactive slot → **422 SLOT_UNAVAILABLE**; past cutoff → **422 SLOT_CUTOFF_PASSED**; capacity-1 slot filled once → second checkout → **409 SLOT_FULL**; valid scheduled COD → **201**, `idempotent_replay=false`, order `PLACED`, DB reserved=1; valid ASAP without slot id → 201 | **PASS** |
| M5-SLOT-03 | `pg18_m5_slot03_concurrent_final_seat_race` | Three independent final-seat races on distinct capacity-1 slots (18:00/19:00/20:00 on 2099-01-01). Each race: two checkout requests released through a `tokio::sync::Barrier(2)` with distinct idempotency keys; exactly **one 201** and exactly **one 409 SLOT_FULL** per race; DB per slot: `reserved_count=1`, `scheduled_slot_reservations` rows=1, `orders` rows=1. Determinism comes from the checkout transaction's `FOR UPDATE` row lock, not timing | **PASS** (all three races) |
| SLOT-04 boundary | `pg18_m5_slot04_boundary_in_use_delete_guard` | Real scheduled COD checkout creates an in-use slot (reserved=1, reservation row present); DELETE in-use slot → **409 SLOT_IN_USE**; DELETE unused slot → 204 and absent from owner list | **PASS** |

Existing hermetic negatives (`tests/m5_delivery_contracts.rs`, 4 tests) are preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_delivery -- --ignored --test-threads=1` (live, disposable PG 18.7) | **5 passed / 0 failed / 0 ignored**, exit 0 — three runs total (initial, repeat, and after formatting), identical outcomes |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related regression green |
| `cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked` | **4 passed / 0 failed / 0 ignored** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 59 ignored across 38 groups**, exit 0 |
| `git diff --check` | exit 0 |

Hermetic-total provenance: the previous recorded state was 145 passed / 54 ignored / 37 groups. This suite adds exactly **+5 ignored live tests** and **+1 group** (to 59/38). The additional hermetic passes (145 → 155) and earlier ignored deltas come from external RT-01/API-01/API-02 remediation work in the tree, not from this suite. No live test was executed in the hermetic run.

## 5. Concurrency and database evidence

- Three capacity-1 final-seat races, each with exactly one winner (201) and one `409 SLOT_FULL` loser.
- Per-race database assertions (on the test's own `pizzora_it_%` database): `scheduled_slots.reserved_count = 1`; `scheduled_slot_reservations` rows for the slot = 1; `orders` rows for the slot = 1.
- Capacity-guard test uses two real checkouts to reach `reserved_count=2`, then proves the `SLOT_CAPACITY_BELOW_RESERVED` conflict and the `capacity == reserved` allowance that yields a public "Slot full" with `remaining_capacity = 0`.

## 6. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_689654e40c24` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `920f9418` unchanged; `git status` shows only the pre-existing tracked changes (`tests/common/mod.rs`, `tests/pg18_realtime_ws.rs`, plus the other session's `src` edits) and the new untracked suite file.

## 7. Limitations and remaining gated work

- **SLOT-04 lifecycle is not claimed:** COD commit semantics, Razorpay-pending active reservation, failure/expiry/cancel release, and full reservation lifecycle require **M5-T07** (checkout/payment/cancel/expiry paths). The in-use delete guard alone was verified here, as scoped.
- **Q-1 (quote delivery-minimum parity)** is a separate open task; not implemented or asserted here.
- **UD-10/UD-11** remain owner decisions; no proposals implemented. **B-20** reconciliation remains behind the M5 plan review.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:pT) and orchestrator acceptance (w1:pV) are pending**; M5-T06 stays `IN_PROGRESS` while the T07-dependent acceptance remains.
- The `AvailableSlotsResponse.server_now` and `ScheduledSlotDto.cutoff_at` are wall-clock-derived fields of the live responses; assertions intentionally avoid depending on their exact values.

## 8. Next recommended step

M5-T05 — Coupons and Discounts live continuation (plan order T06 → T05 → T02/T03 → T04 → T07 → T08.2), on the same disposable environment, followed by Session 2's independent review of this suite after the orchestrator's review-slot grant.
