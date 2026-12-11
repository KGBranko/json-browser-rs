# Recent documents

Recent lists the last five successfully loaded local files for this browser profile, newest first. Opening a listed file moves it to the top. Files with the same name show their full paths.

## Verification

- Exercised the native Windows source build with an isolated profile. The empty menu showed “No recent documents”. Opening Alpha and Beta placed Beta first. Choosing Alpha reopened it in the current tab and moved it to the top.
- Closed and relaunched the browser, then reopened Alpha from Recent. After editing a field, selecting the moved Beta file showed “Document load failed”. Alpha stayed selected with its edit intact, and the menu retained its order.
- A headless regression covers five-entry eviction and repeated opens of the same path.

## Optional manual repeat

1. Make two temporary copies of `examples/inputs.json` called `Alpha.json` and `Beta.json`. From the repository root, run `cargo run --locked -p json-browser` and open both files in that order.
2. Click **Recent**. Beta should appear first. Choose Alpha, close the browser, and start it again. Recent should now list Alpha first.
3. Reopen Alpha, edit its Name field, and move the temporary Beta file. Choose Beta from Recent. Expect a load error with Alpha still selected and the Name edit intact.
