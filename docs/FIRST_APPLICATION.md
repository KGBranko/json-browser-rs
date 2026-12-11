# Write your first application

Turn a page of text into a working counter. Then use a reading journal to see what the browser saves between launches. You'll need a text editor and one terminal. The first build can take a while. Once the window opens, editing JSON requires no compilation.

## 1. Open a simple page

If you already see **Hello World** from the [README](../README.md#build-and-run), [start editing](#2-change-the-text-and-layout).

Otherwise, follow [Setup](../README.md#setup) and stay in the repository root. Copy [simple-page.json](../examples/simple-page.json) to your own file and launch it with automatic reload. Use PowerShell on Windows. In a Linux shell, replace the first line with `cp -n examples/simple-page.json my-counter.page.json`.

```powershell
if (!(Test-Path my-counter.page.json)) { Copy-Item examples/simple-page.json my-counter.page.json }
cargo run --locked -p json-browser -- --watch my-counter.page.json
```

The browser shows **Hello World** above a sentence. Keep it open. The command uses the terminal until you close the window. If you already have a `my-counter.page.json`, the copy step leaves it alone. Use a fresh name throughout to start over.

If you have the [internal Windows archive](preview/README.md), work in its extracted folder. Use the same copy command and replace `cargo run --locked -p json-browser --` with `& $browser` in every command, using the variable from the README at the archive root.

## 2. Change the text and layout

Open **my-counter.page.json** in your editor. The `root` container stacks its two `children` vertically.

1. Change `Hello World` to `My counter` and save. The heading changes in the open window.
2. In `layout`, change `padding` from `12` to `24` and `gap` from `8` to `20`. Save again. Both lines move away from the edges and the space between them grows.

If you see an error, check the quotes, commas and brackets, then save again. The last working page stays usable until the next valid save.

## 3. Add a button and an action

Open [hello.json](../examples/hello.json) alongside your file in the editor. Its `counter-label` reads a number from `state` and its `increment-button` adds one to that number. Use the same pattern in **my-counter.page.json**.

1. Above `"root"`, add `"state": { "count": 0 },` to give the page a starting value.
2. Replace the second line's text string with `["concat", "Count: ", { "state": "count" }]`. This joins a label and the current value.
3. Put a comma after the second child. Add the button below as the third child and save. Its `onClick` action writes to the same `count` that the label reads.

Here is the complete file to compare or paste.

```json
{
  "version": 1,
  "title": "My first application",
  "state": { "count": 0 },
  "root": {
    "type": "container",
    "layout": { "padding": 24, "gap": 20 },
    "children": [
      { "type": "text", "text": "My counter", "style": { "fontSize": 28 } },
      { "type": "text", "text": ["concat", "Count: ", { "state": "count" }] },
      { "type": "button", "text": "Add one", "onClick": { "action": "add", "path": "count", "value": 1 } }
    ]
  }
}
```

Choose **Add one** twice. You should see **Count: 2**. You can also use **Tab** to focus the button and **Enter** or **Space** to activate it.

Change the button text to `Add two`, its action's `value` to `2` and the initial `count` to `10`. Save. The page starts again at **Count: 10** because this counter only keeps state for the current session. Click **Add two** once to reach **Count: 12**.

Close the browser window to return to the terminal. To compare with the original counter, run `cargo run --locked -p json-browser -- examples/hello.json`, try **Increase count**, then close it.

## 4. Save a book and restart

The [reading journal](../examples/reading-journal.json) adds one important line near the top, `"persist": ["books"]`. The browser automatically saves changes to that collection separately from the JSON file. The draft title and filter are outside the list.

```sh
cargo run --locked -p json-browser -- examples/reading-journal.json
```

1. Type `Dune` in **New book** and choose **Add book** once. The draft stays in the field. On a fresh journal the progress changes to **Finished: 0 / 2**. Scroll past **The Rust Book** to the new entry.
2. Check **Finished** on **Dune**. Scroll back up and check **Hide finished books**. The filter hides the saved row while the draft still says `Dune`. The progress reads **Finished: 1 / 2**.
3. Close the window completely. Run the same command again from the same directory.
4. **New book** is empty and **Hide finished books** is off. Scroll down again. **Dune** is back with **Finished** checked.

Page counts and notes also belong to a book. To clean up, choose **Remove book** on your test entry. **Reset saved journal** replaces *all* saved books with the starter book after confirmation.

If the book is missing, check that you opened the same file path and used the same data directory. Moving a local file gives it a new storage identity. See [persistence rules](JSON_FORMAT.md#persistent-application-state-m12).

## Optional practice

### Open a live application

Copy the link address for the [dashboard](https://2doworx.com/json-browser/dashboard.json), [conference site](https://2doworx.com/json-browser/conference.json) or [registration form](https://2doworx.com/json-browser/registration.json). In JSON Browser, press **Ctrl+L**, paste the URL and press **Enter**.

On the dashboard, mark a task **Done** and select **Open**. Reopen the same URL after a restart. The task stays done and the filter resets, just like in the journal. The [Fold 27 guide](../examples/showcase/README.md#make-a-copy) explains how to edit your own copy.

### Make your own counter remember

Add `"persist": ["count"],` just above `"state"` in your counter and save it. Close the journal, then run the watch command from step 1 again. Click the button, note the number, close the window and run the same command. Expect the last number you saw. This is the same rule the journal uses for `books`.

### Recover from an invalid edit

With the counter running in watch mode, add `"unsupported": true,` just before `"type"` inside the first text child. Save. The error names the unknown field and the button still works. Remove the field and save again. The error clears. Without `--watch`, use **F5** or **Ctrl+R** after each save. Opening a different document ends the watch.

### Check the file without a window

Close the browser, then run the validator. A valid file prints `Valid document` and its path. Try the unsupported edit again, validate, then repair the file and recheck.

```sh
cargo run --locked -p json-browser -- --validate my-counter.page.json
```

| Exit | Meaning |
| --- | --- |
| 0 | Version-1 grammar and references are valid |
| 1 | File read, UTF-8, JSON or validation error. Check the property path or line and column. |
| 2 | Incorrect arguments or an unsupported source. Use a local path. |

`--validate` reads the file without opening a window, changing storage, fetching URLs or running extensions. Add `--assets` to check local asset paths. Network behavior, [module authorization and package compatibility](../README.md#opt-in-ex1-local-module-preflight) need separate checks.

## Find the next reference

| Task | Reference |
| --- | --- |
| Choose controls, actions and expressions | [Version-1 JSON format](JSON_FORMAT.md) |
| Understand validation, authorization and reload | [Architecture and local validation](ARCHITECTURE.md#local-document-validation-p15) |
| Load and save tasks through an API | [Task API](../README.md#task-api-m11) and [portable local API exercise](preview/README.md#local-api-exercise-python-required-separately) |
| Write a guest or change the Rust browser | [Contributor paths](../CONTRIBUTING.md#where-to-change-things) |

Document `version: 1` identifies the grammar, independently of application data
snapshots, package manifest versions and experimental WIT versions. Existing
supported syntax retains its documented meaning; unknown syntax and versions
reject. Accepted breaking changes require a documented version/contract decision
and migration notes in the affected reference and eventual release notes. The
[compatibility policy](../CONTRIBUTING.md#issues-pull-requests-and-compatibility)
does not promise a stable Rust SDK or compatibility between different WIT/package
versions.
