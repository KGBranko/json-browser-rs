# First open-source developer preview

**Source candidate, 11 December 2026.** The [release notes](../../../../RELEASE_NOTES.md) describe the first source preview for `KGBranko/json-browser-rs` and the proposed tag `v0.1.0-preview.1`. The release target is the default Rust workspace with the checked-in lockfile. The existing dual license is MIT OR Apache-2.0. The portable Windows ZIP can follow as a separate deliverable.

## Minimum usable product

| What a developer can do | First-release baseline | Existing example or evidence |
| --- | --- | --- |
| Run and navigate an app | Open a local or public HTTPS document, follow a link, go back, scroll and recover from a failed load with the current app intact. | [Navigation and recovery](../../finished/m8-m13-application-features/Acceptance.md), [document links](../../finished/b14-document-links/Document-Links.md) |
| Build an interactive screen | Lay out text and controls, bind state, handle an action, edit a keyed list and derive a count or filter. Support keyboard use and accessible names. | [Reading journal](../../../../examples/reading-journal.json), [format reference](../../../JSON_FORMAT.md), [native accessibility trial](../../finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md) |
| Keep and exchange data | Restore declared fields after restart and use explicit same-origin requests. A server outage leaves edits usable. | [Journal and API trial](../../finished/p1-developer-preview/P1.9-Linux-Verification.md), [local API setup](../../../../README.md#local-api-development) |
| Author and diagnose a document | Validate from the CLI, see where a bad property occurs, edit a local file with reload on save and recover in the same window. | [Counter tutorial](../../../FIRST_APPLICATION.md), [watch-mode evidence](../../finished/b4-reload-on-save/Reload-on-Save.md) |

These workflows already have implementations. Fix a defect that prevents one of them from working on the release candidate. Keep optional Wasm experiments documented as experimental. A stable extension SDK, registry, installer, macOS support and crates.io publication can be decided individually after developer feedback.

## Source snapshot

This candidate starts a new history from the default browser at `c1da78e40c762d34342dab9b53601ac8ab36c0f6`. The runtime, examples, manifests and lockfiles are unchanged. The source inventory includes 303 Cargo package/version pairs and identifies the editor dependency separately. [Dependency notices](../../../DEPENDENCY_NOTICES.md)

The publication review covered the original 97 commits through that revision, the local baseline tag, and the 29 commits since the first review. The snapshot leaves the original author metadata, two internal design inputs and exact historical test endpoints in the private repository. Earlier identifiers in test records refer to that original history. The [EX5b evidence](../../finished/ex5-language-interop/EX5b-Acceptance.md) retains its original results and limitations. The [reproduction guide](../../../../experiments/ex5/independent-guest/README.md) shows how to override the original checkout paths.

The default browser at `b154bf70e57ac3a19a01f5abeb85fd16bde90feb` passed the clean checkout and native Windows scenarios below. The release preparation changes documentation and the archive builder's source links. Verify the exact final revision in a clean checkout before tagging it. Publication requires an owner decision, a verified [private reporting route](../../../../SECURITY.md) and an anonymous clone of the released tag. Hosted CI remains deferred.

## Candidate smoke check

Use the [contributor prerequisites and workspace check commands](../../../../CONTRIBUTING.md) in a clean checkout. In PowerShell, set `$env:JSON_BROWSER_DATA_DIR = Join-Path $env:TEMP ([guid]::NewGuid().ToString())` to isolate test data. Keep that terminal for the restart.

1. Run the two commands under [Try the reading journal](../../../../README.md#try-the-reading-journal). Expect validation success and a native journal window. Add a book, mark it finished, filter it, close and reopen. Expect the same book and finished flag with the filter reset.
2. Follow the [counter tutorial](../../../FIRST_APPLICATION.md) in a disposable folder. Activate the button with the keyboard. In watch mode, introduce the documented unknown property and then repair it. Expect a specific error, a usable last-good counter, and automatic recovery.
3. Use the [local API setup](../../../../README.md#local-api-development) to load, edit and save a task. Open Help and go Back. Stop the server, choose Load and confirm the error preserves the edit. Restart the server and confirm Save works again.

The [Windows trial](../../finished/p1-developer-preview/P1.7-Windows-Preview.md) and [Ubuntu desktop trial](../../finished/p1-developer-preview/P1.9-Linux-Verification.md) record earlier revisions and distinguish human observation, agent observation and headless checks.
