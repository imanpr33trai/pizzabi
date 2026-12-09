# PIZZORA — Phase-Based Branch Integration Audit & Strategy

**Audit date:** 2026-11-28
**Repository:** `imanpr33trai/pizzabi`
**Source branch:** `origin/ui-ux-changes`
**Target branch:** `origin/nightly`
**Scope:** read-only audit and planning. No merge, cherry-pick, rebase, reset, force-push, push, PR creation, application-code change, CI change, migration change, or deployment was performed. The only file written is this report.

---

## 1. Git baseline and branch divergence

### 1.1 Freshest verified baseline

After `git fetch origin`, the authoritative refs are:

| Ref | SHA |
|---|---:|
| `origin/nightly` | `29c79167b571959180b0a3becc9ba99c0aea55f0` |
| `origin/ui-ux-changes` | `9e440ec02dc206a03d21154c471b345547cc6f3a` |
| `origin/main` | `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` |
| Merge base (`git merge-base`) | `f0da67a8f3d986b96867e789afbe5f9b8117c70b` |

`git rev-list --left-right --count origin/nightly...origin/ui-ux-changes` returns:

```text
19	43
```

Meaning:

- `nightly`: **19 commits ahead** of the merge base.
- `ui-ux-changes`: **43 commits ahead** of the merge base.
- Neither branch is an ancestor of the other (`nightly` is not fast-forwardable to `ui-ux-changes`, and vice versa).

### 1.2 Working tree and local branch state

```text
$ git status --short --branch
## ui-ux-changes...origin/ui-ux-changes

$ git status --porcelain=v1
<empty>
```

`git branch -vv` shows:

```text
+ main          415c17b (/workspace/worktrees/pizzabi/steel-bell/pizzabi) [origin/main] Merge pull request #16 from imanpr33trai/nightly
* ui-ux-changes 9e440ec [origin/ui-ux-changes] chore(opencode): add cc-switch provider and remove committed proxy key
```

There is no local `nightly` branch checked out; integration planning must use `origin/nightly`.

### 1.3 Tree divergence

```text
$ git diff --stat origin/nightly...origin/ui-ux-changes
915 files changed, 64431 insertions(+), 8673 deletions(-)

$ git diff --shortstat origin/nightly origin/ui-ux-changes
949 files changed, 64639 insertions(+), 19317 deletions(-)
```

From the merge base:

- `f0da67a..origin/ui-ux-changes`: 915 changed files.
- `f0da67a..origin/nightly`: 64 changed files.
- Files changed on both sides: **30**.

This is not a small feature-branch delta. It is a broad UI/backend/contract integration plus a separate nightly custom-builder and governance line.

### 1.4 Divergence since previous comparisons

Previous repository notes are stale:

- `docs/PHASE9_ARCHITECTURE_AND_BLOCKER_RESOLUTION.md` cites `origin/ui-ux-changes` as `46d697f384ce2c9e2e2d993b18b39afc63cdf8f3`.
- Phase 8/9 notes frequently cite `9a9cf3810d212c44977ed7d39cb5feb0b19862f1` as the evidence baseline.
- Current `origin/ui-ux-changes` is `9e440ec02dc206a03d21154c471b345547cc6f3a`.

Therefore the branches have diverged further since at least those comparisons: the source advanced through `17c66ee`, `2c0f0c6`, `31f24b0`, and `9e440ec` after `46d697f`, and through ten commits after `9a9cf38`. Any earlier ahead/behind counts or conflict lists must be treated as historical, not current.

---

## 2. Complete divergent commit inventory

All 43 UI-only commits are non-merge commits. SHAs below are exact full object IDs from the fetched refs. Classification is based on inspected diffs, not message text alone.

| SHA / subject | Author / author date | Main affected paths | Functional purpose, phase and type | Dependencies, tests and state |
|---|---|---|---|---|
| `7a6eb0809f9ea29622d8bb285610ecffa487432a` — `refactor: update UI components and color palette` | Manpreet Singh, 2026-11-20T14:06:25+05:30 | `app/src/main/java/com/example/ui/**`, `AuthScreens.kt`, `CustomerMenuScreen.kt`, `PizzoraNavHost.kt`, `CustomerProfileScreen.kt`, `strings.xml`, UI tests | **Phase 2 UI foundation.** Complete design-system/component refactor: theme tokens, reduced motion, formatters, confirmation/dialog/empty/status/dock components, IME padding. | No prior UI dependency. Adds `OrderDisplayFormattersTest`, `Phase2AuthShellMenuUiTest`, `PizzoraDesignSystemTest`; modifies Phase19/Phase5 tests. Complete, but introduces the single-line `"From …"` menu price presentation that is later proven to clip at 2.0× font. |
| `b9ceeeb15b6c437b885e5c28e4bf33795fd34583` — `feat(catalog): introduce standalone pizza builder` | Manpreet Singh, 2026-11-20T14:45:14+05:30 | `PizzaBuilderScreen.kt`, `PizzaCustomizerSheet.kt`, `CustomerMenuScreen.kt`, `CartViewModel.kt`, `PizzoraNavHost.kt`, `strings.xml` | **Phase 3 catalog/builder.** Complete standalone builder UI plus focus/error handling. | Depends on `7a6eb08`. Adds `Phase3PizzaBuilderRobolectricTest`, `PizzaBuilderPricingTest`. Complete UI feature, but semantically overlaps nightly’s `c67ac8c` custom-pizza-builder line. |
| `eb396433282f378f34876a1b4048bcae10413405` — `feat(cart): implement cart item editing and undo` | Manpreet Singh, 2026-11-20T15:15:13+05:30 | `CartRepository.kt`, `CartScreen.kt`, `CartViewModel.kt`, `CustomerCatalogViewModel.kt`, `CheckoutQuoteViewModel.kt`, `CouponPickerSheet.kt`, `Daos.kt`, `PizzoraNavHost.kt` | **Phase 4 cart.** Complete re-edit/undo implementation including server/local state reconciliation. | Depends on `7a6eb08`, `b9ceeeb`. Adds `Phase4CartAndReEditRobolectricTest`, `Phase4CartDaoAndRepositoryTest`; modifies `Phase7CartAndMenuRobolectricTest`. Complete implementation; still blocked at manual exit gate. |
| `2b97dd1fac8a95ac3f9c2379714c17b8001c57e6` — `feat(cart): improve cart editing and UI` | Manpreet Singh, 2026-11-20T16:49:31+05:30 | `CartRepository.kt`, `CartScreen.kt`, `CartViewModel.kt`, `PizzaBuilderScreen.kt`, `Daos.kt`, `PizzoraNavHost.kt`, status/dock components | **Phase 4 cart.** Complete follow-up adding `resultingItemId` to `CartEditResult` and UI stabilization. | Depends on `eb39643`. Modifies the Phase 4 cart tests. Complete; coupled to preceding cart commits. |
| `ac65e3baf65b0b6af68195a53813ef9f1779510d` — `fix: improve cart stability and UI interactions` | Manpreet Singh, 2026-11-20T17:51:22+05:30 | `CartScreen.kt`, `CartViewModel.kt`, `PizzaBuilderScreen.kt`, `CouponPickerSheet.kt`, Phase 4 cart tests, plan | **Phase 4 cart.** Complete race-condition hardening with a removal `Mutex`. | Depends on `2b97dd1`. Modifies Phase 4 tests. Complete implementation; not independently cherry-pickable from cart chain. |
| `8770d949ea0754c66e8b71845f3630b2497dd17f` — `docs: add Phase 4 emulator QA handoff guide` | Manpreet Singh, 2026-11-20T18:09:45+05:30 | `docs/PHASE4_EMULATOR_QA_HANDOFF.md`, `public/implementation_plan.md` | **Phase 4 documentation.** Complete runbook defining live visual/interaction/accessibility QA. | Depends conceptually on Phase 4 implementation. No tests. Documentation only; gate remains open. |
| `e09dda7552554ba10ae6ef52b0681b64206bc3f1` — `chore(qa): publish Phase 4 emulator QA evidence and debug API-base override` | Manpreet Singh, 2026-11-21T21:22:11+05:30 | `app/build.gradle.kts`, 3 `qa-artifacts/phase4/p4_*.png`, 7 `qa-artifacts/phase4/investigation/inv_*.png` | **Phase 4 QA/config.** Partial evidence publication plus debug API-base override. | Depends on `8770d94`. No tests. Only 3 of the required 8 canonical captures were added; not sufficient for gate closure. |
| `8fa0ed18461fa9a821d3514c6cbe8ba6e7586dbb` — `fix(qa): resolve verified Phase 4 issues and update evidence` | PIZZORA QA Recovery, 2026-11-22T05:44:36+00:00 | `docs/PHASE4_QA_RECOVERY_REPORT.md` | **Phase 4 documentation.** Partial QA recovery report; records 3/8 captures and several NOT-A-DEFECT determinations later partially superseded. | Documentation only. Not gate closure. |
| `0ecb5bb74f41f86df65ddd262fceab4c1c95741f` — `ci(qa): add Phase 4 Android emulator workflow` | PIZZORA QA Recovery, 2026-11-22T06:44:35+00:00 | `.github/workflows/phase4-android-emulator-qa.yml`, `Phase4CartAndReEditRobolectricTest.kt`, `docs/PHASE4_CI_EMULATOR_QA.md`, plan | **CI/emulator QA infrastructure.** Complete workflow scaffolding, partial in outcome. | Depends on Phase 4 cart work. Adds emulator stages; all recorded workflow runs later failed. Supplementary workflow, not a replacement for authoritative CI. |
| `d2f71ed1daa09b98b643ba2c0e1fba5828e5fb45` — `chore: fix gradlew executable permission (100755)` | PIZZORA QA Recovery, 2026-11-22T07:04:12+00:00 | `gradlew` | **CI/build configuration.** Complete file-mode fix. | No tests. Nightly independently has `208935e` for the same concern; low semantic risk but overlapping path. |
| `c069429110dc26627d09130ba49acede546ceac8` — `ci(qa): fix action SHAs for download-artifact and cache` | PIZZORA QA Recovery, 2026-11-22T07:16:27+00:00 | `.github/workflows/phase4-android-emulator-qa.yml` | **CI hardening.** Complete action pin correction. | No tests. Coupled to `0ecb5bb`. |
| `09f3905d9f7620849931dcdcf8f00ad33c1f7117` — `ci(qa): fix artifact name reference in downstream jobs` | PIZZORA QA Recovery, 2026-11-22T07:32:57+00:00 | `.github/workflows/phase4-android-emulator-qa.yml` | **CI hardening.** Complete artifact-name fix. | No tests. Coupled to `0ecb5bb`/`c069429`. |
| `1057d33858cd61db101fae4eb8e70b68e72aa14f` — `ci(qa): fix APK discovery in downloaded artifacts` | PIZZORA QA Recovery, 2026-11-22T07:46:43+00:00 | `.github/workflows/phase4-android-emulator-qa.yml` | **CI hardening.** Complete intended APK-discovery fix; later Stage E still failed with an empty APK filename. | No tests. Coupled to emulator workflow. |
| `0c8408816ae055334a048a3ec3ef4abb2ac5c20e` — `ci(qa): add KVM setup to Stage E and Stage G for emulator jobs` | PIZZORA QA Recovery, 2026-11-22T08:11:25+00:00 | `.github/workflows/phase4-android-emulator-qa.yml` | **CI infrastructure.** Complete intended KVM setup; workflow still has no passing run. | No tests. Coupled to emulator workflow. |
| `4752c67e430fc217de89cf4185e7c557341b7ad2` — `Add OpenCode configuration` | PIZZORA QA Recovery, 2026-11-22T08:33:21+00:00 | `.opencode/agents/*.md`, `.opencode/opencode.jsonc` | **Repository configuration.** Complete initial OpenCode agent set. | No tests. No conflicting nightly OpenCode changes. Prior stale comparison SHA. |
| `4ac79394fbf8f644fccc63bf18154d35d35e3aa0` — `feat(phase5): checkout flow, quote integrity, and UI polish` | pizzabi-bot, 2026-11-23T08:54:20+00:00 | `CheckoutQuoteViewModel.kt`, `CheckoutScreen.kt`, `CheckoutViewModel.kt`, `PizzoraNavHost.kt`, `strings.xml`, Phase5/10/11/15/19 tests, Phase5 agents, plan | **Phase 5 checkout.** Complete canonical quote signature/freshness/generation-guard implementation. | Depends on Phase 4 cart. Adds `Phase5CheckoutQuoteIntegrityRobolectricTest`; modifies multiple suites. Initial body recorded 30/31 and explicitly said Phase 4 gate remained open; later commits close Phase 5. |
| `3d8b729c2ee7271c455cdabb6450a66ce73ff77a` — `docs(phase5): add changes and verification report` | pizzabi-bot, 2026-11-23T08:54:25+00:00 | `docs/PHASE5_CHANGES_AND_VERIFICATION_REPORT.md` | **Phase 5 documentation.** Complete report addition. | Documentation only. This SHA is the failing Phase 4 emulator-workflow evidence SHA (`165 tests, 2 failed`). |
| `6139c64190078eca876900980007c6153a9c8c11` — `test(phase5): fix address dialog state rotation harness` | pizzabi-bot, 2026-11-23T12:14:01+00:00 | `Phase5CheckoutQuoteIntegrityRobolectricTest.kt`, Phase5 report | **Phase 5 test fix.** Complete rotation-harness correction. | Depends on `4ac7939`. Test-only. |
| `3135232423f4c5e0c2820b1cbf826b16c4f919b5` — `fix(phase5): close checkout QA gates with live evidence and fixes` | pizzabi-bot, 2026-11-23T16:13:27+00:00 | Checkout VM/UI/nav, Phase5 test, plan, six canonical PNGs, evidence logs, `qa-artifacts/phase5/superseded/**` | **Phase 5 QA closure.** Complete implementation and live evidence. | Depends on `6139c64`. Documented `171/171`, `assembleDebug` PASS, 6/6 captures, TalkBack traversal. Plan records Phase 5 gate SATISFIED. |
| `38db2c507afa4964ad27d430483c9f72006d058c` — `feat(phase6): payment sheet, tracking & history overhaul` | pizzabi-bot, 2026-11-24T10:37:07+00:00 | `OrdersScreen.kt`, `OrdersViewModel.kt`, `RazorpayPaymentSheet.kt`, `OrderDisplayFormatters.kt`, `strings.xml`, Phase6/10/11/12 tests, extensive `qa-artifacts/phase6/evidence/**` | **Phase 6 orders/payments.** Complete UI/payment-sheet/tracking/history overhaul. | Depends on Phase 5. Adds `Phase6PaymentSheetRobolectricTest`, `Phase6OrderTrackingRobolectricTest`, `Phase6OrdersHistoryRobolectricTest`; modifies payment tests. Preserves `latestAttempt?.amountPaise ?: order.totalPaise` and `retry.enabled=false`. |
| `a8058b758b0cc8b26348b91e783becd0fde7b083` — `fix(phase6): keep warning countdown visible at 320dp/1.5x` | pizzabi-bot, 2026-11-24T10:50:24+00:00 | `RazorpayPaymentSheet.kt`, `Phase6PaymentSheetRobolectricTest.kt` | **Phase 6 responsive fix.** Complete. | Depends on `38db2c5`. Targeted test modified. |
| `c1f9f39faec997df92643a1ebf5d5f288441192a` — `fix(phase6): correct stepper time semantics and preserve QA evidence` | pizzabi-bot, 2026-11-24T11:11:23+00:00 | `OrdersScreen.kt`, `strings.xml`, `Phase6OrderTrackingRobolectricTest.kt`, Phase6 evidence logs/XML | **Phase 6 correctness/evidence fix.** Complete. | Depends on `a8058b7`. Adds/preserves regression evidence. |
| `61914d962cbf5a2badf44d95a3e555e980ee73dd` — `docs(phase6): restore progress report and final evidence` | pizzabi-bot, 2026-11-24T11:26:36+00:00 | `docs/PHASE6_IMPLEMENTATION_PROGRESS_REPORT.md`, plan, final unit XML/logs | **Phase 6 documentation/evidence.** Complete. | Depends on Phase 6 implementation. Documents `191/191` clean full suite with no real Razorpay capture/refund. |
| `dd6e7be3fc0cf86b901da2d2a742b68e9485d2c1` — `docs(phase7): add readiness assessment` | pizzabi-bot, 2026-11-24T12:07:24+00:00 | `docs/PHASE7_READINESS_ASSESSMENT.md` | **Phase 7 planning.** Complete assessment, partial implementation evidence. | Documentation only; implementation follows in `db41169`. |
| `db41169bf6d0852feae3dbc4ada93e0b50f85c53` — `feat(phase7): polish profile, notifications, and update UX` | pizzabi-bot, 2026-11-25T05:53:29+00:00 | `CustomerProfileScreen.kt`, `NotificationsScreen.kt`, `UpdateScreens.kt`, `PizzoraNavHost.kt`, `strings.xml`, Phase7/15/19/2 tests, extensive QA evidence | **Phase 7 profile/notifications/update.** Complete implementation with one confirmed UX defect. | Depends on Phases 1, 2 and 6. Adds `Phase7NotificationDeepLinkRobolectricTest`, `Phase7ProfileNotificationsUpdatesRobolectricTest`. Confirmed `v1.0 → v0.6.1` misleading version-name display from default metadata vs release tag metadata. Stale provenance in `PHASE7_IMPLEMENTATION_PROGRESS_REPORT.md` still says staged/uncommitted at `dd6e7be`; actual commit is `db41169`. |
| `897b8f918cb84d15bfbc7d6bfbcd615accb28376` — `feat(phase8): SQLx V4-V11 schema for extended pizza modifiers` | pizzabi-bot, 2026-11-27T11:20:10+00:00 | `0004_product_toppings.sql` through `0011_modifier_indexes.sql`, `pizzora-db/src/lib.rs`, `migrator.rs`, phase8 docs/migration logs | **Phase 8 database.** Partial/blocked by `0004` collision. | Depends on Phase 3/6 and backend contract sign-off. Adds migration logs. Cannot be integrated as-is: nightly owns a different `0004_custom_pizza_builder.sql`. |
| `2d4a6829078dbbcafad9c02a016de1680ef5dd2c` — `feat(phase8): Rust extended-modifier pricing and golden parity` | pizzabi-bot, 2026-11-27T11:59:05+00:00 | `pizzora-core/src/{cart_validation,error,lib,pricing}.rs`, golden parity tests/vectors | **Phase 8 Rust core.** Complete at commit level. | Depends on `897b8f9`. Adds `phase8_golden_parity_tests.rs`; extends unit tests. Coupled to migration/DTO sequence. |
| `a332540b5c3e25abc7cf8bc2258ccdd7ecfd9b49` — `feat(phase8): shared DTOs, API modifiers, and reorder endpoint` | pizzabi-bot, 2026-11-27T12:19:39+00:00 | `pizzora-api/src/{dto,router,unit_tests}.rs`, API services, `pizzora-db/src/**`, `CartDto.kt`, `CatalogDto.kt`, `OrderDto.kt`, `Phase8SerializationTest.kt` | **Phase 8 API/contract.** Complete implementation; high conflict. | Depends on `2d4a682`. Adds serialization tests; overlaps 8 nightly API/core/DTO paths. |
| `c9f10ab9d59400c77d7caf48d567235f2a430837` — `feat(phase8): functional UniFFI modifier and reorder exports` | pizzabi-bot, 2026-11-27T12:20:40+00:00 | `pizzora-uniffi/src/lib.rs`, `Cargo.toml`, `Cargo.lock`, bindgen logs | **Phase 8 UniFFI.** Partial: implementation exists, but Phase 9 readiness records open W4 defects. | Depends on `a332540`. Adds bindgen/UniFFI logs. Do not rely on native bridge validation without remediation or waiver. |
| `ea9bfd16b12b6dec893a040be38c198394986738` — `fix(phase8): harden reorder persistence and wire contract` | pizzabi-bot, 2026-11-27T12:36:07+00:00 | `pizzora-api/src/{dto,services/checkout}.rs`, `pg18_phase8_reorder.rs`, `pizzora-db/src/orders.rs`, `OrderDto.kt`, serialization test | **Phase 8 API fix.** Complete at W3 level; coupled to live PostgreSQL evidence. | Depends on `a332540`. Adds/patches reorder integration tests and casing log. |
| `946d900916287674152efd64c51534a644fe3509` — `feat(phase8): Android order previews and reorder reconciliation` | pizzabi-bot, 2026-11-27T12:57:18+00:00 | `CartViewModel.kt`, `PizzoraApiClient.kt`, `OrdersScreen.kt`, `OrdersViewModel.kt`, Phase8 Android tests | **Phase 8 Android client.** Complete feature. | Depends on API/DTO commits. Adds `Phase8OrdersReorderRobolectricTest`, `Phase8ReorderCartPopulationRobolectricTest`. |
| `bb637467462ef89929220eae254f257315539b2b` — `feat(phase8): Kotlin backend modifiers and contract parity` | pizzabi-bot, 2026-11-27T13:05:14+00:00 | Kotlin backend services/routes/config/modifiers/tests, Rust DTO/service files, shared DTOs, golden vectors | **Phase 8 Ktor parity.** Complete implementation; Ktor must remain until Rust staging is proven. | Depends on Rust/DTO commits. Adds six Phase8 backend test files and parity logs. |
| `5c21fa414db0e2cd40778fa93dd9be17b6cc1c77` — `feat(phase8): complete modifiers, reorder, runtime QA and review` | pizzabi-bot, 2026-11-27T15:03:06+00:00 | Builder/cart/orders/nav/DI code, Phase8 Android tests, backend parity test, large QA evidence set | **Phase 8 integration closure.** Complete for server-backed runtime path; evidence is broad but exact-HEAD live-PG proof remains qualified. | Depends on all prior Phase8 checkpoints. Adds builder/cart/nav/reorder tests and runtime logs. Final independent review passes with conditions. |
| `9a9cf3810d212c44977ed7d39cb5feb0b19862f1` — `chore(phase8): resolve clippy warnings` | pizzabi-bot, 2026-11-27T15:16:56+00:00 | `cart_validation.rs`, `phase8_golden_parity_tests.rs`, `pizzora-uniffi/src/lib.rs`, clippy/review logs | **Phase 8 cleanup.** Complete. | Depends on `5c21fa4`. Clippy and workspace-test logs added. Many later docs still use this as baseline; it is not HEAD. |
| `ab5f9cb804fe7ff2830a21c1e190bfd539dabd00` — `ci(phase8): add temporary full-stack validation workflow` | pizzabi-bot, 2026-11-27T17:16:08+00:00 | `.github/workflows/temp-phase8-validation.yml` | **Temporary CI.** Obsolete; explicitly removed later. | No permanent integration value. Do not reintroduce; authoritative CI already covers validation. |
| `fe45f5632e37c79e865c33f199784659ac79982c` — `build(android): verify Razorpay transitive artifacts` | pizzabi-bot, 2026-11-28T05:48:53+00:00 | `gradle/verification-metadata.xml` | **Build hardening.** Complete. | No tests. Preserves dependency verification for Razorpay transitive artifacts. |
| `7fe817c50458e03a2172bcf13152879a71cf7be0` — `fix(android): enable desugaring and scope lint for generated UniFFI` | pizzabi-bot, 2026-11-28T06:03:14+00:00 | `app/build.gradle.kts`, `app/lint.xml`, `gradle/libs.versions.toml` | **Android build/UniFFI hardening.** Complete. | Depends on Phase8 UniFFI. Required to keep generated UniFFI compatible with API 24 and lint scope. |
| `b595f75b136f7be488fcf0cced6c392c458cb430` — `build(android): verify desugar_jdk_libs artifacts` | pizzabi-bot, 2026-11-28T06:11:34+00:00 | `gradle/verification-metadata.xml` | **Build hardening.** Complete. | No tests. Coupled to `7fe817c`. |
| `46d697f384ce2c9e2e2d993b18b39afc63cdf8f3` — `build(android): verify desugar_jdk_libs_configuration jar` | pizzabi-bot, 2026-11-28T06:24:36+00:00 | `gradle/verification-metadata.xml` | **Build hardening.** Complete. | No tests. Former stale comparison SHA in Phase9 docs. |
| `17c66ee311c4b1eedef8fd8a64be7977c3e52384` — `chore: remove superseded Phase 8 workflow and stale Gradle metadata` | pizzabi-bot, 2026-11-28T09:06:04+00:00 | `.github/workflows/temp-phase8-validation.yml` (deleted), `gradle/verification-metadata.dryrun.xml` (deleted) | **Cleanup.** Complete. | Depends on `ab5f9cb`. Explicitly preserves single authoritative `security-and-ci.yml`. |
| `2c0f0c6ed433df1843f6ac10b537acbe3eb99341` — `docs(phase9): add readiness, scope, architecture, and retirement plans` | pizzabi-bot, 2026-11-28T09:36:45+00:00 | `docs/PHASE9_*.md` | **Phase 9 planning.** Complete as planning evidence; explicitly not authorization for production cutover. | Depends on Phase8 evidence. Better Auth remains NO-GO for claiming preservation. No implementation. |
| `31f24b06ad3dbeeaa0bbfdafa2ab7fa819cbb261` — `chore(infra): add production, staging, and Railway env templates` | pizzabi-bot, 2026-11-28T09:36:48+00:00 | `infra/.env.production.example`, `infra/.env.railway.example`, `infra/.env.rust-staging.example` | **Infrastructure templates.** Complete placeholders only. | No secrets. Railway root templates are unchanged between branches. |
| `9e440ec02dc206a03d21154c471b345547cc6f3a` — `chore(opencode): add cc-switch provider and remove committed proxy key` | pizzabi-bot, 2026-11-28T09:36:50+00:00 | `.opencode/opencode.jsonc` | **Configuration/secret hygiene.** Complete at HEAD; preserves the user’s cc-switch provider addition and reads the proxy key from `OPENCODE_UNLIMITED_PROXY_API_KEY`. | No tests. The old literal remains in earlier Git history and should be rotated if real. |

**Commit-boundary conclusion:** most Phase 4–8 commits are coupled sequences. Selective cherry-picking across those boundaries is unsafe because later commits repair tests, contract casing, persistence, build metadata, and documented evidence from earlier commits in the same chain.

---

## 3. Phase/workstream integration matrix

| Phase / workstream | Commits | Current state | Dependencies | Main paths | Test evidence | Nightly conflicts | Recommendation | Risk |
|---|---|---|---|---|---|---|---|---|
| Repository configuration and OpenCode agents | `4752c67`, config subset of `4ac7939`, `9e440ec` | Complete | None | `.opencode/agents/**`, `.opencode/opencode.jsonc` | No automated tests; security preflight applies | Nightly has no `.opencode` changes; `9e440ec` is current HEAD | **Integrate selectively**; keep cc-switch and env-based key; rotate historical secret | Low |
| Phase 2 UI and authentication | `7a6eb08` | Complete implementation; **one confirmed 2.0× defect** in `CustomerMenuScreen.kt` | None | `ui/**`, `AuthScreens.kt`, `CustomerMenuScreen.kt`, `PizzoraNavHost.kt`, `strings.xml` | Adds `Phase2AuthShellMenuUiTest`, `PizzoraDesignSystemTest`, `OrderDisplayFormattersTest`; no current full Android run at HEAD | Nightly modifies `CustomerMenuScreen.kt`, `PizzoraNavHost.kt`, `strings.xml` | **Split/fix first**: allow menu price text to wrap at 2.0× before integration | Medium |
| Phase 3 catalog and pizza builder | `b9ceeeb` | Complete UI feature; **partial at integration level** because nightly owns a different custom-builder implementation | `7a6eb08`; product decision on canonical builder | `PizzaBuilderScreen.kt`, `PizzaCustomizerSheet.kt`, `CustomerMenuScreen.kt`, `CartViewModel.kt` | `Phase3PizzaBuilderRobolectricTest`, `PizzaBuilderPricingTest` | Nightly `c67ac8c` custom builder modifies 20+ overlapping paths | **Investigate/split**: choose one canonical builder model before porting UI | High |
| Phase 4 cart and re-edit | `eb39643`, `2b97dd1`, `ac65e3b`, plus QA commits `8770d94`, `e09dda7`, `8fa0ed1`, `0ecb5bb`, `d2f71ed`, `c069429`, `09f3905`, `1057d33`, `0c84088` | Implementation complete; **exit gate OPEN / NOT SATISFIED** | Phases 2–3 | `CartRepository.kt`, `CartScreen.kt`, `CartViewModel.kt`, `Daos.kt`, `CouponPickerSheet.kt`, `qa-artifacts/phase4/**` | Source tests exist; not executed in run `46131406834`; only 3/8 screenshots; dedicated workflow never passed | All core cart/nav/string paths are textual conflicts | **Integrate implementation only after conflict resolution**; do not claim gate closure | High |
| Phase 5 checkout and quote integrity | `4ac7939`, `3d8b729`, `6139c64`, `3135232` | Complete; gate documented SATISFIED | Phase 4 cart | `CheckoutQuoteViewModel.kt`, `CheckoutScreen.kt`, `CheckoutViewModel.kt`, `PizzoraNavHost.kt`, `qa-artifacts/phase5/**` | Documented `171/171`, `assembleDebug` PASS, 6/6 captures; not freshly re-run at `9e440ec` | `CheckoutQuoteViewModel.kt`, `CheckoutViewModel.kt`, `PizzoraNavHost.kt`, `strings.xml` conflict | **Integrate after Phase 4** | Medium |
| Phase 6 orders and payments | `38db2c5`, `a8058b7`, `c1f9f39`, `61914d9` | Complete; no real Razorpay capture/refund executed | Phase 5 | `OrdersScreen.kt`, `OrdersViewModel.kt`, `RazorpayPaymentSheet.kt`, `OrderDisplayFormatters.kt`, `qa-artifacts/phase6/**` | Documented `191/191`, focused payment/tracking/history suites green; no live gateway proof | `OrdersScreen.kt`, `PizzoraApiClient.kt`, `strings.xml` conflict | **Integrate after Phase 5** with Razorpay code paths unchanged | Medium–High |
| Phase 7 notifications, profile and updates | `dd6e7be`, `db41169` | Complete implementation; **version-metadata UX defect**; stale provenance docs | Phases 1, 2, 6 | `CustomerProfileScreen.kt`, `NotificationsScreen.kt`, `UpdateScreens.kt`, `PizzoraNavHost.kt`, `qa-artifacts/phase7/**` | Adds Phase7 deep-link/profile/update tests; documented complete; no live device `versionCode` confirmable | `PizzoraNavHost.kt`, `strings.xml` conflict | **Defer until version metadata is aligned**; fix stale report provenance | Medium |
| Phase 8 extended modifiers, Rust/Kotlin parity and reorder | `897b8f9`, `2d4a682`, `a332540`, `c9f10ab`, `ea9bfd1`, `946d900`, `bb637467`, `5c21fa4`, `9a9cf38` | Implementation broad; **blocked** by migration lineage, exact-HEAD live-PG gap, and W4 UniFFI defects | Phases 3, 6; migration decision; backend sign-off | `rust/**`, `shared/contracts/**`, Kotlin backend, builder/cart/orders Android, `qa-artifacts/phase8/**` | Golden parity, Kotlin parity, migration logs, live PG logs at earlier baselines; not proven as one exact HEAD | 14 Rust/shared paths conflict; `0004_*.sql` collision | **Split and investigate first**; integrate only after migration reconciliation and full validation | Critical |
| Phase 9 Rust/Kotlin retirement and shared contracts | `2c0f0c6` | Planning only; no authorization | Owner decision on Better Auth and Ktor retirement | `docs/PHASE9_*.md` | No tests; plan explicitly NO-GO for claiming Better Auth preserved | No nightly Phase9 docs; stale `46d697f`/`9a9cf38` references | **Integrate as planning evidence after provenance update**; do not execute | High if misread as authority |
| CI/CD and emulator QA | `0ecb5bb`, `c069429`, `09f3905`, `1057d33`, `0c84088`, `17c66ee` | Partial; workflow scaffolding exists but never passed | Restored nightly full-validation tier | `.github/workflows/phase4-android-emulator-qa.yml`, `security-and-ci.yml` (nightly) | All 7 recorded Phase4 workflow runs failed; latest `45165671672` failed 2/165 and APK install | UI removes nightly tier, terminal gates and promotion workflow from authoritative CI | **Defer/rework**; restore nightly gates; keep only one authoritative workflow | Critical |
| Docker and Railway infrastructure | `31f24b0`; nightly-only publish-gate commits | UI adds templates only; Railway templates unchanged | None | `infra/.env.*.example`, publish workflows | Docker stages skipped in fast push run | UI removes `environment: production` from publish jobs | **Integrate templates only**; preserve nightly production protections | Medium |
| Documentation and QA evidence | `8770d94`, `e09dda7`, `8fa0ed1`, `3d8b729`, `61914d9`, `dd6e7be`, Phase8/9 docs | Partial/stale | Evidence closure and provenance updates | `public/implementation_plan.md`, `docs/**`, `qa-artifacts/**` | Historical logs only; no fresh full run at HEAD | Nightly lacks these docs/artifacts; plan still says Phase4 OPEN and Phase3 pending | **Integrate with explicit supersession notes**, not silent gate rewrites | Medium |

---

## 4. Target-branch changes (`origin/nightly` not in `ui-ux-changes`)

### 4.1 Nightly-only commit inventory

| SHA / subject | Category |
|---|---|
| `413ff0cb13586b810332d370e9bd5f86f101197a` — `ci(nightly): run full regression and require terminal nightly gate` | CI: full tier and terminal gate on nightly |
| `ca81d9380bf2279a4813189d6c03466641b4ccb2` — `ci(nightly): fail closed on missing SHA identity in nightly gate` | CI: SHA-identity hardening |
| `c67ac8cfac61b26652860e2a1647fb8e14f59483` — `feat: add pizza customization and display support` | Feature: nightly custom pizza builder across Android, Rust, DTOs, docs |
| `208935e1d18988a9c13a0a76d15a5d7ffc212e26` — `fix: restore executable bit on gradlew` | Build config |
| `58c313bac7b739d5f1b8a032cec929b25100b6d3` — `style(rust): apply rustfmt to custom pizza builder changes` | Rust cleanup |
| `fa3a6e5babf2379db59003839bd11aff7a285253` — `fix(rust): drop unused CreateCategoryRequest import` | Rust cleanup |
| `4d2f652fb13d43c55478ed1ffecb6a88e0ff601f` — `test(api): assert COD inventory consumption in pizza builder flow` | API test |
| `74b681463f0be5c25b35b9f23be78005b969d984` — `test: align pizza builder fixtures and RBAC error expectations` | Test alignment |
| `bfced4d6239fbcdf8a27cc2e3a764c8e0e0728ce` — `Merge pull request #11 from imanpr33trai/feat/custom-pizza-builder` | Merge |
| `f211257d3eec925ca9adf4133adde7c36769845a` — `Merge branch 'nightly' into ci/nightly-full-validation` | Merge |
| `187d15e66f6a11a5f253700728fda7e15564eff9` — `Merge pull request #12 from imanpr33trai/ci/nightly-full-validation` | Merge |
| `43a5b126584c7b91a0b071c1e32f5c0f63b493e7` — `ci(main): add main PR terminal gate and main branch protection` | CI governance |
| `bb497c2e45d1c5a7fa7fb6f94f3a29f76dabaab7` — `Merge pull request #13 from imanpr33trai/ci/main-protection` | Merge |
| `b2c571edddffd40e9492f544a332260fb0020797` — `ci(release): protect v* tags and gate production signing` | Release governance |
| `c929354a8a9f86829baf823f1c4f19193b72c4fc` — `docs(runbook): add release tag protection apply commands` | Documentation |
| `cb0d95f46967989fc32d020c285b1c8a54afe3d1` — `ci: add manual nightly promotion and production release protection` | Promotion/release governance |
| `9d8ab872da05d9a875f478175c043f2964a8adc8` — `Merge pull request #15 from imanpr33trai/ci/release-tag-protection` | Merge |
| `415c17bbb38d80abfbf4ed1e22e5d17b2ca44191` — `Merge pull request #16 from imanpr33trai/nightly` | Merge |
| `29c79167b571959180b0a3becc9ba99c0aea55f0` — `Merge pull request #17 from imanpr33trai/main` | Current nightly HEAD / merge |

### 4.2 Features and controls that would be lost by overwriting nightly

Nightly contains work absent from `ui-ux-changes`:

- **Custom pizza builder feature line**: `c67ac8c` plus Rust formatting/import/test follow-ups. It adds `pizzora-core/src/pizza_builder.rs`, `PizzaBuilderEngine.kt`, `0004_custom_pizza_builder.sql`, custom-builder API tests, Android tests, and `docs/CUSTOM_PIZZA_BUILDER.md`.
- **Full nightly validation tier**: `security-and-ci.yml` runs Android prep, parity, PostgreSQL/Redis, Android unit/Robolectric, instrumentation, and both Docker stages on nightly push.
- **Terminal gates**: `Nightly Validation — Complete` and `Main PR Validation — Complete` fail closed on missing required stages and require exact SHA identity.
- **Main/release protection**: `.github/rulesets/release-tag-protection.json`, `promote-nightly-to-main.yml`, `environment: production` on release APK, GitHub release, Kotlin backend image, and Rust backend image publication.
- **Promotion docs**: `docs/ci/main-promotion.md`, `docs/ci/nightly-promotion.md`.
- **Nightly run evidence**: full-validation run `44730866897` at `29c7916` succeeded across all stages.

### 4.3 Nightly-to-UI file diff summary

`git diff --name-status origin/ui-ux-changes...origin/nightly` shows 64 files / +10,954 / −518, concentrated in:

- `.github/workflows/security-and-ci.yml`
- `.github/workflows/promote-nightly-to-main.yml`
- `.github/rulesets/release-tag-protection.json`
- `.github/workflows/publish-backend.yml`
- `.github/workflows/publish-rust-backend.yml`
- `app/src/main/java/com/example/cart/**`
- `app/src/main/java/com/example/catalog/**`
- `app/src/main/java/com/example/core/domain/**`
- `rust/crates/pizzora-api/**`
- `rust/crates/pizzora-core/src/pizza_builder.rs`
- `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql`
- `rust/crates/pizzora-uniffi/src/lib.rs`
- `shared/contracts/src/main/kotlin/com/pizzora/contracts/PizzaBuilderEngine.kt`

### 4.4 Files modified by both branches

Thirty files are changed from the common base on both sides:

```text
app/src/main/java/com/example/cart/CartRepository.kt
app/src/main/java/com/example/cart/CartScreen.kt
app/src/main/java/com/example/cart/CartViewModel.kt
app/src/main/java/com/example/catalog/CustomerCatalogViewModel.kt
app/src/main/java/com/example/catalog/CustomerMenuScreen.kt
app/src/main/java/com/example/catalog/PizzaCustomizerSheet.kt
app/src/main/java/com/example/checkout/CheckoutQuoteViewModel.kt
app/src/main/java/com/example/checkout/CheckoutViewModel.kt
app/src/main/java/com/example/core/network/PizzoraApiClient.kt
app/src/main/java/com/example/navigation/PizzoraNavHost.kt
app/src/main/java/com/example/orders/OrdersScreen.kt
app/src/main/res/values/strings.xml
rust/crates/pizzora-api/src/dto.rs
rust/crates/pizzora-api/src/router.rs
rust/crates/pizzora-api/src/services/cart.rs
rust/crates/pizzora-api/src/services/catalog.rs
rust/crates/pizzora-api/src/services/checkout.rs
rust/crates/pizzora-api/src/services/pricing.rs
rust/crates/pizzora-api/src/unit_tests.rs
rust/crates/pizzora-api/tests/pg18_http_contracts.rs
rust/crates/pizzora-api/tests/pg18_realtime_ws.rs
rust/crates/pizzora-core/src/cart_validation.rs
rust/crates/pizzora-core/src/lib.rs
rust/crates/pizzora-core/tests/unit_and_edge_tests.rs
rust/crates/pizzora-db/src/migrator.rs
rust/crates/pizzora-db/src/orders.rs
rust/crates/pizzora-uniffi/src/lib.rs
shared/contracts/src/main/kotlin/com/pizzora/contracts/CartDto.kt
shared/contracts/src/main/kotlin/com/pizzora/contracts/CatalogDto.kt
shared/contracts/src/main/kotlin/com/pizzora/contracts/OrderDto.kt
```

A non-destructive `git merge-tree <merge-base> origin/nightly origin/ui-ux-changes` simulation reports `changed in both` with conflict markers for **all 30** of these files. A direct merge is therefore not a low-conflict operation.

### 4.5 Nightly changes that must be absorbed before feature work

1. Restore/preserve the nightly full-validation tier and terminal gates in the integration branch.
2. Preserve promotion workflow and release-tag protection.
3. Decide the fate of nightly’s custom-builder schema/domain before porting UI Phase 8 extended modifiers.
4. Preserve nightly’s existing API tests and RBAC/error expectations when refactoring shared DTOs.
5. Do not overwrite `docs/CUSTOM_PIZZA_BUILDER.md` or CI promotion docs with UI-branch versions that omit them.

---

## 5. File-overlap and conflict analysis

### 5.1 Git textual merge conflicts

The merge simulation found 30 textual conflict files, exactly the overlap list in Section 4.4. Representative conflict examples:

- `CartRepository.kt`: nightly defines `addConfiguredPizza`; UI defines `updateCustomizedItem`, `removeItemWithSnapshot`, `restoreRemovedItem`.
- `CartScreen.kt` and `CartViewModel.kt`: nightly custom-builder flows vs UI re-edit/undo flows and sticky-dock/IME changes.
- `CustomerMenuScreen.kt` and `PizzaCustomizerSheet.kt`: two different builder/customization UX models.
- `rust/crates/pizzora-api/src/dto.rs`, `router.rs`, `services/{cart,catalog,checkout,pricing}.rs`: both branches add different endpoints, fields and validation logic.
- `shared/contracts/**/CartDto.kt`, `CatalogDto.kt`, `OrderDto.kt`: conflicting DTO extensions.
- `pizzora-uniffi/src/lib.rs`: different exported surface for custom builder vs Phase 8 modifiers/reorder.
- `strings.xml`: additive but highly collision-prone string resource edits.

### 5.2 Semantic conflicts

| Conflict | Description | Resolution requirement |
|---|---|---|
| Custom builder ownership | Nightly `c67ac8c` introduces `PizzaBuilderEngine`/`pizza_builder.rs`; UI `b9ceeeb`/Phase8 introduces a different builder UI and modifier model. | Product/architecture decision: one canonical builder contract. Do not merge both in parallel. |
| Cart re-edit vs custom-builder add | Nightly `addConfiguredPizza` and UI `updateCustomizedItem` represent overlapping mutation semantics. | Define one repository/API contract that supports both create and re-edit atomically. |
| Migration V4 collision | Nightly `0004_custom_pizza_builder.sql` vs UI `0004_product_toppings.sql`. A naive merge creates two SQLx V4 migrations and breaks deterministic migration history. | Keep exactly one `0004`. Recommended: preserve nightly V4; renumber UI V4–V11 to V12–V19; update `migrator.rs` expectations. |
| API contract divergence | Nightly adds custom-builder DTOs/KDS; UI adds cheese/sauce/standard-topping/half-and-half/reorder DTOs. | Reconcile DTOs before client or backend integration; run golden and serialization parity. |
| UniFFI divergence | Both branches expand `pizzora-uniffi/src/lib.rs` with different exported capabilities. | Regenerate bindings once, then run Android compile/Robolectric/instrumentation and native parity tests. |
| CI trigger/gate semantics | Nightly full validation runs on nightly push; UI removes that tier and both terminal gates. | Restore nightly conditions and terminal jobs; do not accept a skipped stage as success. |
| Release governance | UI removes `environment: production`, ancestry checks, promotion workflow and tag protection. | Restore before any publication; these are not optional cleanup. |
| Documentation authority | UI plan says Phase4 OPEN; later docs claim substantial completion; Phase9 docs contain conflicting scope definitions. | Add explicit supersession/provenance notes; do not silently flip canonical gates. |

### 5.3 Database migration incompatibility

Flyway V1–V3 and SQLx 0001–0003 are byte-identical across branches:

| Content | SHA-256 |
|---|---|
| V1 / `0001_core_schema.sql` | `2e0390fe9fba97d8fc51fbabe3e6979b67cc55de8da67390a0aea66854392ce9` |
| V2 / `0002_seed_rbac_and_settings.sql` | `a2f365973bc6f38632173271bc5a6c23fc60f73e2618c225f452faf4eb662f4c` |
| V3 / `0003_hot_path_indexes.sql` | `673409d1d2021f3390d5b2a744a5e98f58021692021bdd01b2d214322766b21a` |

These must remain immutable because `migrator.rs` verifies pinned Flyway checksums and adopts V1–V3 into `_sqlx_migrations`.

The conflict begins at V4:

- Nightly: `rust/crates/pizzora-db/migrations/0004_custom_pizza_builder.sql`, SHA-256 `cf787c718ac96eaf6606231d32c993abcfc23d926d6a4f8c75613c2619149ec1`.
- UI: `rust/crates/pizzora-db/migrations/0004_product_toppings.sql`, SHA-256 `39a079bd96c4ecd69e301ce205ae395148a05392613e002ceeca17c94c92a263`.

UI also adds `0005_cheeses.sql` through `0011_modifier_indexes.sql`; nightly has no equivalents.

**Required decision:** because the integration base is `origin/nightly`, the least-destructive default is to retain nightly’s `0004` and renumber UI’s `0004`–`0011` as `0012`–`0019`, then update `migrator.rs` expected-version/admin checks and golden evidence. Any alternative that rewrites nightly’s applied V4 requires explicit approval and upgrade testing from already-migrated nightly databases.

### 5.4 CI workflow trigger and job dependency conflicts

Authoritative workflow blobs differ:

- Nightly `security-and-ci.yml`: `103f3c1da54958b43610eae35bedbc7128bc2f60`.
- UI `security-and-ci.yml`: `ed47da5ceb52ac2c75f4b217a222e53e95037ebf`.

Both use push on `'**'` and release tags, PR, dispatch and nightly schedule. The difference is tier gating:

| Stage | Nightly push | UI push |
|---|---|---|
| Android prep | Runs | Skipped |
| Rust/Kotlin parity | Runs | Skipped |
| PostgreSQL/Redis integration | Runs | Skipped |
| Android unit/Robolectric | Runs | Skipped |
| Android instrumentation | Runs | Skipped |
| Kotlin Docker | Runs | Skipped |
| Rust Docker | Runs | Skipped |
| `Nightly Validation — Complete` | Present, fail-closed | Removed |
| `Main PR Validation — Complete` | Present, fail-closed | Removed |
| Production environment on release/publish jobs | Present | Removed |
| Nightly promotion workflow/ruleset | Present | Deleted |

UI also makes `test-rust-integration` depend on `test-rust-parity`; on a feature push, parity is skipped, so downstream full-validation jobs are skipped too. This is intentional fast-CI behavior for feature pushes, but it must not become the nightly baseline.

### 5.5 Duplicate or obsolete files

- `.github/workflows/temp-phase8-validation.yml`: added in `ab5f9cb`, removed in `17c66ee`; do not restore.
- `gradle/verification-metadata.dryrun.xml`: removed in `17c66ee`; nightly still has it, but UI considers it unreferenced. This is a low-risk cleanup decision to make explicitly.
- `qa-artifacts/phase5/superseded/**`: intentionally retained copies; must not be mistaken for canonical evidence.
- `qa-artifacts/phase4/investigation/**`: investigation images, not substitutions for the eight canonical captures.
- `docs/PHASE9_*.md`: two non-canonical Phase 9 definitions; planning evidence only.

---

## 6. CI and test coverage assessment

### 6.1 Authoritative workflow

The only authoritative general CI workflow is `.github/workflows/security-and-ci.yml`. Do not create a duplicate full-validation workflow. The Phase 4 emulator workflow is a specialized supplement; it does not replace the authoritative gate.

### 6.2 Reported successful push run

GitHub Actions run: <https://github.com/imanpr33trai/pizzabi/actions/runs/46131406834>

- Event: `push`
- Branch/ref: `ui-ux-changes`
- SHA: `9e440ec02dc206a03d21154c471b345547cc6f3a`
- Conclusion: `success`
- Workflow blob used: UI blob `ed47da5ceb52ac2c75f4b217a222e53e95037ebf`

Succeeded jobs:

- Stage 0 — Security & Repository Preflight
- Stage 1 — Kotlin Shared Contracts & Backend Tests
- Stage 1 — Rust Formatting, Clippy & Workspace Check
- Stage 3 — Rust Workspace Unit Tests
- CI Summary

Skipped jobs:

- Android Build Preparation
- Rust/Kotlin Parity Gate
- PostgreSQL 18.6 & Redis Integration
- Android Unit & Robolectric Tests
- Android Instrumentation Tests
- Kotlin Backend Docker
- Rust Backend Docker
- Debug Preview APK
- Signed Release APK
- GitHub Release

Observed commands/results from that run:

- `bash infra/security-check.sh` → PASS.
- `./gradlew -PbackendOnly=true :shared:contracts:test :backend:test --no-daemon` → BUILD SUCCESSFUL, with both test tasks reported `FROM-CACHE`; golden fixture diff passed.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo check --workspace --all-features --locked`, `cargo tree -p pizzora-core -e no-dev` → PASS.
- `cargo test --workspace --all-features --locked` → `67 passed, 0 failed, 21 ignored`.

The 21 ignored tests are DB/integration tests; Stage 4 was skipped. CI Summary explicitly labels the tier `fast CI (feature branch push)` and is reporting-only: it never fails the run.

**Conclusion:** run `46131406834` proves a narrow fast tier only. It is not evidence of Android, emulator, parity, PostgreSQL/Redis, Docker, APK, release, or publication validation.

### 6.3 Nightly full-validation evidence

Nightly run `44730866897` at `29c79167b571959180b0a3becc9ba99c0aea55f0` succeeded with the full tier, including:

- Android preparation
- Rust/Kotlin parity
- PostgreSQL/Redis integration
- Android unit/Robolectric
- Android instrumentation
- Kotlin and Rust Docker validation
- `Nightly Validation — Complete`
- `Main PR Validation — Complete`

That evidence is valid only for nightly SHA `29c7916`. It does not validate UI SHA `9e440ec`.

### 6.4 Phase 4 emulator QA workflow

`.github/workflows/phase4-android-emulator-qa.yml` exists only on UI. Triggers are `pull_request`, `workflow_dispatch`, and weekly schedule `0 3 * * 1`; there is no push trigger, so it did not run for `46131406834`.

All seven recorded runs failed:

```text
45165671672, 45001639154, 44999774738, 44998745950,
44997482742, 44996542628, 44996484084
```

Latest failure `45165671672` at `3d8b729c2ee7271c455cdabb6450a66ce73ff77a`:

- Stage B: `165 tests completed, 2 failed`.
  - `Phase5CheckoutQuoteIntegrityRobolectricTest.addAddressDialogRetainsTypedValuesAcrossRotation` — `AppNotIdleException`.
  - `Phase6MediaAndCatalogTest.ImageCompressor scales oversized bitmaps...` — `OutOfMemoryError`.
- Stage E: `adb install -r "$APK_FILE"` resolved to an empty filename.
- Stages F/G skipped.

Required Phase 4 captures: 8 in the active handoff/recovery docs, though `public/implementation_plan.md:953` inconsistently says 6. Only 3 exist:

```text
p4_cart_items_coupon_dark_412dp_1.0x.png
p4_cart_items_coupon_light_320dp_1.5x.png
p4_coupons_grouped_dark_412dp_1.0x.png
```

Missing:

```text
p4_cart_tablet_split_light_840dp_1.0x.png
p4_cart_empty_dark_360dp_1.0x.png
p4_cart_clear_dialog_dark_360dp_1.0x.png
p4_cart_undo_snackbar_dark_412dp_1.0x.png
p4_cart_edit_discontinued_dark_360dp_1.0x.png
```

### 6.5 Validation matrix by workstream

| Validation | Current evidence | Required before integration |
|---|---|---|
| Security checks | Fast run preflight PASS | Re-run on each stacked PR; keep `infra/security-check.sh` and workflow YAML validation |
| Rust fmt / Clippy / workspace check | PASS at `9e440ec` fast tier | PASS on integration branch after each Rust-touching step |
| Rust unit tests | 67 passed / 21 ignored at `9e440ec` | Full workspace tests with integration tier enabled |
| Kotlin contracts and backend tests | PASS at `9e440ec`, but tasks were `FROM-CACHE` | Fresh non-cached run on integration branch |
| Rust/Kotlin parity | Skipped on UI push; nightly gate exists | Full parity gate on integration branch; golden vectors and wire contracts |
| PostgreSQL and Redis integration | Skipped on UI push; 21 Rust tests ignored | Fresh PostgreSQL 18.6 + Redis run; fresh DB and upgrade paths |
| Android unit and Robolectric | UI push skipped; Phase4 workflow last failed 2/165 | Full suite green at the exact integration SHA |
| Android instrumentation | UI push skipped; Phase4 Stage F skipped | API 36 emulator instrumentation green |
| Docker build validation | UI push skipped | Kotlin and Rust Docker stages green |
| API and worker integration | Covered by DB/integration suites and Phase8 fixture logs where available | Re-run outbox/worker, webhook, retry/idempotency and reorder paths after contract merge |
| Migration validation | Phase8 logs at older baselines; exact-HEAD live-PG proof qualified | `--preflight-only` and `--migrate-only` on fresh DB and Flyway V1–V3 upgraded DB; no duplicate V4 |
| Release/publication controls | Nightly protected; UI removed protections | Preserve nightly protections before any release; no release validation from UI fast tier |

---

## 7. Integration strategy comparison

| Strategy | Assessment |
|---|---|
| **A — Single large PR** | Rejected. 43 UI commits, 949-file direct tree delta, 30 textual conflicts, a migration V4 collision, CI governance removals, and two confirmed UI defects make review and validation effectively unbounded. Rollback would be all-or-nothing. |
| **B — Phase-based PRs** | Sound in principle, but unsafe if started directly from current `ui-ux-changes` or if PRs are cherry-picked without reconciling nightly first. Requires a stable shared base and explicit migration/CI decisions. |
| **C — Dedicated integration branch** | **Recommended.** Start from current `nightly`, preserve its governance, then port UI phases in ordered, validated increments. Stack PRs from the integration branch to `nightly`; nightly never sees a partially reconciled state. |
| **D — Selective cherry-picking** | Rejected as primary strategy. Phase 4–8 commits are coupled: later commits repair tests, API casing, reorder persistence, migration metadata, Gradle verification and docs. Safe only for the small config/template commits after explicit review. |

**Recommendation:** Strategy C with B-style stacked PR boundaries. Use cherry-pick only for isolated configuration commits (`4752c67`, `31f24b0`, and the config portion of `9e440ec`) after review; do not cherry-pick Phase 4–8 commit ranges.

### 7.1 Non-negotiable architecture constraints

- Rust becomes the sole authoritative backend.
- Ktor remains in production until Rust staging is proven.
- Better Auth must be preserved; Phase 9 documents explicitly say NO-GO for claiming it is preserved.
- Staging uses a separate fresh Rust-owned PostgreSQL database.
- SQLx owns new Rust migrations.
- Historical Flyway V1–V3 remain byte-identical and immutable.
- Production cutover requires separate approval; Phase 9 planning is not authorization.
- Android Kotlin/Jetpack Compose and UniFFI integration must stay consistent.
- Razorpay behavior must not be silently changed.
- Do not duplicate the authoritative `security-and-ci.yml`.

---

## 8. Recommended integration strategy

**Integration branch name:** `integration/nightly-ui-ux-phased`
**Starting target SHA:** `29c79167b571959180b0a3becc9ba99c0aea55f0` (`origin/nightly`)
**Never use `9e440ec` as the integration base.** It lacks nightly’s custom-builder line, terminal gates, promotion workflow and release protections.

### 8.1 Preconditions before porting any feature

1. Create the integration branch from `origin/nightly` at `29c7916`.
2. Keep nightly’s `security-and-ci.yml`, `.github/rulesets/release-tag-protection.json`, `promote-nightly-to-main.yml`, and publish-job `environment: production`.
3. Decide migration lineage: retain nightly `0004_custom_pizza_builder.sql`; renumber UI `0004`–`0011` to `0012`–`0019`; update `migrator.rs` and all migration evidence.
4. Decide one canonical custom-builder contract before porting UI builder/Phase8 code.
5. Fix the 2.0× menu-price clipping in `CustomerMenuScreen.kt`.
6. Align version metadata so `v0.6.1`/code `6001` is not displayed as an update from local default `1.0`/code `1`.
7. Rotate the historical proxy key if real; `9e440ec` moved it to an env reference but earlier history still contains the literal.

### 8.2 Ordered integration roadmap

| Step | Phase / group | Commit group | Depends on | Likely conflicts | Required conflict decisions | Tests after step | PR boundary |
|---:|---|---|---|---|---|---|---|
| 0 | Nightly baseline preservation | No source commits; base `29c7916` | — | None if no source ported | Keep nightly gate/workflow/ruleset; decide V4 lineage | Re-run full nightly validation at `29c7916`; record run URL | Not a feature PR; precondition |
| 1 | Tooling/config templates | `4752c67`, `31f24b0`, config-only portion of `9e440ec` | Step 0 | Low; `.opencode/opencode.jsonc` only | Preserve cc-switch and env-based key; rotate old secret | Security preflight; workflow unchanged check | PR-1: tooling/config only |
| 2 | Phase 2 UI foundation | `7a6eb08` | Step 1; 2.0× fix | `CustomerMenuScreen.kt`, `PizzoraNavHost.kt`, `strings.xml`, `ui/**` | Adopt UI component API but keep nightly behavior where required; wrap price text at 2.0× | Android unit/Robolectric, instrumentation, 2.0× menu capture, full CI | PR-2: design system/auth/menu foundation |
| 3 | Phase 3/4 builder and cart | `b9ceeeb`, `eb39643`, `2b97dd1`, `ac65e3b`, `8770d94`, `e09dda7`, `8fa0ed1`, `0ecb5bb`, `d2f71ed`, `c069429`, `09f3905`, `1057d33`, `0c84088` | Steps 1–2; builder decision | All cart/menu/nav/string paths | Merge nightly `addConfiguredPizza` with UI re-edit/undo; single builder contract; keep Phase4 gate OPEN | Android unit/Robolectric, instrumentation, cart flows, emulator QA with 8 captures and 11 flows, full CI | PR-3: builder/cart implementation + QA infrastructure |
| 4 | Phase 5 checkout | `4ac7939`, `3d8b729`, `6139c64`, `3135232` | Step 3 | `CheckoutQuoteViewModel.kt`, `CheckoutViewModel.kt`, `PizzoraNavHost.kt`, `strings.xml` | Preserve quote-generation guards and nightly checkout behavior | Phase5 main/10/11/15/19 suites, full suite, assembleDebug, full CI | PR-4: checkout/quote integrity |
| 5 | Phase 6 orders/payments | `38db2c5`, `a8058b7`, `c1f9f39`, `61914d9` | Step 4 | `OrdersScreen.kt`, `PizzoraApiClient.kt`, `strings.xml` | Preserve Razorpay amount/key/attempt mapping, `retry.enabled=false`, process-death restoration | Payment/tracking/history suites, Razorpay integration tests, full CI | PR-5: orders/payments |
| 6 | Phase 7 profile/notifications/updates | `dd6e7be`, `db41169` | Step 5 | `PizzoraNavHost.kt`, `strings.xml`, update tests | Fix version-name/code mismatch; correct Phase7 provenance to `db41169` | Phase7/15/19/2 tests, update dialog Robolectric at 1.5×/2.0×, full CI | PR-6: profile/notifications/update |
| 7 | Phase 8 migrations/contracts/Rust/Kotlin/UniFFI | `897b8f9`, `2d4a682`, `a332540`, `c9f10ab`, `ea9bfd1`, `946d900`, `bb637467`, `5c21fa4`, `9a9cf38` | Steps 3, 5; migration and builder decisions | 14 Rust/shared paths plus all DTOs and UniFFI | Renumber migrations; one DTO contract; regenerate UniFFI; remediate or waive W4 defects | Rust fmt/clippy/check/test, Kotlin/contract tests, parity, live PG/Redis, migration fresh+upgrade, Docker, Android | PR-7: Phase8 backend/contract/runtime |
| 8 | Phase 8 Android build hardening | `fe45f56`, `7fe817c`, `b595f75`, `46d697f`, `17c66ee` | Step 7 | `app/build.gradle.kts`, `app/lint.xml`, `gradle/libs.versions.toml`, verification metadata | Keep authoritative workflow; do not restore temp workflow/dryrun metadata | Gradle dependency verification, assembleDebug, lint, full CI | PR-8: build hardening/cleanup |
| 9 | Phase 9 planning and QA evidence | `2c0f0c6`, plus documentation subsets from earlier commits | Step 8; evidence/provenance updates | `docs/**`, `public/implementation_plan.md`, `qa-artifacts/**` | Mark supersession explicitly; record Phase3/4 status; Better Auth NO-GO; no production execution | Documentation consistency check; final full validation | PR-9: docs/evidence/planning only |

### 8.3 Required conflict-resolution decisions in detail

1. **Migration sequence:** recommended `0004_custom_pizza_builder.sql` remains V4; UI V4–V11 become V12–V19. Update every reference in `migrator.rs`, migration evidence, runbooks and Phase8 docs.
2. **Builder model:** choose either nightly’s custom-builder engine or UI’s extended-modifier builder as canonical; if both are required, define a layered contract where nightly V4 provides base custom pizza rules and UI V12+ adds modifiers.
3. **Cart contract:** support both `addConfiguredPizza` and re-edit/undo semantics in one repository interface; avoid retaining two divergent item identity models.
4. **DTOs:** merge `ProductImageStatus`, custom-builder fields and Phase8 modifier fields into one serialization contract; keep golden fixture hash updated.
5. **UniFFI:** regenerate once from the reconciled Rust surface; validate Kotlin bindings and Android compile/lint/Unit/Robolectric/instrumentation.
6. **CI:** restore nightly tier conditions and terminal gates; keep the Phase4 emulator workflow as supplemental and fix its APK path/flaky tests before relying on it.
7. **Release:** retain all nightly production protections; never integrate the UI deletions of release gates.
8. **Docs:** use explicit “superseded by” notes. Do not silently change Phase4 from OPEN to SATISFIED without live evidence.

### 8.4 Rollback approach

- Each stacked PR is a single revertible unit on the integration branch; `nightly` stays untouched until a PR passes its gate.
- Before merging a step, tag the integration branch parent SHA.
- Application rollback: `git revert` the step PR on the integration branch; if already on nightly, revert there and re-run full nightly validation.
- Database rollback: migrations are additive/nullable expand-and-contract. Roll back application binaries, not by destructive down-migration. Keep old DTO fields optional so prior clients remain forward-compatible.
- Contract/UniFFI rollback: restore previous generated bindings together with the reverted Rust surface; do not leave code and bindings at different revisions.
- CI rollback: restore the nightly workflow blob `103f3c1…` and promotion/ruleset files from `29c7916` before any other remediation.
- Release rollback: if a release was created from a bad integration state, stop promotion, preserve artifacts for forensics, and require re-approval from nightly; do not force-push or rewrite tags.

---

## 9. Ordered integration summary and acceptance criteria

### 9.1 PR boundaries

| PR | Scope | Acceptance criteria |
|---|---|---|
| PR-1 | Tooling/config only | No workflow, app, backend or migration change; security preflight PASS; secret env reference verified |
| PR-2 | Phase2 UI foundation | 2.0× menu clipping fixed; Android unit/Robolectric + instrumentation PASS; nightly full CI PASS |
| PR-3 | Phase3/4 builder + cart + emulator QA infra | One builder contract; cart re-edit/undo tests PASS; Phase4 gate still honestly OPEN until live evidence; full CI PASS |
| PR-4 | Phase5 checkout | Quote-integrity suite PASS; no stale total overwrite; full suite green; full CI PASS |
| PR-5 | Phase6 orders/payments | Razorpay behavior unchanged; payment/tracking/history PASS; process-death restoration intact; full CI PASS |
| PR-6 | Phase7 profile/notifications/update | Deep-link and confirmation-dialog tests PASS; version metadata coherent; full CI PASS |
| PR-7 | Phase8 backend/contract/runtime | One V4 lineage; fresh+upgrade migrations PASS; Rust/Kotlin/parity/PG/Redis/Docker PASS; W4 defects fixed or explicitly waived |
| PR-8 | Phase8 build hardening | Dependency verification, lint, desugaring and UniFFI compile PASS; no duplicate workflow |
| PR-9 | Phase9 planning/docs/evidence | Provenance corrected; Plan status explicit; Better Auth NO-GO preserved; no production action authorized |

### 9.2 Per-step gate requirements

Every PR must pass the authoritative nightly full-validation tier at the exact merge commit:

- `infra/security-check.sh`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`
- `cargo check --workspace --all-features --locked`
- `cargo test --workspace --all-features --locked`
- Rust/Kotlin parity gate
- Fresh non-cached Gradle contracts/backend tests
- PostgreSQL 18.6 + Redis integration
- Android unit and Robolectric tests
- Android API 36 instrumentation
- Kotlin and Rust Docker validation
- Migration preflight/migrate on fresh DB and Flyway V1–V3 upgraded DB
- Nightly terminal gate with exact SHA identity

A skipped stage is not a pass. CI Summary is informational only.

---

## 10. Risks and unresolved decisions

| Risk / decision | Status | Required action |
|---|---|---|
| Duplicate SQLx V4 migrations | **Unresolved, critical** | Keep nightly V4; renumber UI V4–V11; test fresh and upgraded databases |
| 30 textual conflict files | **Unresolved, critical** | Resolve on integration branch in phase order; no big-bang merge |
| Nightly CI/release governance removed on UI | **Unresolved, critical** | Preserve nightly workflow, ruleset, promotion workflow and production environments |
| Phase4 exit gate | **OPEN / NOT SATISFIED** | Capture 5 missing PNGs, review all 8, complete 11 live flows and accessibility checks |
| Phase3 manual visual/device QA | **Pending** | Close or explicitly waive before claiming full UI readiness |
| Phase4 emulator workflow | Never passed; 7 failed runs | Fix 2 Robolectric flakes, APK path bug, backend/seed availability, and rerun |
| 2.0× menu price clipping | Confirmed at `9e440ec` | Fix layout before PR-2 |
| Misleading `v1.0 → v0.6.1` update dialog | Confirmed | Align version metadata and use code-inclusive summary or equivalent |
| Better Auth preservation | **NO-GO** in Phase9 docs | Owner decision; do not relabel custom auth as Better Auth |
| Phase9 scope | Conflicting non-canonical definitions | Record approved scope before any implementation |
| UniFFI W4 defects | Open | Fix or explicitly waive before native-bridge reliance |
| Exact-HEAD live PostgreSQL evidence for Phase8 | Qualified | Re-run live PG at integration SHA |
| Real Razorpay capture/refund | Not executed | Keep behavior unchanged; require production approval before real-money validation |
| Proxy key in Git history | Confirmed by commit `9e440ec` | Rotate if real |
| Phase7 report provenance | Stale (`dd6e7be`) | Update to `db41169` |
| 6 vs 8 Phase4 screenshot discrepancy | Unresolved | Use stricter 8-capture list and reconcile plan text |
| Production API DNS | `api.pizzora.app` did not resolve in audit environment | Validate in controlled staging before any cutover |

---

## 11. Test and evidence caveats

This audit did not execute Gradle tests, emulator runs, live PostgreSQL migrations, Docker builds, or production API calls. All PASS claims above are attributed to their actual source:

- GitHub run `46131406834`: fast tier only at `9e440ec`.
- GitHub run `44730866897`: full nightly tier at `29c7916`.
- GitHub run `45165671672`: failed Phase4 emulator workflow at `3d8b729`.
- Repository logs/XML under `qa-artifacts/phase5`, `phase6`, `phase7`, `phase8`: historical evidence, not a fresh full run at current HEAD.
- `public/implementation_plan.md` and phase reports: documented status; contradictions are called out rather than silently trusted.

---

## 12. Final readiness verdict

**NOT READY — ADDITIONAL WORK REQUIRED**

The source branch contains substantial completed work, but it is not ready to enter `nightly` as a direct merge or single PR. The blockers are concrete: 43 diverged commits against 19 nightly commits, 30 textual conflict files, a competing SQLx V4 migration, removal of nightly CI/release protections, a Phase4 gate that remains explicitly open, a Phase4 emulator workflow with no passing run, two confirmed UI defects, unresolved Better Auth/Phase9 decisions, and open UniFFI/exact-HEAD live-PG evidence gaps.

**First safe integration step:** create `integration/nightly-ui-ux-phased` from `origin/nightly` at `29c79167b571959180b0a3becc9ba99c0aea55f0`, preserve all nightly CI/release governance, and resolve the migration/builder decisions before porting any application commit. No application feature should be merged until that baseline is validated.
