# Browser bookmarks

Finished on 5 December 2026 after the internal P1 preview. The browser saves the committed document location and its title in the local profile. The Bookmarks panel lets the user reopen, rename or remove that entry. Saving the same location again selects the existing bookmark and preserves its name.

## Verification

On Windows x64 GNU with Rust 1.99.0, workspace formatting, the default build and all-target Clippy passed. Workspace tests passed with default features (187 passed, one existing manual fixture ignored) and all features (242 passed, three existing manual fixtures ignored). All-feature Clippy passed. The transport fixtures ran with local socket access.

The headless bookmark regressions covered an unsubmitted address edit, duplicate saves, multiple locations, restart, narrow-window controls, stale edits from another window, invalid names and a damaged bookmark file. Opening a malformed document preserved the live instance and history. Loopback bookmarks required an active session for the saved origin. Opening an EX1 bookmark applied ordinary validation and a successful reopen dropped the old grant.

Windows UI Automation exercised the default build in two native browser processes using one disposable profile. The journal was saved and renamed, then reopened by its new bookmark name after restarting on Hello. Removal produced an empty panel and an empty persisted list. Linux native bookmark interaction was outside this run.

## Optional manual repeat

1. From the repository root, set `JSON_BROWSER_DATA_DIR` to an empty test directory and run `cargo run --locked -p json-browser -- examples/reading-journal.json`.
2. Choose **Bookmarks → Save current** or press **Ctrl+D**. Edit **Bookmark name** to “Books to read” and choose **Rename**.
3. Close the window. Using the same data directory, run `cargo run --locked -p json-browser -- examples/hello.json`. Choose **Bookmarks**. “Books to read” should appear and **Open bookmark** should open the reading journal.
4. Choose **Bookmarks → Remove**. The panel should show “No bookmarks” and the journal should stay open.
