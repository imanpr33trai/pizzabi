# M5-T08.2 — Exact-SHA Final Commerce Verification Plan

| Field | Value |
|---|---|
| Date | 2026-12-13 |
| Status | **PLAN APPROVED BY OWNER 2026-12-13. Prerequisite verification authorized; final matrix execution still requires a fresh exact-SHA grant after prerequisites pass.** |
| Planning HEAD | `c714d3cffe64c28da69248bb6ec0fa29fde7fada` (`rust-m4-auth`, synchronized with `origin/rust-m4-auth`) |
| Candidate execution SHA | `c714d3cffe64c28da69248bb6ec0fa29fde7fada` |
| Exact-SHA rule | Capture and record the actual HEAD immediately before execution. If any code/test change becomes necessary, stop, obtain disposition, integrate it, and re-baseline the plan; never attach results to a different SHA. |
| Environment | Loopback-only disposable PostgreSQL 18.7 per [NEXT_TASK.md](../roadmap/NEXT_TASK.md); fresh `pizzora_it_%` databases; serial `--test-threads=1`; exact-name cleanup to zero; never production/shared data. |
| Related task | [M5-T08.2](../roadmap/tasks/M5-T08.2.md), parent [M5-T08](../roadmap/tasks/M5-T08.md) |
| Scope boundary | Verification and evidence only. No feature fixes, UD proposals, schema/migration, route, deployment, client, or Android changes merely to make the matrix green. |

## 1. Purpose and exit rule

Execute the completed M5 commerce verification matrix at one exact SHA and publish a reconciled evidence bundle. The plan distinguishes:

1. **Accepted implementation evidence** already integrated through `9be12ad`.
2. **Documentation reconciliation** completed at `c714d3c`.
3. **Final exact-SHA execution** still to be authorized.
4. **M5 exit**, which remains blocked by UD-10/UD-11 and any unresolved acceptance rows.

M5 must not be declared complete merely because this matrix runs. Owner acceptance is separate.

## 2. Preconditions verified at planning HEAD

| Precondition | State |
|---|---|
| T08.1 baseline | `COMPLETED`; 48-route commerce inventory and deterministic fixture/harness present. |
| T01–T07 current-contract evidence | Accepted for T01/T02/T03 and T05/T06/T07 reviewed scopes; T04 QUOTE-01–03 accepted; only UD-10 remains for T04's QUOTE-04. |
| Q-1/Q-2/Q-3 | Completed and independently accepted: Q-3 `4eadf47`/`03865ff`; Q-1 `d83f2e6`/`3d2dcaa`; Q-2 `fb8e6b2`/`d1d1917`. |
| B-20.1/B-20.2 | Completed and independently accepted: B-20.2 `fc4c85d`/`91d11a`/`a119fcdc`; B-20.1 `f14f97b`/`4595c1a`. |
| D-01 zero-total | Completed and independently accepted: `b4a6a1a`/`6cae44d`. |
| Latest merged verification | Q-2 merge `9be12ad`: hermetic **155 passed / 0 failed / 109 ignored across 55 groups**; selected live **47 passed / 0 failed**; fmt/Clippy exit 0. |
| Lifecycle reconciliation | CPN-05 and SLOT-04 are **PARTIALLY SATISFIED**: accepted commit/failure/cancel evidence exists; expiry-release assertions are missing; committed-COD coupon cancellation treatment is a business-contract question. Worker Phase 2 remains unauthorized under D-02. |
| Known documentation gaps | Reconciled at `c714d3c`: M5 plan/decision-index status now reflects D-05 approval; M5-T04 checklists reflect accepted Q work; stale untracked-report claims corrected. |

## 3. UD-10 / UD-11 disposition for this plan

- **UD-10 remains `BLOCKED — OWNER DECISION REQUIRED`.** Option D is only a proposal. `M5-QUOTE-04` and any quote identity/TTL/binding/stale tests remain excluded.
- **UD-11 remains `BLOCKED — OWNER DECISION REQUIRED`.** Option B is only a proposal. Cart version/`If-Match`/mutation-response/undo tests remain excluded.
- T08.2 may record the current stateless quote and no-cart-version behavior as accepted temporary limitations, but must not claim those acceptance criteria as satisfied.

**Owner decision requested:** either approve UD-10/UD-11 scopes before the final matrix, or explicitly authorize T08.2 to execute with those rows recorded as blocked limitations. Do not infer approval from this plan.

**Owner disposition 2026-12-13:** approve the plan and the missing inventory/recipe verification tests; execute T08.2 with UD-10/UD-11 recorded as blocked rows; handle OpenAPI/DTO completeness by documentation-only expansion; keep CPN-05/SLOT-04 expiry assertions deferred under D-02.

## 4. Final execution commands

All commands run from `rust/` at the recorded exact SHA. Live suites run separately and serially with `--ignored --test-threads=1` and the authorized `DATABASE_URL`.

### 4.1 Exact-SHA capture

```bash
git rev-parse HEAD
git status --porcelain=v1 -uall
cargo --version && rustc --version
```

### 4.2 Static and hermetic gates

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-features --locked
```

Expected current baseline: **155 passed / 0 failed / 109 ignored across 55 groups**, exit 0, unless new authorized verification tests are added.

### 4.3 Focused hermetic commerce contracts

```bash
cargo test -p pizzora-api --test m5_catalog_contracts --all-features --locked
cargo test -p pizzora-api --test m5_coupons_contracts --all-features --locked
cargo test -p pizzora-api --test m5_delivery_contracts --all-features --locked
cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked
```

Expected: catalog 6/0, coupons 3/0, delivery 4/0, commerce 17/0.

### 4.4 Live commerce matrix

Run each suite separately and serially. Required suites and current test counts:

| Surface / scope | Suite | Current count |
|---|---|---:|
| Catalog public/owner/RBAC/cache | `pg18_m5_catalog` | 5 |
| Cart ownership/replace-clear | `pg18_m5_cart_core` | 2 |
| Cart persistence/concurrency | `pg18_m5_cart_persistence_concurrency` | 2 |
| Validation/read-only and hard/soft matrix | `pg18_m5_cart_validation` | 3 |
| Modifier persistence/legacy/flags | `pg18_m5_validation_persistence_flags` | 2 + four dedicated VAL-04 processes |
| Coupons CPN-01–04 | `pg18_m5_coupons` | 4 |
| Delivery zone/slot | `pg18_m5_delivery` | 5 |
| Quote core | `pg18_m5_quote_core` | 2 |
| Quote/checkout consistency | `pg18_m5_quote_checkout_consistency` | 3 |
| Checkout idempotency/residue | `pg18_m5_checkout_idempotency_residue` | 3 |
| Checkout inventory race | `pg18_m5_checkout_inventory_race` | 3 |
| Checkout lifecycle | `pg18_m5_checkout_lifecycle` | 2 |
| Checkout validation/snapshots | `pg18_m5_checkout_validation_snapshots` | 4 |
| Workers expiry Phase 1 regression | `pg18_workers` | 4 |
| Phase 8 modifier persistence/reorder | `pg18_phase8_reorder` | 6 |
| Q-1 delivery minimum | `pg18_m5_q1_delivery_minimum` | 3 |
| Q-2 empty quote | `pg18_m5_q2_empty_cart` | 1 |
| Q-3 unavailable contract | `pg18_m5_q3_unavailable_contract` | 3 |
| B-20.1 half-and-half | `pg18_m5_b201_half_and_half` | 4 |
| B-20.2 inactive modifiers | `pg18_m5_b202_inactive_modifiers` | 2 |
| D-01 zero-total | `pg18_m5_zero_total` | 6 |

Current known total from these suites, including four dedicated VAL-04 executions: **68 live assertions across the commerce-focused matrix**. The plan requires every listed suite to pass; no selective subset may be represented as the full matrix.

### 4.5 Cross-cutting regression evidence

At the same exact SHA, rerun the applicable cross-cutting suites previously used in accepted verifications where their outputs affect commerce claims:

- `pg18_http_contracts` (17 ignored) for HTTP/error/auth contract regressions.
- Existing payments/retry/webhook suites if their output is cited in checkout/payment evidence.
- No M4 suite result may be relabelled as M5 commerce evidence.

## 5. Complete 48-route acceptance matrix

All route IDs come from `rust/crates/pizzora-api/tests/common/m5/contract.rs::COMMERCE_ROUTES`. Status below is planning-time evidence, not a claim that T08.2 has executed.

| Route ID(s) | Surface | Existing accepted/live coverage source | T08.2 action |
|---|---|---|---|
| M5-CAT-001/002 | Public catalog | `pg18_m5_catalog` public menu/active-only tests; DTO/OpenAPI fixtures | Re-run at exact SHA. |
| M5-CAT-003–006 | Category owner CRUD | `pg18_m5_catalog` owner CRUD/conflicts/RBAC/cache | Re-run at exact SHA. |
| M5-CAT-007–010 | Product owner CRUD | `pg18_m5_catalog` owner CRUD/conflicts/RBAC/cache | Re-run at exact SHA. |
| M5-CAT-011–012 | Variant create/update | Catalog/fixtures plus quote/cart modifier suites | Re-run at exact SHA. |
| M5-CAT-013–015 | Product image presign/confirm/delete | Historical `pg18_http_contracts` image/disabled-storage coverage | Re-run applicable suites; explicitly map each image route ID. |
| M5-CAT-016–018 | Crust owner list/create/update | Catalog owner CRUD and fixtures | Re-run at exact SHA; add explicit per-route mapping if the report cannot trace all three. |
| M5-CAT-019–021 | Topping owner list/create/update | Catalog owner CRUD and fixtures; B-20 suites use toppings | Re-run at exact SHA. |
| M5-CART-001/002 | Customer cart GET/PUT | `pg18_m5_cart_core`, persistence/concurrency | Re-run at exact SHA. |
| M5-VAL-001 | Cart validate | `pg18_m5_cart_validation`, Q-2 validation regression | Re-run at exact SHA. |
| M5-CPN-001–004 | Coupon available/owner CRUD/races | `pg18_m5_coupons` CPN-01–04 | Re-run at exact SHA. |
| M5-CPN-005 | Coupon delete | `pg18_m5_coupons` CPN-03 delete-unused/soft-deactivate | Re-run at exact SHA. |
| M5-QUOTE-001 | Pricing quote | Quote core/consistency/Q-1/Q-2/Q-3 | Re-run at exact SHA. |
| M5-CHK-001 | Checkout | Checkout idempotency/race/lifecycle/snapshots/D-01 | Re-run at exact SHA. |
| M5-ZONE-001–005 | Public/owner delivery zones | `pg18_m5_delivery` ZONE-01 plus owner zone routes; Q-1 minimum | Re-run at exact SHA; map each route ID explicitly. |
| M5-SLOT-001–005 | Public/owner slots | `pg18_m5_delivery` SLOT-01–04 | Re-run at exact SHA; map each route ID explicitly. |
| M5-CHK-S01–S07 | Owner inventory and recipes | Fixture exercises inventory POST and recipe PUT; checkout proves consumption, but no dedicated GET/PATCH/adjust/ledger/GET-recipes assertions exist | **Newly required focused tests before final matrix:** explicit owner inventory list/create/update/adjust/ledger and recipe list/put coverage, including permission and residue assertions. |
| UD-10-dependent quote identity | Quote | Excluded | Record `BLOCKED — OWNER DECISION REQUIRED`; do not implement Option D. |
| UD-11-dependent cart version/mutation/undo | Cart | Excluded | Record `BLOCKED — OWNER DECISION REQUIRED`; do not implement Option B. |

## 6. Newly required verification work before execution

These are verification/evidence gaps, not feature changes:

1. **Owner inventory and recipe route coverage.** Add focused tests for `M5-CHK-S01`–`S07`, including owner/customer RBAC, success/conflict/not-found paths, adjust/ledger invariants, and recipe persistence/read behavior.
2. **Explicit route-ID mapping.** The final report must map every one of the 48 route IDs to a test/result or an explicit blocked/unresolved status. Aggregated suite names alone are insufficient where a route cannot be traced.
3. **OpenAPI/DTO completeness decision.** Current hermetic coverage intentionally covers only the documented OpenAPI subset, while the 48-route inventory includes owner inventory/recipe and other commerce routes. The owner must choose one before final execution:
   - approve a documentation-only OpenAPI expansion; or
   - accept the current documented-subset boundary as an explicit limitation and require the final report to state it for every uncovered route.
4. **Lifecycle rows.** CPN-05 and SLOT-04 must be reported as `PARTIALLY SATISFIED` unless the owner separately authorizes expiry-release/Phase 2 assertions. The committed-COD coupon cancellation treatment must be stated as a business-contract question, not silently accepted as complete.

## 7. Database isolation and cleanup protocol

1. Pre-flight: `pg_lsclusters` online; PostgreSQL version recorded; zero `pizzora_it_%` databases; zero active non-idle sessions.
2. Each test uses the established fresh migrated `pizzora_it_<12hex>` database.
3. Live suites run serially with `--ignored --test-threads=1`; no concurrent database test processes.
4. After each suite/run, drop only that run's leftovers by exact name.
5. Final inventory must be zero `pizzora_it_%` databases with zero active non-idle sessions.
6. Never drop `pizzora_admin`, `postgres`, `template0`, `template1`, or any role. Never use production/shared data.

## 8. Evidence bundle required for T08.2 completion

The final T08.2 report must include:

1. Exact HEAD before and after, with proof that no code/test SHA drift occurred.
2. Full command log and exit codes for static, hermetic, focused, and live runs.
3. PostgreSQL version, cluster identity, loopback binding, database prefix, and isolation properties.
4. Complete 48-route matrix with test name/result or explicit blocked status.
5. Every failure and rerun, without selective omission.
6. Q-1/Q-2/Q-3 and B-20.1/B-20.2 evidence references.
7. UD-10/UD-11 explicit blocked/approved disposition.
8. CPN-05/SLOT-04 lifecycle classification, including Phase 2 gaps and the committed-COD contract question.
9. OpenAPI/DTO completeness result or owner-approved limitation.
10. Modified-file list and actual commit hashes, if the owner authorizes commits.
11. Reconciled roadmap counts and links.
12. Separate statement of implementation completion, test execution, and owner acceptance.

## 9. Final M5 exit criteria

M5 exit may be claimed only when all of the following are true:

1. The full applicable matrix passes at one exact SHA.
2. Every one of the 48 commerce routes has explicit positive/negative evidence or an owner-approved blocked/limited status.
3. OpenAPI/DTO completeness passes or has an explicit owner-approved limitation.
4. CPN-05/SLOT-04 criteria are either satisfied or explicitly limited with owner approval.
5. B-20.1/B-20.2 and Q-1/Q-2/Q-3 remain integrated with evidence.
6. UD-10/UD-11 are either approved and implemented/verified within their approved scope, or explicitly recorded as unresolved blockers preventing full M5 exit.
7. Worker Phase 2 remains absent unless newly authorized.
8. The owner separately records M5 acceptance. Execution of T08.2 does not itself constitute owner acceptance.

## 10. Owner decisions and authorized next steps

On 2026-12-13 the owner:

1. **Approved this T08.2 plan and the missing inventory/recipe verification tests.**
2. **Authorized final-matrix execution with UD-10/UD-11 recorded as blocked rows.** No UD proposal may be implemented.
3. **Approved documentation-only OpenAPI expansion** for missing commerce routes; no behavior change.
4. **Kept CPN-05/SLOT-04 expiry assertions deferred** under the D-02 boundary; the committed-COD coupon cancellation question remains recorded, not implemented.

Authorized sequence:

1. **DONE 2026-12-13:** focused owner inventory/recipe verification tests for `M5-CHK-S01`–`S07` are implemented, independently reviewed **ACCEPT** (`8d6a71c`), and merged at `a46ced8`. Evidence: [M5_T08_2_INVENTORY_RECIPE_ACCEPTANCE.md](M5_T08_2_INVENTORY_RECIPE_ACCEPTANCE.md). Final verification: hermetic **155 passed / 0 failed / 114 ignored across 56 groups**, focused live **16/0** including the prerequisite and checkout regressions.
2. **DONE 2026-12-14:** documentation-only OpenAPI expansion for the missing commerce routes is implemented, independently reviewed **ACCEPT** (`9ed6fdd`), and merged at `a94a295`. All 48 commerce routes and 20 previously missing entries are documented. Evidence: [M5_T08_2_OPENAPI_ACCEPTANCE.md](M5_T08_2_OPENAPI_ACCEPTANCE.md). Verification: hermetic **155 passed / 0 failed / 114 ignored across 56 groups**, focused commerce **17/0**, catalog **6/0**, delivery **4/0**, and independent route-pair proof **48/48 + 20/20**.
3. **NEXT:** independently review and integrate the OpenAPI change.
4. Re-baseline the plan at the new exact SHA.
5. Request the owner's final-matrix execution grant.
