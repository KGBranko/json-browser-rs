# JSON Browser Windows developer preview

This is an internal, unsigned **Windows x64** preview of the default JSON Browser.
Extract the ZIP completely into a new folder. The browser needs no installer,
Rust, Cargo, source checkout or Python for local applications. System fonts and
Windows system DLLs are used. This machine/OS compatibility is still being tested;
report a launch failure instead of changing security or system settings.

## Setup

Open PowerShell in the extracted folder. The following commands affect only this
terminal and put trial data in a dedicated folder beside the executable:

```powershell
$browser = (Resolve-Path .\json-browser.exe).Path
$env:JSON_BROWSER_DATA_DIR = Join-Path $PWD '.preview-test-data'
$build = Get-Content .\BUILD-INFO.json -Raw | ConvertFrom-Json
$build | Select-Object version, git_revision, target, profile
(Get-FileHash $browser -Algorithm SHA256).Hash -eq $build.executable_sha256
& $browser --validate .\examples\reading-journal.json
& $browser .\examples\reading-journal.json
```

Expect the hash comparison to be **True**, validation exit 0 and a journal window.
BUILD-INFO.json identifies the revision, any uncommitted build inputs, compiler,
default features, runtime imports and executable hash. SHA256SUMS lists all other
archive file hashes; the ZIP has a separate SHA-256 file for transfer checking.
Checksums identify file contents; this archive has no signing certificate.

Create a book, edit its title/notes, mark Finished and try Hide finished books.
Close normally and run the same command again. Expect selected books and edits
restored; draft/filter start from their defaults. The source JSON is unchanged.
Keep the terminal open for the authoring and API exercises below.

Press **Ctrl+D** to bookmark the journal. Under **Bookmarks**, edit the name and
choose **Rename**. Open `examples/hello.json`, then choose **Bookmarks → Open
bookmark** to return to the journal. **Remove** deletes the selected bookmark.

Open `examples/textarea.json` and drag across the two lines in Notes, in either
direction. Typing replaces the highlighted text. **Ctrl+Z** restores the original
text and selection.

Press **Ctrl+T** to open a tab. Click a numbered tab title or use **Ctrl+Tab**
and **Ctrl+Shift+Tab** to switch. Each tab keeps its edits, scroll position and
Back/Forward history while open. **Ctrl+W** closes the current tab. Closing the
last tab exits the browser.

Use **Ctrl++** (or **Ctrl+=**) and **Ctrl+-** to zoom the current document.
Each tab keeps its own zoom level. **Ctrl+0** returns it to 100%.

To remember a group of documents, leave the tabs open and close the window.
Run `& $browser` in the same terminal and choose **Restore previous session**.
The documents reopen in order with the previous tab selected. If a local file
has moved, the browser names it and opens the remaining documents.

## Write an application

Follow [your first application](../FIRST_APPLICATION.md) using the portable
setup and the `$browser` variable above. Create your own counter in a fresh
directory, validate/run it, edit its count/button/action, explicitly reload,
introduce an unsupported property, and repair it. The tutorial gives each
expected result. It also explains the difference between grammar validation and
host/runtime checks. The [JSON format reference](../JSON_FORMAT.md) is supplied.

For automatic reload, run `& $browser --watch .\counter.json` in your authoring directory. Try starting with a missing closing brace. The window should show the error, then display your counter when you restore the brace and save.

Use Open or Ctrl+O to choose supplied examples. Long pages such as
`examples/scrolling.json` have wheel/thumb/track and PageUp/PageDown scrolling.
Try a malformed local file through Open while an edited valid application is
live: expect readable feedback and preserved edits. Dismiss the message and open
a valid file to recover. Back/Forward retain source history within this session.

## Local API exercise (Python required separately)

The browser itself does not need Python. This exercise additionally needs an
existing Python 3 installation; record its version. From the extracted folder,
run this in a separate terminal and leave it running:

```powershell
python --version
python .\examples\serve_task_api.py --bind 127.0.0.1 --port 8080
```

From the original terminal, still in the extracted folder:

```powershell
& $browser --dev-loopback http://127.0.0.1:8080/task-manager.json
```

Expect the active development origin, task images and working Load tasks/Save
tasks acknowledgements. Edit a task title and save it; use help, browser Back and
Refresh. The saved title should remain. Stop the server with Ctrl+C in its own
terminal, then choose Load tasks: expect an error with tasks preserved. Restart
the same server command and choose Save tasks to recover. Server data is in
memory only; local selected browser data is separate.

Enter `http://127.0.0.1:8080/missing.json` in Address and press Enter: expect a
404 and the live task document/edits/development status preserved. Enter the
absolute path to the extracted `examples/hello.json` and press Enter: expect
Hello World and no development status. Browser Back must reject loopback access
with a relaunch message. Relaunch explicitly to resume local API development.

Ordinary HTTP launches are rejected. The mode authorizes one literal loopback
origin; JSON links/resources stay relative and APIs/images stay on that origin.
No localhost DNS alias, general private-network access, authentication, cookies,
redirects or direct document filesystem access is added. Development storage is
isolated by address/port/path; query variants share storage. Grants are not saved.

## Trial record

Record the following in your own notes; no automatic telemetry is sent:

- Windows edition/build and x64 system type; whether Rust/Cargo/build caches were
  absent. Record any existing runtime tools rather than claiming an empty system.
- ZIP/executable hashes and BUILD-INFO revision; whether full extraction and
  executable launch succeeded, including any exact Windows error.
- Local opening, scrolling, editing, restart persistence and visible error
  recovery results, before using Python.
- Human tester's prior project familiarity, tutorial/validator results, questions,
  assistance needed, and successful repair of the deliberate authoring error.
- Python version and API load/save/navigation/outage/recovery/revocation results.

Branko accepted the December 2026 Windows trial within its recorded scope. These
steps are available for optional repeats.
Close the browser normally and stop the reference server when finished. Trial
data stays in `.preview-test-data`; neither exercise changes Windows settings.

## Scope and reference

This archive contains default controls, local/public HTTPS documents, images,
explicit API actions, selected persistence, bookmarks, mouse drag selection, local grammar validation and explicit
loopback development. It contains no Wasm extension hosts/guests or packages,
installer, updater, tabs or stable SDK. Linux/macOS and production
deployment are outside this Windows preview. Hosted CI remains deferred.

Project terms are in LICENSE-MIT and LICENSE-APACHE; dependency/runtime texts are
under `licenses/`, with a package inventory. [Security reporting](../../SECURITY.md)
retains the current private-repository boundary. This is an internal preview;
public publication and security-form enablement are separate owner actions.

[Build reproduction](../BUILD_WINDOWS_PREVIEW.md) describes the contributor-side build.
Source-only references in the supplied docs link to the recorded GitHub revision
and may require repository access. They are not needed for the exercises above.
