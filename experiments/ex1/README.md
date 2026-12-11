# EX1a independent module experiment

This opt-in, headless feasibility experiment supports the [main roadmap](../../docs/planning/JSON-Browser-Main-Plan-and-Roadmap.md). It does not add extension actions or executable documents to the browser. The host and guest each declare a separate Cargo workspace; ordinary repository `cargo ... --workspace` commands do not compile them.

The [guest](guest/README.md) exports the [WIT calculation interface](guest/wit/summary.wit) without host imports. It accepts two `u32` values and returns a summary or typed error. The host compiles ordinary component Wasm, checks the interface before instantiation, then uses a fresh limited store for each call. No filesystem/network/WASI functions are provided to the guest.

## Reproduce on Windows

The tested environment is Rust 1.99.0, host `x86_64-pc-windows-gnu`, guest `wasm32-unknown-unknown`, Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0. Use this Rust release to reproduce the recorded result; manifests pin the runtime/binding packages and lockfiles pin transitive dependencies. No system-wide toolchain migration is required.

From the repository root, enable the existing local environment when applicable:

```powershell
. .\scripts\use-local-rust.ps1
rustc -vV
rustup target add wasm32-unknown-unknown
.\experiments\ex1\verify.ps1
```

The target installation and an empty Cargo cache require network access. Verification builds the debug host and release guest variants, encodes each core module into a component, inspects their contracts/imports, exercises normal and fault cases, and checks that the host executable hash does not change across guest replacements. Results live under the ignored root `target/` directory.

The two guest versions can run after restarting the same host executable. Live hot replacement and browser integration are outside EX1a. EX1b B2–B4 reuse this host's runtime library behind the browser's optional `ex1` feature for local authorization, component preflight and a bounded calculation worker. See the [browser instructions](../../README.md#opt-in-ex1-local-module-preflight) and [worker manual checklist](../../docs/planning/finished/ex1-local-calculations/EX1b-B3-Calculation-Worker.md#manual-tests). The [B4 task-manager variant/manual checklist](../../docs/planning/finished/ex1-local-calculations/EX1b-B4-Task-Manager-and-Diagnostics.md#manual-tests) demonstrates explicit last-successful-calculation snapshots using the same components. The [B5 checkpoint and native acceptance fixture](../../docs/planning/finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) retain EX1 as a local opt-in proof; its test-only worker pause has no production setting. The standalone CLI and its checks remain independently runnable; its original fuel-based engine does not require epoch driving.

Individual commands after building:

```powershell
target\ex1-host\debug\json-browser-ex1-host.exe inspect target/ex1-components/default.wasm
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex1-components/default.wasm 2 1 100
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex1-components/variant-b.wasm 2 1
```

`encode CORE.wasm COMPONENT.wasm` wraps a core module containing WIT metadata without adding adapters or host services. `run` accepts an optional repetition count from 1 to 1,000; each invocation gets fresh guest state while reusing compiled code.

## Separate checks

Run the ordinary repository checks as documented in the root README. The excluded experiments have explicit checks:

```powershell
cargo fmt --manifest-path experiments/ex1/host/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path experiments/ex1/host/Cargo.toml --all-targets --target-dir target/ex1-host -- -D warnings
cargo test --locked --manifest-path experiments/ex1/host/Cargo.toml --target-dir target/ex1-host
cargo build --locked --manifest-path experiments/ex1/host/Cargo.toml --target-dir target/ex1-host

cargo fmt --manifest-path experiments/ex1/guest/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path experiments/ex1/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex1-guest -- -D warnings
cargo test --locked --manifest-path experiments/ex1/guest/Cargo.toml --target-dir target/ex1-guest
```

Build and lint each guest feature separately when modifying a fixture. The native guest tests check pure calculation behavior; they do not execute Wasm. The host tests use small components to cover initialization and canonical result-cleanup failure, which ordinary Rust guest exports cannot conveniently customize.

For independent-build evidence, copy only `guest/Cargo.toml`, `guest/Cargo.lock`, `guest/src` and `guest/wit` to a new directory and build that manifest for `wasm32-unknown-unknown`. Its dependencies contain no path back to the browser. The host shares the checked-in WIT for convenience, not private guest implementation code.

## Limits and scope

The host rejects component files larger than 8 MiB using a bounded read, forbids host imports and requires the exact experimental interface. It sets 16 MiB per memory, two memories, two tables, 4,096 elements per table, eight core instances, a 64 KiB Wasm stack and 100,000 fuel units per invocation. Denied memory/table growth traps. The fuel budget is installed before initialization and remains in force through the selected API's automatic post-return handling.

The 1,024-byte result check runs after typed lifting has allocated the host string. It limits accepted output, not that allocation to 1 KiB. Compiler memory, virtual address reservations, code and ordinary host allocations are outside the guest memory limits. The CLI is synchronous and headless; native UI scheduling, epoch/deadline cancellation, grants and document generations belong to EX1b.

Handwritten Rust denies unsafe code. Generated binding modules have narrowly scoped allowances because canonical ABI glue uses unsafe operations. No handwritten unsafe ABI or compiled-native-artifact deserialization is used.

This is an explicitly selected local experiment. It does not establish safe arbitrary internet-module execution, cross-language portability, browser reactivity or native GUI integration. The [EX1a evidence record](../../docs/planning/finished/ex1-local-calculations/EX1a-Independent-Module-Feasibility.md) records the observed results and checkpoint.
