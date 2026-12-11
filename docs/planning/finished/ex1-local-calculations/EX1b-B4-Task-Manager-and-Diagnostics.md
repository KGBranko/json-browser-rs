# EX1b B4 task manager and diagnostics

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Scope:** B4 of the [integration contract](../../JSON-Browser-Main-Plan-and-Roadmap.md#ex1b-integration-contract). The task-manager variant, last-successful-calculation presentation and bounded EX1 diagnostics are delivered. B5's combined acceptance and EX1 checkpoint remain pending.

## Delivered

- [task-manager-ex1.json](../../../../examples/task-manager-ex1.json) retains the reference task manager's keyed editing, creation/removal, filtering and help navigation. The original example is unchanged. Its document-scoped Calculate summary action passes total/completed `count` expressions to the authorized `task-summary` module and writes one declared string.
- A separate Last calculated summary section starts with `Not calculated yet.` Its explanation identifies the last successful calculation, includes hidden completed tasks, and tells the user to calculate again after adding, completing or removing tasks. Counts remain live; guest output remains a snapshot until another successful invocation. No automatic guest subscription, timestamp, extra state machine or action sequence was added.
- EX1 preflight/runtime error chains and calculation debug metrics stop formatting at 2,048 Unicode characters instead of allocating the entire formatted message before truncation. Control characters become spaces, keeping diagnostics on one line. Calculation title status uses the same normalization with a 240-character limit. Busy/errors preserve the last valid output; load status still takes precedence. These are per-message bounds, not a logging-rate or whole-process memory guarantee.

Implementation: [example](../../../../examples/task-manager-ex1.json), [host diagnostics](../../../../crates/browser/src/ex1.rs), [worker error handoff](../../../../crates/browser/src/ex1_worker.rs), [collection workflow regression](../../../../crates/browser/src/collection_tests.rs) and [diagnostic regression](../../../../crates/browser/src/ex1_tests.rs). No protocol, engine, host-runtime, dependency or execution-limit change was needed.

## Verification

Fresh Windows GNU checks used the existing local toolchain and local network access for the existing HTTPS loopback fixtures.

| Check | Result |
| --- | --- |
| Workspace formatting | Passed |
| Default workspace Clippy/tests/build | Passed; 95 tests |
| Opt-in `ex1` workspace Clippy/tests/build | Passed; 110 tests: 17 protocol, 32 engine, 61 browser |
| Focused tests after final example wording | Passed |
| Markdown/local links/whitespace | Passed |

The new headless collection workflow loads the actual variant and checks default-build rejection, all-task input counts despite filtering, explicit snapshot retention, keyed node/Taffy preservation on insertion, failure preservation, removal counts and equal-result no-op metrics. A separate diagnostic regression uses a large streaming formatter to prove early termination, Unicode preservation, control-character normalization and the title cap. Existing worker/engine tests continue covering asynchronous identity/conflict/interruption behavior. The standalone host/guest are unchanged, so their independent checks were not repeated. Incremental-cache hardlink fallback warnings were environmental; Clippy passed with warnings denied.

Observed native Windows checks used the final optional browser executable and the existing independently built guest A. The initial 722×451 window showed readable, wrapped snapshot instructions. Calculate produced `0% complete; 2 tasks remaining.` Completing one task changed the live count to 1/2 while preserving that summary. Hiding completed tasks removed its card; Calculate still produced `50% complete; 1 task remaining.` Entering draft `x` and Add task changed the count to 1/3 while preserving 50%; Calculate then returned `33% complete; 2 tasks remaining.` Maximizing to 2752×1104, restoring, scrolling and inspecting the draft preserved state and layout. F5 restored the original 0/2 and uncalculated summary. Help navigation succeeded; browser Back reported missing authorization while keeping help and its address displayed. Close exited with code 0.

A restart with the existing infinite-loop component used the same browser executable. After reloading the final explanatory wording, Calculate produced title failure and preserved `Not calculated yet.` Stderr reported fuel exhaustion on one line, and close exited with code 0. Logs are ignored under `target/ex1-b4-native-{a,loop}.log`. Native task removal and preservation of an already-calculated summary on failure were covered by automated tests in this B4 run, not by these native interactions. No sustained pending-work interval was observed.

## Manual tests

Manual checks apply to this native example and diagnostic change. The observed scenarios below have passed; repeating them is optional. No user-only test blocks B4. Pending-work responsiveness remains B5, separate from the deterministic worker tests.

**Setup:** Use PowerShell in the repository root. Enable the existing local toolchain if applicable. Reuse `target/ex1-components/default.wasm` and `fixture-loop.wasm` from EX1; if absent, run `experiments/ex1/verify.ps1` with the guest Wasm target installed, as described in the [experiment instructions](../../../../experiments/ex1/README.md).

```powershell
. .\scripts\use-local-rust.ps1
cargo run --locked -p json-browser --features ex1 --target-dir target/ex1-host -- --ex1-local examples/task-manager-ex1.json task-summary target/ex1-components/default.wasm
```

1. **Initial calculation — observed passed.** Read Last calculated summary, then click Calculate summary. Expect `0% complete; 2 tasks remaining.` The explanation says this is the last successful calculation, using all tasks.
2. **Completion/filtering — observed passed.** Maximize or scroll to Edit your tasks. Mark the first task complete, then click Hide completed tasks. Expect the completed card to disappear and the live count to show 1/2, while the old 0% summary remains. Calculate again: expect `50% complete; 1 task remaining.` Hidden completed tasks are included.
3. **Creation/refresh — observed passed.** Enter `x` in Draft title and click Add task. Expect a new task and a live count of 1/3, with the old 50% summary retained. Calculate again: expect `33% complete; 2 tasks remaining.` Restore the window and scroll: the draft, tasks and summary should survive.
4. **Reload/navigation — observed passed.** Press F5: expect initial tasks, 0/2 and `Not calculated yet.` Scroll to Task manager help and open it. Click the browser Back button: expect an authorization error in the title while help and its address stay displayed. Restart with the explicit command above to authorize the variant again. The help page's authored Back to tasks link opens the ordinary reference example.
5. **Failure feedback — observed passed.** Close the window. Relaunch the same command using `target/ex1-components/fixture-loop.wasm` as the final argument. Click Calculate summary. Expect a failure in the title, `Not calculated yet.` preserved, and a single-line stderr diagnostic containing `all fuel consumed by WebAssembly`. Close with Alt+F4: expect a clean exit. Long/control-character diagnostics are covered by the automated regression, without requiring manual fabrication of a malicious component.

## Remaining scope

B5 still owns the combined acceptance matrix, sustained native editing/scrolling/resizing/navigation while work is pending, and the EX1 proceed/revise checkpoint. Fast fuel-limited fixtures do not prove those pending-work interactions manually. This batch adds no remote authorization, persistence, accessibility or public extension distribution. Changes remain uncommitted.
