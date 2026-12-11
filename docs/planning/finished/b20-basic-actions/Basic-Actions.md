# Basic form and list actions

The [packing list](../../../../examples/packing-list.json) exercises ten version-1 button actions. The [format reference](../../../JSON_FORMAT.md#state-and-structural-actions) gives their syntax and scope.

## Verification

Windows, 6 December 2026, working tree based on `a7da991`.

- Workspace formatting, Clippy with warnings denied, tests and builds passed. The default configuration passed 219 tests with one existing fixture ignored. The all-features configuration passed 274 with three existing fixtures ignored. Each optional browser feature compiled individually. The CLI validated the example.
- Headless engine tests exercised atomic assignments and rollback, row defaults and arithmetic, copy independence, boundary moves, stable sorting including mixed numeric representations, bulk updates, confirmed removal, surviving row IDs and rejection of invalid declarations.
- Browser tests activated row-scoped focus and copy through document controls. An in-memory clipboard recorded exactly one write of **1 × Map**, zero reads, and preservation of its previous content when an oversized copy failed.
- Windows UI Automation exercised **Clear entry**, **Add one**, **Reset quantity**, **Rename**, **Duplicate**, **Move up**, **Sort by name**, **Pack all**, and confirmed **Remove packed**. It checked the focused row, quantities, order and final empty list. System clipboard contents and other native desktops were outside this run.

## Manual repeat

From the repository root, run `cargo run --locked -p json-browser -- examples/packing-list.json`. The example starts fresh each time. Linux uses Zenity for the removal confirmation.

1. Type **Tent** and change the new quantity to **4**. Click **Clear entry**. The name clears and the new quantity returns to **1**.
2. Click **Add one** on Water bottle, then **Reset quantity**. The quantity changes from **2** to **3**, then to the schema default of **1**.
3. Click **Rename** on Map and type a new name. Focus should move to that row's name field. Click **Copy item** on the same row and paste into the New item field. Expect its quantity, a multiplication sign and the edited name. This step exercises the system clipboard.
4. Click **Duplicate** on either row, edit the copy, and use **Move up** or **Move down**. Only the copy's name should change, and moving at a list edge should leave the order intact. **Sort by name** puts the names in ascending order.
5. Click **Pack all** and uncheck one item. Click **Remove packed** and choose **Cancel**. All rows should remain. Repeat and choose **OK**. Only the unchecked row should remain.
