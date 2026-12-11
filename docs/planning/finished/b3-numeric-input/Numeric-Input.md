# Numeric input

Finished on 5 December 2026 in the internal source build. Each book in the [reading journal](../../../../examples/reading-journal.json) stores pages read as a nonnegative whole JSON number. Older saved books start at zero and retain their titles, notes and finished flags.

## Verification

- In the native Windows journal, typing 42 replaced the initial zero. With the digits selected, typing a letter preserved 42 and its selection. Typing 7 replaced it, Ctrl+Z restored 42, and restarting the browser restored 42 from the isolated profile.
- Headless tests covered invalid and overflowing paste, leading zeros, deletion, undo/redo, stable layout IDs and older saved journals. The workspace passed formatting, all-target Clippy, build and 191 tests. One existing manual API fixture was skipped.
- Packaged Windows upgrade: the previous preview (`54c5da1`) saved a custom title, notes and Finished flag in an isolated profile. The extracted `b5a8a1b` preview reopened the journal at the same document path with all three values intact and pages read at zero. After setting it to 42 and restarting, the UI showed the original data and 42. The saved JSON stored 42 as a number.
- Internal Windows x64 GNU release ZIP SHA-256 matched its sidecar (`1eca0893d52c47fc52d4cac557477711433ecd0880b3c7c06e9f27e05a7f8092`). The extracted executable matched `BUILD-INFO.json` (`a5c33dd45ef2bf80da6caeed170dbee52bb1c614b82cdff96b9facb8b3ded1de`). The trial ran locally on Windows.

## Optional manual repeat

1. Run `cargo run --locked -p json-browser -- examples/reading-journal.json` from the repository root.
2. Select **Pages read**, press Ctrl+A and type `42`. Press Ctrl+A, type `x` and check that 42 stays selected. Type `7`, then press Ctrl+Z. The field should show 42 again.
3. Close the window and run the same command. The same book should show 42.
