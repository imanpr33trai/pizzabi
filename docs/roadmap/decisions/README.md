# Architecture and Decision Records

This index points to accepted decisions; it does not create new approvals. When prose conflicts, explicit current owner decisions and the authoritative sections below govern.

## Accepted M4 decision record — D-1 through D-11

Source: [RUST_PORT_M4_AUTH_PLAN.md](../../RUST_PORT_M4_AUTH_PLAN.md) §0, introduced by verified commit `8ca662c8bc1ce93800ad97b212b9d367cf3acf4d` and dated 2026-12-03 in that record.

| ID | Accepted decision |
|---|---|
| **D-1** | Retain the existing custom authentication implementation as the active authority; consolidate and harden rather than replace it. |
| **D-2** | Rust backend, PostgreSQL, and SQLx remain; existing repositories, migrator, and migrations `0001`–`0011` remain. |
| **D-3** | Argon2id password hashing and existing PHC format/parameters remain. |
| **D-4** | Existing custom HS256 JWT access tokens remain, with the established claim family. |
| **D-5** | Existing sessions, refresh-token rotation, and reuse detection remain and are hardened. |
| **D-6** | Existing RBAC (`CUSTOMER`, `KITCHEN_STAFF`, `OWNER` plus relational permissions) remains. |
| **D-7** | The existing Android authentication client contract is preserved. This is a compatibility boundary only, not authorization for client work in this roadmap. |
| **D-8** | Existing frozen compatibility behavior is preserved; no cross-runtime work is authorized by this roadmap. |
| **D-9** | Existing one-time WebSocket ticket authentication remains; M4.7 made PostgreSQL authoritative. |
| **D-10** | Better Auth RS is not adopted; RustAuth is deferred and separate; SeaORM is not introduced into Pizzora. |
| **D-11** | The retargeting task itself was documentation-only; later M4.1–M4.9 work occurred under separate approved scopes. |

Earlier Better Auth/Better Auth RS/RustAuth framings are superseded, not pending alternatives. The M4 schema document has historical references that misnumber RBAC as D-7; **plan §0 is authoritative: RBAC is D-6**.

## Rust architecture records

| Record | Authority / purpose |
|---|---|
| [RUST_PORT_ARCHITECTURE.md](../../RUST_PORT_ARCHITECTURE.md) | Accepted eight-crate responsibility map, PostgreSQL authority, SQLx migrator, and compatibility boundaries |
| [RUST_PORT_M4_AUTH_PLAN.md](../../RUST_PORT_M4_AUTH_PLAN.md) §0 | Authoritative M4 D-1–D-11 record |
| [RUST_PORT_M4_AUTH_SCHEMA.md](../../RUST_PORT_M4_AUTH_SCHEMA.md) | Existing-schema evidence and historical proposals; plan §0 controls any numbering conflict |
| [RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md](../../RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md) | Historical M4 verification and accepted design bounds |
| [RUST_PORT_M5_COMMERCE_PLAN.md](../../RUST_PORT_M5_COMMERCE_PLAN.md) | Current detailed M5 plan; owner-approved 2026-12-11 under D-05, with implementation/evidence tracked by the roadmap |

## Current unresolved decisions

| ID | State | Rule |
|---|---|---|
| **UD-10** | **Option D accepted and implemented 2026-12-14** | One authoritative `/api/v1/pricing/quote` route; opaque `qz1` HMAC quote token (fixed 900 s TTL; user + cart-fingerprint + canonical item-set binding; no quote table); optional `X-Quote-Token` checkout verification with `400 QUOTE_INVALID` / `409 QUOTE_STALE` (fresh quote embedded, zero residue). Implementation `1c0266f`; independent review **ACCEPT**; integrated at `127ca1b`. No compatibility alias or quote-required checkout. |
| **UD-11** | **Option B accepted 2026-12-14; additive cart-version column migration authorized 2026-12-14** | Server-generated line IDs canonical with client correlation keys; modifier-inclusive signature normalized to the core merge key; cart version/ETag/`If-Match`; stale `409` with fresh cart; mutation response with action/resulting ID/version/pricing; local-only undo; existing PUT-only cart route; optional version precondition during staged adoption. The authorized migration is additive only (a cart version column), forward-only, leaves existing migrations immutable, and requires rollback evidence. Durable server undo, new mutation routes, and mandatory preconditions before rollout approval remain unauthorized. |
| **M5 plan disposition** | **Owner-approved 2026-12-11 (D-05)** | Approval authorized the scoped B-20/Q reconciliations; each still requires implementation, independent review, and evidence. |
| **UD-06** | Shared-environment history unattested | Disposable test evidence is not permission for shared-environment migration execution. |

## Decision-change procedure

An authorized change must record the decision ID, exact scope, owner approval evidence, affected contracts/tasks, migration or compatibility implications, verification requirements, and rollback boundaries. Update this index, the affected task documents, [../BLOCKED.md](../BLOCKED.md), [../PROJECT_STATUS.md](../PROJECT_STATUS.md), and [../NEXT_TASK.md](../NEXT_TASK.md). Never infer approval from a recommendation, silence, or a successful test.
