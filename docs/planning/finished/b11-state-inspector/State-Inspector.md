# Document state inspector

**Inspect state** opens a read-only panel for the active tab. Longer JSON has page controls. **Hide state** closes the panel.

## Verification

- Exercised the native Windows source build with two temporary documents in an isolated profile. A button incremented a counter that had no visible document binding. The panel showed the new count, then showed a field edit alongside it. Switching tabs showed only the selected document's state. Switching back showed the edited values.
- Reloaded the document with a long string. The panel showed the new default count and its first page. Paged forward to the end of the string, stepped back, and closed the panel.
- A headless regression covers page boundaries inside Unicode strings, writes to unbound state, equal-value writes and a multi-page value shrinking to one page.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/inputs.json`. Choose **Inspect state**. The panel should show `count`, `name` and `note`.
2. Click **Increase count** and edit the Name field. The JSON should show the incremented count and the text you typed.
3. Open a new tab. The panel should show the demo's state. Switch back to the inputs tab to see your edited values, then choose **Hide state**.
