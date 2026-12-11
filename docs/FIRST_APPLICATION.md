# Write your first application

This tutorial uses the default browser, without a server or extension build.
With the portable Windows preview, open PowerShell in the extracted folder and
remember the executable's absolute path before changing to your author directory:

```powershell
$browser = (Resolve-Path .\json-browser.exe).Path
```

No Rust or Python is needed for that path. If working from the source checkout,
use the [README setup](../README.md#setup) to build it with Rust 1.99.0 instead:

```powershell
cargo build --locked --workspace
$browser = (Resolve-Path .\target\debug\json-browser.exe).Path
```

Keep this terminal open. The commands below use `$browser` from either setup.
The [portable preview guide](preview/README.md) explains archive identity and the
separate Windows/human trial; it is not a claim of accepted release readiness.

## Create and validate

For suggestions while typing, open the repository folder in VS Code and try an example page. A separate author directory can use the same [offline editor setup](JSON_FORMAT.md#editor-completion). Include `/counter.json` in its `fileMatch` list for this tutorial.

Create an empty directory anywhere you normally keep application files. Save
the following as `counter.json` there, using UTF-8:

```json
{
  "version": 1,
  "title": "My first application",
  "state": { "count": 0 },
  "root": {
    "type": "container",
    "layout": { "padding": 24, "gap": 12 },
    "children": [
      { "type": "text", "text": "My counter", "style": { "fontSize": 28 } },
      { "type": "text", "text": ["concat", "Count: ", { "state": "count" }] },
      { "type": "button", "text": "Add one", "onClick": { "action": "add", "path": "count", "value": 1 } }
    ]
  }
}
```

From that new directory, validate and run your local file:

```powershell
& $browser --validate .\counter.json
$LASTEXITCODE
& $browser .\counter.json
```

Expect `Valid document: ...counter.json` and validation exit **0**, then a native
window showing Count: 0. Click Add one or Tab to it and press Enter/Space: the
number increases. The text expression reads `count`; the action writes that
same state key. Ordinary clicks update the existing runtime nodes.

`--validate FILE` reads one local file with the browser's existing protocol
parser. It does not create a window, instantiate the engine, access application
storage, fetch URLs/images or execute guests. It does not check whether assets
exist, an HTTPS request will succeed, a module is authorized, a package/WIT
contract matches or the application works well at runtime.

| Exit | Meaning |
| --- | --- |
| 0 | Version-1 grammar and references are valid |
| 1 | The local file could not be read/decoded, or its JSON/grammar/references are invalid |
| 2 | Incorrect command arguments or a non-local/unsupported source |

HTTPS URLs are not fetched by this command. Use an actual local path; prefix a
filename beginning with `--` with `./`. Validation does not modify the document.
Module-bearing documents can pass grammar validation while still needing
[host authorization/package checks](../README.md#opt-in-ex1-local-module-preflight).

## Edit, reload and recover

1. Leave the window open. In the file, change initial `count` from 0 to 10,
   button text to `Add two`, and its action `value` from 1 to 2. Save the file.
2. Run `--validate .\counter.json` again. Expect exit 0. Press F5 or Ctrl+R in
   the browser. Expect Count: 10 and Add two; activating it gives Count: 12.
3. Add `"unsupported": true` beside the first text node's `"text"` field. Run
   validation. Expect exit 1 with the filename, a `root`/child property path and
   the unknown field's name. JSON punctuation errors also show line/column when
   the parser can provide them.
4. Press F5 with the invalid file still on disk. Expect readable load-error
   feedback while the existing Count: 12 document remains usable. Address still
   identifies the live source. Copy details and Dismiss are browser controls.
5. Remove the unsupported field, save and validate again. Expect exit 0. Reload
   the browser: the error clears and the new document starts at Count: 10.

Run `& $browser --watch .\counter.json` to repeat these steps with automatic
reload on save. You can also launch with the unsupported field already in the
file. The window shows the error, then opens the counter when you fix it and save. Each successful
reload/navigation starts a new instance and resets focus, scrolling and unsaved
state. This counter has no `persist` declaration, so closing/reopening also uses
its authored defaults. Selected local persistence is demonstrated below.

## Try the reading journal

Copy [reading-journal.json](../examples/reading-journal.json) into your new
directory. It has no external assets or siblings to copy. Validate and run it
with the same commands, replacing the filename.

Input, number and textarea `label` values provide accessible names. The journal also uses
ordinary text nodes for visible field captions; no new layout/control feature
is needed to show them.

- Type a title in New book and activate Add book. Its record starts unfinished
  with zero pages read and empty notes. The draft stays in the field for the next entry.
- Enter a whole number in **Pages read**. Letters leave the current value in place.
- Edit a Book title or Reading notes. Mark Finished, then enable Hide finished
  books: that row disappears and the finished/total count remains accurate.
  Turn the filter off to show it again. Remove book deletes its record.
- Close and reopen the **same file path**. Its `persist: ["books"]` restores
  titles, page counts, notes, finished flags and removals. The draft and filter use authored defaults.
  Moving the file gives it a different storage identity. Selected data saves
  automatically; the application does not rewrite its own JSON source.
- **Reset saved journal** asks before replacing your books and notes. Cancel keeps
  your edits. OK restores the authored starter book and removes the saved
  snapshot. The session-only draft and filter keep their values. Turn the filter
  off if it hides an authored record.

For disposable testing, set `JSON_BROWSER_DATA_DIR` to an empty test folder
before launching. A changed incompatible collection schema can make an old
snapshot unusable; the browser reports that and retains authored defaults.
See [persistence rules](JSON_FORMAT.md#persistent-application-state-m12).

## Find the next reference

| Task | Reference |
| --- | --- |
| Choose controls, actions and expressions | [Version-1 JSON format](JSON_FORMAT.md) |
| Understand validation, authorization and reload | [Architecture and local validation](ARCHITECTURE.md#local-document-validation-p15) |
| Load/save tasks through an HTTPS API or local development session | [Existing task API](../README.md#task-api-m11); [portable local API exercise](preview/README.md#local-api-exercise-python-required-separately) |
| Write a guest or change the Rust browser | [Contributor paths](../CONTRIBUTING.md#where-to-change-things) |
| Inspect this batch's test evidence | [Planning index](planning/README.md) |

Document `version: 1` identifies the grammar, independently of application data
snapshots, package manifest versions and experimental WIT versions. Existing
supported syntax retains its documented meaning; unknown syntax and versions
reject. Accepted breaking changes require a documented version/contract decision
and migration notes in the affected reference and eventual release notes. The
[compatibility policy](../CONTRIBUTING.md#issues-pull-requests-and-compatibility)
does not promise a stable Rust SDK or compatibility between different WIT/package
versions.
