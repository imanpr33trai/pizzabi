# M5-T05 Implementation Report — Coupons and Discounts (Live Continuation)

| Field | Value |
|---|---|
| Task | **M5-T05 — Coupons and Discounts** (live continuation) |
| Session | Session 1 / implementation agent (w1:p1) — sole implementation owner for M5-T05 live continuation |
| Date | 2026-12-08 |
| Branch | `rust-m4-auth` |
| HEAD (start and end) | `920f9418af5453ace2178dab0d1dd2b742071b71` (unchanged; no commits/pushes) |
| Status | **IN_PROGRESS** — live evidence complete for CPN-01, CPN-02, CPN-03, and CPN-04. CPN-05 reservation lifecycle remains T07-pending; independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending; this report is not a self-acceptance. |
| Production changes | **None.** Test suite, documentation, and roadmap evidence only. No schema/migration change (migrations `0001`–`0011` untouched). |
| Session note | The sandbox reset wiped PostgreSQL before the live run. A BLOCKED report was sent to the orchestrator, which restored the environment using the documented NEXT_TASK.md recipe; execution then resumed from the bounded state without repeating authoring. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin` owned by that role.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as assigned.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`; deterministic fixtures (pincode `560001`, fixed paise values, per-user/global caps, time windows derived from `Utc::now()` only for active/expiry semantics).

## 2. Changed files

**Created:**
- `rust/crates/pizzora-api/tests/pg18_m5_coupons.rs` — 4 live tests + suite-local helpers (no shared-file edits).
- `docs/reviews/M5_T05_IMPLEMENTATION_REPORT.md` (this report).

**Roadmap evidence updated:** `docs/roadmap/tasks/M5-T05.md`, `NEXT_TASK.md`, `TASK_INDEX.md`, `PROJECT_STATUS.md`, `BLOCKED.md`, `milestones/M5.md`.

**Preserved untouched:** all prior M5 artifacts (`tests/common/m5/`, `m5_*_contracts.rs`, `pg18_m5_catalog.rs`, `pg18_m5_delivery.rs`), Session 3 remediation files (`src/routes/realtime.rs`, `src/middleware.rs`, `src/unit_tests.rs`, `tests/pg18_realtime_ws.rs`), the pre-existing `tests/common/mod.rs` +2 edit, and all review reports. No other session's work was modified, staged, or reverted.

## 3. Scenario matrix

| Scenario | Test | Assertions | Result |
|---|---|---|---|
| M5-CPN-01 | `pg18_m5_cpn01_available_listing_reasons_remaining_and_normalization` | Available list at subtotal 80000: eligible coupon present with `is_eligible=true`, `remaining_global_uses=5`, `remaining_user_uses=2`, `user_usage_count=0`, `estimated_discount_paise=10000`; high-min-order coupon present with `is_eligible=false` and a top-up reason beginning "Add " naming the minimum, `estimated_discount_paise=0`; not-started/expired/inactive rows excluded; ordering by `min_order_paise` ascending; without subtotal both coupons are eligible with zero estimate; **case normalization**: lowercase code at the quote redeems the uppercase stored coupon and echoes the normalized code with the correct discount | **PASS** |
| M5-CPN-02 | `pg18_m5_cpn02_eligibility_negative_matrix` | Quote negatives: inactive → **422 COUPON_INACTIVE**; not-started → **422 COUPON_NOT_STARTED**; expired → **422 COUPON_EXPIRED**; min-order → **422 COUPON_MIN_ORDER_NOT_MET**; unknown code → **422 COUPON_NOT_FOUND** (lookup-by-code uses `DbError::Unprocessable`, distinct from owner-CRUD by-id 404). Global limit: one COD redemption then a second checkout → **422 COUPON_USAGE_LIMIT_REACHED**; per-user limit: second checkout → **422 COUPON_USER_LIMIT_REACHED**. The sequential attempts are rejected at `validate_coupon_for_quote` before the reserve stage (see the race distinction below) | **PASS** |
| M5-CPN-03 | `pg18_m5_cpn03_owner_crud_usage_limits_and_delete_semantics` | Owner create normalizes a lowercase code to uppercase at persistence; owner list contains it with `usage_count=0`; PATCH updates discount/min-order/max_uses/per-user (200); duplicate code → **409 COUPON_CODE_EXISTS**; unknown id → **404 COUPON_NOT_FOUND**; malformed timestamp → **400 INVALID_TIMESTAMP**; one real redemption then PATCH `max_uses=0` → **400 INVALID_MAX_USES** (below current usage), PATCH `max_uses=1` (== usage) allowed; DELETE used → 204 with row retained `is_active=false` (soft-deactivate), excluded from the customer available list and rejected at quote with **422 COUPON_INACTIVE**; DELETE unused → 204 with the row removed (hard delete) | **PASS** |
| M5-CPN-04 | `pg18_m5_cpn04_concurrent_final_global_use` | Three independent final-global-use races with fresh `max_uses=1` coupons. Each race: two checkout requests released through a `tokio::sync::Barrier(2)` with distinct idempotency keys; exactly **one 201** and exactly **one 409 COUPON_USAGE_LIMIT_REACHED** per race; DB per coupon: `usage_count=1`, `coupon_redemptions` rows=1, `coupon_reservations` rows=1. Determinism comes from the reservation path's `FOR UPDATE` coupon-row lock, not timing | **PASS** (all three races) |

Existing hermetic negatives (`tests/m5_coupons_contracts.rs`, 3 tests) are preserved and re-verified below.

## 4. Exact commands and results

Run from `rust/` with the pinned 1.88.0 toolchain, `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_coupons --all-features --locked -- --ignored --test-threads=1` (live, disposable PG 18.7) | **4 passed / 0 failed / 0 ignored**, exit 0 — two serial runs after the final expectation correction, identical |
| `cargo test -p pizzora-api --test pg18_http_contracts pg18_catalog_zones_slots_images_and_disabled_storage --all-features --locked -- --ignored --test-threads=1` | **1 passed / 0 failed / 0 ignored** (16 filtered out) — related regression green |
| `cargo test -p pizzora-api --test m5_coupons_contracts --all-features --locked` | **3 passed / 0 failed / 0 ignored** — hermetic negatives preserved |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | exit 0 (fixture builder carries `#[expect(clippy::too_many_arguments)]` with justification, per the repo's existing pattern) |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 63 ignored across 39 groups**, exit 0 |
| `git diff --check` | exit 0 |

Hermetic-total provenance: the bounded state's hermetic record was already 155 passed / 63 ignored / 39 groups including this suite's +4 ignored live tests. No live test was executed in the hermetic run.

## 5. Concurrency and database evidence

- Three final-global-use races, each with exactly one winner (201) and one `409 COUPON_USAGE_LIMIT_REACHED` loser.
- Per-race database assertions (on the test's own `pizzora_it_%` database): `coupons.usage_count = 1`; `coupon_redemptions` rows for the coupon = 1; `coupon_reservations` rows for the coupon = 1.
- **Status-code distinction verified from source and live behavior:** sequential re-use is rejected at `validate_coupon_for_quote` (`use_conflict_on_limit=false` → **422**) before the reserve stage, while the concurrent race loser reaches `reserve_coupon_for_order` under the row lock (`use_conflict_on_limit=true` → **409**). Unknown-code lookup uses `DbError::Unprocessable` (422), whereas owner-CRUD by-id uses `DbError::NotFound` (404).

## 6. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_0731dbecc0d7` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases. No other databases or roles were touched: `pizzora_admin` and `pizzora_it_admin` remain intact; no broad cleanup was performed.
- Final `pg_stat_activity` check: zero active non-idle DB sessions.
- HEAD `920f9418` unchanged; the only new untracked source file is the suite (plus this report and roadmap evidence edits).

## 7. Limitations and remaining gated work

- **CPN-05 reservation lifecycle is not claimed:** pending reservation, commit-on-success, failure/expiry/cancel release, and usage-increment-only-on-commit require **M5-T07** (checkout/payment/cancel/expiry paths). Database assertions here cover over-redemption invariants (counts) only, never reservation status semantics.
- **Q-1 (quote delivery-minimum parity)** is a separate open task; not implemented or asserted here.
- **UD-10/UD-11** remain owner decisions; no proposals implemented. **B-20** reconciliation remains behind the M5 plan review.
- This report records implementation and my own verification only. **Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending**; M5-T05 stays `IN_PROGRESS` while the T07-dependent acceptance remains.
- Listing responses' time fields (`starts_at`/`ends_at`) and quote `server_now` are wall-clock-derived; assertions avoid depending on their exact values.

## 8. Next recommended step

M5-T02/T03 — Cart operations and validation live continuation (plan order T05 → T02/T03 → T04 → T07 → T08.2), on the same disposable environment, followed by Session 2's independent review of this suite after the orchestrator's review-slot grant.
