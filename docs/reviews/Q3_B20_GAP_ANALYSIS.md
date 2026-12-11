# Q-3 / B-20 Parity Gap Analysis

**Date:** 2026-12-10
**Branch / HEAD:** `rust-m4-auth` at `2b98443403f747a6a2e69cbb0a60e99efdb41c5b`
**Scope:** Read-only source and roadmap analysis for Q-3, B-20.1, and B-20.2. No implementation, contract change, or DB access performed.

## 1. Confirmed implementation gaps

### Q-3 — Unavailable-item error contract

**Confirmed current behavior:**

- Quote returns `422 CART_ITEM_UNAVAILABLE` with message `"One or more items in your cart are currently unavailable."` when `evaluated.all_available` is false (`pizzora-api/src/services/pricing.rs:70-76`).
- Checkout returns `422 CART_ITEM_UNAVAILABLE` at `pizzora-api/src/services/checkout.rs:134`.
- `ApiError::unprocessable` creates a `422` with an empty details map (`pizzora-api/src/error.rs:46,92-94`). No `issue_code` or `product_id` details are attached on these paths.
- Accepted contract in `docs/roadmap/tasks/Q-3.md:13-21,50-57` requires plural `CART_ITEMS_UNAVAILABLE`, quote first-issue message plus `issue_code`/`product_id`, and checkout issue message without invented fields.

**Gap:** plural code and operation-specific details are not implemented. The first-issue details cannot be claimed from the current code. This is a confirmed source-level divergence, not merely a missing test.

### B-20.1 — Exact half-and-half configuration restriction

**Confirmed current behavior:**

- `ensure_half_and_half_config_matches` rejects mismatched left/right arrays with `400 HALF_AND_HALF_TOPPING_MISMATCH` (`pizzora-api/src/services/cart.rs:517-549`).
- The function is called by cart replace (`cart.rs:410`), cart validate (`cart.rs:497`), pricing quote (`pricing.rs:67`), and checkout (`checkout.rs:130`).
- Catalog config arrays are normalized before comparison (`cart.rs:359-374`), so ordering is not the issue; exact set equality is the extra restriction.

**Gap:** accepted custom half selections are rejected even when canonical ownership/activity/membership checks would permit them. The accepted task explicitly says no exact-array-equality rule exists (`docs/roadmap/tasks/B-20.1.md:13-23`). Canonical wrong-product, inactive, overlap, per-half, distinct-count, and membership checks remain in core and must be preserved (`pizzora-core/src/cart_validation.rs:576-619` and following validation logic).

### B-20.2 — Active-only modifier lookup hides inactive-existing rows

**Confirmed current behavior:**

- Extended lookup SQL filters cheeses, sauces, standard toppings, and half-and-half configs with `WHERE is_active = TRUE` (`pizzora-api/src/services/cart.rs:213-215,239-241,265-267,301-305`).
- Core FK validation has distinct behavior for present inactive rows, producing `*_UNAVAILABLE` for cheese, sauce, standard topping, and half config (`pizzora-core/src/cart_validation.rs:520-527,543-547,565-572,603-610`).
- Because inactive rows are filtered out before core validation, they can instead surface as foreign/not-in-product on hard writes, or as generic placeholders on soft views instead of canonical unavailable semantics.
- The accepted task requires inactive-existing modifiers to produce canonical `*_UNAVAILABLE`, foreign/not-in-product behavior preserved, and public active-only display retained (`docs/roadmap/tasks/B-20.2.md:13-21,53-60`).

**Gap:** validation lookup and display lookup are conflated. The active-only loader prevents the intended core classification of inactive-existing rows. The public menu's separate active-only filtering remains required (`pizzora-api/src/services/catalog.rs:156-162,176-179,195-197,213-216`; `load_products(true)` at `catalog.rs:977-985`).

## 2. What is not proven

- No accepted pre-/post-fee `ZERO_ORDER_TOTAL` rule was found for delivery; that remains a separate owner/contract question.
- The plan's proposed reconciliations for B-20.1/B-20.2 are **not approved by this analysis**. They are candidates requiring M5 plan review.
- No claim is made that all core behavior is wrong. Core already has canonical inactive semantics when rows are present; the API loader is the confirmed source of the B-20.2 defect.
- No claim is made that Q-1 or Q-2 is fixed; they remain separate open divergences.
- No claim is made that B-20.1 order sensitivity is broken; current config normalization makes comparison order-insensitive.
- No claim is made that worker-driven expiry is implemented; Agent A's separate evidence path addresses that separately.

## 3. Affected modules and dependencies

```text
M5 plan review (M5-PLAN-REVIEW)
        |
        +--> B-20.1 API exact-config reconciliation (cart replace, validate, quote, checkout)
        |       -> must preserve core ownership/activity/membership/overlap/limit rules
        |
        +--> B-20.2 validation loader reconciliation (four modifier kinds)
        |       -> must not relax public active-only display
        |
        +--> Q-3 unavailable error mapping (quote + checkout)
                -> plural code + operation-specific details
                -> quote first-issue details; checkout issue message only
                -> no global error-envelope redesign
```

Affected source/test areas:

- `pizzora-api/src/services/pricing.rs` (quote unavailable error).
- `pizzora-api/src/services/checkout.rs` (checkout unavailable error and half config call).
- `pizzora-api/src/services/cart.rs` (exact-config rule and extended loader).
- `pizzora-core/src/cart_validation.rs` (canonical core classification to preserve).
- `pizzora-api/src/error.rs` (details envelope behavior).
- Existing live suites: `pg18_m5_cart_validation.rs`, `pg18_m5_quote_core.rs`, `pg18_m5_checkout_consistency.rs`, and T08.1 fixtures/gap register.
- Roadmap/task docs: `Q-3.md`, `B-20.1.md`, `B-20.2.md`, `BLOCKED.md`, `RUST_PORT_M5_T08_1_CONTRACT_BASELINE.md`.

## 4. Proposed separately scoped tasks

### Task Q-3-A — Unavailable-item error contract reconciliation

1. Obtain M5 plan-review disposition.
2. Map quote and checkout independently:
   - Quote: `422 CART_ITEMS_UNAVAILABLE`, first issue message, `issue_code`, `product_id`.
   - Checkout: `422 CART_ITEMS_UNAVAILABLE` with the issue message only; do not invent new details.
3. Add first-issue and multiple-issue fixtures to prove deterministic first-issue selection.
4. Verify unrelated errors and nested envelope are unchanged.
5. Run focused quote/checkout tests plus authorized live matrix.

### Task B-20.1-A — Remove exact-config-only restriction

1. Obtain plan-review authorization.
2. Remove/replace only the API exact-array rule; do not remove core ownership/activity/membership/overlap/per-half checks.
3. Prove config-owned custom half subsets are accepted across all four entry points.
4. Prove wrong-product, inactive, overlap, distinct-count, and foreign-topping failures remain canonical.
5. Verify order-insensitive behavior and no regression in `ensure_catalog_fk_references`.

### Task B-20.2-A — Separate validation lookup from public display

1. Obtain plan-review authorization.
2. Adjust validation lookup to retain inactive-existing modifiers for core classification.
3. Keep public menu/modifier display active-only.
4. Prove inactive-existing cheese/sauce/standard/half rows return canonical `*_UNAVAILABLE`, while foreign rows retain `*_NOT_IN_PRODUCT` where applicable.
5. Verify standard-topping view ordering and all four entry points.

## 5. Required owner/plan decisions

1. Whether to approve the three scoped behavior reconciliations or keep current divergences as accepted behavior.
2. Exact Q-3 first-issue details and any additional checkout fields (no invented fields).
3. Whether custom half subsets should be accepted when canonical checks pass.
4. Whether inactive-existing rows must be visible to validation lookup without becoming public catalog rows.
5. Any production change must name rollback as a source revert; no data migration is implied.

No task in this document is marked complete. These are proposed scopes only, pending owner/plan review and implementation → independent review → verification → commit → push.
