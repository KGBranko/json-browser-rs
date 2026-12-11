# EX5b independent guest

The fresh-context author agent implemented `summary-a.c`, `summary-b.c`, `author-summary.h`, `build.ps1`, `verify.ps1` and `reproduce.ps1` from the handoff/WIT/generated header. This folder retains those files and unchanged WIT. The parent added this README and output ignore rule; author source/script bytes are unchanged.

The [acceptance record](../../../docs/planning/finished/ex5-language-interop/EX5b-Acceptance.md) links provenance, raw commands/results and hashes. The author disclosed automatically supplied high-level project context, no reference-source reads and no implementation help. This is independent-agent technical reproduction, not human usability or a guaranteed memory-free environment.

## Optional repeat

Setup: Windows x64, the [EX5 pinned tools/reference preparation](../README.md#reproduce), and unchanged recorded EX1 host. From the repository root:

```powershell
.\experiments\ex5\independent-guest\reproduce.ps1 `
    -Clang "$PWD/.tools/ex5/wasi-sdk-34.0-x86_64-windows/bin/clang.exe" `
    -Bindgen "$PWD/.tools/ex5/wit-bindgen/wit-bindgen-0.63.0-x86_64-windows/wit-bindgen.exe" `
    -HostExecutable "$PWD/target/ex1-host/debug/json-browser-ex1-host.exe" `
    -FixtureDirectory "$PWD/target/ex5-components" `
    -OutputDirectory "$PWD/target/ex5b-review"
```

The script accepts explicit `-Clang`, `-Bindgen`, `-HostExecutable`, `-FixtureDirectory`, `-OutputDirectory` and `-ExpectedHostHash` parameters for other locations. Defaults identify the recorded local setup and host hash. A different host build needs its provenance recorded before explicitly supplying its hash; do not substitute one during A/B acceptance. For a fresh transcript, choose a new ignored output directory rather than appending another run to an old one.

The wrapper generates bindings, compiles both variants with warnings denied, encodes/inspects them, then runs 16 edge/result/error cases, two 100-call cases and four reference fault/recovery pairs. Expect **26 passing cases**, zero imports, exact `Author A`/`Author B` profile summaries and an unchanged host hash. Intentional typed/fault failures count as passing only with the expected diagnostic and exit 1. Any mismatch throws; raw transcripts and structured JSON stay in the output folder. No repository implementation source or host rebuild is used.

Performed: original author build/verification and reviewer reproduction from this retained folder passed. Repeating is optional. No manual or native GUI checks are required for this headless slice. Fault components are existing EX5a fixtures; recovery is between separate CLI processes. Human usability and public distribution remain outside scope.
