# Q-3 Implementation Report — Cart-Items Unavailable Error Contract (D-03)

| Field | Value |
|---|---|
| Task | **Q-3 — Cart-Item Unavailable Error Contract** (owner decision D-03, M5 owner decision register §6.6, APPROVED — Option A, owner 2026-12-11) |
| Session | Session 1 / implementation agent (w1:p1) — sole owner of the Q-3 package in the designated worktree |
| Date | 2026-12-11 |
| Worktree / branch | `/home/remote/.local/share/opencode/worktree/ea3529/m5-q3`, branch `m5-q3-impl` |
| HEAD (start and end) | `7e538f1` (owner decision register commit) — implementation uncommitted until the gates passed, then committed on `m5-q3-impl` |
| Status | Implementation and live verification complete for both operation-specific contracts. **Not self-accepted** — Session 2's independent review and orchestrator acceptance are pending. |
| Scope discipline | Exactly the two production call sites, the owned Q-3 contract.rs note, the owned test files, one new focused live test file, the Q-3 task document, and this report. No other file touched. |

## 1. Environment identity

- **PostgreSQL 18.7** (Ubuntu 18.7-1.pgdg24.04+5), cluster `18/main`, loopback-only 127.0.0.1:5432, role `pizzora_it_admin` (SUPERUSER), admin DB `pizzora_admin`.
- Pre-flight before the live runs: cluster online, **zero** `pizzora_it_%` databases, **zero** active non-idle DB sessions.
- Harness: existing `setup_pool()` creates a fresh migrated `pizzora_it_<12hex>` database per test; serial `--test-threads=1`.
- Toolchain: repository stable 1.100.1 (no `RUSTUP_TOOLCHAIN` override).

## 2. Implemented contract (D-03, register §6.6 and §6.5)

- **Both** quote and checkout: **422 `CART_ITEMS_UNAVAILABLE`** (plural).
- **Quote:** first unavailable item's first issue message, plus `details.issue_code` (the canonical `CartValidationIssueCode` wire name) and `details.product_id` (the unavailable item's product).
- **Checkout:** first unavailable item's first issue message; **details map stays empty** (no invented fields).
- Nested error envelope unchanged; `error.rs` needed **no** change; no new issue codes; every other validation/unavailable error path byte-identical.
- Kotlin parity: `PricingService.kt` lines 86–94 (firstUnavailable → issues.first() → code/message/details) and `CheckoutService.kt` (message-only throws).

## 3. Changed files

**Production (the two scoped call sites only):**
- `rust/crates/pizzora-api/src/services/pricing.rs` — quote unavailable path: `firstOrNull { !isAvailable }` → first issue → plural code + message + the two details.
- `rust/crates/pizzora-api/src/services/checkout.rs` — checkout unavailable path: same first-issue selection → plural code + message, no details.

**Tests (owned files):**
- `rust/crates/pizzora-api/tests/common/m5/contract.rs` — Q-3 divergence note updated to record the resolution (historical singular baseline preserved in the comment); the quote/checkout route error-code inventories updated to `CART_ITEMS_UNAVAILABLE`. B-20 notes untouched.
- `rust/crates/pizzora-api/tests/pg18_m5_quote_core.rs` — unavailable-quote case now asserts plural code, exact first-issue message, and both details.
- `rust/crates/pizzora-api/tests/pg18_m5_quote_checkout_consistency.rs` — quote asserts plural + message + both details; checkout asserts plural + message + empty details.
- `rust/crates/pizzora-api/tests/pg18_m5_checkout_validation_snapshots.rs` — checkout asserts plural + first-issue message + empty details.
- `rust/crates/pizzora-api/tests/pg18_m5_q3_unavailable_contract.rs` — **new focused live suite (3 tests)**: multi-unavailable-reference first-issue selection within an item (inactive product + inactive crust → `PRODUCT_UNAVAILABLE` wins over `CRUST_UNAVAILABLE`), multi-item first-issue selection across submission order, checkout plural/message/no-details, and the unrelated-error regression (ZONE_UNSERVICEABLE with pincode detail, ADDRESS_NOT_FOUND, COUPON_EXPIRED, FORBIDDEN all unchanged).

**Documentation:**
- `docs/roadmap/tasks/Q-3.md` — checklist and status transition.
- `docs/reviews/M5_Q3_IMPLEMENTATION_REPORT.md` (this report).

## 4. Exact commands and results

Run from `rust/` in the worktree with the repository stable toolchain (1.100.1, no `RUSTUP_TOOLCHAIN` override), `DATABASE_URL` pointed at the disposable loopback admin DB, `JWT_SECRET` set for the live runs.

| Command | Result |
|---|---|
| `cargo test -p pizzora-api --test pg18_m5_q3_unavailable_contract --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed / 0 ignored**, exit 0 (two serial runs, identical) |
| `cargo test -p pizzora-api --test pg18_m5_quote_core --all-features --locked -- --ignored --test-threads=1` | **2 passed / 0 failed**, exit 0 |
| `cargo test -p pizzora-api --test pg18_m5_quote_checkout_consistency --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed**, exit 0 |
| `cargo test -p pizzora-api --test pg18_m5_checkout_validation_snapshots --all-features --locked -- --ignored --test-threads=1` | **4 passed / 0 failed**, exit 0 |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **17 passed / 0 failed / 0 ignored**, exit 0 |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0 — the gate passes** |
| `cargo test --workspace` (hermetic) | **155 passed / 0 failed / 93 ignored across 50 groups**, exit 0 — hermetic counts changed only by the +3 new ignored live tests (90 → 93; 49 → 50 groups), exactly as permitted |
| `git diff --check` | exit 0 |

## 5. First-issue selection evidence

- **Within an item:** a single item carrying an inactive product AND an inactive crust resolves its first issue as `PRODUCT_UNAVAILABLE` with the product's message — the evaluation pushes the product issue before the crust issue. Asserted via `issue_code`/`message`.
- **Across items:** two unavailable items in submission order (inactive product "Hidden-{tag}" first, "Hidden2-{tag}" second) resolve to the first submitted item's product in `details.product_id` and its message.
- **Cross-operation:** the same unavailable reference yields identical `message` on quote and checkout, with details present only on the quote.

## 6. Limitations

- Independent review (Session 2, w1:p2) and orchestrator acceptance are pending; this report is implementation evidence, not acceptance.
- The `issue_code`/`product_id` details exist only on the quote path, exactly as approved; clients expecting details on checkout would be a contract deviation (none recorded).
- Android-side consumers of the singular string are outside this repository; the Kotlin contract of record already expects the plural code.

## 7. Cleanup evidence

- The only leftover `pizzora_it_%` database after the live runs (`pizzora_it_e14df4d2ef08`) was dropped **by exact name**; final inventory **zero** `pizzora_it_%` databases, zero active non-idle sessions. `pizzora_admin` and `pizzora_it_admin` untouched.
