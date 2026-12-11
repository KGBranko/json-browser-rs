# Document links

## Windows verification

Used two temporary local documents in an isolated profile. Windows UI Automation reported the link as a hyperlink. A physical click and Enter on the focused link each loaded the sibling document. Back returned to the origin. Ctrl+click opened the sibling in a background tab while the origin remained selected. Both tabs had independent history. A missing link showed a load error and preserved an unsaved edit.

## Headless verification

Checked disabled links, changing a bound label, emitting the authored destination, and rejecting malformed destinations. With an HTTPS document as the origin, Ctrl+click resolved a relative link against the remote directory and rejected a Windows file path. The workspace HTTPS fixtures exercise the shared network loader.

## Optional manual repeat

1. Run `cargo run --locked -p json-browser -- examples/links.json` from the repository root. The **Text inputs** link should show `inputs.json` beside its label.
2. Click the link and choose Back. Tab to **Text inputs** and press Enter. Both activations should open the inputs document in the current tab.
3. Go Back and Ctrl+click **Scrolling example**. The links document should stay selected. Select the adjacent tab to see the scrolling document.
