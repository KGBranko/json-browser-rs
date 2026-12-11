# EX7 native component packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following Branko's explicit selection of versioned local EX2 packages.
**Status:** Complete within local opt-in EX2/Windows scope. Headless and observed native acceptance passed on 20 October 2026.
**Baseline:** `ad66ad1` plus this uncommitted slice.

## Scope and exit

Extend the existing strict version-1 local package manifest to `json-browser:ex2/composition@0.2.0`. Host launch configuration binds one selected local document, module ID, manifest path, mount parent and two property keys. Reuse the EX6 manifest/integrity validation and EX2's actual interface/import checks, bounded description execution, mounting, worker and transactional document replacement.

Use `--ex2-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY`. Explicit reload reads a fresh package and starts a fresh document/component instance only after candidate preparation succeeds. Preserve raw `--ex2-local`/`--ex4-local` behavior. No document-selected paths, new permissions, renderer, general registry or engine/protocol syntax.

**Exit criterion:** two compatible packaged UI components load/replace on one unchanged browser. Incompatible or altered packages are rejected with clear errors while preserving the live application, component, edits, property/event behavior and valid pending work. Keyboard/native semantics and deterministic cleanup remain intact.

## Finite acceptance

- Headless package conformance: launch/source/identity/schema/interface/digest; actual incompatible contracts/imports; bounded/invalid description rejection; immutable checked bytes.
- App lifecycle: A/B replacement, stale event/preflight rejection; failed candidates preserve state, live IDs/mount/grant and pending work; event execution and property updates still work; removal/navigation cleanup and revocation.
- Required default/all-feature checks and EX2-only compile/Clippy prove feature separation; EX1 package regressions cover the shared validator. Excluded host/guest sources need checks only if changed.
- Observed Windows acceptance on one hashed executable: native A/B reload; label/completion properties; pointer and keyboard events; role/name/state exposure; invalid interface/modified bytes preserve edits and continued execution; repair/removal/reload recovery.

Remote delivery, signatures, registries, automatic updates, broader delegation, service/custom-drawing packages, migrations and a stable public SDK remain outside scope. Accessibility inspector evidence is distinct from new Narrator observations; other platforms are outside this Windows proof. Keep this plan under `verification/` if declared native checks remain pending.

## Implementation and automated evidence

`local_package::verified_bytes` now provides manifest/identity/interface validation and a bounded owned SHA-256-checked component buffer to both hosts. EX1 retains its adapter and runtime preflight. `ex2::ModuleLocation` selects either the unchanged raw session snapshot or a host-selected package manifest/module identity. Package reload ignores the previous snapshot only for candidate preparation; live state changes only through the existing complete Engine/View/mount commit. EX2's actual no-import WIT preflight precedes bounded description execution. No dependency, protocol/engine syntax, rendering backend or authority was added.

The tested revision is the baseline above plus this uncommitted slice. Commands used the installed GNU Rust environment (`. ./scripts/use-local-rust.ps1`), locked cached dependencies and the existing storage/loopback test permissions. Excluded EX2 host/guest sources and lockfiles were unchanged, so their prior standalone checks were not repeated. The all-feature browser tests execute the shared validator's existing EX1 package regressions and the existing EX2/EX4 worker/lifecycle tests.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace` | 148 passed, one existing manual fixture ignored. |
| `cargo build --offline --locked --workspace` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets --all-features --target-dir target/ex1-host -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace --all-features --target-dir target/ex1-host` | 181 passed, three existing manual fixtures ignored. |
| `cargo build --offline --locked --workspace --all-features --target-dir target/ex1-host` | Passed. |
| EX2-only focused package/view tests | Five passed. |
| `cargo clippy --offline --locked -p json-browser --features ex2 --all-targets --target-dir target/ex7-host -- -D warnings` | Passed. |
| `cargo build --offline --locked -p json-browser --features ex2 --target-dir target/ex7-host` | Passed; native executable used below. |
| `cargo tree --offline --locked -p json-browser --features ex2 -e normal` | EX1 host absent. |
| Changed Markdown, local links and `git diff --check` | Passed. |

The five new cases cover explicit local source/module/binding selection; compatible A/B replacement; exact checked-byte execution after a file change; stale event/preflight rejection; schema/identity/interface/digest and actual contract/import failures; forbidden or fuel-exhausting descriptions; invalid property mappings; preservation of live IDs/mount/state/grant and valid pending events; continued event execution; removal/reload/navigation revocation; and the existing detailed View checks for stable Taffy IDs, unrelated shaping, keyboard input, native Button names/roles, disabled/hidden behavior and focused cleanup. These are headless tests, separate from observed native acceptance.

Ignored local logs are `target/ex7-default-{clippy,tests,build}.log`, `target/ex7-all-features-{clippy,tests,build}.log`, `target/ex7-ex2-only-{clippy,build}.log` and `target/ex7-ex2-dependencies.log`. Sandbox incremental-cache hardlink warnings used file-copy fallback; there were no denied Clippy source warnings.

## Observed native acceptance

Performed through the computer-use skill on Windows, with the production EX2-only browser and the existing real Rust EX2 A/B components. One process/window remained open through A/B/rejection/recovery/removal/remount. Browser SHA-256 before and after was `59319B866E40E996787C59A908B5F21C23FD05AE23C03AB0A8643D39462E1BB6`.

| Scenario | Observed result |
| --- | --- |
| Package A `1.0.0` | Column, `Open: Review the component contract` and native `Complete task` Button. Label edits updated the live component. Pointer completion produced `Completed/Reopen task`; Space reopened it. |
| Keyboard/properties/semantics | Tab/Shift+Tab and visible keyboard button focus worked. Empty label produced a disabled Button in the native tree; a nonempty label restored interactivity. Names followed completion state. |
| Package B `1.1.0`, F5 | Fresh instance with B's row, `In progress` and `Finish task`; activation produced `Finished/Reopen task`. No browser rebuild/restart. |
| Incompatible required interface `@0.1.0`, F5 | Clear incompatible-interface title error. B's component, edited label, completion and host counter `1` survived. B's event still changed `Finished` to `In progress`. |
| Replace component bytes with A, retain B digest, Ctrl+R | Clear SHA256 mismatch title error. Existing B, edited label and counter remained. B's event still changed `In progress` to `Finished` using its checked snapshot. |
| Repair package A, F5 | Fresh A column and initial properties returned in the same browser. |
| Remove component, F5 | Native component controls/semantics disappeared; host content remained. Reload remounted fresh A controls. |

Screenshots/native trees were observed. The desktop helper briefly supplied stale/invalid geometry for a maximized window; normal size was restored through the native window menu and fresh screenshot geometry was used to finish input checks. Native results above were confirmed after actual state changes, not inferred from attempted input. Inspector focus metadata was not used as the sole focus evidence. No new Narrator output, other-platform coverage or sustained long-running-guest responsiveness is claimed.

## Manual tests: optional repeat

**Status:** The native scenarios above were performed by the agent. Repeating this checklist is optional; no required user acceptance check remains for this bounded slice. Other platforms and new Narrator output are outside scope; native accessibility tree checks do not imply actual speech-reader observation.

**Setup:** Use the existing local Rust environment. If the two EX2 components are absent, build them using these commands from the repository root (guest sources are unchanged):

```powershell
. ./scripts/use-local-rust.ps1
cargo build --locked --manifest-path experiments/ex2/host/Cargo.toml --target-dir target
New-Item -ItemType Directory -Force target/ex2-components | Out-Null
cargo build --locked --manifest-path experiments/ex2/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex2-guest --release
./target/debug/json-browser-ex2-host.exe encode target/ex2-guest/wasm32-unknown-unknown/release/ex2_status_guest.wasm target/ex2-components/default.wasm
cargo build --locked --manifest-path experiments/ex2/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex2-guest --release --features variant-b
./target/debug/json-browser-ex2-host.exe encode target/ex2-guest/wasm32-unknown-unknown/release/ex2_status_guest.wasm target/ex2-components/variant-b.wasm
```

Build the browser once, define the package helper and launch the local example. `Start-Process` leaves this shell available for changing packages while the browser remains open:

```powershell
cargo build --locked -p json-browser --features ex2 --target-dir target/ex7-host
$packageDirectory = Join-Path $PWD 'target/ex7-package'
New-Item -ItemType Directory -Force $packageDirectory | Out-Null
function Set-StatusPackage([string]$variant, [string]$version) {
    Copy-Item -LiteralPath "target/ex2-components/$variant.wasm" -Destination (Join-Path $packageDirectory 'status.wasm')
    $manifest = [ordered]@{
        schema_version = 1
        module = 'task-status'
        version = $version
        required_interface = 'json-browser:ex2/composition@0.2.0'
        component = 'status.wasm'
        component_sha256 = (Get-FileHash -LiteralPath (Join-Path $packageDirectory 'status.wasm') -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    [System.IO.File]::WriteAllText((Join-Path $packageDirectory 'module.json'), ($manifest | ConvertTo-Json))
}
Set-StatusPackage default 1.0.0
Start-Process -FilePath (Join-Path $PWD 'target/ex7-host/debug/json-browser.exe') -WorkingDirectory $PWD -ArgumentList '--ex2-package examples/task-status-ex2.json task-status target/ex7-package/module.json component-slot taskLabel taskDone'
```

1. Expect A's column with **Open: Review the component contract** and **Complete task**. Edit **Task label**; expect the same live label in the component. Click **Complete task**; expect the host checkbox checked and **Completed/Reopen task**. Press **Space** while that button has focus; expect it to reopen. Tab/Shift+Tab must reach/leave the native button with its computed name and focus indication. Emptying the label must disable the guest button; restore a nonempty label.
2. Run `Set-StatusPackage variant-b 1.1.0`, press **F5**, then wait for the preparing status to clear. Expect a fresh application instance with B's row containing **In progress**, the label and **Finish task**. Activate it; expect **Finished/Reopen task** and the host checkbox checked.
3. Edit the label and increment the host counter. Change `required_interface` in `target/ex7-package/module.json` to `json-browser:ex2/composition@0.1.0` (save UTF-8 without BOM), then press **F5**. Expect an incompatible-interface title error with B, checkbox, edited label and counter unchanged. Activate B's button; expect the live completion property to change normally.
4. Run `Set-StatusPackage variant-b 1.1.0`, then `Copy-Item -LiteralPath target/ex2-components/default.wasm -Destination target/ex7-package/status.wasm` without updating the digest. Press **Ctrl+R**. Expect a SHA256 mismatch title error with the existing UI/edits retained. Activate the guest button again; expect the committed B component to keep working.
5. Run `Set-StatusPackage default 1.0.0`, press **F5**, and expect A's fresh column again. Click **Remove component**; expect its controls to disappear while host content remains. Press **F5**; expect a fresh A mount. Close the disposable test window.

## Checkpoint and limits

The selected exit criterion passed: compatible packaged native components loaded/replaced on one unchanged browser; incompatible or altered packages preserved the live UI and behavior. Explicit successful reload creates a fresh document/component instance; it is not in-place state migration. Digest agreement with the selected manifest is not author authentication or rollback protection. Compiler/process resource limitations and the existing local-only authorization boundary remain. Broader delivery, signatures, registries, updates, delegation, EX3/EX4 packages and a public stable SDK remain separate unselected work. This closes EX7 only and starts no subsequent implementation or commit.

See the [roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md), [format](../../../LOCAL_MODULE_PACKAGES.md) and [planning index](../../README.md).
