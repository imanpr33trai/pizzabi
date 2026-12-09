# M5-T02 — CART-03/CART-04 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch | `rust-m4-auth` |
| Starting HEAD | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Assigned scope | **M5-CART-03 and M5-CART-04 only** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed only within the explicit Session 4 slot on disposable PostgreSQL 18.7; cleanup verified and slot ready for release** |
| Production changes | **None** |
| UD-11 / B-20 | **Unchanged; no decision, approval, or remediation claimed** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_cart_persistence_concurrency.rs` — new ignored live suite.
- `docs/reviews/M5_CART_03_04_IMPLEMENTATION_REPORT.md` — this evidence record.

Session 1 owns CART-01/CART-02 and `pg18_m5_cart_core.rs`. That file, shared `tests/common/mod.rs`, production code, migrations, other reports, and roadmap records were not edited by this session.

## 2. Authored coverage

| Scenario | Test | Authored assertions | Live result |
|---|---|---|---|
| M5-CART-03 | `pg18_m5_cart03_modifier_round_trip_merge_identity_and_regenerated_ids` | Real `PUT` then `GET`; reordered and duplicate ID arrays merge to quantity 3; a cheese-distinct configuration remains a separate line; crust, extra toppings, cheese, sauce, standard toppings, half-and-half IDs and resolved views; canonical response wire names; independent totals/counts; direct `carts`, `cart_items`, and `cart_item_toppings` assertions; second `PUT` regenerates all item IDs as current behavior only | **PASS in both authorized serial runs** |
| M5-CART-04 | `pg18_m5_cart04_concurrent_whole_cart_put_never_interleaves_lines` | Existing cart row established before racing; three barrier-coordinated two-writer rounds; fixed, distinct complete A/B payloads; both HTTP responses validated; final `GET` and DB rows must match exactly one complete payload; line IDs must match the observed winning HTTP response and be disjoint from the loser; no partial/interleaved configurations | **PASS in both authorized serial runs; repeat winners B, A, A** |

### CART-03 independent pricing vector

- Variant `30000` + crust `5000`.
- Half bases: left `43000`, right `44000`; average `43500`.
- Surcharge `4000` + primary cheese `2000` + sauce `1500` + selected non-default standard topping `900` = unit `51900`.
- Reordered duplicate lines merge to quantity 3: line total `155700`.
- Alternate cheese adds `500`: second line unit/total `52400`, quantity 1.
- Cart subtotal `208100`; total item count `4`; all lines available with no issues.
- The selected default standard topping is returned with its canonical fields but contributes zero, as required by the existing pricing contract.

### CART-04 complete-payload vectors

| Payload | Lines | Subtotal | Total item count |
|---|---|---:|---:|
| A | Plain quantity 2 at `35000`; seeded-topping quantity 3 at `40000` | `190000` | `5` |
| B | Second-topping quantity 5 at `38000`; two-topping quantity 7 at `43000` | `491000` | `12` |

The test does not require a particular winner. It identifies the observable winner from the final DB configuration, requires final HTTP state to equal that writer's complete response, and prints the winner for each round. This records current last-writer-wins behavior without treating it as stale-write protection or UD-11 approval.

## 3. Hermetic verification

Commands are run from `rust/` with the pinned `RUSTUP_TOOLCHAIN=1.88.0`. No command in this section executes an ignored live test or connects to PostgreSQL.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS — final exit 0** |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **PASS — 17 passed / 0 failed / 0 ignored** |
| `cargo test -p pizzora-api --test pg18_m5_cart_persistence_concurrency --all-features --locked --no-run` | **PASS — final compile-only exit 0; no test executed** |
| `cargo clippy -p pizzora-api --test pg18_m5_cart_persistence_concurrency --all-features --locked -- -D warnings` | **PASS — final exit 0, no warnings/errors; lint/compile only** |

The initial formatting check identified formatting only in the new suite; `rustfmt` was applied to that file with `skip_children=true`. The first compile emitted one unused test-fixture-field warning, and the first Clippy run additionally identified two elidable test-helper lifetimes. Those local authoring issues were corrected before the final passing runs above. No production or shared-file change was made.

## 4. Authorized live execution record

### 4.1 Exact HEAD and environment

| Item | Verified value |
|---|---|
| HEAD before and after all runs | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Branch | `rust-m4-auth` |
| Toolchain | `RUSTUP_TOOLCHAIN=1.88.0` |
| Database | PostgreSQL `18.7` (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; admin database `pizzora_admin`; role `pizzora_it_admin` (`SUPERUSER`, login); disposable `pizzora_it_%` databases only |
| Test `DATABASE_URL` | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Initial pre-flight | Zero `pizzora_it_%` databases; zero active non-idle sessions excluding the inspection backend; no competing session |
| Inter-run pre-flights | Zero active non-idle sessions. The only inventories were new databases owned by this run: `pizzora_it_ef1cca4e46ba` after the first assigned-suite run and `pizzora_it_c5b16caa46c8` after the regression run |

No historical or production rows were used. Every test created its own migrated database through `setup_pool()`, seeded fresh catalog/auth fixtures, and ran with `--test-threads=1`.

### 4.2 Exact commands and results

All commands were executed from `/workspace/pizzabi/rust`.

| Command | Exact result |
|---|---|
| `RUSTUP_TOOLCHAIN=1.88.0 DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_persistence_concurrency --all-features --locked -- --ignored --test-threads=1` | **PASS — 2 passed / 0 failed / 0 ignored**, 1.08 s. Both `pg18_m5_cart03_modifier_round_trip_merge_identity_and_regenerated_ids` and `pg18_m5_cart04_concurrent_whole_cart_put_never_interleaves_lines` passed individually |
| `RUSTUP_TOOLCHAIN=1.88.0 DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 0.74 s |
| `RUSTUP_TOOLCHAIN=1.88.0 DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin' cargo test -p pizzora-api --test pg18_m5_cart_persistence_concurrency --all-features --locked -- --ignored --test-threads=1 --nocapture` | **PASS repeat — 2 passed / 0 failed / 0 ignored**, 1.08 s; emitted the current-ID observation and winner sequence below |
| `RUSTUP_TOOLCHAIN=1.88.0 cargo fmt --all -- --check` | **PASS — exit 0** |
| `RUSTUP_TOOLCHAIN=1.88.0 cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0**, no warnings/errors |
| `RUSTUP_TOOLCHAIN=1.88.0 cargo test --workspace --all-features --locked` | **PASS — 155 passed / 0 failed / 67 ignored across 41 test-result groups**; the new target contributed exactly +2 ignored tests and +1 group over Session 1's `155/0/65/40` baseline. No ignored test ran in this command |
| `git diff --check` | **PASS — exit 0** |

### 4.3 CART-03 observed HTTP and DB evidence

- The initial `PUT` and subsequent `GET` returned identical raw JSON and typed `CartResponseDto` values: two persisted configurations, subtotal `208100`, total item count `4`, `all_available=true`, `unavailable_count=0`, no line issues, and RFC3339 `updated_at`.
- The reordered duplicate arrays, including repeated IDs, merged to quantity `3`. Changing only `cheese_id` retained a separate quantity-`1` line, proving modifier-inclusive merge identity at the live HTTP/DB boundary.
- The round-trip asserted canonical top-level and line wire fields for `product_id`, `variant_id`, `crust_id`, `toppings[].topping_id`, `cheese.cheese_id`, `sauce.sauce_id`, `standard_toppings[].standard_topping_id`, `half_and_half.half_and_half_config_id`, `left_topping_ids`, `right_topping_ids`, resolved `left_toppings`/`right_toppings`, surcharge, prices, availability, totals, and counts.
- Standard-topping assertions covered catalog order, selected/default state, `is_removed=false`, availability, and the zero-price contribution of the selected default row. Half-and-half assertions covered normalized left/right arrays and resolved topping views. The independent prices in §2 matched exactly.
- Direct DB assertions found exactly one cart for the customer and exactly two `cart_items` configurations. `cart_item_toppings` plus every additive modifier column matched the normalized expected configurations; DB line IDs matched the HTTP line IDs.
- After a second identical whole-cart `PUT`, the second `GET` again matched the `PUT`, totals remained `208100`/`4`, and the new line-ID set was disjoint from both the first response's IDs and the T08.1 client ID. This is **current regenerated-ID behavior only**, not a UD-11 decision.

### 4.4 CART-04 observed race and DB invariants

Each of three rounds in each suite execution coordinated distinct complete A/B requests with a Tokio barrier after first establishing the cart row. For every round:

1. Both HTTP `200` responses independently matched their own complete two-line payload and expected totals (`190000`/`5` for A; `491000`/`12` for B).
2. The final DB configuration matched **exactly one** payload (A XOR B), with exactly two item rows and matching relational topping rows and modifier columns—never a partial or interleaved configuration.
3. Final `GET` raw JSON equaled the observable winning writer's response, including totals and line IDs. The database line-ID set equaled final `GET` and was disjoint from the losing response's IDs.
4. The final cart ID, line count, and complete configuration matched DB rows; final HTTP availability, subtotal, and item count matched the selected payload's independent expectations.

The `--nocapture` repeat recorded winners **round 0 = B, round 1 = A, round 2 = A**. Both runs passed all three rounds. This demonstrates current whole-payload atomicity under the tested race; the varying winner is compatible with serialized last-writer-wins. It is **not** evidence or acceptance of stale-write protection, versioning, `If-Match`, or UD-11 approval.

### 4.5 Cleanup and slot release

| Step | Evidence |
|---|---|
| Final live leftover inventory | Exactly one new owned database: `pizzora_it_17a0b684f3dd`; zero active non-idle sessions |
| Exact manual cleanup | `DROP DATABASE "pizzora_it_17a0b684f3dd";` returned `DROP DATABASE` |
| Earlier owned databases | The serial isolated-test harness removed earlier owned leftovers during subsequent `setup_pool()` calls; no other session's database was targeted manually |
| Final inventory | **Zero** `pizzora_it_%` databases; **zero** active non-idle sessions excluding the inspection backend |
| Shared objects preserved | Cluster `18/main` remains `online`; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work and cleanup are complete; the Session 4 live slot is released with the completion notice to `w1:p3` |

## 5. Current-behavior boundaries and limitations

- Regenerated cart item IDs are recorded solely as observed current behavior. No stable-ID or mutation-correlation contract is inferred.
- Concurrent replacement is evidence about atomic whole-payload persistence only. It is **not** acceptance of last-writer-wins, optimistic concurrency, stale-write rejection, or UD-11.
- No version, ETag, `If-Match`, `409` stale-write, mutation-action, durable undo, schema, migration, or client behavior was added.
- B-20.1/B-20.2 behavior remains unchanged. CART-03 uses the currently supported exact configured half arrays and does not claim the separate parity gate.
- No T03 validation scope, CART-01/CART-02 scope, or other roadmap task is claimed.
- No production defect was proven by the authorized runs, and no production code was changed. These results cover the asserted current contract only; they do not self-accept the package or close the independent-review and UD-11 gates.
