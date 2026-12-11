# EX12 signed local EX4 drawing packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following the user's explicit implementation request.
**Status:** Complete within the local opt-in EX4/Windows boundary on 20 October 2026. Tested baseline `4ddfe39` plus these uncommitted changes; no commit was created.

## Scope and exit

Reuse existing exact-manifest detached Ed25519 authentication and host-pinned keys for `--ex4-signed-package` and `--check-signed-package ex4`. Authenticate before compilation, check exact component bytes and both actual composition/drawing contracts before guest execution, then reuse bounded descriptions and transactional attachment. Preserve drawing limits, host input/focus/accessibility, cleanup, surviving identity and exact subscriptions.

**Exit:** signed A/B replacement on one unchanged browser; unsigned, wrong-key, incompatible and modified package rejection preserving UI/events; repair and checker agreement. Required automated checks and observed native checks remain distinct.

## Acceptance

- [x] Signed launch and checker share existing authentication and exact snapshots.
- [x] Focused authentication, both-contract, drawing-limit, replacement/rejection/event and cleanup tests.
- [x] Independently signed compiled A/B packages, production checker rejection/repair and regressions.
- [x] Required default/all-feature and relevant individual feature checks.
- [x] Observed native A/B, invalid package rejection with continued input/events, repair, focus/semantics and removal/remount.
- [x] Implementation docs, manual setup/steps/expected results, status/index and Markdown/local-link/diff checks.

Remote delivery, registries, updates, key lifecycle, broader permissions, public SDK and hostile-code resource guarantees are outside this slice. See existing [EX4](../ex8-drawing-packages/EX8-Custom-Drawing-Packages.md) and [signature](../../../SIGNED_EX1_PACKAGES.md) contracts.

## Implementation

`ex2::launch` recognizes signed drawing mode under `ex4` and retains the host-selected signature/key/module/mappings in its existing signed grant. Signed/unsigned preparation selects the drawing interface for manifest validation, then reuses `Module::prepare` and full candidate attachment/commit. The checker accepts signed `ex4` through the same authentication/preparation functions. No engine/protocol/renderer/schema/dependency changes were needed. Existing signed test fixtures and the OpenSSL component verifier are shared with EX2; unsupported-mode regressions now use `ex3`.

## Automated evidence

Three focused real-component tests passed under EX4-only and all features:

- Local drawing mode, pinned key, module/property mapping and rejection of invalid launch arguments.
- Authentication before trapping initialization; both actual contracts/signatures before execution; imports, invalid geometry and fuel exhaustion; browser/checker rejection and repair agreement.
- Authenticated B replaces A using only checked snapshots even after all disk files change. Stale preflights/events reject. Unsigned/wrong-key/manifest/component and document-specific target/frame failures preserve generation, module/drawing identity, node IDs, edits, paint and valid pending events. Existing worker events still execute. Repair, removal/remount and navigation revocation pass.

The checker deliberately passes valid descriptions whose target/initial frame fails document-specific attachment; the browser rejects those candidates before commit. This existing boundary is explicit in the [contract/manual checklist](../../../SIGNED_EX4_PACKAGES.md).

Required checks passed with the cached locked GNU toolchain and `CARGO_INCREMENTAL=0`:

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace --quiet
cargo build --offline --locked --workspace
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo test --offline --locked --workspace --all-features --quiet
cargo build --offline --locked --workspace --all-features
# Also clippy --all-targets and build -p json-browser --features ex1, ex2, ex4 individually.
cargo test --offline --locked -p json-browser --features ex4 signed_ex4 --quiet
.\scripts\verify-signed-ex2-packages.ps1 -Mode ex4 -Checker target/ex12-host/json-browser.exe
.\scripts\verify-signed-ex2-packages.ps1 -Checker target/ex12-host/all-features.exe
.\scripts\verify-signed-ex1-packages.ps1 -Checker target/ex12-host/all-features.exe
.\scripts\verify-package-checker.ps1 -Checker target/ex12-host/all-features.exe
```

Default: **150 passed, one existing ignored native fixture**. All features: **202 passed, three existing ignored native fixtures**. EX4-only focused suite: **3 passed**. Initial sandbox runs could not access existing storage/loopback fixtures; stalled processes were stopped and the full suites passed with normal desktop access. Logs: ignored `target/ex12-default-tests.log` and `target/ex12-all-features-tests.log`. OpenSSL's MSYS runtime also required normal desktop access. No environment failure was accepted as a passing source check. EX4's normal dependency tree excludes EX1; Cargo.lock is unchanged. Excluded host/guest sources are unchanged and were not rebuilt or separately retested.

The EX4-only production checker passed **17 assertions** using OpenSSL 3.5.5 signatures over retained independently compiled A/B components. Fixtures, disposable keys/public key and outputs: ignored `target/ex12-signed-drawing/19c1fa58658d43c0b29c8f9962051715/`. No new independent-author or fresh guest rebuild claim is made. Throwaway public key: `1a10834574866e8fcc7a152e23db3bde25f3c6a54a03282c14f0d47e6f428d36`.

The same EX4-only executable served all signed drawing checker/native scenarios, with matching SHA256 before/after:

```text
D949FA5192C9895CEC8C33931E158FD4C65A286A663E715AE48A019F2F4ECA14
```

A component SHA256: `733035BAFE0EEC9824130EA9925CCC03313F69226D3423F50E3D5D32978CD4E1`; B: `CA4326D96A1D79BA2055211499DA6C399AE39571FB396935DEBD003F92EBBCBF`.

The unchanged all-feature executable (`E8A204894D7FFC7B750A1F02C11194795DB632DBE1F254DE58AEC158CCC2BBCA`) passed **16 signed EX2**, **19 signed EX1** and **27 unsigned checker** regression assertions. Outputs: ignored `target/ex11-signed-native/7525adc6c4e44f03ae14e4b8a9923778/`, `target/ex10-signed-packages/eda5976782c24b3c80338140c65bae97/` and `target/ex9-package-checker/1edf55e83be34005ace80085a8fcd9a1/`.

## Observed native evidence

The agent used the computer-use skill on one unchanged EX4-only production browser/window with `examples/task-status-ex4.json` and the signed fixture above. Screenshots and UI Automation trees confirmed outcomes after asynchronous completion. The test window was closed afterward.

| Scenario | Observed result |
| --- | --- |
| Signed A | Blue seal, named Complete task Button. Activation showed green completed seal, Completed/Reopen task and checked Host completion. |
| Keyboard/clipping | Tab revealed lower controls; Shift+Tab showed the drawing focus ring. Space reopened the task. Viewport clipping and maximized resize retained bounded geometry. |
| Signed B, F5 | Purple diamond replaced A in the same window. Clearing Task label disabled/visually muted the drawing; restoring a label enabled it and updated status. |
| Unsigned, F5 | Signature-read failure retained B, edited label and host counter 1. B still completed the task. |
| Wrong signer, F5 | Selected-key signature failure retained B/completion/edits/counter; B still reopened the task. |
| Changed manifest, F5 | Signature failure retained the current B drawing and live values. |
| Changed component, Ctrl+R | SHA256 mismatch retained B/edits/counter; B still completed the task using its committed snapshot. |
| Incompatible manifest / missing drawing WIT, F5 | Interface errors retained B/completion/edits/counter. |
| Repaired A, F5 | Fresh seal and initial values returned without restart/rebuild. Checker agreed on repaired live files. |
| Remove / remount | Remove component cleared the drawing/status/Button semantics. F5 remounted authenticated A. |

UI Automation exposed named Button/disabled semantics; no new actual Narrator speech, other-platform, native DPI, deliberate long-guest or public distribution evidence is claimed. The UI helper briefly exposed an extra 5x5 owned capture after maximizing; reselecting the main screenshot restored coordinate input. No application change was needed.

## Manual handoff and checkpoint

**Status:** selected automated and observed native checks passed; user repetition is optional and no selected acceptance remains pending. [Manual setup, exact commands, steps and expected results](../../../SIGNED_EX4_PACKAGES.md#manual-verification) reproduce this scope.

The exit criterion passed: signed EX4 A/B replaced on one unchanged browser; invalid packages preserved UI/events; repair recovered and the checker agreed. EX12 is complete within its local opt-in Windows boundary. No subsequent roadmap slice was started.
