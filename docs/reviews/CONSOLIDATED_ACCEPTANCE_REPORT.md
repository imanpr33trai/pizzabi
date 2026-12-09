# Consolidated Independent Review and Combined Verification

**Date:** 2026-12-07
**Repository:** `/workspace/pizzabi`
**Branch:** `rust-m4-auth`
**HEAD:** `920f9418af5453ace2178dab0d1dd2b742071b71`
**Coordination:** Herdr Tab 1 (`w1:t1`), three confirmed OpenCode sessions
**Change control:** No commits, pushes, merges, deployments, migrations, destructive Git operations, or production/shared-database access.

## 1. Confirmed coordination roles

| Role | Pane | Confirmed identity and current ownership |
|---|---|---|
| Orchestrator / Session 3 | `w1:pV` | Coordinates reviews, verification, acceptance, and roadmap sequencing; authored RT-01/API-01/API-02 remediation |
| Implementation / Session 1 | `w1:p1` | Authored M5-T01 live implementation and roadmap evidence; assigned no review work |
| Independent reviewer / Session 2 | `w1:pT` | Reviewed M5-T05 earlier, then independently reviewed M5-T01 and the remediation; did not modify implementation files |

Session 2's earlier **M5-T05: ACCEPT WITH LIMITATIONS** verdict is preserved and was not reopened.

## 2. Acceptance summary

| Deliverable | Implementation state | Independent review verdict | Owner acceptance |
|---|---|---|---|
| M5-T01 catalog live continuation | Complete; 5 live catalog tests + image regression | **ACCEPT** | Not separately recorded |
| RT-01/API-01/API-02 remediation | Complete; hermetic + live HTTP/WS evidence | **ACCEPT** | Not separately recorded |
| M5-T05 hermetic slice | Previously reviewed | **ACCEPT WITH LIMITATIONS** — preserved | Not changed by this cycle |

Independent review acceptance is not owner acceptance. Passing tests alone were not treated as sufficient acceptance: Session 2 inspected production behavior, test design, isolation, and cleanup, then independently reproduced the evidence.

## 3. M5-T01 independent review

Full report: [M5_T01_INDEPENDENT_REVIEW.md](M5_T01_INDEPENDENT_REVIEW.md).

### Review evidence

- Source/diff and all five live tests mapped to actual catalog router/service/DB behavior.
- Test-only modifier SQL verified against migrations 0004–0008; no owner modifier API exists, so the documented test-only SQL path is justified.
- Owner-API seeding is used for entities with owner APIs; live assertions exercise real server-computed behavior rather than duplicating expected outputs in test code.
- `setup_pool()` isolation and the absence of role-dropping code inspected.
- Phase 1 hermetic evidence: fmt and Clippy exit 0; catalog contracts 6/0; T08.1 contracts 17/0; workspace **155 passed / 0 failed / 54 ignored across 37 groups**.
- Phase 2 live evidence under an exclusive serial slot on disposable loopback PostgreSQL 18.7:
  - `pg18_m5_catalog`: **5 passed / 0 failed**.
  - `pg18_catalog_zones_slots_images_and_disabled_storage`: **1 passed / 0 failed**.
- Review-run leftover `pizzora_it_87a7f7ad0539` was dropped by exact name. Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and `pizzora_it_admin` intact.

### Findings retained after ACCEPT

| ID | Severity | Disposition |
|---|---|---|
| T01-R-F01 | P3 | No in-code loopback/disposable-URL guard. Procedural loopback authorization and serialized live slots remain required; not silently waived. |
| T01-R-F02 | P3 | Lazy teardown leaves one DB until the next setup or explicit cleanup. Zero-leftover claims require the recorded cleanup pass. |
| T01-R-F03 | P2 | Serial `--test-threads=1` is documented but not code-enforced. Concurrent setup calls can drop each other's DBs; the serial-slot protocol remains mandatory. |
| T01-R-F04 | P3 | Cosmetic comment about an inactive topping that is not seeded; no behavioral assertion depends on it. |
| T01-R-F05/F06 | Info | Roadmap counts reconcile exactly; Session 3's combined-tree changes do not alter catalog semantics. |

No P0/P1 finding and no required correction was returned to Session 1. The P2/P3 items remain documented limitations, not owner-approved waivers.

## 4. RT-01/API-01/API-02 independent review

Full report: [REMEDIATION_INDEPENDENT_REVIEW.md](REMEDIATION_INDEPENDENT_REVIEW.md).

### Source and hermetic review

- RT-01: complete paging with a 100-page bound; truncated replay warns, closes with POLICY 1008, and returns before live registration. Cursor advancement and strict `stream_seq > cursor` resume semantics were inspected for skip/duplicate/order behavior.
- API-01: both metric maps are bounded by route templates plus `{unmatched}`; concrete paths remain in logs; no residual unbounded metric-label path was found.
- API-02: exact/CIDR parsing, fail-closed defaults, rightmost-untrusted-hop extraction, fallbacks, middleware state propagation, correlation IDs, and rate-limit identity were verified. No default catch-all trusted range or dependency change exists.
- Independently reproduced focused tests: RT-01 policy 4/0; client-IP 5/0; metric regression 1/0; config trusted-proxy 4/0.
- Fresh workspace reproduction: **155 passed / 0 failed / 54 ignored across 37 groups**; fmt and full locked Clippy exit 0.

### Live review

Under an exclusive serial slot after the disposable cluster was restored:

- `pg18_realtime_ws`: **10 passed / 0 failed**, including both new RT-01 backlog regressions.
- `pg18_http_contracts`: **17 passed / 0 failed**, including credential/email rate limiting.
- Total: **27 passed / 0 failed**.
- Review-run leftover `pizzora_it_26a201565c7e` was dropped by exact name. Final inventory: zero `pizzora_it_%` databases; `pizzora_admin` and `pizzora_it_admin` intact.

### Findings retained after ACCEPT

| ID | Severity | Disposition |
|---|---|---|
| REM-F01 | P3 | An unparsable XFF hop can become a raw identity string only behind a misconfigured trusted proxy. Optional hardening; the implemented rightmost-untrusted-hop algorithm was not found defective. |
| REM-F02 | P3 | IPv4-mapped IPv6 peers fail closed rather than matching IPv4 proxy entries. This is safe against spoofing but requires a dual-stack deployment note; added to the remediation guidance. |
| REM-F03 | P3 | New live-test ignore text follows the older “PostgreSQL 18.6” convention while the environment is 18.7; cosmetic only. |
| REM-F04 | Info | Audit totals describe the historical audit tree; current combined-tree totals are 155 hermetic + 54 ignored. |

No P0/P1/P2 finding and no required correction was returned to Session 3.

## 5. Final combined-tree verification by the orchestrator

All checks below were executed after both independent reviews returned ACCEPT. Historical counts were not reused as proof.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | PASS |
| `cargo test --workspace --all-features --locked` | **155 passed / 0 failed / 54 ignored across 37 groups** |
| Focused T01: `m5_catalog_contracts` + `m5_commerce_contracts` | **6 + 17 passed** |
| Focused RT-01 policy | **4 passed** |
| Focused API-02 client-IP | **5 passed** |
| Focused API-01 metric regression | **1 passed** |
| Focused config trusted-proxy | **4 passed** |
| Live `pg18_m5_catalog` | **5 passed / 0 failed**, 3.70s |
| Live image/catalog regression | **1 passed / 0 failed**, 0.87s |
| Live `pg18_realtime_ws` | **10 passed / 0 failed**, 12.35s |
| Live `pg18_http_contracts` | **17 passed / 0 failed**, 75.07s |
| `git diff --check` | PASS |

Final selected live matrix: **33 passed / 0 failed**. This is not represented as an execution of every ignored test in the workspace.

### Live isolation and cleanup for the final matrix

- Before execution: no active test process, no relevant DB session, and zero `pizzora_it_%` databases.
- Environment: PostgreSQL 18.7, cluster `18/main`, loopback listeners only, role `pizzora_it_admin`, admin DB `pizzora_admin`.
- Execution: serial `--test-threads=1` for every live suite.
- One new leftover was identified: `pizzora_it_9b4a100fd2f0`.
- Only that exact database was dropped. No role was dropped or altered.
- Final state: zero `pizzora_it_%` databases; `pizzora_admin` and SUPERUSER `pizzora_it_admin` intact.

## 6. Environment reset recovery

Between review phases, the sandbox reset removed PostgreSQL entirely. The repository and review reports remained intact. The orchestrator applied the exact documented `NEXT_TASK.md` recovery recipe:

- Installed PGDG PostgreSQL 18.7 (`18.7-1.pgdg24.04+5`).
- Started cluster `18/main`.
- Recreated `pizzora_it_admin` as SUPERUSER and `pizzora_admin` owned by that role.
- Verified loopback-only listeners on `127.0.0.1:5432` and `[::1]:5432`.
- Reverified zero test DBs and zero active sessions before granting the live slot.

No production or shared environment was substituted for the missing disposable cluster.

## 7. Acceptance synchronization and next authorization

- M5-T01's task and completion records now distinguish implementation completion, independent review ACCEPT, and pending owner acceptance.
- The remediation evidence now records independent review ACCEPT and the IPv4-mapped-IPv6 deployment note.
- M5-T05 remains ACCEPT WITH LIMITATIONS.
- `NEXT_TASK.md`, `TASK_INDEX.md`, and `milestones/M5.md` continue to identify **M5-T06 — Delivery Zones and Scheduled Slots live continuation** as the next task; their status was not changed merely because reviews passed.
- T06 dependencies were rechecked: T08.1 is satisfied, the disposable live environment is authorized/provisioned, and no conflicting implementation is active.
- T06's full reservation lifecycle remains dependent on M5-T07; SLOT-04 lifecycle claims must remain pending. Q-1 and all UD/B-20 owner gates remain untouched.

**Next authorized action:** Session 1 is the sole M5-T06 implementation owner; Session 2 will independently review it after implementation completion. The orchestrator retains combined verification and acceptance coordination. No commit/push/merge/deploy authority is delegated.
