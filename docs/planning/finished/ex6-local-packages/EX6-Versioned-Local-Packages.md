# EX6 versioned local module packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, by Branko's instruction to start the proposed package slice.
**Status:** Complete within the local opt-in EX1/Windows scope. Automated and observed native acceptance passed on 20 October 2026.
**Baseline:** `9c5e415a675d37b98245eef8cdc458a2c0ebf9fa` plus this uncommitted slice.

## Scope and exit

Add a strict, bounded manifest for one explicitly authorized local EX1 calculation module: schema version, module identity, release version, exact required WIT interface, sibling component filename and SHA-256. Validate metadata, immutable bytes and the actual component contract before execution. Retain existing local authorization, worker occupancy, interruption and resource limits.

Use `--ex1-package DOCUMENT MODULE_ID MANIFEST.json` in the existing opt-in build. Explicit document reload rereads that authorized package path. Two compatible versions must load/replace in one unchanged browser session. Incompatible interfaces, malformed manifests and altered bytes must preserve the running document, edits, IDs, grant and valid pending calculation, with clear title/stderr errors. Successful reload is an explicit document replacement, with fresh generation and stale-result rejection. Ordinary state updates retain the existing identity/subscription contract.

Remote downloads, registries, automatic updates, signatures, permission delegation, EX2/EX3/EX4 packages, version resolution and application-data migrations are outside scope. A digest detects a mismatch with the selected manifest; it does not authenticate the author or protect against changes to both files.

## Finite checks

- Focused package metadata/interface/integrity cases, including an actually incompatible component behind a compatible manifest.
- Headless App lifecycle: A/B replacement, immutable checked snapshot, failed candidate preservation, continued execution and stale completion rejection on one compiled test executable.
- Required default workspace checks, opt-in checks and changed excluded EX1 host checks.
- Manual native A/B reload and rejected-package recovery, with exact setup/steps/expected results recorded below before handoff. Headless evidence is separate from native observation.

## Implementation

- `crates/browser/src/local_package.rs` validates the strict bounded [manifest format](../../../LOCAL_MODULE_PACKAGES.md), authorized module ID, exact required interface, sibling filename and digest. The exact owned buffer is passed into `PreparedModule::from_bytes`; no file reopen can substitute bytes between hashing and compilation.
- `ex1::ModuleLocation` adds a package option to the existing grant, loader and transactional candidate path. Raw-component mode retains restart-only snapshot behavior. Package reload prepares fresh bytes and commits them only with a valid document/Engine/View. Package snapshot identity advances with committed generation; obsolete calculations cannot write into a replacement.
- Existing no-import actual WIT preflight, single worker, budgets, interruption, cancellation, navigation revocation and state-mutation behavior remain in use. No protocol/engine syntax, dependency or renderer was added.

## Automated evidence

All commands used the existing local GNU Rust environment (`. ./scripts/use-local-rust.ps1`) and locked offline dependencies. The tested revision is the baseline above plus this uncommitted implementation; final changes are reviewable with `git diff`.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace` | 148 passed, one existing manual fixture ignored. |
| `cargo build --offline --locked --workspace` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets --all-features --target-dir target/ex1-host -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace --all-features --target-dir target/ex1-host` | 176 passed, three existing manual fixtures ignored. |
| `cargo build --offline --locked --workspace --all-features --target-dir target/ex1-host` | Passed; this unchanged executable was used below. |
| Excluded EX1 host `cargo fmt --manifest-path experiments/ex1/host/Cargo.toml --all -- --check` | Passed. |
| Excluded host Clippy/test/build, each with `--offline --locked --manifest-path experiments/ex1/host/Cargo.toml --target-dir target/ex1-host` (Clippy also `--all-targets -- -D warnings`) | Passed; nine runtime tests. |
| Changed Markdown/local links and `git diff --check` | Passed. |

The initial sandboxed full test runs encountered existing atomic storage replacement failures and stalled loopback TLS fixtures. They were stopped; complete default and opt-in runs passed outside the sandbox. No storage/network implementation changed. Sandbox incremental-cache hardlink warnings caused file-copy fallback; they were not Clippy source findings.

Five focused package tests cover local-only launch authority; malformed/oversized/missing/unknown/duplicate manifest fields; version/schema/identity/path/hash validation; unsupported declared interfaces; actual incompatible contracts/imports despite matching metadata/digests; component byte limits; trap/nonterminating initialization with fuel/recovery; successful A/B worker execution; mutation after preflight; stale completion rejection; and failed-candidate preservation of node IDs, queued work, edits, grant and valid pending calculation. Existing EX1 worker/lifecycle tests also pass. This is headless evidence, separate from native observation below.

Raw automated logs are ignored local artifacts: `target/ex6-workspace-tests.log`, `target/ex6-workspace-build.log`, `target/ex6-opt-in-tests.log`, `target/ex6-opt-in-build.log` and `target/ex6-host-{clippy,tests,build}.log`. They are not required for the documented repeat.

## Observed native acceptance

Performed on Windows through the computer-use skill against the production all-feature build, with real compiled Rust EX1 A/B components and the existing worker-check JSON. One process/window remained open through all package changes. The browser SHA-256 before and after was `C6854675B82F622EC5221B71572B881F28CDE1DA6ECE42DC0CF510AF76E4EF58`.

| Scenario | Observed result |
| --- | --- |
| Load package A `1.0.0`, Calculate | `50% complete; 1 task remaining.` |
| Replace component/manifest with B `1.1.0`, F5, Calculate | Explicit document reload reset session state; `Summary B: 50% complete; 1 task remaining.` on the same browser. |
| Edit note, change required interface to `@9.0.0`, F5 | Title reported incompatible package interface. Summary, note, counts and existing controls remained. Add one total and Calculate returned `Summary B: 33% complete; 2 tasks remaining.` |
| Restore interface; replace component bytes with A while retaining B digest; Ctrl+R | Title reported `Package component SHA256 mismatch; component bytes have changed`. Note, B summary and counts remained. Add one completed and Calculate returned `Summary B: 66% complete; 1 task remaining.` from the immutable B snapshot. |
| Repair manifest/digest for A, F5, Calculate | Reload succeeded without restart/rebuild; A again returned `50% complete; 1 task remaining.` |

UI Automation trees and screenshots were observed during this run. Native long-running-guest responsiveness, other platforms, Narrator output for this slice and authenticated/public distribution are not claimed. They are outside this package acceptance boundary, not an added backlog.

## Manual tests: optional repeat

**Status:** The A/B, incompatible-interface, modified-bytes, continued-execution and repair scenarios above were performed by the agent. Repeating them is optional; no user acceptance check remains required for this bounded slice.

**Setup:** From the repository root in PowerShell, enable the existing Rust environment. The sample uses the existing Rust EX1 guests; if `target/ex1-components/default.wasm` and `variant-b.wasm` are absent, build just these two components first:

```powershell
. ./scripts/use-local-rust.ps1
cargo build --locked --manifest-path experiments/ex1/host/Cargo.toml --target-dir target/ex1-host
New-Item -ItemType Directory -Force target/ex1-components | Out-Null
cargo build --locked --manifest-path experiments/ex1/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex1-guest --release
./target/ex1-host/debug/json-browser-ex1-host.exe encode target/ex1-guest/wasm32-unknown-unknown/release/ex1_summary_guest.wasm target/ex1-components/default.wasm
cargo build --locked --manifest-path experiments/ex1/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex1-guest --release --features variant-b
./target/ex1-host/debug/json-browser-ex1-host.exe encode target/ex1-guest/wasm32-unknown-unknown/release/ex1_summary_guest.wasm target/ex1-components/variant-b.wasm
```

Build the browser once. Use this helper in the same shell to write a package with a real digest and UTF-8 without a BOM:

```powershell
cargo build --locked -p json-browser --features ex1 --target-dir target/ex1-host
$packageDirectory = Join-Path $PWD 'target/ex6-package'
New-Item -ItemType Directory -Force $packageDirectory | Out-Null
function Set-ExamplePackage([string]$variant, [string]$version) {
    Copy-Item -LiteralPath "target/ex1-components/$variant.wasm" -Destination (Join-Path $packageDirectory 'summary.wasm')
    $manifest = [ordered]@{
        schema_version = 1
        module = 'task-summary'
        version = $version
        required_interface = 'json-browser:ex1/calculation@0.1.0'
        component = 'summary.wasm'
        component_sha256 = (Get-FileHash -LiteralPath (Join-Path $packageDirectory 'summary.wasm') -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    [System.IO.File]::WriteAllText((Join-Path $packageDirectory 'module.json'), ($manifest | ConvertTo-Json))
}
Set-ExamplePackage default 1.0.0
./target/ex1-host/debug/json-browser.exe --ex1-package experiments/ex1/worker-smoke.json task-summary target/ex6-package/module.json
```

Keep the browser running. Use a second PowerShell terminal at the repository root for file changes; define the same `$packageDirectory` and helper there. No browser build/restart is needed between these steps.

1. Click **Calculate**. Expect `50% complete; 1 task remaining.`
2. Run `Set-ExamplePackage variant-b 1.1.0`, then press **F5** in the browser. Expect a fresh document with **Not calculated yet.** Click **Calculate**; expect `Summary B: 50% complete; 1 task remaining.`
3. Edit the note field. In `target/ex6-package/module.json`, change `required_interface` to `json-browser:ex1/calculation@9.0.0` while preserving UTF-8 without BOM; press **F5**. Expect an incompatible-interface error in the title, with your note/counts/summary retained. Click **Add one total**, then **Calculate**; expect B's `33%` summary.
4. Run `Set-ExamplePackage variant-b 1.1.0` to restore valid metadata, then `Copy-Item -LiteralPath target/ex1-components/default.wasm -Destination target/ex6-package/summary.wasm` **without updating the digest**. Press **Ctrl+R**. Expect a SHA256 mismatch error and unchanged live values. Click **Add one completed**, then **Calculate**; expect B's `66%` summary, with your note retained.
5. Run `Set-ExamplePackage default 1.0.0`, press **F5**, then **Calculate**. Expect a successful fresh document and A's original `50%` output. Close the test window when done.

## Checkpoint and limits

The exit criterion passed: two compatible local package versions loaded/replaced on one unchanged browser, and incompatible or modified packages were rejected without disturbing the running application. Explicit successful reload starts a fresh document; failed loads preserve it. Module release versions are descriptive, not dependency resolution, monotonic upgrades or migration rules. SHA-256 proves agreement with the selected local manifest, not provenance; changing both files can choose new bytes. Compilation remains non-cancellable and outside guest memory/time budgets. Broader interfaces/distribution remain deferred. No commit or subsequent roadmap implementation is implied.

See the [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) and [planning index](../../README.md).
