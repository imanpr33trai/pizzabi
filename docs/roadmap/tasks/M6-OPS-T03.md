# M6-OPS-T03 — Security and configuration hardening closure

| Field | Value |
|---|---|
| Task ID | M6-OPS-T03 |
| Milestone | [M6-OPS](../milestones/M6-OPS.md) |
| Status | **PLANNED** — gated; no implementation |
| Priority | HIGH |
| Complexity | **M/L** |
| Authorization / gate | Structure approved (M6-OD-02/03); **M6-OD-05 PARTIAL OWNER DECISION 2026-12-18, amended 2026-12-20**: METRICS-A, BOOT-A, SEC-A, and the production configuration matrix (approved as proposed, verbatim values) are approved design policy; the exact CORS-origin decision remains the unresolved hard gate; a separate scoped implementation assignment and required scope/ownership amendments are required before implementation or `READY` |
| Dependencies | Remaining M6-OD-05 exact-origin approval (matrix approved 2026-12-20); M6-OD-07 for later exact metrics deployment/listener topology scoping; required T03/T04 scope amendment and exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs`; parallel with T02/T04 subject to serialization; feeds T05 config inventory |

## 1. Problem

Strong pieces already exist — fail-fast config errors, zeroized secrets, a disallowed production JWT secret list, security headers, rate limiting, body-size limits, correlation IDs — but the router also uses `CorsLayer::allow_origin(Any)`, the `/metrics` exposure policy is not documented as verified, bootstrap-owner behavior and SMTP/config fail-fast coverage are not evidenced at policy level, and there is no consolidated configuration inventory.

## 2. Business and technical value

Closes known policy-level exposure questions before any production decision and produces the configuration inventory the T08 cutover gate needs.

## 3. Requirements

1. Owner-approved CORS origin policy replacing `allow_origin(Any)` per environment (production profile explicit; development posture may differ).
2. `/metrics` access/exposure policy decision and implementation (binding, auth or network restriction).
3. Bootstrap-owner behavior verified and documented (idempotency, production gating, secret handling).
4. SMTP and remaining configuration fail-fast verification with redaction tests.
5. Consolidated configuration inventory: variable, purpose, required-in-production, redaction status — without printing values.

## 4. Implementation scope (post-gate)

`rust/crates/pizzora-api/src/router.rs`, `middleware.rs`, `state.rs`, `rust/crates/pizzora-config/src/*`, plus the inventory document. Behavior changes only within the owner-approved policy. The 2026-12-18 M6-OD-05 partial decision, as amended on 2026-12-20 to approve the production configuration matrix as proposed (verbatim values) alongside METRICS-A/BOOT-A/SEC-A, still does not complete this gate: exact CORS origins remain required, followed by a separate scoped implementation assignment and all required scope/ownership amendments. Worker `http.rs`/`main.rs` and auth `bootstrap.rs` are not added to implementation scope by this partial decision and amendment; any such work requires the prior T03/T04 scope amendment and exclusive serialized ownership, with exact metrics deployment/listener topology scoped later with M6-OD-07. No implementation is authorized by this synchronization.

## 5. Dependencies

- M6-OD-05 is a **PARTIAL OWNER DECISION** (2026-12-18; amended 2026-12-20 to approve the production configuration matrix as proposed, verbatim values, alongside METRICS-A/BOOT-A/SEC-A); the exact CORS-origin decision remains the hard gate for behavior changes.
- Exact metrics deployment/listener topology is scoped later with M6-OD-07. Before any implementation or `READY` transition, the required owner-approved T03/T04 scope amendment and exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs` must be in place.
- Parallel-safe with T02/T04/T06 only subject to exclusive serialized ownership of shared files; T05 consumes the inventory.

## 6. Acceptance criteria (for the future implementation scope)

1. Approved policy recorded; CORS no longer `Any` in the production profile per that policy.
2. `/metrics` policy implemented and tested.
3. Redaction and fail-fast tests pass; inventory complete with no secret values.
4. Hermetic gates pass (fmt/Clippy/check/workspace hermetic).
5. Independent review ACCEPT (or ACCEPT WITH LIMITATIONS recorded), including client-compatibility impact analysis for any behavior change.

## 7. Testing strategy

Hermetic unit tests for CORS behavior, redaction, and fail-fast parsing; workspace gates.

## 8. Security considerations

No weakening of authentication/authorization or validation; compatibility impact for permissive-CORS clients is part of the owner decision; no secret values in code, tests, or documents.

## 9. Documentation requirements

Policy record and configuration inventory; API-compatibility note if any client-visible behavior changes.

## 10. Explicit exclusions

No behavior change before the remaining M6-OD-05 exact-origin approval (the matrix was approved 2026-12-20) and a separate scoped implementation assignment; no auth-model change; no new migration; no production or shared-environment access; no committed-COD or Worker Phase 2 work.

## 11. Authorization and gate

`PLANNED`. The owner approved the task as structure (M6-OD-02/03, 2026-12-16) and recorded **M6-OD-05 as a PARTIAL OWNER DECISION on 2026-12-18, amended by the owner on 2026-12-20**. On 2026-12-18: CORS-A was selected as direction only with exact origins deferred; METRICS-A as private/loopback binding for both API and worker `/metrics` listeners as design policy, with exact deployment/listener topology later scoped with M6-OD-07; BOOT-A as guarded one-shot CLI design policy with production `BOOTSTRAP_OWNER_*` fail-fast behavior, fresh-database or explicit recovery, existing-email refusal outside recovery, credential cleanup, and repeat tests; and SEC-A as fail-fast validation/redaction across all production-required families as design policy. On 2026-12-20 the owner approved the **production configuration matrix as proposed, with the package's variable-level values verbatim and unchanged**, completing the combined approved design-policy set (METRICS-A, BOOT-A, SEC-A, MATRIX). **M6-OD-05 remains a PARTIAL OWNER DECISION, not full approval, because exact CORS origins remain unresolved.** The full implementation gate still requires the exact CORS-origin decision, a separate scoped implementation assignment, and the required owner-approved T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs` before any implementation or `READY` transition. No implementation has started.

## 12. Related documents

- [M6-OPS milestone](../milestones/M6-OPS.md) · [NEXT_MILESTONE_TASK_BREAKDOWN.md](../NEXT_MILESTONE_TASK_BREAKDOWN.md) (proposal source) · [POST_M5_OWNER_DECISIONS.md](../POST_M5_OWNER_DECISIONS.md) (M6-OD-05)

## 13. Status history

| Date | Transition | Reason / evidence |
|---|---|---|
| 2026-12-16 | Proposed `PLANNED` | Owner-approved planning pass |
| 2026-12-16 | Registered **`PLANNED`** | Approved as structure (M6-OD-02/03); gated on M6-OD-05; no implementation started |
| 2026-12-18 | Remains **`PLANNED`** — partial owner decision recorded | M6-OD-05 selected CORS-A as direction only with origins deferred, METRICS-A/BOOT-A/SEC-A as design policies, and MATRIX as direction only; exact CORS origins and explicit matrix approval, a separate scoped implementation assignment, and required scope/ownership amendments remain gates; no implementation started |
| 2026-12-20 | Remains **`PLANNED`** — production-matrix amendment recorded | M6-OD-05 amended: the production configuration matrix is APPROVED as proposed (package values verbatim), joining METRICS-A/BOOT-A/SEC-A as approved design policy; CORS-A remains direction only with exact origins deferred, and M6-OD-05 remains partial, not full approval; the exact-origin decision, a separate scoped implementation assignment, the required T03/T04 scope amendment plus exclusive serialized ownership of worker `http.rs`/`main.rs` and auth `bootstrap.rs`, verification, and independent review remain gates; no implementation started |
