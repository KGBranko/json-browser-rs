# Reopen closed tab

Tested on 5 December 2026 in the Windows source build based on `4cca67f` with the file-drop changes present. Ctrl+Shift+T reopens one closed tab in the current window. The previous-session file contains only open tabs.

## Verification

- In a three-tab Windows window, closed the middle tab with an unsaved field edit, 125% zoom, a nonzero scroll offset and documents on both sides of its navigation history. Moved its source file before pressing Ctrl+Shift+T. The same text and scroll offset (234.58 logical pixels) returned at 125%, between the original neighbors. After returning the file, Forward and Back opened the expected documents.
- Closed two tabs in succession. Only the most recent one reopened, and a second shortcut press left the tab count and selection intact. Closing the last tab exited normally.
- A headless regression covers replacing the retained tab and preserving it if the browser cannot reconnect the document loaders. Workspace formatting, Clippy, tests and build passed.

## Optional manual repeat

1. At the repository root, run `cargo run --locked -p json-browser -- examples/hello.json`. Press Ctrl+T. In the new tab use Open to load `examples/inputs.json`, then `examples/scrolling.json`. Choose Back to return to the inputs.
2. Change the Name field, press Ctrl+= to zoom to 125%, and scroll down. Close this tab with Ctrl+W. The original Hello World tab should be active.
3. Press Ctrl+Shift+T. The inputs tab should return at the same scroll position and zoom. Scroll up to check the edited name, then choose Forward to return to the scrolling document.
