# Experimental reusable components

The optional `component-pilot` browser feature implements
[the versioned contract](../../docs/COMPONENT_PILOT.md). JSON applications mount
separate Wasm guests through one common host: two independently bound ratings,
linked progress and arbitrary numeric progress. Default builds exclude this host.
Existing EX launch paths and signed manifests retain their meanings.

## Build and run on Windows

Use Rust 1.99.0, its `wasm32-unknown-unknown` target and the repository's Windows
native prerequisites. Install the target once if needed. From the repository root:

```powershell
rustup target add --toolchain 1.99.0 wasm32-unknown-unknown
.\experiments\component-pilot\verify.ps1
cargo build --locked -p json-browser --features component-pilot
$env:JSON_BROWSER_DATA_DIR = "$PWD\target\component-pilot-manual-state"
& .\target\debug\json-browser.exe --component-pilot examples/component-pilot.json examples/component-pilot-grant.json
```

The data override affects this terminal/children only; close the terminal or
restore its previous value afterward. This example declares no persistence and
needs no server. Use `-Offline` on the driver and `--offline` on Cargo when all
dependencies/targets are installed.

The driver builds a standalone host, copies only public guest source,
descriptors, manifest/lockfile and WIT into a fresh ignored directory, and builds
rating A/B, progress 0..5, progress 0..100 and test-only fault variants there.
It encodes ordinary components, executes the actual typed API through the engine
and checks an unchanged standalone host hash. Expect `PASS actual typed guests...`
and `PASS isolated reference guests host_sha256=...`. Outputs are in
`target/component-pilot/`. For the independent guests and observed replacement on the frozen Windows
executable, see the [C1 trial record](../../docs/planning/finished/p1-developer-preview/P1.8-Independent-Author.md).

`-GuestToolchain NAME` selects another installed guest alias; record its exact
rustc. The local recorded run used `-GuestToolchain stable`: that alias has the
identical 1.99.0 rustc executable and an installed Wasm target, while the pinned
alias lacks it. Session-only GNU linker/library search settings used installed
w64devkit GCC and Rust self-contained libraries. A standard installation with
the pinned target/native prerequisites does not need this checkout workaround.

## Explicit authority and operations

`--component-pilot DOCUMENT.json GRANT.json` requires two explicit local paths.
The strict version-1 [grant example](../../examples/component-pilot-grant.json)
contains `mounts`, each with exactly:

- `instance`: unique 1..64 ASCII letters/digits/underscore/hyphen.
- `parent`: an existing ordinary application container ID.
- `candidates`: 1..4 local component paths relative to the grant. Candidate zero
  starts selected. Remote and network-share paths reject.
- `properties`: every declared property mapped to `{"state":"key"}` or
  `{"literal":VALUE}`. State keys must exist and satisfy the declared domains.
- `events`: every declared event mapped to one existing scalar state key. A guest
  supplies no destination or permission.

Unknown/duplicate fields, invalid domains/mappings/IDs/targets, actual WIT and
presentation reject before live insertion. Up to eight mounts are supported.
Ordinary writes, API commits, reset and restoration satisfy all live component
domains atomically; removal releases only its own constraints. `--validate`
checks application grammar, not grant/WIT compatibility or runtime admission.

These browser host keys act once on initial press in an authorized session:

| Key | Operation |
| --- | --- |
| F8 | Select the next instance in grant order; status names the target. |
| F9 | Prepare the next allowed candidate and replace only the target. |
| F10 | Remove the target, retaining its authorized snapshot for remount. |
| F11 | Remount a removed target from that snapshot and current inputs. |
| F12 | Retry a failed/stale presentation. |

Function keys avoid layout-dependent text chords. F5/Ctrl+R remains an ordinary
whole-document reload. A/B replacement can change the target's composition/IDs;
unrelated instances, edits and IDs survive. Invalid candidates preserve the live
target and valid pending work. Changed target/input identity during preparation
rejects the candidate; explicitly retry.

Successful departure revokes the session; Back/restart cannot restore it.
Failed navigation preserves it. Relaunch explicitly to authorize again. No grant,
bytecode, host operation or pending work is persisted.

## Manual checks and expected results

The [implementation evidence](../../docs/planning/finished/p1-developer-preview/P1.8-Component-Implementation.md)
records performed/pending results. Repeating passed local checks is optional.
Independent authorship and P1.7's separate Windows/human trial remain different
acceptance gates.

1. Launch above. Expect Quality A = 2, Quality B = 1, linked progress = 2/5 and
   independent progress = 37/100. The status initially targets `rating-a`.
2. Click **63 percent**, then **37 percent**. Expect different generated fills
   and accessible numeric values, with ratings/notes unchanged.
3. Edit Application notes. Click A's **3 of 5**. Expect A/linked progress = 3,
   B = 1 and the note retained. Tab to the next rating button and press Space;
   expect one corresponding change, with keyboard focus retained.
4. Toggle **Rating A enabled** off/on. Its buttons become disabled/enabled and
   cannot emit while disabled. The other rating remains usable.
5. Before the first replacement, back up the generated B file, make it invalid,
   and press F9. Expect a bounded rejection with the live values/note retained.
   Restore the backup before retrying F9:

   ```powershell
   Copy-Item target/component-pilot/rating-b.wasm target/component-pilot/rating-b.valid.wasm
   [IO.File]::WriteAllText("$PWD\target\component-pilot\rating-b.wasm", 'invalid candidate')
   # After observing rejection:
   Copy-Item target/component-pilot/rating-b.valid.wasm target/component-pilot/rating-b.wasm
   ```

6. Press F9 again. Only A changes to purple/reversed-column B composition; its
   value, B, progress and the note remain. Activate it to check continued events.
7. Press F10: only A disappears. Press F11: A returns with the selected B
   composition and current state. No stale focus or accessibility target remains.
8. Use F8 to select progress; repeat F9/F10/F11 on that read-only target. Expect
   the same generic host operations without a button/event requirement.
9. Scroll/resize, including narrow layout. Expect clipped geometry, readable
   native controls, correct hit areas and keyboard focus.
10. Inspect native semantics/Narrator. Rating buttons name instance/value/selection;
    progress exposes label/current/min/max with no action/focus stop. Inspect
    speech recap or Copy last spoken phrase before moving focus; record actual
    reader-generated output separately from UI Automation.
11. Open `examples/hello.json`, then Back. Expect ordinary JSON without restored
    component authority. Relaunch explicitly to authorize it again.

Guest execution never occurs during layout/paint. Updated text/drawing changes
existing leaves; equal/unrelated writes invoke no guest. Pending/failed responses
leave marked stale/busy cached data and block activation while preserving focus.
Real hidden/disabled/removal behavior still follows native focus rules. Failed
presentation never rolls back an application edit. F12 or a later changed valid
input can recover, without an automatic retry loop.

## Checks and limits

Use required default/all-feature workspace checks from [AI guidance](../../docs/ai/README.md).
These excluded crates additionally require:

```powershell
cargo fmt --manifest-path experiments/component-pilot/host/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path experiments/component-pilot/host/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --locked --manifest-path experiments/component-pilot/host/Cargo.toml --target-dir target
cargo build --locked --manifest-path experiments/component-pilot/host/Cargo.toml --target-dir target
cargo fmt --manifest-path experiments/component-pilot/guest/Cargo.toml --all -- --check
cargo clippy --locked --manifest-path experiments/component-pilot/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/component-pilot-guest --all-features -- -D warnings
```

The driver supplies real guest execution for normal behavior, traps, fuel
exhaustion, oversized/malformed presentation and fresh-store recovery. Native
guest unit execution alone supplies no behavioral evidence. See the contract's
budgets and lifting/compiler/filesystem limits. Native scheduled 10 ms epochs
cover execution and preflight guest work; compilation is not cancellable.
One occupied execution slot survives cancellation until matching completion,
with coalesced per-mount dirtiness and no event backlog. No remote distribution,
signatures for this ABI, stable SDK, other-platform or sustained long-guest GUI
claim is made.
