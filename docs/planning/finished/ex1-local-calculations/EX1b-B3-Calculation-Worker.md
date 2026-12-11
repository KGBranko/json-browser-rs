# EX1b B3 calculation worker

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Scope:** B3 of the [integration contract](../../JSON-Browser-Main-Plan-and-Roadmap.md#ex1b-integration-contract). One execution worker, interruption, bounded admission and event-loop completion are implemented. B4's task-manager variant and B5's full native acceptance/EX1 checkpoint remain pending.

## Delivered

- One fixed execution thread with a 2 MiB native stack, one admitted calculation and no backlog. Cancellation does not free its slot. Only consuming the matching completion releases capacity after store/instance cleanup; newer or duplicate identities cannot release another call's slot.
- Guest execution receives immutable compiled code, checked scalar snapshots and host identity/control. Owned results/errors return through `AppEvent::Calculation`. Only the native state owner invokes the existing engine completion/write path.
- The original 100,000 fuel units, 64 KiB Wasm stack, memory/table/instance and output limits remain. The component engine additionally enables epochs. The event loop ticks the active engine at a 10 ms target interval, checks a one-second deadline target and observes cancellation across initialization, call and canonical cleanup.
- Successful reload/navigation commit and close invalidate old results and request interruption without joining. Failed candidates preserve valid pending work. A new document cannot start another worker while cancelled work still occupies the old slot.
- Pointer and keyboard activation dispatch through the same worker. Load status has priority over separate bounded calculation status. Failure/busy feedback never replaces the summary with an error string. Equal accepted output causes no subscriber or presentation invalidation.
- A small [worker check document](../../../../experiments/ex1/worker-smoke.json) supports repeatable manual checks. This is an experimental test document; the task-manager variant remains B4.

Implementation: [worker](../../../../crates/browser/src/ex1_worker.rs), [host handoff](../../../../crates/browser/src/ex1.rs), [event-loop integration](../../../../crates/browser/src/main.rs) and [runtime controls](../../../../experiments/ex1/host/src/lib.rs). No new dependency or protocol syntax was added in B3. Default builds still exclude Wasmtime.

## Verification

Fresh Windows GNU checks used the existing local Rust environment. The workspace suites had local network access for existing HTTPS loopback fixtures.

| Check | Result |
| --- | --- |
| Workspace formatting | Passed |
| Default workspace Clippy/tests/build | Passed; 95 tests |
| Opt-in `ex1` workspace Clippy/tests/build | Passed; 108 tests: 17 protocol, 32 engine, 59 browser |
| Standalone host formatting/Clippy/tests/build | Passed; nine tests |
| Markdown/local links/whitespace | Passed |

Six new browser worker tests cover event-only state commit, exact subscriber updates/stable nodes/equal results, input/output conflicts, failed navigation, real trap/fuel/growth/stack failure and recovery, expired queued work, stale identities, repeated reload/cancellation using one thread, and close while execution is gated. The gated runner permits deterministic UI-owned edits/layout/scroll work and proves that close returns before execution is released. It is test instrumentation, not a production host capability.

A separate host probe drives epochs through initialization, calculation and cleanup, and checks deadline failure/recovery. These probes call a private helper with a larger test fuel budget so epoch behavior can be observed before fuel exhaustion. Both public production entry points retain 100,000 units. An initial bulk-work fixture hit the byte-charged fuel limit before the deadline; it was replaced with the deterministic tests and separate epoch probes. No production budget was raised to make a test pass.

Native Windows checks used the real Winit application and the existing independently built guest A. Observed results included 50% at 2/1, 33% at 3/1, error preservation at 2/3 and recovery to 100% at 3/3. Enter on the focused Calculate button reran the equal result; debug metrics showed no additional state writes or binding evaluations. Scrolling and a note-field keypress retained the calculated result. Reload reset authored state; navigation away revoked authority and Back preserved hello with an authorization error. Close exited with code 0. A title-separator encoding artifact found during this check was corrected and the affected workspace checks rerun.

The final build also ran guest B and displayed `Summary B: 50% complete; 1 task remaining.` The corrected title separator and history revocation were observed on that build, followed by a clean exit. This is a replacement-guest smoke check; the full same-binary acceptance matrix remains B5.

These native calls completed too quickly to observe sustained work pending. The initial resize attempt did not establish a changed window size; the manual follow-up below subsequently verified resizing. Native pending-work acceptance remains B5. Headless/gated tests and host epoch probes are separate evidence. The unchanged guest builds/full EX1a driver were not rerun for B3; existing guest artifacts were used for native checks.

### Native manual follow-up — 17 October 2026

At the user's request, the existing opt-in executable was tested again in the real native window using the Windows computer-use skill. Application source, runtime limits and binaries were unchanged; application tests/builds were not repeated for this manual-only pass.

- **Resize and state preservation passed:** captured window bounds changed from 722×451 to 483×451 through the native System → Size control, then to 2752×1104 by maximizing and back to 483×451. The note edit `Edit this fieldx`, counts and calculated 50% summary survived. Layout reflowed, controls remained usable, and scrolling worked after restoring the narrow size.
- **Calculation/keyboard passed:** guest A returned 50% for 2/1 and 33% for 3/1. The previous summary stayed visible after changing the input until Calculate was activated. Enter on the focused Calculate button retained the equal result; debug metrics remained at four state writes and ten binding evaluations across that invocation.
- **Error/recovery passed:** after resetting and calculating the baseline, 2/3 reported failure while retaining the 50% summary. Repairing counts to 3/3 and calculating returned 100% and cleared the failure title.
- **Reload/history passed:** F5 reset counts, edited fields, summary and scrolling. Navigation away loaded hello; Back reported missing authorization while retaining hello. Close exited with code 0.
- **Guest replacement passed on one unchanged executable:** restarting with the existing B component displayed `Summary B: 50% complete; 1 task remaining.` Its window also closed with code 0. The executable SHA-256 remained `A423EEA7A106D00ED2AC51B8F8F03D628D47AD2C5AC36CDA66D9DE5438258816` across the recorded hash checks; no rebuild occurred between A, B and the fault fixture.
- **Infinite-loop failure passed:** the existing loop component exhausted fuel on two separate native activations, preserved `Not calculated yet.`, and admitted the second invocation after the first failure. Editing, F5 reload and close remained usable; the process exited with code 0. The logs explicitly reported `all fuel consumed by WebAssembly` twice.

Transient debug logs are ignored under `target/ex1-manual-followup-{a,b,loop}.log`. All practical checklist scenarios below have now been observed, including resize. The fast finite-fuel fixtures did not expose a sustained pending interval for reliable manual Busy/conflict/cancel-timing checks; those remain deterministic automated evidence, not claimed manual passes. No application defect was found in this follow-up, and it does not close the separate B5 acceptance checkpoint.

## Manual tests

Manual checks apply to this native interaction change. The following checklist is suitable for the user to repeat; passed items are optional repetitions. Setup commands assume PowerShell in the repository root and the existing local GNU toolchain. The guest Wasm target must be installed (`rustup target add wasm32-unknown-unknown`) if it is not already present.

If `target/ex1-components/default.wasm` already exists from EX1 verification, reuse it. Otherwise run the preparation driver, which builds/encodes the guests and checks their expected behavior:

```powershell
. .\scripts\use-local-rust.ps1
.\experiments\ex1\verify.ps1
```

Launch the worker check with explicit local authorization:

```powershell
cargo run --locked -p json-browser --features ex1 --target-dir target/ex1-host -- --ex1-local experiments/ex1/worker-smoke.json task-summary target/ex1-components/default.wasm
```

1. **Calculate and refresh the snapshot — observed passed.** Click Calculate. Expect `50% complete; 1 task remaining.` Click Add one total: the counts become 3/1 and the old summary stays visible. Click Calculate again: expect `33% complete; 2 tasks remaining.` Press Enter while Calculate is focused: the same result remains and the window stays usable.
2. **Error and recovery — observed passed.** Press F5 to reset, then Calculate for the 50% baseline. Click Add one completed twice so completed is 3 and total is 2. Calculate: expect a failure in the title and the previous summary preserved. Click Add one total once and Calculate again: expect `100% complete; 0 tasks remaining.`
3. **Editing, scrolling and resize — observed passed in the manual follow-up.** Scroll down, click the note field and type a short edit. Resize the window smaller and larger, then scroll back. Expect the edit and last calculated summary to survive, with controls still usable. Narrowing, maximizing and restoring were observed with the real native window; repeating this check is optional.
4. **Reload and grant lifetime — observed passed.** Press F5: initial counts and `Not calculated yet.` return. Click Navigate away to open hello. Click the browser Back button: expect a missing-authorization error while hello and its address remain displayed. Restart with the same explicit command to authorize the worker document again.
5. **Close — observed passed after completed work.** Close with Alt+F4. Expect the window to disappear without a hang or panic. Close during a gated pending call is separately covered by the deterministic test below; no sustained native pending-call close was observed.

Normal guests and fault loops often finish before another input can be sent. Do not treat a rapid manual click sequence as proof of Busy, cancellation timing or conflict races. Use the deterministic automated checks for those cases:

```powershell
cargo test --locked -p json-browser --features ex1 --target-dir target/ex1-host ex1_worker::tests
cargo test --locked --manifest-path experiments/ex1/host/Cargo.toml --target-dir target/ex1-host epochs_cancel
```

No user-only test blocks this B3 delivery. The practical manual checklist has been performed; full task-manager/native pending-work acceptance remains explicitly separate from these passed checks.

## Limits and next batch

Epoch/deadline observation depends on event-loop scheduling and Wasmtime checkpoints. A delayed UI loop, host builtin operation, allocation or canonical lifting can postpone observation; a final control check rejects late output but cannot preempt all host work. These targets are not hard real-time or process-memory guarantees. Component compilation remains serial on the loader and cannot be interrupted by guest fuel/epochs. There are no blocking guest host functions or added host services.

Busy capacity stays held until the worker's completion is consumed, including cancelled work; no replacement worker is spawned. UI shutdown requests cancellation and drops channels without joining. The finite limits and tested cleanup/recovery are not a process-level leak proof or safe arbitrary remote execution policy.

B4 is next: task-manager variant, understandable last-calculated snapshot and bounded host diagnostics. B5 retains the complete real/native acceptance matrix and EX1 checkpoint. Changes remain uncommitted; no later roadmap stage was started.
