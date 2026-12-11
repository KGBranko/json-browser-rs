# Last action

Each tab keeps one button action in memory. Long strings use previews, collection insertions and removals show row counts, and host requests report dispatch. Opening the inspector after a click shows the recorded entry.

## Windows verification

- Activated an increment button with the inspector closed, then opened it. The entry named the button and action and showed `count: 0 → 1`.
- Set the same count to one and saw **No change**. Clicked a button that attempted to add one to the maximum unsigned 64-bit integer and saw the numeric overflow error.
- Picked the increment button using the mouse. The count stayed at one and the failure entry remained visible. A new tab started with an empty entry. Returning to the original tab restored its entry.

## Headless verification

A regression checks the before and after values for a repeated record and its removal by a button inside that same record.

## Optional manual repeat

1. From the repository root, run `cargo run --locked -p json-browser -- examples/inputs.json`.
2. Click **Increase count**, then **Inspect state**. Expect `Last action · increment · add · count: 0 → 1`.
3. Choose **Pick element** and click **Increase count** again. The counter and Last action should stay the same.
4. Open a new tab. Last action should say **None yet**. Switch back to see the increment entry again.
