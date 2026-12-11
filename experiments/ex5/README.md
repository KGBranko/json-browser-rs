# EX5a C guest interoperability

This local headless slice implements the existing [EX1 WIT](guest/wit/summary.wit) in C. The existing Rust EX1 host, browser, interface and authorization rules are unchanged. Generated bindings own canonical ABI lowering and post-return cleanup; the C implementation returns allocated UTF-8 strings and uses 64-bit percentage arithmetic. No handwritten ABI is used.

The C compiler comes from [WASI SDK 34](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-34); bindings come from [wit-bindgen 0.63.0](https://github.com/bytecodealliance/wit-bindgen/releases/tag/v0.63.0). Compilation targets `wasm32-wasip1` as a reactor, but the linked module requires **zero host imports**. No WASI adapters/services are provided. Only allocator/string routines needed by the generated bindings are linked; decimal formatting does not use I/O. Archive SHA256 values are pinned in [setup-tools.ps1](setup-tools.ps1). The tested Windows x64 tools stay in ignored `.tools/ex5`; no global installation or ordinary browser dependency is added.

## Reproduce

From the repository root in PowerShell, with the existing Rust environment and EX1 locked dependencies cached:

```powershell
. .\scripts\use-local-rust.ps1
# First use only; network access and approximately 2 GiB disk space required.
.\experiments\ex5\setup-tools.ps1
rustup target add wasm32-unknown-unknown
.\experiments\ex5\verify.ps1
```

If the Rust dependencies are not cached, first follow the [EX1 setup](../ex1/README.md). EX5 verification uses offline locked Cargo builds. Custom tool locations can be supplied with `-WasiSdk C:\path\wasi-sdk -WitBindgen C:\path\wit-bindgen.exe`. The SDK directory should be the pinned 34.0 x64 Windows release; the build script checks the binding generator version. Download verification runs before extraction, including when reusing cached archives. A mismatched or incomplete archive must be removed before retrying setup.

The verifier builds the existing host once, hashes it, then executes reference Rust and C guests on that same executable. It checks:

- Exact output parity for empty, singular/plural, fractional and maximum counts, plus typed errors for invalid ordinary/empty counts.
- C replacement wording, 100 fresh-store invocations, and preflight rejection of any unexpected host imports.
- C trap, fuel exhaustion, denied memory growth and oversized output; a valid C invocation after each probe.
- An isolated copy containing only `guest/` sources, WIT and build script, built against explicitly supplied tools without private repository dependencies.
- An unchanged host executable hash across all substitutions.

Each CLI fault/recovery pair uses separate processes of the same executable. The 100-call check reuses one compiled component inside one process with fresh stores; it is not a process-level leak proof. Existing EX1 host tests separately cover same-process failure/recovery. C-specific initialization, post-return fault injection and stack probes are outside this slice; EX1 already records the host's broader fault matrix.

Outputs are ignored under `target/ex5-components` and `target/ex5-isolated/<unique-run>/`. Bindings are generated there on every build, not checked in. `guest/build.ps1` is independently runnable with explicit `-WasiSdk`, `-WitBindgen` and `-OutputDirectory` parameters. It compiles all six C variants with `-Wall -Wextra -Werror`.

## Optional CLI repeat

These are already automated and were performed by the agent. No native GUI checks are needed for this headless change. After setup and verification above:

```powershell
target\ex1-host\debug\json-browser-ex1-host.exe inspect target/ex5-components/default.wasm
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex5-components/default.wasm 3 1
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex5-components/variant-b.wasm 3 1
target\ex1-host\debug\json-browser-ex1-host.exe run target/ex5-components/default.wasm 1 2
```

Expect `imports=0` and a validated contract; then `33% complete; 2 tasks remaining.`; then the same summary prefixed `Summary C-B: `; finally exit 1 with `invalid-counts`. Rerunning is optional.

## Remaining interoperability gate

**EX5b independent-agent reproduction is accepted within scope.** A fresh-context agent wrote its own A/B guests from the [handoff](EX5b-Author-Handoff.md), WIT and generated header. Its 26 cases and the reviewer rebuild/repeat passed on one unchanged host. [Evidence and provenance](../../docs/planning/finished/ex5-language-interop/EX5b-Acceptance.md) disclose automatically supplied project context and the instruction-based source-access restriction; human developer usability remains unverified/deferred. [Retained source and optional repeat](independent-guest/README.md) reproduce the author run. The original `verify.ps1` still builds reference guests; it does not test the independent implementation.

EX5a establishes one C interface on the current Windows host, not portability of EX2/EX3/EX4, a public ABI/SDK or safe untrusted distribution. Compilation/whole-process memory and post-lift host allocation retain the [EX1 limits](../ex1/README.md#limits-and-scope). Native C-guest integration, other platforms, human developer usability, distribution, package integrity and permission/update design remain separate work. See the [evidence record](../../docs/planning/finished/ex5-language-interop/EX5a-C-Guest.md).
