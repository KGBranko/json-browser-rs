# EX1b B5 acceptance and EX1 checkpoint

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Decision:** Retain EX1 as an opt-in, explicitly authorized local calculation experiment. The independent component boundary works with the existing native JSON engine and browser. Return to M10–M13 in the [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) when a subsequent scope is selected; do not expand EX1 or start M10 in this batch.

**Acceptance-method revision:** Real guests and finite-fuel faults complete too quickly for repeatable multi-step native pending-work checks. B5 therefore combines an observed native window with a test-gated worker, real Wasm fault/interruption tests, and production native A/B guest runs. This establishes responsiveness while the actual worker slot is occupied, not sustained native interaction during a long-running real guest. No production fuel/deadline/resource limit was increased. This explicit evidence split replaces an impractical rapid-click timing test; it does not turn the test gate into a production capability.

## Delivered in B5

One ignored Windows-only [native acceptance test](../../../../crates/browser/src/ex1_worker.rs) reuses the real App, Winit event loop, loader/preflight, worker slot and event delivery. The existing test runner seam pauses the first invocation on stdin before entering the guest. Later calls use the ordinary interruptible runner. The window title says `EX1 TEST ONLY — paused worker`; the environment variable and stdin gate exist only under `cfg(test)`. The test asserts that Calculate was activated and that the App did not report a fatal error; visual acceptance still requires observing the steps below.

The worker keeps its original deadline/cancellation control while paused. Releasing after a reload/navigation requests a real controlled call, which rejects cancellation before guest initialization. Close does not release or join the paused worker. The manual probe supplies no guest host import, production flag, scheduler or additional dependency. An initial fixture setup used a canonical Windows device-path spelling that the browser correctly rejected; the fixture was corrected to use the ordinary absolute local path. Application path handling is unchanged.

## Combined acceptance evidence

The current automated suites passed against the combined B1–B5 checkout. Earlier native observations remain dated evidence in the linked batch records, not new B5 runs.

| Contract | Evidence and result |
| --- | --- |
| Structural authorization before allocation; local/HTTPS/hidden declarations | Protocol/engine calculation tests and browser `ex1_tests` passed. Default production binary additionally rejected the actual task-manager variant with exit 1 and no window. |
| Explicit local grant, compatible preflight, immutable snapshot | Current `ex1_tests` passed for bad bytes/imports/contracts, no initialization during preflight, snapshot retention on reload/file replacement, obsolete preflight and close. Earlier native snapshot/reload checks are in [B2](EX1b-B2-Local-Authorization-and-Preflight.md). |
| Input equivalence; output A→B→A/equal writes; stale/duplicate identities | Current engine calculation suite and browser completion tests passed. No global revision or guest subscriptions were added. |
| Exact subscribers, stable runtime/Taffy IDs and equal-result no-op | Current engine, real-worker and task-manager collection tests passed. Existing native equal-result metrics are recorded in [B3](EX1b-B3-Calculation-Worker.md). |
| One occupied slot, no backlog or replacement workers on repeated cancellation | Current deterministic worker tests passed, including same-thread identity across repeated reload/cancellation. B5 natively observed Busy both before and after reload while the old slot remained occupied. |
| Failure/discard preserves edits and summary; fresh-call recovery | Current engine/worker/host tests passed. B5 released cancelled work, observed the reloaded summary unchanged, then obtained 50% from a new real guest call. Earlier native typed-error/fuel checks are in [B3](EX1b-B3-Calculation-Worker.md) and [B4](EX1b-B4-Task-Manager-and-Diagnostics.md). |
| Failed candidates preserve live document/grant/pending invocation | Current failed-reload/navigation and unauthorized candidate tests passed. B2 records native failed-reload preservation. |
| Editing, scrolling and resize while pending | Observed B5 test-gated native run: `Edit this fieldx`, scrolling to the end, 722×451 → 2752×1104 → 722×451, retained edit and usable controls while no release had been sent. |
| Reload/navigation/close while pending | Observed in three fresh gated native sessions, detailed below. All three manual test processes exited 0. |
| Real initialization/call/cleanup failures and interruption | Nine host tests passed, including epoch cancellation/deadline checks through initialization, call and post-return. The ordinary 100,000 fuel budget remains on both public entry points; larger private test fuel only exposes epoch behavior before fuel wins. |
| Native JSON button-to-summary with A/B on one browser binary | Fresh B5 production runs returned `0% complete; 2 tasks remaining.` and `Summary B: 0% complete; 2 tasks remaining.` in the task-manager variant. Both closed with exit 0. Browser hash was unchanged across those runs. |
| Reference task-manager workflow and understandable snapshot | Current collection test passed. B4 observed completion/filtering/creation and 0%/50%/33% refreshes; B5 rechecked the final explanation and production A/B calculation. |
| Bounded host diagnostics | Current streaming-format regression passed for early termination, Unicode, control normalization and title cap; B4 observed the real single-line fuel diagnostic. |

Native gated sessions:

1. **Edit/resize/reload/recovery:** Activate Calculate, observe the pause marker, then Enter on Calculate reports Busy. A note edit, scroll, maximize and restore work while the worker is held. F5 resets authored state and cancels the old invocation. Calculate still reports Busy. Sending Enter to the launching process releases the gate; the old completion leaves the new summary untouched. A subsequent Calculate runs guest A and returns 50%, clearing status. Close passes. The test process completed in 72.65 seconds, including manual interaction time.
2. **Navigation/late completion:** Activate Calculate and navigate away before release. Hello opens; its counter can be increased to 1 while the old slot is held. Release the worker: hello, its address and count 1 remain. Back reports missing authorization and preserves hello/count 1. Close passes. The test process completed in 34.94 seconds, including interaction time.
3. **Close without release:** Activate Calculate, confirm the pause marker, then Alt+F4 without sending Enter to stdin. The native window and process exit successfully without waiting for the blocked worker. The test process completed in 18.45 seconds, including setup/interaction; that is not a measured close latency.

Ignored diagnostic logs: `target/ex1-b5-native-{pending,navigation,close,a,b}.log`. All native windows and test processes were closed. The gate remains absent from production builds.

## Fresh automated checks and cost observations

| Check | Result |
| --- | --- |
| Workspace formatting | Passed |
| Default workspace Clippy/tests/build | Passed; 95 tests |
| Opt-in `ex1` workspace Clippy/tests/build | Passed; 110 tests, plus one ignored native test exercised manually in three runs |
| Standalone host formatting/Clippy/tests/build | Passed; nine tests |
| Guest formatting/Wasm-target Clippy/native unit tests | Passed; two unit tests |
| EX1 driver | Passed: A/B, 100 fresh stores, empty/floor/max counts, typed error, trap/fuel/growth/output/stack faults and subsequent good call |
| Default normal dependency graph | No Wasmtime, WIT component host or EX1 host library |
| Markdown/local links/whitespace | Passed |

The existing Windows GNU toolchain was reused. HTTPS loopback fixtures used local network access. Incremental-cache hardlink fallback warnings were environmental; Clippy passed with warnings denied. The driver checks the standalone host hash across replacement. Its process-per-case fault checks are supplemented by the stronger same-process host recovery tests.

Fresh single-machine debug-build observations, not production benchmarks:

| Item | Observation |
| --- | --- |
| Default browser executable | 273,269,171 bytes |
| Opt-in browser executable | 550,273,881 bytes |
| Guest A / B component | 26,958 / 27,157 bytes |
| Standalone A process compile/preflight, 100-call driver run | 317.071 ms |
| First fresh-store call / following 99 mean | 0.357 ms / 0.082 ms |

Browser binary SHA-256 before/after the production A/B native runs:

```text
7D637B84EA9F4759C1E8C8EC96B94972E28EB38A534BC02CC958EDEB9299213F
```

Debug executable sizes include debug information and are not release-size estimates. The standalone timing excludes file reading and store destruction, is not a browser frame-time measurement, and does not establish cold-cache build or memory costs. The prior [EX1a cost record](EX1a-Independent-Module-Feasibility.md#cost-observations) retains isolated-build and sampled-memory evidence with its original limits.

## Checkpoint: retained behavior and limits

- **Correctness:** Retain the typed, no-import interface, explicit local grant, immutable component snapshot, fresh limited stores, one worker slot and state-owner completion checks. Engine identity/subscription behavior remains intact. Keep the default build free of the optional runtime.
- **Cost:** A scalar calculation is much cheaper as a built-in; EX1 proves independent delivery rather than a faster percentage calculation. The optional debug executable roughly doubles in size. Keep Wasmtime opt-in and defer release/cold-build cost claims until a product decision needs them.
- **Authoring:** The independently built A/B guests need only the versioned WIT interface and component artifact. Authors can invoke existing count expressions and display a string without editing browser source. The grant and restart-to-replace workflow are acceptable for this local proof. Fixed two-`u32` inputs, one output string and title/stderr errors are intentionally narrow; this is not a general SDK or reactive computation contract.
- **Limits:** Native pending-work acceptance uses a test pause before real guest execution. It does not prove sustained native interaction during a real long-running guest. Real fuel/epochs and deterministic scheduling tests supply separate evidence. Deadlines are coarse, host allocations/lifting can delay interruption, compilation cannot be cancelled, accepted-output bounds do not bound all allocations, and repeated-call tests are not a process leak proof. Accessibility, remote executable authorization, persistence, distribution and other-language authoring remain unproven/deferred.

No runtime fork, broad toolchain migration, generalized registry or new UI representation is justified by this experiment. EX1a and EX1b are complete at this bounded local checkpoint. M10 is next in roadmap order and remains unstarted. Changes remain uncommitted.

## Manual tests

Manual tests apply to this native acceptance fixture. The three gated scenarios above and production A/B checks have been observed; repetition is optional. No user-only check blocks this local checkpoint. The distinction between the test gate and real guest execution must remain in any subsequent report.

**Setup:** PowerShell in the repository root, an unlocked Windows desktop and the existing local Rust toolchain. Reuse `default.wasm` and `variant-b.wasm` from EX1, or run the [experiment preparation/driver](../../../../experiments/ex1/README.md#reproduce-on-windows) first. Start one native test at a time from an interactive terminal:

```powershell
. .\scripts\use-local-rust.ps1
$env:JSON_BROWSER_EX1_TEST_COMPONENT = (Resolve-Path target/ex1-components/default.wasm).Path
cargo test --locked -p json-browser --features ex1 --target-dir target/ex1-host native_pending_worker_acceptance -- --ignored --nocapture --test-threads=1
```

The window says `EX1 TEST ONLY — paused worker`. Its first Calculate waits for Enter **in the launching terminal**, with a pause marker printed there. Enter in the native window instead activates the focused button and reports Busy. Later calculations in that run use the ordinary runner. Releasing after the normal one-second deadline has expired cannot produce a valid success from that first request.

1. **Edit/resize/reload/recovery — observed passed.** Click Calculate and confirm the pause marker. Press Enter with Calculate focused: expect Busy and unchanged summary. Edit the note, scroll down/up, maximize and restore: expect the edit and responsive controls. Press F5: initial state returns. Calculate again: expect Busy because the cancelled worker still holds capacity. Send Enter in the launching terminal, then Calculate in the window: expect `50% complete; 1 task remaining.` Close the window; the test should pass.
2. **Navigation/late completion — observed passed.** Start the same test again. Calculate, then Navigate away without releasing it. Expect hello. Increase its count to 1, then send Enter in the terminal. Expect hello/count 1 to remain. Browser Back should report missing authorization while retaining hello/count 1. Close; the test should pass.
3. **Pending close — observed passed.** Start the test again, Calculate and confirm the pause marker. Close the native window without sending Enter in the terminal. Expect a clean exit and passed test, despite the paused worker.
4. **Real guest replacement — observed passed.** Launch the production command below with `default.wasm`, Calculate, and expect `0% complete; 2 tasks remaining.` Close and repeat with `variant-b.wasm` as the final argument. Expect `Summary B: 0% complete; 2 tasks remaining.` No browser rebuild is needed between runs. The longer task-editing checklist remains in [B4](EX1b-B4-Task-Manager-and-Diagnostics.md#manual-tests).

```powershell
cargo run --locked -p json-browser --features ex1 --target-dir target/ex1-host -- --ex1-local examples/task-manager-ex1.json task-summary target/ex1-components/default.wasm
```

After the test, clear its optional environment variable with `Remove-Item Env:JSON_BROWSER_EX1_TEST_COMPONENT`. No manual claim is made for Linux, accessibility, production release costs or arbitrary untrusted modules.
