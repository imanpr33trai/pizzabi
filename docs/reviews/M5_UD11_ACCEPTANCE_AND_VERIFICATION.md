# UD-11 Acceptance and Verification — Cart Versioning and Mutation Response (Option B)

| Field | Value |
|---|---|
| Date | 2026-12-15 |
| Task | UD-11 — cart identity, versioning, mutation responses, undo |
| Decision basis | Option B accepted 2026-12-14; additive cart-version column migration authorized 2026-12-14; scoped plan approved as written 2026-12-15 (all six §6 parameters) |
| Implementation | `dcdcba2d5fd4be62d617703563b4a9c735f2dfed` on `ud11-cart-versioning` (preserved WIP `ffc12f2` precedes it); review correction `4d092de6e3a92949d7299a25aad27e59e2cd7a07` |
| Independent review | **ACCEPT** — [M5_UD11_INDEPENDENT_REVIEW.md](M5_UD11_INDEPENDENT_REVIEW.md); no P0/P1; single P2 and one P3 resolved pre-integration; two P3 records retained |
| Integration merge | `47633642d54109593a387767bda192d8f0529f5e` on `rust-m4-auth` |
| Status | **UD-11 COMPLETED at merged HEAD `47633642`** |

## 1. What was implemented

- **Authorized migration `0012_cart_version_column.sql`:** `ALTER TABLE carts ADD COLUMN version BIGINT NOT NULL DEFAULT 0` — additive, forward-only; migrations 0001–0011 byte-identical (verified in review); documented manual rollback script (`ALTER TABLE carts DROP COLUMN version;`) recorded as the rollback evidence, never auto-executed.
- **Version semantics:** new carts insert at version 1; every replace executes `UPDATE carts SET updated_at = NOW(), version = version + 1` inside the existing `FOR UPDATE` transaction; version 0 represents "no persisted cart row".
- **ETag / If-Match:** strong quoted `"<version>"` ETag on GET and PUT; optional `If-Match` precondition during adoption; stale preconditions → `409 CART_VERSION_CONFLICT` with the fresh full cart embedded beside the error envelope and zero residue (verification runs after the row lock and before any delete/insert; the open transaction rolls back); malformed preconditions → `400 CART_VERSION_INVALID` before any DB access; absent/blank preconditions keep the legacy last-writer-wins replace (mandatory rollout remains unauthorized).
- **Line identity and correlation:** server line IDs stay canonical; client `CartItemInputDto.id` values are correlation keys with first-occurrence merge semantics; per-line canonical modifier-inclusive **signatures** are configuration-only (mirroring the core merge key normalization — quantity excluded, since duplicates sum into one configuration) and stable across replaces even though line IDs regenerate.
- **Mutation response:** `PUT /api/v1/cart` returns the fresh cart plus an additive `mutation` object — action `REPLACED`, `cart_version`, and correlation→line mapping entries with recomputed `unit_price_paise`/`line_total_paise` (`ReplaceCartResponse` flattens the cart; **PUT status stays 200**, preserving the accepted M5-CART contract — the plan-text 201 is recorded as a corrected deviation).
- **OpenAPI:** `CartVersionConflict` and `CartMutationDto` schemas, ETag/If-Match documentation, 400/409 responses, version/signature field documentation; T08.1 UD-11 gap entry resolved with the two retained P3 records preserved.
- **Non-goals honored:** no durable server undo, no new routes, no `DELETE /api/v1/cart`, no mandatory preconditions, no per-line versions, no client/UniFFI work (DTOs not mirrored), no config surface change.

## 2. Verification evidence

### Orchestrator verification at implementation HEAD `dcdcba2` (pre-correction) and `4d092de` (correction)

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: 0 errors.
- Hermetic workspace: **160 passed / 0 failed / 134 ignored** (prior 158/0/124 + 2 new UD-11 unit tests + 10 new ignored UD-11 live tests).
- Live serial on disposable PostgreSQL 18.7: UD-11 suite **10/0** (L01 version-1/ETag/correlation, L02 optional precondition, L03 matching If-Match, L04 stale-409 with zero residue, L05 malformed-400, L06 last-writer-wins baseline, L07 correlation/signature stability, L08 two-device lost-update prevention, L09 no-cart-row version-0 semantics, L10 mutation-pricing parity).
- Focused regressions green: cart core **2/0**, persistence/concurrency **2/0**, validation **3/0**, UD-10 **10/0**, Q-1 **3/0**, Q-2 **1/0**, Q-3 **3/0**, quote core **2/0**, quote/checkout consistency **3/0**, checkout lifecycle **2/0**.
- Exact-name DB cleanup: zero `pizzora_it_%` databases after runs.

### Orchestrator verification at merged HEAD `47633642`

- fmt/Clippy clean; hermetic workspace **160 passed / 0 failed / 135 ignored** (+1 for the new L11 live case).
- Live merged-state: UD-11 **11/0** (including the new `pg18_ud11_l11_if_match_zero_on_existing_cart_conflicts`), cart core **2/0**, UD-10 **10/0**; zero `pizzora_it_%` databases after exact-name cleanup.

## 3. Review evidence

The independent reviewer reproduced fmt/Clippy (both **PASS**), the hermetic suite (**114/0/44** as run), the UD-11 live suite (**10/10**), and six regression suites (**31/31 total live**), and adversarially validated lost-update prevention, adoption baseline preservation, zero-version and negative-version handling, malformed preconditions, correlation under duplicate configurations, signature stability/uniqueness, 409 residue, ETag format consistency, `ApiError` boxing, and UD-10 compatibility. Verdict: **ACCEPT**; the single P2 (route-contract documentation) and P3-2 (explicit zero-precondition live case) were resolved pre-integration at `4d092de`; P3-1 (negative versions parse and conflict safely) and P3-3 (200 vs plan-text 201) are retained records.

## 4. Acceptance consequences

- **UD-11 is `COMPLETED`.** The cart versioning/mutation-response acceptance criterion is satisfied under the accepted Option B contract with the authorized additive migration.
- **M5-T02's UD-11 follow-up is resolved**: the current-contract completion stands, and the recorded versioning gap is now closed by the implemented contract.
- **M5-T05/T06 remain `IN_PROGRESS`** solely for the separately authorized CPN-05/SLOT-04 expiry-release assertions; **M5-T08 remains `PLANNED`** for those lifecycle gates (UD-10/UD-11 gates are now closed).
- With UD-10 and UD-11 both implemented, no owner-decision implementation work remains open in M5; the remaining owner decisions are the CPN-05/SLOT-04 expiry-release authorization, the committed-COD cancellation coupon treatment, and UD-06 shared-environment attestation (M1-T07/M1-T08).
- The retained P3 records do not gate this acceptance.
