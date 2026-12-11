# Contributing

JSON Browser is a native JSON application browser in developer preview. Start
with the [README](README.md), [format](docs/JSON_FORMAT.md) and
[architecture](docs/ARCHITECTURE.md). The [planning index](docs/planning/README.md)
records selected work and evidence; an idea in a roadmap is not an implementation
assignment.

## Setup and first check

Install Git and Rust through [rustup](https://rustup.rs/). The checked-in
`rust-toolchain.toml` selects **Rust 1.99.0**, rustfmt and Clippy. A first Cargo
command may download that toolchain and dependencies; keep all checked-in
`Cargo.lock` files and use `--locked`.

On Windows, the prepared CI host is **Windows Server 2025, x86_64 MSVC**. Install
Visual Studio Build Tools with Desktop development with C++ and a Windows SDK;
then install the standard Windows MSVC Rust toolchain. Existing Windows GNU
setups are also usable and have local evidence, but are not the hosted CI target.
The ignored `.tools/` directory and its optional helper are not prerequisites.

```powershell
git clone https://github.com/KGBranko/json-browser.git
cd json-browser
rustup toolchain install 1.99.0 --profile minimal --component rustfmt --component clippy
rustc -Vv
cargo build --locked --workspace
cargo run --locked -p json-browser -- examples/inputs.json
```

The repository is currently private; cloning requires access until the maintainer
publishes it. The commands themselves use ordinary public Rust tooling.

For Linux core development, use Rust 1.99.0, a C linker/compiler and standard
build tools (on Ubuntu 24.04: `sudo apt-get install build-essential`). Protocol
and engine tests require no fonts or desktop:

```sh
cargo clippy --locked -p json-browser-protocol -p json-browser-engine --all-targets -- -D warnings
cargo test --locked -p json-browser-protocol -p json-browser-engine
cargo build --locked -p json-browser-protocol -p json-browser-engine
```

The default browser passed on Ubuntu 24.04.5 x86_64 with Xfce, Xorg, the GTK
file picker portal and Orca. Include `libxkbcommon-x11-0` for X11 startup.
The [Linux verification record](docs/planning/finished/p1-developer-preview/P1.9-Linux-Verification.md)
lists the tested packages, workspace commands and native checks.

## Where to change things

| Crate | Responsibility |
| --- | --- |
| [protocol](crates/protocol/src/lib.rs) | Typed version-1 document, parsing and validation; no window or I/O |
| [engine](crates/engine/src/lib.rs) | Persistent runtime nodes, state/actions, actual-read subscriptions and structural updates; headless |
| [browser](crates/browser/src/main.rs) | Source loading, storage, native input/accessibility, Taffy layout, Parley text and Vello CPU rendering |

When changing version-1 page syntax, update the [editor schema source](scripts/build-page-schema.py) and run `python scripts/build-page-schema.py` from the repository root. Commit the regenerated [schema](schemas/page-v1.schema.json) alongside the grammar change. The Rust parser owns final validation.

There are three different ways to use the project:

- **Author an application:** write JSON using existing controls, bindings and
  actions; run it in the default browser. Start with the
  [first-application tutorial](docs/FIRST_APPLICATION.md), use
  `json-browser --validate FILE.json`, then try the
  [reading journal](examples/reading-journal.json). Validation checks grammar,
  not runtime behavior or module authorization.
- **Write a guest extension:** compile a separate component against an explicit
  experimental WIT contract. Read the [EX1](experiments/ex1/README.md),
  [EX2](experiments/ex2/README.md), [EX3](experiments/ex3/README.md) or
  [EX4](experiments/ex4/README.md) instructions and use the opt-in host.
  An application document cannot grant itself filesystem or guest authority.
- **Build a source-level fork:** change the Rust implementation. The public
  [Engine methods](crates/engine/src/lib.rs) are the current headless API; host
  orchestration is in [App](crates/browser/src/main.rs). There is no stable
  embeddable browser library or supported renderer replacement API.

Preserve surviving runtime/Taffy IDs and exact actual-read subscriptions.
Same-value writes are no-ops. Validate before allocation or mutation and clean up
removed subscriptions/presentation data. Keep protocol, engine and browser
separate, with the existing Taffy/Parley/Vello path. See [AGENTS.md](AGENTS.md)
and [AI guidance](docs/ai/README.md) for the short implementation/check rules.

## Checks and evidence

Run these from the repository root for Rust changes:

```powershell
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
```

Add focused regressions for behavior/invariants affected by the change. Do not
add unrelated tests or refactoring. Docs-only changes need Markdown, local-link
and `git diff --check` review rather than repeating unchanged application checks.
Native interaction changes need setup, steps, expected results and actual
observations; label headless tests and GUI/screen-reader evidence separately.
Use disposable documents and `JSON_BROWSER_DATA_DIR` when testing saved state.

Optional browser features are `ex1`, `ex2` and `ex4` (`ex4` includes `ex2`).
For shared host changes, run all-feature workspace Clippy/tests/build and check
the relevant individual configurations. Standalone hosts/guests declare separate
workspaces; root `--workspace` does not run their tests. The
[workflow](.github/workflows/ci.yml) names the exact commands and feature cases.
The existing experiment READMEs provide executable A/B/failure drivers.

**Hosted CI is deferred by Branko's decision on 20 October 2026.** Local checks
remain the current contribution requirement. The prepared workflow is manual-only
(`workflow_dispatch`); committing/pushing or opening a PR does not start it.
Hosted MSVC/Linux results and reproduction on fresh hosted runners remain
unverified. They are not current P1.4 acceptance gates. Resume hosted execution
only when the maintainer selects it. The [acceptance register](docs/planning/Developer-Preview-Plan.md)
records the completed Windows trial and native Linux checks.

| Prepared manual CI job | Declared coverage |
| --- | --- |
| Windows default browser | Workspace formatting, all-target Clippy, tests and build; no optional Wasmtime host enabled |
| Windows optional browser and excluded hosts | All-feature workspace checks; individual ex1/ex2/ex4 compilation; format/Clippy/tests/build for EX1-EX4 hosts and local-package |
| Windows Rust guests | Format/native pure unit tests and wasm32 builds/Clippy for EX1/EX2/EX3/EX4 guests; A/B and EX1 fault variants individually |
| Linux protocol and engine | Headless Clippy/tests/build on Ubuntu 24.04; no browser or GUI claim |

All jobs install the recorded Rust version, use checked-in locks and log compiler
identity. The checkout action is pinned to a reviewed commit with read-only
repository permission and no persisted credentials. Debug symbols/incremental
compilation are disabled in CI to bound disk use; this does not change release
flags. CI uses runner system fonts for browser layout tests. No hosted GUI,
Narrator, C guest toolchain, end-to-end A/B driver or release archive is exercised
by these jobs. Run affected drivers separately when changing those contracts.
If hosted execution is resumed, record results for the exact committed revision;
local checks are not hosted evidence.

For dependency/asset changes, regenerate and review the
[notice inventory](docs/DEPENDENCY_NOTICES.md). Python 3.11+ is needed for that
maintenance script, not for compiling or running the browser.

## Issues, pull requests and compatibility

For a bug, include the revision, OS/toolchain, launch command, a minimal synthetic
JSON document, expected/actual behavior and relevant diagnostics. Exclude secrets
and personal application data. Report security vulnerabilities through
[SECURITY.md](SECURITY.md), rather than a public issue.

Keep each PR focused. Explain the concrete problem/result, important tradeoffs,
tests run and any native checks still pending. Update implementation docs when
behavior changes. A breaking change needs an explicit format/contract decision
and migration notes in the same PR before adoption.

Document `version: 1` is the current grammar. Package manifest versions and WIT
interface versions are separate experimental contracts; they can change through
a reviewed, documented revision. Consumers must use the exact supported
versions and retain rejection checks. Rust APIs and optional hosts are not a
stable SDK or an ABI compatibility promise. Announce accepted breaking changes
in the affected format/experiment docs and release notes when making a release;
do not silently reinterpret an existing version.

Original project code, docs and examples are offered under
[MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE), at the recipient's choice.
Unless you explicitly state otherwise, contributions intentionally submitted
for inclusion use the same dual license. Preserve third-party license/notice
requirements; see the [inventory](docs/DEPENDENCY_NOTICES.md).
