# Herdr Governance Recovery — Independent Review

**Verdict: ACCEPT**  
**Date:** 2026-12-18  
**Branch:** `rust-m4-auth`  
**HEAD:** `3884b8a9d6d0a5ff9f29ca3bbe1cb2a53c573f5a`  
**Scope:** `AGENTS.md` and `CLAUDE.md` only; no implementation review.

No P0/P1/P2/P3 findings. The recovery changes are coherent, provider-neutral, preserve all owner authorization gates and safety rules, and introduce no new implementation or environment authority.

## 1. Required-content verification

| Required behavior | Result | Exact references |
|---|---|---|
| Herdr is the primary coordination environment when available | PASS | `AGENTS.md` §D, line 82: "When Herdr is available, it is the primary agent coordination environment." Fallback remains explicit at §D, line 88 and §F, line 121. |
| Orchestrator is the sole user-communication point and, by default, coordinates rather than personally performing assigned implementation | PASS | `AGENTS.md` §C.1, line 43 states both requirements directly. `CLAUDE.md` §4, line 54 repeats them without contradiction. The existing orchestrator-owned final source/diff/test/Git verification, integration, and completion responsibilities at `AGENTS.md:45-51` and `CLAUDE.md:113` are preserved, so this is a role distinction, not a loss of verification authority. |
| Reuse existing Herdr panes and agents; no replacement topology by default | PASS | `AGENTS.md` §D, line 82; `CLAUDE.md` §1, line 15. |
| Live identity/responsibility rediscovery after compaction or restart, without permanent pane/session mappings | PASS | `AGENTS.md` §D, line 82 requires rediscovery from current evidence and the orchestrator and states that historical mappings are not current facts; §D, line 87 prohibits hardcoding permanent mappings. `AGENTS.md` §G, line 126 and `CLAUDE.md` §6, line 74 require live Herdr identity/responsibility rediscovery through the orchestrator. |
| Implementor scoped ownership | PASS | `AGENTS.md` §C.1, line 43 states "Implementors own scoped work"; §C.2, lines 55-62 preserves exclusive file/operation ownership, no self-approval, no integration/push by default, and no unassigned edits. |
| Independent review retained in every case | PASS | `AGENTS.md` §C.3, lines 66-76 preserves reviewer independence, the three verdicts, and the rule that no role combination may remove independent review. §F, line 121 additionally requires every delegation to retain independent review; `CLAUDE.md` §2, line 36 requires direct evidence and independent review. |
| Non-duplicating recovery | PASS | `AGENTS.md` §G, line 126 requires reconciling the scoped assignment, completed milestones, and live identities and confirming no existing assignment is duplicated, without replacing topology or blindly replaying remembered work. `CLAUDE.md` §6, line 74 requires the same duplication check before resuming. |
| Report-driven coordination and no routine pane watching/polling | PASS | `AGENTS.md` §D, lines 78-89 requires direct reports, prohibits continuous watching/polling/capture/following of panes, prohibits watchers/cron/monitors, and treats terminal silence/activity as non-evidence. `CLAUDE.md` §5, lines 63-70 retains the same restrictions and failure fallback. |
| Subagents/Task-style agents do not replace Herdr by default; only an explicit owner-approved exception or owner-approved fallback when Herdr is genuinely unavailable | PASS | `AGENTS.md` §F, line 121 states the exact two permitted paths and requires scoped ownership, direct reporting, and independent review for every such delegation. `CLAUDE.md` §2, line 36 is consistent and adds bounded read-only or exclusively owned write scope and direct evidence. |
| Provider neutrality, owner gates, safety rules, and existing valid instructions preserved | PASS | `AGENTS.md:3` remains explicitly provider-neutral. The six-level instruction hierarchy at `AGENTS.md:24-37`, owner-decision/scope rules at `:219-228`, Git protections at `:124-142`, test/live-environment authorization at `:146-206`, database/security rules at `:208-217`, documentation rules at `:230-240`, Rust-only boundaries at `:242-250`, and the final checklist at `:252-271` are unchanged except for the intended recovery additions. |
| No new implementation or environment authority | PASS | All changes concern coordination, roles, recovery, and evidence handling only. No task, environment, deployment, database, build, test, migration, production, payment, or shared-environment permission is created or expanded. `AGENTS.md` continues to require a current explicit owner assignment (`:3`) and owner-authorized live execution (`:186-193`). |

## 2. Exact diff and tracked-state evidence

- `git status --short --branch` showed exactly two modified tracked files, `AGENTS.md` and `CLAUDE.md`, plus the pre-existing untracked Android Room schema `app/schemas/com.example.core.database.PizzoraDatabase/4.json`, which was preserved and not inspected or modified.
- `git ls-files -s AGENTS.md CLAUDE.md` returned mode `100644` for both, confirming both are tracked.
- `git check-ignore -v AGENTS.md CLAUDE.md` returned no ignore rule (exit 1), confirming neither file is ignored.
- `git diff --numstat`: `AGENTS.md` **5 insertions / 2 deletions** (268 → 271 lines); `CLAUDE.md` **6 insertions / 5 deletions** (112 → 113 lines); combined **11 insertions / 7 deletions**.
- `git diff` contains only the intended orchestrator/Herdr coordination and recovery changes: §C.1, §D, §F, §G of `AGENTS.md` and §1, §2, §4, §6 of `CLAUDE.md`. No other section changed.
- Current branch/HEAD is `rust-m4-auth` at `3884b8a9d6d0a5ff9f29ca3bbe1cb2a53c573f5a` (`ahead 14`).

## 3. Hash, Markdown, and secret validation

- `sha256sum AGENTS.md` = `444fa35cbc574ee178f41d2c94e1f573c98e68b2fe17be8bc9f8f241ffd818e1` — matches the implementor-reported value.
- `sha256sum CLAUDE.md` = `685948958d4c4a6a872e5bcadd5ce991238dbc494ffa6562d66414440bc81b67` — matches the implementor-reported value.
- `wc -l`: `AGENTS.md` = 271 lines; `CLAUDE.md` = 113 lines.
- `git diff --check`: PASS, no output.
- Fences: `AGENTS.md` has two fence markers (one balanced block); `CLAUDE.md` has none. Heading counts are coherent: 22 for `AGENTS.md` (title + A–M + role/testing subsections) and 9 for `CLAUDE.md` (title + sections 1–8).
- Trailing whitespace: zero lines in both files using the POSIX `[[:blank:]]$` class. Final byte of each file is exactly `\n`.
- Sensitive-pattern scan for URI credentials, disposable DB password material, private keys, pane mappings, API keys, and password/token assignments: zero matches in both files.

## 4. Commands and results

Read-only commands run from `/workspace/pizzabi`:

```bash
git status --short --branch
git rev-parse HEAD
git diff --stat
git diff -- AGENTS.md CLAUDE.md
git ls-files -- AGENTS.md CLAUDE.md
git check-ignore -v AGENTS.md CLAUDE.md
sha256sum AGENTS.md CLAUDE.md
wc -l AGENTS.md CLAUDE.md
git diff --check
git ls-files -s AGENTS.md CLAUDE.md
git diff --numstat -- AGENTS.md CLAUDE.md
```

Complete file reads were also performed for `AGENTS.md` (1–271) and `CLAUDE.md` (1–113). Results are recorded in §§1–3.

## 5. NOT EXECUTED and deviations

- Application builds, Clippy, checks, and tests: **NOT EXECUTED** — documentation-only governance review; not applicable.
- Live PostgreSQL/Redis/other environment, database, network, and remote operations: **NOT EXECUTED** — not authorized and unnecessary for this documentation-only scope.
- Other-pane inspection, subagents, staging, commits, and pushes: **NOT EXECUTED** — prohibited by the assignment and orchestrator-owned respectively.
- No implementation, governance-file, roadmap, CI, Android/client, or unrelated-file edits were made by this reviewer.
- Scope deviations: **none identified**.

## 6. File created and integration recommendation

**File created by this review:** `docs/reviews/HERDR_GOVERNANCE_RECOVERY_INDEPENDENT_REVIEW.md` (this record only).

**Integration recommendation:** **ACCEPT** for orchestrator-owned final verification and integration. No correction or re-review is required. The changes explicitly and coherently document the required Herdr-first recovery model while preserving owner gates, provider neutrality, scoped implementor ownership, independent review, report-driven communication, and all safety boundaries.
