# Inspect element

## Windows verification

- Used native pointer presses and releases in a temporary document. Picking a button displayed its type, authored ID and the two state keys read by its label and enabled bindings. Its counter stayed at zero.
- Started a second pick and pressed Escape. The previous selection remained visible. A normal click then incremented the counter exactly once.
- Picked the counter's text label. Its details showed the `count` read and omitted the ID line because the label had no authored ID. **Show state** returned to the current JSON.

## Headless verification

A regression uses the reading journal to check a repeat's collection, its row's conditional field read and cleanup after removing the selected row.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/inputs.json`. Choose **Inspect state**, then **Pick element**, then click **Increase count**. Expect type `button`, ID `increment`, and no binding reads. The counter should still be zero.
2. Choose **Pick element** again and press Escape. Click **Increase count** normally. The counter should advance to one.
3. Choose **Pick element** and click the counter text. Expect type `text`, ID `counter`, and a read of `count`. Choose **Show state** to return to the JSON.
