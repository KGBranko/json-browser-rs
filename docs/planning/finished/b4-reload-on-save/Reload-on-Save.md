# Reload on save

Finished on 5 December 2026. Launch with `--watch FILE.json` to watch one local document. If it is invalid at startup, the browser shows the error and waits for a corrected save. A successful reload has the same state and focus behavior as Refresh. A later invalid edit keeps the live application usable. Navigating away ends the watch.

## Verification

- On a malformed startup file, the Windows watch window showed the error and retained the file address. Saving a valid counter cleared the error and displayed the counter in the same window. Launching the same malformed file without `--watch` returned exit code 1 and identified the file.
- The extracted internal Windows x64 preview from `c0984ad` passed the same startup, correction and subsequent reload checks. Its ZIP matched the SHA-256 sidecar (`47e1736df96da78d58d50245a95b0a52f9b5a5cdc4bde6f47836ce6d4716b58d`). All 424 file hashes matched the manifest, and the executable matched the build metadata (`e75b2d7ff13cece3c2b2da452db9492c0f4e508fa98a6a73d7aea066f385ebf7`).
- On Windows, changing the example button label on disk updated it in the open window. Saving invalid JSON showed error details. The previous button still incremented the counter. Replacing the document by rename with valid JSON restored the corrected button at its authored count and cleared the error.
- Workspace formatting, all-target Clippy and the build passed. The workspace tests reported 193 passes and one existing manual API fixture skipped. Headless checks covered coalescing saves, avoiding repeated errors, manual refresh during a pending save, navigation away and local-only command arguments.

## Optional manual repeat

1. Copy [hello.json](../../../../examples/hello.json) to a scratch file. From the repository root, run `cargo run --locked -p json-browser -- --watch PATH_TO_COPY`.
2. Change the button text from `Increase count` to `Add one` and save. The open window should show the new label within about half a second.
3. Remove the final brace and save. An error should appear, and the previous button should still increment the count.
4. Restore the brace and save. The error should clear and the counter should restart at zero.
5. To repeat the startup check, close the window and remove the final brace again. Launch the same command with the broken file. Restore the brace and save. The waiting page should give way to the counter in the same window.
