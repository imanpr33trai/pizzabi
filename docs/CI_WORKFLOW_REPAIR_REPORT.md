# PIZZORA — CI Workflow Repair & Emulator Pipeline Removal Report

| Field | Value |
|---|---|
| Task | GitHub Actions audit, failure investigation, root-cause repair, and removal of the Android emulator APK-install-and-launch pipeline |
| Date | 2026-12-02 |
| Branch | `ci-fix-workflows` (created from `ui-ux-changes` @ `9e440ec02dc206a03d21154c471b345547cc6f3a`) |
| M3 isolation | **PR #43 (`rust-m3-core`) was not modified, reset, rebased, or force-pushed.** No M3 implementation change is included. |

---

## 1. Initial workflow inventory (before)

| Workflow | Purpose | Status at audit |
|---|---|---|
| `.github/workflows/security-and-ci.yml` | Tiered CI: preflight, Rust fmt/clippy/check/unit, Kotlin contracts+backend, Android prep, Rust/Kotlin parity, **PostgreSQL/Redis integration**, Android unit & Robolectric, **Android instrumentation on an API 36 emulator**, Docker validation, APK builds, releases | PR runs failing (Stage 4 + Stage 5) |
| `.github/workflows/phase4-android-emulator-qa.yml` | **Dedicated emulator pipeline** (873 lines, 8 stages: setup, unit tests, debug APK, emulator boot, **install & launch app**, instrumentation, screenshots, diagnostics) | Failing on schedule **and** on PR #43 |
| `.github/workflows/publish-rust-backend.yml` | Rust backend image build/publish (workflow_call + dispatch) | Green when invoked |
| `.github/workflows/publish-backend.yml` | Kotlin backend image build/publish (workflow_call + dispatch) | Green when invoked |

Composite actions: `.github/actions/setup-android-rust` (used by both Android pipelines). Scripts: `android-emulator-readiness.sh`, `run-android-instrumentation.sh`, `collect-android-diagnostics.sh`, `generate-release-metadata.py`.

## 2. Failed workflow runs investigated (actual GitHub Actions evidence)

| Run | Workflow / event / branch | Failed jobs | Actual error | Root cause | Correction |
|---|---|---|---|---|---|
| [46909303105](https://github.com/imanpr33trai/pizzabi/actions/runs/46909303105) | Security, CI & Release · pull_request · `rust-m3-core` (PR #43) | Stage 4 — PostgreSQL 18.6 & Redis Integration | `pg18_checkout_accepts_and_persists_phase8_modifiers` FAILED → 400 `HALF_AND_HALF_CONFIG_NOT_IN_PRODUCT` on a correctly-seeded row (verified by direct DB inspection in the isolated test database) | **M3 commit `9ccfa3f` regression**: `load_extended_catalog_ref_lookup` normalizes and returns `base.half_and_half_configs` (empty — the base loader never loads configs) instead of the freshly-loaded local map, so every half-and-half cart write fails | **Out of scope here**: fixing it means pushing to `rust-m3-core`, which modifies PR #43 (forbidden by this task). One-line fix documented in `docs/RUST_PORT_M3_REPORT.md` §4; CI reproduced the failure independently, confirming the local diagnosis |
| 46909303105 (same run) | Stage 5 — Android Unit & Robolectric Tests | `:app:testDebugUnitTest` — 230 tests, 2 failed: `Phase16NotificationsRobolectricTest.notificationsViewModel_markAllAsRead_andClearSessionState_wipesRoomInbox` (`kotlinx.coroutines.test.UncaughtExceptionsBeforeTest`) and `Phase8BuilderNavWiringRobolectricTest:165` (`AssertionError`) | Application-level Robolectric test failures; M3 changed no `app/` code and Stage 1/2 (Kotlin contracts + parity) passed | **Application test issue, not CI configuration.** The nightly run on `ui-ux-changes` passed Stage 5 earlier the same day; the notifications failure pattern (`UncaughtExceptionsBeforeTest`) is a known flaky-class failure. Not repairable as CI config; no test was weakened or marked ignored. Flagged to the owner for a follow-up application-level look |
| [46909302846](https://github.com/imanpr33trai/pizzabi/actions/runs/46909302846) | Phase 4 Android Emulator QA · pull_request · `rust-m3-core` | Emulator pipeline | (pipeline removed; see §4) | Emulator install/launch pipeline broken by design/environment | **Pipeline removed** |
| [46420453749](https://github.com/imanpr33trai/pizzabi/actions/runs/46420453749) | Phase 4 Android Emulator QA · schedule · `ui-ux-changes` | **Stage E — Install & Launch App failure** (Stage D boot succeeded; F/G skipped) | The install-and-launch stage fails on the weekly schedule — recurring red run | The emulator install/launch pipeline does not work reliably on hosted runners | **Pipeline removed** — stops the recurring scheduled failure |
| [46594493466](https://github.com/imanpr33trai/pizzabi/actions/runs/46594493466) | Security, CI & Release · pull_request · `ui-ux-nightly-integration` (Dec 1) | Stage 5 (and downstream) | Gradle **dependency verification failed** for `com.razorpay:core:1.0.23` / `standard-core:1.7.23` missing from `gradle/verification-metadata.xml` | Missing checksum allowlist entries for Razorpay transitive artifacts | **Already fixed** on `ui-ux-changes` by `fe45f56`/`b595f75`/`46d697f` (artifact pinning + desugar jars); all push/PR runs on that branch green since. No action needed |

No failed run exhibited missing-secret, permissions, YAML-syntax, cache-corruption, or download failures. The two live failure classes are (a) the M3 regression (documented, blocked by the no-PR-modification rule) and (b) application-level Robolectric tests (flagged, not CI-repairable).

## 3. Changes made

| File | Change |
|---|---|
| `.github/workflows/phase4-android-emulator-qa.yml` | **Deleted** (873 lines) — the dedicated emulator install/launch pipeline (§4) |
| `.github/workflows/security-and-ci.yml` | **Removed the `test-android-instrumented` job** (API 36 emulator: KVM setup, AVD boot, APK install via instrumentation, boot-wait) — the remaining emulator dependence in the desired CI; updated the header comment; removed `test-android-instrumented` from the preview-APK and release-APK `needs`, and from `ci-summary` (needs list, env mapping, summary table row) |
| `.github/scripts/android-emulator-readiness.sh` | **Deleted** — only referenced by the removed pipeline |
| `.github/scripts/run-android-instrumentation.sh` | **Deleted** — only referenced by the removed pipeline and the removed instrumentation job |
| `.github/scripts/collect-android-diagnostics.sh` | **Deleted** — only referenced by the removed pipeline and the removed instrumentation job (`adb`-bound emulator diagnostics are meaningless without an emulator) |
| `docs/PHASE4_CI_EMULATOR_QA.md` | Added a **RETIRED** header note (historical record retained) |
| `docs/CI_WORKFLOW_REPAIR_REPORT.md` | Created (this report) |

Preserved: the Android application, Gradle build, Kotlin tests, Rust UniFFI bindings, contract tests, compilation checks, **Android unit & Robolectric tests** (they run in security-and-ci Stage 5), Docker validation, APK build/release stages, PostgreSQL/Redis integration stage, caching, concurrency cancellation, least-privilege permissions (`contents: read` everywhere).

## 4. Emulator pipeline removal confirmation

- `.github/workflows/phase4-android-emulator-qa.yml` deleted; `.github/workflows/` now contains exactly `security-and-ci.yml`, `publish-backend.yml`, `publish-rust-backend.yml`.
- `grep -rniE 'emulator|avd|adb install|am start' .github/workflows/` → **no matches**.
- Dangling `needs`/artifact/condition references to the removed job validated absent (every `needs:` entry resolves to an existing job; YAML parses with `yaml.safe_load` for all three files).
- Orphaned emulator-only scripts deleted; `generate-release-metadata.py` and the `setup-android-rust` composite action retained (still referenced by the remaining workflows).

## 5. Tests and commands executed (local validation)

| Command | Result |
|---|---|
| `python3 yaml.safe_load` over all three workflow files + needs-reference resolution | **PASS** (all parse; every `needs` resolves) |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets` | 0 warnings |
| `cargo test --workspace` (hermetic) | **67 passed / 0 failed / 21 ignored** (base branch state) |
| `cargo test --workspace -- --ignored --test-threads=1` vs the owner-authorized disposable PostgreSQL 18.6 (fresh database) | **21 passed / 0 failed** — proves Stage 4's suite is green on the base; the PR #43 Stage 4 failure is the M3 regression, not environment |
| `./gradlew :shared:contracts:test --no-daemon` (JDK 21) | **BUILD SUCCESSFUL** (exit 0, 4 tasks executed) |
| GitHub Actions | see §7 (runs on the pushed PR branch) |

## 6. Security & permissions review

- All jobs keep `permissions: contents: read` (least privilege); nothing was added.
- No secrets are referenced by the removed pipeline (it used no secrets — `PIZZORA_DEBUG_API_BASE_URL` came from `vars`/defaults); nothing to clean in secret configuration.
- No new services, emulators, or third-party actions were introduced; the remaining workflows are unchanged except the removals above.

## 7. GitHub Actions runs, remaining failures and limitations

**Actual results on this PR (branch `ci-fix-workflows`, verified — not assumed):**

| Run | Event | Result |
|---|---|---|
| [46939198640](https://github.com/imanpr33trai/pizzabi/actions/runs/46939198640) | pull_request (PR #44) | **SUCCESS — all stages green:** Stage 0 preflight ✓, Stage 1 Rust quality / Kotlin contracts / Android prep ✓, Stage 2 Rust–Kotlin parity gate ✓, Stage 3 Rust unit ✓, **Stage 4 PostgreSQL 18.6 & Redis integration ✓ (3m17s)**, **Stage 5 Android unit & Robolectric ✓ (230 tests, 2m02s)**, Stage 6 Kotlin + Rust Docker validation ✓, Stage 7 preview APK ✓, CI Summary ✓. **No emulator stages exist.** |
| [46936076645](https://github.com/imanpr33trai/pizzabi/actions/runs/46936076645) | push (fast tier) | **SUCCESS** (Stage 0/1/3 + summary) |

Corollary: Stage 4 and Stage 5 both pass on this branch — confirming (a) the PR #43 Stage 4 failure is the M3 regression (not environment), and (b) the two Stage 5 Robolectric failures on the M3 PR run are transient/application-level, not deterministic.
- **Known remaining red:** PR #43's Stage 4 failure persists until the M3 one-line fix is applied to `rust-m3-core` (owner-approved push; exact fix in `docs/RUST_PORT_M3_REPORT.md` §4). Stage 5's two Robolectric failures are application-level and need an owner-sanctioned application change (not CI repair); they may also reproduce intermittently on other PRs.
- **Limitations:** Android instrumentation coverage is intentionally gone (emulator removal per mandate); no JDK-based Android emulator QA remains. `docs/PHASE7_READINESS_ASSESSMENT.md`/`docs/BRANCH_INTEGRATION_AUDIT.md` are historical records that still mention the removed workflow; they were left intact (dated assessments), with this report and the retirement note as the authoritative current state.

## 8. Confirmation

No M3 implementation was modified: `git diff ui-ux-changes..ci-fix-workflows` touches only `.github/workflows/security-and-ci.yml`, deletes the emulator workflow + three orphaned scripts, and updates `docs/PHASE4_CI_EMULATOR_QA.md` (retirement note). PR #43 and `rust-m3-core` are untouched.