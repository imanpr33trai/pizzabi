# M6-OPS-T01 Implementation Preparation — Independent Review

**Verdict: ACCEPT**  
**Date:** 2026-12-16  
**Branch:** `rust-m4-auth`  
**HEAD at review:** `a5654bc23365e7635c1a751f93a835fe483f3a89` (report baseline `5329bec7…`; ahead 8)  
**Scope:** Complete independent review of `docs/reviews/M6_OPS_T01_IMPLEMENTATION_PREPARATION.md` against `docs/roadmap/tasks/M6-OPS-T01.md`, current source/config, and current `AGENTS.md` rules.

No P0/P1/P2 findings. One P3 observation (a factually inaccurate cosmetic self-validation sub-claim in the report's §9) is recorded in §5 with a recommended touch-up at integration; it does not affect any inventory count, classification, or plan element.

## 1. Independent inventory verification (reproducible method)

I re-derived the full inventory with my own Python balanced-paren/JSON parser rather than reusing the report's tooling. My method: balanced-parenthesis scanning of every `.route(` call in `router.rs` (capturing multiline registrations), whole-word method-helper tokens (`get(`/`post(`/`put(`/`patch(`/`delete(`, bare or dot-chained), `^pub async fn` extraction across `src/routes/*.rs`, string-aware balanced-brace JSON extraction of the base `"paths"` object and the 13 documentation-only path tuples, and set-based parity comparison.

| Measure | Report claim | My independent count | Result |
|---|---:|---:|---|
| `.route()` call sites | 82 | 82 | PASS |
| Unique registered paths (no duplicates) | 82 | 82, duplicates: none | PASS |
| Explicit method registrations | 103 | 103 | PASS |
| — GET / POST / PATCH / PUT / DELETE | 38/40/14/4/7 | 38/40/14/4/7 | PASS |
| `pub async fn` handlers in `src/routes/` | 103 | 103 | PASS |
| Handler references from router | 103 | 103 | PASS |
| Undefined / unrouted / duplicate references | 0/0/0 | 0/0/0 | PASS |

## 2. OpenAPI verification

- **Strict path keys: 79** — independently decomposed as 66 base `"paths"` object keys + 13 tuple-inserted paths; combined unique = 79. PASS.
- **Strict operations: 99** — base 79 (GET 36, POST 36, PATCH 3, PUT 4) + tuples 20 (PATCH 9, DELETE 6, POST 3, GET 2) = GET 38, POST 39, PATCH 12, PUT 4, DELETE 6. PASS — exactly the report's distribution.
- **Loose slash-prefixed count 80 correctly excluded as path evidence** — it equals the 79 strict keys plus the server value `"/"`; the report explicitly distinguishes this. PASS (and it reconciles my earlier registration-review observation of 66 strict / 80 loose: the 66 was the base-object-only count, and the report's tuple accounting explains the delta precisely).
- **Coverage: 99/103** with exactly 4 missing operations across exactly 3 wholly missing paths — `PATCH`+`DELETE /api/v1/me/addresses/{id}`, `POST /api/v1/orders/{id}/reorder`, `PATCH /api/v1/owner/staff/{userId}`. My parity set-difference reproduces this exactly. PASS.
- **No contract-only path** (0 contract-only operations) and **no partially covered existing path** (every present path's method set equals its router method set). PASS.
- **Detail-gap baseline:** operations with descriptions 4, with response objects 4, with parameters 2 (2 documented parameters), with `requestBody` 0, with auth/security marking 0 — all independently reproduced. The only partial-detail operations are exactly cart GET, cart PUT, pricing-quote POST, and checkout POST. PASS. All 99 operations carry `summary` + `tags` (99/99 key counts in `openapi.rs`). PASS.

## 3. R01–R82 matrix verification

- 82 sequential rows R01–R82 (sequence verified). PASS.
- The matrix's 103 method/path pairs **exactly equal** my router-extracted 103 pairs: no router route missing from the matrix, no matrix route absent from the router. PASS.
- The 3 MISSING-marked rows are exactly R16 (`PATCH, DELETE /api/v1/me/addresses/{id}`), R18 (`PATCH /api/v1/owner/staff/{userId}`), R35 (`POST /api/v1/orders/{id}/reorder`) — matching both the router and the contract parity delta. PASS.

## 4. Preparation content assessment

- **Scope discipline:** the report's only write is itself; §7.4 marks fmt/Clippy/check/hermetic/live/implementation/Git/status edits as NOT EXECUTED with reasons; no runtime-test claims; no production-readiness claim (§5.7, §7.5). PASS.
- **Gap requirements (§3.2/§3.3):** schemas, nested error/status enumeration, auth/permission marking, parameters, and request bodies are specified per missing path and per route-ID group at a level sufficient for implementation planning; implemented auth/permission facts are labeled as source observations, not contract claims. PASS.
- **WebSocket (§3.4/§4.2):** observed facts (ticket-or-bearer auth, `since_seq` replay, `WsEventsFrame` envelope, heartbeat session revalidation) spot-checked against `routes/realtime.rs` (`WsEventsFrame`, `since_seq` imports/usage confirmed); W-A/W-B/W-C representation options are presented as an explicit **open owner choice** without silently selecting. PASS.
- **Implementation plan (§4/§5):** Option A (in-place `openapi.rs`) recommended with the owner decision preserved; generator/supplementary options honestly scoped; parity-test design (balanced parsing, source-derived facts, curated expectations, parser canaries, 8 test IDs), incremental work order, risks/mitigations, compatibility boundaries (no behavior change, exact path templates, describe-implemented-only), and the §5.8 acceptance-criteria mapping (gates NOT EXECUTED; independent review PENDING) are coherent and complete. PASS.
- **Security/boundaries (§6/§7):** no secrets/credentials/internal addresses (scan clean); no behavior-change implementation; no compatibility layer; no client/Android/CI work; no production/shared DB; no Worker Phase 2; no committed-COD behavior; no M1-T03 status edit; `/metrics` policy explicitly deferred to M6-OPS-T03. PASS.

## 5. Findings

### P3 — Report's §9 self-validation sub-claim "no trailing whitespace — PASS" is factually inaccurate

**Reference:** `M6_OPS_T01_IMPLEMENTATION_PREPARATION.md:593` (claim) vs. trailing-whitespace lines at `:58`, `:339`, `:535`, `:537`, `:549` (two headings, one fence marker, two fence-internal command lines).

My scan finds 5 trailing-whitespace lines. They are cosmetic (headings/fence/command lines) and affect no inventory count or plan element, but the §9 self-validation record states "no trailing whitespace — PASS," which is factually wrong on this sub-claim. **Recommended (non-blocking):** strip the 5 trailing spaces at integration so the report's self-validation record is accurate; no other change is needed. All other §9 validation claims I could independently check (604 lines, 4 balanced fences, 82 matrix rows, 79/99 counts, links, no credentials, no completion claims) are accurate.

No P0/P1/P2 findings.

## 6. Validation commands and results (read-only)

From `/workspace/pizzabi` on branch `rust-m4-auth`:

- `git status --short --branch` / `git rev-parse HEAD` — working tree contains only the untracked preparation report and the preserved Android schema; HEAD `a5654bc…` (`a5654bc` = docs-only T06 matrix integration).
- Balanced-paren router scan (Python): 82 call sites; 82 unique paths, 0 duplicate paths; methods GET 38 / POST 40 / PUT 4 / PATCH 14 / DELETE 7 = 103; 103 handler definitions vs 103 references; 0 undefined / 0 unrouted / 0 duplicates.
- String-aware balanced-brace JSON extraction of `openapi.rs`: base `"paths"` object = 66 keys / 79 operations; 13 path tuples = 13 paths / 20 operations; combined = 79 strict paths / 99 operations (GET 38, POST 39, PATCH 12, PUT 4, DELETE 6).
- Parity set-difference: 4 missing operations (the three wholly missing paths above); 0 contract-only; 0 partial coverage.
- Detail-gap extraction: descriptions 4, responses 4, parameters 2 (2 params), requestBody 0, security 0; partial ops = cart GET/PUT, quote POST, checkout POST; `"summary":`/`"tags":` counts = 99/99.
- Matrix cross-check (Python): 82 sequential rows; 103 method/path pairs identical to router; 3 MISSING rows = R16/R18/R35.
- Auth/WS spot-checks: `orders:read_own` and `owner:staff_manage` confirmed in `routes/*.rs`; `WsEventsFrame`/`since_seq` confirmed in `routes/realtime.rs`.
- Hygiene: 604 lines; 4 balanced fences; final newline present; trailing whitespace on 5 lines (P3 above); secret/pane scan clean; all relative links resolve (zero MISSING/EXTERNAL); completion/production-ready claim scan clean.

## 7. Checks not run and rationale

No builds, Cargo commands, tests, database access, network/remote operations, or Git mutations were run: documentation-only review of a preparation report, application verification not applicable, assignment prohibits them. The proposed future implementation (OpenAPI completion, parity test) was not executed — it is explicitly outside this assignment. The report's §3.4 WS facts were spot-checked (core claims verified; the `426`/`1008` literals were not located by direct grep in the two files checked and may be referenced via constants — noted as a verification nuance, not a defect). The full `AGENTS.md`/CI/config corpus was not re-read beyond the assignment needs.

## 8. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/M6_OPS_T01_PREPARATION_INDEPENDENT_REVIEW.md` only.
- **Files not modified:** the preparation report, task/milestone documents, all source/config, and the untracked Android schema.
- **Git:** no commits, pushes, staging, worktree, or other Git mutations; the report remains uncommitted working-tree state.
- **Remaining limitations:** this review independently verifies the inventory counts, parity delta, detail-gap baseline, matrix fidelity, and scope discipline by static analysis; it does not execute the future implementation, exercise a running router, or adjudicate the owner's pending W-A/W-B/W-C and representation choices, which correctly remain open.

## 9. Integration recommendation

**ACCEPT.** Proceed with orchestrator-owned commit and integration of the preparation report. Recommended (non-blocking) touch-up at integration: strip the 5 trailing-whitespace lines so the §9 self-validation record is accurate. The report correctly remains preparation-only: implementation execution, gates, M1-T03 closure evidence, and the WebSocket representation choice all remain with their separate owners, exactly as the task authorization requires.

## 10. Re-review — original P3 withdrawn (reviewer tooling false positive)

**Re-review verdict: ACCEPT (as-is; the P3 is withdrawn)**  
**Date:** 2026-12-17  
**Branch/HEAD:** `rust-m4-auth` at `a5654bc23365e7635c1a751f93a835fe483f3a89` (unchanged)

The original P3 is **withdrawn as invalid**. It was a false positive caused by a bug in my own review tooling, not a defect in the report. The report's §9 claim "no trailing whitespace — PASS" was **accurate all along**, and the report is accepted as-is with no correction needed and no file modified.

### Root cause of the false positive

My original scan used `grep '[ \t]$'` — POSIX basic regular expressions, where `[ \t]` is a bracket expression containing **space, backslash, and the literal letter 't'**, not "space or tab." All five lines I cited end with the literal letter 't' (`### 1.3 Inventory result`, ` ```rust `, `… | sort`, `… | sort`, `### 7.3 Validation of this report`), which my buggy pattern matched as "trailing whitespace." The correct patterns — `[[:blank:]]$` (POSIX class) or `[ \t]$` with PCRE — both return **zero** matches.

### Verification performed (read-only, byte-level)

- `sha256sum` of the report: `aedf8748cbd188a5fead218f34e71aff05bf33f9bfb8a09f6addcf4d8b06ddac`; 45,869 bytes; 604 lines — exactly matching the orchestrator's independent verification; the file has not been modified since my original review.
- Correct trailing-whitespace scans: `[[:blank:]]$` = 0 matches; PCRE `[ \t]$` = 0 matches.
- My original buggy BRE pattern reproduced: `[ \t]$` = 5 matches — confirming the false-positive mechanism.
- `cat -A` byte-level inspection of the five cited lines (58, 339, 535, 537, 549): each ends with the letter 't' immediately before the line end — no trailing space, tab, or CR.
- Final byte of the file: `\n` (exactly one final newline).
- `git status` / `git rev-parse HEAD`: working tree unchanged (report, this review record, and the preserved Android schema untracked; no tracked file modified); HEAD unchanged.

### Disposition

- The §5 P3 is **withdrawn**. The report requires **no correction** — the recommended integration touch-up (stripping "trailing whitespace") is a no-op and is retracted.
- The §9 integration recommendation now reads without the P3 caveat: **ACCEPT as-is** — proceed with orchestrator-owned commit and integration of the preparation report. The report correctly remains preparation-only: implementation execution, gates, M1-T03 closure evidence, and the WebSocket representation choice all remain with their separate owners.
- All other original-review verification results (inventory counts, OpenAPI parity delta, detail-gap baseline, R01–R82 matrix fidelity, scope discipline, security boundaries) are unaffected and stand as verified.
