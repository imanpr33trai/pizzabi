# M5 Q-3 — Orchestrator Acceptance and Final Verification

| Field | Value |
|---|---|
| Task | Q-3 — plural `CART_ITEMS_UNAVAILABLE` contract |
| Approved decision | D-03, Option A; D-05 M5 plan approved as written ([owner register](../roadmap/M5_OWNER_DECISION_REGISTER.md) §§6, 9, 11) |
| Implementor | Session 1 / Implementor A (`w1:p1`) |
| Independent reviewer | Session 2 (`w1:p2`) |
| Orchestrator | `w1:p3` |
| Implementation commit | `4eadf47` — `feat(q3): adopt plural CART_ITEMS_UNAVAILABLE contract (D-03)` |
| Independent-review commit | `03865ff` — `docs(q3): independent review - ACCEPT` |
| Integration | Both commits fast-forwarded onto `rust-m4-auth`; the reviewed production/test tree is unchanged by this documentation-only closeout |
| Date | 2026-12-11 |

## 1. Verified scope

Quote and checkout now return `422 CART_ITEMS_UNAVAILABLE`. Quote returns the first unavailable item's first issue message and details `issue_code` (canonical `CartValidationIssueCode::as_str`) and `product_id`; checkout returns the same first-issue message with an empty details map. First-unavailable-item and first-issue selection follow the Kotlin contract of record. The nested error envelope and unrelated validation errors are unchanged.

The full implementation diff was inspected by the orchestrator before review. The only production files changed are `rust/crates/pizzora-api/src/services/pricing.rs` and `checkout.rs`. The remaining changes are the owned contract-register/test updates, Q-3 task record, and evidence documents. No cart-loader, catalog, core, migration, Android, UD-10/UD-11, B-20, or worker-expiry change is included.

## 2. Independent review

Verdict: **ACCEPT** — [M5_Q3_INDEPENDENT_REVIEW.md](M5_Q3_INDEPENDENT_REVIEW.md).

No P0/P1/P2 findings and no corrections were required. `Q3-R-01` is a P3 observation about inherited live-harness limitations (procedural loopback boundary, serial execution not code-enforced, lazy teardown); it is not introduced or worsened by Q-3 and remains visible. `Q3-R-02` and `Q3-R-03` are informational scope/contract-register confirmations.

## 3. Orchestrator final verification

All commands ran from `rust/` on the stable 1.100.1 toolchain after the fast-forward integration.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 93 ignored across 50 groups**, exit 0 |
| `DATABASE_URL=… cargo test -p pizzora-api --test pg18_m5_q3_unavailable_contract --all-features --locked -- --ignored --test-threads=1` | **3 passed / 0 failed** |
| Same invocation for `pg18_m5_quote_core` | **2 passed / 0 failed** |
| Same invocation for `pg18_m5_quote_checkout_consistency` | **3 passed / 0 failed** |
| Same invocation for `pg18_m5_checkout_validation_snapshots` | **4 passed / 0 failed** |
| Focused live total | **12 passed / 0 failed** |

The hermetic baseline delta is exactly the Q-3 suite's three new ignored live tests and one new test group; no hermetic test regressed.

## 4. Environment interruption and retry

The first orchestrator live attempt failed before any test assertion with `Sqlx(PoolTimedOut)` while creating the isolated admin pool. Inspection showed that the sandbox had removed the entire PostgreSQL installation. This was treated as an environment failure, not a code failure.

The orchestrator restored the owner-authorized loopback-only disposable cluster using the exact recipe in `docs/roadmap/NEXT_TASK.md`: PGDG PostgreSQL **18.7**, cluster `18/main`, `127.0.0.1:5432`, SUPERUSER role `pizzora_it_admin`, admin DB `pizzora_admin`. Pre-flight then showed the cluster online, zero `pizzora_it_%` databases, and no active non-idle test sessions. All four live suites passed on the serial retry. No production or shared database was accessed.

After the passing run, leftover database **`pizzora_it_c3459f392d16`** was dropped by exact name. Final inventory: **zero `pizzora_it_%` databases**; `pizzora_admin` and `pizzora_it_admin` remain intact.

## 5. Acceptance and limitations

Q-3 is accepted as `COMPLETED`: implementation, focused live evidence, hermetic regression evidence, formatting/Clippy gates, and independent review are all present. M5-T07 remains `IN_PROGRESS`; this acceptance does not close B-20, Q-1/Q-2, D-01 documentation/tests, UD-10, or UD-11.

Implementor B's live slot was held during the Q-3 retry and is granted separately after integration. No worker-expiry Phase 2 work was started.
