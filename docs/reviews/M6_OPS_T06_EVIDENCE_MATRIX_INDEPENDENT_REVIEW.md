# M6-OPS-T06 Residual Operational Evidence Matrix — Independent Review

**Verdict: REJECT**  
**Date:** 2026-12-16  
**Branch:** `rust-m4-auth`  
**HEAD:** `5329bec7fa9baab42f89039465286118cd9e3edb` (ahead 7; `5329bec` is the docs-only M6-OPS registration integration)  
**Scope:** Complete independent review of `docs/reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md` against `docs/roadmap/tasks/M6-OPS-T06.md` and current `AGENTS.md` rules.

The matrix's structure, scope discipline, and the overwhelming majority of its citations are accurate. One P2 citation-accuracy finding in row EV-016 requires correction before the matrix can serve as a T08 gate input; one P3 precision observation in EV-009 should be corrected in the same documentation-only pass.

## 1. Finding requiring correction

### P2 — EV-016 claims amount-mismatch rejection is unproven, but the cited suite executes and asserts exactly that

**References:** matrix row `M6OPS-EV-016` (`docs/reviews/M6_OPS_T06_RESIDUAL_OPERATIONAL_EVIDENCE_MATRIX.md:44`); `rust/crates/pizzora-payments/tests/pg18_capture_webhook_reconciliation.rs:121-154`.

The EV-016 row classifies "Payment amount-mismatch detection/audit assertions" as **GAP** with evidence "No reviewed record asserts an explicit gateway-vs-order amount-mismatch audit trail" and — critically — "What is not proven: **Explicit amount-mismatch rejection/audit assertions**."

The cited payments suite directly contradicts the rejection half: `pg18_capture_webhook_reconciliation.rs` constructs a webhook whose `amount` is `order1.total_paise - 100` (`:124-141`), asserts the call fails (`.expect_err("amount mismatch rejected")`, `:148`), and asserts the specific error code `PaymentError::Conflict { code: "PAYMENT_AMOUNT_MISMATCH" }` (`:150-154`). This suite is part of the `891748b` final live matrix ("capture/webhook 1"). Amount-mismatch **detection/rejection** is therefore executed, reviewed evidence — not a gap.

What remains genuinely unasserted is the **audit-trail** dimension: the suite contains **zero `audit_log` assertions** (grep for `audit_log` = no matches); audit contexts are constructed as fixtures and a comment (`:61`) mentions an audit, but no executed assertion covers an audit row for either the signature or the mismatch path.

**Required correction (documentation-only):** Narrow EV-016 to the audit-trail assertion depth — e.g., claim "amount-mismatch audit-trail assertions," classification GAP with "what is proven" citing the executed `PAYMENT_AMOUNT_MISMATCH` rejection (suite lines above, within the `891748b` matrix), and "what is not proven" limited to audit-row assertions for the mismatch path. Alternatively, split into an EVIDENCE PRESENT detection/rejection row plus a GAP audit-depth row. Update the §3 gap-cluster wording ("amount-mismatch audit depth") consistently. Do not change any other row's classification as part of this correction.

**Re-review status:** PENDING. Independent re-review must verify the corrected row(s) against the suite content; no runtime work is needed.

### P3 — EV-009 citation precision (correct in the same pass)

**Reference:** matrix row `M6OPS-EV-009` (`:37`); suite `:61-80`.

EV-009 states "invalid checkout signature fails with `PAYMENT_SIGNATURE_INVALID` audit." Two imprecisions: (a) the executed assertion is `PaymentError::Unauthorized { code: "INVALID_PAYMENT_SIGNATURE" }` (`:77-80`) — the string `PAYMENT_SIGNATURE_INVALID` appears only in a suite comment (`:61`), not in the asserted code; (b) "audit" overstates — no `audit_log` row is asserted anywhere in the suite (grep = no matches). The substantive claim (signature validation executed and asserted) is true. Recommended correction alongside the P2: cite the asserted code `INVALID_PAYMENT_SIGNATURE`, and describe the audit aspect as unasserted (consistent with the narrowed EV-016). This also fixes EV-016's "adjacent evidence: `PAYMENT_SIGNATURE_INVALID` audit (M6OPS-EV-009)" cross-reference.

No P0/P1 findings. No other P2/P3 findings.

## 2. Verified matrix integrity

- **32 unique sequential rows** `M6OPS-EV-001..032` (grep count = 32; unique-ID count = 32).
- **Classification counts:** 20 EVIDENCE PRESENT, 9 GAP, 3 EXCLUDED — exactly as required (the grep's fourth `**EXCLUDED**` match is the classification-legend row at `:23`, not a matrix row).
- **Row integrity:** every row carries all eight required columns — claim, area/related tasks, classification, evidence record(s)/HEAD(s), what is proven, what is not proven, next gate. GAP rows use "—" in the evidence column appropriately while still providing proven/not-proven/next-gate context.

## 3. Citation accuracy verification

- **All 20 cited review records exist** (19 under `docs/reviews/`; `RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md` correctly referenced via `../` to `docs/`, where it exists).
- **All 16 cited suite files exist**, including `pg18_m48_database_integrity.rs` and `pg18_m49_cross_cutting.rs` (EV-002).
- **Historical counts verified against the reviewed records:** hermetic 160/0/135 and serial live 118/0 at `891748b` (EV-001 — matches the consolidation record and my prior ACCEPT review); 97/0 at `4e29d7f2…` (EV-005); UD-10 10/0 at `127ca1b` (EV-023); UD-11 11/0 at `47633642` (EV-022); workers 4/0 (EV-020); bounded CPN-05/SLOT-04 at `57431b4` (EV-017/018/021); per-suite counts (checkout snapshots 4, Phase 8 reorder 6, idempotency residue 3, quote/checkout consistency 3, zero-total 6, coupons 4, delivery 5, inventory race 3, capture/webhook 1, retry 1) all match the final-matrix suite table. Every count is presented as a historical citation; the header blockquote and §5 explicitly state no test was executed for this document.
- **GAP-row challenges (spot-checked against repository content):**
  - EV-011 (webhook replay-window/nonce): verified genuinely uncovered — the only "replay" match in payments tests is a checkout-idempotency comment (`pg18_retry_idempotency.rs:99`), not webhook replay semantics; the row's "adjacent idempotency covered by EV-012" note is accurate.
  - EV-014 (partial refunds): verified uncovered — no "partial" match in payments tests.
  - EV-024..026 (order version bump / `order_status_history` / `audit_log` on the expiry path): match the recorded not-asserted list in `T07_EXPIRY_WORKER_EVIDENCE_PATH.md` (verified in prior reviews).
  - EV-027/028 (contention/paging): match the recorded untested hardening dimensions.
  - EV-029 (fault injection/sweep-interval timing): consistent with the recorded untested `run_loop` dimensions.
  - **EV-016: challenged and found defective — see the P2 in §1.**
- **EVIDENCE PRESENT challenges:** the 20 rows cite records that, per my prior first-hand reviews of those exact records, executed the claimed scenarios at the cited HEADs; the two payment rows carrying specific in-suite assertions (EV-009/010) were spot-checked against the suite source (signature-rejection and tampered-webhook-rejection assertions exist at `:61-80` and `:103-119`).
- **EXCLUDED rows:** committed-COD gated on M6-OD-10 (`BLOCKED.md` COMMITTED-COD-COUPON-TREATMENT), Worker Phase 2 on D-02/M6-OD-11, broader M5 acceptance on M6-OD-01 — all match the current registers; no completed M5/M4 evidence is reopened or re-adjudicated (explicit in the citation rules and §5).

## 4. Risk/gate inputs, boundaries, and quality

- **Risk summary (§3) and T05/T08 inputs (§4):** the 9 GAP rows are correctly clustered (webhook/amount-mismatch depth; refund/reconciliation depth; Phase 2 assertion dimensions + worker hardening); §4 correctly instructs T08 to list EV-011, EV-014, EV-016, and EV-024..029 as open limitation rows and EV-030..032 as owner-gated exclusions. No production-readiness claim anywhere (§5 explicit non-claims). *Note: the §3 cluster wording and the §4 EV-016 listing must be updated consistently with the P2 correction.*
- **Boundaries:** `git status` shows exactly the one new matrix plus the preserved untracked Android schema — no roadmap edit, no test/source/schema change, no executed-test claim, no environment work. Non-claims are explicit (`:75-80`).
- **Quality:** no trailing whitespace; no fences (none needed); ends with a newline; 32 unique stable IDs; zero credentials/URIs/passwords/JWTs and no pane mappings (scan clean); all relative links resolve (including `../RUST_PORT_M4_9_FINAL_SECURITY_REPORT.md` and `../roadmap/…` paths); clear non-claims in the header blockquote and §5.

## 5. Validation commands and results (read-only)

From `/workspace/pizzabi` on branch `rust-m4-auth` at HEAD `5329bec7…`:

- `git status --short --branch`, `git rev-parse HEAD`, `git log -2` — baseline and single-new-file scope confirmed.
- Row/classification extraction: 32 rows; 20 EVIDENCE PRESENT / 9 GAP / 3 EXCLUDED (legend row excluded from the matrix count).
- Existence checks: 20/20 cited review records (with the M4.9 report at `docs/` via the matrix's correct `../` link); 16/16 cited suite files.
- Suite-content spot-checks: `PAYMENT_SIGNATURE_INVALID|signature` grep = 5 matches; suite lines `:61-80` (signature rejection, asserted code `INVALID_PAYMENT_SIGNATURE`), `:103-119` (tampered webhook), `:121-154` (`PAYMENT_AMOUNT_MISMATCH` rejection asserted); `audit_log` grep = zero matches; `replay|nonce` in payments tests = only the idempotency comment; `partial` = zero matches; `amount.?mismatch` = the asserted mismatch test.
- Hygiene: trailing-ws 0, fences 0, final newline present, 32 unique IDs, secret/pane scan clean, relative links 100% resolved.

## 6. Checks not run and rationale

No builds, Cargo commands, tests, database access, network/remote operations, or Git mutations were run: documentation-only review, application verification not applicable, assignment prohibits them. The cited historical counts were accepted from the reviewed records (cross-verified in my prior first-hand reviews of those records) and not re-executed. Suite-content spot-checks were static greps/reads, not test runs. Roadmap files outside the matrix were not re-diffed (none were modified — confirmed by `git status`).

## 7. Files, Git, and remaining limitations

- **Files created by this review:** `docs/reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md` only.
- **Files not modified:** the matrix under review, all roadmap records, production/test code, and the untracked Android schema.
- **Git:** no commits, pushes, staging, or other Git mutations; the matrix remains uncommitted working-tree state.
- **Remaining limitations:** this review validates citation accuracy by static spot-checks against the named records and suite sources; it does not re-execute any cited test or audit every one of the 20 EVIDENCE PRESENT rows against full record text — the 20 were verified against my prior first-hand reviews of those records plus targeted spot-checks, and the two payment rows with in-suite assertions were verified against suite source directly.

## 8. Integration recommendation

**REJECT pending one documentation-only correction.** Fix EV-016 per §1 (narrow to audit-trail depth, moving the executed `PAYMENT_AMOUNT_MISMATCH` rejection to "what is proven"), correct the EV-009 code-name/audit phrasing and its cross-reference in the same pass, update §3/§4 wording consistently, and obtain independent re-review of the corrected rows. All other rows, counts, citations, classifications, boundaries, and quality checks passed independent verification; no runtime work is needed for the correction or re-review.

## 9. Independent re-review — correction applied

**Re-review verdict: ACCEPT**  
**Date:** 2026-12-16  
**Branch/HEAD:** `rust-m4-auth` at `5329bec7fa9baab42f89039465286118cd9e3edb` (unchanged)

The original P2 and P3 findings are fully resolved. No new P0/P1/P2/P3 finding was identified. The original REJECT record in §1–§8 is retained as history; this section is the current verdict.

### Correction verification

- **EV-016 (original P2) — RESOLVED.** The row (`:44`) is now titled "Payment amount-mismatch **audit-trail assertion depth**" and cites `pg18_capture_webhook_reconciliation.rs:121-155`: the webhook constructed with `order1.total_paise - 100` is rejected as `PaymentError::Conflict` with code `PAYMENT_AMOUNT_MISMATCH` (within the `891748b` matrix). "What is proven" now correctly records the **executed** amount-mismatch rejection as a historical citation from the suite, and "what is not proven" is narrowed to exactly the remaining gap: "Only an `audit_log` row assertion for this mismatch path is unproven; this is an audit-trail depth gap, not a detection/rejection gap." This matches the suite content I verified independently (`:121-154`: amount = order total − 100, `.expect_err("amount mismatch rejected")` at `:148`, `PaymentError::Conflict { code: "PAYMENT_AMOUNT_MISMATCH" }` at `:150-154`).
- **EV-009 (original P3) — RESOLVED.** The row (`:37`) now cites the **asserted** code `INVALID_PAYMENT_SIGNATURE` (suite `:77-80`), and the string "PAYMENT_SIGNATURE_INVALID audit" appears **only inside an explicitly identified suite comment** — the row states the comment mentions that phrase "but no `audit_log` row is asserted in this suite." A direct grep for the phrase returns exactly one match (`:37`), all inside that comment context. No audit row is claimed anywhere (the suite contains zero `audit_log` assertions, verified in the original review).
- **EV-026 cross-reference (implementor's consistency fix) — RESOLVED.** The row (`:54`) now reads "payment-path signature rejection executed with code `INVALID_PAYMENT_SIGNATURE` (M6OPS-EV-009), without an `audit_log` row assertion," consistent with the corrected EV-009.
- **Residual-risk wording (§3) — RESOLVED.** Cluster (1) now reads "webhook replay-window and amount-mismatch **audit-trail depth**" (`:65`), no longer conflating detection/rejection with the audit gap.
- **T08 gate-input wording (§4) — RESOLVED.** EV-016 is now explicitly annotated "(an amount-mismatch **audit-trail assertion-depth** gap, not a detection/rejection gap)" (`:72`), so the gate correctly lists an audit-trail limitation, not a false detection/rejection limitation. EV-015's cross-reference to EV-016 (`:43`) remains valid.
- **Preservation — PASS.** A complete re-read of the corrected matrix (85 lines) compared against the originally reviewed content confirms only the intended rows changed (EV-009, EV-016, EV-026, plus the §3/§4 summary lines). All other 29 rows are unchanged in claim, area, classification, evidence/HEADs, proven/not-proven, and next gate; the header, citation rules, classification legend, §5 non-claims, and §6 sources list are unchanged. Row IDs remain 32 unique sequential `M6OPS-EV-001..032`; classifications remain exactly **20 EVIDENCE PRESENT / 9 GAP / 3 EXCLUDED** (the fourth `**EXCLUDED**` grep match is the legend row at `:23`, not a matrix row). Historical counts (160/0/135 and 118/0 at `891748b`, 97/0 at `4e29d7f2`, UD-10 10/0, UD-11 11/0, workers 4/0, CPN-05/SLOT-04 at `57431b4`) are unchanged and still presented as historical citations.

### Validation commands and results (read-only, from `/workspace/pizzabi`)

- `git status --short --branch` / `git rev-parse HEAD` — branch `rust-m4-auth`, HEAD `5329bec7…` unchanged; working tree contains only the corrected matrix and the preserved untracked Android schema plus this review record.
- Complete re-read of the corrected matrix (lines 1-85) and comparison against the originally reviewed content — only the intended rows changed.
- `grep -cE '^\| M6OPS-EV-0'` = 32 rows; classification extraction = 20 EVIDENCE PRESENT, 9 GAP, 3 EXCLUDED (legend row excluded); unique-ID count = 32.
- `grep -n 'PAYMENT_SIGNATURE_INVALID audit'` = exactly one match (`:37`), inside the explicitly identified suite comment — not an asserted code or claimed audit row.
- Hygiene: trailing whitespace = 0; final newline present; secret/pane scan = zero matches.
- Relative-link resolution across the corrected matrix: zero MISSING, zero EXTERNAL.
- Suite content was verified directly in the original review (`pg18_capture_webhook_reconciliation.rs:121-154`); no runtime work was needed to confirm the correction.

### Checks not run and why

No builds, Cargo commands, tests, database access, network/remote operations, or Git mutations were run: this is a documentation-only re-review of a citation correction, application verification is not applicable, and the assignment prohibits them. No re-execution of cited historical evidence was performed or required; the correction was validated by direct comparison of the corrected rows against the suite source verified in the original review.

### Files changed, remaining limitations, and integration recommendation

- **Files changed by this re-review:** only `docs/reviews/M6_OPS_T06_EVIDENCE_MATRIX_INDEPENDENT_REVIEW.md` (this section appended). The corrected matrix itself was edited by Implementor B; nothing else was changed by this reviewer. No commits, pushes, staging, worktree, or other Git mutations.
- **Remaining limitations:** this re-review validates the correction by full-document comparison against the originally reviewed matrix and the suite source verified earlier; it does not re-execute cited tests or re-read every cited record's complete text (unchanged since the original verification). The other 29 rows stand on the original review's verification, which is unchanged.
- **Integration recommendation:** **ACCEPT.** Proceed with orchestrator-owned commit and integration of the corrected matrix. The original P2 and P3 are fully resolved with all other classifications, row IDs, exclusions, and historical claims preserved; no further correction or re-review is required for this finding.
