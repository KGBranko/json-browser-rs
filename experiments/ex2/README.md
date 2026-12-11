# EX2 independent native components

EX2 implements independent composition, scoped completion events and opt-in native browser integration from the [completed plan](../../docs/planning/finished/ex2-native-components/EX2-Native-Components.md). The standalone headless host remains available alongside the browser's optional `ex2` feature. Both mount an independently delivered guest through the persistent engine. Ordinary workspace builds exclude the experiment packages and their normal dependencies; event declarations are rejected in ordinary documents.

## Contract and ownership

The independently buildable [guest](guest/Cargo.toml) exports [WIT](guest/wit/status.wit) `json-browser:ex2/composition@0.2.0`, with synchronous `describe: func() -> string` and `request-completion: func(completed: bool) -> bool`, and no imports. The description is a subtree in the existing JSON node grammar, with composition/wording chosen by the guest. Containers/text and native event buttons with pure scalar expressions are accepted; the only property slots are `label:string` and `completed:bool`. Every branch is checked. Button actions must be exactly `{"action":"ex2emit","event":"toggle-completed"}`. Arbitrary actions, other controls, images, collections, item access and undeclared state reads are rejected.

The host compiles the selected ordinary component Wasm bytes, checks the interface before guest initialization, and obtains the description through a fresh limited store. It validates the returned JSON before any runtime nodes are allocated. It then scopes author IDs and maps property reads to the two host-selected application state keys. The root ID is host-owned (`ex2/INSTANCE`); descendant IDs become `ex2/INSTANCE/LOCAL-ID`. Instance/local IDs contain 1-64 ASCII letters, digits, underscores or hyphens. Duplicate namespaces and live-ID collisions reject before allocation.

Trusted interactive mounting uses `Description::mount_component` and `Engine::append_component_child`. The original `mount`/ordinary-append path still rejects event sources. Property changes use ordinary `Engine::write_state`, with existing actual-read subscriptions, same-value no-ops and persistent runtime IDs. Guest code is not called for property updates, layout or painting. Removing the component releases owned event metadata, pending requests, nodes/bindings/subscriptions/IDs and queues normal presentation cleanup. No guest cleanup callback participates; fresh guest stores never own live engine/presentation data. The experiment owns no parallel runtime tree.

Guest A describes a column with a lazily bound status line and Complete/Reopen button. Guest B describes a row with separate badge/label and Finish/Reopen button. Replacing A with B changes composition without rebuilding either host. An empty label disables the button. Its native role is Button with computed text as accessible name, with no wrapper focus stop. Native Windows observation is recorded in [EX2c](../../docs/planning/finished/ex2-native-components/EX2c-Native-Integration.md).

### Event transaction

`Engine::click` on an owned interactive source captures a request without a state write or new subscription. The host takes it once, invokes the selected immutable `Prepared` guest with only the captured boolean, and supplies its result to `complete_component_event`. The engine alone writes the host-mapped boolean. One event can be pending per engine, with no backlog. Guest failure preserves state; matched failures/conflicts consume the request. Mismatched/duplicate/old-document completions cannot consume newer work.

Opaque document identity plus a generational instance/source and request serial guard results. Removal/replacement/cancellation invalidates old requests. The source must currently be visible/enabled at activation and completion; transient visibility/enabled changes are not a separate revision guard. Any actual intervening output mutation, including A-B-A, rejects a result. Equal output writes, label edits and unrelated writes remain compatible. An equal accepted result is a no-op. Changed accepted values use normal subscriptions and persistence revisions. Reset waits for pending events.

The synchronous standalone host has no worker queue. The native browser instead owns one occupied worker slot, retained after cancellation until its matching completion arrives. Each host dispatches to the instance's bound module; no document can choose a module path or authorize itself. `@0.2.0` remains experimental; EX2a's original `@0.1.0` record is historical evidence.

## Reproduce on Windows

Prerequisites: the existing Rust 1.99.0 Windows GNU environment, the `wasm32-unknown-unknown` target, and the dependencies pinned by the two experiment lockfiles. Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0 match the EX1 selections. A first-time dependency/target installation needs network access; the recorded run reused the installed target and cached packages.

From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex2\verify.ps1 -Offline
```

Omit `-Offline` when dependencies must be fetched. The script builds the host, hashes it, copies only guest source/WIT/manifest/lockfile into a fresh isolated directory, builds guest A there, and builds guest B with the same interface. It encodes each ordinary core Wasm module without adapters or host services, runs the engine proof with both components, and checks that the host hash is unchanged. Generated artifacts remain under the ignored `target/` directory; no service or GUI is started.

Expected results:

- A prints `initial="Open: Review Complete task"` and `updated="Completed Reopen task"`.
- B prints `initial="In progress Review Finish task"` and `updated="Finished Revised Reopen task"`.
- Both print `event current=false requested=true` and `event current=true requested=false`, with updated task status/button wording.
- Both print `imports=0`, the checked interface, property/identity/cleanup success, `PASS host-owned completion events` and fresh-store repetition success.
- The script ends with `PASS isolated guest A/B replacement host_sha256=...`.

After that build, individual runs are:

```powershell
.\target\debug\json-browser-ex2-host.exe prove target/ex2-components/default.wasm
.\target\debug\json-browser-ex2-host.exe prove target/ex2-components/variant-b.wasm
```

### Separate checks

Run the ordinary workspace checks from [AI guidance](../../docs/ai/README.md). The excluded experiment also requires:

```powershell
cargo fmt --manifest-path experiments/ex2/host/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex2/host/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex2/host/Cargo.toml --target-dir target
cargo build --offline --locked --manifest-path experiments/ex2/host/Cargo.toml --target-dir target
cargo fmt --manifest-path experiments/ex2/guest/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex2/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex2-guest --all-features -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex2/guest/Cargo.toml --target-dir target/ex2-guest --all-features
```

The driver provides release Wasm guest A/B builds and real completion-request execution. Guest native unit-test execution contains zero tests; twelve standalone host regressions, engine/browser regressions and actual compiled A/B runs provide behavioral evidence.

## Native browser

After the driver creates both components, from the repository root:

```powershell
cargo build --offline --locked -p json-browser --features ex2
& .\target\debug\json-browser.exe --ex2-local examples/task-status-ex2.json target/ex2-components/default.wasm component-slot taskLabel taskDone
```

The explicit grant selects one local document/module, named container and two existing scalar keys. The browser preflights in the background and retains an immutable compiled/byte/description snapshot. Failed candidates preserve live state and authorization. Same-source reload uses the snapshot with a fresh instance. Removal cancels pending work; reload can remount. Successful navigation away revokes the grant; Back cannot reauthorize. Close/restart with `variant-b.wasm` to compare independent composition on the same executable. JSON supplies no module-path or permission fields.

Run required workspace checks with both defaults and `--all-features`. The [EX2c manual checklist](../../docs/planning/finished/ex2-native-components/EX2c-Native-Integration.md) provides disposable-copy setup, concrete steps/expected results and performed status, including the explicit focused-removal fixture. Agent-observed Windows acceptance passed; user repetition is optional.

The later [EX7 package slice](../../docs/planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md) adds `--ex2-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY` to the browser. It uses the same guests, interface and host property/event mapping, with a strict [manifest and SHA-256 check](../../docs/LOCAL_MODULE_PACKAGES.md). Explicit reload can replace A/B packages in one browser session. Raw `--ex2-local` behavior above is unchanged.

## Limits

| Resource | Configured limit |
| --- | --- |
| Raw component read/compiler admission | 8 MiB; read at most limit + 1 |
| Guest work | 100,000 fuel across initialization, call and canonical post-return |
| Wasm stack | 64 KiB |
| Linear memory | 16 MiB per memory; at most 2 memories |
| Tables / elements / core instances | 2 tables, 4,096 elements per table, 8 instances |
| Accepted description | 16 KiB UTF-8, at most 64 nodes, node depth at most 8 (root depth 1) |

Canonical string lifting allocates before the description-byte check. JSON parsing/source preparation also allocates before runtime insertion. These are acceptance/guest limits, not a whole-process memory bound. Compiler allocations/time and filesystem latency are unbounded by fuel. The native event worker also applies a one-second deadline and explicit cancellation through scheduled 10 ms epochs; these are not hard real-time guarantees. Preflight/description remains on the serialized loader with finite guest fuel.

The [EX2a record](../../docs/planning/finished/ex2-native-components/EX2a-Composition-Feasibility.md), [EX2b events](../../docs/planning/finished/ex2-native-components/EX2b-Interactive-Events.md) and [EX2c native acceptance](../../docs/planning/finished/ex2-native-components/EX2c-Native-Integration.md) separate dated evidence. The checkpoint does not establish sustained native responsiveness during deliberately long guest execution, rendering performance, other platforms/readers, distribution/hardening, stable SDK compatibility, live hot swapping, services or custom drawing. The completed standalone [EX3 service proof](../ex3/README.md) and opt-in [EX4 custom drawing proof](../ex4/README.md) have their own boundaries; current project status is in the [planning index](../../docs/planning/README.md).
