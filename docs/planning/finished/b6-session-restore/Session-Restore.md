# Restore previous session

Finished in the Windows source build on 5 December 2026, based on `5fc8272`. Close the window to save its tab list. On the next launch, choose **Restore previous session**. The command replaces an untouched startup demo or appends the documents to tabs already in use. Each restored tab opens a fresh document instance.

## Verification

- In the native Windows browser, opened Alpha, Beta and Gamma, selected Beta, closed the window and restarted with the same isolated profile. Restore showed Alpha, Beta and Gamma in order, with Beta active.
- Moved Alpha before restarting. Restore showed Beta first and selected, followed by Gamma. The notice named Alpha. With Beta missing instead, Alpha became active and Gamma remained usable. When two surviving tabs are equally close to the missing selection, the earlier one wins.
- With all three files missing, the window stayed open and offered another attempt. Returning Beta to its original path and choosing Restore again opened Beta.
- A headless regression covers snapshot order, duplicate locations, the selected index and rejection of an invalid index. Workspace formatting, Clippy, tests and build passed. The native restart checks used local documents on Windows.

## Internal Windows ZIP

The internal Windows x64 release was built from clean commit `7358ad8`. The ZIP matched its SHA-256 sidecar (`2e649816d80250e0483898196f01a01f80c41181c82d0e312c47ba2ca22149e9`). The extracted executable matched its build metadata (`18841903f7b1d7c206c55f8c1686ebf8d4967c5d3d3c1c4ebf1544e807ebc0ad`). All 424 entries in the file manifest matched.

The extracted executable passed all four native Windows restart scenarios above in a fresh profile, including retry after all three files were missing.

## Optional manual repeat

1. In PowerShell at the repository root, run `$env:JSON_BROWSER_DATA_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())`. Run `cargo run --locked -p json-browser -- examples/hello.json`.
2. Press Ctrl+T, then use Open to load `examples/inputs.json`. In a third tab, open a disposable copy of `examples/scrolling.json`. Select the middle tab and close the window with the title-bar close button.
3. In the same terminal run `cargo run --locked -p json-browser` and choose **Restore previous session**. Expect three tabs in the same order with the inputs document active.
4. Close the window again, rename the disposable scrolling file, and repeat step 3. Expect the first two tabs in order, the inputs tab selected, and a notice naming the missing file.
