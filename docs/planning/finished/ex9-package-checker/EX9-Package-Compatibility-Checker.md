# EX9 local package compatibility checker

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following the user's approval of this bounded slice.
**Status:** Complete within the local headless Windows boundary on 20 October 2026. Verified baseline `6074add` plus these uncommitted changes; no commit was created.

## Scope and exit

Implemented `json-browser --check-package ex1|ex2|ex4 MODULE_ID MANIFEST.json`, dispatched before browser startup. It reuses the existing strict manifest, exact digest and actual no-import WIT checks. EX2/EX4 reuse bounded description execution and validation. Exit 0 means package preflight passed; exit 1 means package rejection; exit 2 means invalid command or unavailable build feature. Errors identify the rejected rule.

Document exact compatibility rules and retain focused valid, incompatible and modified fixtures. Prove independently built Rust/C calculation, native composition and custom drawing packages against one unchanged production checker. Required workspace default/all-feature checks and individual feature build coverage guard the shared preflight extraction and unchanged browser paths.

**Exit criterion:** independently built packages for all three supported interfaces pass on one unchanged checker; malformed, incompatible or altered packages fail with actionable errors. Headless validation remains distinct from native application acceptance.

## Boundary

No application document, state mapping, Engine/View mount, persistence, browser event loop or network services are created by the checker. It does not execute EX1 calculations or EX2 events. EX2/EX4 descriptions execute with their existing fuel/store/stack/output limits; compiler time, canonical lifting allocations and whole-process memory retain existing limits. EX4 target/frame attachment checks depend on the loaded application and remain in the browser candidate path. A pass is package preflight, not full UI conformance, author authentication or human developer usability.

Local selection does not create a browser grant. Existing authorization, transactional replacement, runtime identities, subscriptions and worker budgets remain in force. Remote fetching, signatures, registries, updates, permission delegation, service packages and stable SDK promises remain unselected.

## Acceptance checklist

- [x] CLI dispatch, command errors, feature availability and stable exit codes.
- [x] Shared validation, exact WIT/digest, bounded EX2/EX4 descriptions and actionable failures.
- [x] Independent Rust/C/EX2/EX4 package runs on one hashed checker, valid and rejection/recovery cases.
- [x] Required formatting, Clippy, tests, builds and feature coverage.
- [x] Compatibility documentation, optional exact CLI repeat, Markdown/local links and diff check.

No native GUI check is required for this headless command. Existing native scenarios are guarded by the unchanged browser regression suites; this slice makes no new native observation claim.

## Verification evidence

Five focused checker tests passed: unchanged ordinary argument dispatch; explicit feature/local selection; calculation preflight without initialization; actual composition contracts before a trap plus malformed/fuel-exhausting descriptions; both drawing contracts before a trap and invalid bounded geometry. Each interface also checks valid, malformed, incompatible-manifest, altered-byte and repair cases. Existing package/browser regression tests passed, including immutable-byte preparation, failed-candidate preservation, replacement identity, events, pixels and removal.

Commands run with the repository GNU Rust toolchain, cached locked dependencies and `CARGO_INCREMENTAL=0`:

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace
cargo build --offline --locked --workspace
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo test --offline --locked --workspace --all-features --quiet
cargo build --offline --locked --workspace --all-features
# Also clippy --all-targets and build -p json-browser --features ex1, ex2, ex4 individually.
.\scripts\verify-package-checker.ps1
```

Default tests: **150 passed, one existing native fixture ignored**. All-feature tests: **191 passed, three existing native fixtures ignored**. All formatting, Clippy and builds passed. The initial sandbox run failed storage fixtures and stalled in controlled loopback TLS fixtures; it was interrupted. Full default/all-feature tests then passed outside the sandbox with fixture access. The final all-feature output is retained in ignored `target/ex9-all-features-tests.log`. Excluded experiment sources were unchanged; no fresh standalone host/guest suite was needed.

Each individual feature's production executable passed its valid package and rejected unavailable modes with exit 2. Default production also rejected unavailable EX1 with exit 2, without opening a window. EX2-only/EX4-only normal dependency trees exclude EX1. The final all-feature production checker passed **27 CLI assertions** without rebuilding, downloading or starting a browser: four valid independent components, malformed/interface/byte/actual-contract rejection, repair and command errors. Checker SHA256 before/after:

```text
0F4936DCAD7582283B715680379B0EEE145A8BA2A57CCAF50DD26468CC323713
```

Inputs were retained independently built artifacts from the prior guest proofs, not fresh guest rebuilds or a new independent-author usability exercise:

| Package | Component input | SHA256 |
| --- | --- | --- |
| Rust calculation | `target/ex1-components/isolated-default.wasm` | `904498ABB64CF56B7293AB5EF8CB6475445E16703CDD7A5F526D83AF1CD569AB` |
| C calculation | `target/ex5-components/default.wasm` | `0F00322E1A762597B9049FA5E4BBCAA6F1D6F45DC49FCFD06E65E4263C30970A` |
| Native composition | `target/ex2-components/default.wasm` | `B4C552344A57ACC029BE59BFC4C958771B9C5E0EBDD9B7AF32E8C65725B0E87C` |
| Custom drawing | `target/ex4-components/default.wasm` | `733035BAFE0EEC9824130EA9925CCC03313F69226D3423F50E3D5D32978CD4E1` |

Generated valid package fixtures and captured outputs for mutated cases are under ignored `target/ex9-package-checker/e69b37e7b6934fa4be4ffa11a46c2e8a/`. The retained [verifier](../../../../scripts/verify-package-checker.ps1) reproduces them from compiled inputs. Markdown/local links, PowerShell syntax and `git diff --check` passed.

## Optional CLI repeat

**Status:** the agent performed these headless checks successfully. Repeating is optional; no user acceptance or native GUI task remains for EX9.

**Setup:** follow the [checker setup and component prerequisites](../../../LOCAL_MODULE_PACKAGES.md#headless-package-compatibility-check). From the repository root, enable the local toolchain if needed and build the checker with all features. The verifier defaults require existing Rust/C/EX2/EX4 component artifacts; its explicit path parameters accept other independently built inputs.

**Steps and expected results:**

1. Run `.\scripts\verify-package-checker.ps1`. Expect all 27 assertions to pass and an unchanged checker SHA256. No window opens.
2. Run `& .\target\debug\json-browser.exe --check-package ex4 module target/ex9-feature-checks/ex4.json` when repeating this run's retained feature fixture, or supply your own valid EX4 manifest/module ID. Expect the preflight-passed message and `$LASTEXITCODE` equal to 0.
3. For an author package, change the component bytes without updating its manifest. Repeat the command: expect a SHA256 mismatch and exit 1. Restore the component and expect exit 0. The verifier does this with disposable copies automatically.

The complete [command/compatibility contract](../../../LOCAL_MODULE_PACKAGES.md#headless-package-compatibility-check) explains where document binding/drawing attachment and native behavior remain separate. The selected exit criterion is met; no later roadmap slice is started.
