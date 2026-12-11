# Document alerts

The version-1 `alert` button action shows a native information dialog. Its `message` can be literal text or a document text expression, including a reference to the activated repeat row. See the [action syntax](../../../JSON_FORMAT.md#action) and [controls example](../../../../examples/controls.json).

## Verification

Tested on Windows on 6 December 2026 in the working tree based on `32be3a8`.

- Workspace formatting, Clippy with warnings denied and the workspace build passed. Default tests passed 211 with one existing manual fixture ignored. With all features enabled, Clippy and the build passed, and 266 tests passed with three existing manual fixtures ignored. Each optional browser feature also compiled individually.
- The built CLI validated the controls example. Headless regression tests checked the clicked row, current state, disabled activation, single consumption, missing or invalid fields, and the absence of writes, persistent subscriptions and layout work.
- In the native Windows controls example, activating **Show priority** opened a modal dialog titled **JSON Browser — Document alert** with the text **Current priority: normal** and an **OK** button. After dismissal the parent window accepted input. Selecting **High** and pressing Space on the focused button displayed **Current priority: high**. Windows UI Automation drove the application controls and targeted key events exercised Space activation. Win32 controls supplied the observed dialog text and confirmation button. Other desktops and screen-reader speech were not exercised.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/controls.json`. On Linux, install Zenity for native message dialogs.
2. Click **Show priority**. Expect **Current priority: normal**. Dismiss the dialog.
3. Choose **High** in **Priority**. Focus **Show priority** and press Space. Expect one dialog reading **Current priority: high**. After dismissal, the priority should still be **High**.
