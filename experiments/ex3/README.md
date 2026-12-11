# EX3 independently replaceable services

This excluded headless experiment implements the [EX3 service proof](../../docs/planning/finished/ex3-replaceable-services/EX3-Replaceable-Services.md). A separately compiled consumer imports one versioned service from a separately loaded provider. Explicit reload switches compatible providers in the same host process without rebuilding the consumer or host. Browser, protocol and engine behavior are unchanged.

## Contract and authority

Both guests use WIT package `json-browser:ex3@0.1.0`. The [consumer contract](consumer/wit/services.wit) imports exactly `task-service.summarize(total:u32, completed:u32) -> result<string>` and exports `client.render` with the same signature. The [provider contract](provider/wit/services.wit) exports that task service plus an unrelated `provider-admin.marker` interface. Invalid counts return the typed unit error. Consumer code adds `Consumer: ` to successful provider text; the host adapter implements no summary logic.

The trusted CLI selects both local files. The host checks exact interface names/versions and signatures before guest initialization. Provider imports are forbidden, so it receives no WASI, filesystem, network or application-state access. The consumer may import only the single task-service function; importing the provider's administrative interface or any other capability is rejected. The marker is a synthetic extra export, not an actual privileged host operation. This proves limited interface delegation with zero provider host privileges, not a general permission/delegation system.

Wasmtime's typed host adapter forwards the two scalars to the selected immutable provider module in a separate fresh store. Its bounded string/typed error returns to the consumer. Only that function is installed in the consumer linker. No provider handles or unrelated exports are exposed. This is host-brokered component execution; no offline composed binary, resolver, registry or shared persistent store is introduced. See the pinned [Wasmtime linker API](https://docs.rs/wasmtime/49.0.3/wasmtime/component/struct.LinkerInstance.html).

Provider reload compiles/checks a complete candidate before replacing selection. Failed preflight preserves the current module. A runtime trap after a successful selection is a call failure; it does not automatically roll back to an older provider. Each invocation has fresh stores and permits recovery. Calls are synchronous, with no concurrent requests or browser worker integration.

## Reproduce on Windows

Prerequisites: the repository's installed GNU Rust environment, `wasm32-unknown-unknown` target and cached dependencies. Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0 retain the existing experimental versions. Each package owns its lockfile. From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex3\verify.ps1 -Offline
```

Omit `-Offline` if dependencies need fetching. The driver copies only public source/WIT/manifests/lockfiles into fresh isolated consumer/provider directories, builds real release guests, encodes ordinary components and inspects their actual import/export names. Generated files remain under ignored `target/`; no GUI or server is started.

Expected output includes:

```text
imports=["json-browser:ex3/task-service@0.1.0"] exports=["json-browser:ex3/client@0.1.0"]
imports=[] exports=["json-browser:ex3/task-service@0.1.0", "json-browser:ex3/provider-admin@0.1.0"]
reload="Consumer: 2 remaining (provider A)"
reload="Consumer: 1/3 completed; 2 left (provider B)"
PASS provider A/B reload, typed errors, explicit authority and failed-preflight preservation
PASS isolated service replacement host_sha256=... consumer_sha256=...
```

Export ordering may differ. The driver also proves delegated trap/fuel/oversized-result failures, consumer trap/call-quota failures and subsequent recovery. Provider A/B reload occurs within one process; each call still gets fresh stores. Host and base consumer file hashes must stay unchanged throughout the run.

After building, repeat the central proof without rebuilding either artifact:

```powershell
.\target\debug\json-browser-ex3-host.exe inspect target/ex3-components/consumer.wasm
.\target\debug\json-browser-ex3-host.exe inspect target/ex3-components/provider-a.wasm
.\target\debug\json-browser-ex3-host.exe prove target/ex3-components/consumer.wasm target/ex3-components/provider-a.wasm target/ex3-components/provider-b.wasm
```

### Explicit checks

Run ordinary workspace formatting/Clippy/tests/build from [AI guidance](../../docs/ai/README.md). The excluded packages additionally need:

```powershell
cargo fmt --manifest-path experiments/ex3/host/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target
cargo build --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target
foreach ($package in @('consumer', 'provider')) {
    cargo fmt --manifest-path "experiments/ex3/$package/Cargo.toml" --all -- --check
    cargo clippy --offline --locked --manifest-path "experiments/ex3/$package/Cargo.toml" --target wasm32-unknown-unknown --target-dir target/ex3-guests --all-targets --all-features -- -D warnings
    cargo test --offline --locked --manifest-path "experiments/ex3/$package/Cargo.toml" --target-dir target/ex3-guests --all-features
}
```

The driver supplies release guest builds and real cross-component behavior. Native consumer unit execution has zero cases; provider has one pure summary test. Neither substitutes for the actual Wasm driver.

## Resource boundary and limits

The standalone host also supports [signed local provider packages](../../docs/SIGNED_EX3_PROVIDERS.md) through a matching checker and synchronous reload session. It retains the contract, authority and execution limits above. Raw component commands remain available; signed sessions never fall back to raw loading.

| Resource | Bound |
| --- | --- |
| Each component file | 8 MiB; bounded read at limit + 1 |
| Each fresh guest store | 100,000 fuel across initialization, call and canonical cleanup |
| Delegation per consumer invocation | At most one service call, including initialization and cleanup; at most 200,000 combined guest fuel |
| Each store's Wasm stack | 64 KiB |
| Each store's linear memory | At most two memories, 16 MiB each |
| Each store's tables/core instances | Two tables, 4,096 elements each; eight instances |
| Accepted lifted strings | Provider 1,024 UTF-8 bytes before forwarding; consumer 2,048 bytes |

Store limits apply separately, with a consumer and provider store potentially live together. Repeated service calls cannot reset the delegated budget: the second call traps before creating another provider store. Wasmtime 49 includes canonical cleanup in `TypedFunc::call`. Host allocations during compilation/lifting precede string acceptance; these limits are not whole-process memory or compiler/filesystem wall-time guarantees. There is no epoch watchdog in this synchronous headless proof.

No manual tests are needed for this change: it introduces no native UI behavior and its stated outcome is exercised by automated host tests and the compiled guest driver. Repeating these CLI commands is optional. Browser service integration, retained provider state, asynchronous/concurrent services, other platforms/languages/authors, actual privileged providers, distribution/hardening and stable SDK compatibility remain unverified or outside scope. EX4 does not start automatically.
