# M6-OD-09 Cutover Boundary Definition — Independent Review

**Verdict: REJECT** (two P2 consistency/completeness corrections required; re-review after correction)  
**Date:** 2026-12-22  
**Branch:** `rust-m4-auth`  
**HEAD:** `2721d18c72bcd9d6c585a0cec5416a052efb9062` (ahead 24)  
**Scope:** Complete independent review of the M6-OD-09 "Define boundary now" recording across the eight assigned files: the new `docs/roadmap/decisions/M6-OD-09_CUTOVER_BOUNDARY.md` (untracked, 70 lines) plus `docs/roadmap/POST_M5_OWNER_DECISIONS.md`, `docs/roadmap/tasks/M6-OPS-T08.md`, `docs/roadmap/milestones/M6-OPS.md`, `docs/roadmap/TASK_INDEX.md`, `docs/roadmap/PROJECT_STATUS.md`, `docs/roadmap/NEXT_TASK.md`, and `docs/roadmap/BLOCKED.md` (five modified tracked files, 31 insertions / 22 deletions).

The decision package is complete and faithful, and the register, milestone, task document, and index are correctly synchronized. The rejection rests on **two P2 findings** — stale M6-OD-09/T08 gate statements left in the unmodified `NEXT_TASK.md`, and three missing M6-OD-09 record sections in `PROJECT_STATUS.md` — both within the assignment's explicit next-task/status consistency requirement and both correctable before integration.

## 1. P2-a — NEXT_TASK.md was not synchronized; three stale gate statements contradict the recorded state

`NEXT_TASK.md` was named in the assigned file set but received **no change** (`git diff -- docs/roadmap/NEXT_TASK.md` is empty). It retains pre-decision statements that now contradict the register, milestone, index, status snapshot, and the package:

- **Line 13** (recommended-work decision list): "**M6-OD-09 (cutover authorization boundary) → [M6-OPS-T08](tasks/M6-OPS-T08.md)** remains `BLOCKED`." — implies the M6-OD-09 owner decision is still pending. Actual state: **M6-OD-09 is APPROVED 2026-12-22 ("Define boundary now")**; T08 remains `BLOCKED` pending the **full input set** and **separate future cutover authorization/go-no-go**.
- **Line 30** (explicitly-gated list): "- [M6-OPS-T08](tasks/M6-OPS-T08.md) — `BLOCKED` on M6-OD-09 (cutover authorization boundary)." — stale blocker description for the same reason.
- **Line 46** (M6-OD-08 state-at-handoff entry): "…T08 remains `BLOCKED` on M6-OD-09." — the blocker is no longer the pending boundary decision (it now exists as a defined input); the remaining blockers are the full input set and separate future authorization/go-no-go.
- **Omissions:** no M6-OD-09 state-at-handoff entry (every prior decision has one: M6-OD-06 threshold/SLO, M6-OD-07, M6-OD-08, M6-OD-12 entries all exist at `:44-47`), and no outstanding-gates update.

**Reproduction:** `grep -n "M6-OD-09" docs/roadmap/NEXT_TASK.md` → six occurrences; L13/L30/L46 carry the stale pre-decision statements (L12/L47/L262 "staging remains distinct from M6-OD-09 production cutover" remain accurate and need no change).

**Required correction:** update L13, L30, and L46 to the approved-boundary-defined state (boundary defined as one input; T08 `BLOCKED` pending the full input set — T01–T07 outputs/evidence, the T05 staging rehearsal when executed, the T07 UD-06 owner/DBA returns — plus separate future cutover authorization/go-no-go), add an M6-OD-09 state-at-handoff entry, and update the outstanding-gates list. Then re-submit for independent re-review.

## 2. P2-b — PROJECT_STATUS.md is only partially synchronized; three record sections missing the M6-OD-09 entry

The snapshot (`:3-4`), completion-state (`:23`), and current-next-work (`:25`) bullets **were** correctly updated. However, three established record sections were not:

- **Session-check table:** the last row is "2026-12-21 M6-OD-08 decision sync session check" — **no 2026-12-22 M6-OD-09 row exists**, although every one of the ~11 prior syncs added one (2026-12-16 registration through 2026-12-21 M6-OD-08).
- **Open blockers and unresolved decisions list:** entries exist for M6-OD-05, M6-OD-06, M6-OD-07, and M6-OD-08 — **no M6-OD-09 entry** recording the approved boundary.
- **Current handoff chain:** the last paragraph is "**M6-OD-08 handoff (2026-12-21)**" — **no "M6-OD-09 handoff (2026-12-22)" paragraph** exists, although every prior decision sync added one.

**Reproduction:** `grep -n "M6-OD-09" docs/roadmap/PROJECT_STATUS.md` → occurrences only at lines 3, 4, 23, 25 (the updated bullets); `grep -oE "2026-12-[0-9]{2} [^|]*session check" docs/roadmap/PROJECT_STATUS.md | tail -3` ends at 2026-12-21; `grep -nE "handoff \(2026-12-22\)"` → no match.

**Required correction:** add the 2026-12-22 M6-OD-09 session-check row (starting HEAD `2721d18…`, five-file scope, no status/count change, no production action), an M6-OD-09 entry in the open-blockers/gates list (boundary approved as definition-only; T08 `BLOCKED` pending full input set), and the "M6-OD-09 handoff (2026-12-22)" paragraph. Then re-submit for independent re-review.

**Note on BLOCKED.md (correctly untouched):** `grep -n "M6-OD-09\|M6-OPS-T08" docs/roadmap/BLOCKED.md` returns **zero** occurrences — BLOCKED.md's register never tracked the T08/M6-OD-09 gate, so it contains no stale statement and required no change. Its UD-06 row (review path selected, attestation unreturned, shared environments off limits) remains accurate. No correction needed.

## 3. Owner-disposition fidelity — the package itself is faithful (no findings)

| Required element (assignment, 2026-12-22) | Recorded result | Result |
|---|---|---|
| M6-OD-09 APPROVED "Define boundary now" | Package header `:6`, disposition field `:7`, §3 B-A "Selected 2026-12-22", §8; register header/summary row/section/recorded-decision paragraph | PASS |
| C-1 target fresh Rust-owned production PostgreSQL ENV-12/D9-04 subject to separate provisioning authorization; NOT existing Railway ENV-11 | §2 C-1 `:22`: "not the existing Railway production environment (ENV-11, `bubbly-peace`)"; "subject to separate provisioning authorization; nothing is provisioned now"; B-B alternative preserved as unselected `:32` | PASS |
| C-2 fresh empty schema via sole migrator; no protected-data import unless a separate explicitly owner-authorized/reviewed plan | §2 C-2 `:23`: sole SQLx migrator, advisory lock `884210001`; B-C alternative preserved `:33` ("only through the separate plan C-2 already allows") | PASS |
| C-3 future explicit owner-approved DNS/traffic switch with documented rollback path | §2 C-3 `:24`; B-D staged-rollout preserved as unselected `:34` | PASS |
| C-4 owner-approved rollback plan and explicit maintenance/freeze window | §2 C-4 `:25`; B-E DBA-assisted rollback preserved as unselected `:35` | PASS |
| Boundary authorizes NO production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze window, production readiness, or deployment now | Header `:6`, read-first `:12`, "Authorized now? = No" on all four rows, §4 `:42`, §6 criterion 2 `:56`, §7 `:63`, §8 `:70` | PASS |
| Owner go/no-go and separately authorized execution milestone remain required | `:12,:49,:57,:65` | PASS |
| T08 remains BLOCKED pending full input set | §5 item 2 `:48`, §7 `:65`, §8; register; milestone; index; status | PASS |
| M6-OD-08/07 and M6-OD-01/10/11 remain separate unsatisfied inputs | §4 `:43`, §5 item 4 `:50` | PASS |
| Unselected alternatives preserved | §3 lists B-B…B-G with dispositions `:32-37` | PASS |

Grounding facts verified: ENV-12/`D9-04` and ENV-11/`bubbly-peace` exist in `UD06_OWNER_EVIDENCE_PACKAGE.md` §3 and the architecture record; advisory lock `884210001` and B-1/B-2 verified in `RUST_PORT_ARCHITECTURE.md`; no credential/UUID/connection string appears in the package (the register's Railway UUIDs are absent).

## 4. T08 task-document accuracy

- Status remains **BLOCKED — on M6-OD-09** (`:7`) with the gate correctly reworded in the authorization field (`:10`) to "remains `BLOCKED` — the boundary is one defined input and T08 still requires the full input set plus separate future cutover authorization/go-no-go".
- §3 Requirements **byte-identical** vs HEAD (normalized section diff exit 0); §6 Acceptance criteria **byte-identical** vs HEAD (exit 0).
- §5 dependencies and §11 authorization updated consistently; §13 status history adds a "Remains **`BLOCKED`** — cutover boundary defined as one input" row — correct, since no status transition occurred.

## 5. Register, milestone, and index consistency (verified)

- `POST_M5_OWNER_DECISIONS.md` — register header (`:7`), M6-OD-09 summary row (`:25`), section heading, and recorded-decision paragraph with the package link and prior status preserved as history.
- `milestones/M6-OPS.md` — gate-summary bullet (`:18`), task-list T08 row (`:45`), T08 gate bullet (`:58`), new "M6-OD-09 synchronization (2026-12-22)" section (`:135-139`), and the authorization-boundary paragraph updated to state the boundary is defined with no production action now.
- `TASK_INDEX.md` — header (`:3-4`), T08 row, milestone-progress paragraph, and blocked/deferred summary all record M6-OD-09 APPROVED with T08 BLOCKED pending the full input set.

## 6. Registry (recomputed — exactly as expected; no status/count change)

From the actual TASK_INDEX task rows (excluding the M5 verification-scenario registry): **72 total**; **56 COMPLETED** (55 plain + 1 bold M5-T08.1, including M1-T03); **1 READY (M6-OPS-T07)**; **4 PLANNED** (M6-OPS-T02/T03/T04/T05); **3 BLOCKED (M1-T07, M1-T08, M6-OPS-T08)**; **8 CANCELLED**; active 64. M1 is **8 / 11 with 0 planned, 2 blocked**; M6-OPS is **2 / 8 completed, 1 ready, 4 planned, 1 blocked**. No task status or count changed from this decision — exactly as the assignment requires.

## 7. Hygiene, hash, and scope

- `sha256sum docs/roadmap/decisions/M6-OD-09_CUTOVER_BOUNDARY.md` = `7239d80d590ba7b4a67334f0fb221f56f904b6213b1619c39ce4870ce9dcbf0d` — matches the reported value (70 lines; untracked).
- All 8 files end with `\n`; trailing whitespace = 0 (POSIX `[[:blank:]]$` class); fence markers = 0; `git diff --check` = exit 0.
- Sensitive-pattern scan (URI credentials, disposable DB password, PGPASSWORD, private keys, secret assignments, and the register's Railway UUIDs) across the package and all changed files: zero matches.
- Relative links resolve (zero MISSING) across all eight files.
- `git status --porcelain` confirms five modified tracked files + the new untracked package, plus the preserved untracked Android Room schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json`.

## 8. Commands and results

Read-only commands from `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `2721d18…`:

- `git status --short --branch`, `git rev-parse HEAD`, `git log -3 --oneline`, `git diff --stat`, `git diff --numstat`, `git ls-files -s` — baseline, five-file modified scope, and the untracked package confirmed.
- `sha256sum` + `wc -l` of the package — matched the reported hash; 70 lines.
- Complete package read (70 lines); `git diff` of all five modified files — every hunk reviewed.
- Normalized section diffs of `M6-OPS-T08.md` §3 Requirements and §6 Acceptance criteria vs HEAD — both exit 0 (byte-identical).
- NEXT_TASK.md staleness localization (`grep -n "M6-OD-09"` → L12/L13/L30/L46/L47/L262 with context extraction); BLOCKED.md emptiness check (`grep -n "M6-OD-09\|M6-OPS-T08"` → zero).
- PROJECT_STATUS section checks (session-check table tail, handoff chain tail, open-blockers M6-OD entries).
- Registry recomputation: 72 total; 56/1/4/3/8 status counts; M1 8/11; M6-OPS 2/8 (1 ready, 4 planned, 1 blocked).
- Hygiene (`git diff --check` exit 0), sensitive scans, relative-link resolution — all clean.

## 9. NOT EXECUTED and rationale

- Application builds, Clippy, checks, and tests: **NOT EXECUTED** — documentation-only boundary-definition review; not applicable.
- Production execution, provisioning, DNS/traffic action, data migration, rollback action, freeze-window scheduling, deployment, shared-environment access, credential handling, or any environment/network/remote operation: **NOT EXECUTED** — prohibited by the recorded boundary and outside this recording review.
- Repair of the P2 findings: **NOT EXECUTED** — the reviewer does not modify reviewed files; corrections are implementor/orchestrator-owned, followed by independent re-review.
- Other-pane inspection, subagents, staging, commits, and pushes: **NOT EXECUTED** — prohibited by the assignment and orchestrator-owned respectively.

## 10. Files, Git, and remaining limitations

- **File created by this review:** `docs/reviews/M6_OD_09_CUTOVER_BOUNDARY_REVIEW.md` (this record only).
- **Files not modified by this reviewer:** all eight reviewed files, the preserved Android schema, and all other repository content.
- **Git:** no commits, pushes, staging, worktree, or other Git mutations.
- **Remaining limitations:** this review validates the recorded boundary definition and its synchronization against repository facts and the assignment's recorded owner selections. It does not authorize or adjudicate any future provisioning, cutover, DNS/traffic action, data migration, rollback, freeze window, or execution milestone; those remain behind the recorded owner go/no-go and separate-authorization gates. It does not re-verify the live remote.

## 11. Integration recommendation

**REJECT pending two corrections.** The M6-OD-09 boundary package is complete and faithful — all four categories (C-1 ENV-12/`D9-04` fresh Rust-owned target with separate provisioning authorization and explicit ENV-11 exclusion; C-2 fresh empty schema via the sole migrator with no protected-data import absent a separate approved plan; C-3 future explicit owner-approved DNS/traffic switch with documented rollback path; C-4 owner-approved rollback plan and explicit maintenance/freeze window), the complete prohibition list, the owner go/no-go and separate-execution-milestone requirements, T08 remaining BLOCKED, the separate-inputs statement, and the preserved unselected alternatives — and the register, milestone, task document, and index are correctly synchronized with an unchanged registry. However: **(P2-a)** `NEXT_TASK.md` was not synchronized and retains three stale statements (L13, L30, L46) implying the M6-OD-09 decision is still pending, plus missing handoff/outstanding-gates entries; **(P2-b)** `PROJECT_STATUS.md` is missing the 2026-12-22 session-check row, the M6-OD-09 open-blockers entry, and the M6-OD-09 handoff paragraph. Correct both, then re-submit for independent re-review; after re-review, integrate via exact-path staging of the eight authorized files (including the new untracked decision package). This reviews a boundary definition only; it is not production, provisioning, DNS/traffic, migration, rollback, or deployment authorization.
