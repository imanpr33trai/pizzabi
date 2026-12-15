# AGENTS.md / CLAUDE.md Governance — Independent Review

**Verdict: REJECT**  
**Date:** 2026-12-15  
**Branch:** `rust-m4-auth`  
**HEAD:** `57431b4d52c1596430992a7b7372a993a641490e`  
**Scope:** Complete independent review of the new untracked `AGENTS.md` (265 lines) and `CLAUDE.md` (112 lines) against the owner's requested governance contract and current repository facts.

The documents are comprehensive, provider-neutral, secret-free, and factually accurate against current CI/configuration. One material contract deviation in the instruction hierarchy requires correction before integration.

## 1. Finding requiring correction

### P2 — Instruction hierarchy has five levels; the requested six-level precedence is not exactly implemented

**References:** `AGENTS.md:24-30` (§B), contrasted with the requested precedence: owner authorization → approved architecture/owner decisions → root `AGENTS.md` → nested instructions → `CLAUDE.md` → task assignment/details.

Two structural deviations from the requested six-level hierarchy:

1. **`AGENTS.md:28`** merges three requested levels into one: root `AGENTS.md`, applicable nested agent instructions, and `CLAUDE.md` are all a single "level 3." The requested contract treats these as three distinct levels (`root AGENTS.md` > `nested instructions` > `CLAUDE.md`). The current text subordinates `CLAUDE.md` only in prose ("supplements this file for Claude Code and cannot relax it") and does not state precedence between nested instructions and `CLAUDE.md` when they conflict.
2. **`AGENTS.md:27`** places "the current scoped assignment" at level 2, above root `AGENTS.md`. The requested contract places "task assignment/details" as the sixth and lowest level. Under the current text, a task-assignment detail would outrank root governance rules except for the carve-out in `AGENTS.md:28`; under the requested hierarchy, assignment details rank below all standing governance levels. These orderings are contradictory for the same concept.

The semantic content is largely present, and §B:32-34 correctly separates factual evidence from authorization and mandates stop-and-report on conflict. However, the assignment explicitly requires the exact requested instruction precedence and flags it for special attention; a five-level structure with two merged levels and a repositioned assignment level is a material omission of that contract shape.

**Required correction:** Restructure §B into the six explicit requested levels: (1) explicit current owner authorization; (2) approved architecture and owner-accepted decisions; (3) root `AGENTS.md`; (4) applicable nested instructions; (5) `CLAUDE.md` (Claude Code supplement that cannot relax levels 1-4); (6) task assignment details. Keep the existing rules that specific instructions may narrow but not silently override independent-review, security, evidence, and preservation constraints, and keep the existing extra subordinate level for role definitions (`AGENTS.md:30`), explicitly positioned relative to the six levels. Alternatively, an explicit owner clarification accepting the five-level composition would need to be recorded before this deviation can be closed; absent that, the six-level restructure is required.

No P0/P1 findings. No other P2 findings. Non-blocking observations are recorded in §4.

## 2. Contract coverage verified (all PASS except the P2 above)

| Contract item | Result | Key references |
|---|---|---|
| Provider-neutral; rules not authorization; explicit owner assignment still required | PASS | `AGENTS.md:3` |
| Project identity: repository identity, Rust backend scope, verified architecture/stack, docs/roadmap/task/decision truth | PASS | `AGENTS.md:5-20`; eight-crate table matches `rust/Cargo.toml` members; PostgreSQL/Redis authority at `AGENTS.md:210`; architecture/decision pointers at `:20` |
| Instruction precedence with conflicts stopped/reported | **P2 FAIL** (structure) / conflict handling PASS | `AGENTS.md:24-34` |
| Roles (orchestrator / implementor / independent reviewer) with verdict vocabulary and no self-approval | PASS | `AGENTS.md:36-71` |
| Mandatory report-driven coordination; required progress fields | PASS | `AGENTS.md:73-85` (fields at `:77`) |
| Task lifecycle / completion gates, including documentation-only NOT EXECUTED rule | PASS | `AGENTS.md:87-104` |
| Parallel execution / exclusive file ownership / serialized shared resources | PASS | `AGENTS.md:106-116` |
| Git safety, absolute prohibitions, remote-verification requirement | PASS | `AGENTS.md:118-136` |
| Testing strategy, exact canonical commands, evidence vocabulary | PASS | `AGENTS.md:138-200`; command exactness verified against both workflow files (§3 below) |
| Live-environment preflight/cleanup rules; env-var accuracy | PASS | `AGENTS.md:176-187`; env vars match `.github/workflows/security-and-ci.yml:446-449` |
| Database and security rules; secret-handling; immutability of accepted migrations | PASS | `AGENTS.md:202-211` |
| Owner decisions and scope control; deferred/blocked gating | PASS | `AGENTS.md:213-222` |
| Documentation rules; roadmap truth hierarchy; no temporary facts frozen | PASS | `AGENTS.md:224-234` |
| Rust-only scope boundaries; Android/client/CI/role-config exclusions | PASS | `AGENTS.md:236-244` |
| Final agent checklist with required final-report fields | PASS | `AGENTS.md:246-263` (fields at `:262`) |
| CLAUDE.md begins with required AGENTS.md instruction | PASS | `CLAUDE.md:3` |
| Startup (including after compaction/restart) | PASS | `CLAUDE.md:7-18` |
| Practical available-tool usage without inventing capabilities | PASS | `CLAUDE.md:20-38` ("exposed equivalent" rule at `:22`) |
| Subagent restrictions; no authorization inheritance; no restriction evasion | PASS | `CLAUDE.md:35`, `:51-59` |
| Direct reporting; no pane-watching/polling; fallback on failure | PASS | `CLAUDE.md:61-69` |
| Recovery after compaction/interruption/restart | PASS | `CLAUDE.md:71-80` |
| HTTP 429/400/overload/timeout/tool-failure/interruption handling | PASS | `CLAUDE.md:82-96` |
| Final report contents | PASS | `CLAUDE.md:98-111` |
| No contradictions between the two documents | PASS | `CLAUDE.md:5` defers to `AGENTS.md`/owner assignment; verdicts and rules align |
| No temporary task status/pane mappings as permanent policy | PASS | `AGENTS.md:81`, `:233`, `:30`; no pane IDs in either file (scan clean) |
| No invented tools/scripts/capabilities/paths | PASS | all 27 referenced paths verified to exist; tools named in `CLAUDE.md` are real with exposed-equivalent framing |
| No secrets | PASS | scans clean; only policy prose about protecting secrets |
| Historical role rules preserved without obsolete phase/provider/branch facts | PASS | `AGENTS.md:30` neutralizes historical role configuration; `:123` branch names explicitly framed as examples, not authorization; no provider-specific or HEAD-hash facts in either file |
| Local stable selection vs CI-pinned toolchain not conflated | PASS | `AGENTS.md:150`; `rust/rust-toolchain.toml` selects `stable`; CI pins 1.88.0 separately (`.github/workflows/security-and-ci.yml:64-67`, `:151-155`, `:313-317`, `:372-375`, `:430-434`; `.github/workflows/publish-rust-backend.yml:50-54`) |

## 3. Independent validation commands and results

All validation was read-only; run from `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `57431b4d52c1596430992a7b7372a993a641490e`.

- **Complete document reads:** `AGENTS.md` lines 1-265 and `CLAUDE.md` lines 1-112 read in full. One H1 each (`AGENTS.md:1`, `CLAUDE.md:1`); required A-M section headings present in order (`AGENTS.md:5,22,36,73,87,106,118,138,202,213,224,236,246`).
- **Referenced-path existence:** all 27 paths verified present via a read-only existence loop — `docs/RUST_PORT_ARCHITECTURE.md`, `docs/RUST_PORT_M4_AUTH_PLAN.md`, `docs/roadmap/{README,TASK_INDEX,NEXT_TASK,PROJECT_STATUS,COMPLETED,BLOCKED}.md`, `docs/roadmap/M5_OWNER_DECISION_REGISTER.md`, `docs/roadmap/decisions/README.md`, `docs/roadmap/milestones/`, `docs/roadmap/tasks/`, `docs/reviews/`, `rust/{Cargo.toml,Cargo.lock,rust-toolchain.toml}`, `.github/workflows/{security-and-ci,publish-rust-backend}.yml`, all eight `rust/crates/pizzora-*` directories, and `.opencode/agents/`. Result: 27/27 EXISTS, 0 MISSING.
- **Canonical-command exactness against `.github/workflows/security-and-ci.yml`:** all five forms in `AGENTS.md:156-162` match exactly — `:167` fmt, `:171` workspace Clippy, `:175` workspace check, `:387` hermetic workspace test, `:450` live form with `--ignored --test-threads=1`. PASS.
- **Canonical-command exactness against `.github/workflows/publish-rust-backend.yml`:** manual-dispatch gate runs the same fmt/Clippy/hermetic-test forms (`:68-70`); runtime smoke validation enforces non-root `pizzora` user, `/api/v1/health/live`, `/api/v1/health/ready` with `pizzora-api` identity (`:219-273`). Consistent with `AGENTS.md:148` and `:164-166`. PASS.
- **Live-stage environment variables:** `PIZZORA_ENV=development`, `DATABASE_URL`, `TEST_POSTGRES_URL`, `REDIS_URL` in `AGENTS.md:182` match `.github/workflows/security-and-ci.yml:446-449` exactly. PASS.
- **Secret/credential/pane scan (case-insensitive) across both files:** matches only policy prose about protecting secrets/redaction (`AGENTS.md:13,182,187,208,209,256,257`; `CLAUDE.md:49`). No literal credentials, connection strings, private keys, database passwords, or pane/session IDs (no `w1:p*` matches). PASS.
- **Temporary-fact scan (branch names, HEAD hashes, provider/phase identifiers):** only `AGENTS.md:123`, which names historical branches/commit-subject conventions and explicitly states "these are examples, not authorization." No HEAD hashes, no provider-specific facts, no obsolete phase/status text in either file. PASS.
- **Git state (read-only):** `git status --short --branch` and `git rev-parse HEAD` — branch `rust-m4-auth...origin/rust-m4-auth [ahead 1]`, HEAD `57431b4d52c1596430992a7b7372a993a641490e`. Concurrent work observed (`docs/roadmap/tasks/M5-T05.md` modified; `docs/reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md` untracked) was preserved and is outside this assignment.

## 4. Non-blocking observations (no action required)

- **P3 (informational):** Required progress-report fields are condensed into a single sentence at `AGENTS.md:77`, while final-report fields are fully enumerated at `AGENTS.md:262` and `CLAUDE.md:100-111`. Coverage is adequate; no correction required.
- **P3 (informational):** Repository identity is expressed as the project name plus the `rust/` workspace root (`AGENTS.md:7`) without an absolute filesystem path — appropriate future-proofing; no correction required.
- **P3 (informational):** The extra subordinate level for role definitions (`AGENTS.md:30`) is additive and consistent; its position relative to the requested six levels should be made explicit during the P2 restructure.
- **P3 (informational):** Historical branch/subject examples at `AGENTS.md:123` are correctly framed as non-authoritative history; no correction required.

## 5. Checks not run and rationale

No builds, Cargo commands, tests, database access, or Git mutations were run: this is a documentation-only review of two governance files, application verification is not applicable, and the assignment prohibits them. Roadmap content was not re-diffed beyond reading the referenced documents in prior sessions; this review validated path existence, command exactness against the two current workflow files, environment-variable accuracy, and secret/temporary-fact scans, which are the checks the assignment requires.

## 6. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/AGENT_OPERATING_RULES_INDEPENDENT_REVIEW.md` only.
- **Files not modified:** `AGENTS.md`, `CLAUDE.md`, implementation, roadmap, `.opencode`, CI, Android schema, and all concurrent/untracked work.
- **Git:** no commits, pushes, staging, worktree, or other Git mutations. Branch/HEAD recorded in §3.
- **Remaining limitations:** this review covers the two governance documents against the stated contract and current repository facts; it does not re-verify roadmap historical content, execute runtime behavior, or review the concurrent M5-T05/acceptance work observed in the working tree.

## 7. Integration recommendation

Do not integrate yet. Resolve the single P2 by restructuring `AGENTS.md` §B into the requested six-level precedence (or recording an explicit owner clarification accepting the current five-level composition), then obtain independent re-review. All other contract items passed independent validation and need no further work for this finding.

## 8. Independent re-review — hierarchy correction

**Re-review verdict: ACCEPT**  
**Date:** 2026-12-15  
**Branch/HEAD:** `rust-m4-auth` at `57431b4d52c1596430992a7b7372a993a641490e`

The original P2 is resolved. No new P0/P1/P2/P3 finding was identified. The original REJECT record above is retained as history; this section is the current verdict.

### Correction verification

- **Exact six-level precedence:** PASS. `AGENTS.md:24` introduces the hierarchy as "six-level precedence exactly," and `:26-31` implements the requested order verbatim: (1) explicit current user/owner authorization and owner-accepted decisions; (2) approved architecture and owner decision records / accepted contracts; (3) repository-root `AGENTS.md`; (4) more-specific nested instruction files; (5) agent-specific instruction files such as `CLAUDE.md`; (6) task assignment and implementation details. Each requested level is distinct and correctly ordered.
- **Explicit role-definition placement:** PASS. `AGENTS.md:29` places explicitly selected role definitions, including `.opencode/agents/` files, at level 4 as nested instruction files, retaining the historical-text caveat (historical phase names/branches/paths/pane references/provider choices/status text are not current facts). This also resolves the prior P3 observation about positioning the role level relative to the six levels.
- **Non-override language:** PASS. `AGENTS.md:33` states lower levels may narrow scope or add safety constraints but may not violate or relax higher levels — especially explicit owner restrictions and the independent-review, security, evidence, and preservation rules. `AGENTS.md:31` additionally states the current scoped assignment can narrow but cannot override levels 1–5. `AGENTS.md:26` retains "recommendations, plans awaiting acceptance, and agent proposals are not authorization."
- **Factual-evidence separation and conflict handling retained:** PASS. `AGENTS.md:35` keeps factual evidence (current source/config/Git/command output) outranking historical reports for questions of fact while owner authorization governs permission; `:37` retains the stop/preserve/report conflict rule without inference.
- **No contradiction with `CLAUDE.md`:** PASS. `CLAUDE.md:3` requires following root `AGENTS.md` first (consistent with level 3), and `CLAUDE.md:5` defers to `AGENTS.md`/owner-assignment restrictions (consistent with level 1 owner authorization and voluntary self-narrowing at level 5). The re-read `CLAUDE.md` is byte-identical to the version reviewed in §2 (112 lines unchanged).
- **No contradiction with other `AGENTS.md` sections:** PASS. Roadmap task records at level 6 govern task IDs/status/dependencies/scope/acceptance criteria as allocated by `docs/roadmap/README.md` (`:31`), consistent with §K's documentation-truth rules (`:231-232`) because questions of fact remain separated from instruction precedence at `:35`. Sections A and C–M are otherwise unchanged (verified by full re-read; the file grew from 265 to 268 lines, entirely within §B).
- **No accidental changes:** PASS. Complete re-read of `AGENTS.md` (lines 1-268) matched the originally reviewed content outside §B; complete re-read of `CLAUDE.md` (lines 1-112) matched the originally reviewed content exactly.

### Exact validation commands and results

Read-only validation from `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `57431b4d52c1596430992a7b7372a993a641490e`:

- `wc -l AGENTS.md CLAUDE.md` — `268 AGENTS.md`, `112 CLAUDE.md` (matches the corrected structure and the unchanged supplement).
- `git diff --no-index --check /dev/null AGENTS.md` — exit 1 (differences expected for a new file vs `/dev/null`); zero whitespace diagnostic lines printed, confirming no trailing-whitespace or mixed-indentation defects.
- Referenced-path existence loop for the five paths cited by §B and the supplement — `CLAUDE.md`, `.opencode/agents`, `docs/roadmap/README.md`, `docs/roadmap/TASK_INDEX.md`, `docs/roadmap/NEXT_TASK.md`: 5/5 EXISTS, 0 MISSING.
- Strict secret/URI/pane scan (`postgres(ql)?://`, `pizzora_it_local`, `BEGIN ... PRIVATE KEY`, `w1:p[0-9VT]`) across both files — zero matches. Broad case-insensitive policy-word scan matched only governance prose about protecting secrets/redaction (`AGENTS.md` 7 lines; `CLAUDE.md:49`); no literal credentials, connection strings, private keys, or pane/session IDs.
- `git status --short --branch` and `git rev-parse HEAD` — branch `rust-m4-auth...origin/rust-m4-auth [ahead 1]`, HEAD `57431b4d52c1596430992a7b7372a993a641490e`. Concurrent roadmap work (`docs/roadmap/NEXT_TASK.md`, `PROJECT_STATUS.md`, `TASK_INDEX.md`, `milestones/M5.md`, `tasks/M5-T05.md`, `tasks/M5-T06.md` modified; `docs/reviews/M5_CPN05_SLOT04_ACCEPTANCE_AND_VERIFICATION.md` untracked) was preserved and is outside this assignment.

### Checks not rerun and rationale

No builds, Cargo commands, tests, database access, or Git mutations were run: this is a documentation-only re-review of a governance-file correction, application verification is not applicable, and the assignment prohibits them. The original review's full 22-path existence sweep, canonical-command exactness against both workflow files, environment-variable accuracy, and toolchain-separation checks were not rerun because sections A and C–M and both workflow files are unchanged; that validation stands for the unchanged content. Only the §B-referenced paths were re-verified for this correction.

### Files, limitations, and integration recommendation

This re-review changed only `docs/reviews/AGENT_OPERATING_RULES_INDEPENDENT_REVIEW.md` by appending this section. No implementation, governance file, roadmap, `.opencode`, CI, Android/client, Git index, branch, commit, or push operation was performed.

Remaining limitations are unchanged from §6: this review covers the two governance documents against the stated contract and current repository facts; it does not re-verify roadmap historical content, execute runtime behavior, or review the concurrent M5/CPN acceptance work observed in the working tree.

**Integration recommendation:** Proceed with orchestrator-owned final verification and integration of `AGENTS.md` (with the corrected six-level §B) and `CLAUDE.md`, together with this review record. No further correction or re-review is required for the original P2.
