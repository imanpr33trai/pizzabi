# M5 CPN-05/SLOT-04 Acceptance and Verification

| Field | Value |
|---|---|
| Date | 2026-12-15 |
| Scope | **Bounded, test-only CPN-05/SLOT-04 expiry-release assertions**, authorized by the owner on 2026-12-15 |
| Integration branch | `rust-m4-auth` |
| Integration commit | `57431b4d52c1596430992a7b7372a993a641490e` |
| Result | **ACCEPT** for the authorized bounded scope; no production/runtime behavior change |
| Broader M5 owner acceptance | **Separate.** This record does not replace, broaden, or supersede the 2026-12-14 current-scope acceptance in [M5_OWNER_ACCEPTANCE.md](M5_OWNER_ACCEPTANCE.md). |

## 1. Scope and authorization

The owner authorized a bounded, test-only CPN-05/SLOT-04 expiry-release scope on 2026-12-15. The work extended the existing worker expiry live test with assertions only. It did not change production code, schema, API behavior, the migration lineage, committed-COD behavior, or worker scheduling.

This bounded work completes the **newly authorized expiry-release assertions** and is combined with already-accepted prior CPN-05/SLOT-04 lifecycle evidence. It does not authorize Worker Expiry Phase 2 or any other follow-up.

## 2. Exact implementation and documentation files

The integrated implementation commit contained three files, all additions and no deletions:

| File | Change |
|---|---|
| `rust/crates/pizzora-workers/tests/pg18_workers.rs` | **48 added / 0 deleted** |
| [M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md](M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md) | **194 added / 0 deleted** |
| [M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md](M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md) | **236 added / 0 deleted** |

This acceptance record and the synchronized roadmap documents were created separately by the orchestrator documentation pass. They are not part of the 57431b4 implementation commit.

## 3. Implemented assertions

All new assertions occur after the existing `WorkerRuntime::run_all_once()` invocation and preserve all prior assertions, including the existing `scheduled_slots.reserved_count` decrement assertion:

- `coupon_reservations` for the seeded order has `status = 'EXPIRED'` and `expires_at IS NULL`.
- `coupons.usage_count` for the seeded coupon remains `0`.
- `scheduled_slot_reservations` for the seeded order has `status = 'EXPIRED'` and `expires_at IS NULL`.
- Exactly one `inventory_ledger` row matches the seeded `order_id`, `ingredient_id`, and `reason = 'EXPIRE_RELEASE'`; its `delta_on_hand` is `0` and its `delta_reserved` is `-200`.
- The existing `scheduled_slots.reserved_count` decrement assertion remains unchanged.

The committed workers patch was inspected as the exact blob transition `07632f1..736cb83`, with `git diff --numstat` reporting `48 0` for that file only. No production or unrelated test file changed.

## 4. Review and re-review history

1. The implementation report records the assertion scope, test results, environment identity, and current-run cleanup in [M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md](M5_CPN05_SLOT04_EXPIRY_RELEASE_IMPLEMENTATION.md).
2. Independent review initially returned **REJECT** for a single P2 security finding: the disposable database URI/password and test JWT were persisted in the implementation report. The assertion patch itself was correct and green.
3. The correction redacted all disposable database URI/password and test-JWT values from the implementation report while preserving the command structure, environment identity, failures, test accounting, and cleanup evidence.
4. Independent re-review returned **ACCEPT** after complete redaction verification, a complete reread, secret-pattern scans, and confirmation that the 48-line patch and existing slot assertion remained unchanged. The full history and current ACCEPT verdict are retained in [M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md](M5_CPN05_SLOT04_EXPIRY_RELEASE_INDEPENDENT_REVIEW.md).

## 5. Implementation and independent verification

All Cargo commands ran from `rust/` under the repository-selected local stable toolchain `1.100.1`. CI's separately pinned toolchain was not executed. Live commands were serial with `--test-threads=1`.

### 5.1 Static, hermetic, and focused results

| Command (abbreviated form) | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASSED** after one rustfmt-only correction during implementation; exit 0 |
| `cargo clippy -p pizzora-workers --all-targets --all-features --locked -- -D warnings` | **PASSED**, exit 0; no warnings/errors |
| `cargo test -p pizzora-workers --all-features --locked` (hermetic) | **PASSED**, exit 0: workers library 4/0; `pg18_workers` binary 0 passed / 0 failed / **4 ignored** |
| Focused live expiry test with `--ignored --exact --test-threads=1` | **PASSED**, exit 0: **1 passed / 0 failed / 0 ignored / 3 filtered out** |
| Full workers live suite with `--ignored --test-threads=1` | **PASSED**, exit 0: **4 passed / 0 failed / 0 ignored / 0 filtered out** |

The four initially ignored worker tests were not passing in the hermetic run. They were subsequently executed and passed in the live full-workers run. The three tests filtered from the focused run were also subsequently passed by the full workers run.

### 5.2 Orchestrator integration-tree verification

The orchestrator verified the integrated tree at the integration commit:

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASSED** |
| Workspace Clippy | **PASSED** |
| `cargo test --workspace --all-features --locked` (hermetic workspace) | **PASSED**: **160 passed / 0 failed / 135 ignored** |
| Serial live selected regressions | **PASSED**: workers **4/0**, coupons **4/0**, delivery **5/0**, checkout lifecycle **2/0**, zero-total **6/0** — total **21/0** |

The workspace hermetic run's 135 ignored tests are **IGNORED**, not passing. The separately selected serial live regressions were executed and passed. No broader live-workspace matrix is claimed for this bounded change.

## 6. Environment, preflight, and current-run cleanup

- Environment: loopback-only disposable PostgreSQL **18.7** at `127.0.0.1:5432`; authorized admin database `pizzora_admin`.
- Preflight: zero `pizzora_it_%` test databases and zero non-idle client sessions before the selected serial live regressions.
- Secrets: `DATABASE_URL` and test `JWT_SECRET` values were injected securely and are not persisted in this record, the implementation report, or the review.
- Current-run residue: one leftover, `pizzora_it_8c2a2a89ab0c`, was identified for the current run and dropped by exact name.
- Final cleanup: zero `pizzora_it_%` databases and no unrelated database, role, schema, table, or data was dropped or altered.
- No production, production clone, shared environment, or migration was accessed.

## 7. Git integration and remote verification

| Item | Result |
|---|---|
| Integration commit | `57431b4d52c1596430992a7b7372a993a641490e` — `test(workers): close CPN-05/SLOT-04 expiry-release evidence` |
| Commit content | Three files, **478 additions / 0 deletions** total |
| Local HEAD at bounded-scope verification | `57431b4d52c1596430992a7b7372a993a641490e` on `rust-m4-auth` |
| Live HTTPS remote verification | `git ls-remote https://github.com/imanpr33trai/pizzabi.git refs/heads/rust-m4-auth` returned the same `57431b4d52c1596430992a7b7372a993a641490e` at bounded-scope verification |
| SSH remote operational fact | The initial SSH host-key check failed **before any connection**. The push used the existing GitHub credential mechanism over the verified HTTPS remote URL. No secret or credential is recorded here. |
| Remote-tracking display | Because `origin` remains configured over SSH while the verified push used HTTPS, the local ahead-by-1 display can be stale tracking state rather than unpublished work. The live HTTPS ref is authoritative for publication. |

No Git mutation was performed by this documentation pass.

## 8. Completion disposition and preserved boundaries

**Completed for the bounded authorized scope:**

- **CPN-05** is `COMPLETED` for the newly authorized expiry-release assertions plus the already-accepted prior lifecycle evidence.
- **SLOT-04** is `COMPLETED` for the newly authorized expiry-release assertions plus the already-accepted prior lifecycle evidence, including the unchanged in-use deletion guard.
- [M5-T05](../roadmap/tasks/M5-T05.md) and [M5-T06](../roadmap/tasks/M5-T06.md) are `COMPLETED` on that combined basis.

**Explicitly not completed, not covered, or still unauthorized:**

- Committed-COD cancellation coupon treatment remains a separate business-contract question.
- Worker Expiry Phase 2 remains not authorized under D-02.
- Order version bump, `order_status_history`, and `audit_log` assertions remain not covered.
- Multi-worker contention and paging coverage remain not covered.
- [M5-T08](../roadmap/tasks/M5-T08.md) remains `PLANNED`; its final parent consolidation was not rerun after UD-10, UD-11, and this test-only change.
- No task becomes `READY` without a separate owner decision/scope.

## 9. Roadmap synchronization

This bounded completion is reflected, with preserved historical evidence, in:

- [M5-T05](../roadmap/tasks/M5-T05.md)
- [M5-T06](../roadmap/tasks/M5-T06.md)
- [M5.md](../roadmap/milestones/M5.md)
- [TASK_INDEX.md](../roadmap/TASK_INDEX.md)
- [PROJECT_STATUS.md](../roadmap/PROJECT_STATUS.md)
- [NEXT_TASK.md](../roadmap/NEXT_TASK.md)
- [COMPLETED.md](../roadmap/COMPLETED.md)
- [BLOCKED.md](../roadmap/BLOCKED.md)
- [M5_OWNER_DECISION_REGISTER.md](../roadmap/M5_OWNER_DECISION_REGISTER.md)

The authoritative roadmap precedence rules remain those in [README.md](../roadmap/README.md). Historical reports and older status transitions are evidence of their own time and were not rewritten.

## 10. Final status

**ACCEPT — bounded CPN-05/SLOT-04 expiry-release scope completed and integrated.**

This is not a claim that all M5 follow-up questions are closed. Broader M5 owner acceptance, the committed-COD business contract, final T08 parent consolidation, and any Worker Phase 2 or additional assertion work remain separate decisions.
