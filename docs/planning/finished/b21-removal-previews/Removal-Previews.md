# Removal previews

The [packing list](../../../../examples/packing-list.json) previews **Remove packed** through the [confirmation syntax](../../../JSON_FORMAT.md#preview-a-removal).

## Verification

Windows, 6 December 2026, working tree based on `80262bb`.

- Workspace formatting, Clippy with warnings denied, builds and tests passed. The default configuration passed 222 tests with one existing fixture ignored. The all-feature configuration passed 277 with three existing fixtures ignored. Each optional browser feature compiled individually. The CLI validated the packing list.
- In the native packing list, Windows UI Automation marked Map as packed. The dialog reported **1 of 2 items will be removed** and listed **2. Map**. Cancel kept both rows. Reopening and choosing OK removed only Map. With zero matches, the dialog reported zero and dismissal kept the list.
- With nine packed items, native dialogs showed the total and all names on two pages. Cancel on the final page kept all nine items. Repeating the review and accepting the final page removed all nine.
- Engine and browser tests cover current labels, blank-label fallback, key-only previews, invalid label fields, stale approvals, single execution, empty matches and pagination. Other native desktops were not exercised.

## Manual repeat

1. Run `cargo run --locked -p json-browser -- examples/packing-list.json` from the repository root. On Linux the native confirmation dialog requires Zenity.
2. Check **Packed** beside **Map**, then click **Remove packed**. Expect **1 of 2 items will be removed** with **2. Map** as the only listed item.
3. Choose **Cancel**. Both rows should remain. Click **Remove packed** again and choose **OK**. Only Water bottle should remain.
4. Click **Remove packed** once more. Expect a count of zero. Dismiss the dialog and check that Water bottle is still there.
