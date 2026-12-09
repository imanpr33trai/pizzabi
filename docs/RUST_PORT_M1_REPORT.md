# PIZZORA — M1 Report: Rust Port Conflict Resolution, Architecture Reconciliation & Decision Closure

| Field | Value |
|---|---|
| Phase | **M1 — architecture reconciliation and decision closure (no implementation)** |
| Date | 2026-12-02 |
| Initial state | Branch `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a` (unchanged through M1; tree `4cf827e894fdebea2ef9be9bfa7b604679ca7419`) |
| Inputs | M0 baseline `docs/RUST_PORT_BASELINE.md`; roadmap `docs/RUST_BACKEND_PORT_ROADMAP.html`; tracked accepted records `docs/PHASE8_BACKEND_CONTRACT.md`, `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md`, `docs/PHASE9_*`; untracked owner/UD records; full source re-inspection |
| **M1 verdict** | **COMPLETE WITH BLOCKERS** (all identifiable conflicts resolved or escalated; owner-gated decisions remain open) |
| M2 readiness | **BLOCKED** — explicit conditions in §6 |
| Production authorization | None granted; none exercised |

> No backend, migration, Android, auth, payment, CI, or deployment source was modified in M1. Nothing was committed or pushed. All 15 pre-existing untracked paths remain untouched (`git status` verified before and after).

---

## 1. Initial state (verified at M1 start)

- Git: branch `ui-ux-changes`, HEAD `9e440ec…`, upstream `+0 -0`, 15 pre-existing untracked entries, zero tracked modifications.
- M0 findings re-validated against the live tree (not trusted blindly): 103-handler path parity; 7 contract mismatches; migration lineage collision; Better Auth absence; mixed-worker email hazard; UniFFI defects; Room v3/v4 mismatch; Railway/rollback gaps. All re-confirmed; M0's smoke-script claims re-verified directly (`infra/scripts/verify-production-cutover.sh:83,120-134` still expects camelCase tokens and a top-level `code`/`message` envelope).
- New evidence located during M1 (not surfaced as binding in M0): the **tracked** `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` is the signed Phase 8 record that pins the accepted migration lineage (`0001`–`0011`, 51 tables, §4.1–§4.2), the camelCase name-matching reorder contract (§6.3), the feature-flag contract (§6.4), and the required UniFFI export contract (§7). This record **decides** several items M0 had left open.

## 2. Conflict register

Classification per the M1 mandate. Nothing here is manufactured; every row cites repository evidence. Full resolutions are normative in `docs/RUST_PORT_ARCHITECTURE.md`; affected-file lists show what M1 actually touched (documentation only).

| ID | Class | Existing decision / behavior (preserved) | Conflicting Rust-port proposal | Evidence | Resolution | Affected files (M1 edits) | Verification |
|---|---|---|---|---|---|---|---|
| C-01 | Direct contradiction · Database/migration divergence | Accepted migration lineage **SQLx `0001`–`0011`**, 51 tables (signed Phase 8 record §4.1–§4.2; enforced by `migrator.rs:918-926`) | Nightly-branch `0004_custom_pizza_builder.sql` claims version 4 with different bytes/schema family; merge would collide (`git merge-tree` conflicts in `migrator.rs`, `dto.rs`, Android files) | `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md:84-99`; `git ls-tree origin/nightly rust/crates/pizzora-db/migrations/`; M0 §10.2 | **Preserve** accepted lineage; nightly lineage recorded as unapproved competing proposal; no merge/rename/execution; owner must confirm (UD-05) | `RUST_PORT_ARCHITECTURE.md` §6.2; baseline §23; roadmap B-02/M2 tasks | `grep` of accepted record; migrator assertion; merge-tree dry-run unchanged |
| C-02 | Database/migration divergence · Documentation-only | Accepted sequence is immutable `0001`–`0011` (checksum-pinned contract) | Untracked `UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` (V12–V19 reissue) and `MIGRATION_REDESIGN_AND_VERIFICATION_REPORT.md` (0020–0027) would renumber the accepted sequence | Untracked docs (never commit-backed); accepted record §4.2 | **Preserve** accepted sequence; renumbering proposals classified **not adopted**; adopting either requires a written owner amendment of the accepted contract | Architecture §6.2/§6.4; baseline §23 | File absence verified (`0012+` do not exist); accepted-record citation |
| C-03 | Authentication divergence | Implemented custom HS256-JWT/Argon2id authority on both backends and Android | Plan-level D9-11 "Better Auth mandatory, no competing custom authority" read as an automatic replacement | `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md:54,85,339-364`; zero Better Auth references in repo (verified); UD-09 `BLOCKED` | **Preserve** custom authority; Better Auth becomes strictly owner-gated (Path A/B under UD-09); no parallel authority; roadmap M4-T01 re-worded decision-gated | Roadmap M4-T01; Architecture §7.2; baseline §23 | Repo-wide grep (no Better Auth); UD-09 tag unchanged |
| C-04 | API contract divergence | Reorder: **name-matching fallback with warnings**, camelCase, never silently substituted, no cart mutation | Rust `reorder` maps malformed legacy IDs to nil UUID ⇒ "unavailable", and silently diverges from the accepted fallback | `PHASE8_BACKEND_CONTRACT.md:99`; `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.3; Ktor `OrderService.kt:885-935`; Rust `pizzora-db/src/orders.rs:316-318` | **Preserve** accepted contract; Rust gap recorded as a required (unauthorized-in-M1) change; roadmap B-16/M1 blocker updated | Architecture §5.4 row 5; baseline §23; roadmap M1 blockers/B-16 | Side-by-side source read (Ktor vs Rust) |
| C-05 | API contract divergence | `AdjustInventoryRequest.reason` defaults to `MANUAL_ADJUST` on the wire | Rust requires an explicit `reason` and rejects omission (`MALFORMED_REQUEST`) | `shared/contracts/.../InventoryDto.kt:42`; Rust `pizzora-db/src/inventory.rs:106,378-386` | **Preserve** Kotlin wire behavior; Rust must default omitted reason; recorded for a later implementation phase | Architecture §5.4 row 4; baseline §23 | Source citation both sides |
| C-06 | Payment behavior divergence | `PAYMENT_AMOUNT_MISMATCH` audit row written before rejection (Ktor) | Rust capture path warns + rejects with no audit row | Ktor `PaymentService.kt:479-485`; Rust `capture.rs:115-128` | **Preserve** Ktor behavior as reference; Rust parity fix recorded for M6 | Architecture §8; baseline §23; roadmap unchanged (B-06 covers) | Source citation both sides |
| C-07 | API contract divergence · Worker | Email sent **synchronously** inside auth requests via `EmailDeliveryProvider` | Rust sealed-outbox + async worker email lane (different failure/timing semantics) | Ktor `EmailDeliveryProvider.kt:15-79`, `AuthService.kt:97,178,502`; Rust `pizzora-auth` outbox path | **Preserve** sync behavior as compatibility reference; queued email allowed only as owner-approved intentional change (OD-15); response-code parity required meanwhile | Architecture §7.4; baseline §23 | Call-site inspection |
| C-08 | Worker responsibility divergence | Rust workers filter all 3 internal commands | Ktor `RealtimeEventMapper` filters only 2 (missing `EMAIL_DELIVERY_REQUESTED`) ⇒ mixed workers mark email rows dispatched without SMTP | `RealtimeEventMapper.kt:21-24`; `pizzora-workers/src/lib.rs:84-85`, `broadcast.rs:74-75` | **Preserve** Rust filter; binding coexistence rule: one worker family per DB; Ktor never consumes Rust outbox; worker-inclusive rollback required | Architecture §9.3; baseline §23 | Filter-set source read both sides |
| C-09 | Android integration divergence | Committed Room **v3** schema is the record | Untracked v4 schema export implies v4 is current | `PizzoraDatabase.kt:18` vs untracked `app/schemas/…/4.json` | **Preserve** v3; v4 export is working-tree evidence pending UD-07; no schema change | Architecture §10; baseline §23 | File/version read both |
| C-10 | Android integration divergence | Accepted UniFFI contract requires correct FFI records (§7) and Kotlin fallback is the active Android path | Price-keyed half-and-half validation + `format!("{:?}")` issue codes violate the contract; exports unconsumed by `UniffiRustDomainBridge` | `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §7, §5.3; Rust `lib.rs:432-434,883-901,1045`; bridge source | **Preserve** Android Kotlin-fallback behavior; FFI fixes + provenance + bridge consumption are preconditions (M3/M9); no silent parity claim | Architecture §10; baseline §23 | Source read + bridge grep |
| C-11 | Deployment/operational divergence | Production project `bubbly-peace` is protected; applied production migration history unattested | Rust IaC declares pre-deploy `--migrate-only` against that production project as if appliable | `.railway/railway.ts:1-17`; UD-06 record; M0 §14 | **Preserve** production as-is; IaC remains desired-state documentation; staging-first rule; Railway Ktor rollback lacks worker (must be fixed before any drill) | Architecture §11/§13; baseline §23 | IaC source read; no apply performed |
| C-12 | Documentation-only inconsistency | Current scope = `ui-ux-changes` lineage (no nightly builder routes) | Earlier roadmap text referenced builder routes (`pizza-builder/quote`, size-rules, cheeses/sauces) as if present at HEAD | Nightly-only `git ls-tree`; router inspection | **Revise** wording to lineage-conditional scope (completed in M0/M1 roadmap updates) | Roadmap M2/M3 wording (already corrected) | Route + tree inspection |
| C-13 | Documentation-only inconsistency | Accepted §6.3 fixes reorder wire names (camelCase) and fallback | Former UD-12 "wire-name normalization" ambiguity implied an open choice | `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §6.3 | **Preserve** accepted contract; UD-12 downgraded to "confirmation of accepted contract (owner may override)" | Architecture §5.2/§14; baseline §23 | Citation of accepted record |

### Non-conflicts verified (recorded to prevent manufactured findings)

- **`runnerctl` separation:** zero references anywhere in the repository — constraint trivially satisfied; nothing to change.
- **Feature flags:** Ktor and Rust both implement accepted §6.4 (`PIZZORA_FEATURE_*`, default-enabled) — no divergence; roadmap wording updated to drop "flag contract undecided" framing.
- **UI/UX plan:** `docs/design/custom-pizza-builder-ui-ux-plan.md` is design-only and depends solely on preserved contracts; preserved verbatim; no backend redesign implied.
- **Ktor retirement plan (tracked `PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md`):** consistent with UD-08 (retirement only after staging proof + separate approval); left untouched.

## 3. Changes made (documentation only)

| File | Change |
|---|---|
| `docs/RUST_PORT_ARCHITECTURE.md` | **Created** — single authoritative target architecture (14 sections): boundaries, preserved responsibilities, crate map, compatibility contracts with the 7 divergence dispositions, accepted migration lineage + hard rules, auth boundary, payments, workers/coexistence, Android/UniFFI, deployment, observability, rollback, unresolved decisions + M2 entry. |
| `docs/RUST_PORT_M1_REPORT.md` | **Created** — this report (initial state, register, changes, decisions, M2 readiness). |
| `docs/RUST_PORT_BASELINE.md` | **Updated in place** — M1 banner added after the header; new **§23 conflict register** appended (register + resolutions + non-conflicts + M2 entry pointer). All M0 sections retained unaltered as historical evidence. |
| `docs/RUST_BACKEND_PORT_ROADMAP.html` | **Updated in place** — M1 milestone/tasks/blockers reconciled (details in §4); identifiers M0–M12 and M0/M2+ task IDs kept stable; three new M1 tasks appended (`M1-T09…T11`); obsolete proposal wording removed; evidence entry added. |

Not changed: any backend/Android/Rust source, migrations, `.railway/*`, `infra/*`, workflows, or any pre-existing untracked file.

## 4. Decisions

### 4.1 Resolved in M1 (evidence-supported only — no owner approval invented)

| Decision | Resolution | Basis |
|---|---|---|
| Authoritative migration lineage (repository level) | Accepted **`0001`–`0011` UI lineage**; competing lineages/renumberings = not adopted without written owner amendment | Signed Phase 8 record §4.1–§4.2 + migrator assertions (C-01, C-02) |
| Reorder wire names & fallback (UD-12) | **Resolved by prior accepted contract**: camelCase, name-matching fallback, warnings, no cart mutation | Accepted §6.3 (C-04, C-13) |
| Feature-flag contract | Confirmed per accepted §6.4; not a divergence | Ktor/Rust source match (non-conflict) |
| Rust crate responsibility map | Accepted 8-crate structure retained; responsibility/no-ownership table fixed | Architecture §4 |
| Worker coexistence rule | One worker family per DB; Ktor never consumes Rust email commands | C-07/C-08 source evidence |
| Roadmap scope wording | Builder/nightly references made lineage-conditional | C-12 |

### 4.2 Deliberately NOT resolved (owner-gated; remain visible blockers)

| Decision | Status | Blocks |
|---|---|---|
| UD-05 owner **confirmation** of accepted lineage (or written amendment) | OPEN — evidence now prepared | M2 |
| UD-06 applied-history attestation for shared environments | OPEN — BLOCKED on owner/DBA evidence | M2, M11 |
| UD-09 Better Auth Path A/B | OPEN — BLOCKED | M4, M12 |
| UD-01/02/03/04 (builder/pricing precedence) | OPEN — entangled with lineage confirmation | M3 |
| UD-07 Room v3/v4 policy | OPEN | M9 |
| UD-08 Ktor retirement timing | OPEN — BLOCKED | M12 |
| UD-10/UD-11 quote identity & cart versioning | OPEN | M5 |
| UD-13 protected-data disposition / cutover / retirement | OPEN — BLOCKED | M11, M12 |
| OD-15 queued-email mode & retention | OPEN | M7 |
| B-01…B-14 blockers | Unchanged; B-02/B-06/B-16 descriptions updated to reconciled facts | per roadmap |

## 5. Roadmap reconciliation details

- `roadmapVersion` → `2026-12-02-m1-reconciliation`; hero chip now shows M0 **and** M1 review states.
- **M1 milestone** `NOT_STARTED → READY_FOR_REVIEW`: tasks T01 (route matrix), T02 (compatibility contracts), T04 (auth boundaries), T05 (Android requirements) → `READY_FOR_REVIEW` (evidence: architecture doc §4–§10 + baseline §23); T03 (OpenAPI expansion) stays `NOT_STARTED` — honestly not done; T06/T07/T08 stay `BLOCKED` (owner-gated; T07 description now "confirm accepted lineage + UD-06").
- **Added** `M1-T09` (architecture doc), `M1-T10` (conflict register), `M1-T11` (M1 report) — `READY_FOR_REVIEW`; all existing task IDs unchanged.
- **B-02** reframed: accepted lineage vs colliding proposals; **B-16** reframed: reorder is implemented but violates the accepted fallback contract; **M4-T01** re-worded decision-gated; **postgres architecture node** and **M2-T02/T03** updated to accepted-lineage facts; **EVIDENCE[M1]** → `READY_FOR_REVIEW` with created-document items.
- No milestone/task deletion; no status set to `COMPLETE` anywhere (nothing owner-approved yet).

## 6. M2 readiness assessment

**M2 (Database and migration foundation) is BLOCKED** until all of the following are satisfied — these are the exact conditions to start M2:

1. **UD-05 confirmation:** owner confirms in writing that the accepted lineage SQLx `0001`–`0011` (per `PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` §4.2) is the migration lineage of record — or supplies an explicit written amendment (which must also amend the accepted contract).
2. **UD-06 attestation:** owner/DBA provides the read-only applied-history report for every non-local environment (Railway staging, production `bubbly-peace`, backups/restored copies), using `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` — or an explicit "no shared applied history" statement.
3. **Authorized isolated PostgreSQL 18.6** instance with credentials supplied through an approved channel, expressly permitted for migration verification (fresh-bootstrap + Flyway-adoption profiles + rollback/reapply). Never staging/production secrets.
4. **Divergence disposition plan** for the 7 API mismatches accepted by the owner (fix order + verification method) — planning artifact only; no code changes in M2 entry.
5. Owner accepts the M1 deliverables (this report, architecture doc, baseline §23, roadmap update).

Upon approval of 1–3, M2 may begin with: immutable-checksum re-verification, advisory-lock concurrency tests, fresh/adoption/tamper/recovery runs, and the invariant inventory — all in the isolated instance only.

## 7. Verification evidence (M1)

- Git: HEAD/tree unchanged through M1 (`9e440ec…` / `4cf827e8…`); `git status` shows the same 15 pre-existing untracked entries plus only the 4 port documents (19 untracked lines total); zero tracked modifications; nothing staged/committed/pushed.
- Cross-references: every document cited in the register/architecture exists at HEAD (checked by path); baseline section links (§7/§18/§20/§23) verified by heading scan.
- Roadmap: HTML tag balance clean, no duplicate IDs, exactly one `<style>` + one `<script>`, no external references; JavaScript parses cleanly (esprima); 13 milestones, 116 unique task IDs; dependencies M0→M1→{M2,M3,M4}, M3→M5, M5→M6, {M1,M6}→M7, {M1,M5,M6,M7}→M8, {…}→M9, {M8,M9}→M10, predecessors→M11, M11→M12 all intact; **zero `COMPLETE` statuses**; M1 tasks only `READY_FOR_REVIEW`/`NOT_STARTED`/`BLOCKED`.
- No obsolete proposal remains active: nightly/V12–V19/0020–0027 appear only as explicitly non-adopted alternatives.
- Browser runtime testing: **unavailable** in this environment (no browser/Node) — interaction/localStorage/console checks remain honestly UNVERIFIED, as recorded in the roadmap's B-18.
- Read-only checks re-run: runnerctl grep (none), migration file inventory (`0001`–`0011` only), route inventories unchanged.

**M1 final verdict: COMPLETE WITH BLOCKERS — ready for owner review; M2 NOT started.**