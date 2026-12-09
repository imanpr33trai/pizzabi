# PIZZORA — Owner Architecture Decision Record for UD-01–UD-13

| Field | Value |
|---|---|
| Document type | Read-only, evidence-backed Owner Decision Record |
| Audit date | 2026-11-28 |
| Last updated | 2026-11-29 — UD-05 final design recorded; no approval, migration, or implementation performed |
| Purpose | Present UD-01–UD-13 for owner decision using `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md` as the primary architecture input |
| Primary architecture input | `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`; updated by this task with the UD-03 scope direction, deferred inventory workstream, and UD-06 audit cross-reference; 626 lines; SHA-256 `bfaf9c1c45505e2ff4fc9285c7cac68a2c035ef61505330e139ae24622139c12` |
| Pre-existing audit input | `docs/BRANCH_INTEGRATION_AUDIT.md`; SHA-256 `b546a246166893b14066b849f8f7566fb7b3188d19276d36657fad35c652e715`; unmodified |
| UD-06 audit input | `docs/UD06_MIGRATION_HISTORY_AUDIT.md`; 669 lines; SHA-256 `f10bd4483642fe4fb0ff37745ccfcd2715f34a9c41c3415e9e0ef567ae730eec`; read-only repository and committed-log audit; no database connection; verdict `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED` |
| UD-06 provenance input | `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`; 455 lines; SHA-256 `c4a5b1f850e12e55b091f73e623102dbd46697bc813df32c63b9841db29858f5`; read-only Git and GitHub deployment-record audit; no database or Railway log access; verdict `UD-06 READY FOR OWNER EVIDENCE COLLECTION` |
| UD-06 owner package | `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`; 492 lines; SHA-256 `7fb5cff676d10f98414b38b7943adc4cab0a99cecbde897d1688876f469bbe84`; read-only collection form; no credentials, connection strings, application data, or secrets requested |
| UD-05 design input | `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`; 2026-11-29; read-only final design specification for the V12–V19 reissue, conflict reconciliation, migrator/expected-table changes, staging matrix, and rollback boundary; no migration executed or created; status `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| Working branch / HEAD | `ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a`; branch not switched |
| Integration baseline | `integration/nightly-ui-ux-phased` / `29c79167b571959180b0a3becc9ba99c0aea55f0`; tree-equal to `origin/nightly`; both `git diff --exit-code` and `git merge-base --is-ancestor` returned exit `0` |
| Feature source | `origin/ui-ux-changes` / `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| Remote | `origin` fetch/push: `git@github.com:imanpr33trai/pizzabi.git` |
| Remote verification | `git ls-remote` matched local remote-tracking refs; `git fetch` of the two heads succeeded with no output and did not move either ref |
| Owner approval status | UD-03's current scope direction is owner-decided. The final UD-05 design is recorded in `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, but UD-05 remains unapproved. UD-03 implementation details and all other UDs remain for owner review; no UD is fully approved by this document. |
| Output boundary | Documentation-only: `docs/UD06_MIGRATION_HISTORY_AUDIT.md`, `docs/UD06_RAILWAY_MIGRATION_PROVENANCE.md`, `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`, `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, this record, and `docs/BUILDER_MIGRATION_ARCHITECTURE_DECISION.md`. No implementation, migration, DTO, generated binding, workflow, CI, database, deployment, secret, branch, commit, push, merge, rebase, cherry-pick, reset, PR, or destructive operation is authorized or performed. |
| Allowed decision tags | `DECIDED — EVIDENCE SUPPORTED`; `RECOMMENDED — OWNER APPROVAL REQUIRED`; `UNRESOLVED — MORE EVIDENCE REQUIRED`; `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |

## 1. Decision summary

| ID | Decision required | Recommendation in this record | Owner status | Decision tag |
|---|---|---|---|---|
| UD-01 | Approve layered unified builder as canonical | Approve Option C in principle, conditioned on UD-02, UD-03 technical details, UD-04, and UD-10 | Not approved | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-02 | Choose half-and-half pricing precedence or policy discriminator | Approve an explicit discriminator; nightly arithmetic as legacy default, UI fixed-surcharge only by approved config | Not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-03 | Confirm global cheese/sauce catalog scope and resolver mapping; defer inventory/recipe redesign | Preserve nightly global `cheese_options`/`sauce_options`, recipes, and `cart_items` FKs; map supported UI selections to global IDs; document unsupported modifiers; defer full inventory/recipe redesign to the Ktor-to-Rust migration | Scope direction decided (`DECIDED — EVIDENCE SUPPORTED`); implementation details unresolved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-04 | Choose included-topping versus standard-topping precedence | Keep them as separate, non-double-counted entitlements with explicit precedence | Not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-05 | Approve SQLx V12–V19 reissue and corrected V17 DDL | Approve Option A with mandatory corrections as finalized in `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`; V1–V3 and nightly V4 immutable, UI V4–V11 reissued as corrected V12–V19 with non-identity overlays and no V17 cheese/sauce columns, after UD-03 mapping/overlay evidence and UD-06 applied-history evidence are complete | Not approved | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-06 | Establish real-database applied history for UI V4–V11 | Audit confirms UI V4–V11 applied in local disposable Phase 8 QA databases; no shared environment is attested; require a read-only attestation for every shared environment before any renumbering | Not approved; audit partially resolved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-07 | Approve unified Room version and migration path | Use Room v4 with a tested additive `3→4` path and exported schema; owner must choose local-data preservation policy | Not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-08 | Decide Ktor parity retention versus retirement timing | Retain Ktor as frozen parity and rollback source; no retirement before exact-SHA staging proof | Not approved | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| UD-09 | Resolve Better Auth integration before production cutover | Select Path A or Path B; production remains blocked until identity authority is proven | Not approved | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |
| UD-10 | Approve quote identity and stale-quote contract | Add one server-owned quote identity with TTL/generation and stale rejection under one authoritative route | Not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-11 | Approve cart versioning, durable undo, and mutation responses | Approve server IDs, correlation keys, version checks, and canonical mutation responses; owner must choose durable undo or accepted process-death loss | Not approved | `RECOMMENDED — OWNER APPROVAL REQUIRED` |
| UD-12 | Decide reorder DTO wire-name normalization | Preserve camelCase unless a breaking-change approval explicitly reconciles Phase 9 `D9-10` | Not approved | `UNRESOLVED — MORE EVIDENCE REQUIRED` |
| UD-13 | Approve production cutover and protected-data disposition | No production action; staging-only evidence, then separate written cutover and data-disposition approvals | Not approved | `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED` |

## 2. Evidence limitations and discrepancies

- No build, test, migration, emulator, bindgen, database query, deployment, rollback, backup, Railway operation, or secret access was performed for this record. Test files, XML logs, QA reports, and CI workflow definitions are inspected as repository evidence only.
- No exact integrated-SHA test proof exists in the reviewed evidence. UI historical artifacts report 230 app tests, 86 backend tests, 40 shared-contract tests, 11 UniFFI tests, and runtime QA PASS, but these were not re-executed at `9e440ec`. Nightly documentation claims 27 shared and 71 app tests, but no raw exact-baseline log was found.
- The nightly Rust PostgreSQL builder integration test is ignored and requires a live PG18 database; recipe scaling and order snapshot behavior are statically evidenced, not proven by an exact-SHA live run.
- No inventory-consumption, stock, purchasing, deduction, reconciliation, or recipe-versioning implementation was executed or proven. The owner direction defers the full inventory and recipe redesign to the Ktor-to-Rust migration and does not assume those capabilities are complete.
- The UD-06 audit (`docs/UD06_MIGRATION_HISTORY_AUDIT.md`) confirms UI V4–V11 applied in local, disposable Phase 8 QA databases (`pizzora_p8_check`, `pizzora_p8cli_fresh`, `pizzora_p8cli_adopt`); those are the only confirmed applications. No `_sqlx_migrations` or `flyway_schema_history` evidence exists for Railway staging, the legacy Ktor production database, or any owner-operated database. No database connection or production/staging state was inspected. `.railway/railway.ts` also defines a production SQLx pre-deploy while `infra/RUNBOOK.md` expects Flyway V1–V3 parity; whether that configuration was ever applied is unattested. GitHub deployment records show thirteen production deployments from 2026-11-15 through 2026-11-20, the latest deploying a commit whose tree contains nightly V4; UI V4–V11 were first added on 2026-11-27 and appear in no deployed SHA. No pre-deploy log or database history was available, so UD-06 remains unresolved and blocks any irreversible migration decision.
- The primary architecture document says in Section 2 that no fetch was performed. This task's preflight did run `git fetch` for `refs/heads/nightly` and `refs/heads/ui-ux-changes`; it produced no output and remote-tracking refs remained at the recorded SHAs. No discrepancy in ref state was found.
- The primary architecture document names `app/src/main/java/com/example/core/domain/UniffiRustDomainBridge.kt`. Ref-qualified source inspection found `app/src/main/java/com/example/core/domain/RustDomainBridge.kt`, `DomainBridge.kt`, and `KotlinContractsDomainBridge.kt`; no `UniffiRustDomainBridge.kt` path exists at either reviewed ref. The bridge facts cited below use the exact source path.
- Nightly `app/schemas/com.example.core.database.PizzoraDatabase/4.json` is documented in `docs/CUSTOM_PIZZA_BUILDER.md` but absent from `git ls-tree` at `origin/nightly` and `origin/ui-ux-changes`; only `2.json` and `3.json` are present.
- Phase 8 and Phase 9 documents contain binding decisions and historical review claims, but a document's status line is not proof that an exact integrated SHA passed tests or that an operational gate was executed.
- No owner approval is assumed. Any recommendation below is a proposed answer for the owner, not an authorization to implement.

## 3. UD-01 — Canonical unified builder

**Current state**: Nightly owns a complete custom-pizza builder in Rust with Kotlin shared-contract parity and consumed UniFFI exports. UI replaces that engine with product-scoped modifier logic in Rust and Kotlin backend services. No unified builder exists. The Android bridge on the reviewed UI ref does not consume the six Phase 8 UniFFI exports. This decision is not approved.

**Evidence**: Verified source: `rust/crates/pizzora-core/src/pizza_builder.rs` (`c67ac8c`, later `58c313b`) defines `compute_configuration_signature`, `evaluate_single_item`, placement-level toppings, half-and-half right-side fields, and a 13-field pipe-delimited signature; `shared/contracts/src/main/kotlin/com/pizzora/contracts/PizzaBuilderEngine.kt` mirrors the model. UI verified source: `rust/crates/pizzora-core/src/pricing.rs` and `rust/crates/pizzora-core/src/cart_validation.rs` implement modifier pricing and validation; `CartItemInput` fields include `cheese_id`, `sauce_id`, `standard_topping_ids`, `half_and_half_config_id`, and left/right topping arrays. Android verified source: `app/src/main/java/com/example/core/domain/RustDomainBridge.kt` on nightly exposes `computePizzaConfigurationSignature` and `evaluatePizzaCustomization`; the UI ref removes those overrides and uses server-backed quote flow. UniFFI verified source: nightly exports builder evaluation and signature functions; UI `rust/crates/pizzora-uniffi/src/lib.rs` exports six Phase 8 functions at lines including `818`, `927`, `1346`, and `1467`, with no Android bridge consumption. Existing test source: `rust/crates/pizzora-core/tests/unit_and_edge_tests.rs`, `rust/crates/pizzora-core/tests/golden_parity_tests.rs`, `shared/contracts/src/test/kotlin/com/pizzora/contracts/PizzaBuilderEngineTest.kt`, `app/src/test/java/com/example/CustomPizzaBuilderRobolectricTest.kt`, and UI golden tests exist but were not run here. Historical evidence: UI test XML logs and QA reports exist but predate exact integrated SHA proof. Missing evidence: one combined nightly-plus-UI corpus and an approved precedence contract for UD-02, UD-03, UD-04, and UD-10.

**Available options**: A — retain nightly as canonical and extend it directly with UI modifiers. B — make the UI modifier model canonical and replace nightly. C — layered unified builder: nightly engine remains the evaluator, an explicit resolution layer maps product-scoped modifiers into canonical inputs. D — parallel engines or another architecture with no evidence of a single authority.

**Advantages and disadvantages**: A preserves signatures, placement, `EXTRA_LARGE`, and anti-arbitrage math but risks coupling product-scoped data into the core engine without a boundary. B preserves UI UX and product-scoped catalog shape but deletes consumed FFI, canonical signatures, placement, `EXTRA_LARGE`, included-topping behavior, and recipe scaling. C preserves nightly invariants and accommodates UI modifiers but requires owner-approved precedence rules, a new mapping layer, and a combined test corpus. D has no evidence of safe dual authority and is rejected.

**Recommendation**: Choose Option C in principle. Rust core and Rust API should own signature, price, availability, validation, and line identity. Kotlin shared contracts remain wire contracts and fallback parity. Ktor remains temporary parity only. No file, binding, DTO, or engine may change until UD-02, UD-03 technical details, UD-04, and UD-10 are answered.

**Required owner decision**: Approve or reject Option C as the canonical architecture and confirm Rust core/API authority. If rejected, name the replacement option and explicitly accept the feature losses or regressions that option entails.

**Consequences of approval**: A future implementation phase may define the resolution layer and combined parity corpus. Existing nightly and UI payloads require compatibility mapping. Approval does not authorize implementation or changes to generated bindings.

**Consequences of rejection**: Phases C–G cannot proceed on the recommended architecture. Choosing B requires explicit acceptance of lost nightly invariants and consumed UniFFI symbols. Choosing D requires a new evidence package proving single authoritative pricing.

**Blocking evidence**: No approved precedence rules; no combined corpus; no exact-SHA integrated run; unresolved Android bridge regeneration path; no owner approval.

**Classification**: `RECOMMENDED — OWNER APPROVAL REQUIRED`

## 4. UD-02 — Half-and-half pricing precedence

**Current state**: The branches implement mathematically different half-and-half pricing. Nightly uses an anti-arbitrage max-delta formula and splits distinct sauces at 50% with exact basis-point math. UI uses a fixed surcharge from `half_and_half_configs`, averages two halves with `ROUND_HALF_UP`, and stores left/right topping ID arrays. No policy discriminator exists. This decision is not approved.

**Evidence**: Verified source: nightly `rust/crates/pizzora-core/src/pizza_builder.rs` sets `half_and_half_surcharge_paise = max(0, right_variant.price_paise - left_variant.price_paise)`, uses `Money::bps_of(..., HALF_PRICE_BPS)` for distinct sauces, and charges half price for `LEFT`/`RIGHT` toppings. UI `rust/crates/pizzora-core/src/pricing.rs:330-400` computes `average = ROUND_HALF_UP((left + right) / 2)` and adds `half_and_half_surcharge_paise` plus cheese, sauce, and standard topping extras. UI `cart_validation.rs` limits halves to 10 toppings per side and 15 distinct toppings total. Kotlin parity source: `backend/src/main/kotlin/com/pizzora/backend/modifiers/Phase8Modifiers.kt` uses the same averaged-halves rule. Documentation-only but binding-resolution evidence: `docs/PHASE8_REVIEWED_CONTRACT_RESOLUTIONS.md` records U8-02 and U8-04, but no independent product/finance approval of zero-credit removal or fixed surcharge was found. Historical test evidence: 33 golden vectors in `tools/golden-vectors/pizzora_phase8_modifier_vectors.json` assert UI behavior; they were not re-executed. Missing evidence: no cross-model comparison vectors and no owner-approved customer pricing policy.

**Available options**: A — nightly max-delta and split-sauce arithmetic becomes canonical. B — UI fixed-surcharge averaged-halves arithmetic becomes canonical. C — approve an explicit policy discriminator with nightly arithmetic as the legacy default and UI fixed surcharge only for an approved config. D — defer pricing authority and block builder implementation.

**Advantages and disadvantages**: A preserves anti-arbitrage economics, split sauce, placement arithmetic, and recipe scaling but needs mapping for UI config IDs and may change UI-displayed totals. B preserves UI contract and vectors but loses anti-arbitrage protection, split-sauce logic, and placement-based half pricing. C preserves both payload families with explicit policy but increases contract and test complexity and requires product/finance sign-off. D avoids a wrong choice but blocks Phases A and C.

**Recommendation**: Choose Option C as the proposed contract shape. Nightly arithmetic should remain the default whenever legacy nightly fields are present; UI fixed surcharge should apply only when an owner-approved config is selected. Product and finance owners must approve surcharge semantics, sauce splitting, zero-credit defaults, and a combined vector corpus before implementation.

**Required owner decision**: Select A, B, C, or D. If C is selected, name the business owner for half-mode policy and confirm whether historical or displayed quote totals may be re-priced.

**Consequences of approval**: The resolution layer can be designed against one approved half-mode rule. New vectors must prove anti-arbitrage, odd/even rounding, sauce split, placement, and default removal. No price change may be applied retroactively without separate data approval.

**Consequences of rejection**: No single evaluator can produce authoritative totals for both payload families. UD-01 implementation remains blocked, and UI fixed-surcharge behavior cannot be safely layered onto nightly arithmetic.

**Blocking evidence**: No product/finance approval; no cross-model vectors; no exact integrated live run; no rule for historical quote or order re-pricing.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`

## 5. UD-03 — Cheese and sauce catalog authority

**Current state**: Nightly has global `cheese_options` and `sauce_options` with recipes and `cart_items` foreign keys to those tables. UI has product-scoped `cheeses` and `sauces` with no recipe linkage and `cart_items` foreign keys to the product-scoped tables. The same column names therefore have incompatible FK targets. The owner has now fixed the current integration scope: nightly's global catalog is canonical, UI product-scoped tables are not imported as competing authorities, and full inventory and recipe redesign is deferred. Technical mapping details remain unresolved, so this decision is not fully resolved.

**Current owner direction**: Preserve nightly global cheese/sauce identity and existing recipe relationships for current integration work.

**Evidence**: Verified source: nightly `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql` creates `cheese_options`, `sauce_options`, `cheese_recipes`, `sauce_recipes`, `products.default_cheese_id`, `products.default_sauce_id`, and `cart_items.cheese_id`/`sauce_id` referencing the global tables. UI `0005_cheeses.sql` and `0006_sauces.sql` create per-product tables with `UNIQUE(product_id, name)` and no recipe fields; UI `0009_cart_modifier_columns.sql` adds bare `ADD COLUMN cheese_id UUID ... REFERENCES cheeses(id)` and `sauce_id UUID ... REFERENCES sauces(id)`. Nightly V4 SHA-256 is `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1`; UI V4 SHA-256 is `39a079bd96c4ecd69e301ce205ae395148a05392613c002ceeca17c94c92a263`. Verified source: `rust/crates/pizzora-api/src/services/cart.rs` validates UI cheese/sauce IDs against product ownership and active state. Documentation evidence: U8-03 makes cheese and sauce optional in Phase 8; the primary architecture doc identifies the FK collision. The owner scope direction was recorded on 2026-11-28. No repository evidence proves that every required UI modifier can map safely to the global catalog or that inventory-consumption behavior is complete. Missing evidence: mapping coverage, product-specific price/availability representation, recipe behavior preservation, current inventory functionality, data/API compatibility, admin-route ownership, and historical ID mapping.

**Available options**: A — preserve nightly global options/recipes as canonical and resolve supported product-specific UI selections to those global IDs; this is the selected current scope. B — make product-scoped rows canonical, which would require a new ingredient identity, recipe, and data-migration design; not selected. C — keep dual catalogs with runtime mapping and no single identity authority; rejected. D — defer all catalog integration and block builder work; not selected.

**Advantages and disadvantages**: A preserves recipe and inventory linkage, seeded global identity, vegan/extra flags, nightly admin behavior, and the existing `cart_items` FK target, but requires a mapping inventory, an explicit non-identity representation for product-specific availability/pricing, and documented deferral of unsupported UI behavior. B preserves the UI catalog and product pricing shape but requires duplicate ingredient identities, recipe linkage, extra-sauce/cheese flags, vegan metadata, and a data migration for nightly IDs. C preserves both schemas but leaves two authorities and a colliding FK target; it is unsafe without a proven mapping layer. D avoids an unsafe catalog choice but blocks UD-01 and UD-05.

**Current implementation recommendation**: Use global option IDs as canonical references. Resolve product-specific UI selections to those IDs where safely supported. Do not import UI product-scoped `cheeses` and `sauces` as competing canonical catalogs. Product-specific availability and pricing may be represented only through an explicit non-identity mapping or overlay that preserves existing recipe relationships; any selection that cannot be represented safely must be documented as a deferred capability rather than assigned a second catalog identity.

**Deferred work**: Full ingredient inventory and recipe redesign moves to the Ktor-to-Rust migration phase. Deferred scope: global ingredient identity and catalog administration; product-specific ingredient availability and pricing; recipe ownership and versioning; ingredient stock and purchasing; ingredient consumption and deductions; extra cheese and sauce consumption; topping and half-and-half recipe calculations; transactional inventory deductions; duplicate order-processing protection; inventory reconciliation and rollback behavior. These capabilities are not assumed to be fully implemented today.

**Remaining technical questions**:
- Can every required UI product-specific option map safely to the global catalog?
- How should product-specific prices and availability be represented without creating a competing ingredient identity?
- Which existing recipe behaviors must be preserved?
- What inventory-consumption functionality is actually implemented today?
- Are any existing data or API contracts incompatible with this approach?

**Recommendation**: Confirm the recorded scope direction and build a complete mapping inventory before implementation. Map only selections that can use existing global IDs safely; represent product-specific availability and pricing through explicit non-identity metadata where approved; document every unsupported modifier as deferred. Preserve nightly V4, the global FK model, and existing recipes. Do not create or edit SQL until the mapping review and UD-06 applied-history evidence are complete. Assign the full inventory and recipe redesign to the future Ktor-to-Rust workstream.

**Required owner decision**: Confirm the current integration scope and approve the resolver/deferred-capability approach after the mapping evidence is reviewed. No decision is requested to replace the global catalog for current integration. The remaining implementation details may be resolved through a separately scoped technical plan.

**Consequences of approval**: The builder layer may resolve supported UI selections to existing global IDs without importing a second catalog. Existing recipe relationships and `cart_items` FK targets remain protected. V17 can later be corrected to the global model, and unsupported UI behavior remains explicitly deferred. Approval does not authorize SQL, API, DTO, binding, or implementation changes.

**Consequences of rejection**: If the global-catalog scope is rejected, product-scoped identity and recipe redesign return to current scope, UD-05 V12–V19 remains blocked, and UD-01 cannot safely resolve cheese/sauce identity. A dual-catalog outcome would require a new evidence and migration package.

**Blocking evidence**: No global-ID mapping inventory; no approved product-specific availability/pricing representation; no proof that required recipe behaviors are preserved; no evidence inventory or consumption capabilities are implemented; unresolved data/API compatibility; no UD-06 applied-history attestation; no exact-SHA implementation proof.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED` overall. The confirmed current scope direction is `DECIDED — EVIDENCE SUPPORTED`; catalog mapping, product-specific price/availability representation, recipe preservation, current inventory functionality, and data/API compatibility remain unresolved.

## 6. UD-04 — Included, standard, removed, and half toppings

**Current state**: Nightly treats included global toppings as first-unit-free entitlements with placement and quantity. UI treats product-scoped `is_default` standard toppings as base-price inclusions with zero charge and zero credit on removal. Half-and-half toppings in UI come from global `toppings` through `product_toppings`, not from `standard_toppings`. The two entitlement models are not yet reconciled. This decision is not approved.

**Evidence**: Verified source: nightly `pizza_builder.rs` uses `product_included_toppings`, `removed_included_topping_ids`, `WHOLE`/`LEFT`/`RIGHT` placement, per-selection quantity, half-price placement arithmetic, and `scale_ceil` recipe demand. UI `rust/crates/pizzora-core/src/pricing.rs:246-265` states that default toppings contribute zero whether kept or removed and non-default selected toppings add `extra_price_paise`; `cart_validation.rs` validates product-scoped standard toppings and separate half-and-half arrays. UI `0007_standard_toppings.sql` defines `is_default`; UI `0008_half_and_half.sql` stores left/right topping IDs as JSONB and a fixed surcharge. Kotlin parity source: `Phase8Modifiers.kt` filters out default and removed standard toppings from extra charges. Documentation evidence: U8-01 and U8-06 bind zero-credit removal, but no independent product-team approval was found. Historical test evidence: UI vectors U-05 through U-08 and a zero-credit unit test exist but were not re-run. Missing evidence: owner-approved precedence, double-count prevention rules, and product owner confirmation of zero-credit removal.

**Available options**: A — nightly included-topping entitlement becomes canonical. B — UI standard-topping model becomes canonical. C — layered precedence: `is_default` defines base inclusion with zero charge/credit; nightly included free-unit, placement, and quantity remain separate entitlements. D — defer and block builder implementation.

**Advantages and disadvantages**: A preserves placement, recipe scaling, and free-first-unit economics but does not directly represent UI default removal. B preserves UI merchandising and vectors but loses placement quantities, free-unit logic, and recipe demand. C preserves both models if precedence and double-count rules are explicit but needs careful mapping and new vectors. D blocks Phases A and C.

**Recommendation**: Choose Option C as the working proposal. A default standard topping may contribute to base-price inclusion once; it must not also create a nightly free-unit entitlement on the same side. Explicit removal must suppress the entitlement without producing negative credit. Placement, quantity, and recipe scaling remain available only for extended toppings mapped into the canonical builder. Product and finance approval is required before implementation.

**Required owner decision**: Approve precedence, double-count prevention, zero-credit removal, and whether default-to-topping entitlements are per pizza or per half.

**Consequences of approval**: The resolution layer can map `is_default` and removal state into canonical inputs. Combined vectors must prove no double credit, no negative credit, and correct half placement.

**Consequences of rejection**: UI default selections and nightly included toppings cannot share one evaluator. UD-01 remains blocked and price drift remains likely.

**Blocking evidence**: No product-team approval; no combined vector corpus; no product/finance rule for per-half versus whole-pizza entitlement.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`

## 7. UD-05 — SQLx migration renumbering and V17 correction

**Current state**: Both branches define SQLx version `4` with different bytes. UI V4–V11 must be reissued as V12–V19, but renumbering alone is unsafe because UI V9 duplicates `cart_items.cheese_id` and `sauce_id` with different FK targets. Under the current UD-03 scope, UI product-scoped `cheeses` and `sauces` cannot be imported as competing canonical catalogs, so the renumbered sequence and V17 require a global-catalog correction. A final read-only design now exists at `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`; it fixes the exact sequence, object inventory, conflict matrix, migrator changes, reconciliation profiles, validation matrix, and rollback boundary. The design is ready for owner review, creates or executes no migration, and the migration strategy is not approved.

**Evidence**: Verified source: `rust/crates/pizzora-db/src/migrator.rs` embeds SQLx migrations via `sqlx::migrate!("./migrations")`, pins Flyway V1–V3 CRC values, and `verify_existing_sqlx_migrations()` rejects checksum mismatch and unknown versions. Migration SHA-256 file fingerprints are recorded in the primary architecture doc: V1 `2e0390fe...92ce9`, V2 `a2f36597...662f4c`, V3 `673409d1...766b21a`, nightly V4 `cf787c71...9149ec1`, UI V4 `39a079bd...c92a263`, UI V5 `f8a5c52f...4826d8999`, UI V6 `b8ad89b3...1489b`, UI V7 `3ab15190...f8c034c`, UI V8 `87e83eade...78949b`, UI V9 `4c614828...4ba4eb56`, UI V10 `568b8360...6f6d6`, UI V11 `ddfa1b08...ae517`. The final design document records exact file SHA-256 and SQLx SHA-384 values; SQLx stores SHA-384 of file bytes in `_sqlx_migrations`, not SHA-256. Verified source: UI `0009_cart_modifier_columns.sql` uses bare `ADD COLUMN cheese_id ... REFERENCES cheeses(id)` and `sauce_id ... REFERENCES sauces(id)`. Nightly V4 already creates both columns referencing `cheese_options` and `sauce_options`. Documentation evidence: the architecture doc recommends V12–V19 with a corrected V17; `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md` converts that recommendation into a 57-table/25-index target inventory, three safe database profiles, and explicit rejection rules. Neither document is an implementation authorization. The current UD-03 scope fixes the global catalog and FK model but does not prove the UI mapping or product-specific overlay schema. Missing evidence: UD-03 mapping/overlay evidence, UD-06 applied history, and executed fresh/adoption/upgrade migration proof. V17 is not ready.

**Available options**: A — preserve nightly V4 immutable and reissue UI V4–V11 as V12–V19 after corrections. B — consolidate all migrations into a redesigned sequence. C — branch migration history by applied lineage. D — defer all migration edits.

**Advantages and disadvantages**: A preserves nightly V4 checksums and gives a clean additive upgrade path if no conflicting UI history exists, but V17 still requires UD-03 mapping/overlay evidence and UD-06 applied-history evidence. B can produce a clean final schema but breaks applied checksums and lacks data migration scripts. C preserves a single applied lineage but cannot safely combine both schemas and is unsupported by application expectations. D avoids unsafe DDL but blocks Phases B, D, and H.

**Recommendation**: Choose Option A with mandatory corrections as finalized in `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, but only after the UD-03 mapping/overlay evidence and UD-06 applied-history evidence are complete. Keep `0001`–`0003` byte-identical and keep `0004_custom_pizza_builder.sql` unchanged. Reissue UI V4–V11 as `0012_product_toppings.sql`, `0013_product_cheeses.sql`, `0014_product_sauces.sql`, `0015_product_standard_toppings.sql`, `0016_half_and_half_configs.sql`, `0017_cart_modifier_columns.sql`, `0018_order_modifier_columns.sql`, and `0019_modifier_indexes.sql`; versions `5`–`11` are retired and never reassigned. Do not create UI `cheeses`, `sauces`, or `standard_toppings` identity tables: V13–V15 are non-identity overlays keyed to global `cheese_options.id`, `sauce_options.id`, and `toppings.id`. Preserve the global `cheese_options`/`sauce_options` FK model. Correct V17 so it does not add or retarget `cart_items.cheese_id` or `sauce_id`; those remain nightly V4 columns referencing global options. The target inventory is 57 tables and 25 indexes, with three renumbered Phase 8 index names. Renumbering never repairs a database that already applied UI V4–V11; those require a database-specific DBA plan. Update `migrator.rs` and create the corrected files only in a future explicitly authorized implementation phase. V17 is not ready until those schema decisions and UD-06 evidence are verified.

**Required owner decision**: Approve or reject the finalized V12–V19 design, confirm nightly V4 immutability, approve the non-identity overlay and corrected V17 approach, and authorize a future read-only applied-history check. Approval of the design does not authorize file creation, renumbering, migration execution, or deployment.

**Consequences of approval**: A future phase may plan fresh, Flyway-adoption, and nightly-upgrade profiles against the finalized sequence. No production database or applied history may be touched by this approval alone.

**Consequences of rejection**: Conflicting V4 versions remain. UI and nightly schemas cannot share one SQLx lineage; Phases B, D, and H cannot proceed.

**Blocking evidence**: UD-03 mapping and overlay details unresolved; UD-06 not answered; V17 not ready; no DBA attestation; no fresh/adoption/upgrade run; no production data authority. The final design is review-ready but does not close these evidence gates.

**Classification**: `RECOMMENDED — OWNER APPROVAL REQUIRED`; final design ready for owner review, not approved or implemented.

## 8. UD-06 — Real-database applied history

**Current state**: The read-only UD-06 audit (`docs/UD06_MIGRATION_HISTORY_AUDIT.md`) establishes the repository half of this decision but not the shared-database half. The only confirmed UI V4–V11 applications are local, disposable Phase 8 QA databases. No committed history rows identify the V4+ lineage of Railway staging, the legacy Ktor production database, the proposed fresh Rust production database, or any owner-operated database. GitHub deployment records now establish thirteen production deployments from 2026-11-15 through 2026-11-20, but they do not contain pre-deploy logs or database history. UD-06 is therefore partially resolved, not approved.

**Evidence**: Verified source: `rust/crates/pizzora-db/src/migrator.rs` checks `_sqlx_migrations`, rejects `success = FALSE`, rejects checksum mismatch, and rejects versions absent from the embedded migrator; `verify_flyway_history()` accepts only V1–V3 with pinned CRC-32 checksums; UI additionally checks 51-table/25-index Phase 8 invariants. Verified migration evidence: nightly V4 is `0004_custom_pizza_builder.sql` SHA-256 `cf787c71…9149ec1`; UI V4 is `0004_product_toppings.sql` SHA-256 `39a079bd…c92a263`; UI V9 adds `cart_items.cheese_id`/`sauce_id` referencing `cheeses`/`sauces` while nightly V4 already creates those columns referencing `cheese_options`/`sauce_options`. GitHub deployment evidence: thirteen records for environment `bubbly-peace / production` (2026-11-15T10:22:59Z–2026-11-20T10:48:37Z); the latest, `7939680981`, deploys `415c17b`, whose tree contains nightly V4; UI V4–V11 were first added on 2026-11-27 and are absent from every deployed SHA. No record identifies the service, proves the pre-deploy executed, or contains a database history row. Actual database evidence: `qa-artifacts/phase8/migrations/p8cli_fresh_verify.log` and `p8cli_adopt_verify.log` show `_sqlx_migrations` versions 1–11, all successful, for local databases `pizzora_p8cli_fresh` and `pizzora_p8cli_adopt`; `FRESH_SCHEMA_REPORT.md` records the same UI lineage for local `pizzora_p8_check`. Documentation evidence: `infra/RUNBOOK.md` says production remains Flyway V1–V3 parity, while `.railway/railway.ts` defines a production `pizzora-api --migrate-only` pre-deploy that would apply the deployed image's SQLx lineage. No artifact proves whether that configuration was ever applied. Missing evidence: environment inventory with owner attestation, `_sqlx_migrations` rows for every shared database, Flyway history rows, database identity, backup/restore lineage, and a named approver for read-only collection.

**Repository findings versus actual database evidence**:

| Question | Repository evidence | Actual database evidence |
|---|---|---|
| Are nightly V4 and UI V4 different? | Yes; different files and hashes | Not applicable |
| Did UI V4–V11 apply anywhere? | Yes, local Phase 8 QA configuration and logs | Only confirmed applications are local disposable `pizzora_p8_check`, `pizzora_p8cli_fresh`, `pizzora_p8cli_adopt` |
| Did nightly V4 apply anywhere? | Nightly source and static documentation only | None found |
| Did any shared staging database apply either lineage? | Railway staging is documented but not attested | None |
| Did production apply either lineage? | Runbook expects Flyway V1–V3; Railway config could apply V4+; thirteen deployment records through 2026-11-20, latest commit tree has nightly V4; no UI V4–V11 in any deployed SHA | None |
| Is a fresh production database provisioned? | Phase 9 target only | None |

**Available options**: A — obtain a read-only applied-version attestation for every non-local environment before any reissue. B — proceed only on a freshly created database and freeze all existing databases. C — accept a documented mixed-history database and create a database-specific DBA plan. D — defer indefinitely.

**Advantages and disadvantages**: A gives the evidence needed to choose fresh, nightly-upgrade, or blocked handling without changing data. B reduces risk but makes upgrade support impossible. C can preserve existing work but requires per-database scripts and owner acceptance of data risk. D avoids risk but blocks UD-05 and operational phases.

**Recommendation**: Choose Option A. Require a named owner or DBA to provide the Section 11 read-only report from `docs/UD06_MIGRATION_HISTORY_AUDIT.md` and the collection form in `docs/UD06_OWNER_EVIDENCE_PACKAGE.md` for every non-local environment, including Railway staging, `bubbly-peace` production, backups, and restored copies. If UI V4–V11 are found anywhere outside disposable local databases, stop and produce a database-specific plan before reissue. If no history exists, record that explicitly and proceed only under UD-05 approval. Do not treat `.railway/railway.ts` as proof of production history.

**Required owner decision**: Name the responsible evidence provider, authorize read-only history collection under a separate scope, state whether any environment may be treated as disposable, confirm whether `.railway/railway.ts` or the earlier deprecated `railway.json` Ktor pre-deploy has ever been applied to `bubbly-peace`, confirm which branch each Railway service tracks (the repository default is `ui-ux-changes`), and state whether any UI-branch image or UI V4–V11 SQL was ever run against a shared database.

**Consequences of approval**: A future read-only collection can close the shared-environment gap. Any discovered conflicting history must halt renumbering.

**Consequences of rejection**: UD-05 remains unsafe and Phases B, D, and H remain blocked. Checksum mismatch or duplicate-column DDL remains a credible failure mode.

**Blocking evidence**: No shared-database access; no owner-attested environment inventory; no `_sqlx_migrations` or Flyway rows for staging/production; no Railway config-apply output, pre-deploy logs, or service-level deploy records; no DBA approval; no backup/restore lineage.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`; audit verdict `UD-06 PARTIALLY RESOLVED — OWNER EVIDENCE REQUIRED`

## 9. UD-07 — Android Room version and migration path

**Current state**: Nightly Android Room is version `4` with `MIGRATION_2_3` and `MIGRATION_3_4`; UI Android Room is version `3` with only `MIGRATION_2_3`. No unified schema exists, and the documented nightly `4.json` export is absent from both refs. This decision is not approved.

**Evidence**: Verified source: `app/src/main/java/com/example/core/database/PizzoraDatabase.kt` declares `version = 4` and `.addMigrations(MIGRATION_2_3, MIGRATION_3_4)` on nightly, and `version = 3` with `.addMigrations(MIGRATION_2_3)` on UI. `app/src/test/java/com/example/Phase1RoomMigrationTest.kt` registers both migrations on nightly and only `MIGRATION_2_3` on UI. Verified path evidence: `git ls-tree` shows only Room schemas `2.json` and `3.json` at both refs. Verified source: nightly `app/src/main/java/com/example/core/domain/RustDomainBridge.kt` exposes builder signature and evaluation; UI `RustDomainBridge.kt` does not expose the six Phase 8 functions found in `rust/crates/pizzora-uniffi/src/lib.rs`. UI cart edit, remove, restore, and reorder symbols are in `CartRepository.kt`, `CartViewModel.kt`, `Daos.kt`, `OrdersViewModel.kt`, and `PizzoraNavHost.kt`. Existing test source: `CustomPizzaBuilderRobolectricTest.kt`, `Phase4CartAndReEditRobolectricTest.kt`, `Phase3PizzaBuilderRobolectricTest.kt`, and `Phase1RoomMigrationTest.kt` exist but were not run. Missing evidence: unified entity/column definition, exported `4.json`, executed migration proof, and local-data preservation policy.

**Available options**: A — adopt UI Room v3 and drop nightly builder columns. B — adopt nightly Room v4 and map UI modifier state into existing columns or JSON payloads. C — define a unified Room v4 or higher with additive migration, exported schema, and tested data preservation or approved reset. D — defer and block Android integration.

**Advantages and disadvantages**: A preserves UI schema but loses nightly builder columns and consumed bridge behavior. B preserves nightly schema but needs explicit storage for UI modifier IDs and snapshots. C gives one forward path and can preserve local cart data but requires schema export, migration tests, and owner acceptance of any destructive reset. D blocks Phase G.

**Recommendation**: Choose Option C as the working proposal: use Room v4 as the baseline, define a tested `3→4` path that adds only approved builder/modifier state, export the schema, and prove migration from v2 and v3. The owner must decide whether local cart data must be preserved or may be reset with user-visible notice.

**Required owner decision**: Approve unified Room version, local-data preservation policy, and whether any destructive fallback migration is acceptable.

**Consequences of approval**: A future Android phase can define entities, DAO changes, migrations, and tests. Generated UniFFI bindings still require the separate UD-01-derived symbol set.

**Consequences of rejection**: Android cannot consume a unified builder and cart contract. Local cart data loss or schema mismatch remains likely.

**Blocking evidence**: Missing `4.json`; no unified schema; no executed Room migration test; no owner data-loss policy; no approved UniFFI symbol inventory.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`

## 10. UD-08 — Ktor parity retention and retirement timing

**Current state**: Ktor and Rust both implement large backend surfaces. Nightly Ktor Flyway stops at V3 and `CartService.evaluateCartItems` validates only a legacy subset; Rust SQLx is at V4 and, on UI, V1–V11 with full Phase 8 modifier logic. Phase 9 intends Rust as sole backend but keeps Ktor until staging is proven. Retirement is not approved.

**Evidence**: Verified source: `backend/src/main/resources/db/migration/` contains Flyway V1–V3 only; `backend/src/main/kotlin/com/pizzora/backend/` contains auth, cart, checkout, orders, payments, workers, WebSocket, and owner routes. Phase 9 source evidence: `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` inventories 22 Ktor route files and 104 source-level handlers, Rust `router.rs` with 82 route calls and 103 method handlers, Ktor worker loops in `WorkerMain.kt`, and Rust worker loops in `pizzora-workers/src/runtime.rs` as a separate binary. Verified source: `rust/crates/pizzora-api/src/services/cart.rs` validates product-scoped modifiers, feature flags, and half-and-half config membership; nightly Ktor cart validation omits cheese, sauce, half-and-half, included toppings, placement, and quantity greater than one. Documentation evidence: `D9-01` targets Rust sole backend; `D9-02` requires staging first and separates staging success from production authorization; `D9-07` requires one Rust service unless an exception is approved. Historical evidence: backend tests exist and UI XML claims 86 backend tests, but no cross-backend parity proof at exact SHA. Missing evidence: signed per-route matrix, exact-HEAD live PostgreSQL proof, unified worker supervisor proof, and staging cutover evidence.

**Available options**: A — freeze Ktor as parity and rollback source until all proof gates pass. B — retire Ktor immediately after code merge. C — keep permanent dual-stack authority. D — defer both parity and retirement.

**Advantages and disadvantages**: A reduces production risk and preserves rollback but leaves two codebases to reconcile. B removes duplication quickly but risks route, auth, worker, and pricing divergence. C preserves two authorities and is rejected by `D9-01`. D avoids operational change but leaves the split unmanaged.

**Recommendation**: Choose Option A. Ktor remains frozen for parity and rollback; no new authority is added to Ktor. Retirement requires a signed route matrix, Better Auth resolution under UD-09, exact-SHA staging proof, worker topology proof, rollback drill, and separate owner approval.

**Required owner decision**: Confirm frozen-Ktor retention, name the retirement gate owner, and approve or reject eventual retirement only after the staging evidence package exists.

**Consequences of approval**: A future phase may run parallel parity tests without deleting Ktor. No Railway service, worker topology, production route, or database may be changed by this record.

**Consequences of rejection**: Immediate retirement risks silent behavioral divergence. Permanent dual authority contradicts `D9-01` and leaves ambiguous production ownership.

**Blocking evidence**: No signed route matrix; no Better Auth decision; no unified supervisor proof; no exact-SHA live-PG proof; no rollback drill; no production authorization.

**Classification**: `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`

## 11. UD-09 — Better Auth integration authority

**Current state**: Both Ktor and Rust implement custom HS256 JWT auth with `issuer=pizzora-api`, `access_token`, `refresh_token`, DB-backed sessions, refresh rotation, and RBAC. No Better Auth integration exists in the repository. Phase 9 `D9-11` requires Better Auth and forbids a competing custom authority; `D9-12` forbids deleting Better Auth identity/session/provider data without explicit approval. This decision is not approved.

**Evidence**: Verified source: `rust/crates/pizzora-auth/src/jwt.rs` signs with `Algorithm::HS256`, validates issuer and required claims, and `rust/crates/pizzora-auth/src/service.rs` implements refresh token hashing, rotation, and reuse detection; `rust/crates/pizzora-auth/src/lib.rs` contains auth tests for JWT round-trip, expiry, and wrong issuer. Nightly Ktor `backend/src/main/kotlin/com/pizzora/backend/auth/AuthService.kt` and `JwtTokenProvider` implement the parallel custom flow. Verified absence: ref-qualified searches found no Better Auth reference in app, backend, shared contracts, docs, infra, or workflows; Phase 9 reports the same as verified at HEAD. Documentation evidence: `D9-11` and `D9-12` are owner decisions, not implementations; Phase 9 Section 12 presents Path A (external Better Auth deployment with supplied endpoints, issuer, JWKS/introspection, token claims, Android flow, and identity boundary) and Path B (separate identity migration project or explicit `D9-11` amendment). Missing evidence: no Path A endpoint/key/issuer contract, no Path B amendment, no single-token-writer proof, no Android Better Auth flow proof, and no protected-data disposition.

**Available options**: A — Path A: integrate a named external Better Auth deployment as the only identity authority. B — Path B: approve a separate identity migration project or explicitly amend `D9-11`. C — promote current custom Rust auth and relabel it as Better Auth. D — defer and block production cutover.

**Advantages and disadvantages**: A preserves the owner's mandatory identity provider but requires a complete external contract and careful session/RBAC mapping. B avoids false claims but delays Phase 9 and requires a separate migration boundary. C is rejected because it silently replaces Better Auth with a custom authority. D blocks cutover but preserves current production behavior.

**Recommendation**: Choose A or B only after the owner supplies the required evidence. Do not select C. Until Path A or B is signed, Rust must not be represented as preserving Better Auth, and production cutover remains blocked. Better Auth identity, session, and provider data must be preserved under `D9-12`.

**Required owner decision**: Select Path A or Path B, supply the required contract or amendment, and name the identity-data owner and single-token-writer approver.

**Consequences of approval**: A future phase may design token validation, role mapping, Android auth flow, and rollback authority against the selected path. No secret or endpoint may be introduced by this record.

**Consequences of rejection**: Production cutover and Ktor retirement cannot be claimed as compliant with `D9-11`. A second active token issuer could be created if custom auth is promoted silently.

**Blocking evidence**: No Better Auth deployment evidence; no endpoint/issuer/JWKS or introspection contract; no Android native flow proof; no identity-data disposition; no owner path selection.

**Classification**: `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`

## 12. UD-10 — Quote identity and stale-quote protection

**Current state**: Both branches recompute prices server-side and ignore untrusted client prices. Nightly returns a configuration signature from `/api/v1/pizza-builder/quote`; UI uses `/api/v1/pricing/quote` and client-side quote freshness state. No server-issued quote ID, generation, hash, TTL, or stale-rejection contract exists. This decision is not approved.

**Evidence**: Verified source: nightly `rust/crates/pizzora-api/src/router.rs` registers `/api/v1/pizza-builder/quote`; `compute_configuration_signature` returns the 13-field signature. UI `app/src/main/java/com/example/catalog/PizzaBuilderScreen.kt` uses `quoteKey`, `quotedKey`, `quoteInput`, `isQuotePending`, and `effectiveQuote` to display only a quote whose local key matches the current input; it calls `ServerPizzaBuilderQuoteSource.quote` through `apiClient.quotePricing`. Existing test source: UI serialization tests assert pricing quote modifiers; checkout quote logic appears in `CheckoutQuoteViewModel.kt` with signature/generation state, but no server quote identity field is present. Verified source: `rust/crates/pizzora-api/src/services/cart.rs::to_core_cart_inputs` transfers modifier fields but not `client_unit_price_paise`; checkout has its own idempotency request hash, which is not a quote identity. Documentation evidence: the architecture doc records two quote entry points and no quote ID/hash on either branch. Missing evidence: field names, TTL, rejection code, route authority, and stale-quote acceptance tests.

**Available options**: A — no new identity; rely on server recomputation and client-side key matching. B — add a server-issued quote ID with canonical payload hash and TTL. C — add a monotonic quote generation bound to session/cart and reject stale checkout with `409` plus fresh quote. D — combine B and C with one authoritative route.

**Advantages and disadvantages**: A requires no contract change but allows displayed prices to be stale and gives no server-side proof. B gives traceability but still needs a freshness policy. C directly rejects stale writes but requires version semantics and client handling. D is strongest but has the largest contract surface and must be reconciled with Phase 9 `D9-10`, which rejects compatibility layers.

**Recommendation**: Choose D as the proposed contract shape: one authoritative quote route, one server-owned identity, a canonical configuration hash or generation, TTL, session/cart binding, and `409` stale rejection with a fresh quote. Exact field names and status semantics require owner approval. Compatibility aliases are not assumed; any alias must be explicitly reconciled with `D9-09` and `D9-10`.

**Required owner decision**: Approve quote identity fields, TTL, stale response contract, route authority, and whether compatibility aliases are permitted despite `D9-10`.

**Consequences of approval**: A future API phase can design request/response fields and stale tests without inventing hidden client authority. Client display logic must consume the server identity rather than local key equality alone.

**Consequences of rejection**: Quote freshness remains client-side only. Server recomputation still prevents client price spoofing, but stale displayed totals and duplicate quote routes remain.

**Blocking evidence**: No quote ID field; no TTL policy; no stale response code; no route decision; no exact-SHA quote integration proof.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`

## 13. UD-11 — Cart identity, versioning, undo, and mutation responses

**Current state**: Nightly uses a 13-field signature for duplicate detection and whole-cart replace with server-assigned UUIDs. UI adds local edit/undo/reorder flows but its DAO merge key excludes Phase 8 modifiers, `updateCustomizedItem` can drop modifier IDs, undo is in-memory only, and `resultingItemId` can be stale after server replace. No cart version or `If-Match` handling exists. This decision is not approved.

**Evidence**: Verified source: nightly `CartRepository.kt` computes the canonical signature through the domain bridge and `CartValidation::merge_duplicate_configurations_with_lookup` merges by that signature. UI `CartRepository.kt:217-293`, `CartRepository.kt:321-370`, `CartViewModel.kt:267-330`, `CartViewModel.kt:494-519`, `Daos.kt:68-153`, `OrdersViewModel.kt:140`, and `PizzoraNavHost.kt:910-925` implement edit, remove, restore, reorder, `resultingItemId`, and focus restoration. UI `CartDao.replaceOrMergeItemWithToppings` merges on product, variant, crust, and sorted topping IDs; it does not merge on Phase 8 modifier IDs. `Rust CartService::replace_cart` deletes and reinserts cart items with fresh UUIDs inside a transaction guarded by `SELECT id FROM carts ... FOR UPDATE`. Existing test source: `Phase4CartAndReEditRobolectricTest.kt` and `Phase4CartDaoAndRepositoryTest.kt` exist but were not run. Historical evidence: UI XML claims 230 app tests; no exact integrated SHA proof. Missing evidence: durable undo backend, version field or `If-Match` policy, server mutation response schema, and multi-device concurrency tests.

**Available options**: A — keep local merge and in-memory undo with documented loss on process death. B — make server IDs and a superset signature canonical, add line/cart version checks and `409` fresh-cart responses, and keep undo local. C — Option B plus server soft-delete and one-shot durable undo tokens. D — defer and block cart integration.

**Advantages and disadvantages**: A preserves current UX with minimal contract change but keeps stale `resultingItemId`, lost updates, and process-death undo loss. B fixes identity and lost updates but still loses undo after process death. C provides durable undo but adds server state, token lifecycle, and retention rules. D blocks Phase G.

**Recommendation**: Approve the Option B foundation: server-generated IDs canonical, client correlation keys for optimistic operations, superset signature that includes approved modifier fields, version or `If-Match` handling, stale writes returning `409` with a fresh cart, and mutation responses returning canonical ID, action, version, and recomputed unit price. The owner must separately choose B's documented undo limitation or C's durable server undo.

**Required owner decision**: Approve server-owned identity and versioning, choose local-only versus durable undo, define stale-write status and response shape, and accept or reject process-death undo loss.

**Consequences of approval**: A future API/Android phase can design one cart mutation contract and update focus restoration to use server IDs. Durable undo, if selected, requires additional server schema and retention approval.

**Consequences of rejection**: Modifier-dropping edits, stale IDs, and last-writer-wins replace behavior remain. Multi-device lost updates are not addressed.

**Blocking evidence**: No version field; no `If-Match` policy; no durable undo design; no mutation response contract; no exact-SHA concurrency proof.

**Classification**: `RECOMMENDED — OWNER APPROVAL REQUIRED`

## 14. UD-12 — Reorder DTO wire names and snapshot sufficiency

**Current state**: UI reorder DTOs intentionally use camelCase `@SerialName` values while most surrounding DTOs use snake_case. Nightly has no reorder contract. UI reorder is read-only reconstruction with unavailable-item reporting; no substitution is performed. This decision is not approved.

**Evidence**: Verified source: `shared/contracts/src/main/kotlin/com/pizzora/contracts/OrderDto.kt:192-228` declares `ReorderItemDto`, `ReorderUnavailableDto`, and `ReorderResponseDto` with camelCase wire names such as `orderItemId`, `productId`, `halfAndHalfConfigId`, `orderId`, and `canReorder`. `Phase8SerializationTest.kt` asserts those names. Other DTOs in `CartDto.kt`, `CatalogDto.kt`, and `OrderDto.kt` use snake_case names such as `product_id` and `cheese_id`. Verified source: `rust/crates/pizzora-api/src/router.rs:132-133` registers `POST /api/v1/orders/{id}/reorder`; `rust/crates/pizzora-db/src/orders.rs` resolves historical orders and reports unavailable modifiers without substitution; `OrdersScreen.kt` shows the reconciliation dialog and `OrdersViewModel.kt` maps available items into cart input. Documentation evidence: U8-05 binds no automatic substitution. Phase 9 `D9-09` permits contract redesign and `D9-10` states direct breaking replacement with no compatibility layer, which conflicts with an assumed alias-based normalization. Missing evidence: installed-client inventory, breaking-change policy, and complete resolved names for historical unavailable items.

**Available options**: A — preserve camelCase for reorder only as a documented exception. B — normalize reorder to snake_case as a breaking change. C — normalize with dual-read aliases during transition. D — defer and leave the contract unapproved.

**Advantages and disadvantages**: A preserves existing Android and test contracts but leaves an inconsistent naming convention. B yields one convention but is breaking and must reconcile `D9-10`. C reduces client breakage but contradicts `D9-10` unless the owner explicitly amends it. D avoids a breaking decision but leaves API governance unresolved.

**Recommendation**: Choose A as the working proposal unless the owner explicitly approves a breaking contract. If B is chosen, record the breaking change, update all clients and tests, and state that no compatibility layer is provided. Do not assume C under the current `D9-10` decision.

**Required owner decision**: Approve or reject the camelCase exception, define the breaking-change policy, and decide whether `D9-10` overrides any compatibility alias.

**Consequences of approval**: A future API phase can freeze the reorder wire contract and update serialization tests. Any normalization must also update Android mapping and historical snapshot handling.

**Consequences of rejection**: Reorder naming remains an unowned inconsistency, and automated wire-contract parity cannot be finalized.

**Blocking evidence**: No client inventory; no breaking-change approval; no reconciliation of `D9-10`; no exact-SHA serialization proof; incomplete modifier names for some historical unavailable items.

**Classification**: `UNRESOLVED — MORE EVIDENCE REQUIRED`

## 15. UD-13 — Production cutover and protected-data disposition

**Current state**: Phase 9 plans Rust as the sole backend but explicitly separates staging validation from production authorization. Staging must use a fresh Rust-owned PostgreSQL database. Production cutover, Ktor retirement, protected identity/payment/secrets data disposition, backup/restore proof, rollback topology, and Railway operations require separate owner and operational evidence. No production action is approved.

**Evidence**: Verified source/documentation evidence: `docs/PHASE9_KTOR_RETIREMENT_IMPLEMENTATION_PLAN.md` and `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` record `D9-01` through `D9-13`, including Rust sole backend, staging-first, no production authorization from staging success, fresh Rust-owned DB, single Rust service, direct breaking API replacement, Better Auth mandatory, and no deletion of Better Auth identity/session/provider data. Verified source: `infra/scripts/backup-postgres.sh`, `restore-postgres.sh`, and `verify-backup-restore.sh` exist, but no executed backup drill evidence was found. `infra/docker-compose.ktor-rollback.yml` includes API and worker; `.railway/railway.ktor-rollback.ts` includes API only. `/metrics` is publicly registered in the Rust router and blocked only in Compose Caddy. Phase 9 evidence reports no pinned deploy digests, no complete Railway observability stack, no exact-HEAD full-tier proof, and no owner authorization for production change. Missing evidence: Railway project/service/window, rollback drill, protected-data disposition, payment reconciliation procedure, backup checksum evidence, observability hardening, and production approval.

**Available options**: A — staging-only validation with no production change. B — controlled cutover after all gates and separate written approval. C — abandon Rust cutover and retain Ktor. D — cut over without evidence.

**Advantages and disadvantages**: A preserves current production behavior and builds evidence but does not deliver the target architecture. B delivers the target if all gates pass but needs explicit operational authority and rollback readiness. C avoids cutover risk but contradicts `D9-01`. D is rejected because it risks payment, auth, data, and rollback failures.

**Recommendation**: Choose A now. Do not touch production. Require a separate written approval naming the exact Railway project, services, window, stability period, rollback path, and retirement boundary before B can be considered. Protected identity/session/provider, signing, secrets, payment/refund, outbox, audit, backup, and operational evidence must receive explicit disposition. Razorpay behavior remains unchanged unless separately approved.

**Required owner decision**: Confirm staging-only scope, name production approver, decide protected-data disposition, approve or reject backup/restore and rollback criteria, and state whether post-cutover reconciliation is required.

**Consequences of approval**: A future staging phase may run only on a separate fresh database with exact-SHA evidence. Production cutover remains a separate decision.

**Consequences of rejection**: If rejection means immediate production cutover, the record lacks required evidence and must not be used as authorization. If rejection means retaining Ktor, owner must reconcile with `D9-01`.

**Blocking evidence**: No production approval; no backup drill; no rollback drill; no protected-data disposition; no observability hardening; no payment reconciliation procedure; no pinned digests; no exact-SHA full-tier proof.

**Classification**: `BLOCKED — EXTERNAL OR OPERATIONAL DECISION REQUIRED`

## 16. Decision dependency matrix

| UD | Depends on | Blocks | Roadmap phases | Evidence gate before implementation |
|---|---|---|---|---|
| UD-01 | UD-02, UD-03, UD-04, UD-10 | C, D, F, G | P0, P2, P4, P7 | Approved layer boundary and precedence rules |
| UD-02 | Product/finance approval | UD-01 | P0, P2, P4 | Combined half-mode vectors and owner policy |
| UD-03 | UD-06 for DDL safety; global-ID mapping inventory; current inventory/recipe evidence | UD-01, UD-05, DDL in D; informs deferred P9 inventory workstream | P0, P1, P2, P3, P4, P9 | Global-ID mapping coverage, overlay design, recipe preservation, current inventory evidence, applied-history report |
| UD-04 | Product approval | UD-01 | P0, P2, P4 | Precedence and zero-credit vectors |
| UD-05 | UD-03, UD-06 | B, D, H | P1, P3, P5, P8 | Reviewed final design in `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`, UD-03 mapping/overlay evidence, applied-history attestation, corrected V17 |
| UD-06 | Named read-only evidence provider | UD-05, UD-13 | P1, P3, P8 | Environment migration-history report |
| UD-07 | UD-01 symbol set; UD-11 cart response contract | G | P7 | Room schema export and migration proof |
| UD-08 | UD-09, UD-13, exact-SHA staging proof | E, H, P9 retirement | P6, P8, P9 | Signed route matrix, parity, rollback drill |
| UD-09 | Owner Path A/B evidence | UD-08, UD-13 | P6, P8, P9 | Identity authority and single-writer proof |
| UD-10 | UD-01 contract shape | D, E, G | P0, P4, P5, P6 | Quote identity, TTL, stale response approval |
| UD-11 | UD-01, UD-10 | D, G | P4, P5, P7 | Version semantics and undo policy |
| UD-12 | Breaking-change policy; `D9-09`/`D9-10` reconciliation | D, E | P4, P5, P6 | Frozen wire contract and client inventory |
| UD-13 | All technical gates; UD-06, UD-08, UD-09 | H, P9 | P8, P9 | Staging evidence and separate written approval |

## 17. Ten-phase roadmap

| Phase | Name | UDs gated | Scope | Exit evidence | Explicitly excluded |
|---|---|---|---|---|---|
| P0 | Owner decision gate | UD-01–UD-13 | Record approvals, rejections, and amendments to this document only | Signed checklist; no file changes from implementation | Code, DTO, DB, CI, bindings, deployment |
| P1 | Evidence and applied-history gate | UD-03 mapping, UD-06, UD-09, UD-13 | Read-only global-ID mapping inventory, environment migration history, identity-path evidence, client inventory | Named approver and evidence package | DB changes, secret access, production operations |
| P2 | Canonical domain contract | UD-01–UD-04, UD-10 | Specify layer boundary, pricing policy, global-catalog resolver, topping precedence, quote identity | Approved contract review; no code | Engine changes, migration edits |
| P3 | Migration lineage plan | UD-03, UD-05, UD-06 | Final design is recorded in `docs/UD05_FINAL_MIGRATION_SEQUENCE_DESIGN.md`: V12–V19 names, corrected V17 global-catalog DDL, non-identity product overlay, 57-table/25-index inventory, profile matrix | Reviewed migration plan and rollback statement; V17 explicitly not ready until evidence closes | Executed migrations, DB writes |
| P4 | Rust domain and API implementation | UD-01–UD-04, UD-10–UD-12 | Implement one evaluator, DB/API integration, quote and cart contracts, reorder contract after approval | Rust unit, parity, and API tests at integrated SHA | Android, Ktor retirement, deployment |
| P5 | Live database and API validation | UD-05, UD-10–UD-12 | Fresh DB, Flyway-adoption, nightly-upgrade, quote, cart, checkout, reorder, RBAC tests | Exact-SHA live PostgreSQL evidence | Production database |
| P6 | Kotlin and Ktor parity | UD-08, UD-09, UD-12 | Shared DTOs, Kotlin parity, frozen Ktor parity suite, auth-path proof | Cross-backend parity report | Ktor deletion, auth redesign without approval, Razorpay changes |
| P7 | UniFFI and Android integration | UD-07, UD-11 | Single regeneration point, Room unified schema, builder/cart/reorder/undo flows | Bindgen, compile, Robolectric, Room migration, device QA evidence | Hand-edited bindings, new product features |
| P8 | Staging and full CI gate | UD-08, UD-09, UD-13 | Restore nightly workflow, exact-SHA full-tier run, fresh staging DB, observability, rollback drill | Nightly terminal gates green at exact SHA; staging report | Production promotion |
| P9 | Production cutover, retirement, and deferred inventory/recipe migration | UD-08, UD-09, UD-13; deferred UD-03 workstream | Separate written cutover, protected-data disposition, Ktor retirement after stability window, and the deferred inventory/recipe redesign workstream | Owner approval naming project, services, window, rollback, retirement boundary; inventory workstream parity and staging evidence | Any action without separate approval |

### 17.1 Deferred inventory and recipe redesign workstream (Ktor-to-Rust migration)

`DECIDED — EVIDENCE SUPPORTED`: The full inventory and recipe redesign is deferred, not cancelled. It is assigned to the future Ktor-to-Rust migration and must preserve existing production behavior until Rust has passed the relevant parity and staging gates.

1. Ingredient catalog and identity.
2. Product-specific ingredient configuration.
3. Recipe representation.
4. Inventory and stock ownership.
5. Consumption calculations.
6. Transactional deductions.
7. Order idempotency.
8. Inventory reconciliation.
9. Ktor/Rust parity.
10. Staging validation.

`UNRESOLVED — MORE EVIDENCE REQUIRED`: No inventory-consumption, stock, purchasing, deduction, reconciliation, or recipe-versioning implementation is proven by the reviewed evidence. This workstream does not authorize implementation and does not assume current parity.

## 18. Owner approval checklist

No box is checked. The owner should record an explicit answer and date for each item.

- ☐ UD-01 — Approve or reject layered unified builder as canonical. Answer: __________  Initials/date: __________
- ☐ UD-02 — Select half-and-half precedence A/B/C/D. Answer: __________  Initials/date: __________
- ☐ UD-03 — Confirm nightly global cheese/sauce scope, resolver mapping, and deferred-capability list. Answer: __________  Initials/date: __________
- ☐ UD-04 — Select topping precedence and zero-credit policy. Answer: __________  Initials/date: __________
- ☐ UD-05 — Approve or reject V12–V19 reissue and corrected V17. Answer: __________  Initials/date: __________
- ☐ UD-06 — Name evidence provider, accept the applied-history gate, and return the Section 11 read-only evidence package in `docs/UD06_MIGRATION_HISTORY_AUDIT.md` and `docs/UD06_OWNER_EVIDENCE_PACKAGE.md`. Answer: __________  Initials/date: __________
- ☐ UD-07 — Approve Room version, data policy, and schema-export path. Answer: __________  Initials/date: __________
- ☐ UD-08 — Confirm Ktor frozen parity and retirement gate. Answer: __________  Initials/date: __________
- ☐ UD-09 — Select Better Auth Path A or Path B. Answer: __________  Initials/date: __________
- ☐ UD-10 — Approve quote identity, TTL, stale response, and route authority. Answer: __________  Initials/date: __________
- ☐ UD-11 — Approve cart identity/versioning and choose undo policy. Answer: __________  Initials/date: __________
- ☐ UD-12 — Approve or reject camelCase reorder exception. Answer: __________  Initials/date: __________
- ☐ UD-13 — Confirm staging-only scope and protected-data disposition. Answer: __________  Initials/date: __________
- ☐ Global — Confirm that no implementation is authorized until the approved decisions are translated into a separately scoped plan. Initials/date: __________
- ☐ Global — Confirm that production cutover, Ktor retirement, Better Auth redesign, Razorpay changes, and protected-data deletion remain separately blocked. Initials/date: __________

## 19. Final owner-review position

Implementation is not ready. The record presents evidence and recommendations for all 13 decisions. UD-03's current scope direction is recorded as owner-decided, but its mapping, product-specific pricing/availability, recipe-preservation, inventory-functionality, and data/API compatibility details remain unresolved; the full inventory and recipe redesign is deferred to the Ktor-to-Rust migration. UD-06 is partially resolved: the only confirmed UI V4–V11 applications are in local disposable Phase 8 QA databases, while every shared environment still requires owner-attested history. The automated Railway path is narrowed to nightly V1–V4 through 2026-11-20; no deployed SHA contains UI V4–V11, but no pre-deploy log or database history proves what was applied. UD-02, UD-03 (technical details), UD-04, UD-07, UD-10, and UD-12 require further evidence before a contract can be frozen; UD-08, UD-09, and UD-13 require external or operational decisions. No test, migration, build, deployment, database operation, generated binding change, branch operation, commit, push, or PR was performed.

FINAL VERDICT: OWNER DECISIONS REQUIRE MORE EVIDENCE
