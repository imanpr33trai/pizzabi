# UD-11 Scoped Implementation Plan — Cart Identity, Versioning, Mutation Response (Option B)

| Field | Value |
|---|---|
| Date | 2026-12-15 |
| Decision basis | UD-11 Option B accepted 2026-12-14 **and** the additive cart-version column migration authorized the same day (owner decision register; [owner briefs](UD10_UD11_OWNER_BRIEFS.md)) |
| Baseline | UD-10 integrated at `127ca1b`; hermetic 158/0/124; live UD-10 suite 10/0 |
| Status | **PLAN FOR OWNER REVIEW — no implementation started** |
| Persistence | Exactly one authorized additive migration: `0012_cart_version_column.sql`. Existing migrations remain immutable. |

## 1. Verified current behavior (code-level)

- `PUT /api/v1/cart` (`routes/commerce.rs:32`, router line 101–104 `get(commerce::get_cart).put(commerce::replace_cart)`) requires `cart:manage` and calls `CartService::replace_cart(user_id, &ReplaceCartRequest)`.
- `replace_cart` (`services/cart.rs:398`): `SELECT id FROM carts WHERE user_id=$1 FOR UPDATE` → `UPDATE carts SET updated_at=NOW()` (or `INSERT` new cart) → **`DELETE FROM cart_items WHERE cart_id=$1`** → reinsert each merged line with a **fresh `new_uuid_v4()`** line id. Last writer wins; no version/precondition exists.
- `GET /api/v1/cart` → `get_cart` → `load_persisted_cart` (`services/cart.rs:393`, loader at 556) returns `CartResponseDto` (`dto.rs:454`: `cart_id`, `items`, `subtotal_paise`, `total_item_count`, `all_available`, `unavailable_count`, `updated_at`) — **no version**.
- `CartItemViewDto` (`dto.rs:420`) already carries server-canonical `id`, `unit_price_paise`, `line_total_paise` per line.
- `merge_duplicate_configurations` (`pizzora-core/src/cart_validation.rs:436`) keeps the **first** occurrence of each configuration (including its optional `item_id` correlation) and sums quantity — confirmed first-occurrence correlation semantics.
- `CartItemInputDto.id` (`Option<String>`) is currently accepted but ignored server-side — it is already a de-facto client correlation key.
- UD-10's shared `quote_identity::canonical_item_set_string(merged)` (`services/quote_identity.rs:52`) is the exact modifier-inclusive canonical line signature source (sorted ID sets, `none` for absent IDs, order-insensitive).
- Three `CartResponseDto` construction sites in `services/cart.rs` (502 loaded cart, 569 empty cart, 661 validate path) need the new field.
- `pizzora-uniffi` does **not** mirror `CartResponseDto`/`ReplaceCartRequest`/`CartItemInputDto` (verified by grep) — the DTO change is API-crate-local.
- Migrations are numbered immutable `.sql` files (0001–0011); `setup_pool()` applies all on every fresh test database, so the additive migration is exercised automatically by every live test.

## 2. Accepted contract implemented by this plan

Per UD-11 Option B defaults accepted 2026-12-14:

1. **Line identity:** server-generated line IDs remain canonical (already true); client-supplied `id` values are treated strictly as correlation keys (first-occurrence semantics after merge).
2. **Signature:** modifier-inclusive canonical signature per line, reusing `canonical_item_set_string` on the single merged line — identical normalization to the core merge key and to UD-10's payload hash.
3. **Version:** monotonically increasing `carts.version` (BIGINT) exposed as a response field and as a strong `ETag`; `If-Match` preconditions on PUT; **no per-line versions** (not authorized).
4. **Stale write:** `409 CART_VERSION_CONFLICT` with the fresh cart embedded; missing precondition allowed during adoption; malformed precondition → `400 CART_VERSION_INVALID`.
5. **Mutation response:** additive `mutation` object on the PUT response: action, resulting line mapping (correlation key → new server line id + signature), cart version, and the recomputed per-line unit price/line totals.
6. **Undo:** local-only (durable server undo remains unauthorized).
7. **Route:** existing `PUT /api/v1/cart` remains the only mutation route; no new route; no `DELETE /api/v1/cart`.
8. **Legacy behavior:** `If-Match` optional during staged adoption; making it mandatory requires separate rollout approval.
9. **Persistence:** the authorized additive version column only; existing migrations immutable; forward-only with documented rollback evidence.

## 3. Exact contract

### 3.1 Migration `0012_cart_version_column.sql` (the only authorized migration)

```sql
ALTER TABLE carts ADD COLUMN version BIGINT NOT NULL DEFAULT 0;
```

- Forward-only; applied automatically by the existing migration runner and by `setup_pool()`.
- Pre-existing rows (none in production-pattern fresh installs; test DBs are fresh) default to `0`.
- **Rollback evidence (documented, never auto-executed):** `ALTER TABLE carts DROP COLUMN version;` — recorded in the acceptance evidence as the manual rollback script; no down-migration file is created (existing migrations immutable).

### 3.2 Version semantics

- New cart creation on first replace: `INSERT INTO carts (..., version) VALUES (..., 1)` (absent cart state remains "no row"; GET returns `version: 0`, `cart_id: null`).
- Existing-cart replace: `UPDATE carts SET updated_at = NOW(), version = version + 1 WHERE id = $1 RETURNING version` (single statement inside the existing `FOR UPDATE` transaction).
- Version is per-cart-row monotonic; concurrent writers serialize on the existing row lock.

### 3.3 DTO additions

```rust
// CartResponseDto gains:
#[serde(default)]
pub version: i64,                          // 0 when no persisted cart row

// CartItemViewDto gains (GET + PUT item views):
#[serde(default)]
pub signature: String,                     // canonical line signature (see 3.4)

// New (dto.rs):
pub struct CartLineCorrelationDto {
    pub correlation_id: Option<String>,    // first-occurrence client id (ItemInputDto.id)
    pub line_id: String,                   // fresh server-generated cart_items.id
    pub signature: String,
    pub unit_price_paise: i64,             // recomputed server-side
    pub line_total_paise: i64,             // recomputed server-side
}
pub struct CartMutationDto {
    pub action: String,                    // "REPLACED"
    pub cart_version: i64,
    pub resulting_lines: Vec<CartLineCorrelationDto>,
}
// ReplaceCartResponse (new return type for PUT):
pub struct ReplaceCartResponse {
    #[serde(flatten)]
    pub cart: CartResponseDto,             // full fresh cart (existing fields incl. version, items with signatures/pricing)
    pub mutation: CartMutationDto,
}
```

### 3.4 Canonical line signature

`quote_identity::canonical_item_set_string(&[line])` hashed with SHA-256 hex — one shared helper `canonical_line_signature(line: &ParsedCartItem) -> String` next to the existing function. The signature is **content-derived and stable across replaces** for identical configurations (line IDs regenerate; signatures do not), giving local undo a stable correlation handle as accepted in default 2.

### 3.5 HTTP contract

| Interaction | Behavior |
|---|---|
| `GET /api/v1/cart` | Body gains `version` (0 with `cart_id: null`) and per-item `signature`; adds `ETag: "<version>"` header. |
| `PUT /api/v1/cart` (no `If-Match`) | Legacy-allowed during adoption: replace proceeds; returns **201** with `ReplaceCartResponse` (`mutation.action = "REPLACED"`, correlation mapping, `cart_version`, ETag header). |
| `PUT` with `If-Match: "<v>"` where `v == current version` | Replace proceeds; response as above with incremented version. |
| `PUT` with `If-Match` where `v != current version` | `409 CART_VERSION_CONFLICT`; body = error envelope **plus top-level `cart`** with the fresh `CartResponseDto` (current version/items) — same embedding pattern as UD-10's stale-quote body via `ApiError::with_stale_cart(Box<CartResponseDto>)`. Open transaction rolled back before any write: zero residue. |
| `PUT` with malformed `If-Match` (non-numeric/unparseable) | `400 CART_VERSION_INVALID` (plain envelope). |
| `PUT` with `If-Match` on a user with no cart row | Expected version is `0`; a supplied non-zero value is a conflict (fresh cart body embeds the empty-cart `version: 0` state). |

- ETag format: strong quoted `"<version>"` (e.g. `"7"`); `If-Match` parsing strips optional quotes and parses `i64`.
- Permissions unchanged (`cart:manage`); idempotency/checkout/quote contracts untouched; validation (`POST /api/v1/cart/validate`) response gains `version`/`signature` fields only (additive, VAL-01 `cart_id=null` behavior unchanged).

### 3.6 Files touched

| File | Change |
|---|---|
| `rust/crates/pizzora-db/migrations/0012_cart_version_column.sql` (new) | The authorized additive column |
| `src/dto.rs` | `CartResponseDto.version`, `CartItemViewDto.signature`, `CartLineCorrelationDto`, `CartMutationDto`, `ReplaceCartResponse` |
| `src/services/quote_identity.rs` | `canonical_line_signature` helper (reuses the shared canonicalization) |
| `src/services/cart.rs` | Version read/increment in `load_persisted_cart` + `replace_cart`; `If-Match` verification after the row lock and before deletes; correlation/signature/population for the mutation response; three DTO construction sites updated |
| `src/error.rs` | `stale_cart: Option<Box<CartResponseDto>>` + `with_stale_cart` (same embedding render path as `stale_quote`) |
| `src/routes/commerce.rs` | Read `If-Match` via `header_str`; attach `ETag` on GET/PUT responses; pass precondition into the service |
| `src/openapi.rs` | New schemas (`CartMutationDto`, `CartLineCorrelationDto`, `ReplaceCartResponse`), `version`/`signature` fields, `ETag`/`If-Match` documentation, 400/409 cart-version responses |
| `tests/common/m5/fixtures.rs`, `tests/common/m5/contract.rs` | Fixture updates (version/signature fields; UD-11 gap entry → resolved) |
| `src/unit_tests.rs` | DTO round-trips; ETag/If-Match parsing; signature stability/canonicality unit tests |
| `tests/pg18_m5_ud11_cart_versioning.rs` (new) | Live suite below |

## 4. Test plan

Hermetic (new unit + contract assertions):

1. DTO round-trips: `CartResponseDto.version` serde default; `ReplaceCartResponse` flatten shape; `CartMutationDto` mapping entries.
2. ETag format: `"7"` quoting; `If-Match` parse (quoted/unquoted/garbage).
3. Signature: identical configuration → identical signature across differently ordered modifier arrays post-normalization; distinct config → distinct signature; signature equal to the corresponding UD-10 single-line payload-hash component.
4. Correlation semantics: duplicate configurations keep the first occurrence's correlation id.

Live (disposable PG 18.7, serial, fresh `pizzora_it_<12hex>` per test; migration 0012 exercised by `setup_pool()`):

| ID | Case |
|---|---|
| UD11-L01 | First PUT creates the cart: `version=1`, ETag `"1"`, mutation action `REPLACED`, correlation mapping present; GET returns the same version + ETag |
| UD11-L02 | Second PUT **without** `If-Match` succeeds (adoption optional): `version=2` |
| UD11-L03 | PUT with correct `If-Match: "2"` → success, `version=3`, ETag `"3"` |
| UD11-L04 | PUT with stale `If-Match: "1"` → `409 CART_VERSION_CONFLICT`, embedded fresh cart shows `version=3` + current items, **zero residue** (no `cart_items` change beyond the fresh state, no inventory/coupon/slot effects) |
| UD11-L05 | Malformed `If-Match: "abc"` → `400 CART_VERSION_INVALID`, no writes |
| UD11-L06 | Two consecutive no-precondition PUTs (last-writer-wins baseline) both succeed and increment the version — the documented legacy limitation remains until mandatory rollout approval |
| UD11-L07 | Correlation + signature: two input lines (one duplicate config with two different client ids) → mutation maps the first occurrence's id to the merged line; both line ids are fresh UUIDs; identical config re-PUT yields the same signature with a different line id |
| UD11-L08 | Two-device lost-update prevention: device A GETs (v=2), device B PUTs (→v=3), device A PUTs with `If-Match: "2"` → `409` with fresh cart; device A retries with `If-Match: "3"` → success (→v=4) |
| UD11-L09 | `If-Match: "5"` for a user with no cart row → `409` embedding the empty-cart `version: 0` state |
| UD11-L10 | Mutation-response pricing: `unit_price_paise`/`line_total_paise` in `resulting_lines` equal the live quote/checkout recomputation for the same inputs (cross-checked against the Q-1-consistent breakdown) |

## 5. Scope boundaries (non-goals)

- **No durable server undo** (Option C territory — unauthorized); undo remains local-only.
- **No new routes**; no `DELETE /api/v1/cart`; validate/quote/checkout contracts otherwise untouched.
- **No mandatory `If-Match`** — enforcement only after separate rollout approval; no-precondition PUTs keep working (L06 preserves the documented last-writer-wins limitation explicitly).
- **No per-line versions**, no config surface change, no client/UniFFI/Android work (DTOs are not mirrored — verified).
- Exactly one additive migration; existing migrations 0001–0011 remain byte-identical; no shared/production database access (disposable loopback PG only).

## 6. Owner confirm-or-amend parameters

1. Version starts at **1** for a newly created cart; **0** represents "no persisted cart".
2. ETag = strong quoted `"<version>"`.
3. 409 body embeds the **fresh full cart** (`cart` key) exactly like UD-10's stale-quote embedding.
4. Per-item `signature` is exposed on **GET items and the mutation mapping** (alternatively mutation-only to minimize surface).
5. Correlation uses **first-occurrence** semantics after merge (duplicates sum into the first line).
6. Validation (`POST /api/v1/cart/validate`) response also carries `version`/`signature` additively.

## 7. Execution and evidence protocol

1. Owner approves this plan (or an amended version) — recorded in the decision register before implementation.
2. Implementation branch in an isolated worktree; exact HEAD captured before/after; fmt + Clippy `-D warnings`; hermetic workspace; live UD-11 suite serially on disposable PG with environment identity captured; regression suites (cart core, persistence/concurrency, validation, checkout lifecycle/snapshots, UD-10 quote identity) rerun; exact-name DB cleanup to zero `pizzora_it_%`.
3. Independent review (session `w1:p2`) with reproduced evidence before any integration; orchestrator-only merge to `rust-m4-auth`; closeout updates UD-11/T02/T05/T06/T08 records, blockers, milestone, index, status, decision register.
4. M5-T05/T06 lifecycle gaps and worker Phase 2 remain outside this plan's scope.
