# Independent Review — Q-3 / B-20 Parity Gap Analysis

- **Reviewer:** Session 2 (w1:p2), independent reviewer (not the author; not self-approved)
- **Review date:** 2026-12-10 (source and documentation verification only; no live DB, no implementation or report modification)
- **Analysis under review:** `docs/reviews/Q3_B20_GAP_ANALYSIS.md` (HEAD `2b98443403f747a6a2e69cbb0a60e99efdb41c5b` — the current HEAD)
- **Verdict scope:** accuracy of the confirmed gaps, root-cause attribution, contract citations, and whether the proposed tasks respect the M5 plan-review gate without silently changing contracts. This review approves no reconciliation and makes no contract change.

## Verdict

**ACCEPT.** Every substantive claim in the analysis was independently verified against the actual Rust code, the three accepted-contract task documents, the roadmap registers, and prior live evidence from my own reviews. The three confirmed gaps are real source-level divergences (not merely missing tests), the root-cause attributions are correct (Q-3: error mapping; B-20.1: an API-only exact-array rule; B-20.2: the API's active-only validation loader, **not** core), the proposed tasks all begin with plan-review disposition and explicitly avoid silent contract changes, and the "not proven" section correctly withholds approval. No corrections required.

## Focus area 1 — Q-3: singular code and absent details vs the plural operation-specific contract — CONFIRMED

- **Quote** emits `422 CART_ITEM_UNAVAILABLE` with the generic message when `!evaluated.all_available` (`services/pricing.rs:70-76`) — verified verbatim.
- **Checkout** emits the identical singular error (`services/checkout.rs:132-137`; the analysis cites `:134` — verified).
- `ApiError::unprocessable` carries only code + message (`error.rs:92-94`); no `issue_code`/`product_id` details are attached on these paths — verified, and **live-corroborated** by my own prior reviews: `pg18_m5_quote_checkout_consistency.rs:602-638` asserts `details.is_empty()` on both quote and checkout unavailable responses, and the CHK-02 unavailable case asserts the same.
- **Accepted contract** (`docs/roadmap/tasks/Q-3.md:13-21,50-57`): plural `CART_ITEMS_UNAVAILABLE`; quote returns the first issue message plus `issue_code`/`product_id`; checkout returns the plural code with the issue message and **no invented fields**; nested envelope and unrelated errors preserved — verified verbatim, including the §9 acceptance criteria.
- Conclusion: a confirmed source-level divergence, exactly as the analysis states.

## Focus area 2 — B-20.1: the exact-config rule, its four call paths, and the normalized-but-still-exact comparison — CONFIRMED

- The rule `ensure_half_and_half_config_matches` (`services/cart.rs:517-549`) rejects mismatched left/right arrays with **400 `HALF_AND_HALF_TOPPING_MISMATCH`**; wrong-product → `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`; present-inactive → `HALF_AND_HALF_UNAVAILABLE` (when present in the lookup). Verified in full.
- **Four call paths verified exactly as cited:** cart replace (`cart.rs:410`), cart validate (`cart.rs:497`), pricing quote (`pricing.rs:67`), checkout (`checkout.rs:130`).
- **Normalized-but-still-exact comparison verified:** the loader normalizes catalog config arrays (dedupe + sort by UUID, with an explicit comment that the check is order-insensitive against parse-normalized selections — `cart.rs:359-374`), and cart selections are parse-normalized through `BTreeSet`s in core. Therefore ordering/duplication is **not** the issue — exact set equality is the extra restriction, precisely as the analysis frames it ("current config normalization makes comparison order-insensitive").
- **Accepted contract** (`docs/roadmap/tasks/B-20.1.md:13-23`): "The accepted commerce behavior validates config ownership/activity and per-half toppings but **has no exact-array-equality requirement**" — verified verbatim, including the recorded proposal (remove exact equality; retain wrong-product, inactive/unavailable, per-half limits, overlap, distinct-count, membership; no compatibility flag by default).
- **Core canonical checks to preserve** verified present (`pizzora-core/src/cart_validation.rs:576-619` and the FK-validation family, including the `*_UNAVAILABLE`/`*_NOT_IN_PRODUCT` classification verified below).

## Focus area 3 — B-20.2: the active-only loader prevents core's intended inactive classification while public display stays active-only — CONFIRMED

- **Active-only extended loader verified:** all four modifier kinds are loaded with `WHERE is_active = TRUE` in `load_extended_catalog_ref_lookup` (`services/cart.rs` — cheeses at ~:213-215, sauces ~:239-241, standard toppings ~:265-267, half-and-half configs ~:301-305), exactly as cited.
- **Core's intended inactive classification verified:** `pizzora-core/src/cart_validation.rs` contains distinct present-but-inactive branches producing canonical **`CHEESE_UNAVAILABLE`** (`:520-527`), **`SAUCE_UNAVAILABLE`** (`:543-547`), **`STANDARD_TOPPING_UNAVAILABLE`** (`:565-572`), and **`HALF_AND_HALF_UNAVAILABLE`** (`:603-610`) — each guarded by `is_some_and(|c| !c.is_active)`, i.e., they fire only when the row **is present in the lookup**. Because the API loader filters inactive rows out beforehand, inactive-existing rows instead surface as foreign/not-in-product on hard writes and as generic placeholders on soft views — matching the analysis and my own live observations (VAL-02 soft placeholders; CHK-02/VAL-02 hard-write `*_NOT_IN_PRODUCT` for inactive-existing modifiers).
- **Public active-only display is a separate mechanism and remains required:** the public menu loaders filter independently (`catalog.rs` — `load_products(true)` with `p.is_active = TRUE AND c.is_active = TRUE` at `:977-985`, modifier queries with `is_active = TRUE`, `query_categories(true)`), verified in my M5-T01 review. The analysis's claim that reconciliation "must not relax public active-only display" is therefore correctly scoped: the validation lookup and the display lookup are conflated in one loader today, and B-20.2's proposal separates them.
- **Accepted contract** (`docs/roadmap/tasks/B-20.2.md:13-21,53-60`): verified verbatim, including the acceptance criteria (inactive-existing → canonical `*_UNAVAILABLE`; foreign/not-in-product preserved; public display active-only; all four entry points agree).
- Root-cause attribution is correct and important: **core already has the canonical semantics; the API loader is the defect site.** The analysis states this explicitly (§1 B-20.2 gap and §2).

## Focus area 4 — Proposed tasks respect the M5 plan review; no silent contract changes — CONFIRMED

- All three proposed tasks (Q-3-A, B-20.1-A, B-20.2-A) begin with **"Obtain M5 plan-review disposition/authorization"** before any mapping change; the dependency graph roots everything at `M5-PLAN-REVIEW`.
- §2 explicitly states the plan's proposed reconciliations are **"not approved by this analysis"** and are candidates requiring M5 plan review.
- §5 routes the decisions to the owner/plan (approve reconciliations vs accept current divergences; exact Q-3 first-issue details; custom half subsets; validation-visibility of inactive rows; rollback as source revert with no data migration).
- Each task preserves the canonical checks that must survive (core ownership/activity/membership/overlap/limits for B-20.1; public active-only display and foreign `*_NOT_IN_PRODUCT` for B-20.2; nested envelope and unrelated errors for Q-3) — consistent with the accepted task documents and with the live behavior I verified in the VAL-02 and CHK-02 reviews.
- No task is marked complete; scopes are proposals only. **No silent contract change is proposed or possible under this framing.**

## Cross-checks against my own prior review evidence

| Analysis claim | Corroborating evidence from my reviews |
|---|---|
| Q-3 singular code + empty details on both paths | Live-asserted in `pg18_m5_quote_checkout_consistency.rs` and CHK-02 (details empty), reviewed in `M5_T04_INDEPENDENT_REVIEW.md` |
| B-20.2 inactive-existing → `*_NOT_IN_PRODUCT` on hard writes | Live-proven in VAL-02 hard-write matrix and CHK-02 (`CHEESE_NOT_IN_PRODUCT`/`SAUCE_NOT_IN_PRODUCT`/`STANDARD_TOPPING_NOT_IN_PRODUCT`/`HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT`), reviewed in `M5_T03_INDEPENDENT_REVIEW.md` |
| B-20.1 exact-config mismatch 400 on all four entry points | Live-proven on cart write (VAL-02), and the rule is invoked on all four paths (verified above); quote/checkout invocation sites reviewed in T04 |
| Public menu active-only | Live-proven in M5-T01 (inactive rows excluded from menu) |
| B-20.2 soft-view placeholder behavior | Live-proven in VAL-02 soft matrix ("Selected cheese" placeholders) |

## Findings

| ID | Severity | Finding | Owner / action |
|---|---|---|---|
| Q3B20-R-F01 | info | Citation precision is high throughout; the only notable imprecision is that the exact-config function spans `cart.rs:516-549` (cited `:517-549`) — immaterial. | None required. |
| Q3B20-R-F02 | info | Task B-20.2-A step 4 ("foreign rows retain `*_NOT_IN_PRODUCT` where applicable") is consistent with core's membership classification (`ensure_catalog_fk_references`) and with the live hard-write behavior verified in VAL-02/CHK-02 — the reconciliation preserves the foreign/inactive distinction the current loader erases. | None required. |
| Q3B20-R-F03 | info | The analysis correctly does not address Q-1/Q-2 or the expiry path (cross-referenced to their own records); scope discipline is intact. | None required. |

No P0/P1/P2 findings; **no corrections to the analysis are required**.

## Confirmed gaps (summary for the orchestrator)

1. **Q-3:** quote and checkout emit singular `CART_ITEM_UNAVAILABLE` with generic message and empty details; the accepted contract requires plural `CART_ITEMS_UNAVAILABLE` with operation-specific details (quote: first-issue message + `issue_code`/`product_id`; checkout: issue message only).
2. **B-20.1:** an API-only exact-array-equality rule (`HALF_AND_HALF_TOPPING_MISMATCH`, 400) rejects config-owned custom half selections on all four entry points; the accepted contract has no such rule, while core's canonical ownership/activity/membership/overlap/limit checks must be preserved.
3. **B-20.2:** the API's active-only extended lookup erases core's present-but-inactive `*_UNAVAILABLE` classification (inactive-existing rows surface as `*_NOT_IN_PRODUCT`/placeholders); public active-only display is a separate mechanism and must remain.

## Owner decisions required (unchanged from the analysis; restated)

1. Approve or decline the three scoped reconciliations (each behind the M5 plan-review gate), or accept the current divergences as documented behavior.
2. Define the exact Q-3 first-issue details contract (quote: `issue_code`/`product_id`; checkout: issue message only; no invented fields).
3. Decide whether custom half subsets are accepted when canonical checks pass (B-20.1).
4. Decide whether inactive-existing rows become visible to validation lookup without entering public display (B-20.2).
5. Any production change names rollback as a source revert; no data migration is implied.

## Boundary statement

This review verified the analysis only. No live database was accessed, no implementation or report was modified, no reconciliation was approved, and no contract was changed.
