# EX1a independent module feasibility

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Decision:** Proceed to the bounded EX1b integration defined in the [main plan](../../JSON-Browser-Main-Plan-and-Roadmap.md). Independent component execution works in the existing Windows GNU environment. No browser rewrite, new application representation or general plugin framework is needed for the next proof.

EX1a delivers a [standalone host, guest and verification driver](../../../../experiments/ex1/README.md). It does not add executable actions to JSON documents. Protocol, engine and browser source, root Cargo manifests/lockfile and normal browser dependencies remain unchanged. EX1b is next and has not started.

## Delivered boundary

The guest exports `json-browser:ex1/calculation@0.1.0` with `summarize(total: u32, completed: u32) -> result<string, calculation-error>`. The sole error case is `invalid-counts`. Host inspection reported zero imports and the two interface members `calculation-error` and `summarize` for every generated component.

Guest A returns a task summary. Guest B prefixes it with `Summary B: `. The same host executable ran both, with its SHA-256 checked before and after all driver probes. The guest built separately from copies of only its source, WIT, manifest and lockfile; the resulting component was byte-identical to A and ran against that host. There are no private browser-crate dependencies.

The host compiles ordinary component Wasm through the safe compilation API. It rejects imports and incompatible signatures before instantiation, provides no WASI or other host functions, and reuses compiled code with a fresh store and instance for each call. A single fuel budget covers initialization, invocation and the pinned binding API's automatic canonical post-return handling. A failed post-return discards the otherwise successful result.

## Environment and reproduction

| Item | Observed value |
| --- | --- |
| Platform | Windows, `x86_64-pc-windows-gnu`; processor identifier `AMD64 Family 25 Model 97 Stepping 2, AuthenticAMD`, 24 logical processors |
| Rust | `rustc 1.99.0 (b940084d7 2026-09-28)`, LLVM 23.1.1; Cargo 1.99.0 |
| Guest target | `wasm32-unknown-unknown`, release profile |
| Host runtime | Wasmtime 49.0.3, debug host profile |
| Bindings/component encoder | wit-bindgen 0.63.0 / wit-component 0.262.0 |
| Dependency isolation | Two standalone workspaces and lockfiles; host lockfile has 129 package entries, guest has 33, including their roots and target-specific entries |

The existing repository-local Rust environment was reused. Only its Wasm target was added; no system-wide toolchain migration was performed. Runtime/binding versions are exact manifest pins, and commands use `--locked`.

From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
rustc -vV
rustup target add wasm32-unknown-unknown
.\experiments\ex1\verify.ps1
```

The [experiment README](../../../../experiments/ex1/README.md) lists separate formatting, Clippy, test and build commands. Lint each guest feature individually when changing fixtures. The verification driver builds/encodes/inspects all variants and asserts their outputs and exit statuses. It is not a substitute for the host unit tests that exercise initialization, cleanup and same-process recovery.

The independent build used a newly populated `target/ex1-isolated-guest` containing only the four guest inputs listed above, a fresh `target/ex1-isolated-build` artifact directory, and the following commands. Cargo dependencies were already cached:

```powershell
cargo build --offline --locked --manifest-path target/ex1-isolated-guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex1-isolated-build --release
target\ex1-host\debug\json-browser-ex1-host.exe encode target/ex1-isolated-build/wasm32-unknown-unknown/release/ex1_summary_guest.wasm target/ex1-components/isolated-default.wasm
target\ex1-host\debug\json-browser-ex1-host.exe inspect target/ex1-components/isolated-default.wasm
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex1-components/isolated-default.wasm 2 1
```

## Observed behavior

| Case | Result |
| --- | --- |
| A: `2, 1`; 100 calls | `50% complete; 1 task remaining.` on every fresh store |
| A: `0, 0` | `No tasks yet.` |
| A: `3, 1` | `33% complete; 2 tasks remaining.`; integer floor |
| A: maximum `u32`, both inputs | `100% complete; 0 tasks remaining.`; no percentage overflow |
| A: `1, 2` | Typed `invalid-counts` error; no success output |
| B: `2, 1` | `Summary B: 50% complete; 1 task remaining.` with unchanged host |
| Missing/wrong interface or forbidden import | Rejected before instantiation; wrong-signature fixture also has nonterminating initialization to establish validation order |
| Malformed/oversized component | Rejected |
| Guest trap | Wasm `unreachable` trap reported |
| Infinite exported work | Fuel exhaustion reported |
| Infinite initialization | Fuel exhaustion reported by host test |
| Memory growth above limit | Growth trapped; real guest attempted 34,668,544 total bytes |
| 2,048-byte output | Rejected against 1,024-byte policy |
| Recursion | `call stack exhausted`, distinct from fuel exhaustion |
| Infinite/trapping post-return | Fuel/trap failure; otherwise valid result discarded |
| Recovery | Same-engine host tests successfully execute a precompiled good component in a fresh store after initialization, call, memory-growth and post-return failures; a separate case reuses the same prepared component after a trap |

The driver launches a separate CLI process per case. Its final good call establishes binary reuse after the probes; the eight host tests supply the stronger same-process recovery evidence. An additional 1,000-call CLI run returned the same result throughout. These observations do not establish absence of leaks over long sessions.

## Final resource policy

| Resource | Bound |
| --- | --- |
| Input component/core read | 8 MiB, read at most limit plus one byte before rejecting |
| Guest linear memory | 16 MiB per memory, at most two memories |
| Tables | At most two, at most 4,096 elements each |
| Core instances | At most eight per store |
| Wasm stack | 64 KiB |
| Fuel | 100,000 units per fresh invocation, set before instantiation |
| Accepted success string | 1,024 UTF-8 bytes |
| CLI repetitions | 1–1,000 |

The stack was reduced from the initial 512 KiB candidate because the recursion fixture exhausted fuel before reaching it. At 64 KiB the same fixture reaches the stack trap and all normal cases continue passing. These are selected calculation-experiment limits, not general-purpose component defaults.

The success-string limit is checked after canonical ABI lifting has allocated the host string. It is not a 1 KiB host-allocation guarantee. Guest memory/fuel limits do not bound compilation time, compiler allocations, executable code, virtual address reservations or all process memory. CLI error output is truncated to 2,048 characters after formatting; that does not bound formatting allocations. `inspect` prints developer metadata including complete export/import names.

## Cost observations

These are single-machine development observations using a debug host and release guest, not production benchmarks or a release-size comparison. No persistent compilation cache is configured. Each CLI process compiles its component anew.

| Measurement | Observed value |
| --- | --- |
| A component | 26,958 bytes |
| B component | 27,157 bytes |
| Debug host executable | 308,895,684 bytes, including debug information |
| Isolated guest build, fresh artifacts/cached dependencies | Cargo reported 12.89 seconds |
| Final incremental host build | Cargo reported 3.62 seconds; not a cold dependency build |
| Final incremental guest variant builds | Cargo reported 0.25–0.28 seconds each |
| A first-process engine creation/compile/preflight | 306.742 ms in the 100-call run |
| A first fresh-store call | 0.341 ms, 6,050 fuel units |
| A subsequent 99 calls | Mean 0.080 ms each |
| Separate 1,000-call run | 308.171 ms compile/preflight; 0.228 ms first call; 0.077 ms mean for the remaining 999 |
| Process-memory sample during the 1,000-call run | 25 samples requested at 10 ms intervals: maximum observed working set 24,002,560 bytes; private memory 7,233,536 bytes |

The compile measurement includes engine creation, component compilation and preflight, but excludes input-file reading. Call timing includes fresh store/instance creation, guest execution, typed lifting and canonical post-return; it excludes store destruction. Memory samples can miss peaks, include the compiler and host, and are not guest-only or leak measurements. A reliable cold host-dependency build duration and release-host size were not captured. Existing browser binaries do not gain Wasmtime from this experiment.

SHA-256 values from the final run:

```text
host executable:
883FFC5BD4C0F3C0D9609C5EC145EF8924BEBD8E1189661D3F5A84D112F99D1C
A component (also the isolated-source component):
904498ABB64CF56B7293AB5EF8CB6475445E16703CDD7A5F526D83AF1CD569AB
B component:
87C9565A64819B2A6ACA94AD8699FFB5B50D59FCDC562CCAD3FBBA3D92EBA6A1
isolated-source core Wasm:
D5B6F4CC24AC5201BAF1BB2259819A0EB9825720D427D7F3CB6A6173DAA0751C
```

Hashes identify these artifacts; identical builds on other machines are not promised. Generated binaries and transient logs stay in ignored output directories; the source, locked dependencies, driver and this evidence record are the durable deliverables.

## Verification and limits

- Repository formatting, Clippy with warnings denied, all 87 workspace tests (16 protocol, 25 engine, 46 browser) and workspace build passed.
- Host formatting, Clippy with warnings denied, build and all eight tests passed.
- Guest formatting, Wasm Clippy with warnings denied and release builds passed for A, B and all five fault features; both native calculation tests passed.
- The complete component driver, isolated guest execution and 1,000-call observation passed. The normal workspace dependency tree contains no Wasmtime, wit-bindgen or wit-component packages.
- Markdown, local links and whitespace checks passed for the new/updated deliverables.

The first workspace test run stalled on two existing HTTPS loopback tests under network restriction. It was stopped and repeated with local network access; all 87 tests passed. This was an environment limitation, not a source failure.

All new execution evidence is headless. No native GUI behavior changed or was newly observed. Handwritten Rust denies unsafe code; generated canonical ABI bindings have explicit narrow allowances. No handwritten native ABI, unsafe precompiled-artifact deserialization, host services or browser permission bypass was introduced.

## Proceed decision and remaining work

The experiment proves enough to retain Wasmtime components for EX1b. Its compilation cost reinforces the need to compile away from the UI thread and reuse immutable compiled modules. Exact function-type prevalidation required an explicit check: the generated pre-instantiation wrapper alone deferred part of the nested signature check until instantiation. Retain that validation order during integration.

EX1b must still deliver the explicit local grant, module snapshot, committed document generation, request/completion identity, input/output conflict rules, one bounded worker with interruption, last-calculated task-summary presentation and observed native responsiveness. Its implementation batches and acceptance are specified in the [main plan](../../JSON-Browser-Main-Plan-and-Roadmap.md#ex1b-integration-contract). The harness's synchronous CLI is not that integration.

Arbitrary remote execution, untrusted distribution, cross-language interoperability, extension UI/services/drawing and a public SDK remain outside this completed stage. Stop here at the planned evidence checkpoint; begin EX1b as the next bounded implementation stage.
