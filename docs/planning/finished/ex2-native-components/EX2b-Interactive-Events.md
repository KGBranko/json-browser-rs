# EX2b - interactive event contract

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed within scope:** 18 October 2026, after Branko explicitly selected EX2b.

**Tested revision:** HEAD `949651496629a0756567b2133d89268a1e12e34d`, plus this uncommitted protocol/engine event boundary, EX2 experiment/WIT/driver/regression changes and documentation. No dependency, lockfile, browser source, commit or deployment change.

**Parent status:** [EX2](EX2-Native-Components.md) remains open. This is headless interactive-contract evidence; EX2c browser integration and native acceptance remain planned and unselected. [EX2a](EX2a-Composition-Feasibility.md) retains its original `@0.1.0` record rather than being rewritten as a new run.

## Adopted boundary

The experimental WIT interface is now `json-browser:ex2/composition@0.2.0`, with no imports and two synchronous functions:

```wit
describe: func() -> string;
request-completion: func(completed: bool) -> bool;
```

Both signatures are checked before guest initialization. Each invocation uses a fresh limited store; the event handler receives only the captured completion flag and returns one requested boolean, never an engine handle, arbitrary state key or action. No guest code runs during ordinary property evaluation, layout or measurement. The host is responsible for dispatching to the immutable module bound to that instance. This experiment does not add a browser grant/loader/worker.

Descriptions retain `label:string` and `completed:bool` slots and admit native event buttons alongside containers/text. A button's only allowed action is `{"action":"ex2emit","event":"toggle-completed"}`. The adapter rejects other actions, undeclared reads and unknown fields/events, including hidden content. Native semantics are an ordinary Button with computed Complete/Finish/Reopen text and a separate status line; no checkbox state or extra wrapper focus stop is invented. Actual keyboard/focus/reader observation is EX2c.

The trusted `Description::mount_component` / `Engine::append_component_child` path validates before allocating and registers event ownership. Ordinary engine construction, appends, append payloads and repeat templates cannot authorize event sources. Direct action execution cannot emit; only activation of an owned live interactive source can capture a request. Normal browser builds retain their dependency graph and reject this experimental action before document allocation.

## Event transaction and ownership

1. `Engine::click` captures one request containing the current boolean, an opaque component/document identity, generational source ID and monotonic request serial. Activation writes no state, evaluates no binding and installs no subscription. One event is pending per engine, with no backlog; another activation reports busy.
2. The host takes the request once and invokes the selected guest explicitly. Properties continue to use ordinary bindings while pending; there is no guest-owned replacement tree or mutable persistent guest instance.
3. Completion must match the dispatched request. The instance/source must still have live ownership and the source must currently be visible/enabled. A lazily allocated engine-owned document token distinguishes replacement documents even when runtime IDs and serials coincide.
4. Any actual intervening mutation of the mapped completion key sets the pending conflict guard, including A-B-A. Equal writes, label changes and unrelated writes do not. Current interactivity is checked at activation/completion; transient hide/disable-and-restore is not a separate revision guard.
5. Matching failure/conflict consumes the request with no write or rollback. Mismatched, duplicate and old-document/instance completions cannot consume newer work. Successful values use `write_state`; equal results are no-ops, while changed results preserve exact actual-read notification, runtime identity and persistence revisions. Reset persisted data waits for active component events as it does for API/calculation requests.

Removal releases event ownership/source metadata and pending results through normal recursive engine cleanup, including removal of a source within a surviving component or removal of the whole root. Tokens retain only document identity, not runtime nodes/bindings. A retained old token cannot remove a component in a different document. Cancellation invalidates engine results; future worker occupancy must remain busy separately until execution actually ends. No guest `destroy` callback is needed for cleanup.

## Performed finite acceptance

| Check | Evidence |
| --- | --- |
| Strict, preflighted contract | Actual no-import A/B components passed reflected `@0.2.0` signatures. A wrong completion signature with an infinite initializer was rejected before initialization. Unknown event/extra path fields and arbitrary guest actions were rejected. |
| Host-only requests/effects | Engine tests verified activation caused no state/evaluation/persistence/dirty work, take-once/busy behavior, explicit completion and output isolation. Real Wasm A/B requests completed and reopened tasks on one unchanged host. |
| Incremental state behavior | Exact subscriber sets, inactive-label release, stable IDs, zero update allocation/removal, accepted equal effects, unrelated/label changes and failed atomic writes were checked. |
| Conflicts and stale work | Real output writes and A-B-A were rejected without rollback. Wrong source/instance, duplicate, cancelled, removed/re-mounted and old-document results could not consume newer requests. An old-document test deliberately had equal runtime root IDs. |
| Hidden/disabled/failure/recovery | Hidden/disabled activation emitted nothing; loss of current interactivity rejected pending effects. Matching guest failure preserved state and freed the engine request. Reset waited for an event. Failed candidate insertion preserved current ownership/pending work. |
| Real guest failure | Handler initialization/call/post-return fuel exhaustion, traps, stack exhaustion and memory-growth failure returned no effect. A valid fresh-store handler then succeeded in the same process and engine without replacing the component. Description bounds/failure regressions also passed. |
| Cleanup and independent delivery | Actual A/B driver runs retained sibling IDs, removed event/node/binding/subscription ownership and remounted with fresh generations. Guest A built from isolated public source/WIT/manifest/lockfile. Guest B replaced it on the same hashed host, with different composition/wording. |

The primitive Button kind/focusability is asserted headlessly. No native pixels, Taffy identity, actual keyboard events, reader announcements or responsive UI during guest work are claimed.

## Fresh commands and results

The installed Rust 1.99.0 Windows GNU environment and `wasm32-unknown-unknown` target were reused with cached dependencies, `CARGO_INCREMENTAL=0` and offline Cargo. Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0 remain pinned; no lockfile changed.

| Check | Result |
| --- | --- |
| Workspace formatting | Passed: `cargo fmt --all -- --check` |
| Default workspace Clippy, all targets, warnings denied | Passed |
| Default workspace tests | 148 passed; one existing manual controlled-TLS native fixture ignored |
| Default workspace build | Passed |
| EX1-feature workspace Clippy/tests/build | Passed; 163 tests, two existing manual fixtures ignored |
| EX2 host formatting/Clippy/tests/build | Passed; 11 tests (5 composition, 1 event adapter, 5 runtime) |
| EX2 guest formatting and Wasm-target Clippy, all features, warnings denied | Passed |
| EX2 guest native test command, all features | Passed; zero unit tests. Behavioral evidence is in engine/host tests and actual Wasm execution. |
| Independent A/B driver | Passed; explicit completion/reopen calls, composition/identity/subscription/cleanup and repeated fresh descriptions |
| Dependency isolation | Default browser has no EX1/EX2 host or Wasmtime/WIT runtime dependency; guest has no private browser-crate dependency |
| Documentation and driver checks | UTF-8/Markdown structure and 189 local links across 9 files, PowerShell driver parsing, tracked diff and new-file whitespace checks passed |

Required workspace commands used `--offline --locked`; optional checks also used `--features ex1 --target-dir target/ex1-host`. Full default/EX1 tests ran with permission for their temporary persistence files and loopback TLS fixtures, reusing the known environment requirement. No new fixture was ignored and no native GUI fixture was invoked. EX2 commands, setup and expected output are in the [experiment README](../../../../experiments/ex2/README.md).

Six new core engine tests plus three new standalone host tests cover this slice; the eight prior EX2 host tests still pass under the revised contract. Ignored logs are `target/ex2b-workspace-tests.log`, `target/ex2b-ex1-tests.log` and `target/ex2b-independent-proof.log`.

### Actual A/B run

Run from the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex2\verify.ps1 -Offline
```

| Guest | Component size | Initial first-instance text | Completion then reopen, in the event scenario |
| --- | --- | --- | --- |
| A | 22,487 bytes | `Open: Review Complete task` | `Completed Reopen task`, then `Open: Review Complete task` |
| B | 22,523 bytes | `In progress Review Finish task` | `Finished Review Reopen task`, then `In progress Review Finish task` |

Both printed `event current=false requested=true`, `event current=true requested=false` and `PASS host-owned completion events, stable IDs, exact subscriptions and cleanup`. Independent guest replacement uses separate runs/restarts, not live hot swapping. Isolated guest A source directory: `target/ex2-isolated-55a9ce0dd12e4301a3a637c88946ff19`.

The host was 316,425,890 bytes with debug information. Its SHA-256 was unchanged across the final A/B run:

```text
B65960BD1356DD0F26927ED0EB063EB6A8D6BE8B409DF1EBFFC87F34E78CD2E9
```

Component SHA-256:

```text
A B7142D632137027F195DFEB620EAC6ABD8600CBCFF6BD3A528671376DEE35EDB
B 3377155F8CFC4F4632B2E8624324F0AB26C7591C8B56B12583333F8E6939C91A
```

These are diagnostic development-build observations, not release-size, frame-time or process-memory measurements.

## Limits and manual testing handoff

Each fresh guest store retains EX2a's 100,000 fuel through initialization/call/canonical cleanup, 64 KiB Wasm stack, 16 MiB per memory, 2 memories, 2 tables, 4,096 elements per table and 8 core instances. The component byte limit remains 8 MiB. Descriptions remain bounded at 16 KiB, 64 nodes and node depth 8. Canonical description lifting precedes the byte check; compiler/host allocations/time and total process memory are not bounded by guest fuel. Event outputs are typed booleans, not guest-selected action/state payloads.

**No manual tests are needed for this change:** EX2b is a headless contract, and its finite acceptance above was performed through automated commands. The optional repeat instructions in the [experiment README](../../../../experiments/ex2/README.md) give setup, commands and expected results. They start no window or service. Actual native keyboard/pointer/focus/accessibility and browser authorization/worker/navigation acceptance remain EX2c and were not performed.

EX2b is complete within scope. EX2c requires later selection; full EX2, EX3/EX4, other platforms, untrusted distribution and production/release readiness remain separate outcomes.
