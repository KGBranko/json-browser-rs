# EX5b independent-agent reproduction record

20 October 2026. Technical executable acceptance passed on the supplied frozen host. Read `provenance.md` for the automatically supplied context caveat and complete access/assistance disclosure. Human developer usability remains unverified.

## Implementation and tools

`summary-a.c` and `summary-b.c` select the author label and include independently authored `author-summary.h`. The helper validates counts before arithmetic, widens multiplication to u64, uses decimal ASCII without I/O, and duplicates the finished bytes into an owned generated string. Generated bindings own ABI lowering and post-return. Both components are 52,400 bytes and import-free.

- WASI SDK: supplied Windows x64 SDK 34.0 location.
- Compiler: clang 23.1.0-rc3, LLVM revision `895aa2c896ada719451be2e3673c83da8ddf1141`, target `wasm32-unknown-wasip1`.
- Generator: wit-bindgen-cli 0.63.0, revision `29e039341`, date `2026-10-14`.
- Build: C11, O2, `-Wall -Wextra -Werror`, wasm32-wasip1 reactor; no warnings or build errors.
- Host version identity: SHA256 `688270E0EE1F65F28EE68C51904699A65EF35BF765B36397084C184BD019E9AE`, unchanged before/after generation, compilation and verification.
- Repository revision: not independently read; repository exploration was prohibited for this author.

## Observed checklist

| Check | Observed result |
| --- | --- |
| Both preflights | `imports=0`, `json-browser:ex1/calculation@0.1.0`, `contract=task-summary@0.1.0 (validated without instantiation)` |
| 0/0, both variants | Exact 0 percent / 0 remaining, exit 0 |
| 2/1, both variants | Exact 50 percent / 1 remaining, exit 0 |
| 3/1, both variants | Exact 33 percent / 2 remaining, exit 0 |
| u32::MAX / 0, both variants | Exact 0 percent / 4294967295 remaining, exit 0 |
| u32::MAX / (u32::MAX - 1), both variants | Exact 99 percent / 1 remaining, exit 0 |
| u32::MAX / u32::MAX, both variants | Exact 100 percent / 0 remaining, exit 0 |
| 1/2 and 0/1, both variants | Typed `invalid-counts` diagnostic with code 0, exit 1 |
| A 100 calls | Exact A result at 2/1, `calls=100`, exit 0 |
| B 100 calls | Exact B result at 2/1, `calls=100`, exit 0 |
| Reference trap then A | `unreachable`, exit 1; exact A 50 percent / 1 remaining, exit 0 |
| Reference loop then A | Fuel consumed, exit 1; exact A 50 percent / 1 remaining, exit 0 |
| Reference memory then A | Forced trap growing memory to 33685504 bytes, exit 1; exact A 50 percent / 1 remaining, exit 0 |
| Reference oversized then A | Output exceeds 1024-byte limit, exit 1; exact A 50 percent / 1 remaining, exit 0 |

`output/verification-results.json`: 26 CLI cases, 26 passed, 0 failed. These are 16 result/error cases, two 100-call cases, and four fault/recovery pairs. The two repeated cases add 200 guest calls. A/B and each recovery use separate CLI processes. Each invocation uses a fresh store, as described in the handoff.

## Components and evidence

| Component | SHA256 |
| --- | --- |
| `output/a.wasm` | `9218E62F5CF42544D2FBC987363BA9B2E17B8313E951B091F426BA846BE3F80F` |
| `output/b.wasm` | `0414CBAE18325F1B2359A47CD58206FCAB5C12AB1F5C5C11BABB88D2E6E633CB` |

Source/script/WIT hashes are in `output/verification-results.json`. Raw command argument records, unedited process output and immediate exit codes are retained in `output/build-transcript.txt` and `output/verify-transcript.txt`; structured command records are in `output/generation-results.json` and `output/build-results.json`. Build transcript arguments are JSON arrays; verification transcript arguments are individually JSON-quoted. These transcripts preserve arguments rather than serving as shell scripts.

## Manual reproduction handoff

Setup: Windows PowerShell with the three supplied executable paths and four prebuilt reference fault components. Keep the supplied WIT and author files together. No Cargo, source repository, host rebuild or private implementation source is required. SDK internals and generated bindings are required tool dependencies.

From this folder run `./reproduce.ps1`; override its explicit compiler, generator, host, fixture, output and expected-hash parameters for another installation. The wrapper calls `build.ps1` with explicit WIT/source/generated/output paths, then `verify.ps1` with explicit host/fixture/component/source/output paths. Its default fresh `reproduced-output` preserves the original evidence. The wrapper has not itself been executed; the exact build and verify scripts it invokes were separately executed with explicit parameters for the recorded run.

Expected: two import-free components, warnings denied build exits 0, 26 passing CLI cases, unchanged expected host hash, and structured/raw evidence in the chosen output folder. An intentional input or fault error exits 1 inside the verifier and counts as passing only with the required diagnostic. Any failed acceptance case or host hash mismatch throws.

Performed: generation, both builds/encodes/preflights, all listed executable cases and final evidence review. Pending: no additional manual GUI test applies to this headless component slice. Human usability, GUI integration, same-process recovery and live replacement remain outside this bounded run.

No gaps in the provided contract were found. Stop after maintainer evidence review; this record does not close repository plans on its own.
