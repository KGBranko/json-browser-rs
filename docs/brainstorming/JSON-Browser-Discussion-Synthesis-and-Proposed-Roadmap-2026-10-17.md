# JSON Browser Discussion Synthesis and Proposed Roadmap

**Date:** 17 October 2026

**Author:** Codex, for discussion between Branko, ChatGPT and other reviewers

**Status:** Proposal. The existing implementation roadmap remains unchanged; no implementation is authorized by this document.

## Recommendation

Keep the vision and adopt the narrower extension sequence. Introduce EX1, an independently loaded calculation action, before M10. Divide EX1 into a short technology feasibility experiment and a separate browser integration step, with a checkpoint between them.

After EX1, the recommended default is to resume M10–M13, then demonstrate a visible extension, independent service composition and custom drawing. This gives the project one bounded architectural experiment while retaining a route to a useful application. Later experiments remain individually selectable.

## Comparison of the three documents

| Topic | Original vision | Codex review | ChatGPT response and proposed synthesis |
| --- | --- | --- | --- |
| Purpose | Open native application platform; independent logic, UI and composition. | Supports the direction. | Agrees. Preserve this purpose. |
| First architectural step | Registries for built-in components and actions. | Prove one narrow external entry point first. | Adopts that change. Keep existing dispatch unless the experiment exposes a specific need. |
| Internal model | Proposes a normalized model distinct from authoring syntax. | Existing typed structures may already suffice. | Agrees. Reuse them initially. |
| Module technology | Portable modules investigated relatively late. | Test the executable boundary early. | Proposes Wasmtime components and WIT as the first candidate. Evaluate before committing. |
| State integration | Tracked extension reads, private state and host-managed writes. | Begin with explicit inputs and a validated result. | Adds the important distinction between an invoked action and an automatically reactive computation. |
| Custom UI | Lifecycle, drawing, input and eventual accessibility. | Accessibility semantics belong in the first UI contract. | Agrees and explicitly retains a later custom-drawing experiment. |
| Trust and limits | Capability rules and resource governance. | Keep initial execution explicitly local and trusted. | Adds remote-document exclusion and resource limits to EX1. Make authorization precise. |
| Roadmap | Broad experimental phases based on an M7.2 snapshot. | Reconcile with implemented M8–M9 and planned M10–M13. | Proposes EX1 before M10 and a checkpoint afterward. Adopt that placement provisionally. |

Sources: [original vision](JSON-Browser-Vision-and-Extensible-Runtime-Architecture-v1.md), [dated Codex review](JSON-Browser-Extensible-Runtime-Architecture-Review-2026-10-17.md), and a privately archived ChatGPT response.

ChatGPT's response is an architectural judgment based on the review, not independent repository verification. Agreement between the documents does not establish that the proposed module integration works.

## Current implementation baseline

The repository HEAD inspected for this proposal is `2d3b6293bbb6020ae5da0b5f7175605ed06ae437`. The brainstorming files are untracked. Record HEAD and relevant working-tree changes again when implementation actually starts.

The [current roadmap](../planning/finished/m8-m13-application-features/M8-M13-Roadmap.md) records M8 HTTPS loading and M9 browser navigation/history as implemented. M10 images, M11 server communication, M12 persistence and M13 controls/accessibility remain planned. The current [browser dependencies](../../crates/browser/Cargo.toml) do not include Wasmtime.

The [task manager](../../examples/task-manager.json) already uses scalar count expressions for total and completed tasks. The [protocol](../../crates/protocol/src/lib.rs) and [engine](../../crates/engine/src/lib.rs) can therefore supply useful scalar inputs without introducing arbitrary record-array transport to an extension.

## Refinements to the ChatGPT proposal

### Split feasibility from browser integration

Wasmtime components with a small WIT interface are a reasonable first candidate. However, building a module and embedding it in this project are separate feasibility questions.

The [README](../../README.md) records verification with `x86_64-pc-windows-gnu`. Wasmtime's current support table lists that target as Tier 2 and `x86_64-pc-windows-msvc` as Tier 1. This is a reason to test the actual host toolchain early, not evidence that GNU support is broken. Select a stable release and verify its requirements; do not design against an unpinned development API. [Wasmtime support tiers](https://docs.wasmtime.dev/stability-tiers.html)

A first Rust-authored guest establishes independent compilation. Language neutrality remains a separate claim to demonstrate with another language before stabilizing a public interface.

### Require explicit authorization for a local module

Being stored on disk must not automatically make a document trusted. For EX1, require a developer launch option or equivalent explicit configuration that binds one module to one selected local application. The exact command syntax can be decided during implementation.

The document refers to the authorized module by logical identifier; it does not receive permission to load arbitrary paths. Reloading the same authorized document may retain the grant. Navigating to another document drops it; history does not silently recreate it. HTTPS documents cannot load or invoke the module, even when a local application previously used it.

Prefer rejecting an unsupported remote extension declaration before committing the candidate document, with a clear error and the current document preserved. Do not silently ignore the action and present a partly functioning application.

### Preserve the existing crate boundaries

The protocol describes and validates the experimental action's structure, input expressions and output destination. The headless engine evaluates the inputs and emits a request. Browser-owned host code resolves the authorized module, validates its interface, executes it and supplies the result for validation and commit through the engine.

The existing navigation-request pattern demonstrates this separation of intent from I/O. Reuse that principle without inventing a general effect framework. Wasmtime loading and execution should not enter the protocol or headless engine.

### Separate the guest function contract from host scheduling

A synchronous calculation interface does not require execution on the native UI thread. Module loading, compilation and execution should leave the window responsive. A single bounded worker and one in-flight invocation are sufficient for the initial experiment; a public asynchronous service API is unnecessary.

Capture inputs at activation. Reject stale results after document replacement. Define relevant-input and output-destination conflict handling before integration: the proposed default is to discard a result when its captured inputs or destination have changed before commit, while preserving unrelated user edits. Report the discard and allow a new invocation. EX1 must not silently overwrite newer work.

Keep computational failure separate from state rollback. A failed invocation contributes no output write; it does not undo edits made before or during its execution.

### Bound loading as well as execution

Set explicit limits for module bytes, input/output sizes, guest memory, invocation work and pending work. Enforce bounds before expensive conversion or copying where possible. Do not expose filesystem, network, device or unrestricted WASI interfaces.

Fuel is a guest work budget, not a wall-clock promise. Wasmtime also offers epoch interruption, but neither mechanism interrupts a blocking host call. Compilation and host-side allocations need their own treatment. The experiment must record what is actually bounded rather than describe a guest memory limit as a cap on the whole browser process. [Execution interruption](https://docs.wasmtime.dev/examples-interrupting-wasm.html), [host-call limitations](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html#method.epoch_interruption)

This remains explicitly selected development functionality. Supporting arbitrary downloaded modules requires a later security and distribution scope.

## Proposed EX1 scope

Use a small task-manager variant with a Calculate summary button and a standard text node bound to a new declared string key, such as `extensionSummary`.

The application supplies total and completed counts using the existing expressions `["count", "tasks"]` and `["count", "tasks", "done"]`. The separately compiled module calculates a percentage and remaining count, returning a summary string or a structured error. For example, total 2 and completed 1 could produce "50% complete; 1 task remaining."

The guest contract can use checked unsigned integer inputs and a bounded string result. Exact types and limits are frozen after the feasibility experiment. Counts must be range-checked during conversion. No generic JSON payload API, collection serialization or module-side state lookup is required.

Changing the calculation or summary wording and rebuilding only the module must change the result against the same browser binary. Reload or restart is sufficient. The browser's initial support for the experimental action naturally requires one browser build.

The summary is an explicit snapshot from the last invocation. It does not automatically refresh when tasks change after completion. Label that behavior clearly in the example.

### EX1 acceptance

- Build the guest separately from its documented interface and generated bindings, without depending on private browser crates. Run two guest versions against the same host binary.
- Demonstrate the native button-to-result flow and useful diagnostics identifying the module, operation and cause.
- Reject unauthorized local invocation, HTTPS use, missing modules and incompatible interfaces without compromising the live document.
- Handle guest errors, traps, exhausted execution budgets, excessive memory growth and oversized results without committing the proposed output. Follow a failure with a successful invocation to demonstrate recovery.
- Reject stale or conflicting completions without losing intervening user edits.
- Preserve surviving runtime/Taffy IDs and exact existing subscriptions. An equal result may still involve guest execution and validation, but causes no additional downstream state invalidation.
- Measure binding evaluation, layout/shaping and full-frame rendering separately. Record cold loading/compilation and warm invocation costs, memory observations, build complexity and debugging experience without turning EX1 into an optimization project.
- Run required format, Clippy, workspace tests and build checks, plus an observed native smoke check. Record headless and native evidence separately.

Exclude custom UI, automatic reactive guest calculations, general subscriptions, network calls, package management, live replacement, runtime service discovery and rewriting built-ins as plugins.

## Proposed roadmap

The ordering below is a discussion proposal. Each implementation stage has its own completion decision; selecting EX1 does not authorize the rest.

| Order | Stage | Outcome and stopping point |
| --- | --- | --- |
| 1 | EX1a feasibility | One small host/guest harness using the intended Windows toolchain and a pinned stable runtime. Prove independent loading, typed results, limits and diagnostics. Record costs and a proceed/revise recommendation. Proposed effort cap: one focused development session; stop with findings if toolchain work exceeds it. |
| 2 | EX1b browser integration | Only after EX1a is acceptable, implement the local task-summary action, explicit authorization, bounded scheduling and validated output commit. Complete the EX1 acceptance above and stop. |
| 3 | EX1 checkpoint | Review correctness, build burden, responsiveness and developer experience. Keep, revise or remove the experiment based on evidence. Private engine access, rebuilding surviving nodes, browser rebuilds for guest changes or unmanageable tooling are reasons to revise the approach. |
| 4 | M10 | Deliver the existing static image/icon milestone. Preserve its current bounded scope. |
| 5 | M11 | Deliver same-origin task loading/saving through explicit API actions. Keep networking host-owned; do not require a plugin abstraction solely because EX1 exists. |
| 6 | M12 | Deliver isolated, validated persistent application state through the existing milestone. |
| 7 | M13 | Deliver controls/editing and native accessibility in the existing small increments. These provide useful host capabilities for a later UI extension. |
| 8 | EX2 visible component | Independently deliver a task-status control composed from persistent native primitives. Prove properties, events, focus, keyboard interaction, accessibility exposure, selective updates and host-owned cleanup. |
| 9 | EX3 service composition | Extension A imports a versioned capability from independently loaded B. Substitute a compatible provider and reload without recompiling A. Reject incompatible providers clearly. No marketplace or hot-swapping is required. |
| 10 | EX4 custom drawing | Prove a small independently drawn 2D component through host-controlled drawing, clipping and input using the existing Vello backend. Keep accessibility semantics. GPU/3D and alternate engines remain later questions. |
| Later | Distribution and stable contracts | Validate another guest language, define compatibility/conformance, review permissions and delegation, and establish package integrity/update behavior before supporting untrusted distribution or promising a stable public SDK. |

Returning to M10–M13 after EX1 is a more specific default than ChatGPT's open-ended checkpoint. It gives us a usable application and real controls/accessibility before broadening the UI extension contract. EX2 remains the next extension proof.

Moving EX2 earlier is reasonable if EX1 reveals a concrete composition uncertainty that should be resolved before further UI work. That would be an explicit sequencing change supported by the checkpoint, rather than automatic expansion of EX1. No reliable calendar estimate for later stages is implied.

## Proposed document changes after discussion

| Document | Proposed treatment |
| --- | --- |
| Vision v1 | Preserve the historical M7.2 snapshot. Add a dated M9 status note; revise section 19 to begin with the narrow external-action experiment, bring portable execution and accessibility semantics forward, and retain service composition/custom drawing as separate proofs. Update section 20 only for choices actually accepted. |
| Codex review | Preserve it as the dated assessment. Link a later decision record rather than rewriting it to imply that it approved later choices. |
| ChatGPT response | Preserve the supplied response as consultation evidence. |
| M8–M13 roadmap | If EX1 is selected, record a narrow exception to deferred plugins and place EX1 before M10. Keep this as the authoritative implementation sequence. |
| Short decision record | After agreement, capture the selected EX1 contract, trust/scheduling rules, fixed limits, acceptance, exclusions and reasons to reconsider. Keep this synthesis as proposal history. |

## Points to discuss with ChatGPT

1. Does EX1a followed by EX1b give us a sufficiently small first commitment?
2. Is a scalar task-summary calculation enough to test independent delivery without expanding the data model?
3. Are document-scoped developer authorization and the proposed stale-result rules appropriate for EX1?
4. Should the default after EX1 be M10–M13, or is there a concrete UI-contract risk that warrants EX2 earlier?
5. Do the distinct EX2, EX3 and EX4 proofs adequately preserve the ambition of independently invented UI and composable extensions?

## Evidence boundary

This proposal compares the three discussion documents with current roadmap and source code, and checks relevant Wasmtime documentation. No Wasmtime installation, embedding experiment, application test run or native GUI verification was performed. Only this discussion draft was added; the source documents and implementation roadmap were left unchanged.
