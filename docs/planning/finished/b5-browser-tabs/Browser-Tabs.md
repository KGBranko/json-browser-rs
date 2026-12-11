# Browser tabs

Finished on 5 December 2026 in the source build. New tab opens the embedded demo with Address focused. Select a numbered tab title to switch, or cycle through the tabs with Ctrl+Tab and Ctrl+Shift+Tab. Close tab returns to a neighbor. Closing the last tab exits the window.

## Verification

- On native Windows, two tabs retained different session-only field edits. The first tab returned to its measured scroll offset of about 293 logical pixels. Both tabs traversed their own Back/Forward histories. Clicking the numbered titles and using the keyboard switched the active document. Closing one tab kept the other usable, and closing the last one exited normally.
- Headless tests verified that switching retained the live document generation, edit and scroll offset. With identical request IDs in two tabs, a background completion advanced only its origin tab. A late completion for a closed tab was ignored after opening another tab.
- Saving a watched file in the background updated its tab title while the foreground tab stayed selected. Windows UI Automation exposed the current-tab label. Formatting, all-target Clippy and the workspace build passed, with 195 tests passed and one existing manual API fixture skipped. The browser also compiled with all optional features and test targets enabled.
- Tabs are session-only. The existing document persistence rules apply to saved application data. Opening the same document twice gives two live instances that share its on-disk snapshot.

## Internal Windows ZIP

The Windows x64 release ZIP was built from clean commit `ffb3351`. Its SHA-256 matched the companion checksum (`01b75f97d95409fba23d65873a8f6e13de4457af61b569d50dc2dad8b749363b`). All 424 entries in `SHA256SUMS` matched after extraction. The executable SHA-256 matched `BUILD-INFO.json` (`7d43553d205b541ea70006639f8fcf470f8bca0c4f904ea95204241c991ed241`).

On Windows, the extracted executable opened, switched and closed tabs through the visible controls and keyboard shortcuts. Two tabs retained independent edits and Back/Forward histories, and the first tab returned to its scroll offset of 293.22 logical pixels. Closing the last tab exited with code 0.

## Optional manual repeat

1. Run `cargo run --locked -p json-browser -- examples/inputs.json` in the repository root. Change Name from Ada to Alpha. Shorten the window and press Page Down to scroll.
2. Press Ctrl+T. Use Open to load `examples/task-manager.json` and then `examples/scrolling.json`. Back should return this tab to the task manager.
3. Click the first tab. Check its scroll position, then scroll up to confirm the name still reads Alpha. Back should be disabled in this tab.
4. Press Ctrl+Tab and use Forward. The second tab should return to the scrolling example. Close it and check that Alpha is still present in the first tab.
