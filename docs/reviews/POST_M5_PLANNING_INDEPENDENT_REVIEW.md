# Post-M5 Planning Package — Independent Review

**Verdict: ACCEPT**  
**Date:** 2026-12-16  
**Branch:** `rust-m4-auth`  
**HEAD:** `ada8dd348a8445218a58b0e948cea3336905bfe1` (ahead 5; integration commit `ada8dd3` is the docs-only M5-T08 consolidation)  
**Scope:** Complete independent review of the five new planning documents: `docs/roadmap/POST_M5_TECHNICAL_ASSESSMENT.md`, `NEXT_MILESTONE_PROPOSAL.md`, `NEXT_MILESTONE_TASK_BREAKDOWN.md`, `NEXT_MILESTONE_DEPENDENCIES.md`, `POST_M5_OWNER_DECISIONS.md`.

No P0/P1/P2 findings. Two P3 observations recorded in §5, no action required. The package is a coherent, authorization-safe planning input: every document is explicitly PROPOSED/awaiting owner approval, recommendations are separated from authorization, all verified facts match repository evidence, and the only count-level imprecision is already flagged NEEDS VERIFICATION by the document itself.

## 1. Per-requirement verification

### 1.1 Evidence-based technical assessment — PASS

- Exactly five classifications defined (`POST_M5_TECHNICAL_ASSESSMENT.md:33-41`) and used consistently across the 22-row capability table (`:45-68`).
- Baseline summary (`:23-29`) matches verified records: M5 17/17; parent consolidation at `891748b` (independent review ACCEPT); fmt/Clippy/check PASS; hermetic 160/0/135 with ignored-not-passing; serial live 118/0; VAL-03 commit content 21/2 + review; broader acceptance separate; Android schema preserved.
- **Independently verified static claims:** 82 `.route()` registrations in `router.rs` (grep count = 82); 103 `pub async fn` in `routes/*.rs` (grep count = 103); `CorsLayer::allow_origin(Any)` at `router.rs:36`; `/metrics` public route at `router.rs:58`; Dockerfile pins `rust:1.88.0-bookworm` (`Dockerfile.rust:3`), cargo-chef `0.1.71 --locked` (`:8`), `--locked` enforcement (`:20,27,35`); migrations through `0012_cart_version_column.sql`; exactly four `tokio::spawn` loop handles (`runtime.rs:139,149,159,169` — sequencer/dispatcher/expiry/reconciler); **no** restart/backoff/fencing matches in `runtime.rs` (grep empty), confirming the "no restart/backoff/fencing logic found" claim.
- All 23 cited source/evidence paths in §8 exist (verified 23/23 EXISTS).
- NEEDS VERIFICATION / UNKNOWN items explicitly flagged (`:118-121`); static counts explicitly marked as HEAD observations that "must be re-verified at any task start; they are not frozen facts" (`:122`). No claim is presented as verified without a cited record.

### 1.2 Remaining roadmap treatment — PASS

`§4` (`:70-80`) classifies every open item without reopening or silently authorizing: M1-T03 absorbed as proposed T01 with owner-accepted closure; M1-T07/UD-06 supported only via BLOCKED T07 evidence-package work with no agent shared-environment access; M1-T08 umbrella stays owner-owned with topics enumerated; committed-COD excluded from all task scope (M6-OD-10); Worker Phase 2 excluded (D-02 stands); version/status-history/audit depth closable only via owner-authorized residual gaps in T06; contention/paging only via separately owner-gated fencing (new additive migration) or owner-scoped T06 rows. Cross-consistent with `POST_M5_OWNER_DECISIONS.md` (M6-OD-10/11/12) and the dependencies document §5 non-dependencies.

### 1.3 Milestone recommendation — PASS

Five-direction comparison (`NEXT_MILESTONE_PROPOSAL.md:19-29`) is internally logical: Direction A recommended as the only one producing go/no-go artifacts; B deferred with the honest note that inventory/recipe parity already has 5 executed live tests at `891748b`; C absorbed as T01; D rejected on authorization/gate grounds citing `RUST_PORT_ARCHITECTURE.md` "Production authorization: None"; E rejected with reasoning. The objective is explicitly "prepares for a controlled cutover **decision** … with **no production execution**" (`:33`) — no unsupported production-readiness claim.

### 1.4 Milestone definition and exclusions — PASS

Non-objectives (`:44-53`): no production cutover/deployment execution (T08 assembles a gate only); no Ktor retirement; no live money; no shared-environment access/migration; no Worker Phase 2; no committed-COD change; no migration changes beyond separate owner authorization; no roadmap status changes. Every document header/status is PROPOSED/awaiting owner approval; recommendation-vs-authorization blockquotes appear in all five documents.

### 1.5 Task breakdown — PASS

All eight tasks `M6-OPS-T01..T08` (`NEXT_MILESTONE_TASK_BREAKDOWN.md`) contain every requested field: proposed classification, complexity (L / L/XL / M/L / M/L / L / L / S / M), proposed dependencies, Problem, Value, Requirements, Implementation scope, Dependencies, Acceptance criteria, Testing strategy, Security considerations, Documentation requirements. T01–T06 PLANNED; T07/T08 BLOCKED; no task READY (`:334-341`, explicit statement `:343`). No completed work is recreated — T06 cites prior evidence (118/0 at `891748b`, 97/0 at `4e29d7f2`, UD-10 10/0, UD-11 11/0, workers 4/0, `57431b4` assertions) rather than re-running it, and closes only owner-authorized residual gaps. No M5/M4 scope recreation: T01 closes M1-T03's distinct *global* OpenAPI/error/status scope; T07 supports M1-T07 without agent environment access; no auth/RBAC/M4 rework. Every owner/environment gate is explicit per task (M6-OD-02/03/04/05/06/07/08/09 all named in the task tables and dependency table).

### 1.6 Dependency graph — PASS

Sequential vs parallel explicit (`:14-32`, `NEXT_MILESTONE_DEPENDENCIES.md:25-53`): T01+T06 parallel; T02/T03/T04 parallel; T05 after T03+T04+T06 plus migration-strategy input and M6-OD-07 exclusive slot; T08 final after T01–T07 (or explicitly owner-accepted limitations) plus M6-OD-09. Owner-gated vs environment-gated separated (dependencies §3 environment table, §4 authorization-gate table). T05/T08 dependency correctness verified as described. Explicit non-dependencies (`:81-87`): broader M5 exit acceptance, Ktor retirement, committed-COD, Worker Phase 2, and the quote-table/undo/mutation-route family. Fallbacks defined (`:89-98`) for declined approval, declined staging, UD-06 inaction, unapproved T02 architecture (T04 falls back to existing last-beat metrics), unavailable live slot (BLOCKED BY ENVIRONMENT), and conflicting assignments. No circular dependencies — the T04→T02 health-contract alignment is one-directional with a documented fallback.

### 1.7 Architecture impact — PASS

Assessment §5 and proposal §6 describe observed state and proposed touchpoints with "owner approval required" framing throughout; no architecture, migration, CORS, `/metrics`, metrics, or observability change is silently approved (CORS `Any` posture "recorded, not silently changed"; T03 changes "only within the owner-approved policy"; T02 gated on M6-OD-04; T04 thresholds gated on M6-OD-06). Database immutability and separate migration authorization are explicit in assessment §6 (`:93-98`), proposal §7, T02 requirements, and M6-OD-04 option (b).

### 1.8 Verification strategy — PASS

Coherent and scope-appropriate per task: T01 hermetic router-vs-contract parity test + workspace gates, no live services; T02 hermetic state-machine/backoff/drain tests + optional authorized disposable live run (exclusive slot, loopback); T03 hermetic CORS/redaction/fail-fast tests; T04 hermetic metric rendering + optional authorized live indicator queries; T05 staging rehearsal with environment identity, CI exact-HEAD evidence, rollback artifacts, and exact-identity cleanup; T06 hermetic first, live only with current exclusive slot/serial/`--test-threads=1`/exact preflight/exact-name cleanup; T07/T08 documentation-only (NOT EXECUTED, document validation). Independent review ACCEPT appears in every task's acceptance criteria. No unauthorized environment use: the historical M5 environment identity is explicitly "a recipe, **not** standing authorization" (dependencies `:59`).

### 1.9 Owner decisions — PASS

M6-OD-01 through M6-OD-12 all present, unique (12 unique IDs verified), each AWAITING OWNER, each with Background/Options/Recommendation/Impact, non-duplicative across topics. Register rules (`:154-159`) include the required combined-reading guard: "No decision in this register, alone or combined, authorizes: production execution, Ktor retirement, live money movement, shared-environment access, or Worker Phase 2." No approval is inferred — M6-OD-10 is explicitly "Owner's business call," and recommendations are marked as recommendations throughout.

### 1.10 Registry/status boundary — PASS

`git status` shows exactly the five new untracked planning documents plus the preserved untracked Android schema — no tracked roadmap file (TASK_INDEX/PROJECT_STATUS/NEXT_TASK/COMPLETED/BLOCKED) is modified. M6-OPS is not registered and the documents say so (`assessment :11`, `proposal :7`, `breakdown :7`); no task status changed.

### 1.11 Documentation quality and security — PASS

Unique IDs verified (8 × `M6-OPS-T0n`, 12 × `M6-OD-nn`); consistent heading structure; code fences balanced (one ASCII graph each in the breakdown and dependencies documents); all five files end with a newline; all relative links across all five documents resolve (programmatic check, zero MISSING/EXTERNAL); no secret/connection-string/password/JWT value and no `w1:p*` pane mapping anywhere (scan exit 1); the recommendations-vs-authorization distinction is present in every document.

## 2. Validation commands and results (read-only)

From `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `ada8dd3…`:

- `git status --short --branch`, `git rev-parse HEAD`, `git log -3 --oneline` — baseline confirmed; working tree = exactly the five new docs + untracked Android schema; `git show --stat ada8dd3` confirms the integration commit is the docs-only M5-T08 consolidation (10 files, 455/86) containing this review's predecessor records.
- Static-count verification: `.route(` in `router.rs` = 82; `pub async fn` in `routes/*.rs` = 103; CORS `allow_origin(Any)` at `router.rs:36`; `/metrics` route at `:58`; Dockerfile pins at `Dockerfile.rust:3,8,20,27,35`; migrations tail `0010/0011/0012`; four `tokio::spawn` calls at `runtime.rs:139,149,159,169`; restart/backoff/fencing grep in `runtime.rs` = no matches.
- All 23 cited source/evidence paths exist.
- Unique-ID counts: 8 task IDs, 12 decision IDs.
- Secret/pane scan across all five documents: zero matches.
- File hygiene: all end with newline; fences balanced; trailing whitespace only on four heading lines (cosmetic).
- Relative-link resolution across all five documents: zero MISSING, zero EXTERNAL.
- Registry boundary: `git status` confirms no tracked roadmap file modified.

## 3. Checks not run and rationale

No builds, Cargo commands, tests, database access, network/remote operations, or Git mutations were run: this is a documentation-only planning review, application verification is not applicable, and the assignment prohibits them. The recorded M5 verification results (160/0/135 hermetic, 118/0 live at `891748b`) were accepted from the reviewed consolidation records and cross-checked for citation accuracy — not re-executed. The live HTTPS remote claim at `ada8dd3` is recorded baseline fact from the assignment and prior verification practice; it was not re-queried over the network. The OpenAPI coverage delta itself is not resolved here — the assessment correctly defers it to M6-OPS-T01 with a parity check.

## 4. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/POST_M5_PLANNING_INDEPENDENT_REVIEW.md` only.
- **Files not modified:** all five planning documents, all roadmap/status/registry records, production code, and the untracked Android schema.
- **Git:** no commits, pushes, staging, worktree, or other Git mutations; the package remains uncommitted working-tree state.
- **Remaining limitations:** this review validates the planning documents' evidence accuracy, classification coherence, boundary safety, and documentation quality against repository facts and current `AGENTS.md` rules. It does not evaluate the owner's future decisions, re-derive the recorded M5 verification results, or resolve the OpenAPI coverage delta (deliberately deferred to M6-OPS-T01).

## 5. Non-blocking observations (P3, no action required)

1. **OpenAPI path count is method-sensitive.** The assessment records "**79** path-like entries in `openapi.rs`" (`POST_M5_TECHNICAL_ASSESSMENT.md:49`; repeated in T01's problem statement). My independent counts differ by counting method: 66 strict path-key entries (`"/…": {`) vs 80 loose quoted-slash lines (the loose count includes non-key lines such as the root `"/"` entry at `openapi.rs:5` and path strings inside non-path structures at `:371,378`). The document already marks the exact coverage delta **NEEDS VERIFICATION** (`:118`) and requires re-verification at task start (`:122`), and no decision hinges on the precise number — but the future T01 parity check should define its counting method rather than anchor on "79."
2. **Cosmetic trailing whitespace** on four heading lines (`POST_M5_TECHNICAL_ASSESSMENT.md:93`, `NEXT_MILESTONE_PROPOSAL.md:81`, `NEXT_MILESTONE_TASK_BREAKDOWN.md:72`, `POST_M5_OWNER_DECISIONS.md:122`). No structural or rendering effect.

## 6. Integration recommendation

**ACCEPT.** Proceed with orchestrator-owned commit and integration of the five-document planning package. No corrections are required. The package correctly remains a proposal: M6-OPS is unregistered, no task is READY, every execution path is behind an explicit owner decision, and the combined-reading guard prevents any inference of production, Ktor-retirement, live-money, shared-environment, or Worker-Phase-2 authorization.
