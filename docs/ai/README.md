# AI development guidance

This directory holds AI workflow instructions and historical AI briefs. The root [AGENTS.md](../../AGENTS.md) is the short entry point. Developer setup, usage and project documentation belong in the [README](../../README.md), [format](../JSON_FORMAT.md), [architecture](../ARCHITECTURE.md) and [verification record](../VERIFICATION.md).

## Keep work bounded

1. Identify the requested outcome and inspect the relevant implementation before changing it. Use existing code and current contracts rather than proposing a framework or rewrite.
2. Choose the smallest maintainable change that satisfies that outcome. Make routine implementation decisions without unnecessary approval questions.
3. Do not overthink or enter open-ended development loops. Do not add unrelated features, abstractions, refactors, dependencies, speculative edge-case machinery or tests just to keep working.
4. Add focused tests when they protect meaningful behavior or invariants. Avoid tests that merely mirror the implementation and broad audits unrelated to the request.
5. Run the required checks, fix relevant failures and stop when the requested outcome is complete. Broaden or repeat checks only for new changes, failures or unresolved evidence.
6. Report the delivered scope, actual verification and remaining limits. A roadmap item or archived brief is context, not an instruction to implement the next feature.

For planning and completion questions, start at the [planning index](../planning/README.md) and main roadmap. Name workstream folders with an identifier plus a plain description of at most three words, never an identifier alone (for example `ex1-local-calculations`). Group finished evidence by workstream; keep implemented plans with outstanding declared acceptance under `verification/<workstream>/`. A completed feature slice does not automatically close an umbrella application plan. Preserve dated evidence and repair incoming/relative links when moving files.

Keep historical evidence separate from a new verification run. Do not claim native GUI behavior from headless tests, or native performance from engine-only scale tests.

## Clean up disk usage

Disk cleanup is a required part of finishing work. Delete temporary files, scratch downloads, disposable logs, intermediate exports and generated build output as soon as they are no longer needed. Do not let ignored files or build caches accumulate across tasks merely because they are outside Git.

After required checks and any native verification, use `cargo clean` to remove unneeded Cargo build output, including separate experiment target directories created during the task. First verify the resolved target paths are inside this project and contain only disposable generated output; do not clean while builds or applications are using it. Do not rebuild after cleanup solely to verify cleanup.

Keep binaries and artifacts still needed for pending manual tests or requested delivery, and report why they remain. Preserve source, project assets, configuration, lockfiles, Git history, required local toolchains/dependencies and recorded acceptance evidence. An ignored directory is not automatically disposable. Remove only files whose purpose and safe regeneration are understood; never use a blanket `git clean -fdx` for this policy.

## Protect the engine contract

- Instantiate nodes once per document instance. Preserve surviving runtime/Taffy IDs during state changes, structural updates and keyed reordering; never rebuild the whole UI tree as a shortcut.
- Record dependencies when expressions actually read state. Replace reverse subscriptions after evaluation, including when computed values stay equal. Inactive branches remain unsubscribed; same-value writes remain no-ops.
- Validate appended subtrees/templates and record-array replacements before mutation/allocation. Remove bindings, reverse-index edges, author IDs, text contexts and hit geometry with removed nodes.
- Keep protocol, headless engine and native browser separate. Use Taffy, Parley and one Vello backend; no HTML, WebView, JavaScript or virtual DOM.
- Keep scrolling and focus presentation-owned. Explicit reload/navigation may start a new document instance; failed loads preserve the live document/source.
- Retain instrumentation separating expression, allocation/removal, layout/shaping and rendering costs. Do not introduce performance optimizations without a concrete problem or evidence.

Update the format and architecture docs when implemented behavior changes. Networking and other roadmap work require a separately requested scope.

## Verification and environment

For code changes, run:

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

Use relevant automated regressions and an observed native smoke check for changes to native interaction/rendering when available. State clearly which checks were headless, observed natively or unavailable.

For documentation-only changes, check Markdown formatting, local links and git diff --check. Do not rerun unchanged application tests/builds without a concrete reason. Leave changes uncommitted unless asked to commit.

This checkout can use an existing ignored workspace-local GNU toolchain via `. .\scripts\use-local-rust.ps1`. Follow the developer README for prerequisites; reuse the installed/provisioned environment rather than repeating bootstrap work. The script affects only its PowerShell session. Keep toolchain/environment failures distinct from source regressions.

### Manual testing handoff

After every implementation, assess whether manual tests are applicable and report that assessment in the final response. Automated unit/integration tests and an agent's observed native checks do not replace clear instructions the user can follow.

When manual tests are applicable, provide a short checklist in the response or link directly to one in the implementation's verification/completion record. Write it in plain, understandable language and include:

- **Setup:** prerequisites, the document/example to open, and exact launch commands or configuration where needed.
- **Steps and expected results:** concrete actions in order, with an observable expected outcome for each scenario. Avoid vague instructions such as "test navigation" or "verify it works."
- **Status:** distinguish checks already performed by the agent, checks still requiring the user, and checks unavailable in the current environment. Say whether repeating a passed check is optional; never present an unperformed check as passed.

In chat responses, link local files using absolute paths, optionally followed by `:line`. Do not use `#section` fragments for local-file links; they do not navigate reliably in the app. Internal documentation links can retain ordinary Markdown anchors.

Keep the checklist limited to the implemented scope and relevant regression risks. Do not ask the user to test functionality that is still on the roadmap. Do not invent manual work for a change adequately covered by automated checks or documentation review.

If no manual tests are needed, explicitly state **"No manual tests are needed for this change"** in the final response and briefly explain why, such as a documentation-only change or a headless change fully covered by focused automated tests. Do not leave manual-test applicability implicit.

## Historical briefs

- [Finished Codex bootstrap brief](finished/JSON-Browser-Codex-Setup.md): original M0–M2 assignment, retained for historical context. It is not an active work order.
- [Completed implementation record](../planning/finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md): developer-facing summary through M7.2.
