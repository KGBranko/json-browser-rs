# EX2a - independent composition feasibility

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed within scope:** 18 October 2026.

**Selection:** Branko selected the first bounded EX2 implementation batch: a concrete plan and headless component proof. The [EX2 parent plan](EX2-Native-Components.md) remains active; interactive events and native integration/acceptance are later, unselected batches.

**Tested revision:** HEAD `2becd0e7265e45cb07c2eb54218716f6ab487c12`, plus the uncommitted EX2a additions under `experiments/ex2`, explicit workspace exclusions in `Cargo.toml`, and the planning/README/architecture/verification documentation changes. Protocol, engine and browser sources, the version-1 grammar and root `Cargo.lock` are unchanged. No commit was created.

## Delivered boundary

The [standalone host and independent guest](../../../../experiments/ex2/README.md) implement `json-browser:ex2/composition@0.1.0`: no imports and one synchronous `describe: () -> string` export. The guest chooses a read-only subtree using existing container/text nodes, bindings and pure scalar expressions. Exactly two property slots are available: string `label` and boolean `completed`.

The host preflights the actual interface before initialization, executes in a fresh limited Wasmtime store, validates the returned JSON and scopes/mutates the typed candidate before insertion. Guest descriptions cannot select application state keys, actions, controls, images, collections, item reads or other authority. Inactive branches are checked. The host supplies property-key mappings and owns the root ID `ex2/INSTANCE`; descendant IDs use `ex2/INSTANCE/LOCAL-ID`. Both ID parts allow 1-64 ASCII letters/digits/underscores/hyphens.

`Engine::append_child` validates before runtime allocation. Updates reuse ordinary bindings/checked state writes, without another guest call, runtime/Taffy replacement path or parallel runtime representation. Removal uses the existing engine cleanup; no guest callback participates. This proof owns no presentation data.

## Performed acceptance

| Declared EX2a check | Evidence |
| --- | --- |
| Independent build and actual contract inspection | Guest A built from a fresh directory containing only source, WIT, manifest and lockfile. Both emitted components passed reflected no-import/interface/function-signature checks before initialization. |
| Compatible A/B without host rebuild | The verification driver hashed one host before/after separate A/B runs. A supplies a column/status line; B supplies a row with separate badge and label. Actual output is below. This is restart-based replacement, not live hot swapping. |
| Two owned instances beside host content | The driver ran both actual guest compositions with separate state mappings and scoped IDs beside an unchanged host sibling. |
| Incremental updates and actual reads | Actual A/B runs checked unchanged runtime IDs, zero update allocation/removal, exact notified subscriber sets, unrelated/equal-write no-ops and other-instance isolation. A dedicated test switched branches with unchanged computed text, verified the old label subscription disappeared, changed that now-inactive label with no evaluation, and restored it on switching back. |
| Invalid candidate and guest failure | Tests rejected malformed JSON, inactive undeclared/item reads, forbidden hidden controls/actions, duplicate/invalid IDs, wrong mapped types, duplicate live instance namespaces, non-container parents, bad styles and byte/node/depth violations without changing live state/nodes/bindings/subscriptions or queued structural work. Real ordinary component fixtures rejected imports/incompatible contracts before initialization and malformed/oversized/noncomponent bytes. |
| Cleanup and recovery | Actual A/B runs removed one instance, checked its nodes/bindings/subscriptions/IDs disappeared, preserved siblings and remounted with fresh generational IDs. Tests checked dirty-reference cleanup and same-process fresh-store recovery after initialization/call/post-return fuel exhaustion, traps, stack exhaustion, memory-growth rejection, malformed/private/oversized output and post-return failure. |
| Required checks and default dependency isolation | All checks below passed. The default browser dependency tree excludes both experimental host crates and Wasmtime/WIT; the guest tree contains no private browser crates. |

No headless assertion is evidence of native rendering, Taffy identity, focus, keyboard or reader behavior.

## Actual independent-build output

The existing Rust 1.99.0 `x86_64-pc-windows-gnu` environment and installed `wasm32-unknown-unknown` target were reused offline. The experiment's two lockfiles pin dependencies; primary selections match EX1: Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0.

Command, from the repository root after `. .\scripts\use-local-rust.ps1` and `$env:CARGO_INCREMENTAL = '0'`:

```powershell
.\experiments\ex2\verify.ps1 -Offline
```

| Guest | Component size | Initial first-instance text | After label/completion updates |
| --- | --- | --- | --- |
| A, isolated source build | 21,897 bytes | `Open: Review` | `Completed` |
| B, compatible replacement | 21,933 bytes | `In progress Review` | `Finished Revised` |

Both printed zero imports, the checked interface, successful property/identity/removal/remount checks and three additional successful descriptions in fresh stores.

Standalone debug host SHA-256 before/after both guest runs:

```text
68F6190D7C61C4347DD90452EBCEBCCC717970A4CFFFA4079DA360C07629FCED
```

Guest component SHA-256:

```text
A 5024156CB624EE4C7CB0D61AEB0F07B0618EC2359062A4B4D005DF4598FA95B6
B D23F133CE413A4058928EC20105F497A38FD2E69F7F2EADBA27ED8C0F4353DF7
```

The fresh isolated source directory was `target/ex2-isolated-7476d9b673224be7b2e0c64d4d1d234c`; generated components are in `target/ex2-components`. The host was 315,684,935 bytes with debug information. These are diagnostic artifact observations, not release-size or performance claims. Temporary artifacts/logs remain ignored; durable outcomes are recorded here.

## Fresh automated checks

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --offline --locked --workspace` | Passed: 142 tests; one existing manual controlled-TLS native fixture ignored |
| `cargo build --offline --locked --workspace` | Passed |
| EX2 host formatting and Clippy, all targets, warnings denied | Passed |
| EX2 host tests | Passed: 8 regressions (5 composition, 3 runtime) |
| EX2 host build | Passed in the independent A/B driver |
| EX2 guest formatting and Wasm-target Clippy, all features, warnings denied | Passed |
| EX2 guest native test command, all features | Passed compilation/execution; zero unit tests. Behavioral evidence is in the host tests and actual Wasm runs. |
| Release Wasm guest A/B builds and unchanged-host driver | Passed |
| Default browser and guest dependency-tree checks | Passed; root lockfile unchanged |
| Documentation and driver checks | UTF-8/Markdown structure and 157 local-file links in 8 documents passed; PowerShell driver syntax, tracked diff and untracked-file whitespace checks passed |

Explicit standalone commands and expected output are in the [experiment instructions](../../../../experiments/ex2/README.md). EX1 source/feature behavior is unchanged; its separate historical acceptance was not rerun.

The first restricted workspace test attempt reported three persistence failures and stalled six loopback HTTPS fixtures; it was interrupted. Rerunning the same full suite with permission for its temporary-file and loopback fixtures passed in full. No application source change or skipped test was used to obtain the pass. Ignored logs are `target/ex2a-workspace-{clippy,tests,tests-permitted,build}.log`.

## Resource boundary and limitations

The host admits at most 8 MiB of ordinary component bytes (bounded file read at limit + 1). A fresh store has 100,000 fuel through initialization/call/canonical cleanup, a 64 KiB Wasm stack, 16 MiB per linear memory, at most 2 memories, 2 tables, 4,096 elements per table and 8 core instances. Accepted descriptions are at most 16 KiB UTF-8, 64 nodes and node depth 8 with root depth 1.

Canonical string lifting precedes the byte check; JSON/source preparation allocates before runtime insertion. Fuel does not bound compiler work, filesystem time or total host memory. The headless harness is synchronous and explicitly selected development code. No browser authorization, UI worker/cancellation, untrusted distribution or general component registry is implemented.

**No manual tests are needed for this change:** the selected batch changes only the standalone headless proof and workspace exclusions. All frozen acceptance checks were performed through automated commands. Optional repeat setup, commands and observable expected results are in the [experiment README](../../../../experiments/ex2/README.md). Native EX2 checks are outside this slice and remain unperformed.

## Checkpoint

EX2a is complete within its selected headless boundary. Proceeding to EX2b requires selecting that bounded interactive contract; it is not started by this record. EX2 remains open until semantic events, native keyboard/focus/accessibility and host presentation cleanup have their own evidence. EX3/EX4 and release/distribution work remain separate.
