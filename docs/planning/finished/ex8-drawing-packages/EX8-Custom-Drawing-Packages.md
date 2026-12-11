# EX8 custom drawing packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following Branko's explicit selection of the proposed EX4 package slice.
**Status:** Complete within local opt-in EX4/Windows scope. Headless and observed native acceptance passed on 20 October 2026.
**Baseline:** `36bf399` plus this uncommitted slice.

## Scope and exit

Add `--ex4-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY` to the existing opt-in `ex4` build. Use the unchanged strict version-1 manifest with `required_interface` exactly `json-browser:ex4/drawing@0.1.0`. That interface's host contract additionally requires `json-browser:ex2/composition@0.2.0`; validate both actual contracts before guest initialization or either description. Retain the manifest/identity/SHA-256 validator, host-selected property mappings, local grant, bounded stores/descriptions/worker and single Vello backend.

Prepare new bytes, both descriptions, document, mount and drawing attachment before transactional replacement. Failed candidates preserve the existing component, pixels, state/edits, authority and valid pending work. Successful explicit reload creates a fresh document/component instance; ordinary state updates retain nodes/subscriptions.

**Exit criterion:** replace two compatible packaged custom-drawn controls on one unchanged browser. Reject incompatible, modified or invalid-drawing packages without disturbing the running UI and interaction.

## Finite acceptance

- Headless package admission: local launch/identity/interface/digest; both actual interface checks before initialization; invalid or fuel-exhausting drawing descriptions; invalid attachment target/initial frame; immutable checked bytes.
- App lifecycle: A/B drawing replacement, stale event/preflight rejection, failed candidate preservation of live state/mount/pixels/grant/pending work, continued events, removal/navigation cleanup and recovery.
- Packaged paint/view regression: existing Vello path, scale/clipping, stable runtime/Taffy IDs, actual-read/equal-write behavior, input/focus/semantics and deterministic drawing cleanup.
- Required default/all-feature workspace checks and an EX4-only build/Clippy/dependency check. Reuse unchanged excluded host/guest source; run extra checks only if relevant source changes.
- Observed Windows acceptance on one hashed browser: A/B visuals/reload, pointer/keyboard/property/disabled semantics, viewport clipping/scroll targeting, invalid interface/modified bytes preserving edits and interaction, repair/removal/remount.

Remote delivery, signatures, registries, updates, broader delegation, service packages, migrations and a stable SDK remain outside scope. Native inspector evidence is distinct from new Narrator output, which is outside this slice. Other platforms and new native-DPI claims are outside scope. Keep under `verification/` if declared native checks remain pending.

## Implementation and automated evidence

`ex2::launch` recognizes `--ex4-package` under the existing `ex4` feature and reuses the EX2 package/grant arguments. The preflight selects `drawing@0.1.0` for manifest compatibility, then passes the exact verified bytes to the existing EX4 runtime, which checks both contracts before initialization. The existing candidate Engine/mount/View path checks the drawing attachment before atomic live replacement. No runtime, renderer, manifest schema, dependency, authority or application JSON primitive was added. Raw modes retain their session snapshots.

The tested revision is baseline `36bf399` plus this uncommitted implementation. Commands used `. ./scripts/use-local-rust.ps1`, locked offline dependencies and the existing loopback/atomic-storage test permissions. The excluded EX2/EX4 host and guest sources/lockfiles were unchanged; their standalone checks were not repeated. Reused target directories contain cached dependencies, not additional product behavior.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace` | 148 passed, one existing manual fixture ignored. |
| `cargo build --offline --locked --workspace` | Passed. |
| `cargo clippy --offline --locked --workspace --all-targets --all-features --target-dir target/ex1-host -- -D warnings` | Passed. |
| `cargo test --offline --locked --workspace --all-features --target-dir target/ex1-host` | 186 passed, three existing manual fixtures ignored. |
| `cargo build --offline --locked --workspace --all-features --target-dir target/ex1-host` | Passed. |
| EX2-only all-target Clippy/build with `--offline --locked -p json-browser --features ex2 --target-dir target/ex7-host` | Passed; Clippy uses `--all-targets -- -D warnings`. |
| EX4-only all-target Clippy/build with `--offline --locked -p json-browser --features ex4 --target-dir target/ex1-host` | Passed; Clippy uses `--all-targets -- -D warnings`. The resulting executable was used below. |
| `cargo tree --offline --locked -p json-browser --features ex4 -e normal` | EX1 host absent. |
| Focused package/paint tests | Five new cases passed; the existing raw paint regression also passed. |
| Changed Markdown, local links and `git diff --check` | Passed. |

The new cases cover local source/module/binding selection; both actual contracts and the drawing function signature before a deliberately trapping initialization; A/B drawing replacement with different Vello pixels; execution from checked bytes after a file change; stale events/preflights; navigation revocation; interface/digest/invalid-geometry/target/frame/fuel failures; unchanged live pixels, IDs, mount, edits, grant and valid pending event; and continued execution. The packaged View regression reuses the raw-mode checks for stable Taffy IDs, exact/equal-write work, unrelated shaping, 2x clipping/hit targeting, focus/disabled/hidden behavior and deterministic drawing removal. Pixel assertions constrain deliberately oversized guest geometry to both the host surface and viewport. This is headless evidence, separate from the native run.

Ignored local logs are `target/ex8-default-{clippy,tests,build}.log`, `target/ex8-all-features-{clippy,tests,build}.log`, `target/ex8-ex2-only-{clippy,build}.log`, `target/ex8-ex4-only-{clippy,build}.log`, `target/ex8-ex4-dependencies.log` and `target/ex8-native.{stdout,stderr}.log`. Sandbox incremental-cache hardlink warnings used file-copy fallback; no Clippy source warnings were accepted.

## Observed native acceptance

Performed through the computer-use skill on Windows with the production EX4-only build and existing real Rust guest A/B components. One process/window remained open throughout all package changes. The browser SHA-256 before and after was `D4D38E949CD8E43B0D0939F0840D5E0B602167E80052F4B6F4262AC8624F615A`.

| Scenario | Observed result |
| --- | --- |
| Package A `1.0.0` | Blue circular seal with native `Complete task` Button. Clicking its visible, partly clipped surface completed the task; Space reopened it. Tab/Shift+Tab revealed the surface with its inside focus ring. Empty label produced a disabled Button; a restored label reenabled it. |
| Package B `1.1.0`, F5 | Fresh instance with purple diamond, changed completed frame and working completion event on the same browser. |
| Scroll/clipping/host state | Drawing remained clipped to its surface and document viewport, including under the fixed browser bar. The visible portion still hit the correct control. Host counter incremented to `1`. |
| Incompatible manifest `drawing@0.2.0`, F5 | Clear interface error; diamond, edited label, completion and counter survived. B still reopened the task. |
| Copy A bytes while retaining B digest, Ctrl+R | Clear SHA256 mismatch error; B pixels/edited label/counter remained. B still completed the task from its immutable snapshot. |
| Valid digest/contracts, missing drawing target | A test copy of B changed only the equal-length data string `"target":"toggle"` to `"target":"absent"` and updated its digest. Reload reported `EX4 drawing target was not found`; B drawing/state survived and B still reopened the task. |
| Repaired A, F5 | Fresh original seal and initial application state returned without rebuilding/restarting. |
| Remove component, F5 | Component drawing and native controls/semantics disappeared while host content remained. Reload remounted fresh A drawing and controls. |

Screenshots and native trees were observed after actual results. New Narrator output, other platforms, alternate native DPI and sustained long-running-guest responsiveness are outside this acceptance boundary. Headless tests cover 2x scale; this native run does not add a new physical-DPI claim.

## Manual tests: optional repeat

**Status:** The native scenarios above were performed by the agent. Repeating this checklist is optional; no required user acceptance check remains for this slice.

**Setup:** From the repository root, enable the installed GNU Rust environment. If `target/ex4-components/default.wasm` and `variant-b.wasm` are absent, run `.\experiments\ex4\verify.ps1 -Offline` to build the pinned existing guests/components. The guest Wasm target and cached dependencies are prerequisites; the [EX4 guide](../../../../experiments/ex4/README.md) documents them. Python 3 is needed only for the optional missing-target fixture below.

```powershell
. ./scripts/use-local-rust.ps1
cargo build --locked -p json-browser --features ex4 --target-dir target/ex1-host
$packageDirectory = Join-Path $PWD 'target/ex8-package'
New-Item -ItemType Directory -Force $packageDirectory | Out-Null
function Set-DrawingPackage([string]$variant, [string]$version) {
    Copy-Item -LiteralPath "target/ex4-components/$variant.wasm" -Destination (Join-Path $packageDirectory 'drawing.wasm')
    $manifest = [ordered]@{
        schema_version = 1
        module = 'task-status'
        version = $version
        required_interface = 'json-browser:ex4/drawing@0.1.0'
        component = 'drawing.wasm'
        component_sha256 = (Get-FileHash -LiteralPath (Join-Path $packageDirectory 'drawing.wasm') -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    [System.IO.File]::WriteAllText((Join-Path $packageDirectory 'module.json'), ($manifest | ConvertTo-Json))
}
Set-DrawingPackage default 1.0.0
Start-Process -FilePath (Join-Path $PWD 'target/ex1-host/debug/json-browser.exe') -WorkingDirectory $PWD -ArgumentList '--ex4-package examples/task-status-ex4.json task-status target/ex8-package/module.json component-slot taskLabel taskDone'
```

The shell stays available while the browser remains open. Do not rebuild/restart the browser between the following steps; wait for preparing status to clear before interacting with a new candidate.

1. Expect A's blue circular seal. Click its visible area; expect completed state/green frame and the host checkbox checked. Press **Space** while focused to reopen it. Use **Shift+Tab**, then **Tab** to reveal the custom surface and its inside focus outline. Empty the label and expect disabled semantics; restore a nonempty label. Scroll to check clipping under the fixed browser bar and targeting on the visible surface.
2. Run `Set-DrawingPackage variant-b 1.1.0`, press **F5** and expect B's purple diamond with initial application state. Activate it and expect its completed green frame. Edit the label and increment the host counter (scroll as needed).
3. Change `required_interface` in `target/ex8-package/module.json` to `json-browser:ex4/drawing@0.2.0`, saving UTF-8 without BOM. Press **F5**; expect a clear interface error with B, edits, completion and counter retained. Activate B and expect the task to reopen normally.
4. Run `Set-DrawingPackage variant-b 1.1.0`, then `Copy-Item -LiteralPath target/ex4-components/default.wasm -Destination target/ex8-package/drawing.wasm` without updating the digest. Press **Ctrl+R**; expect a SHA256 mismatch with the same live UI/edits. Activate B again and expect its completed frame.
5. To repeat missing-target rejection, restore B with `Set-DrawingPackage variant-b 1.1.0`, then run the optional block below. Press **F5**; expect `EX4 drawing target was not found`, with the live B drawing and edits preserved. Activating B must still work.
6. Run `Set-DrawingPackage default 1.0.0`, press **F5** and expect fresh A. Click **Remove component** (scroll if necessary); expect its pixels and native controls to disappear. Press **F5** and expect a fresh seal. Close the disposable test window.

Optional missing-target fixture, affecting only the generated local package copy:

```powershell
@'
from pathlib import Path
import hashlib, json
original = Path('target/ex4-components/variant-b.wasm').read_bytes()
needle = b'"target":"toggle"'
assert original.count(needle) == 1
invalid = original.replace(needle, b'"target":"absent"', 1)
Path('target/ex8-package/drawing.wasm').write_bytes(invalid)
path = Path('target/ex8-package/module.json')
manifest = json.loads(path.read_text(encoding='utf-8'))
manifest['version'] = '1.1.1'
manifest['component_sha256'] = hashlib.sha256(invalid).hexdigest()
path.write_text(json.dumps(manifest, indent=2), encoding='utf-8')
'@ | python -
```

## Checkpoint and limits

The selected exit criterion passed: two packaged custom-drawn controls replaced each other on one unchanged browser; incompatible, modified and invalid-drawing packages preserved the running UI/interaction. Successful explicit reload still starts a fresh document/component instance, not an in-place data migration. Digests prove agreement with the selected local manifest, not provenance or freshness. Compilation/process limits and the developer-selected local authorization boundary remain unchanged. Broader delivery, signatures, registries, updates, delegation, service packages and a stable SDK remain separate unselected work. No commit or subsequent implementation is implied.

See the [roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md), [format](../../../LOCAL_MODULE_PACKAGES.md) and [planning index](../../README.md).
