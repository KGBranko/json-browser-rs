# Document zoom

Tested on 5 December 2026 in the Windows source build based on `663862a`. Ctrl++ or Ctrl+= enlarges the current document, Ctrl+- reduces it and Ctrl+0 returns it to 100%. Zoom stays with the open tab through switches, navigation and reload.

## Verification

- On native Windows, zoomed an editable form from 100% to 150%. The field grew to 1.5 times its original height. The address and New tab controls kept their original screen bounds. A physical click near the bottom of the enlarged button incremented its counter once. Dragging over the field text and typing replaced the selection, and Ctrl+Z restored the original value.
- Opened a second tab at 100%, reduced it to 75% and switched in both directions. Each tab retained its own zoom. Ctrl+0 restored the second tab's original field height.
- A headless regression at 125% display scaling and 150% document zoom verified layout width, a rendered button pixel, pointer hit testing, stable document identity and zoom after reload. Formatting, workspace Clippy, build and tests passed. The workspace suite had 197 passes and one existing ignored fixture.

## Internal Windows ZIP

The Windows x64 release ZIP was built from clean commit `138acec`. Its SHA-256 matched the companion checksum (`5bfc723c9d827e9f2ddae5adcef1765cc984b21f61943d0f53d0ee524a547d49`). The extracted executable matched the SHA-256 in `BUILD-INFO.json` (`a9509a59c5e3a88f3b5f363e47875be789b73631ba2494ff8e17cc510804dde4`). All 424 file hashes in the manifest matched.

The extracted executable passed the native Windows checks above in a fresh profile. At 150%, clicking, drag selection, replacement and undo worked. The address and New tab controls kept their size. Switching tabs preserved 150% and 75%, and Ctrl+0 restored the second tab to 100%.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/inputs.json`. Press Ctrl++ twice. Expect 150% in the window title, larger form controls and the usual address bar size.
2. Scroll to the Name field, drag across Ada and type a replacement. Press Ctrl+Z to restore Ada. Click **Increase count** and check that the counter advances once.
3. Press Ctrl+T to open the demo and Ctrl+- to reduce it to 75%. Ctrl+Shift+Tab should return to the form at 150%. Press Ctrl+Tab, then Ctrl+0. The demo should return to its original size.
