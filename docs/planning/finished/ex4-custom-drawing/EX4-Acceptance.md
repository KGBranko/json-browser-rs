# EX4 custom drawing - acceptance and manual repeats

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 18 October 2026. **Revision:** HEAD `298b71e` plus this uncommitted EX4 implementation/documentation diff. **Status:** all declared local Windows checks passed. The [EX4 plan](EX4-Custom-Drawing.md) is complete within this boundary. Agent-observed native evidence is separate from user acceptance, which has not been reported. Interoperability/distribution remain deferred and unselected.

## Delivered outcome

Independent guest A/B supplies circular/diamond task-status drawing through bounded JSON display lists and an experimental WIT export. One opt-in browser executable paints them through its existing Vello CPU context. Existing EX2 composition and event authority remain the semantic/input/state boundary; no new ordinary JSON node, alternate renderer or engine mutation model is added. One compiled component supplies both checked interfaces, with immutable paint/composition data prepared in the background. The complete candidate View, including target validation/dimensions, is ready before live commit. Failed candidates preserve the current document/paint/grant.

Named frames select from already-computed button text, so ordinary changes add no guest calls or hidden state reads. The original runtime/Taffy node survives; layout, rectangular hit area, clipping, transforms, disabled/hover/pressed treatment, focus and accessibility are host-owned. Removal releases the drawing attachment. Same-source reload remounts from the snapshot with fresh identity; navigation revokes the grant and Back cannot restore it. The [experiment guide](../../../../experiments/ex4/README.md) describes exact data/authority/execution limits.

## Automated checks performed

All commands used the installed Windows GNU Rust environment, cached dependencies and offline/locked flags. Full suites used the known temporary-file/loopback permission.

| Check | Result |
| --- | --- |
| Workspace formatting; default/all-feature Clippy, all targets, warnings denied | Passed |
| Default workspace tests | 148 passed; one existing manual fixture ignored |
| All-feature workspace tests | 171 passed; three manual fixtures ignored |
| Default/all-feature workspace and EX4-only native builds | Passed |
| EX2-only browser compile | Passed |
| EX2 host formatting/Clippy/tests | Passed; twelve regressions |
| EX4 host formatting/Clippy/tests/build | Passed; four regressions |
| Guest formatting/Wasm-target Clippy/native test command, all targets/features where applicable | Passed; zero guest unit cases |
| Isolated real guest A/B driver | Passed; both interfaces inspected, real composition/events and Vello pixels |
| Ignored native focused-removal fixture explicitly run with `--features ex4` | One passed |

Two new browser regressions exercise the actual render path, distinct frame pixels, stable Taffy/runtime IDs, unrelated text shaping, same-value no-ops, scaled/scrolled hit targeting, disabled/hidden behavior, focused removal and failed-target candidate atomicity with retained live paint. Four host regressions reject malformed/over-complex data and wrong signatures before initialization, prove surface/viewport clipping at scale 1 and 2 despite guest overdraw, and check frame/disabled/focus/fallback behavior. The focus test caught an outside-boundary ring; moving it inside the clip resolved the failure before native acceptance.

The root lockfile adds only the local EX4 host package and browser edge, reusing existing third-party versions. Protocol/engine sources and excluded older experiment lockfiles are unchanged. No new default normal runtime dependency is introduced. EX2's preflight was factored to reuse one compiled component; no execution budget or event authority was expanded.

Documentation checks passed: UTF-8/fenced Markdown in 46 files, 440 local links, 42 anchors, PowerShell driver syntax, new-file whitespace and `git diff --check`.

## Observed Windows native evidence

Production guest A/B used one unchanged EX4-only executable:

| Artifact | Bytes / SHA-256 |
| --- | --- |
| `target/debug/json-browser.exe` | `82067D94A3B0FE9D53F808AF5BA5D13918DB49B81D95071E68C816FBE0021E3F` |
| Guest A `target/ex4-components/default.wasm` | 24,379 / `733035BAFE0EEC9824130EA9925CCC03313F69226D3423F50E3D5D32978CD4E1` |
| Guest B `target/ex4-components/variant-b.wasm` | 24,335 / `CA4326D96A1D79BA2055211499DA6C399AE39571FB396935DEBD003F92EBBCBF` |
| Final standalone driver host | `2F8AC754470A22DD3303185F889C048E58531CE994ABB216C3C61C60E68DCAA0` |

- A displayed a blue circular seal and green completed checkmark. Pointer, Enter and Space repeatedly toggled host completion, guest status and frame. Tab/Shift+Tab traversed directly between the surface and host controls; the white focus outline stayed visible inside the surface.
- Empty label muted the frame and exposed a disabled Button. Pointer input was inert; Tab skipped it. Restore reenabled it. Hide/show removed/restored pixels and the semantic entry without ghost controls.
- Narrowing from 722 to about 473 pixels and scrolling preserved geometry and pointer targeting. Clicking the newly located surface toggled the correct task. Clicking just outside it did nothing, although guest background geometry intentionally extends beyond its bounds. No paint appeared in neighboring content. Focus traversal revealed offscreen controls.
- UI Automation exposed Complete task/Reopen task Button names, current disabled state and expected hidden/removed entries. This is native inspector evidence; actual Narrator/physical audio was not exercised in EX4. The inherited EX2 reader record remains separate dated evidence.
- Editing the label to `EX4 native acceptance` later appeared in Open status. Missing-document navigation and malformed disposable-source reload retained the live frame/state/label. The existing surface still activated after failure. Repair and F5 reset authored defaults and remounted paint. Removal cleared custom pixels/semantics; the unrelated host counter still incremented. F5 remounted from the authorized snapshot.
- Help navigation revoked the grant. Back displayed the ordinary host with an empty mount slot. B on the identical executable displayed a purple diamond, switched to a mint completed frame, and reopened with Space after explicit focus traversal. Helper-detected intervening input was followed by fresh state/foreground selection; uncertain actions were not counted as passed checks.
- The existing ignored EX2 fixture was extended to accept an EX4 module/source. Its test-only stdin event removed the component while the custom control had visible keyboard focus. It asserted prior focus, cleared focus and released drawing attachment, republished accessibility, and printed `TEST ONLY: focused component removed; focus cleared and native semantics republished`. Pixels and UI Automation lost the control. Normal close finished one passed test. No production removal shortcut was added.

Tests used disposable source copies under ignored `target/`; the example has no persistence declaration. Both production sessions and the fixture exited successfully. GUI captures were inspected during the run; no screenshot archive is claimed. The helper sometimes captured before redraw or supplied stale focus metadata; settled captures and the native fixture assertions corroborated results.

## Manual repeat checklist

**Status:** All declared scenarios below were performed by the agent and passed. User repetition is optional; no declared acceptance remains pending.

### Setup

Use an unlocked Windows desktop, repository GNU Rust environment, installed Wasm target and cached dependencies. From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex4\verify.ps1 -Offline
cargo build --offline --locked -p json-browser --features ex4
Copy-Item examples/task-status-ex4.json target/ex4-native-app.json
Copy-Item examples/task-status-ex4-help.json target/task-status-ex4-help.json
Get-FileHash target/debug/json-browser.exe -Algorithm SHA256
& .\target\debug\json-browser.exe --ex4-local target/ex4-native-app.json target/ex4-components/default.wasm component-slot taskLabel taskDone
```

Omit offline flags only if dependencies need fetching. No server is required. The driver creates both independent components.

### Steps and expected results

1. Activate the blue seal using pointer, Enter and Space. Expect a green checkmark, Completed status and checked Host completion; reopen and expect the blue seal/Open status. Tab/Shift+Tab should move between one custom Button and host controls, without a wrapper stop. Expect a visible white focus ring inside the drawing surface.
2. Edit Task label and reopen if needed; expect the Open status to use the new label. Clear it; expect muted geometry, a disabled semantic entry, inert pointer and Tab skipping the surface. Restore text; expect activation again. Toggle Show component off/on; expect pixels and semantic entries to disappear/reappear.
3. Resize to about 473 pixels, scroll and click the relocated surface. Expect correct targeting. Click immediately outside its rectangle; expect no activation and no paint leakage. Tab back to an offscreen control; expect focus reveal. Host text should wrap and remain reachable.
4. Inspect native semantics. Expect Button with current Complete task/Reopen task name and Click/Focus actions when enabled, disabled state with an empty label, and no hidden/removed guest entries. Screen-reader output is an optional additional check and was not performed for this EX4 run.
5. Try missing document; expect title failure feedback and preserved drawing/state. In a second shell replace **only the disposable copy** with `Set-Content target/ex4-native-app.json '{invalid acceptance fixture'`, then F5 in the app. Expect failure with current drawing/edits retained and working activation. Repair with `Copy-Item examples/task-status-ex4.json target/ex4-native-app.json -Force`, then F5; expect a fresh drawing with authored defaults.
6. Remove component; expect pixels/semantic entries gone and working host counter. F5 should remount paint from the snapshot. Open help, then Back; expect an empty mount slot. Authorization requires restarting with the explicit flag after leaving the selected source.
7. Close, then launch the same executable/arguments with `target/ex4-components/variant-b.wasm`. Expect the purple diamond and mint completed frame, with working pointer/keyboard and inside focus ring. Recheck the executable hash; it must be unchanged. Do not rebuild between A/B sessions.

### Removal while focused

Ordinary Remove component first focuses a host control. To exercise removal while the custom button owns focus, run the shared native fixture configured for EX4:

```powershell
$env:JSON_BROWSER_EX4_TEST_COMPONENT = (Resolve-Path target/ex4-components/default.wasm).Path
cargo test --offline --locked -p json-browser --features ex4 ex2_tests::native_focused_removal_acceptance -- --exact --ignored --nocapture
```

Focus the custom button (Tab/Shift+Tab makes its focus outline visible), then send a newline to the launching process's stdin **without foregrounding another window**. The agent wrote to its terminal session while the window stayed active. For a solo repeat, replace the preceding invocation with this delayed-stdin launcher:

```powershell
$testStart = [System.Diagnostics.ProcessStartInfo]::new()
$testStart.FileName = (Get-Command cargo).Source
$testStart.Arguments = 'test --offline --locked -p json-browser --features ex4 ex2_tests::native_focused_removal_acceptance -- --exact --ignored --nocapture'
$testStart.UseShellExecute = $false
$testStart.RedirectStandardInput = $true
$testStart.CreateNoWindow = $true
$nativeTest = [System.Diagnostics.Process]::Start($testStart)
Start-Sleep -Seconds 30
$nativeTest.StandardInput.WriteLine()
$nativeTest.WaitForExit()
$nativeTest.ExitCode
```

Focus the custom button within the delay. Expect the focused-removal marker, no remaining custom pixels/semantic entry, and no focused removed control. Close the window; expect one passed test and exit code 0. Switching to the terminal clears focus and does not exercise this case. The fixture intentionally fails without prior button focus. The delayed convenience launcher was not used in the recorded run.

## Checkpoint and limits

EX4 is complete within this local opt-in Windows proof. It supports one host-owned semantic button surface with bounded named rectangle/circle/polygon frames and existing activation semantics. It does not establish a general canvas/input SDK, shape-specific hit tests, arbitrary text/images, another guest language/author, retained guest state, other platforms/readers/native DPI, long-guest responsiveness, GPU/3D, untrusted distribution/hardening or production/release readiness. Those are separate future decisions, not an acceptance backlog for this completed proof. No commit or later work is implicit.
