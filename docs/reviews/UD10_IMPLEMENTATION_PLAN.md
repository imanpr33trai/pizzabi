# UD-10 Scoped Implementation Plan — Stateless Quote Identity (Option D)

| Field | Value |
|---|---|
| Date | 2026-12-14 |
| Decision basis | UD-10 Option D accepted 2026-12-14 (owner decision register; [owner briefs](UD10_UD11_OWNER_BRIEFS.md)) |
| Baseline | M5 accepted at current scope; T08.2 final matrix **97/0** at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` |
| Status | **PLAN FOR OWNER REVIEW — no implementation started** |
| Persistence | **No quote table. No migration. No new route. No config surface change.** |

## 1. Verified current behavior (code-level)

- `POST /api/v1/pricing/quote` (`rust/crates/pizzora-api/src/routes/commerce.rs:68`, router line 109) requires `cart:manage` and calls `PricingService::quote_price` (`services/pricing.rs:51`).
- `PricingQuoteResponse` (`dto.rs:521`) has items, `fulfillment_type`, `breakdown`, `applied_coupon`, `delivery_zone`, `is_accepting_orders`, `gst_bps` — **no identity fields**.
- Quote input pipeline: `to_core_cart_inputs` → `CartValidation::validate_and_parse_inputs` (modifier ID sets normalized distinct+sorted, `pizzora-core/src/cart_validation.rs:388`) → `merge_duplicate_configurations` (order-insensitive merge key) → catalog/half-and-half checks → core evaluation.
- Checkout (`routes/commerce.rs:80`, `services/checkout.rs`) independently re-merges and reprices submitted items; `compute_request_hash` (`services/checkout.rs:788`) builds a canonical item string (sorted item parts, sorted ID sets) for idempotency only.
- `ApiError::conflict` (409) exists (`error.rs:88`); `header_str` helper exists (`extractors.rs:282`).
- `AppState.config: Arc<AppConfig>` exposes `jwt_secret()` (`pizzora-config/src/lib.rs:449`, Zeroizing, dev default allowed outside production, production rejects weak/dev secrets).
- `pizzora-uniffi` does **not** mirror `PricingQuoteResponse`/`CheckoutRequest`/`CheckoutResponse` (verified by grep) — the DTO change is API-crate-local.
- Existing M5 fixtures explicitly assert the quote response has **no** identity fields (`tests/common/m5/fixtures.rs`, `contract.rs`); those assertions must be updated as part of this work.

## 2. Accepted contract implemented by this plan

Per UD-10 Option D defaults accepted 2026-12-14:

1. **Route authority:** `/api/v1/pricing/quote` remains the only quote-issuing route; `/api/v1/checkout` remains the only verifying route. No alias, no quote-required checkout.
2. **Identity:** server-issued **opaque quote token** (HMAC-SHA256, stateless, no DB) carrying: payload hash, cart binding, issue/expiry times. Idempotency keys remain separate and unchanged.
3. **Freshness:** fixed server-owned TTL `QUOTE_IDENTITY_TTL_SECS = 900` (15 min), compiled constant, no env var. Exact boundary tests.
4. **Binding:** user ID + persisted-cart fingerprint (cart `id` + `updated_at` micros, or `none` when no cart row) + canonical merged item-set/modifier signature normalized identically to the core merge key. Fulfillment type, address, pincode, and coupon are **not** part of the identity; checkout repricing already re-validates them, so the identity guards item-set staleness exactly as accepted.
5. **Stale response:** `409` with error code `QUOTE_STALE`, message, **and an embedded fresh quote**; no order/payment/inventory/coupon/slot residue (verification runs before any write).
6. **Checkout verification:** optional. Absent token → legacy behavior, unchanged. Supplied token → verify strictly.
7. **Persistence:** signed stateless token only. No table, no migration.

## 3. Exact contract

### 3.1 Token format (opaque, stateless)

```
qz1.<base64url(payload JSON)>.<base64url(HMAC-SHA256(qz1.<payload>))>
```

Payload JSON fields: `v:1`, `sub` (user UUID), `ph` (hex SHA-256 of the canonical merged item-set string), `cfp` (cart fingerprint: `<cart_id>:<updated_at_unix_micros>` or `none`), `iat`, `exp` (Unix seconds). Constant-time tag comparison on verify.

Signing secret: existing `config.jwt_secret()`. Secret rotation invalidates outstanding tokens (acceptable: TTL is 15 min; auth secret rotation already invalidates sessions). No new env var, no config schema change.

### 3.2 Canonical item-set hash (single source of truth)

Extract the item-canonicalization in `services/checkout.rs::compute_request_hash` into a shared helper, e.g. `quote_identity::canonical_item_set_hash(merged: &[ParsedCartItem]) -> Result<String, ApiError>`, reusing the exact existing format (sorted item parts, sorted ID sets, `none` for absent IDs). Checkout's `compute_request_hash` and the quote identity both call it so the two cannot drift.

### 3.3 Quote response addition

```rust
pub struct QuoteIdentityDto {          // dto.rs
    pub quote_id: String,              // the full opaque token "qz1.…"
    pub payload_hash: String,          // hex SHA-256 (observability; token remains authoritative)
    pub issued_at: String,             // RFC3339
    pub expires_at: String,            // RFC3339
}
// PricingQuoteResponse gains:
pub quote_identity: QuoteIdentityDto,  // always present on 200; breaks nothing (UniFFI does not mirror this DTO)
```

### 3.4 Checkout verification (`X-Quote-Token` header)

`checkout` route reads `X-Quote-Token` via `header_str` and passes `Option<&str>` into `CheckoutService::checkout`. Verification order: after idempotency-key parsing, **before any DB write**:

| Case | Result |
|---|---|
| Token absent | Legacy path, unchanged (no verification). |
| Malformed / bad HMAC / wrong `sub` / unknown `v` | `400 QUOTE_INVALID` (plain envelope). |
| `now >= exp` | `409 QUOTE_STALE`. |
| Cart fingerprint mismatch (cart created/mutated/replaced/deleted since quote) | `409 QUOTE_STALE`. |
| Canonical item-set hash of checkout's merged items ≠ token `ph` | `409 QUOTE_STALE`. |
| All match | Proceed; behavior otherwise unchanged. |

**409 body:** `QuoteStaleConflict` = standard error envelope (`error.code = "QUOTE_STALE"`, correlation id) plus `quote: PricingQuoteResponse` freshly computed by `PricingService::quote_price` from a `PricingQuoteRequest` reconstructed from the checkout body (items, `fulfillment_type`, `address_id`, `coupon_code`; `pincode: None`). If the fresh quote computation itself errors (e.g. `CART_ITEMS_UNAVAILABLE`), that more-informative error is returned instead (still no residue — nothing was written).

### 3.5 Files touched

| File | Change |
|---|---|
| `src/dto.rs` | `QuoteIdentityDto`; `PricingQuoteResponse.quote_identity`; `QuoteStaleConflict` schema type |
| `src/services/quote_identity.rs` (new) | sign/verify, canonical item-set hash, TTL const, cart fingerprint |
| `src/services/mod.rs` | module registration |
| `src/services/pricing.rs` | issue identity on 200 quotes |
| `src/services/checkout.rs` | reuse canonical hash; verify token; build `QuoteStaleConflict` |
| `src/routes/commerce.rs` | read `X-Quote-Token`, pass through |
| `src/openapi.rs` | `QuoteIdentityDto`, response field, checkout header param, 400/409 responses, `QuoteStaleConflict` |
| `tests/common/m5/fixtures.rs`, `tests/common/m5/contract.rs` | replace "no identity fields" assertions with presence/shape assertions |
| `src/unit_tests.rs` | sign/verify, tamper, hash canonicality, expiry boundary, fingerprint unit tests |
| `tests/pg18_m5_ud10_quote_identity.rs` (new) | live suite below |

## 4. Test plan

Hermetic (new unit + contract assertions):
1. Round-trip sign/verify; bit-flip tamper → invalid.
2. Item reorder / modifier reorder → identical canonical hash post-merge; distinct config → distinct hash.
3. Expiry boundary: valid at `exp-1`, stale at `exp` (injected clock).
4. Cart fingerprint: `none` vs row; change in `id`/`updated_at` → mismatch.
5. Commerce contracts: quote 200 carries `quote_identity` with matching shape; fixtures updated.

Live (disposable PG 18.7, serial, fresh `pizzora_it_<12hex>` per test):

| ID | Case |
|---|---|
| UD10-L01 | quote → checkout with matching token → `201/200`, order created |
| UD10-L02 | no token → legacy `201/200` (compat preserved) |
| UD10-L03 | quote → `PUT /api/v1/cart` mutates cart → checkout with old token → `409 QUOTE_STALE`, **zero** orders/coupon redemptions/slot reservations/inventory deltas |
| UD10-L04 | quote → checkout with different item set → `409 QUOTE_STALE`, no residue |
| UD10-L05 | expired token (forced `exp`) → `409 QUOTE_STALE` with embedded fresh quote (fields verified) |
| UD10-L06 | malformed token → `400 QUOTE_INVALID`, no residue |
| UD10-L07 | token of another user → `400 QUOTE_INVALID`, no residue |
| UD10-L08 | fresh quote embedded in the 409 is usable: its `quote_id` → checkout → `201/200` |
| UD10-L09 | same token used twice for two successful checkouts (both valid, idempotency keys separate) — identity does not consume state |
| UD10-L10 | idempotent replay with token still behaves as today (`idempotent_replay=true`) |

## 5. Scope boundaries (non-goals)

- No quote table, migration, schema, or index change (UD-11's authorized version column is a **separate** UD-11 task, not this one).
- No new route; no route alias; no quote-required checkout; no client/UniFFI/Android work.
- No config surface change (reuses `jwt_secret`); no new error envelope redesign (additive `QUOTE_STALE`/`QUOTE_INVALID` codes + one response schema).
- No change to idempotency hash semantics, permissions, Q-1/Q-2/Q-3/B-20/D-01 behavior, or quote's stateless pricing.
- Checkout without token keeps today's exact behavior byte-for-byte.

## 6. Owner confirm-or-amend parameters

Defaults below implement the accepted Option D; amend any before implementation:

1. TTL = **900 s**, compiled constant.
2. Token transport = **`X-Quote-Token` request header** on checkout.
3. Malformed/foreign-user token = **400 `QUOTE_INVALID`** (not silently ignored).
4. Cart mutation between quote and checkout **invalidates** the quote (binding is strict, per accepted default #4).
5. Signing secret = **reuse `jwt_secret`** (no new secret surface).
6. 409 body embeds a fresh quote; if the fresh quote errors, that error is returned.

## 7. Execution and evidence protocol

1. Owner approves this plan (or an amended version) — approval is recorded in the decision register before implementation.
2. Implementation branch; exact HEAD captured before/after; fmt + Clippy `-D warnings`; hermetic workspace; focused commerce contracts; live UD10 suite serially on disposable PG with environment identity captured; exact-name DB cleanup to zero `pizzora_it_%`.
3. Independent review (session `w1:p2`) with reproduced evidence before any integration; orchestrator-only merge to `rust-m4-auth`; closeout updates UD-10/T04/T07/T08 records, blockers, milestone, index, status, decision register.
4. UD-11 planning proceeds separately after UD-10 implementation; no bundling.
