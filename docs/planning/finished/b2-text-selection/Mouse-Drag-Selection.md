# Mouse drag selection

Finished on 5 December 2026 in the source build after the internal P1 preview. A left-button drag selects text in the field where it starts. Moving backward preserves the direction of the selection. Notes support both explicit newlines and visually wrapped lines.

## Verification

- **Workspace:** Windows x64 GNU formatting, all-target Clippy and the default build passed. The workspace tests reported 189 passed and one existing manual fixture ignored.
- **Editor regressions:** Pointer presses, moves and releases in a title and multiline notes produced the expected ranges. The copy shortcut placed exactly the selected text in the test clipboard. Typing replaced only that range, and undo restored the original value, anchor and focus. Releasing over another control kept the selection in its original field. Dragging alone triggered no application binding evaluations.
- **Native Windows:** In the Notes field of `examples/textarea.json`, real mouse input selected “First line” followed by the newline and “Seco” in both directions. Typing X replaced the range. Ctrl+Z restored the full value and Windows UI Automation reported the restored selection. Copy was checked with the isolated test clipboard. Other desktops were outside this run.

## Optional manual repeat

1. Run `cargo run --locked -p json-browser -- examples/textarea.json`.
2. Drag from the beginning of “First line” into “Second line”. Repeat from the same endpoint back to the beginning. Both gestures should highlight the same text.
3. Press Ctrl+C, type X, then press Ctrl+Z. Only the highlight should be replaced. Undo should restore the original notes with the range selected.
4. To inspect the copy, press End to collapse the selection and then Ctrl+V. The pasted text should include the selected newline.
