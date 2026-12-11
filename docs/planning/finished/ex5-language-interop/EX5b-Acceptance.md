# EX5b independent-agent acceptance

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Accepted within scope on 20 October 2026.** Tested baseline `51c26ec90eed80660d77f224bc600230f2d52928` plus these uncommitted additions. Author `/root/ex5b_author`; reviewer `/root`. EX5a retains its original completed scope. No browser/protocol/engine changes or host-budget changes were made.

## Selected boundary and provenance

Branko selected a fresh Codex author followed by “just do this” so this technical checkpoint could be handled without coordinating another developer. This explicitly accepts **independent-agent reproduction**. Human developer usability remains unverified and deferred, outside this selected closure boundary. The original handoff/checklist were prepared against `f71d8abf40d8b1959b652b07ca3605e6a42d38fd`.

The author was spawned with `fork_turns=none`, without this conversation history. Its inputs were a copy of the [handoff](../../../../experiments/ex5/EX5b-Author-Handoff.md), unchanged WIT, declared tools, frozen host and reference fault components. It disclosed automatically supplied high-level project memory, workspace guidance and tool descriptions. Technical memory disabling could not be verified. **This was not a memory-free or OS-sandbox-isolated run:** source access restrictions were instructional, with disclosed reads. No memory files, reference guest, host/browser/engine source or reference verifier were read, and no implementation help was requested. Accept this as documentation-driven agent reproduction with that caveat, not proof of human usability or complete model independence. See [full provenance](ex5b-evidence/provenance.md).

Authority remains the [planning index](../../README.md) and [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md). This finishes EX5b only; other interfaces and distribution remain unselected.

## B1-B8 review

- [x] **B1 - Provenance:** author, reviewer, fresh-context setup, allowed inputs, automatic-memory caveat, every explicit read and assistance are disclosed. No reference implementation reads or copied source were reported. Reviewer accepts the selected independent-agent boundary.
- [x] **B2 - Reproducible setup:** Windows x64; maintainer Rust 1.99.0; WASI SDK 34.0 / Clang 23.1.0-rc3 (`895aa2c896ada719451be2e3673c83da8ddf1141`); wit-bindgen-cli 0.63.0 (`29e039341`). Exact command/output/exit records are retained. The author worked in `target/ex5b-author` without private source dependencies. Maintainer supplied the repo revision separately because author repository exploration was prohibited. Reference preparation passed 35 assertions before host freezing.
- [x] **B3 - Component contracts:** both variants compiled with C11/O2/`-Wall -Wextra -Werror`, encoded and passed import/signature preflight. Both reported `imports=0`, the versioned calculation export and a validated contract. No adapters, services or budget changes.
- [x] **B4 - Results/errors:** all eight handoff rows passed for A and B: **16 observations**, with exact profile strings or typed `invalid-counts` and expected exits. Zero, fractional and maximum-integer cases passed.
- [x] **B5 - Replacement/repetition:** A/B produced distinct wording on one hashed executable; each 100-call run returned the exact expected result with `calls=100`. Separate A/B CLI processes and fresh stores; no hot-replacement or leak claim.
- [x] **B6 - Host-limit regression:** existing EX5a trap/fuel/memory/oversized fixtures each exited 1 with the required diagnostic, followed by exact successful author A results. These fixtures are not independent author work. Recovery used separate CLI processes.
- [x] **B7 - Fixed host/source independence:** host hash stayed unchanged. Source/scripts/WIT are retained in [independent-guest](../../../../experiments/ex5/independent-guest/README.md), with no private source input. Reviewer rebuilt there: identical A/B component hashes and another **26/26** passing cases.
- [x] **B8 - Findings/decision:** author reported no contract/build questions or failures. Requested repo revision conflicted with author access restrictions; maintainer supplied it without expanding author access. Automatic context remains an evidence limitation. Reviewer accepts all required technical rows within the selected agent scope.

## Retained evidence

| Evidence | Location/result |
| --- | --- |
| Author report | [Acceptance report](ex5b-evidence/acceptance.md) |
| Exposure, reads and assistance | [Provenance](ex5b-evidence/provenance.md) |
| Tool versions, build, encode and preflight | [Build transcript](ex5b-evidence/build-transcript.txt), [build results](ex5b-evidence/build-results.json), [generation results](ex5b-evidence/generation-results.json) |
| All 26 outputs/exits/expectations and source hashes | [Verification results](ex5b-evidence/verification-results.json), [raw transcript](ex5b-evidence/verify-transcript.txt) |
| Reviewer rebuild/repeat | [Repeat output](ex5b-evidence/reviewer-repeat.txt); 26 passed, identical component hashes |
| Host SHA256 before/after both runs | `688270E0EE1F65F28EE68C51904699A65EF35BF765B36397084C184BD019E9AE` |
| A SHA256, 52,400 bytes | `9218E62F5CF42544D2FBC987363BA9B2E17B8313E951B091F426BA846BE3F80F` |
| B SHA256, 52,400 bytes | `0414CBAE18325F1B2359A47CD58206FCAB5C12AB1F5C5C11BABB88D2E6E633CB` |

Raw author records retain original ignored `target/ex5b-author` paths and report wording; the retained source copy and reviewer repeat establish reproducibility after retention. The original report says its convenience wrapper was not executed by the author; the reviewer subsequently ran it from the retained location. Generated bindings and Wasm binaries remain ignored; author sources/scripts/WIT and raw evidence are tracked.

## Checks and optional repeat

Reference preparation passed 35 assertions. Author generation/build/preflight and 26 executable cases passed. The reviewer ran the [retained reproduction command](../../../../experiments/ex5/independent-guest/README.md) and passed 26 cases with identical component hashes. The frozen host/tools/fixtures identities are recorded above.

Required repository checks passed: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo test --workspace --offline` (**148 passed, one existing manual fixture ignored**) and `cargo build --workspace --offline`. Existing loopback TLS tests ran outside the network sandbox. Compiler hard-link cache fallback warnings were environmental; no source lint failures. Markdown/local links, PowerShell syntax and `git diff --check` passed. Optional browser features were unchanged and not rerun.

No manual tests are needed for this change: the selected headless author checks and reviewer repeat are complete. The retained guest README supplies optional setup, steps and expected results. No native GUI check was performed or required. Human developer usability, source isolation enforced by an OS sandbox, same-process C fault probes, other interfaces/platforms, stable public ABI/SDK and distribution remain outside closure. No further user acceptance task is required for EX5b's selected scope. No commit or publication was performed.
