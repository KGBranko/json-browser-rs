# Independent component guests

The two ratings share button IDs and event semantics. Scorecard presents Clear
through five in ascending order. Ballot presents five through Clear in descending
order. The two progress builds draw a 200-unit track with a proportional teal
fill for ranges 0..5 and 0..100. At zero the track is empty.

## Build

From the repository root in PowerShell, use the cached Cargo dependencies, the
installed Wasm target and the standalone encoder. On the trial checkout the
following session settings linked native Rust build scripts successfully:

~~~powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$PWD\.tools\w64devkit\bin\gcc.exe"
$env:LIBRARY_PATH = (rustc +stable --print target-libdir) + '\self-contained'
# Build the encoder if it is absent.
cargo build --offline --locked --manifest-path experiments/component-pilot/host/Cargo.toml --target-dir target
.\experiments\component-pilot\independent-guest\build.ps1
~~~

The script builds all four core modules offline, encodes each one and prints its
component SHA-256. The resulting components are under `artifacts/component-pilot/independent/`.
Compare their hashes with the [trial record](../../../docs/planning/finished/p1-developer-preview/P1.8-Independent-Author.md).
The trial used stable rustc 1.99.0 (b940084d7, LLVM 23.1.1) and the
encoder with SHA-256
7819cf9868f777d86ae49ae9c268773bd7e1aa6371f0eceac353347cecfdaa4b.

## Author context

A separate Codex AI author received the [public contract](../../../docs/COMPONENT_PILOT.md),
canonical WIT, [published implementation guide](../README.md), reference build
driver, application and grant examples, and permission to reuse the reference
guest's Cargo dependency metadata and lockfile. The assignment specified output
paths, the toolchain helper and the installed stable Wasm target. The coordinator
supplied the standalone encoder. The project context included general repository
instructions and a brief historical status summary. The author did not open
prior evidence, reference guest code or descriptors, or browser/engine/host code.

The author asked one wire-format question because the handoff linked to an EX4
parser outside that source boundary. The coordinator supplied the rectangle
shape with ordered bounds and three RGB bytes. The author wrote the guest logic
and descriptors and used compiler diagnostics to resolve native linker setup and
the placement of generated WIT ABI shims. Guest compilation, encoding, formatting
and Clippy were checked separately from the coordinator's native browser trial.
