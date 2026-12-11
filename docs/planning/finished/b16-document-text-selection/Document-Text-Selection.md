# Document text selection

Finished on 5 December 2026 in the Windows source build from the working tree at `4cca67f`. Dragging within one document `text` element selects a range for copying. The selection belongs to the view and works with literal text and text bound to state.

## Verification

- The native Windows build displayed the same highlight when dragging across the “Multiline notes” heading in either direction. The tested region contained 2,426 highlight pixels after each drag and zero after clicking the margin.
- The headless browser test dispatched Ctrl+C and checked the exact Unicode substring in an isolated clipboard across soft wraps and an authored newline. Cut and Paste left the read-only text intact. Clicking outside or replacing the bound text cleared the selection. The native clipboard round trip was skipped.
- Workspace formatting, all-target Clippy with warnings denied, and the build passed. The full workspace test run with loopback access passed 207 tests with one existing manual fixture ignored.

## Manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/textarea.json`. Narrow the window until the instructions below “Multiline notes” wrap.
2. Drag across two lines of the instructions and press Ctrl+C. Click in Notes and paste. The pasted words should match the highlight, with no newline at the visual wrap. This step checks the system clipboard on your desktop.
3. Drag over the same instructions in reverse. The same words should highlight. Click the page margin to clear the highlight.
