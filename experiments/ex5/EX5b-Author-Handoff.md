# EX5b independent-author handoff

Prepared 20 October 2026. **The selected independent-agent run and reviewer repeat passed on 20 October 2026; human developer usability remains unverified/deferred.** The [completed acceptance record](../../docs/planning/finished/ex5-language-interop/EX5b-Acceptance.md) retains the results. The original assignment below is a reference for optional reproduction, not an open task.

## Assignment and boundary

Implement the [EX1 calculation WIT](guest/wit/summary.wit) in your own source directory, using the contract and instructions here. Produce two compatible components, A and B, whose summary wording differs. Both must run on the same unchanged EX1 host executable. This is a local Windows x64 headless exercise; browser integration and distribution are outside it.

The author must implement from these instructions without using the reference implementation. On 20 October 2026, Branko selected an independent-agent run to complete this technical reproduction without coordinating another developer. A fresh agent with no inherited conversation is eligible when its reads are limited to the handoff/WIT, generated bindings, declared tools and its own source/artifacts. Declare automatically supplied project context, prior exposure, copied material and assistance. Generated bindings and public tool documentation are allowed. Write the calculation implementation yourself without copying `experiments/ex1/guest/src/lib.rs` or `experiments/ex5/guest/summary.c`, or depending on private browser/engine/host implementation. Record questions and answers; if private implementation knowledge is needed, document and fix that gap before repeating the affected step. An isolated reference copy or an agent inheriting implementation context does not establish independent authorship. Label an accepted agent run as independent-agent reproduction; human developer usability remains unverified and is outside this selected closure boundary.

The C route below uses the tools already proven by EX5a. Another compiled language is acceptable if it emits this exact import-free component contract; record its own tool/build commands and dependencies. C is sufficient for this acceptance slice because EX5a already established the Rust/C language boundary.

## Contract and acceptance profile

Package `json-browser:ex1@0.1.0`, world `task-summary`, exports `json-browser:ex1/calculation@0.1.0`. Its `summarize(total: u32, completed: u32)` returns `result<string, calculation-error>`; the enum has exactly `invalid-counts`. Copy the supplied WIT without modifying it. The host rejects imports and incompatible signatures before initialization. It provides no filesystem, clock, console, network or WASI functions.

For this EX5b exercise use the following deterministic summary profile. The WIT itself does not prescribe summary wording; these rules make author acceptance reviewable without extending the public contract:

- If `completed > total`, return typed `invalid-counts`, including when total is zero. Do not return an error string as success or trap for validly typed invalid counts.
- Otherwise calculate the floor of `100 * completed / total`, with zero total defined as zero percent. Avoid overflow at `u32::MAX`; widen before multiplication. Remaining is `total - completed`.
- A returns `Author A: complete=P%; remaining=R.` and B returns `Author B: complete=P%; remaining=R.`, substituting decimal integers for P and R. No trailing newline.
- Return valid UTF-8. The normal result must fit the host's 1,024-byte accepted-output ceiling.

For C, `wit-bindgen c` generates `task_summary.h`, `task_summary.c` and `task_summary_component_type.o`. Implement the exported function declared in that header; the flattened boolean return indicates success/error. Use the generated error constant. The generated post-return frees nonempty success strings: return an owned allocation (the generated `task_summary_string_dup_n` helper can copy your formatted bytes), never a stack buffer or static literal directly. Keep ABI lowering and post-return in generated bindings. Avoid I/O-based formatting or logging that could introduce host imports.

The existing host limits remain: component input at most 8 MiB, 100,000 fuel across initialization/call/post-return, 16 MiB per memory, two memories/tables, 4,096 elements per table, eight core instances and 64 KiB Wasm stack. Each invocation uses a fresh store. Accepted-output checking happens after host string lifting; compiler/process memory and total compilation time are not bounded by those limits. This is selected development code, not a hostile-code distribution guarantee.

## Maintainer preparation

From the repository root, use the normal Rust installation or dot-source `scripts/use-local-rust.ps1` if that workspace-local installation exists. Rust 1.99.0, `wasm32-unknown-unknown`, cached EX1 Cargo dependencies, WASI SDK 34.0 Windows x64 and wit-bindgen 0.63.0 are the recorded setup. First-time Rust setup is in the [EX1 README](../ex1/README.md); the [EX5 README](README.md#reproduce) explains tool setup, downloads and checksum verification.

Run the existing verifier **before freezing the host** to prepare the host and reference fault fixtures. It builds Rust and C reference guests and must not be presented as testing the independent implementation:

```powershell
. .\scripts\use-local-rust.ps1 # Only when this local toolchain exists.
.\experiments\ex5\verify.ps1
if ($LASTEXITCODE -ne 0) { throw 'Reference preparation failed' }
```

If tools are absent, run `experiments/ex5/setup-tools.ps1` first. An empty Cargo cache needs the EX1 online setup; the verifier itself uses offline locked builds. Freeze this executable after successful preparation. Provide its absolute path and hash, WIT, this handoff and tool locations to the author; no private implementation files are needed.

## Author workspace and bindings

The following blocks share one PowerShell session. Start in the repository root. Replace the author directory with a fresh directory outside the repository; choose another name if it exists. Tool paths can point to the maintainer's installation on the same machine or your own identical pinned tools. The source folder must not reference repository implementation files.

```powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$ex5Repo = (Resolve-Path .).Path
$ex5Host = Join-Path $ex5Repo 'target/ex1-host/debug/json-browser-ex1-host.exe'
$ex5HostBefore = (Get-FileHash -LiteralPath $ex5Host -Algorithm SHA256).Hash
$ex5Sdk = Join-Path $ex5Repo '.tools/ex5/wasi-sdk-34.0-x86_64-windows'
$ex5Clang = Join-Path $ex5Sdk 'bin/clang.exe'
$ex5Bindgen = Join-Path $ex5Repo '.tools/ex5/wit-bindgen/wit-bindgen-0.63.0-x86_64-windows/wit-bindgen.exe'
$ex5Author = 'C:\work\ex5b-author'
if (Test-Path -LiteralPath $ex5Author) { throw 'Choose a new author directory' }
New-Item -ItemType Directory -Path "$ex5Author/wit", "$ex5Author/generated", "$ex5Author/output" -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $ex5Repo 'experiments/ex5/guest/wit/summary.wit') -Destination "$ex5Author/wit/summary.wit"
& $ex5Clang --version
if ($LASTEXITCODE -ne 0) { throw 'Compiler unavailable' }
& $ex5Bindgen --version
if ($LASTEXITCODE -ne 0) { throw 'Binding generator unavailable' }
& $ex5Bindgen c "$ex5Author/wit" --world task-summary --out-dir "$ex5Author/generated"
if ($LASTEXITCODE -ne 0) { throw 'Binding generation failed' }
```

Record compiler/generator versions, repository revision (`git rev-parse HEAD`), host hash and any setup problems. Independently write `summary-a.c` and `summary-b.c` in that directory. A shared helper written by you is fine; record every source file and include it in your build commands. The commands below assume each variant is a self-contained source file using the generated header.

## Build, encode and inspect

Run after both author source files exist. Retain a transcript of commands, outputs and exit codes. No host rebuild occurs in these steps:

```powershell
foreach ($ex5Variant in @('a', 'b')) {
    & $ex5Clang --target=wasm32-wasip1 -mexec-model=reactor -std=c11 -O2 -Wall -Wextra -Werror `
        -I "$ex5Author/generated" "$ex5Author/summary-$ex5Variant.c" `
        "$ex5Author/generated/task_summary.c" "$ex5Author/generated/task_summary_component_type.o" `
        -o "$ex5Author/output/$ex5Variant.core.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Compile failed: $ex5Variant" }
    & $ex5Host encode "$ex5Author/output/$ex5Variant.core.wasm" "$ex5Author/output/$ex5Variant.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Encode failed: $ex5Variant" }
    & $ex5Host inspect "$ex5Author/output/$ex5Variant.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Preflight failed: $ex5Variant" }
}
```

Expect `imports=0`, the versioned calculation export and `contract=task-summary@0.1.0 (validated without instantiation)`. Do not add adapters, host imports or relax host limits to make a candidate pass. Record failure as a finding and distinguish tooling/setup failure from guest or contract failure.

## Run A/B and edge cases

Run every row against **both** variants with `run COMPONENT TOTAL COMPLETED`. Successful results appear as `result="..."` followed by diagnostic metrics, exit 0. Use `Author B` instead of `Author A` for B. Error rows must exit 1 and include `invalid-counts`.

| Total | Completed | A expected result |
| --- | --- | --- |
| 0 | 0 | `Author A: complete=0%; remaining=0.` |
| 2 | 1 | `Author A: complete=50%; remaining=1.` |
| 3 | 1 | `Author A: complete=33%; remaining=2.` |
| 4294967295 | 0 | `Author A: complete=0%; remaining=4294967295.` |
| 4294967295 | 4294967294 | `Author A: complete=99%; remaining=1.` |
| 4294967295 | 4294967295 | `Author A: complete=100%; remaining=0.` |
| 1 | 2 | Typed `invalid-counts` |
| 0 | 1 | Typed `invalid-counts` |

Exact command examples (repeat with the table's other counts):

```powershell
& $ex5Host run "$ex5Author/output/a.wasm" 3 1
$LASTEXITCODE # Expected 0 and the A summary above.
& $ex5Host run "$ex5Author/output/b.wasm" 3 1
$LASTEXITCODE # Expected 0 and the B summary above.
& $ex5Host run "$ex5Author/output/a.wasm" 1 2
$LASTEXITCODE # Expected 1 with invalid-counts; this error is intentional.
& $ex5Host run "$ex5Author/output/a.wasm" 2 1 100
$LASTEXITCODE # Expected 0, stable A result and calls=100.
& $ex5Host run "$ex5Author/output/b.wasm" 2 1 100
$LASTEXITCODE # Expected 0, stable B result and calls=100.
```

A/B uses separate CLI processes of the same executable; it does not prove live replacement. Within each 100-call process, the host reuses compiled code with a fresh store per invocation. Do not run `verify.ps1` with your paths expecting it to test them: it always builds the reference guests.

## Host limit regression and final hashes

Maintainer or author: use the **existing reference fixtures**, already prepared before the host was frozen. These are host-limit regression evidence, not independently authored fault guests. For each command below expect exit 1; record it immediately. Expected diagnostics are respectively `unreachable`/trap, `fuel`, memory-growth failure and `output exceeds 1024`.

```powershell
foreach ($ex5Fault in @('fixture-trap', 'fixture-loop', 'fixture-memory', 'fixture-oversized')) {
    & $ex5Host run (Join-Path $ex5Repo "target/ex5-components/$ex5Fault.wasm") 2 1
    $LASTEXITCODE # Expected 1; record diagnostic and actual exit for this fixture.
    & $ex5Host run "$ex5Author/output/a.wasm" 2 1
    if ($LASTEXITCODE -ne 0) { throw "Author A failed after $ex5Fault" }
}
$ex5HostAfter = (Get-FileHash -LiteralPath $ex5Host -Algorithm SHA256).Hash
if ($ex5HostAfter -ne $ex5HostBefore) { throw 'Host changed: repeat acceptance on one fixed executable' }
Get-FileHash -LiteralPath $ex5Host, "$ex5Author/output/a.wasm", "$ex5Author/output/b.wasm" -Algorithm SHA256
```

Compare the post-fault A result with `Author A: complete=50%; remaining=1.`. Each recovery call is a new CLI process, not same-process recovery. Keep source/build instructions, generated bindings or regeneration instructions, WIT, component hashes, transcript and assistance/issues record together. Submit their location and the completed [acceptance record](../../docs/planning/finished/ex5-language-interop/EX5b-Acceptance.md) to the maintainer; this document does not send anything automatically.

The selected independent-agent author execution and review steps above are **complete**; see the linked acceptance record for results and automatic-context caveats. Repeating this handoff is optional. Native GUI checks, same-process fault recovery, public ABI conformance, packages, updates and further interfaces are outside EX5b. Stop after the checklist's evidence review; any implementation change requires its own relevant checks before accepting the affected scenario.
