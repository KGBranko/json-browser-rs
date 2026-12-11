# Agent instructions

- Be direct and respectful. Inspect existing code; prefer the smallest maintainable change.
- Do not overthink or enter open-ended development loops. Implement only the requested scope; avoid unnecessary code, features, abstractions, refactors and tests. Stop when the outcome and required checks are complete.
- Preserve surviving runtime/Taffy IDs and exact actual-read subscriptions. Same-value writes are no-ops; never rebuild the UI tree for state updates.
- Keep protocol, engine and browser separate. Use Taffy, Parley and one Vello backend; no HTML, WebView, JavaScript or virtual DOM.
- Validate before allocation, clean up removed runtime/presentation data and update implementation docs.
- Code checks: cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo build --workspace.
- Docs-only checks: Markdown, local links and git diff --check. Do not repeat unchanged application checks without a concrete reason.
- Disk cleanup is mandatory: delete disposable files as soon as their use is finished, and clean generated build output after required checks. Use `cargo clean` for Cargo output once it is no longer needed; retain artifacts needed for pending manual tests or delivery. Preserve source, assets, configuration, lockfiles, Git history, required toolchains and recorded evidence. Follow the cleanup guidance in [docs/ai/README.md](docs/ai/README.md).
- Report changes, checks and limits; distinguish headless tests from observed native GUI checks. Do not start roadmap work automatically.
- Before planning, implementation, completion reporting or selecting next work, read the [planning index](docs/planning/README.md) and main roadmap. Follow their workstream folders and status rules: `active/`, `verification/`, and grouped `finished/`. Implementation complete does not mean acceptance complete; a finished feature does not automatically close its parent plan. Update indexes, status and links when moving or closing plans.
- Name planning workstream folders with an ID plus a plain description of at most three words, such as `ex1-local-calculations`. Never use a milestone ID alone.
- After every implementation, provide clear manual-test instructions when applicable: setup, steps, expected results and whether each check was performed or remains pending. If none are needed, explicitly state that and briefly explain why. See the manual testing handoff in docs/ai/README.md.

Detailed guidance: [docs/ai/README.md](docs/ai/README.md).
