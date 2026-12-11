# History scroll position

Back and Forward remember where the reader left each visit within a tab. Fresh navigation and Refresh start at the top. The previous-session file continues to store document locations and the selected tab.

## Verification

- In a native Windows window, focused an offscreen link, followed it, and scrolled to an offscreen control on the destination. Back restored 994.2 logical pixels on the first document. Forward restored 202.2 on the second.
- Shortened the first file before returning to it. Back clamped to its new maximum of 144.2 logical pixels. Forward still restored 202.2. Measurements came from the native renderer.
- A headless regression covers independent offsets for two visits to the same file, a failed Back, a destination that now fits in the viewport, and Refresh.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/scrolling.json`. Scroll down and note the first visible row.
2. Use Open to load `examples/reading-journal.json` in the same tab. Scroll to a different position. If the journal fits, reduce the window height.
3. Choose Back, then Forward. Each document should return to the position you left. Choose Refresh to reopen the current document at the top.
