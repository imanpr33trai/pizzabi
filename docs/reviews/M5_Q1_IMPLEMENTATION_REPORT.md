# Q-1 Implementation Report — Delivery-Minimum Quote Parity (D-05)

| Field | Value |
|---|---|
| Task | **Q-1 — Delivery Minimum Order Quote Parity** (owner decision D-05, M5 owner decision register §9.6/§11, APPROVED — M5 plan as written) |
| Session | Session 1 / implementation agent (w1:p1) — owner of Q-1 in the designated worktree |
| Date | 2026-12-12 |
| Worktree / branch | `/workspace/worktree/pizzabi-m5-q1`, branch `m5-q1-impl` |
| Base | `6e32d5e` (includes Q-3, B-20.1/B-20.2, and the D-01 zero-total disposition) |
| Status | Implementation and live verification complete for the full granted matrix. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. |
| Scope discipline | Exactly the scoped production block in `services/pricing.rs`, the owned Q-1 contract.rs note, the two owned existing-suite reconciliations, one new focused suite, the task document, and this report. No other file touched. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- **Two live attempts.** The first granted slot failed pre-flight: a sandbox reset had wiped PostgreSQL entirely (no client/server binaries, zero dpkg postgres packages, missing `/usr/lib/postgresql`, `/var/lib/postgresql`, `/etc/postgresql`, `/usr/share/postgresql-common`, and `127.0.0.1:5432` connection refused). Per `docs/roadmap/NEXT_TASK.md` line 40 protocol the blocker was reported to the orchestrator instead of reprovisioning; the orchestrator restored the environment using the documented NEXT_TASK.md recipe and regranted the slot.
- Pre-flight before the successful live runs: `psql` present, `SELECT version()` = PostgreSQL 18.7, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions. The implementation slot was exclusive as granted by the orchestrator.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test (migrations 0001–0011); serial `--test-threads=1`; deterministic fixtures (pincode `560001` zone with min 20_000/fee 4_000, seeded Medium variant 30_000, crust 5_000, boundary variants created through the owner API).

## 2. Implemented behavior change (D-05)

`quote_price` in `rust/crates/pizzora-api/src/services/pricing.rs` now enforces the delivery minimum at the established zone-resolution boundary. After the zone row is fetched and before the delivery fee is assigned (and before coupon validation — the same ordering as checkout), the service compares the **pre-discount** `evaluated.subtotal_paise` against the zone's `min_order_paise` for **delivery only** and returns:

- **Status/code:** `422 DELIVERY_MIN_ORDER_NOT_MET`
- **Message:** the accepted Rust checkout form — `Minimum order amount for delivery to {pincode} is Rs {min_order_paise / 100}.`
- **Details:** `min_order_paise` = the zone minimum as a decimal string

This mirrors the existing accepted `services/checkout.rs` block exactly (status, message form, detail, pre-discount basis). Preserved: pickup behavior (no zone block executes), unserviceable-zone behavior (`ZONE_UNSERVICEABLE` still fires first for unzoned pincodes), integer-paise arithmetic, and fee/zone semantics (the fee is only assigned after the minimum is met). Checkout is untouched; no helper refactor, no new error type, no migration.

## 3. Changed files

**Production (one scoped block):**
- `rust/crates/pizzora-api/src/services/pricing.rs` — the delivery-minimum check with a D-05 doc comment; nothing else changed.

**Tests (owned files):**
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — only the Q-1 gap note, now RESOLVED under D-05 with the historical baseline preserved in the comment.
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs` — the Q-1 divergence case (below-minimum zone `560002`, min 100_000) now asserts the canonical 422 envelope with message `Minimum order amount for delivery to 560002 is Rs 1000.` and detail `100000`. The Q-2 empty-items observation is preserved **without weakening** by isolating it on the zone-free path (no address, no pincode): an empty delivery quote still returns 200 with subtotal 0 and no fee, proving no `EMPTY_CART` guard exists; a zone-resolving empty delivery quote now hits the delivery minimum first, which is Q-1 behavior, not Q-2. Q-2 behavior itself is untouched. Module doc updated.
- `rust/crates/pizzora-api/tests/pg18_m5_quote_checkout_consistency.rs` — the below-minimum section now proves quote/checkout parity: the quote asserts 422 with message `Minimum order amount for delivery to 560001 is Rs 200.` and detail `20000`, the existing checkout assertion is unchanged, and an explicit code/message/details equality check between the two envelopes was added. Test renamed to `pg18_m5_quote03_below_min_parity_and_unavailable_contract`; the stale Q-3 comment was corrected to the D-03 canonical wording (Q-3 assertions untouched); module doc updated.
- `rust/crates/pizzora-api/tests/pg18_m5_q1_delivery_minimum.rs` — **new focused live suite (3 ignored tests)**; see §5.

**Documentation:**
- `docs/roadmap/tasks/Q-1.md` — checklist, acceptance criteria, and status transition with live evidence.
- `docs/reviews/M5_Q1_IMPLEMENTATION_REPORT.md` (this report).

## 4. Exact commands and results

Run from `rust/` in the worktree with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override). Live runs additionally used `DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`, `JWT_SECRET` set for the session, and serial `--test-threads=1`.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_q1_delivery_minimum --all-features --locked -- --ignored --test-threads=1` (focused live suite) | **3 passed / 0 failed**, exit 0 (required 3/0) |
| `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed**, exit 0 (required 2/0) |
| `cargo test -p pizzora-api --test pg18_m5_quote_checkout_consistency --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed**, exit 0 (required 3/0) |
| `cargo test -p pizzora-api --test pg18_m5_b202_inactive_modifiers --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed**, exit 0 (required 2/0) |
| **Granted live total** | **10 passed / 0 failed** (required 10/0); no other live suites run |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0 — the gate passes** |
| `cargo test --workspace --all-features --locked` (hermetic) | **155 passed / 0 failed / 108 ignored across 54 groups**, exit 0 — merged baseline was 155 passed / 0 failed / 105 ignored across 53 groups; the delta is exactly the 3 new ignored live tests and one new binary (permitted counts) |
| `cargo test -p pizzora-api --test pg18_m5_q1_delivery_minimum --no-run` | Compiles clean |
| `git diff --check` | exit 0 |

## 5. Boundary and parity matrix evidence (live)

- **Below minimum (19_999 vs 20_000):** quote returns 422 `DELIVERY_MIN_ORDER_NOT_MET` with message `Minimum order amount for delivery to 560001 is Rs 200.` and detail `min_order_paise=20000`; checkout with identical items returns the identical status/code/message/details (explicit envelope equality asserted). No orders are created (`SELECT count(*) FROM orders` = 0). Additional below-minimum proofs: zone 560002 min 100_000 with subtotal 80_000 (quote core, message `...560002 is Rs 1000.`, detail `100000`) and subtotal 10_000 vs min 20_000 (consistency suite, both paths).
- **Exact minimum (20_000):** quote succeeds 200 with the zone attached (`min_order_paise=20_000`), fee 4_000, tax 1_000 (20_000 × 500 bps), total 25_000.
- **Above minimum (20_001):** quote succeeds 200, fee 4_000, tax 1_000 (20_001 × 500 bps = 1_000.05 rounds to 1_000), total 25_001.
- **Pre-discount basis:** subtotal 35_000 (above the minimum) with a flat 20_000 coupon produces a 15_000 payable (below the minimum); the quote still succeeds 200 — discount 20_000, fee 4_000, tax 750 (15_000 × 500 bps), total 19_750 — proving the comparison uses the pre-discount `evaluated.subtotal_paise`, the same basis checkout uses.
- **Pickup unchanged:** the below-minimum 19_999 item quotes 200 for pickup with `delivery_zone=None`, fee 0, tax 1_000 (999.95 rounded half-up), total 20_999.
- **Unserviceable-zone unchanged:** delivery to unzoned pincode `560009` returns 422 `ZONE_UNSERVICEABLE` with detail `pincode=560009` (the zone error precedes any minimum evaluation).
- **Fulfillment-specific control:** the same below-minimum item that succeeds for pickup is still rejected 422 `DELIVERY_MIN_ORDER_NOT_MET` for delivery.

## 6. Cross-suite safety verification (static + live)

- `pg18_m5_zero_total.rs` (D-01 evidence, untouched): ZT-A-12 raises the zone minimum to 50_000 only **after** the fee-only quote (subtotal 40_000 ≥ the original 20_000 minimum), and tests only checkout afterwards — unaffected by the new quote enforcement.
- B-20.2/Q-3 suites: their quote error paths fire at `evaluate_cart` before the zone block — unaffected (B-20.2 regression rerun live 2/0 confirms).
- `pg18_m5_coupons.rs` / `pg18_http_contracts.rs` quote paths use subtotals ≥ 35_000, above the 20_000 default zone minimum — unaffected.
- All QUOTE-01 pricing cases use subtotals ≥ 40_000 — unaffected.

## 7. Limitations

- Independent review (Session 2, w1:p2) and orchestrator acceptance (w1:p3) are pending; this report is implementation evidence, not acceptance.
- Q-2 (no `EMPTY_CART` guard on quote) remains an open, separately owned task; its observation is preserved on the zone-free path and its behavior is untouched here.
- The delivery-minimum message is the accepted **Rust checkout** form (not the Kotlin area-name/Money.formatInr wording), as directed by the assignment: the checkout rule is the accepted evidence and quote now mirrors it exactly.

## 8. Cleanup evidence

- After the live runs, the only leftover `pizzora_it_%` database was `pizzora_it_9e6f79787d15` (the final live test's database, by harness design). It was dropped **by exact name** and the final inventory is **zero** `pizzora_it_%` databases, **zero** active non-idle sessions. `pizzora_admin` (connectivity re-verified) and `pizzora_it_admin` remain intact; no broad cleanup was performed.
