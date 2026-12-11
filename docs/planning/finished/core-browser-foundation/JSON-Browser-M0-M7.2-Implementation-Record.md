# JSON Browser — completed implementation record, M0–M7.2

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Status:** Finished for the scopes listed below.  
**Implementation dates:** 2026-10-13 to 2026-10-14.  
**Recorded:** 2026-10-14.  
**Scope:** The foundation and implementation increments delivered in the local-browser development cycle, through local document navigation. HTTPS loading and broader browser features are not marked complete.

The browser can open a local JSON application, render native UI, accept pointer/keyboard input, edit state, create/remove tasks, reload a document and navigate to another local document without HTML, JavaScript or a WebView. The task manager and its help page are the reference application for this capability.

This is a completed-work summary. The detailed automated/native evidence remains in [VERIFICATION.md](../../../VERIFICATION.md); the current contracts are [JSON_FORMAT.md](../../../JSON_FORMAT.md) and [ARCHITECTURE.md](../../../ARCHITECTURE.md). The original AI bootstrap brief is archived under docs/ai as [JSON-Browser-Codex-Setup.md](../../../ai/finished/JSON-Browser-Codex-Setup.md).

## Completed milestones

| Milestone | Delivered scope | Status |
| --- | --- | --- |
| M0 — Tooling, protocol and engine | Rust 2024 Cargo workspace; separate protocol, headless engine and native browser crates; strict JSON validation; persistent node arena; actual-read dependency tracking and reverse subscriptions. | Complete |
| M1 — Native rendering | Winit window, Taffy layout, Parley shaping and one Vello CPU backend with softbuffer; embedded default demo and explicit local file loading; resize/DPI handling and clean close. | Complete |
| M2 — Pointer interaction | Layout-aware hit testing, button actions, numeric state updates, selective reevaluation and cached text updates without tree reconstruction. | Complete |
| M3 — Structural updates | JSON append/remove actions; candidate validation before allocation; fresh generational IDs for inserted nodes; complete subtree cleanup and stable surviving runtime/Taffy IDs. | Complete |
| Layout/input follow-up | Correct row/column sizing and text measurement; automatic row wrapping; bounded long labels/buttons; explicit state/view mutation results; redraw only for relevant changes and feedback. | Complete |
| M4 — Viewport scrolling | Vertical wheel/trackpad-delta handling, clipping, scroll-aware painting/hits and clamping after resize, text or structural changes; presentation-owned offset. | Complete |
| M5 — Keyboard and editable inputs | Tab/Shift+Tab focus/reveal, Enter/Space activation on release, single-line text fields, caret/selection/navigation/deletion and two-way state updates. | Complete |
| M6.1 — Actions and conditionals | Expression-valued set, boolean toggle and lazy if expressions; exact active-branch subscriptions; initial two-task JSON reference app. | Complete |
| M6.2 — Dynamic properties | Visible/enabled/color/background bindings; conditional note sections, completed-task filtering, disabled editing and state-driven palettes without replacing hidden nodes. | Complete |
| M6.3 — Keyed collections | Declared arrays of flat scalar records; immutable string keys; one-level repeat templates; item bindings/inputs; insert/setitem/toggleitem/removeitem; equality, counts and membership checks; dynamic task creation/removal. | Complete |
| M7.1 — Reload | F5 and Ctrl/Super+R; candidate parsing, validation, instantiation, shaping and layout before commit; failed reload preserves the live document; successful reload resets session state/input/scroll. | Complete |
| M7.2 — Local navigation | Literal navigate actions; headless host requests; pointer/keyboard dispatch; relative paths based on the current document directory; destination reload source; failure preservation; task-manager/help round trip. | Complete |

M7's reload and local-navigation increments are finished. The broader M7 roadmap still includes HTTPS loading with defined security boundaries.

## Engineering guarantees retained

- Runtime nodes and Taffy IDs remain stable during ordinary state updates and for surviving keyed records/subtrees. Explicit reload/navigation starts a new document instance; IDs are scoped to that instance.
- Dependencies are recorded at actual state reads. Reevaluation replaces subscriptions even when the computed result is equal; inactive conditional branches do not subscribe.
- Same-value writes are no-ops. Field edits notify only the corresponding collection/key/field subscribers and do not reconcile every repeated row.
- New subtrees/templates and replacement record arrays validate before state changes or allocation. Removal releases bindings, reverse-index edges, author-ID lookups, text contexts and hit geometry.
- Scrolling writes no document state, reevaluates no bindings and performs no shaping/layout. Color changes repaint without shaping/layout; enabled changes refresh interaction; visibility changes layout without reshaping unchanged text.
- Hidden nodes retain identities, subscriptions and cached text, but have no layout space, painting, hits or Tab stops. Hiding/disabling/removing controls cancels stale focus/held activation.
- Reload/navigation prepares the complete replacement before switching the live document/source. Failed loads remain nonfatal; successful transitions reset session state, scrolling and focus in the existing native window.
- Protocol and engine contain no window, renderer, filesystem or HTTP loading code. Browser code owns loading and presentation; no HTML, WebView, JavaScript or virtual DOM was introduced.

## Reference documents

| Document | Purpose |
| --- | --- |
| [hello.json](../../../../examples/hello.json) | Embedded/local counter baseline and selective update proof. |
| [dynamic.json](../../../../examples/dynamic.json) | Targeted subtree insertion/removal and cleanup. |
| [scrolling.json](../../../../examples/scrolling.json) | Long-document scrolling, scrolled interaction and clamping. |
| [inputs.json](../../../../examples/inputs.json) | Keyboard focus, shared editable state and input removal. |
| [task-manager.json](../../../../examples/task-manager.json) | Editable keyed tasks, creation/removal, sidebar previews, notes, counters, completion, filtering and local navigation. |
| [task-manager-help.json](../../../../examples/task-manager-help.json) | Second local document and authored return link. |
| [M6.2 fixture](../../../../crates/browser/tests/fixtures/task-manager-m62.json) | Preserved fixed-task regression baseline. |

Returning through the help page's Back to tasks link creates a fresh task-manager instance. It is authored navigation, not browser history or session restoration.

## Verification and incremental-update evidence

The final M7.2 checkpoint recorded these results on Windows 11 with the workspace-local Rust 1.99.0 GNU toolchain:

| Check | Recorded result |
| --- | --- |
| cargo fmt --all -- --check | Pass |
| cargo clippy --workspace --all-targets -- -D warnings | Pass |
| cargo test --workspace | Pass: 79 tests — 16 protocol, 25 engine, 38 browser |
| cargo build --workspace | Pass |
| git diff --check | Pass |

These are implementation verification results, not new test runs performed while writing this summary.

Headless engine/layout/input/Vello regressions and observed native GUI smoke checks are separate evidence:

- In a 10,000-node document, changing one label reevaluates exactly one binding, preserves unrelated text allocations and all node IDs, and adds/removes no nodes. A color update at the same scale queues paint only.
- In a 10,000-record document with 30,001 runtime nodes, one title edit reevaluates its two subscribers, retains every ID and unrelated text allocation, and queues no structural work.
- Collection insertion adds only new template instances; one task adds 17 nodes across the sidebar, preview and card views. Deletion removes those instances and subscriptions; host reordering preserves surviving runtime/Taffy IDs and shaping.
- Instrumentation distinguishes state writes, binding evaluations, changed/created/removed nodes, layout passes, text measurements, rendered frames and visited/painted nodes. Full-frame traversal/rasterization and aggregate evaluation costs remain visible rather than being attributed to binding reevaluation.
- Native smoke checks observed scrolling and shifted hits, keyboard/text editing, task creation/completion/filtering/removal, empty-list recovery, failed reload recovery, successful reload, failed navigation recovery and a task-manager/help/return round trip.
- The final native navigation check confirmed that reload targets the navigated help file and that keyboard activation returns to the task manager's authored initial state in the same window.

The detailed per-milestone record preserves exact counters, test totals, native observations and verification limits. It remains the source for evidence beyond this summary.

## Remaining scope and limits

- HTTPS loading and its validation/security boundaries remain a separate increment. Local path syntax rejects URL schemes and explicit network-share/device prefixes; it is not a filesystem sandbox.
- Browser history, cached page/session restoration, address bar, file picker, tabs, persistence, accessibility integration and packaging/installers are not implemented.
- Collections have fixed scalar record schemas, immutable string keys, one-level repeats and single-line strings. Nested arrays/records/repeats, arbitrary array expressions and action sequences are unsupported.
- Dynamic properties are limited to visible, enabled, color and background. Color bindings use validated literal/conditional palettes; dynamic font/layout properties are unsupported.
- Clipboard, undo/redo, drag selection, multiline/numeric/password fields and IME composition remain outside the editable-input scope.
- Nested/horizontal document scrolling, scrollbars and animations are unsupported. Rendering still redraws full frames; hidden bindings stay active and changed hidden text still shapes normally.
- Insert/remove/whole-array replacement perform linear collection validation/reconciliation. Filtered counts read their relevant boolean field across the collection; selective field updates do not make these aggregate costs constant-time.
- Linux/WSLg, physical monitor/trackpad changes and native 10,000-node/record performance remain unverified. Headless DPI/delta and scale tests do not substitute for those native checks.

The [current roadmap](../../../../README.md#roadmap) identifies remaining development work; this record describes the completed scopes above.
