# M10 — Static native images and icons

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Date:** 17 October 2026.  
**Status:** Complete. M11 remains unstarted. Changes are uncommitted.

## Delivered scope

- Added strict `image` nodes with literal source, explicit logical width/height, centered contain/cover and existing visibility/background bindings. Validation covers initial documents and append/repeat templates before engine allocation.
- Kept source metadata in the headless engine and image I/O/decoding/cache/painting in the browser. Existing runtime/Taffy nodes and exact actual-read subscriptions survive image completion and ordinary state updates.
- Added static PNG/JPEG/WebP decoding on one background worker, including alpha premultiplication and orientation. The existing Vello CPU backend renders shared pixels; small raster icons use this same path.
- Applied local-relative and same-origin HTTPS source rules. HTTPS reuses M8 TLS/public-DNS/no-redirect/no-proxy restrictions and bounded response reading with an image MIME allowlist.
- Bounded encoded sources to 8 MiB, decoded images to 4,194,304 pixels/8192 per dimension, and each document cache to 32 MiB/128 entries including failures. HTTPS has the existing 10-second total timeout. Only one image request is admitted at a time.
- Cached identical literal sources, kept stable placeholders for loading/failure/overflow, released unreferenced cache entries and rejected stale document completions. Successful reload/navigation starts a new cache; failed document loading preserves the live one.
- Added a task-manager icon/banner, a focused [image demo](../../../../examples/images.json) and small deterministic raster fixtures. The oversized PNG fixture deliberately contains only an oversized dimension header and invalid empty pixel payload: its dimension rejection occurs before pixel decoding. The APNG fixture exercises animation rejection.

See the [format contract](../../../JSON_FORMAT.md) and [architecture](../../../ARCHITECTURE.md) for details.

## Automated verification

All required checks passed on the workspace-local Windows GNU Rust 1.99.0 toolchain:

```powershell
. .\scripts\use-local-rust.ps1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo clippy --workspace --all-targets --features ex1 -- -D warnings
cargo test --workspace --features ex1
cargo build --workspace --features ex1
```

The default suite passed **103 tests**; the opt-in suite passed **118 tests**, with the existing manual native EX1 acceptance fixture ignored. That historical fixture was not repeated for M10. Cargo used `--offline` after the new decoder dependency was fetched; incremental compilation was disabled for these checks to avoid sandbox hard-link warnings. The initial sandboxed test run stalled at loopback HTTPS fixtures; the complete suites passed with loopback access outside that sandbox. One earlier build attempt could not replace the executable while the native smoke window was open; the build passed after closing it.

Eight new regressions cover strict image/template validation; PNG/JPEG/WebP decode/alpha and invalid/truncated/oversized/APNG rejection; local/same-origin policy; one decode for repeated sources; contain/cover pixel output and stable failure pixels; unchanged engine metrics/geometry/layout on completion; stable Taffy IDs across completion/state updates; image-root sizing across viewport changes; cache byte/entry admission; removed-source cleanup; background thread execution; stale-document completion; and controlled HTTPS MIME/redirect/compression/declared and streamed size limits. Existing TLS, timeout, DNS, navigation/history, selective binding and reference-app workflow tests also passed. These are headless tests, including software rasterization into pixels and controlled TLS sockets; they are not native GUI observations.

Markdown structure/local links and `git diff --check` also passed.

## Observed native evidence

The default native Windows browser opened `examples/images.json` and visibly rendered the transparent task icon, the full letterboxed contain image and centered/cropped cover image. Missing, oversized and APNG sources kept gray boxes. Clicking the counter changed 0 to 1 while images stayed usable. Maximize/restore retained correct image rendering; F5 reset the counter and reloaded images. The window closed normally. A second native session opened the reference task manager, visibly rendered its icon/banner, and changed Hide completed tasks to Show completed tasks through the existing filter control.

Debug output showed **5 source attempts, 2 successful decodes, 148,096 retained bytes** for the demo: its two banner nodes shared one decode. Image completions retained layout pass count 1 and text measure count 27. The counter click recomputed exactly one binding and allocated/removed no runtime nodes. Refresh created a fresh document/cache as intended. Logs under ignored `target/m10-*.log` are disposable diagnostics; the durable observations and counts are recorded here.

Native evidence covers the Windows PNG demo. JPEG/WebP, controlled HTTPS and allocation/cache-failure cases have headless coverage. A public HTTPS deployment, other platforms and alternate DPI settings were not observed. No sustained slow-network native interaction claim is made. The worker and event loop are separate; a superseded image can occupy the one worker until it completes/times out. Decoder allocation limits are guards where supported, not an OS process-memory ceiling. Cache keys are literal strings, and failures/capacity rejection do not retry automatically.

## Manual testing handoff

**Setup:** From the repository root, use stable Rust and the README prerequisites. If using this checkout's provisioned toolchain, first run `. .\scripts\use-local-rust.ps1`. Enable optional instrumentation and launch:

```powershell
$env:JSON_BROWSER_DEBUG = '1'
cargo run --bin json-browser -- examples/images.json
```

| Steps | Expected result | Status |
| --- | --- | --- |
| Open the image demo. Compare the two banner boxes. | Small icon has transparent surroundings; contain shows all three cards with spare space, cover fills its box and crops the sides without stretching. | Observed natively; optional repeat. |
| Inspect the three failure boxes and click Counter. | Missing, oversized and animated sources retain gray placeholders; counter increments normally. | Observed natively; optional repeat. |
| Inspect debug output after loads and one counter click. | Five attempts, two decodes, 148096 retained bytes; image completion does not add layout/shaping work. Counter change recomputes only its binding. | Observed logs; optional repeat. |
| Maximize, restore and press F5. | Image aspect ratios remain correct; refresh restores Counter: 0 and loads a fresh bounded cache. | Observed natively; optional repeat. |
| Close, then run `cargo run --bin json-browser -- examples/task-manager.json`. | The task icon and three-card banner appear above the task overview; existing task controls remain usable. | Observed icon/banner and filter interaction natively; full reference-app workflow also passed headlessly. Optional repeat. |
| Optionally narrow the window and scroll through the image demo. | Image rows wrap; boxes stay within the container; cover remains clipped and the document scrolls. | User repeat optional; native narrow-layout check remains pending. Headless layout/render regressions passed. |

For an optional hosted check, serve the JSON and `assets/` directory from a public HTTPS origin with correct Content-Types, then open that JSON URL in the browser. Relative same-origin images should load; a cross-origin image should stay a placeholder with a diagnostic. This deployment check was not performed and is not a substitute for the controlled TLS/source-policy tests.

## Scope boundary

No SVG, animation, icon registry/font, dynamic image source expressions, HTML/WebView, extra rendering backend, server actions, persistence or M11 work was added. EX1 remains opt-in and separate.
