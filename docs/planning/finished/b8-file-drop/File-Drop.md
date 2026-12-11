# Open a dropped file

Tested on 5 December 2026 in the Windows source build based on `4cca67f`. Drop one local JSON document onto the browser to open and select it in a new tab.

## Verification

- Dragged a malformed JSON file from Windows Explorer onto an edited tab. The browser displayed the attempted filename and parse error. The same tab stayed selected, retained its unsaved text, and accepted further edits after the error was dismissed.
- Dragged a valid file onto that window. The second tab opened with the dropped document title and path. Switching back showed the original unsaved edit.
- Dragged two selected files together. The browser asked for one file and kept the original tab and its edit. A headless regression also checked that the whole batch was rejected and the live document generation stayed the same.
- Workspace formatting, Clippy, tests and build passed. The suite had 198 passes and one existing ignored fixture. Native drag gestures were exercised on Windows.

## Optional manual repeat

1. In PowerShell at the repository root, run `cargo run --locked -p json-browser -- examples/inputs.json`. Edit the Name field.
2. From Explorer, drag `examples/hello.json` onto the window. Expect a new, selected Hello World tab. Click the inputs tab and check the edited name.
3. Create a disposable `broken.json` containing just `{` and drag it onto the inputs tab. Expect the filename and a parse error. Dismiss the error and keep editing the same name.
