# M8-M13 application acceptance

**Status:** Complete within the Windows application acceptance boundary. C1-C4 passed on 18 October 2026.  
**Verified:** Fresh CLI checks and observed native reference-app sessions, including the ordinary browser over public HTTPS and actual Narrator announcement text. This supersedes the earlier documentation-only reconciliation; historical milestone evidence remains unchanged.  
**Plan:** [M8-M13](M8-M13-Roadmap.md). **Evidence:** [milestone index](README.md). **Authority:** [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md).

## Closure scope

The original plan's goal combines HTTPS document loading, native task editing, images, server communication and restart persistence. The acceptance run below now records these together, in addition to the earlier individual milestone evidence.

This is the finite closure checkpoint for that existing goal. No implementation change or acceptance-boundary reduction was needed. All four required checks were performed by the agent; no required user-only check remains. Repeating the instructions below is optional. Broader platform, release and operational work remains outside this checkpoint.

## Acceptance boundary

Complete **C1-C4** on Windows using one recorded source revision and build. Fix reproducible failures within the affected milestone and rerun the affected check. Record any deliberate boundary change explicitly before declaring the umbrella finished. Do not mark a blocked or unperformed check passed. Implementation work after this checkpoint remains separately selected.

| Check | Required observation | Current status |
| --- | --- | --- |
| C1 | Task notes/clipboard/undo, controls and local persistence/reload/restart together | Passed; native editing, reload, normal restart, reset and post-reset restart |
| C2 | Reference-app keyboard/pointer, narrow layout, scrolling and failed navigation with live edits | Passed; normal/narrow native layouts, focus traversal and failed/successful navigation |
| C3 | Reference-app accessibility while task state and visible/disabled controls change | Passed; native UI Automation inspection and actual Narrator phrases copied through its own command |
| C4 | Ordinary production-browser HTTPS task manager, images, real API and restart persistence together | Passed; temporary public trusted HTTPS origin, real GET/POST, restart, failure and recovery |

Automated identity, exact-read subscription, bounds, stale-result and failure tests remain the source of truth for internal invariants. Screenshots and manual interaction do not establish those invariants. The default suite was rerun for this acceptance; prior opt-in counts remain in [M13.3](m13-native-controls/M13.3-Native-Accessibility.md).

## Recorded acceptance - 18 October 2026

### Source, build and CLI evidence

- Source: clean application revision `8b0fb27090015a97ba1011e35bc9fa2afd5bb069` (`adjust docs organization`). Only planning/documentation changed during closure; application source, dependencies and examples remained unchanged.
- Ordinary default `target/debug/json-browser.exe`, SHA-256 `6EA8022B6D3E84AB08D69EBD2533D91E0066D013EA4D27881CF1B7B879CF6E9E`, checked before and after the native runs. No test CA, DNS override, experimental feature or fixture executable was used.
- Windows 11 Pro, version `10.0.26300`, build `26300`; existing workspace-local GNU Rust toolchain, offline Cargo, `CARGO_INCREMENTAL=0`.
- `cargo fmt --all -- --check`, `cargo clippy --offline --workspace --all-targets -- -D warnings`, `cargo test --offline --workspace` and `cargo build --offline --workspace` passed. **142 tests passed; one existing manual controlled-TLS fixture remained ignored.** Host network access was used for the suite's loopback TLS tests. EX1/standalone guest checks were unchanged and were not repeated.
- Disposable stores: `target/m8-m13-acceptance-local-20261018` and `target/m8-m13-acceptance-https-20261018`. The ordinary browser created both; existing user storage was not used.

### C1 - observed result

The initial reference app showed two authored tasks and 0/2. Native note editing used Enter between `Acceptance first line` and `Acceptance second line`. The selected preview agreed and the second task retained its authored note. Ctrl+A/Ctrl+C/Ctrl+X cleared only the first note; Ctrl+Z restored it, Ctrl+Y cleared it again, and Ctrl+V restored both lines. Title replacement, undo and redo produced `Acceptance title` independently of note history.

Pointer selection committed High. Keyboard reopening, Home to Low and Escape retained High. Completion produced 1/2 and disabled the first title, priority and notes in both pixels and the inspector; clearing it restored editing. Notes also survived visibility changes in the same isolated local workflow, including the later reader session.

After saved-state feedback, F5 and normal close/restart restored `Acceptance title`, both note lines, High and `done=false`. Ctrl+Z in freshly loaded notes did not replay old-instance history. The on-disk snapshot contained exactly those selected task fields and the unchanged second task. Reset local data restored authored tasks, Normal and 0/2; the snapshot was absent. Another normal restart reported no saved state and retained authored defaults. C3 subsequently reused this disposable store for separate reader text.

### C2 - observed result

Normal capture size was 722 x 451; a maximized view showed the wide two-column layout. Standard Windows sizing reduced the window to 328 x 451, where the overview and editing columns stacked. Wrapped notes stayed readable, controls remained within the viewport and scrolling reached both cards. Keyboard focus revealed offscreen controls/carets. A final native traversal from the first task title through both cards reached the initially offscreen second notes editor and revealed its end caret. Tab/Shift+Tab traversed browser and application controls and skipped disabled fields and the empty-draft Add task. Priority opened by keyboard, moved/cancelled its candidate and committed a pointer choice. Restart restored the normal window size.

Ctrl+L and native entry of `target/nonexistent-acceptance.json` produced file-not-found feedback while retaining the committed source, title, multiline notes and High priority. Address editing alone did not modify application fields. Task manager help loaded; browser Back and F5 restored the selected saved task data in fresh document instances. These observations establish the listed Windows interaction/layout checks, not exhaustive DPI or device coverage.

### C3 - observed result and reader method

Computer Use's Windows UI Automation inspector exposed Address, Draft title, Task title, Task notes, Completed and Priority with their roles/current values. Notes disappeared from the tree when hidden (zero labeled note editors) and returned with current values and fresh entries. Completion disabled the correct task fields; clearing it recovered keyboard editability. Open Priority exposed exactly its three options; closing it removed them.

Built-in Windows Narrator followed the reference controls. Speech recap could not be inspected reliably through this helper, so actual speech was verified using **Narrator+Ctrl+X, Copy last spoken phrase**, then pasting the copied phrase into the disposable, unpersisted Draft title field. This is reader-generated output, not text inferred from the semantic tree. Caps Lock served as the Narrator key. Observed phrases included:

- `JSON Browser — Task manager region, Draft title, edit,`
- `Task title, edit, Review the project plan,`
- `Completed check box checked,`
- `Low, 1 of 3,` while High remained the committed value
- `Priority, Low, combo box, collapsed,` after a subsequent keyboard commit
- `Task notes, edit, Reader current first line Reader current second line,`

For notes, a temporary replacement was undone to the two `Reader current` lines. Narrator+Tab read that restored editor. F5 replaced the document; Show notes exposed only the current persisted text, and revisiting it produced the same actual Task notes phrase. Old note/option entries were absent after replacement. The reader and test app were closed after checking. Physical audio, NVDA and other platforms were not tested.

### C4 - observed result and temporary host

The user explicitly authorized downloading the official Cloudflare tunnel executable and exposing synthetic examples through a temporary public tunnel. The downloaded `cloudflared` 2026.10.1 had a valid Cloudflare Authenticode signature. A temporary wrapper reused the unchanged `serve_task_api.py` server and allowed only `/task-manager.json`, `/task-manager-help.json`, `/assets/task-icon.png`, `/assets/task-board.png` and `/api/tasks`; other paths returned 404. It listened on `127.0.0.1:18080`, behind `cloudflared tunnel --url http://127.0.0.1:18080 --no-autoupdate --protocol http2`. No repository directory listing, arbitrary file route or user data was exposed.

The test used `/task-manager.json` over public HTTPS (temporary origin, **stopped after the check**, not a maintained deployment). The ordinary browser displayed that source, native task controls, icon and banner; API logs recorded document and both image GETs with HTTP 200.

1. Load tasks displayed `Tasks loaded from server.` The first task was edited to `HTTPS server title`, notes `HTTPS server first line` / `HTTPS server second line`, High. Save tasks displayed `Tasks saved to server.` and logged POST 200. A local title `HTTPS unsaved server edit` was then overwritten by Load tasks with the saved server title, notes and High; GET 200 was logged.
2. Without another server save, the local title became `HTTPS local restart title` and notes `HTTPS local first line` / `HTTPS local second line`. After saved-state feedback and normal close/restart using the same HTTPS store, those local-only values restored, with High. The API process stayed running throughout; startup requested the document/images without an automatic `/api/tasks` overwrite.
3. Same-origin help, Back and F5 retained that local task data. The reference API was then stopped while the app remained open. Load tasks displayed `Request failed: HTTP 502 Bad Gateway (redirects are not followed)` from the tunnel, preserving local title, both note lines and High.
4. Restarting the in-memory API and choosing Load tasks recovered to its current authored defaults, Normal and success feedback. The browser closed normally. The temporary API and tunnel were stopped; the shell-only storage overrides ended with their launch shells. No public service remains running.

Disposable local logs under `target/acceptance-*.log` contain API request/native-session diagnostics. Durable outcomes are recorded here because ignored temporary logs may be removed. GUI captures and copied reader phrases were inspected during the run; no separate screenshot archive is claimed. The desktop helper sometimes supplied stale focus metadata or unusable indexed geometry; fresh selection, explicit foreground activation, settled captures and direct observed geometry recovered the checks. Focus/announcements were corroborated by rendered carets and Narrator's own output; failed helper actions were not counted as passed application checks.

## Setup for C1-C3

Use a Windows desktop, the README's existing toolchain and a fresh disposable storage folder. From the repository root:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
$env:JSON_BROWSER_DATA_DIR = Join-Path $PWD 'target\m8-m13-acceptance-local'
cargo run --offline -p json-browser -- examples/task-manager.json
```

If that folder contains an earlier run, choose a new folder name. Keep the same source and shell environment for restarts. Use synthetic task/clipboard text; clipboard steps replace system clipboard contents. Do not press Load/Save tasks in a local-file document; C4 supplies the required HTTPS origin. After the session, `Remove-Item Env:JSON_BROWSER_DATA_DIR` removes the shell override. Leave unrelated user data alone.

### C1 - Editing, controls and local persistence

1. Confirm the authored two tasks and 0/2 count. Choose **Show notes**. Edit the first task's notes into two lines: `Acceptance first line` and `Acceptance second line`, using Enter. Expect its selected preview to agree; the other task must remain unchanged.
2. In those notes, Ctrl+A/Ctrl+C, Ctrl+X, Ctrl+Z, Ctrl+Y, Ctrl+V. Expect cut to clear, undo to restore, redo to clear and paste to restore both lines. Change the title, undo and redo there, then return to notes. Expect histories to affect only their own editors.
3. Set the first task's Priority to High. Open it again, move the candidate to Low, then Escape. Expect High to remain. Mark Completed: expect 1/2 and disabled title/priority/notes. Clear Completed: expect those current values to be editable again. Hide/show notes and confirm both lines survive.
4. Wait for saved-state feedback, press F5, show notes and verify the final title, two note lines, High priority and completion state. Ctrl+Z in the freshly loaded notes must not replay old-instance history. Close normally, restart using the same command/folder and verify those selected task values again. Draft/filter/selection presentation need not persist.
5. Reset local data using only this disposable session. Expect authored tasks and 0/2. Close/restart again: defaults remain and no stale snapshot restores the edited tasks.

**Pass evidence:** revision/build, source/store, final field values, reload/restart/reset results and any failures. Current status: **passed**, recorded above; repetition is optional.

### C2 - Interaction, layout and navigation

1. With notes shown, narrow the window until the main columns wrap. Scroll through the cards. Expect controls/content to stay within the viewport, readable wrapped notes, and access to all controls by scrolling. Restore the normal size.
2. Use Tab/Shift+Tab through browser and task controls, including an offscreen notes field. Expect focus to reveal the target/caret and skip disabled/hidden controls. Open Priority by keyboard, move its candidate and cancel; open it with the pointer and commit another option. Expect the visible and bound values to agree.
3. Make a saved synthetic task edit. Use Ctrl+L to enter a nonexistent local JSON path and press Enter. Expect the current source/document and edit to survive with failure feedback. Open Task manager help, then Back, and Refresh. Expect the selected saved task data to return with a fresh document instance. Address editing must not change application fields.

**Pass evidence:** normal/narrow window sizes or screenshots, input routes and failed/successful transition results. Current status: **passed**, recorded above; repetition is optional. This does not require exhaustive DPI/device coverage.

### C3 - Accessibility in the reference workflow

1. Start built-in Windows Narrator and an accessibility inspector. Inspect the reference app: expect Draft title, Task title, Task notes, Completed, Priority and Address roles/names/current values. Show/hide notes and confirm their semantic entries appear/disappear. Use Narrator's speech recap, or Narrator+Ctrl+X and a disposable text field to inspect its actual last spoken phrase. Copy before moving focus; use synthetic clipboard contents only.
2. With Notes shown, traverse the first card by keyboard. Expect the reader to announce its editor labels/values and checkbox/select role/state. Toggle completion and inspect disabled fields; clear it and confirm focus/editability recovers. Open Priority, move the candidate and commit; expect candidate and committed-value announcements.
3. Edit a note, undo, reload and revisit it. Expect the inspector/reader to reflect current text and focus, with no old text or option entries retained after replacement. Verify semantics through the inspector; verify announcements through the reader itself or its actual speech transcript. Record which method was used, rather than inferring speech from the application's semantic tree.

**Pass evidence:** Windows/reader details, inspector result and observed announcement content. Current status: **passed**, using actual copied Narrator phrases as recorded above; repetition is optional. Existing standalone Narrator/inspector checks remain valid. Physical audio, NVDA and other platforms are not required for this Windows checkpoint and remain unverified unless separately observed.

## Setup and C4 - Ordinary browser over HTTPS

**Prerequisite for an optional repeat:** Select an authorized public HTTPS test origin with a trusted certificate, serving synthetic data only. Serve the current example JSON, assets and reference API from the same origin. A new tunnel or host needs its own authorization; the recorded temporary origin is stopped. The production browser deliberately rejects localhost/private destinations and does not accept test trust overrides.

On the authorized host, the standard-library reference server can run behind its existing TLS proxy:

```text
python examples/serve_task_api.py --bind 127.0.0.1 --port 8080
```

Forward `/task-manager.json`, `/task-manager-help.json`, `/assets/` and `/api/tasks` on the selected HTTPS origin to that server. Keep the server running across browser restarts; its tasks are in memory and reset when that server exits. Use a second fresh isolated local storage folder for this HTTPS source and launch the ordinary browser with the actual URL:

```powershell
$env:JSON_BROWSER_DATA_DIR = Join-Path $PWD 'target\m8-m13-acceptance-https'
cargo run --offline -p json-browser -- https://YOUR_HOST/task-manager.json
```

1. Confirm the remote source in Address, native task-manager rendering and loaded icon/banner. Edit title/notes/priority and verify native controls still work. Expect document-relative images and API actions to use the same origin.
2. Load tasks, change a synthetic task and Save tasks. Change it locally without saving to the server, then Load tasks. Expect the saved server version to return with success feedback and valid selected records. This verifies actual GET/POST in the ordinary production client.
3. Make another local task edit without pressing Save tasks; wait for local saved-state feedback. Close/restart the browser with the same HTTPS source/store, without restarting the server or choosing Load tasks. Expect the local edited task to restore, including multiline notes, with no automatic server overwrite. Refresh and help/Back should retain selected saved task data under the documented source identity.
4. Stop the disposable reference API. Attempt Load tasks in the still-open app. Expect visible failure and preserved local task data. Restart the API and Load tasks: expect recovery to its current valid server defaults. Close the browser normally and remove the shell's storage override.

**Pass evidence:** revision/build, actual test origin, API lifecycle, visible document/images, request feedback and restart values. Current status: **passed with the ordinary executable**, recorded above; repetition is optional. The [M11 controlled native fixture](M11-Server-Communication.md#reproduce-locally-on-windows) remains separate historical evidence.

## Closed checkpoint and limits

C1-C4 passed on the recorded build. This checklist and its umbrella plan now reside in `finished/m8-m13-application-features/`; the planning index, main roadmap, README and verification record link the closure. Results above are agent-observed, not user-reported. No implementation fix, commit, release or later roadmap stage was needed or started.

Linux/macOS, all assistive technologies, public distribution, production readiness, slow-network/storage performance, crash recovery and authentication remain unverified by this checkpoint. Those are separate boundaries, not outstanding requirements for this completed plan. The temporary tunnel was test hosting only; it is not production deployment evidence.
