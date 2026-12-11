# EX4 independently delivered custom drawing

The [EX4 plan](../../docs/planning/finished/ex4-custom-drawing/EX4-Custom-Drawing.md) adds bounded guest-supplied 2D paint to one host-owned semantic button. Guest A draws a circular seal; compatible B draws a diamond. Both have open/completed frames, independent of the browser binary. The existing engine, Taffy, Parley, Vello CPU, input and AccessKit remain responsible for state, layout, clipping, events, focus and semantics. JSON remains the application document.

## Contract

The guest exports the existing `json-browser:ex2/composition@0.2.0` interface plus [WIT](guest/wit/drawing.wit) `json-browser:ex4/drawing@0.1.0`, `describe: func() -> string`. It imports nothing. The host compiles once and validates both interfaces before initialization. Composition and drawing descriptions are obtained in separate fresh limited stores during background preflight, then cached with the immutable module snapshot. No guest code runs during property evaluation, layout or painting. Existing EX2 completion requests use its bounded worker and checked identity/conflict/interactivity rules.

The drawing description supplies one local button target, logical width/height and named frames. A frame name matches the button's already-computed text/accessibility name. A known frame replaces its ordinary paint; an unknown later name falls back to ordinary native button painting. The initial target must be a scoped component button with a matching frame before live commit. The View retains the original runtime/Taffy identity, adds fixed logical surface dimensions (width constrained by its parent), and owns the attachment until removal/replacement. No new ordinary-document primitive or self-authorizing executable field is added.

Only filled rectangles, circles and closed polygons with RGB colors are accepted. The guest receives no renderer/resource handles, clip-stack operations, transforms, glyphs, images or paint callbacks. The host clips every frame to the surface and existing document viewport, uniformly scales/centers its geometry, restores its transform/clip state, applies disabled/hover/pressed colors and draws a visible keyboard-focus ring inside the surface. The host's rectangular surface is the hit area; arbitrary shape hit testing and pointer/drag protocols are outside this proof.

The semantic anchor is an ordinary Button with computed Complete task/Reopen task naming and one checked completion event. It has no extra wrapper focus stop. Custom pixels do not replace the native role/name/actions. Showing/hiding uses existing visibility; removal clears drawing metadata with presentation, focus and semantic data. Reload, failed candidates, navigation and close use EX2's existing grant/worker lifetime.

## Run on Windows

Prerequisites: the repository GNU Rust environment, installed `wasm32-unknown-unknown` target, cached pinned dependencies and an unlocked desktop for native checks. Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0 retain the established versions. Host/guest packages are excluded from default workspace membership and keep separate lockfiles.

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex4\verify.ps1 -Offline
cargo build --offline --locked -p json-browser --features ex4
& .\target\debug\json-browser.exe --ex4-local examples/task-status-ex4.json target/ex4-components/default.wasm component-slot taskLabel taskDone
```

Omit offline flags if dependencies need fetching. The driver copies only public source/WIT/manifests/lockfile, including the EX2 WIT dependency, into a fresh isolated guest directory. It builds and encodes release A/B components, inspects their actual interfaces, runs the existing EX2 engine/event proofs with each, paints both frames through Vello CPU and checks an unchanged standalone host hash. Expect no imports, composition/drawing exports, nonzero different A/B frame `rgb_sum` values and `PASS isolated custom drawing A/B host_sha256=...`. Generated files stay under ignored `target/`.

Close and restart the **same native executable** with `target/ex4-components/variant-b.wasm` to compare visuals without rebuilding. Its CLI is `--ex4-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY`. JSON cannot choose the executable path. The `ex4` feature includes `ex2`; ordinary builds retain their existing normal dependencies.

The later [EX8 package slice](../../docs/planning/finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md) adds `--ex4-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY`. Its unchanged version-1 [manifest](../../docs/LOCAL_MODULE_PACKAGES.md) selects `json-browser:ex4/drawing@0.1.0`; the host also checks actual EX2 composition compatibility before executing either description. F5/Ctrl+R can replace compatible A/B packages in one browser session. Failed metadata/byte/description/attachment checks preserve the running component and drawing. Raw-component mode above retains its session snapshot.

### Explicit checks

Run required default and all-feature workspace checks from [AI guidance](../../docs/ai/README.md). Also run the explicit EX2 host checks because its preflight now accepts an already-compiled component, plus:

```powershell
cargo fmt --manifest-path experiments/ex4/host/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex4/host/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex4/host/Cargo.toml --target-dir target
cargo build --offline --locked --manifest-path experiments/ex4/host/Cargo.toml --target-dir target
cargo fmt --manifest-path experiments/ex4/guest/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex4/guest/Cargo.toml --target wasm32-unknown-unknown --target-dir target/ex4-guest --all-targets --all-features -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex4/guest/Cargo.toml --target-dir target/ex4-guest --all-features
```

The driver supplies real guest A/B builds and executable behavior; native guest unit execution has zero cases. The [acceptance record/manual checklist](../../docs/planning/finished/ex4-custom-drawing/EX4-Acceptance.md) distinguishes automated pixel/regression tests, agent-observed native checks and optional user repeats.

## Bounds and limits

| Resource | Bound |
| --- | --- |
| Ordinary component bytes | 8 MiB |
| Each guest store | 100,000 fuel across initialization, call and canonical cleanup; 64 KiB Wasm stack |
| Each store's memory/tables/instances | Two memories of at most 16 MiB; two tables of 4,096 elements; eight core instances |
| Drawing description | 16 KiB UTF-8 before JSON parsing |
| Logical width and height | Each 32..512 |
| Frames / geometry | 1..4 unique names; at most 64 commands and 256 polygon vertices in total |
| Coordinates / radius | Finite coordinates within -2,048..2,048; radius 0..2,048 |
| Frame names / local target ID | At most 128 UTF-8 bytes without controls / 1..64 ASCII letters, digits, underscore or hyphen |

Each frame is nonempty; rectangle bounds must increase and polygons need at least three points. Geometry may exceed surface bounds, but cannot extend its paint or hit authority. Frame selection reads computed button text, adding no engine reads/subscriptions. Existing event execution adds EX2's one-second deadline/10 ms epoch cancellation checks and retains actual worker occupancy until matching completion.

These guest/admission limits are not whole-process memory, compiler or filesystem wall-time caps. Strings are lifted before size acceptance; path buffers are bounded per frame but allocated by painting. Native Windows acceptance does not establish other platforms/readers, alternate native DPI, deliberate long-guest responsiveness, arbitrary interactive canvases, persistent guest state, GPU/3D, distribution/hardening or a stable SDK. No later work starts automatically.
