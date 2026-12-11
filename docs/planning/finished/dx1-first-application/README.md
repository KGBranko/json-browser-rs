# DX1 first application

**11 December 2026. Finished within the agreed documentation and Windows verification scope.** No unfamiliar developer was available. The maintainer chose to proceed with the checks possible on this machine. A first-time developer's experience and the ten-minute target remain unverified.

The [README](../../../../README.md#build-and-run) and [tutorial](../../../FIRST_APPLICATION.md) now use the same working copy. The old `test1.json` became [simple-page.json](../../../../examples/simple-page.json). The [counter](../../../../examples/hello.json) explains how to increment and reset its value. The [journal](../../../../examples/reading-journal.json) demonstrates selective persistence.

## Verification

Tested the working tree based on `07f9279` with these changes on Windows 11 Pro x64, Rust 1.99.0, `x86_64-pc-windows-gnu`. The local toolchain was already installed. An independent agent read the instructions and flagged the different example names in the released source. The README now directs users of that tag to its bundled instructions.

- **Automated checks.** `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace` (271 passed, 2 ignored) and `cargo build --locked --workspace` passed. The CLI rejected `root.children[0].unsupported` with exit 1 and accepted the repair with exit 0.
- **Internal archive.** Staged the guides and examples with the preview builder's link rewriting. The guide, tutorial and three examples linked locally. No ZIP was built or published.
- **Native Windows session.** Used the tutorial commands with an isolated `JSON_BROWSER_DATA_DIR`. The heading, padding and gap changed on save. Two clicks reached 2. Editing the start and increment produced 10 then 12. During an invalid edit the button still reached 14. Repair cleared the error. The reference counter incremented and reset on Refresh.
- **Native restarts.** Added Dune, marked it finished and hid finished books. After closing and relaunching the journal, Dune was still finished, the draft was empty and the filter was off. The custom counter restored 12 after adding `"persist": ["count"]`.

## Optional repeat

Follow [Setup](../../../../README.md#setup) and [steps 1–4](../../../FIRST_APPLICATION.md#1-open-a-simple-page) with a fresh working filename. Compare the results at each step. The optional exercises cover saving the counter and recovering from a bad edit. No other platform or fresh toolchain installation was tested in this run.

If a new developer is available later, give them only the README. Record setup and build time separately, then time the steps from the first window through the restored book. Note where they need help and recheck those steps after correcting the instructions.
