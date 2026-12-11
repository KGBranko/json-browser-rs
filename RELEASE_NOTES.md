# JSON Browser v0.1.0-preview.1

Build a desktop reading journal, task list or form with a JSON document. JSON Browser supplies the native window, keyboard controls, layout and local storage. This developer preview ships the Rust source and examples. There is no installer or prebuilt executable.

## Try it

Install Git and Rust through [rustup](https://rustup.rs/). Use Rust 1.99.0 and a linker for your target. The tested Windows GNU setup uses MinGW. For Windows MSVC, install Visual Studio Build Tools with Desktop development with C++ and a Windows SDK.

Run all four commands to clone and start the preview. If you have already extracted the source, run just the two Cargo commands from its root directory.

```sh
git clone --branch v0.1.0-preview.1 --single-branch https://github.com/KGBranko/json-browser-rs.git
cd json-browser-rs
cargo run --locked -p json-browser -- --validate examples/reading-journal.json
cargo run --locked -p json-browser -- examples/reading-journal.json
```

Expect a valid document message and a journal window. Add a book, mark it **Finished**, and turn on **Hide finished books**. Close the window and run the last command again. The book returns with its checkmark and the filter resets.

To write a page of your own, follow `docs/FIRST_APPLICATION.md`. The tutorial shows how to edit a counter while it runs and recover from an invalid save. The task manager in `examples/task-manager.json` demonstrates navigation and explicit API requests. Its optional local Python server keeps tasks in memory.

## Verification and limits

- On Windows 11 Pro x64 (26H2, build 26300.10251), the default GNU build at `b154bf70e57ac3a19a01f5abeb85fd16bde90feb` passed 271 automated tests with two ignored. Native checks covered opening files, keyboard editing, persistence after restart, invalid documents, HTTP 404 and recovery after a local server outage.
- Ubuntu 24.04.5 x86_64 with Xfce and Xorg was tested on an earlier revision, `074af7a`. This preview has no new Linux, Windows MSVC, macOS or hosted CI results.
- Collections support flat records and one level of repeats. Password fields, IME composition and nested scrolling are unsupported. The optional WebAssembly experiments are outside the default build. The extension interfaces may change.
- An offline task request can display “request failed” twice. The edited task stays available. When the in-memory server restarts, save your edits before loading its data again.

## Feedback

For a bug report, include your OS, toolchain, revision, a small synthetic document, and the expected and actual results. For suspected vulnerabilities, follow `SECURITY.md` and keep details out of public issues.

Original code, documentation and examples are available under MIT or Apache-2.0 at your choice. See `docs/DEPENDENCY_NOTICES.md` for third-party notices.
