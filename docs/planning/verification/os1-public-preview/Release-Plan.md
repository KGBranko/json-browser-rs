# First open-source developer preview

**Published on 11 December 2026, verification pending.** [JSON Browser v0.1.0-preview.1](https://github.com/KGBranko/json-browser-rs/releases/tag/v0.1.0-preview.1) is a source-only pre-release at `11f3408989fd7424f7c5211e330ea2457a52664f`. It includes the default Rust workspace and its lockfile. The project is dual-licensed under MIT OR Apache-2.0. The [release notes](../../../../RELEASE_NOTES.md) cover setup and known limits. A portable Windows ZIP remains separate.

## Minimum usable product

| What a developer can do | First-release baseline | Existing example or evidence |
| --- | --- | --- |
| Run and navigate an app | Open a local or public HTTPS document, follow a link, go back, scroll and recover from a failed load with the current app intact. | [Navigation and recovery](../../finished/m8-m13-application-features/Acceptance.md), [document links](../../finished/b14-document-links/Document-Links.md) |
| Build an interactive screen | Lay out text and controls, bind state, handle an action, edit a keyed list and derive a count or filter. Support keyboard use and accessible names. | [Reading journal](../../../../examples/reading-journal.json), [format reference](../../../JSON_FORMAT.md), [native accessibility trial](../../finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md) |
| Keep and exchange data | Restore declared fields after restart and use explicit same-origin requests. A server outage leaves edits usable. | [Journal and API trial](../../finished/p1-developer-preview/P1.9-Linux-Verification.md), [local API setup](../../../../README.md#local-api-development) |
| Author and diagnose a document | Validate from the CLI, see where a bad property occurs, edit a local file with reload on save and recover in the same window. | [Counter tutorial](../../../FIRST_APPLICATION.md), [watch-mode evidence](../../finished/b4-reload-on-save/Reload-on-Save.md) |

The default browser implements these workflows. Optional Wasm features remain experimental. A stable extension SDK, registry, installer, macOS support and crates.io publication can be decided individually after developer feedback.

## Source snapshot

The public repository starts a new history from the default browser at `c1da78e40c762d34342dab9b53601ac8ab36c0f6`. The runtime, examples, manifests and lockfiles are unchanged. The source inventory includes 303 Cargo package/version pairs and identifies the editor dependency separately. [Dependency notices](../../../DEPENDENCY_NOTICES.md)

The publication review covered the original 97 commits through that revision, the local baseline tag, and the 29 commits since the first review. The snapshot leaves the original author metadata, two internal design inputs and exact historical test endpoints in the private repository. Earlier identifiers in test records refer to that original history. The [EX5b evidence](../../finished/ex5-language-interop/EX5b-Acceptance.md) retains its original results and limitations. The [reproduction guide](../../../../experiments/ex5/independent-guest/README.md) shows how to override the original checkout paths.

## Release verification

Both revisions were checked on Windows 11 Pro 26H2 x64 (build 26300.10251) with Rust 1.99.0 for `x86_64-pc-windows-gnu`.

- **Native checks at `b154bf7`.** In a clean checkout, an agent operated the desktop browser and verified file opening, editing, persistence after restart, recovery from invalid documents, HTTP 404 and a stopped local server. The last valid page and pending edits survived failed loads.
- **Release at `11f3408`.** The final commit changed documentation and archive builder links. The application and examples were unchanged. A fresh clone passed formatting, Clippy, locked workspace tests (271 passed, 2 ignored), the locked build, journal validation and the 303-entry notice check.
- **Native journal check at `11f3408`.** On 11 December 2026, an agent ran the browser on Windows with an isolated data directory, added a book, marked it finished and hid finished books. After restarting the browser, the book reappeared with its checkmark, the filter was off and the draft was empty. The other native scenarios were last run on `b154bf7`.
- **Public tag.** An anonymous clone of `v0.1.0-preview.1` resolved to the release commit. Git integrity, local documentation links, `cargo build --locked --workspace` and `cargo run --locked -p json-browser -- --validate examples/reading-journal.json` passed using cached dependencies. Hosted CI remains deferred.

**Remaining check.** GitHub private vulnerability reporting is enabled. The public Advisories page linked to the [private reporting route](../../../../SECURITY.md), and a signed-out visit reached GitHub sign-in. From a signed-in account without maintainer access, open the [report form](https://github.com/KGBranko/json-browser-rs/security/advisories/new), confirm it offers a private report for this repository and close it without submitting anything.

## Repeating the native checks

Use the [contributor prerequisites and workspace check commands](../../../../CONTRIBUTING.md) in a clean checkout. In PowerShell, set `$env:JSON_BROWSER_DATA_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())` to isolate test data. Keep that terminal for the restart.

1. Run the two commands under [Try the reading journal](../../../../README.md#try-the-reading-journal). Expect validation success and a native journal window. Add a book, mark it finished, filter it, close and reopen. Expect the same book and finished flag with the filter reset.
2. Follow the [counter tutorial](../../../FIRST_APPLICATION.md) in a disposable folder. Activate the button with the keyboard. In watch mode, introduce the documented unknown property and then repair it. Expect a specific error, a usable last-good counter, and automatic recovery.
3. Use the [local API setup](../../../../README.md#local-api-development) to load, edit and save a task. Open Help and go Back. Stop the server, choose Load and confirm the error preserves the edit. Restart the server and confirm Save works again.

The [Windows trial](../../finished/p1-developer-preview/P1.7-Windows-Preview.md) and [Ubuntu desktop trial](../../finished/p1-developer-preview/P1.9-Linux-Verification.md) record earlier revisions and distinguish human observation, agent observation and headless checks.
