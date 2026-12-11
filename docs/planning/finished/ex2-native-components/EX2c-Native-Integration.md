# EX2c - native integration and acceptance

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 18 October 2026. **Revision:** HEAD `18daf64aba2df0ce772f899be1200713ea70fb45` plus this uncommitted EX2c diff. **Status:** implemented and accepted within the selected local opt-in Windows boundary. The [EX2 parent plan](EX2-Native-Components.md) is complete. Agent-observed acceptance below is separate from user acceptance, which has not been reported. EX3/EX4 remain planned and unselected.

## Delivered behavior

The optional browser `ex2` feature accepts `--ex2-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY`. One explicit local source/module grant maps the guest's string label and boolean completion to existing state. JSON cannot choose executable paths or authorize itself. The guest supplies composition and a completion request; the engine, View, Taffy, Parley, Vello CPU and AccessKit own nodes, state, input, rendering and semantics. Property changes retain existing runtime/Taffy identity and exact subscriptions without invoking guest code or rebuilding the subtree.

Background preflight reads bounded ordinary Wasm bytes, validates the no-import `@0.2.0` contract and obtains a bounded description. The grant retains the compiled module, original bytes and validated description as an immutable session snapshot. The complete engine, mount and presentation candidate is prepared before commit. Failure preserves the live source, state, grant and valid requests. Same-source reload reuses the snapshot with fresh document/component identity. Successful navigation away revokes authorization; Back loads the ordinary host without a guest. Restart with the flag to select another module.

Completion runs on one worker with no backlog or UI-thread join. Production limits remain 100,000 fuel, 64 KiB Wasm stack, two memories of at most 16 MiB, two tables of at most 4,096 elements and eight core instances. File admission remains 8 MiB; accepted description 16 KiB/64 nodes/depth 8. Execution adds a one-second deadline, 10 ms event-loop epoch checks and explicit cancellation. Cancellation invalidates execution/results; capacity stays occupied until its matching completion is consumed. Removal/reload/navigation/close reject old results. Effects retain the engine's checked identity/conflict/interactivity rules.

The example supplies host label/completion, visibility/removal, unrelated counter and help/failure controls. An empty label disables the guest button through its existing two-property contract. Default normal dependencies exclude the EX2 host and Wasmtime. The root lockfile adds only the local EX2 host package and browser edge; third-party versions and excluded experiment lockfiles are unchanged.

## Automated checks performed

Commands used the existing Windows GNU Rust environment and cached dependencies (`--offline --locked`). Full workspace suites used the known temporary-file/loopback permission.

| Check | Result |
| --- | --- |
| Workspace formatting; default and all-feature Clippy, all targets, warnings denied | Passed |
| Default workspace tests | 148 passed, one existing manual fixture ignored |
| All-feature workspace tests | 169 passed, three manual fixtures ignored |
| Default workspace, all-feature workspace and EX2-only native builds | Passed |
| Focused EX2 browser tests | Six passed; native fixture ignored in automatic run |
| Excluded EX2 host formatting/Clippy/tests/build | Passed; twelve host tests |
| Guest formatting/Wasm-target Clippy/native test command | Passed; zero guest unit cases |
| Isolated release guest A/B driver | Passed; real descriptions/events on one unchanged standalone host |
| Default normal dependency tree | No EX2 host or Wasmtime |
| Native focused-removal fixture explicitly run with `--ignored` | One passed using real Windows window and guest |

New browser regressions cover source/grant revocation, invalid property/parent candidate atomicity, immutable reload snapshots, stale preflight/completions, real guest trap/recovery, occupied capacity after cancellation, removal/navigation/close without joining, stable Taffy IDs/unrelated shaping, keyboard semantics and focused presentation cleanup. Deterministic gates establish worker races headlessly. A new host regression exercises epoch cancellation/deadline during initialization, call and canonical cleanup; private test fuel exposes epoch behavior without raising production fuel.

Repeat workspace checks from [AI guidance](../../../ai/README.md), adding `--all-features` for optional coverage. The [experiment guide](../../../../experiments/ex2/README.md) lists excluded-package checks and A/B commands. The final standalone driver host SHA-256 was `736CE4E3B073C96DD21745B7B8D35E08B87BADC34CAF291E841C0B41177206F4`.

Documentation verification passed: UTF-8/fenced Markdown in 40 files, 395 local links, 42 anchors, PowerShell driver syntax, new-file whitespace and `git diff --check`.

## Agent-observed native evidence

One unchanged EX2-only production executable served both Windows native guest sessions:

| Artifact | Bytes / SHA-256 |
| --- | --- |
| `target/debug/json-browser.exe` | `FF4ECA1BC5283BC7503BFC06FD863FFE6C71B665D32DC6A728BF4827880B1121` |
| Guest A `target/ex2-components/default.wasm` | 22,559 / `B4C552344A57ACC029BE59BFC4C958771B9C5E0EBDD9B7AF32E8C65725B0E87C` |
| Guest B `target/ex2-components/variant-b.wasm` | 22,591 / `114BB3A25267EEA050B5B1D0C7A98B01294F01E5529127631130506D588004E0` |

- Guest A displayed its column, Open status and Complete task button. Editing the host label to `Native EX2 acceptance` updated the status. Pointer, Enter and Space repeatedly completed/reopened it, updating the host checkbox and button name. Tab/Shift+Tab traversed directly between the guest button and host controls, without a wrapper stop.
- Empty label produced disabled pixels and a disabled semantic entry. Pointer activation was inert and Tab skipped it. Restoring the label reenabled it. Hiding removed pixels/semantic entries; showing restored them.
- Resizing from 722 to about 473 pixels wide wrapped host content. After scrolling, clicking the relocated guest button changed the correct value. Backward keyboard traversal revealed the offscreen guest. The unrelated counter incremented independently.
- UI Automation exposed Button and current Complete/Reopen names. Actual Narrator output was inspected using **Narrator+Ctrl+X, Copy last spoken phrase**, then pasting into the disposable Task label field: `Complete task, button,` and `Reopen task, button,`. This is reader-generated text, not inferred speech. Physical audio was not audited. The helper sometimes supplied stale focus metadata/pre-redraw captures; settled captures, rendered focus and actual reader output corroborated results.
- Missing-document navigation and reload of a deliberately malformed disposable source preserved label, completion, guest and counter. Enter on the existing guest still worked. Repairing the source and F5 mounted a fresh valid instance with authored defaults. Runtime removal cleared pixels/semantics; F5 remounted it.
- Help committed an ordinary document and revoked the grant. Back returned to the host with an empty mount slot. Guest B then displayed its separate status badge/label/Finish task row on the same executable; pointer completed it and Space reopened it. The executable hash was unchanged before and after A/B.
- A separate test-only fixture used the real module, Windows event loop, input, mount and presentation. Pointer activation and Tab/Shift+Tab left focus on Reopen task. Releasing stdin removed it without moving focus. Assertions checked guest focus before removal and cleared focus afterward; accessibility was republished. The marker was `TEST ONLY: focused component removed; focus cleared and native semantics republished`. Pixels and UI Automation lost the subtree; normal close finished the test successfully. This trigger is absent from production builds.

Sources were disposable copies under ignored `target/`; the example declares no persistence. Native apps and Narrator were closed. No separate screenshot archive is claimed.

## Manual repeat checklist

**Status:** All scenarios were performed by the agent on Windows and passed. User repetition is optional; no declared check remains pending.

### Setup

Use an unlocked Windows desktop, the existing GNU Rust environment, installed `wasm32-unknown-unknown` target and cached dependencies. From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex2\verify.ps1 -Offline
cargo build --offline --locked -p json-browser --features ex2
Copy-Item examples/task-status-ex2.json target/ex2c-native-app.json
Copy-Item examples/task-status-ex2-help.json target/task-status-ex2-help.json
Get-FileHash target/debug/json-browser.exe -Algorithm SHA256
& .\target\debug\json-browser.exe --ex2-local target/ex2c-native-app.json target/ex2-components/default.wasm component-slot taskLabel taskDone
```

Omit offline flags only if dependencies need fetching. The driver creates both modules; no server is needed.

### Steps and expected results

1. Edit Task label; expect immediate Open status updates. Complete/reopen repeatedly with pointer, Enter and Space; expect the host checkbox and guest name to track the result. Tab/Shift+Tab should traverse host controls and the guest without a wrapper stop. Increment host counter; expect only that counter to change.
2. Clear the label; expect a disabled guest button, inert pointer and Tab skipping it. Restore the label. Toggle Show component off/on; expect pixels and semantic entries to disappear/reappear, then working activation.
3. Narrow to about 473 pixels, scroll and click the relocated guest; expect correct completion targeting. Scroll it offscreen and traverse backward; expect focus to reveal it. Host content should wrap and remain reachable by scrolling.
4. Inspect native semantics: Button/current name, disabled state for an empty label, no hidden/removed guest entries. Start Narrator, focus the guest and use Narrator+Tab. Inspect speech recap or copy the last phrase with Narrator+Ctrl+X **before moving focus**, then paste synthetic text into the disposable label. Expect Complete task/Reopen task and button. Stop Narrator afterward.
5. Try missing document; expect title feedback while live state survives. In another shell run `Set-Content target/ex2c-native-app.json '{invalid acceptance fixture'` against **only the disposable copy**. F5 should fail while preserving state; the guest must still work. Repair with `Copy-Item examples/task-status-ex2.json target/ex2c-native-app.json -Force`, then F5; expect a fresh component and authored defaults.
6. Remove component; expect its pixels/semantics gone and host controls intact. F5 remounts it. Open help, then Back; expect the host with an empty mount slot. F5 must not restore authorization after leaving; restart with the flag to authorize again.
7. Close and launch the same executable/arguments with `target/ex2-components/variant-b.wasm`. Expect a different row, separate In progress/Finished badge and Finish/Reopen button. Complete/reopen it, then recheck the host executable hash; expect unchanged. Do not rebuild between A/B sessions.

### Removal while focused

Ordinary Remove component first focuses its host button. To test removal while the guest owns focus, run the explicit fixture:

```powershell
$env:JSON_BROWSER_EX2_TEST_COMPONENT = (Resolve-Path target/ex2-components/default.wasm).Path
cargo test --offline --locked -p json-browser --features ex2 ex2_tests::native_focused_removal_acceptance -- --exact --ignored --nocapture
```

Focus the guest button, then send a newline to the launching process's stdin **without foregrounding another window**. This run wrote to the terminal session's stdin while the native window stayed active. For a solo manual repeat, replace the preceding test invocation with this delayed-stdin launcher:

```powershell
$testStart = [System.Diagnostics.ProcessStartInfo]::new()
$testStart.FileName = (Get-Command cargo).Source
$testStart.Arguments = 'test --offline --locked -p json-browser --features ex2 ex2_tests::native_focused_removal_acceptance -- --exact --ignored --nocapture'
$testStart.UseShellExecute = $false
$testStart.RedirectStandardInput = $true
$testStart.CreateNoWindow = $true
$nativeTest = [System.Diagnostics.Process]::Start($testStart)
Start-Sleep -Seconds 30
$nativeTest.StandardInput.WriteLine()
$nativeTest.WaitForExit()
$nativeTest.ExitCode
```

Focus the guest within the delay. Switching to the terminal clears application focus and does not exercise this case. Expect the focused-removal marker, no guest pixels/semantic entries and no focused removed control. Close the window; expect one passed test and exit code 0. The fixture intentionally fails if the guest did not own focus at the trigger. The delayed-stdin convenience launcher was not used in the recorded run.

## Limits and checkpoint

EX2 remains a local opt-in experiment with unstable `@0.2.0` and one explicit component instance. Compiler/file latency and lifting/parsing allocations are not whole-process time/memory caps. Deadline checks occur through scheduled epochs, not a hard real-time watchdog. Sustained native responsiveness during a deliberately long real guest was not observed; deterministic worker gates and real host interruption tests establish separate contracts. Other platforms/readers, distribution/hardening, installation, stable SDK compatibility, live hot swapping, services, custom drawing and production/release readiness remain outside scope. No later roadmap work or commit is implicit.
