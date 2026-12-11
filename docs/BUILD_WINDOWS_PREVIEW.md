# Build the Windows developer preview

The P1.7 archive is the default **x86_64-pc-windows-gnu** release browser. It does
not include optional Wasmtime extensions. It is prepared for internal testing. The
[Windows trial record](planning/finished/p1-developer-preview/P1.7-Windows-Preview.md)
records the second-PC results and accepted limits. Building an archive does not publish a release or close P1.

## Prerequisites

Use Windows x64, Git, Python 3.11+ and the recorded Rust 1.99.0 toolchain, with
the `x86_64-pc-windows-gnu` target and matching MinGW GNU tools/objdump. Install
`rust-docs` for that toolchain so its copyright/license inventories are available:

```powershell
rustup target add x86_64-pc-windows-gnu --toolchain 1.99.0
rustup component add rust-docs --toolchain 1.99.0
rustc -Vv
python --version
x86_64-w64-mingw32-objdump --version
```

Ordinary public tooling is sufficient. The existing optional local helper may be
used in this already provisioned checkout; neither it nor `.tools` is shipped or
required to run the archive. MSVC artifact production/hosted CI remains separate.

## Assemble

From the source repository root:

```powershell
python scripts/build-windows-preview.py
```

Add `--offline` when locked dependencies are already cached. The builder runs:

```powershell
cargo build --locked --release --target x86_64-pc-windows-gnu --target-dir target -p json-browser --no-default-features
```

The output ZIP and its `.zip.sha256` are written under `artifacts/preview/`.
The filename includes version, revision, target and a worktree suffix when local
changes exist. Existing outputs are never replaced; use a fresh `--output-dir`
to repeat. Reproduction means the documented build can be repeated, not a
promise of bit-identical archives across machines or dates.

The explicit target directory overrides an inherited `CARGO_TARGET_DIR`, so the
executable inspected and packaged is the one this command actually built.

The archive supplies its own start guide, authoring/format references, local
examples including all three tutorial pages, task image assets, the Python
reference API, project/dependency/runtime notice texts, BUILD-INFO.json and
per-file SHA256SUMS. The builder keeps links to bundled files local and points
other source links at the recorded repository revision.
Uncommitted packaging changes remain identified as such.

The builder traverses the locked default Windows graph using the existing notice
inventory helper, copies every packaged notice, and supplements the six reviewed
missing package texts from pinned upstream revisions. Hash/revision mismatch or
an unknown missing notice fails assembly. The artifact inventory excludes dev
dependencies and optional hosts; normal/build dependencies are conservative, not
a symbol-level attribution. Rust and GNU runtime notices are included separately.

GNU objdump checks the PE architecture and records direct DLL imports. Only the
reviewed Windows system DLL/API-set names are accepted; an unexpected runtime DLL
stops assembly for review. Import inspection does not replace the separate-machine
trial or prove that every Windows edition/build works. No compiler or runtime DLL
is copied from the build machine.

## Verify and hand off

Compare the ZIP hash with the companion SHA-256 file before transfer. Extract
completely into a new directory and compare the executable hash against
BUILD-INFO.json. Inspect the archive inventory and run its supplied instructions
from the extraction directory, using a dedicated data folder. Do local
applications/tutorial/validator first without Python; then use separately
declared Python 3 for the reference API.

For a new trial, record the environment, human observations and any assistance.
The December trial established second-PC launch, journal persistence and scrolling.
The agent separately exercised the counter and API.

Public upload, release tags, code signing, installers and updates are outside this
batch. Public distribution also requires the owner-selected security form to be
enabled and checked; [SECURITY.md](../SECURITY.md) records its current availability.
