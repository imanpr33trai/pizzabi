# UD-10 / UD-11 Owner Decision Briefs

| Field | Value |
|---|---|
| Date | 2026-12-14 |
| Baseline | M5 accepted at current scope in `docs/reviews/M5_OWNER_ACCEPTANCE.md`; final matrix `97/0` at `4e29d7f2c332a0c49e9e04a9dc911859c7563424` |
| Authority | `docs/RUST_PORT_M5_COMMERCE_PLAN.md` §§7–8 and `docs/roadmap/tasks/UD-10.md`, `UD-11.md` |
| Status | **DECISION BRIEFS ONLY — no implementation authorized by this document.** |

## 1. UD-10 — Quote identity and stale handling

### Verified current behavior

- `POST /api/v1/pricing/quote` is stateless and requires `cart:manage`.
- The response contains items, fulfillment, breakdown, coupon, zone, store flags, and GST, but no quote ID, payload hash, generation, issue/expiry metadata, or session/cart binding.
- Checkout independently reprices submitted items and uses its own idempotency request hash. That hash is not a quote identity.
- Server repricing prevents client price spoofing but cannot detect a stale displayed quote.

### Options

| Option | Contract | Consequence |
|---|---|---|
| A — retain stateless quotes | Keep current behavior and record an accepted temporary limitation. | No migration or client change. “No stale quote without approved policy” remains open as an explicit limitation. |
| B — server-issued quote ID + canonical payload hash + TTL | Traceable identity and simple expiry; checkout can verify quote presence/age. | Requires identity/transport/storage choices and a freshness policy. |
| C — monotonic quote generation bound to user/cart/item-set | Reject stale checkout with `409` plus a fresh quote. | Requires version semantics, invalidation on cart mutation, and client handling. |
| D — combine B + C behind one authoritative quote route | Strongest identity, freshness, and binding. | Largest contract surface and compatibility/migration decisions. |

### Proposed decision D defaults (only if explicitly selected)

1. **Route authority:** `/api/v1/pricing/quote` remains the only quote route; no builder alias or compatibility layer.
2. **Identity:** server-issued opaque quote ID plus canonical payload hash/generation; request idempotency keys remain separate.
3. **Freshness:** fixed server-owned TTL with exact boundary tests; no sliding window.
4. **Binding:** user ID + persisted cart identity + canonical submitted item-set/modifier signature, normalized identically to the core merge key.
5. **Stale response:** `409` with a fresh quote and no order/payment/inventory/coupon/slot residue.
6. **Checkout:** optional verification when an identity is supplied; do not require identity for legacy checkout clients.
7. **Persistence:** signed/stateless identity only. **No quote table or migration** unless separately approved later.

### Owner decision required

Choose A/B/C/D and, if not A, confirm or amend the defaults above. Any quote table, mandatory checkout identity, route alias, or client rollout requires separate explicit approval.

## 2. UD-11 — Cart identity, versioning, mutation responses, and undo

### Verified current behavior

- `PUT /api/v1/cart` replaces the whole cart in a transaction with `FOR UPDATE`.
- It deletes and regenerates item UUIDs on every replace and returns only cart ID, items, totals, availability, and `updated_at`.
- There is no version/revision/ETag or `If-Match` precondition. Writers serialize on the row lock, but the last writer wins.
- There is no mutation action, resulting line ID, or version in the response. Android undo is local/in-memory.

### Options

| Option | Contract | Consequence |
|---|---|---|
| A — current replace semantics | Document last-writer-wins and local undo limitations. | No migration; lost updates and stale IDs remain possible. |
| B — server IDs + correlation keys + version/`If-Match` + `409` + mutation response + local undo | Prevents lost updates and supports correlation while keeping current undo local. | Requires DTO/schema additions and staged client migration. |
| C — B plus durable one-shot server undo tokens | Durable undo across process death. | Requires new state, token lifecycle, retention/authorization rules, and migration. |
| D — defer cart integration | Avoids contract risk. | Leaves cart integration blocked; not recommended. |

### Proposed decision B defaults (only if explicitly selected)

1. **Line identity:** server-generated line IDs are canonical; client IDs are correlation keys only.
2. **Signature:** modifier-inclusive canonical signature using the same normalization as the core merge key.
3. **Version:** cart version exposed as ETag/`If-Match`; per-line version optional only if later approved.
4. **Stale write:** `409` with fresh cart; missing/invalid precondition uses the same accepted response shape.
5. **Mutation response:** action, resulting line ID, cart version, recomputed unit price, line totals.
6. **Undo:** local-only for B. Durable server undo requires separately selecting C and approving its token lifecycle.
7. **Route:** existing `PUT /api/v1/cart` remains the only mutation route; no new route.
8. **Legacy behavior:** version/`If-Match` optional during staged adoption; mandatory preconditions only after explicit rollout approval.
9. **Persistence:** any version column is an **additive migration requiring separate owner approval**; existing migrations remain immutable.

### Owner decision required

Choose A/B/C/D and, if not A, confirm or amend the defaults above. Durable undo, a new mutation route, version columns, or mandatory `If-Match` each require separate explicit approval and safe forward/rollback evidence.

## 3. Implementation boundaries after a decision

A selected option is not an implementation instruction by itself. After an explicit decision, the orchestrator must produce a scoped implementation plan with:

- exact DTO/header/error/persistence contract;
- required tests and deterministic concurrency cases;
- any separately approved additive migration and forward/rollback evidence;
- staged client compatibility and rollout requirements;
- exact-HEAD verification before any completion claim.

No implementation is authorized by these briefs.
