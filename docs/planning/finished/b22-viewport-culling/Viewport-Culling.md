# Skip offscreen drawing

The browser preserves paint order and skips offscreen work before submitting paths and glyphs to Vello. The document still owns every row, so keyboard focus and accessibility can reach controls outside the viewport. [Architecture](../../../ARCHITECTURE.md)

## Packing list benchmark

Windows, 6 December 2026. A release build drew the [packing list](../../../../examples/packing-list.json) at its scroll midpoint into a 960 × 640 pixel buffer at 100% zoom and 1× DPI. Each iteration changed the middle item's name and packed state and synchronized the view before starting the timer. The timer covered document painting and rasterization. It excluded edits, layout, browser chrome, native surface transfer and display presentation.

The baseline ran at `da9af99` with the benchmark added. Both versions ran twice on the same machine, with four warm-up frames followed by 31 timed frames per size per run. Each range spans the results of those two runs. Paint counts are per frame.

| Rows | Median before (ms) | Median after (ms) | p95 before (ms) | p95 after (ms) | Nodes visited | Nodes submitted before → after |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 | 0.560–0.564 | 0.549–0.552 | 0.661–0.663 | 0.670–0.673 | 41 | 33 → 33 |
| 50 | 3.098–3.285 | 0.651–0.675 | 4.138–4.174 | 0.994–1.182 | 665 | 561 → 37 |
| 250 | 14.987–15.127 | 0.940–0.953 | 16.018–16.354 | 1.226–1.403 | 3,265 | 2,761 → 37 |
| 1,000 | 57.730–58.152 | 2.053–2.297 | 61.425–62.824 | 3.075–3.171 | 13,015 | 11,011 → 37 |

Repeat from the repository root with the project Rust toolchain.

```powershell
cargo test --release --locked -p json-browser --bin json-browser packing_list_render_benchmark -- --ignored --nocapture --test-threads=1
```

## Interaction checks

- Workspace formatting, Clippy with warnings denied, builds and tests passed. The default configuration passed 223 tests and the all-feature configuration passed 278. The release benchmark runs separately from the normal test suite.
- The headless regression compares every output pixel against a full paint at the top, middle and bottom, with a browser-bar offset, scrollbar, focused editor and an open dropdown. It covers 75%, 100% and 150% zoom with display scales of 1×, 1.25× and 1.5× across the three configurations.
- A native Windows trial used an isolated profile and the controls example with 55 text rows inserted between **Completed** and **Priority**. Mouse-wheel scrolling moved the document. Focusing the offscreen dropdown brought it fully into view. Zooming from 100% to 75% changed its height from 47 to 35 physical pixels, and resetting restored its original height. Escape preserved **Normal**. End followed by Enter committed **High** and retained focus. Focusing **Completed** scrolled back to the checkbox.

## Optional manual repeat

1. Run `cargo run --locked -p json-browser -- examples/scrolling.json`. Make the window short enough to show a scrollbar. Scroll between the top and bottom using the wheel and scrollbar. Text and buttons should appear as they cross either edge.
2. Press Ctrl+= twice for 150% zoom. Tab to **Increase after scrolling** and press Enter. The button should scroll into view with a focus outline. Return to the top and check that the count increased. Ctrl+0 should restore 100%.
3. Open `examples/controls.json` with Ctrl+O. Tab to **Priority** and press Space, End and Escape. The summary should still show **normal**. Repeat with Enter in place of Escape. The summary should show **high**, the popup should close, and **Priority** should keep keyboard focus.

The Windows native interactions above passed under UI Automation. Repeating them by hand is optional. This run did not exercise another desktop platform or measure end-to-end frame latency.
