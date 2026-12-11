# Middle-click autoscroll

## Verification

On 6 December 2026 the Windows release build displayed the two-arrow marker on the local conference preview at 125% display scaling. The native pointer test released the wheel button, paused near the anchor, moved down at two distances, returned to the anchor and reversed direction. Moving farther increased the distance travelled during equal intervals. A second middle click, a left click and Escape each stopped scrolling.

A headless interaction test covers the neutral zone, time-based motion, speed, reversal, sleeping at the top boundary and a document that fits the window. Formatting, Clippy, tests and builds passed for the workspace, including the all-feature configuration. Native interaction was exercised on Windows.

## Optional manual repeat

1. Open a long document or run `cargo run --release --locked -p json-browser -- examples/scrolling.json`. Make the window short enough that a scrollbar appears.
2. Click and release the mouse wheel inside the document. Expect a fixed two-arrow marker and a vertical arrow cursor. The page should stay still near the marker.
3. Move below the marker and hold the pointer still. The page should continue scrolling down. Move farther away to speed up or above the marker to scroll up.
4. Click the wheel again or press Escape. The marker should disappear and moving the mouse should no longer scroll the page.
