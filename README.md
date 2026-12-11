# JSON Browser

JSON Browser runs desktop applications written in JSON. A single file can describe a form, connect its fields to a list, and choose which edits survive a restart. The Rust runtime opens local files and HTTPS documents in a native window.

**Source preview** · [v0.1.0-preview.1 release notes](RELEASE_NOTES.md) · Rust 1.99.0

[Setup](#setup) · [Build and run](#build-and-run) · [First application](docs/FIRST_APPLICATION.md) · [More screenshots and source](#explore-fold-27)

![JSON Browser showing the Fold 27 conference site with the event date, navigation and Halle Nord in Vienna](docs/screenshots/conference.jpg)

**Try the live demos** · [Conference site](https://2doworx.com/json-browser/conference.json) · [Production dashboard](https://2doworx.com/json-browser/dashboard.json) · [Registration form](https://2doworx.com/json-browser/registration.json)

Copy a link address above. In JSON Browser, press **Ctrl+L**, paste the URL and press **Enter**. A regular web browser shows the JSON source.

## Start locally

**[Write your first application](docs/FIRST_APPLICATION.md)** in a text editor and a native browser window. Start with two lines of text, turn them into a counter, then see which edits survive a restart. All three examples run locally without a server.

| Example | What to try |
| --- | --- |
| [Simple page](examples/simple-page.json) | Edit the heading and increase the space between the lines. |
| [Counter](examples/hello.json) | Click **Increase count** and see how a button changes a label. |
| [Reading journal](examples/reading-journal.json) | Add and finish a book. Restart to see the book return and the filter reset. |

## Setup

Install Git and [rustup](https://rustup.rs/). The repository pins Rust 1.99.0, rustfmt and Clippy. The first build may download the toolchain and locked dependencies.

- **Windows x64.** The tested GNU setup uses matching MinGW tools. For an MSVC setup, install Visual Studio Build Tools with Desktop development with C++ and the Windows SDK. The [contributor guide](CONTRIBUTING.md#setup-and-first-check) covers both setups.
- **Linux.** An earlier revision ran on Ubuntu 24.04.5 x86_64 with Xfce and Xorg. The [Linux setup record](docs/planning/finished/p1-developer-preview/P1.9-Linux-Verification.md#build-and-environment) lists the desktop packages used in that trial.

Use the instructions and examples from the same checkout. If you downloaded `v0.1.0-preview.1`, follow the README and tutorial inside that release. Its examples predate this walkthrough.

Open a terminal in the repository root, or clone the repository with the following commands.

```sh
git clone https://github.com/KGBranko/json-browser-rs.git
cd json-browser-rs
```

## Build and run

From the repository root, copy the simple page once so your edits leave the examples intact. In PowerShell, run the following commands. In a Linux shell, use `cp -n examples/simple-page.json my-counter.page.json` for the first line.

```powershell
if (!(Test-Path my-counter.page.json)) { Copy-Item examples/simple-page.json my-counter.page.json }
cargo run --locked -p json-browser -- --watch my-counter.page.json
```

Cargo builds and opens the browser. When **Hello World** appears, leave the window open. Edit `my-counter.page.json` in your text editor and save to see changes immediately. **[Continue with the first edit](docs/FIRST_APPLICATION.md#2-change-the-text-and-layout)**. The terminal becomes available again when you close the window.

Open the repository folder in VS Code for offline completion and diagnostics in example pages and `*.page.json` files. Other editors work too. See [editor setup](docs/JSON_FORMAT.md#editor-completion).

## Try the reading journal

For a complete app, close any running example and run these commands from the repository root. The first checks the document and the second opens it.

```sh
cargo run --locked -p json-browser -- --validate examples/reading-journal.json
cargo run --locked -p json-browser -- examples/reading-journal.json
```

In **New book**, enter a title and choose **Add book**. Scroll to the new book, mark it **Finished**, then select **Hide finished books** to filter it out. Close the window and run the second command again. The book reappears with **Finished** still checked because the journal saves its books and resets the filter.

To try images, navigation and same-origin API requests, open the [task manager](examples/task-manager.json) and follow the [local API setup](#local-api-development).

## Explore Fold 27

Fold 27 is a fictional design conference in Vienna. [View all three full-page previews](examples/showcase/index.md) or [copy the JSON and artwork](examples/showcase/README.md#make-a-copy) to build your own version.

**[Conference site](https://2doworx.com/json-browser/conference.json)** · Choose **Program** to jump to the schedule or narrow the window to see the columns stack. [View source](examples/showcase/conference.json)

**[Production dashboard](https://2doworx.com/json-browser/dashboard.json)** · Mark the poster proof **Done** and watch the total and progress bar update. [View source](examples/showcase/dashboard.json)

![Fold 27 dashboard showing task totals, progress and filters above the editable production list](docs/screenshots/dashboard.jpg)

**[Registration form](https://2doworx.com/json-browser/registration.json)** · Choose the €180 pass, pick a workshop and type a fictional name. The badge updates as you type. The demo saves a local draft and makes no booking. [View source](examples/showcase/registration.json)

![Registration form showing the name Ada Ink and the Print workshop on a sample Fold 27 pass](docs/screenshots/registration.jpg)

## Portable Windows preview

This release contains source only. The [archive guide](docs/preview/README.md) and [build recipe](docs/BUILD_WINDOWS_PREVIEW.md) describe a separate internal Windows trial.

## Open other documents

To build the whole workspace and open the task manager, run these commands from the repository root. Standard Rust installations need no helper. Maintainers with an existing workspace-local GNU toolchain in `.tools/` can enable it in PowerShell with `. .\scripts\use-local-rust.ps1` before building.

```powershell
cargo build --locked --workspace
cargo run --locked -p json-browser -- examples/task-manager.json
```

Open any local document by passing its path:

```powershell
cargo run -p json-browser -- C:\path\to\document.json
```

While authoring a local document, add `--watch` to reload it when you save.

```powershell
cargo run --locked -p json-browser -- --watch .\examples\hello.json
```

If the file is invalid at launch, the window shows the error and waits for a corrected save. Later invalid saves keep the last working page interactive. Each successful reload resets session-only state and restores declared persistent data. Opening another document ends the watch.

Pass an HTTPS URL to open a live document directly.

```powershell
cargo run --locked -p json-browser -- https://2doworx.com/json-browser/dashboard.json
```

Serve UTF-8 JSON with `Content-Type: application/json` (or an `application/*+json` type), without compression. HTTPS loads run in the background with a 10-second request timeout and 2 MiB body limit. A compact browser status area shows document loading/errors; the title and stderr retain diagnostics. Redirects, URL credentials/fragments, invalid certificates and non-public network destinations are rejected. System proxies are not used.

With no argument, the compiled-in hello demo opens from any working directory. After building, double-click `target\debug\json-browser.exe` to launch it. Relative CLI paths resolve from the launching directory. An invalid local document on an ordinary launch exits with code 1, as does rejected CLI source syntax. HTTPS startup shows the hello demo while loading and retains it if fetching or validation fails.

| Example | Demonstrates |
| --- | --- |
| [dynamic.json](examples/dynamic.json) | Targeted subtree insertion/removal |
| [scrolling.json](examples/scrolling.json) | Scrolling, clipping and clamping |
| [inputs.json](examples/inputs.json) | Keyboard focus and shared editable state |
| [textarea.json](examples/textarea.json) | Multiline notes, line navigation, selection and single-line comparison |
| [controls.json](examples/controls.json) | Checkbox/select labels, keyboard interaction, disabled and hidden controls, and an alert showing the selected priority |
| [packing-list.json](examples/packing-list.json) | Focus and copy from a row, reset a form, change quantities, duplicate or reorder items, and update or remove several items together |
| [images.json](examples/images.json) | Static native images, contain/cover, shared decoding and failure placeholders |
| [task-manager.json](examples/task-manager.json) | Interactive application with keyed records |
| [task-manager-help.json](examples/task-manager-help.json) | Local navigation and a return link |
| [task-manager-ex1.json](examples/task-manager-ex1.json) | Opt-in local calculation with an explicit last-calculated snapshot |

## Validate a local document

```powershell
cargo run --locked -p json-browser -- --validate examples/reading-journal.json
# After building:
& .\target\debug\json-browser.exe --validate .\examples\reading-journal.json
& .\target\debug\json-browser.exe --validate --assets .\examples\reading-shelf.json
```

Exit 0 means version-1 grammar/references are valid; 1 means a read/UTF-8/JSON or
validation failure; 2 means incorrect arguments or a non-local/unsupported source.
Errors include the source and useful property paths. Validation creates no window,
engine, storage session, network client or guest runtime. Add `--assets` to check
local resource paths, including files supplied through fragment props. Host
authorization, package/WIT compatibility and application behavior have separate checks.
See the [authoring tutorial and recovery steps](docs/FIRST_APPLICATION.md).

## Task API (M11)

When opened over HTTPS or in the explicit local development mode below, the task manager's **Load tasks** and **Save tasks** use the same-origin `api/tasks` endpoint. Loading replaces tasks with the server snapshot; saving sends the current tasks and maps only the acknowledgement. Loading disables both buttons, and failures show inline feedback while preserving tasks. Local/embedded documents cannot send application requests. Requests use a 10-second timeout, 2 MiB body/response bounds and M8's public-network/TLS restrictions, with no cookies, custom headers or automatic retries.

The standard-library [reference API](examples/serve_task_api.py) serves the examples and keeps tasks in memory until its process exits:

```powershell
python examples/serve_task_api.py --bind 127.0.0.1 --port 8080
```

For ordinary browsing, serve the endpoint and examples through the same public HTTPS origin (for example, an existing TLS reverse proxy forwarding the origin's root to this process). Direct TLS is also supported with `--cert CERT.pem --key KEY.pem --bind ADDRESS --port PORT`. Publicly trusted certificates and public destination rules still apply. This reference server has no authentication or durable storage. [Combined Windows acceptance](docs/planning/finished/m8-m13-application-features/Acceptance.md) recorded a temporary public HTTPS run; no production deployment is claimed.

### Local API development

With that Python server running, launch the **default browser** from a second terminal:

```powershell
cargo run --locked -p json-browser -- --dev-loopback http://127.0.0.1:8080/task-manager.json
```

The launch URL explicitly selects one HTTP loopback origin. Use a literal address (`127.0.0.1` or `[::1]` with a server bound to IPv6); hostnames such as `localhost`, private-network addresses, credentials, fragments and port zero are rejected. The browser shows **Development mode** with the authorized origin only after the starting document successfully commits. Load/Save tasks and relative images/help links now use this exact origin, with the ordinary byte/time/type limits, no proxies, no redirects and no cookies/authentication. Keep JSON references relative; absolute HTTP references remain invalid document syntax.

Refresh, help/Back and failed navigation retain active authority. Successfully opening a local file or public HTTPS document revokes it; Back cannot restore it. Relaunch explicitly to start a new development session. An initial load failure retains the demo without authorizing it; fix the server/document and relaunch. Ordinary launches still reject HTTP loopback.

Selected application data uses a separate development storage identity: scheme, literal address, effective port and normalized document path. Query strings are ignored, matching HTTPS storage. The grant is never saved. Changing port/address/path selects separate data; restarting with the same explicit launch can restore selected state. See the [P1.6 verification and manual checklist](docs/planning/finished/p1-developer-preview/P1.6-Local-API.md).

## Controls and document lifecycle

| Control | Behavior |
| --- | --- |
| Mouse wheel/trackpad | Scroll the document vertically |
| Middle click | Start vertical autoscroll. Move above or below the arrow marker to scroll, farther to go faster. Click again or press Escape to stop. |
| Right-hand scrollbar | Drag the proportional thumb or click the track to move a page; hidden when content fits |
| PageUp / PageDown | Scroll 90% of the document viewport; an open select keeps its input |
| Home / End outside editors/selects | Go to the document start/end |
| Tab / Shift+Tab | Move focus and reveal the focused control |
| Enter / Space | Activate a button/checkbox or open/commit a select once on release |
| Click / Enter on a document link | Follow its destination in the current tab. Ctrl+click opens it in a background tab beside the current one |
| Left/Right, Home/End | Move the caret by cluster or visual line boundary |
| Enter in textarea, Up/Down | Insert LF or move between visual lines |
| Ctrl+Home/End | Move to the start/end of an editable value; Shift extends selection |
| Shift, Ctrl+A | Extend selection or select all; Super+A is supported where exposed |
| Backspace / Delete | Delete selected text or an adjacent cluster |
| Ctrl+C / X / V | Copy selected document text, or copy/cut/paste in the focused editor. Super equivalents where exposed |
| Ctrl+Insert / Shift+Delete / Shift+Insert | Alternative copy/cut/paste shortcuts |
| Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z | Undo / redo in the focused text field; Super equivalents where exposed |
| Escape | Clear focus |
| F5 / Ctrl+R | Reload the current document; Super+R is supported where exposed |
| Ctrl+F / Super+F | Find in the current page. Enter and Shift+Enter move through matches while the query field has focus. Escape closes Find and keeps the reading position. |
| Ctrl+L | Focus and select the browser address; Super+L is supported where exposed |
| Open / Ctrl+O | Choose a local JSON application with a native file picker; Super+O is supported where exposed |
| Drop a file from Explorer | Open one local JSON document in a new tab. If it fails to load, the current tab shows the error and keeps its edits. |
| Ctrl+D / Super+D | Save the current document location and show Bookmarks |
| New tab / Ctrl+T | Open the embedded demo in a new tab with the address field focused |
| Tab title / Ctrl+Tab / Ctrl+Shift+Tab | Select a tab by title or cycle forward/backward |
| Close tab / Ctrl+W | Close the current tab. Closing the last tab exits the window |
| Ctrl+Shift+T | Reopen the most recently closed tab in its original position, including edits, zoom, scroll position and Back/Forward history. Available while the window is open |
| Recent | Reopen one of the last five local documents in the current tab. The list survives a restart |
| Inspect state | See the current tab's live state as read-only JSON. Use Previous page and Next page for longer documents, or Hide state to close |
| Section link warnings (inside Inspect state) | Locate a broken heading target by its JSON path and link label. Next warning cycles through additional findings. Reload after fixing the page |
| Pick element (inside Inspect state) | Click a document element to see its type, authored ID if present, and current binding reads. Escape cancels the pick. Show state returns to the JSON |
| Last action (inside Inspect state) | See which document button last ran in this tab, its action, and the result. A state write shows its old and new values or **No change** |
| Enter in address field | Open the entered local path or HTTPS URL |
| Back / Forward / Refresh | Native browser buttons; disabled history buttons are skipped by Tab |
| Copy details / Dismiss | Copy a document-load diagnostic explicitly or hide the browser status area |

Switching tabs preserves each document's live edits, undo history, scroll position, address and Back/Forward history. The tab strip shows the current title and its immediate neighbors. Bookmarks and document storage are shared across tabs.

Use **Ctrl++** (or **Ctrl+=**) and **Ctrl+-** to zoom the current document from 50% to 200% in steps of 25 percentage points. **Ctrl+0** returns to 100%. The window title shows the percentage when zoomed. Each open tab keeps its own zoom, and new or restored tabs start at 100%.

Close the window normally to remember its open documents. On the next launch, choose **Restore previous session** to reopen them in order with the same tab selected. A missing file is skipped and named. If it was selected, the nearest remaining tab becomes active. Each document starts with its usual saved application data.

Text fields update bound state immediately. `input` stays on one line; `textarea` accepts LF, wraps and grows with its content (at least three lines). Editing/navigation reveals its caret through document scrolling. Clicking a field places the caret. Hold the left mouse button and drag in either direction to select text within that field, including across lines in notes. Ctrl+C copies the selection, typing replaces it, and Ctrl+Z restores the text and selection. Focus loss, scrolling and hidden/disabled/removed controls cancel held button activation.

Checkbox labels toggle their boolean value; Enter/Space activates once on release. Select controls show a visible label and chosen option. Click or Enter/Space opens choices; arrows and Home/End move the candidate, Enter/Space chooses and Escape cancels. Closed selects accept arrows/Home/End directly. Longer lists use arrow keys or wheel input; outside clicks dismiss without clicking through. Both controls participate in Tab order and existing visibility/enabled bindings. See the [control contract](docs/JSON_FORMAT.md) and [M13.1 manual checklist](docs/planning/finished/m8-m13-application-features/m13-native-controls/M13.1-Checkbox-and-Select.md). Multiline notes use `textarea`; clipboard shortcuts work in text fields and the address bar; undo/redo is available per text field; native roles, labels, values, focus and actions are exposed through AccessKit. See [accessibility.json](examples/accessibility.json) and the [M13.3 manual checklist](docs/planning/finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md); Windows UI Automation and Narrator were observed.

Drag across a document text block in either direction and press Ctrl+C to copy. A selection can cross wrapped lines within the block. Clicking elsewhere clears it. [Document text selection walkthrough](docs/planning/finished/b16-document-text-selection/Document-Text-Selection.md)

For editable fields, copy/cut/paste uses the focused, visible, enabled editor (including the address field). Copy/cut requires a selection. Paste converts CRLF/CR and Unicode line separators to LF for textarea or spaces for input; tabs become spaces and other unsupported controls are dropped. Empty/control-only text leaves selections intact. Clipboard text and pasted result values are limited to 2 MiB; failures preserve the editor and report title/stderr feedback. See the [clipboard contract](docs/JSON_FORMAT.md) and [manual checklist](docs/planning/finished/m8-m13-application-features/m13-native-controls/M13.2b-Clipboard-Support.md).

Undo/redo restores text edits and caret/selection in the focused input, textarea or address field. Each accepted text event, cut or paste is one step. History survives focus changes, is bounded to 128 changes/4 MiB of retained delta text per view, and is cleared for a field when external writes change it. New document instances start fresh; address Escape cancels its editing history. Application actions and OS clipboard contents are not undone. See the [undo contract](docs/JSON_FORMAT.md) and [manual checklist](docs/planning/finished/m8-m13-application-features/m13-native-controls/M13.2c-Undo-Redo.md).

The browser bar stays above the scrollable document and shares Tab/Shift+Tab navigation with document controls. Address edits are browser state and do not affect application bindings. Enter submits the address; relative local paths resolve from the launching directory. The field returns to the live source during loading or after failure and updates when a new document commits. Escape cancels the address edit. The embedded demo has an empty address.

Document loading and errors appear below navigation without moving focus. Address identifies the live application; Attempted identifies the source being loaded or rejected. Error previews retain the diagnostic's beginning and end. Tab to Copy details and press Enter to copy the live source, attempted source and diagnostic (at most 16 KiB). Dismiss hides the area without changing application data or cancelling a request; a later failure can show it again. Dismissing a focused status button returns focus to Address, and the existing title/stderr diagnostic remains until the next load or recovery. Storage, clipboard and extension diagnostics keep their existing channels. See the [P1.3 evidence and optional manual repeat](docs/planning/finished/p1-developer-preview/P1.3-Load-Feedback.md).

The document reserves a 16 logical pixel strip on the right, so its scrollbar cannot cover controls. The strip remains reserved when content fits; the track and thumb disappear. Dragging retains editor focus, and scrollbar gestures never activate the document underneath. Plain page keys scroll the document with a little overlap; Home/End retain caret/option navigation in focused editors/selects, including the address editor. Modified editing shortcuts retain their existing meanings. Focus loss, cursor departure, close and document replacement cancel a scrollbar drag.

**Bookmarks** saves document locations in the local browser profile. Choose **Save current** or press **Ctrl+D**. Use **Previous** and **Next** to choose a saved location, then **Open bookmark**. To rename it, edit **Bookmark name** and choose **Rename**. **Remove** deletes the selected bookmark. Saving the same location again keeps its existing name.

Following a section link adds one stop to the tab’s history. Back returns to the link and Forward returns to the heading, keeping live edits and expanded sections. Scrolling and Find results add no stops. When moving between documents, Back and Forward reopen each document at the vertical position where you left that visit. If the document is now shorter, scrolling stops at its new bottom. History changes only after success; Refresh adds no entry, and a new navigation clears forward entries. Opening the current source again adds no duplicate entry. Explicitly typing a local path is allowed while viewing a remote document; remote JSON actions remain unable to open local files. Clipboard paste edits the address without opening it; Enter is still required to navigate.

Open uses a single native file picker, starting in the current local document's directory when available. Choose a JSON file or switch to All files. Cancellation keeps the live application, address edit and history; native dialog focus loss still clears focus and held input. Invalid files keep the application and show document-load feedback. A newer load, committed replacement or shutdown makes an outstanding selection stale. Open is a browser gesture, including when viewing HTTPS; documents cannot invoke it. Linux uses `rfd`'s XDG portal integration (a supported desktop portal and libdbus, with Zenity fallback). The [earlier Ubuntu trial](docs/planning/finished/p1-developer-preview/P1.9-Linux-Verification.md) exercised the GTK portal.

The task manager's Task manager help button opens its sibling JSON document. Relative navigate paths resolve from the current file's directory or HTTPS URL. The destination becomes the new reload source; an embedded document needs an absolute path or HTTPS URL. Remote documents can navigate only to HTTPS documents and cannot open local files. Both reference documents can be served together over HTTPS without changing their relative links.

Use `{"type":"link","text":"Help","href":"help.json"}` for a native document link. The browser shows the destination alongside the label. [Try the links example](examples/links.json).

Images use literal sources and explicit dimensions: `{"type":"image","source":"assets/task-icon.png","width":32,"height":32}`. Static SVG and PNG/JPEG/WebP load in the background, preserving aspect ratio with `contain` (default) or `cover`. Local documents use local assets; HTTPS documents use same-origin HTTPS assets. Serve the `assets` directory alongside hosted examples. Missing/rejected images keep a stable placeholder; repeated literal sources share decoding. Raster images allow 8 MiB and 4,194,304 pixels per source. Static SVG allows 512 KiB per source and scales with zoom. Both share a 32 MiB, 128-entry document cache. See the [image contract](docs/JSON_FORMAT.md) and [M10 checks/manual instructions](docs/planning/finished/m8-m13-application-features/M10-Static-Native-Images.md).

Reload/navigation validates and prepares a replacement before switching the live document. Document read/parse/validation failures show browser feedback and retain title/stderr diagnostics, preserving the current page/state and reload source. HTTPS loading leaves the current document interactive; responses from superseded loads are ignored. Success clears feedback, focus and held input. The new instance starts with authored defaults plus valid selected local data. Fresh navigation and Refresh start at the top. Each tab keeps its own history and scroll positions until the tab is discarded. By default, reload is manual.

## Persistent application data (M12)

Documents opt in with a top-level `"persist": ["tasks"]` list of existing state/collection keys. Only selected values are saved, after 250 ms without another selected edit, before successful document replacement and on normal exit. The task manager persists its task collection; drafts, selection, filters and request feedback start from their defaults. Its **Reset local data** button removes the local snapshot and restores the authored tasks. Server Load/Save remain separate explicit actions.

M13.1 adds a `priority` field (`low`, `normal`, `high`) to tasks and the reference API. Older snapshots without it are incompatible and fall back to authored tasks with status. There is no automatic migration.

Storage is isolated by normalized absolute local source path, or HTTPS origin and normalized URL path (query strings share storage). Missing, corrupt or incompatible snapshots use authored defaults; status appears in the window title. A failed save preserves the previous file and live edits, and blocks document replacement. Normal close attempts a final save but still exits if it fails.

Windows defaults to `%LOCALAPPDATA%\JSON Browser\state`; macOS uses `~/Library/Application Support/JSON Browser/state`; Linux uses `$XDG_DATA_HOME/json-browser/state` or `~/.local/share/json-browser/state`. Set `JSON_BROWSER_DATA_DIR` to override the directory. For an isolated local check in PowerShell:

```powershell
$env:JSON_BROWSER_DATA_DIR = Join-Path $PWD 'target\m12-manual-state'
cargo run -p json-browser -- examples/task-manager.json
```

Restart with the same source and directory to restore tasks. Each file is bounded to 2 MiB and replaced atomically from a synced temporary file. Serialization and file I/O are synchronous; slow storage can pause the UI. This is local data storage without migrations, cloud sync, multi-process coordination or crash/power-loss durability guarantees. See the [contract](docs/JSON_FORMAT.md) and [M12 evidence/manual checklist](docs/planning/finished/m8-m13-application-features/M12-Persistent-Application-State.md).

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md) for ordinary setup, application/guest/fork
paths, crate boundaries, compatibility policy, issues/PRs and exact CI coverage.
Follow the [private reporting instructions](SECURITY.md) for suspected vulnerabilities.

| Crate | Responsibility |
| --- | --- |
| `crates/protocol` | JSON grammar and validation; no platform/runtime IDs |
| `crates/engine` | Persistent nodes, state, bindings, subscriptions and actions; headless |
| `crates/browser` | Local/HTTPS loading, native input/window, layout and rendering |

Runtime/Taffy IDs survive ordinary state updates and changes to other keyed records. Bindings track actual reads and only subscribed bindings reevaluate. Same-value writes are no-ops. Inserted subtrees validate before allocation; removed subtrees release bindings, subscriptions, text contexts and geometry. Explicit reload/navigation starts a new document instance.

Layout uses Taffy, text shaping uses Parley, and rendering uses one Vello CPU backend with softbuffer and Winit. Rendering redraws complete frames on demand; selective engine updates do not imply incremental rasterization. Exact dependency versions are recorded in Cargo.lock.

Run the workspace checks:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Engine tests are headless. Layout/input/render tests need installed fonts but no desktop window. Observed native GUI checks are recorded separately in [verification](docs/VERIFICATION.md).

## Diagnostics

Enable runtime counters in PowerShell:

```powershell
$env:JSON_BROWSER_DEBUG = '1'
cargo run -p json-browser -- examples/task-manager.json
Remove-Item Env:JSON_BROWSER_DEBUG
```

Logs distinguish state writes, binding evaluations, changed/created/removed nodes, layout passes, text measurements, rendered frames and visited/painted nodes. The renderer visits each node in paint order and skips drawing nodes it can prove are outside the viewport. The painted count measures submitted nodes, including those kept near the viewport edge. Engine/view counters restart on document replacement while renderer frame counts continue.

Some render tests can write PNG artifacts:

```powershell
$env:JSON_BROWSER_TEST_ARTIFACTS = "$PWD\artifacts"
cargo test -p json-browser vello_pixels_change_after_engine_action
cargo test -p json-browser focus_selection_and_caret_render
Remove-Item Env:JSON_BROWSER_TEST_ARTIFACTS
```

## Opt-in EX1 local module preflight

An experimental build can authorize one selected local application and logical module through explicit launch configuration:

```powershell
cargo run --locked -p json-browser --features ex1 --target-dir target/ex1-host -- --ex1-local C:\path\selected-app.json task-summary target/ex1-components/default.wasm
```

Build the component using the [EX1 experiment instructions](experiments/ex1/README.md). The selected document may declare the experimental [`ex1calculate` action](docs/JSON_FORMAT.md#experimental-ex1-calculation-boundary-b1); its module identifier must match the launch option. Neither document nor module may be an HTTPS source or network-share path. The launch configuration is the authorization; JSON cannot select a module path or authorize itself. An opt-in build without this option behaves like the ordinary browser.

The hello demo remains interactive while the loader thread reads and safely compiles the component, rejects imports/incompatible contracts, and prepares the candidate without guest initialization. A successful selected-source load retains immutable bytes and compiled code for this session. Reload rereads the document and reuses that snapshot even if the component file changes or disappears. Restart to use rebuilt module bytes. Paths bind the existing lexical absolute source identity; equivalent filesystem aliases do not broaden the grant.

Failed loads preserve the live document, edits and grant. Successful navigation away revokes the grant; returning through history does not restore it. HTTPS and unauthorized declarations, including hidden nodes and append templates, fail before runtime allocation. Module preflight runs on the existing single loader thread with one replaceable pending load. Compilation cannot currently be interrupted and may delay the next load, but never blocks a UI-thread join. Obsolete results cannot commit. Compiler time/process memory remain outside guest resource limits.

Calculation actions execute on one worker with no backlog. Results return through the native event loop and pass the engine's input/output conflict checks before updating the summary. Busy/failure feedback uses the window title and preserves the last valid output. Successful document replacement and close request interruption without joining the worker; a cancelled request keeps the worker busy until its completion is consumed. While occupied, the event loop drives epoch checks every 10 ms against a one-second deadline target. Existing fuel/memory limits also remain in force. This is coarse interruption, not a hard real-time or whole-process memory guarantee; compilation remains non-cancellable.

Launch the [task-manager variant](examples/task-manager-ex1.json) by replacing `C:\path\selected-app.json` above with `examples/task-manager-ex1.json`. Its Last calculated summary uses all tasks, including hidden completed ones, and stays unchanged until the next successful calculation. See its [manual checklist](docs/planning/finished/ex1-local-calculations/EX1b-B4-Task-Manager-and-Diagnostics.md#manual-tests). The smaller [worker check document](experiments/ex1/worker-smoke.json) remains available for count/failure probes. EX1 diagnostics are single-line and capped while formatting at 2,048 characters; calculation title status is capped at 240. The [B5 acceptance/checkpoint](docs/planning/finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) records native interaction with a test-gated occupied worker, separate real Wasm interruption checks and A/B guests on one production executable. The ignored native fixture has a [repeatable manual checklist](docs/planning/finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md#manual-tests); no test gate is present in production builds. Ordinary builds do not compile Wasmtime. Cargo.lock records optional packages; `wat` is a development dependency for small binary test fixtures.

## Versioned local module packages

The `ex1` feature also supports a manifest and sibling component file through explicit local authorization:

```powershell
cargo run --locked -p json-browser --features ex1 --target-dir target/ex1-host -- --ex1-package examples/task-manager-ex1.json task-summary C:\path\package\module.json
```

The [package format](docs/LOCAL_MODULE_PACKAGES.md) defines the strict version-1 manifest, exact WIT compatibility and SHA-256 check. Unlike `--ex1-local`, package mode rereads the authorized manifest/component on **F5 or Ctrl+R**. A compatible package replaces the document and module together without rebuilding or restarting the browser. This is an explicit application reload: session-only edits reset, and declared persisted data follows the existing restore rules. Failed package loads preserve the live application, edits, grant and pending calculation; title/stderr explain the failure. Execution continues from immutable checked bytes until a successful replacement. Local authorization, navigation revocation and all EX1 execution limits remain in force.

See the [EX6 acceptance and manual checklist](docs/planning/finished/ex6-local-packages/EX6-Versioned-Local-Packages.md) for exact A/B setup and failure/recovery steps. This first slice packages only the proven EX1 calculation interface. Remote downloads, registries, automatic updates and broader delegation remain later work.

The `ex2` feature supports the same manifest format for native UI components:

```powershell
cargo run --locked -p json-browser --features ex2 --target-dir target/ex1-host -- --ex2-package examples/task-status-ex2.json task-status C:\path\package\module.json component-slot taskLabel taskDone
```

Set `required_interface` to `json-browser:ex2/composition@0.2.0` and `module` to the launch-selected `task-status`. The host still selects the mount parent and label/completion keys. Package reload validates fresh bytes and the bounded guest description before replacing the document/component together. Incompatible, modified or invalid-description packages preserve the existing UI, edits and valid pending events. Property updates, native events, keyboard/focus, accessibility and removal use the existing EX2 lifecycle. Raw `--ex2-local`/`--ex4-local` launches retain their session snapshots. See the [EX7 evidence/manual checklist](docs/planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md) for A/B setup and optional repeats.

The `ex4` feature also supports packaged custom drawing through the same local grant and manifest format:

```powershell
cargo run --locked -p json-browser --features ex4 --target-dir target/ex1-host -- --ex4-package examples/task-status-ex4.json task-status C:\path\package\module.json component-slot taskLabel taskDone
```

Use `required_interface: "json-browser:ex4/drawing@0.1.0"`. This mode additionally requires the actual `json-browser:ex2/composition@0.2.0` interface. Both contracts are checked before guest initialization or either bounded description. Fresh composition/drawing and the complete attachment must pass before a package reload commits. Invalid geometry, targets or initial frames preserve the current UI and drawing. Input, clipping/scaling, native semantics and cleanup use the existing EX4 Vello path. See the [EX8 evidence/manual checklist](docs/planning/finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md).

The same package preflight is available without opening a browser window:

```powershell
cargo build --locked -p json-browser --all-features
& .\target\debug\json-browser.exe --check-package ex4 task-status C:\path\package\module.json
```

Select `ex1`, `ex2` or `ex4` and the manifest's module ID. Exit `0` means manifest/bytes/actual WIT and applicable bounded descriptions passed; `1` rejects the package; `2` reports command errors or missing build features. A pass does not validate document-specific bindings, EX4 target/frame attachment or native behavior. See the [checker contract and optional repeat](docs/LOCAL_MODULE_PACKAGES.md#headless-package-compatibility-check).

EX1 also supports [signed local packages](docs/SIGNED_EX1_PACKAGES.md) with an explicitly pinned public key:

```powershell
cargo build --locked -p json-browser --features ex1
& .\target\debug\json-browser.exe --ex1-signed-package examples/task-manager-ex1.json task-summary C:\package\manifest.json C:\package\signature.bin $publicKeyHex
& .\target\debug\json-browser.exe --check-signed-package ex1 task-summary C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

The detached Ed25519 signature covers exact manifest bytes, including the component digest. The trusted raw public key is 64 lowercase hexadecimal digits supplied by host configuration, not the package. Signed reload verifies fresh files against that pinned key; rejection preserves the running application and calculations. Existing unsigned modes remain available. See the [signature format, signing example and native repeat](docs/SIGNED_EX1_PACKAGES.md).

EX2 supports the same signature/key format for native composition packages:

```powershell
cargo build --locked -p json-browser --features ex2
& .\target\debug\json-browser.exe --ex2-signed-package examples/task-status-ex2.json task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex component-slot taskLabel taskDone
& .\target\debug\json-browser.exe --check-signed-package ex2 task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

Authentication, exact component bytes and actual WIT are checked before guest description execution. Invalid candidates preserve the mounted UI, edits and valid pending events. EX2-only builds do not require EX1. See the [signed native package contract and manual repeat](docs/SIGNED_EX2_PACKAGES.md).

EX4 supports [signed drawing packages](docs/SIGNED_EX4_PACKAGES.md) through `--ex4-signed-package` with the same EX2 launch arguments and pinned-key format, and `--check-signed-package ex4`. Build with `--features ex4`. Authentication and both actual composition/drawing contracts precede guest execution; candidate attachment validation precedes replacement. Rejection preserves the current drawing, edits and events. See the linked setup and manual checklist.

The standalone EX3 host supports [signed local service providers](docs/SIGNED_EX3_PROVIDERS.md): `json-browser-ex3-host --check-signed-package ex3 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX` checks packages; `signed-session CONSUMER.wasm MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX` accepts synchronous `call TOTAL COMPLETED`, `reload` and `quit` commands. Failed signed reload preserves the current provider. This remains headless; the browser has no EX3 mode.

## Supported scope and limitations

- Local/HTTPS JSON loading, reload, navigation, native Open/Ctrl+O and session tabs, with opt-in local application data. Native accessibility and the file picker have Windows verification. Each tab keeps its own history for the current session.
- Flat scalar state plus declared arrays of flat records with fixed schemas, immutable string keys and one-level repeats. Collection fields may contain LF; keys and values bound to `input` remain single-line.
- Dynamic bindings for visible, enabled, color and background. Colors use validated literal/conditional palettes; dynamic fonts/layout are unsupported.
- Long documents scroll vertically with the mouse wheel, middle-click autoscroll, keyboard or right-hand scrollbar. Nested and horizontal scrolling are unsupported.
- Numeric fields accept nonnegative whole numbers. Password fields and IME composition remain unsupported. Textareas grow within document scrolling. Fixed-height and nested scrolling are unsupported. Text uses installed fonts by default. Local and HTTPS pages can bundle a typeface using the same relative font path and declare its weight, line height and letter spacing. [Typography and font example](docs/JSON_FORMAT.md#typography)

Keyed field edits use direct lookup and exact subscriptions. Insert/remove/whole-array replacement perform linear collection validation/reconciliation, and filtered counts read the relevant field across the collection. Layout and paint traversal still scale with document size. In the 1,000-row packing list, skipping offscreen drawing reduced median document render time from about 58 ms to 2.1–2.3 ms on the Windows benchmark machine. End-to-end native frame times and physical monitor/trackpad changes remain unmeasured. [Benchmark and interaction checks](docs/planning/finished/b22-viewport-culling/Viewport-Culling.md)

## Contact

For project questions or feedback, email Branko at [branko@2doworx.com](mailto:branko@2doworx.com). For security reports, follow the [private reporting instructions](SECURITY.md).

## License

Original project code, documentation and examples are available under either
[MIT](LICENSE-MIT) or [Apache License 2.0](LICENSE-APACHE), at your choice
(`MIT OR Apache-2.0`). Third-party dependencies retain their own terms; the
[dependency and asset notice inventory](docs/DEPENDENCY_NOTICES.md) records them
for preview packaging. No release archive is produced by contributor CI.

## Documentation

- [JSON format](docs/JSON_FORMAT.md): supported syntax, validation and interaction behavior.
- [Architecture](docs/ARCHITECTURE.md): crate boundaries, identity, dependencies and invalidation.
- [Verification](docs/VERIFICATION.md): automated and observed native evidence.
- [Planning index](docs/planning/README.md): grouped plans, milestone evidence and outstanding acceptance.
- [Core implementation record](docs/planning/finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md): historical M0-M7.2 delivery and verification; current status belongs to the planning index.
- [HTTPS loading](docs/planning/finished/m8-m13-application-features/M8-HTTPS-Document-Loading.md) and [browser navigation](docs/planning/finished/m8-m13-application-features/M9-Browser-Navigation.md): M8–M9 completion records.

## Roadmap

This source preview starts a new Git history. Earlier commit IDs in the documentation refer to the original development history.

Development continues on `main` in [KGBranko/json-browser-rs](https://github.com/KGBranko/json-browser-rs). Start a branch from `main` for each change and follow the [contributor guide](CONTRIBUTING.md) to test it and open a pull request.

For the first published source preview, use [v0.1.0-preview.1](https://github.com/KGBranko/json-browser-rs/releases/tag/v0.1.0-preview.1). The [release record](docs/planning/verification/os1-public-preview/Release-Plan.md) lists the tested revisions and the remaining verification step.

The optional [reusable component pilot](experiments/component-pilot/README.md)
adds declared typed properties/events, independently bound ratings, generated
progress and targeted local replacement/removal/remount. Use the
`component-pilot` feature and explicit `--component-pilot DOCUMENT GRANT` launch.
Its guide records build commands, authority, manual checks and the separate
independent-author boundary.

**The foundation phase is complete within scope, through EX13, as of 20 October 2026.** Its implementation and acceptance batches are closed. See the [main roadmap](docs/planning/JSON-Browser-Main-Plan-and-Roadmap.md) for the closure decision and [planning index](docs/planning/README.md) for milestone evidence.

The completed phase includes [M8-M13 Windows application acceptance](docs/planning/finished/m8-m13-application-features/Acceptance.md), the local extension/interoperability proofs and package/signature work through [EX13 standalone signed services](docs/planning/finished/ex13-signed-services/EX13-Signed-EX3-Providers.md). Their recorded scope and verification limits still apply.

The [P1 developer preview](docs/planning/Developer-Preview-Plan.md) finished on 5 December 2026. P1.1-P1.6 are finished within their recorded scopes; Branko accepted the Windows trial with its [documented limits](docs/planning/finished/p1-developer-preview/P1.7-Windows-Preview.md). The [P1.8 component pilot](experiments/component-pilot/README.md) is implemented under an optional feature and verified locally on Windows; the [independent-agent reproduction](docs/planning/finished/p1-developer-preview/P1.8-Independent-Author.md) passed on the frozen executable. The default browser passed [Linux verification on Ubuntu 24.04.5, Xfce and Xorg](docs/planning/finished/p1-developer-preview/P1.9-Linux-Verification.md). Hosted CI remains deferred.

[Remaining optional work](docs/planning/JSON-Browser-Main-Plan-and-Roadmap.md#optional-future-work-unselected) is outside both the completed foundation and P1 acceptance. It has no execution order or implementation authorization.
