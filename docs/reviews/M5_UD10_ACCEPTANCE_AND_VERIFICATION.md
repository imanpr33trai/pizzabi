# UD-10 Acceptance and Verification — Stateless Quote Identity (Option D)

| Field | Value |
|---|---|
| Date | 2026-12-14 |
| Task | UD-10 — quote identity and stale-quote protection |
| Decision basis | Option D accepted 2026-12-14; scoped plan approved as written with all six parameters |
| Implementation | `1c0266fd96ef7b3a098d75fe9b630c11bf33ba9e` on `ud10-quote-identity` |
| Independent review | **ACCEPT** — [M5_UD10_INDEPENDENT_REVIEW.md](M5_UD10_INDEPENDENT_REVIEW.md); no P0/P1, two P3 records |
| Integration merge | `127ca1b56c0935eb61a0be323e2ca9cdc50caacb` on `rust-m4-auth` |
| Status | **UD-10 COMPLETED at merged HEAD `127ca1b`**; QUOTE-04 resolved; M5-T04 and M5-T07 closed by this work |

## 1. What was implemented

- **Opaque stateless identity:** `qz1.<base64url(payload)>.<base64url(hmac)>` tokens signed with HMAC-SHA256 over the configured `jwt_secret`; payload carries version, user, canonical item-set hash, persisted-cart fingerprint, issue/expiry. No quote table, no migration, no new route, no config change.
- **Fixed TTL:** `QUOTE_IDENTITY_TTL_SECS = 900` compiled constant with exact boundary tests (valid at `exp−1`, stale at `exp`).
- **Binding:** user ID + persisted-cart fingerprint (`carts.id` + `updated_at` unix micros, or `none` without a cart row) + canonical merged item-set hash normalized identically to the core merge key. Fulfillment/address/coupon are deliberately excluded per the accepted default; checkout repricing re-validates them.
- **Single canonicalization source:** the item-set canonical string was extracted from checkout's `compute_request_hash` into `quote_identity::canonical_item_set_string`, so the quote payload hash and the idempotency request hash cannot drift; checkout hash output is byte-identical to the pre-change baseline.
- **Checkout verification (optional):** `X-Quote-Token` header, verified after the idempotency replay check and before any write. Malformed/unverifiable/foreign-user tokens → `400 QUOTE_INVALID`; expired, cart-mismatched, or item-set-mismatched tokens → `409 QUOTE_STALE` with a freshly computed quote embedded beside the error envelope. Absent/blank tokens keep legacy behavior; idempotent replays return `200` with `idempotent_replay=true` unchanged.
- **OpenAPI:** `QuoteIdentityDto` and `QuoteStaleConflict` schemas, quote 200 identity documentation, checkout `X-Quote-Token` parameter and 400/409 responses.

## 2. Verification evidence

### Orchestrator verification at implementation HEAD `1c0266f`

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: 0 errors.
- Hermetic workspace: **158 passed / 0 failed / 124 ignored** (prior 155/0/114 + 3 new UD-10 unit tests + 10 new ignored UD-10 live tests).
- Live serial on disposable PostgreSQL 18.7 (`pizzora_it_%` create/drop only, environment identity captured): UD-10 suite **10/0** (L01 matching-token success, L02 legacy no-token, L03 cart-mutation staleness with zero residue, L04 item-set staleness, L05 expired token with usable embedded fresh quote, L06 malformed token, L07 foreign-user token, L08 stateless multi-checkout reuse, L09 idempotent replay, L10 tampered token).
- Focused regressions all green: quote core **2/0**, quote/checkout consistency **3/0**, Q-1 **3/0**, Q-2 **1/0**, B-20.1 **4/0**, B-20.2 **2/0**, cart core **2/0**, cart persistence/concurrency **2/0**, zero-total **6/0**, Q-3 **3/0**, checkout snapshots **4/0**, idempotency residue **3/0**, checkout lifecycle **2/0**, inventory race **3/0**, phase-8 reorder **6/0**, HTTP contracts **17/0**.
- Exact-name DB cleanup: zero `pizzora_it_%` databases and zero active non-idle sessions after runs.

### Orchestrator verification at merged HEAD `127ca1b`

- fmt/Clippy clean; hermetic workspace **158/0/124**.
- Live merged-state: UD-10 **10/0**, quote core **2/0**, quote/checkout consistency **3/0**, checkout lifecycle **2/0**; zero `pizzora_it_%` databases after exact-name cleanup.

## 3. Review evidence

The independent reviewer reproduced fmt/Clippy (both **PASS**), the pizzora-api hermetic scope (**50/0/32** as run), the UD-10 live suite (**10/10**), and eight regression suites, and performed adversarial validation covering tampering, TTL boundaries, cross-user tokens, cart-fingerprint transitions, hash-drift impossibility, residue, replay precedence, embedded-fresh-quote reuse, legacy behavior, and UniFFI non-impact. Verdict: **ACCEPT** with two P3 records retained (contract-route `error_codes` documentation gap; OpenAPI-only `QuoteStaleConflict` schema).

## 4. Acceptance consequences

- **UD-10 is `COMPLETED`.** QUOTE-04 (quote identity/TTL/binding/stale behavior) is satisfied under the accepted Option D contract.
- **M5-T04 is `COMPLETED`**: QUOTE-01–03 were already accepted; QUOTE-04 is now satisfied and verified.
- **M5-T07 is `COMPLETED`**: CHK-01–06, Q-3, B-20 evidence, D-01 ZT-A, and UD-10 quote verification are all accepted; D-02 keeps worker expiry closed at Phase 1 by owner decision.
- M5-T05/T06 remain `IN_PROGRESS` solely for the separately authorized CPN-05/SLOT-04 expiry-release assertions. M5-T08 remains `PLANNED` pending T05/T06 and UD-11. UD-11 (Option B, migration authorized) remains open for scoped implementation planning.
- The retained P3 records do not gate this acceptance.
