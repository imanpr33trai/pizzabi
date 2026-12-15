# UD-11 Independent Review — Cart Versioning and Mutation Response (Option B)

| Field | Value |
|---|---|
| Date | 2026-12-15 |
| Reviewer | Independent reviewer session (`w1:p2`), read-only |
| Reviewed implementation | `dcdcba2d5fd4be62d617703563b4a9c735f2dfed` on `ud11-cart-versioning` (base `9f1f9de874fe3c841ff08c67ff80171cf11d7636`; preserved WIP `ffc12f2` precedes it) |
| Reviewed scope | Full diff `9f1f9de..dcdcba2` against `docs/reviews/UD11_IMPLEMENTATION_PLAN.md` |
| Verdict | **ACCEPT** — no P0/P1 findings; one P2 resolved pre-integration; three P3 records |

## 1. Verdict

All approved plan elements were implemented with zero scope creep: the authorized additive `0012_cart_version_column.sql` (migrations 0001–0011 byte-identical), monotonic version semantics, the full §3.5 HTTP interaction table, §3.6 file list, §4 tests, and §5 non-goals. The recorded plan deviation (PUT returns the accepted 200 rather than the plan-text 201) was verified as the only deviation and judged consistent with the accepted M5-CART contract and the plan's own non-goals.

## 2. Findings and resolution

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| P2-1 | P2 | `M5-CART-002` route contract still documented `CartResponseDto` and lacked the new error codes (`contract.rs:172-189`) | **Resolved pre-integration** at `4d092de`: the route entry now documents `ReplaceCartResponse` (flattened cart + additive mutation object, ETag) plus `CART_VERSION_INVALID`/`CART_VERSION_CONFLICT`; `M5-CART-001` documents version/signature additions |
| P3-1 | P3 | Negative `If-Match` values parse as i64 and always conflict (safe; not explicitly 400) | **Retained** — documented observation; behavior is safe (current versions are ≥ 0) |
| P3-2 | P3 | No explicit live test for `If-Match: "0"` on an existing non-empty cart | **Resolved pre-integration** at `4d092de`: new live case `pg18_ud11_l11` proves the conflict with the fresh version embedded and zero residue |
| P3-3 | P3 | Plan text 201 vs implemented 200 | **Retained** — recorded deviation, justified by the accepted M5-CART contract |

## 3. Reviewer verification (reproduced)

- `cargo fmt --all -- --check`: **PASS**
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: **PASS**
- Hermetic workspace (as run by the reviewer): **114 passed / 0 failed / 44 ignored**
- Live serial on disposable PostgreSQL 18.7: UD-11 **10/10**; regressions cart core **2/2**, persistence/concurrency **2/2**, validation **3/3**, UD-10 **10/10**, quote core **2/2**, checkout lifecycle **2/2** (31/31 total)
- Disposable DB hygiene: zero `pizzora_it_%` databases before and after (one leftover dropped by exact name)

## 4. Adversarial validation performed

| Probe | Result |
|---|---|
| Lost-update prevention under If-Match (stale write → 409 → retry with fresh version succeeds) | Enforced |
| Last-writer-wins without preconditions (adoption baseline) | Preserved |
| `If-Match: "0"` on an existing cart | Conflicts (logic verified; explicit live case added) |
| Negative versions | Parse and conflict safely |
| Malformed preconditions | `400 CART_VERSION_INVALID` before any DB access |
| Duplicate-configuration correlation | First-occurrence client id preserved |
| Signature stability/uniqueness | Stable across replaces; configuration-only (no quantity); distinct configs distinct |
| 409 residue | `cart_items` count verified unchanged |
| ETag/If-Match format consistency | Strong quoted `"N"` everywhere |
| ApiError boxing / UD-10 compatibility | `StalePayload` enum; stale-quote path unchanged; headers preserved |
