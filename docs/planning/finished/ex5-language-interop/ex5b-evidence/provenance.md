# EX5b author provenance

Date: 20 October 2026. Author: a fresh independent implementation agent assigned by the coordinating agent for the user-selected EX5b reproduction.

## Automatically supplied context and independence caveat

The initial system/developer context automatically supplied a project memory summary, workspace instructions, the JSON Browser AGENTS.md text, available-tool descriptions and general user preferences. The summary included high-level JSON Browser architecture/incremental identity and roadmap context. This context could not be removed by the author. Technical memory disabling cannot be verified and is not claimed. No memory search or memory-file read was performed, and no supplied memory information was used to implement or verify the calculation contract. No reference calculation source, host source, reference verifier or private browser/engine source was read or copied. No parent conversation history was requested or consulted. The implementation was authored from HANDOFF.md, the supplied WIT and the generated header.

The coordinating assignment supplied the absolute compiler, generator, host, fixture and workspace paths and the expected host hash. It required this bounded run and provenance disclosure. No other agent or chat was contacted, no implementation advice was requested, and no external documentation was retrieved. Tool-generated C bindings provide the ABI and owned string helper. The calculation logic and scripts were written by this agent. The four preexisting fault components are maintainer fixtures, not independent author work.

This is evidence for an independent-agent reproduction with the automatic-context caveat above. It is not a human developer usability study or a claim of a context-free model.

## File access record

All paths below are relative to `C:\projects\json-browser\target\ex5b-author` unless absolute. No repository listings or searches were performed.

Explicit text reads:

- `HANDOFF.md` and `wit/summary.wit`, first and together before authoring.
- `generated/task_summary.h`, after running the permitted generator.
- `output/verify-transcript.txt`, to inspect all actual diagnostics and recovery results.
- `output/build-transcript.txt`, to inspect recorded versions, commands, exits and contract inspection.
- `output/verification-results.json`, to extract the recorded source and component hashes.

Own files consumed by the interpreter, compiler, generator, encoder or runner:

- `build.ps1`, `verify.ps1`, `summary-a.c`, `summary-b.c`, `author-summary.h` and `wit/summary.wit`.
- `generated/task_summary.h`, `generated/task_summary.c`, `generated/task_summary_component_type.o`.
- `output/a.core.wasm`, `output/b.core.wasm`, `output/a.wasm`, `output/b.wasm`.

Hash-only reads by Get-FileHash:

- The frozen host executable below, the two output components, three author C/header files, `build.ps1`, `verify.ps1`, and `wit/summary.wit`.

Declared external executable/data access:

- `C:\projects\json-browser\.tools\ex5\wasi-sdk-34.0-x86_64-windows\bin\clang.exe`: executed for version/build; the compiler implicitly consumes its own configuration, headers, libraries and linker under the declared SDK. Their contents were not opened by the agent. The reported configuration is `bin/clang.cfg`.
- `C:\projects\json-browser\.tools\ex5\wit-bindgen\wit-bindgen-0.63.0-x86_64-windows\wit-bindgen.exe`: executed for version/generation.
- `C:\projects\json-browser\target\ex1-host\debug\json-browser-ex1-host.exe`: executed only for encode, inspect and run, plus hash reads; never modified or rebuilt.
- `C:\projects\json-browser\target\ex5-components\fixture-trap.wasm`, `fixture-loop.wasm`, `fixture-memory.wasm`, `fixture-oversized.wasm`: read only by the frozen host during execution. No fixture source or binary inspection.

Written but not executed: `reproduce.ps1`. Written records: this provenance file and `acceptance.md`. Generated evidence: the build and verify transcripts, generation/build result JSON and verification result JSON. File-writing tool patches are author outputs; no additional source material was read to create them.

## Questions, issues and assistance

No questions were needed; no setup, compiler or acceptance failures occurred. The supplied handoff was sufficient. The handoff asks for a repository revision, but obtaining it would require prohibited repository access/execution, so it was not independently obtained. The frozen host SHA256 is the executable identity used in this run. The parent may separately associate its repository revision without attributing that read to this author.

No handoff relative links were followed. No planning documents were read or edited. No host limits were changed. No native GUI, same-process fault recovery, live replacement, public ABI conformance or human usability claim is made.
