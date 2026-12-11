# Named styles

Version-1 documents can define a style once and use it on multiple nodes through `styleRef`. The [format reference](../../../JSON_FORMAT.md#named-styles) describes inline overrides, null colors, validation and binding precedence.

The [reading journal](../../../../examples/reading-journal.json) shares `fieldLabel` across four field captions. The [task manager](../../../../examples/task-manager.json) shares `sectionHeading` between “Task overview” and “Edit your tasks”. Both retain their original sizes and colors.

## Verification

Finished on 6 December 2026 in the Windows working tree based on `34ee1f2`.

- Workspace formatting, all-target Clippy with warnings denied, all workspace tests (209 passed, one existing manual fixture ignored) and the workspace build passed. The full test run used loopback access for the existing HTTP fixtures.
- Both examples passed the built browser's `--validate` command. Comparing the complete example documents to their previous revisions after resolving references and defaults yielded the same values. Focused headless tests cover partial overrides, explicit null, unused invalid definitions, missing references, repeat and append content, and dynamic binding precedence.
- Windows UI Automation measured the native “New book” and “Book title” captions before and after changing the shared font size from 16 to 22 in a watched journal copy. Both rectangles grew from 22 to 32 pixels high. Missing-reference rejection was checked headlessly. Its watch-mode error and recovery below were not repeated natively.

## Optional manual check

From the repository root in PowerShell, copy the journal to a temporary file and launch watch mode.

```powershell
$journal = Join-Path $env:TEMP ("journal-" + [guid]::NewGuid() + ".json")
Copy-Item examples/reading-journal.json $journal
cargo run --locked -p json-browser -- --watch $journal
```

1. In a text editor, change `styles.fieldLabel.fontSize` in the copy from 16 to 22 and save. “New book”, “Book title”, “Pages read (whole number)” and “Reading notes” should all grow. The page title stays at its original size.
2. Change one caption's `styleRef` to `missing` and save. The browser should display the path and missing name while the last valid journal remains usable.
3. Restore `fieldLabel` and save. The error should clear. Close the window and delete the temporary JSON file.
