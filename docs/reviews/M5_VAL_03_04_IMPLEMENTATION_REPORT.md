# M5-T03 — VAL-03/VAL-04 Implementation and Verification Report

| Field | Value |
|---|---|
| Session | Session 4 / second implementation agent (`w1:p5`) |
| Branch / HEAD | `rust-m4-auth` / `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Assigned scope | **M5-VAL-03 and M5-VAL-04 only** |
| Status | **IMPLEMENTATION AND AUTHORIZED LIVE VERIFICATION COMPLETE — INDEPENDENT REVIEW PENDING; NOT SELF-ACCEPTED** |
| Live database access | **Completed only within the explicit Session 4 slot on disposable PostgreSQL 18.7; cleanup verified and slot ready for release** |
| Production/shared changes | **None** |
| B-20 / UD-10 / UD-11 | **Unchanged; no parity, decision, or approval claimed** |

## 1. Exclusive deliverables

- `rust/crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs`
- `docs/reviews/M5_VAL_03_04_IMPLEMENTATION_REPORT.md`

Session 1 owns VAL-01/02. Its files, shared helpers, production code, migrations, other suites/reports, and roadmap documents were not edited. VAL-05 and T04 are not started.

## 2. Authored coverage

| Scenario | Test | Authored proof | Live result |
|---|---|---|---|
| VAL-03 full persistence | `pg18_m5_val03_phase8_modifiers_persist_and_resolve_through_put_get` | Real `PUT`/`GET`; canonical wire names and resolved crust, topping, cheese, sauce, standard-topping, and half-and-half views; independent totals; direct cart/item/topping-row equality | **PASS** |
| VAL-03 legacy defaults | `pg18_m5_val03_legacy_omitted_fields_keep_defaults_without_modifiers` | Raw JSON omits Phase 8 keys; available modifiers are not selected implicitly; base crust/topping price remains canonical; resolved standard catalog rows are distinguished from persisted selection; DB modifier columns/arrays remain null/empty | **PASS** |
| VAL-04 feature flags | `pg18_m5_val04_feature_disabled_write_and_read` | Separate process per disabled feature; canonical `400 FEATURE_DISABLED` and message; pre-existing modifier remains readable; rejected replacement leaves item rows, toppings, modifier columns, line IDs, and `updated_at` unchanged | **PASS independently for cheese, sauce, standard toppings, and half-and-half** |

The full-modifier vector has unit price `51900`: half bases `43000` and `44000`, average `43500`, plus surcharge `4000`, cheese `2000`, sauce `1500`, and non-default standard topping `900`. The selected default standard topping contributes zero. VAL-03 uses quantity 2 for subtotal/count `103800`/`2`; VAL-04 uses quantity 1. The legacy vector is quantity 2 at `40000`, subtotal/count `80000`/`2`.

## 3. Safe environment-isolation convention

The production flag reader uses `Phase8FeatureFlags::from_env()`. `TestServer::spawn_with_options` builds an `AppConfig` env map but does not itself isolate that global reader. Therefore this suite does **not** use per-server overrides to claim isolation and never calls `std::env::set_var` or `remove_var`.

Instead:

1. VAL-03 runs in its own test process with all four flags explicitly `true` and filter `pg18_m5_val03`.
2. VAL-04 runs four separate processes with filter `pg18_m5_val04_feature_disabled_write_and_read`. Exactly one flag is `false`; the other three are explicitly `true`.
3. `selected_feature_from_process()` validates that contract before `setup_pool()` creates a database. Missing, non-`true`/`false`, all-enabled, or multiply-disabled configuration fails before DB setup.
4. Each process runs one filtered VAL-04 test with `--test-threads=1`; cases are never parallel and never share a process with VAL-03 or another suite. Process exit prevents leakage.

Command convention used for the authorized runs (full executed commands and results are in §6.2):

```bash
# VAL-03: all enabled, both tests in one serial process.
PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true \
PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true \
cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val03 \
  --all-features --locked -- --ignored --test-threads=1

# VAL-04: repeat in a fresh process for each single disabled flag.
PIZZORA_FEATURE_CHEESE=false PIZZORA_FEATURE_SAUCE=true \
PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true \
cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val04_feature_disabled_write_and_read \
  --all-features --locked -- --ignored --test-threads=1 --nocapture
```

For the remaining VAL-04 cases, only the selected variable changes to `false` and all others stay `true`: sauce, standard toppings, then half-and-half. No harness change is needed and no BLOCKED condition exists at authoring time.

## 4. Read and rejection behavior under a disabled flag

Before the rejected write, the test creates a valid cart using only enabled features, then uses test-only SQL to restore the selected modifier as pre-existing persisted state. This models data written before the flag was disabled. `GET /api/v1/cart` must continue to return that complete modifier and its resolved view. The subsequent full `PUT` must fail with the selected canonical feature error, and a direct before/after snapshot plus a second `GET` must be unchanged.

The test does not execute `POST /api/v1/cart/validate`, quote, or checkout; those belong to other packages/tasks. No cross-entry-point or B-20 claim is made.

## 5. Hermetic verification

Commands run from `rust/` with `RUSTUP_TOOLCHAIN=1.88.0`. None executes an ignored live test or accesses PostgreSQL.

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS — final exit 0 after Session 1 completed its own file; the initial authoring-time external-only failure was not edited by this session** |
| `rustfmt --check --edition 2021 --config skip_children=true crates/pizzora-api/tests/pg18_m5_validation_persistence_flags.rs` | **PASS — exit 0 for the exclusive assigned suite** |
| `cargo test -p pizzora-api --test m5_commerce_contracts --all-features --locked` | **PASS — 17 passed / 0 failed / 0 ignored** |
| `cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags --all-features --locked --no-run` | **PASS — final compile-only exit 0; no test executed** |
| `cargo clippy -p pizzora-api --test pg18_m5_validation_persistence_flags --all-features --locked -- -D warnings` | **PASS — exit 0, no warnings/errors; compile/lint only** |

The initial workspace format output contained assigned-file formatting, which was fixed only with single-file `rustfmt` and `skip_children=true`; its remaining output at that time belonged exclusively to Session 1's active suite. Session 1 later completed its own formatting, and the final workspace format gate passed without this session editing Session 1's file. One unused private test helper found during compile-only authoring was removed before the final clean compile and Clippy runs.

## 6. Authorized live execution and cleanup record

### 6.1 Environment and pre-flight

| Item | Verified value |
|---|---|
| HEAD before and after | `920f9418af5453ace2178dab0d1dd2b742071b71` |
| Branch / toolchain | `rust-m4-auth` / `RUSTUP_TOOLCHAIN=1.88.0` |
| Database | PostgreSQL `18.7` (`Ubuntu 18.7-1.pgdg24.04+5`), cluster `18/main`, port `5432`, status `online` |
| Boundary | Loopback `127.0.0.1`; `pizzora_admin`; `pizzora_it_admin` with `SUPERUSER`/login; fresh disposable `pizzora_it_%` databases only |
| Test URL | `postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin` |
| Initial pre-flight | Zero `pizzora_it_%` databases and zero active non-idle sessions excluding the inspection backend |
| Between-process pre-flights | Zero active non-idle sessions each time; each inventory contained only one new database owned by this run |

All commands ran from `/workspace/pizzabi/rust`. Every live test used migrations `0001`–`0011`, a fresh migrated database, the real router, fresh fixtures, and `--test-threads=1`.

### 6.2 Exact process commands and results

Every live process command in the next table began with the common prefix `RUSTUP_TOOLCHAIN=1.88.0 DATABASE_URL='postgres://pizzora_it_admin:pizzora_it_local_disposable@127.0.0.1:5432/pizzora_admin'`; the remaining text is shown exactly as executed after that prefix.

| Process configuration and command suffix | Exact result |
|---|---|
| `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val03 --all-features --locked -- --ignored --test-threads=1` | **VAL-03 PASS — 2 passed / 0 failed / 0 ignored / 1 filtered out**, 0.97 s. Full-modifier and legacy tests each passed |
| `PIZZORA_FEATURE_CHEESE=false PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val04_feature_disabled_write_and_read --all-features --locked -- --ignored --test-threads=1 --nocapture` | **Cheese PASS — 1 passed / 0 failed / 0 ignored / 2 filtered out**, 0.53 s |
| `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=false PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val04_feature_disabled_write_and_read --all-features --locked -- --ignored --test-threads=1 --nocapture` | **Sauce PASS — 1 passed / 0 failed / 0 ignored / 2 filtered out**, 0.53 s |
| `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=false PIZZORA_FEATURE_HALF_AND_HALF=true cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val04_feature_disabled_write_and_read --all-features --locked -- --ignored --test-threads=1 --nocapture` | **Standard toppings PASS — 1 passed / 0 failed / 0 ignored / 2 filtered out**, 0.53 s |
| `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=false cargo test -p pizzora-api --test pg18_m5_validation_persistence_flags pg18_m5_val04_feature_disabled_write_and_read --all-features --locked -- --ignored --test-threads=1 --nocapture` | **Half-and-half PASS — 1 passed / 0 failed / 0 ignored / 2 filtered out**, 0.62 s |
| `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true cargo test -p pizzora-api --test pg18_http_contracts pg18_cart_coupons_checkout_razorpay_webhooks_kds_and_reports --all-features --locked -- --ignored --test-threads=1` | **Related regression PASS — 1 passed / 0 failed / 0 ignored / 16 filtered out**, 0.75 s |

Final gates:

| Command | Result |
|---|---|
| `RUSTUP_TOOLCHAIN=1.88.0 cargo fmt --all -- --check` | **PASS — exit 0** |
| `RUSTUP_TOOLCHAIN=1.88.0 cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | **PASS — exit 0**, no warnings/errors |
| Common prefix + `PIZZORA_FEATURE_CHEESE=true PIZZORA_FEATURE_SAUCE=true PIZZORA_FEATURE_STANDARD_TOPPINGS=true PIZZORA_FEATURE_HALF_AND_HALF=true cargo test --workspace --all-features --locked` | **PASS — 155 passed / 0 failed / 73 ignored across 43 test-result groups**; no ignored live test executed |
| `git diff --check` | **PASS — exit 0** |

### 6.3 VAL-03 observed HTTP and DB evidence

- Full replacement quantity 2 returned unit `51900`, line `103800`, subtotal `103800`, count `2`, full availability, no issues, and RFC3339 `updated_at`. Subsequent `GET` raw JSON and typed DTO exactly matched `PUT`.
- Canonical fields and resolved values were asserted for product/variant/crust, extra topping IDs/names/prices, cheese, sauce, both standard-topping rows and default/removal state, half config, normalized left/right IDs, resolved half toppings, surcharge, and availability.
- Direct DB state contained one cart line whose ID matched HTTP. Product/variant/crust, quantity, relational topping rows, cheese/sauce IDs, standard-topping JSON, and all half-and-half columns exactly matched the normalized request.
- The legacy request was sent as raw JSON with `id`, client price, and every Phase 8 modifier key physically omitted. Even with all modifier catalog rows available, `PUT`/`GET` produced no cheese, sauce, or half-and-half selection, unit `40000`, line/subtotal `80000`, and count `2`.
- Legacy resolved standard rows correctly represented catalog state rather than an implicit persisted selection: the omitted default was `is_removed=true` with zero credit, and the non-default row added no charge. Direct DB assertions proved null cheese/sauce/config columns and empty standard/left/right arrays.

### 6.4 VAL-04 process isolation and per-feature evidence

`selected_feature_from_process()` accepted exactly one `false` and three explicit `true` values before each database was created. No test called `set_var`/`remove_var`; no two flag cases shared a process or ran in parallel. Each process exited before the next command, and the regression/workspace processes explicitly restored all four flags to `true` for their own environment.

For each feature, the test first wrote a baseline using only enabled features, restored the selected modifier through test-only SQL to model pre-existing state, and proved the complete modifier remained readable with resolved views under the disabled flag. The full replacement then returned HTTP `400 FEATURE_DISABLED` with an empty details object and the canonical message below. A second `GET` was byte-for-byte JSON-equal to the pre-rejection response, and the direct cart snapshot was unchanged, including `updated_at`, line ID, relational toppings, and every modifier column.

| Disabled feature | Canonical message | Result |
|---|---|---|
| Cheese | `Cheese selection is currently disabled.` | **PASS — pre-existing cheese readable; rejected write changed nothing** |
| Sauce | `Sauce selection is currently disabled.` | **PASS — pre-existing sauce readable; rejected write changed nothing** |
| Standard toppings | `Standard topping selection is currently disabled.` | **PASS — pre-existing selection/default views readable; rejected write changed nothing** |
| Half-and-half | `Half-and-half selection is currently disabled.` | **PASS — pre-existing config and both halves readable; rejected write changed nothing** |

### 6.5 Cleanup and slot release

The serial harness superseded earlier owned leftovers during the next `setup_pool()`. Observed owned names were `pizzora_it_7dee6ea596a4`, `pizzora_it_6a2109b61d84`, `pizzora_it_3480407e72b3`, `pizzora_it_03e8ab9915d1`, `pizzora_it_8024d62ccce4`, and finally `pizzora_it_c494315944bf`. No other session's database was targeted.

| Step | Evidence |
|---|---|
| Final live inventory | Exactly one owned leftover: `pizzora_it_c494315944bf`; zero active non-idle sessions |
| Exact manual cleanup | `DROP DATABASE "pizzora_it_c494315944bf";` returned `DROP DATABASE` |
| Final inventory | **Zero** `pizzora_it_%` databases and **zero** active non-idle sessions excluding the inspection backend |
| Shared objects | Cluster `18/main` remains online; `pizzora_admin` exists; `pizzora_it_admin` remains `rolsuper=t`, `rolcanlogin=t` |
| Slot | Live work and cleanup are complete; Session 4 releases the slot with the completion notice to `w1:p3` |

## 7. Limitations

- Results are limited to the explicitly authorized executions recorded above; this session does not self-accept the package or close the independent-review gate.
- B-20.1/B-20.2 and VAL-05 remain behind the plan-review gate; exact configured half arrays are used without asserting parity.
- Disabled-feature evidence covers cart `PUT` rejection and `GET` behavior only. Validation, quote, checkout, and cross-entry-point behavior are not claimed.
- No version, stale-write, schema, migration, production, client, or roadmap change was made. No production defect was proven and no shared-harness change was needed.
- VAL-01/02 belongs to Session 1, and T04/VAL-05 was not started.
