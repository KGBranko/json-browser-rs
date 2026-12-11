# JSON Browser Extensible Runtime Architecture Review

**Date:** 17 October 2026

**Author:** Codex, prepared for Branko and independent expert consultation

**Status:** Architectural assessment and recommendations; no implementation decision is implied.

This review accompanies [JSON Browser Vision, Principles, and Extensible Runtime Architecture v1](JSON-Browser-Vision-and-Extensible-Runtime-Architecture-v1.md). It assesses the proposed direction against the existing implementation and identifies the experiments and unresolved contracts that deserve expert scrutiny.

The overall direction is coherent: JSON describes applications, the native runtime handles shared mechanics, and developers can extend its capabilities independently. The recommendation is to retain that vision and make the first implementation stages considerably narrower. Prove a small external boundary before restructuring the working runtime around a general extension framework.

## Principles worth preserving

The strongest parts of the proposal are:

- **Declarative UI with access to ordinary programming.** JSON can express UI, bindings and action wiring, while conventional code handles algorithms and domain logic. This avoids gradually turning JSON into an awkward general-purpose programming language.
- **Extensions building on other extensions.** Independent reuse and composition are explicit architectural goals. Loading a collection of third-party widgets alone would not demonstrate the full ambition.
- **Runtime ownership of shared state, identity and lifecycle.** Independently developed components need common rules for participating in updates and interacting with their surroundings.
- **A clear distinction between proposals and implemented behavior.** Conceptual examples, historical evidence and future capabilities are appropriately labelled in the vision.

Developer freedom still requires constraints at the integration boundary. Developers can invent what a component does, while the host defines how it participates in state updates, input, layout and cleanup. Those contracts contain much of the engineering difficulty.

Separating ordinary component extensions from alternative runtime implementations is also useful. Replacing a renderer or an entire host requires a different level of compatibility from loading an application component.

## Fit with the current implementation

The existing separation between protocol, headless engine and native presentation provides a useful foundation. The project already has a typed document representation and persistent runtime nodes; it does not need an architectural rewrite merely to introduce extensibility.

The current [engine implementation](../../crates/engine/src/lib.rs) centralizes state writes and subscription replacement. Equal writes are no-ops. Reevaluation replaces subscriptions according to actual reads even when the computed display value remains unchanged. Surviving runtime and Taffy identities are established project invariants.

However, exact dependency tracking currently operates inside the built-in [expression evaluator](../../crates/engine/src/evaluation.rs). It is not yet a general extension-facing reactivity API. Components and actions use closed enums in the [protocol](../../crates/protocol/src/lib.rs) and engine, with related behavior spread across validation, layout, rendering and input.

Consequently, extensibility is a substantial new capability. A component registry by itself would not establish the validation, state, lifecycle or presentation contracts that an external developer needs.

The existing [architecture documentation](../ARCHITECTURE.md) also distinguishes selective engine updates from rendering: the current renderer draws complete frames on demand. Extension experiments should preserve that distinction when reporting performance. Precise binding updates do not establish incremental rasterization or a general speed advantage.

## Changes recommended to the proposed sequence

### Prove one extension entry point before converting built-ins

Phase 1 proposes replacing or wrapping hardcoded dispatch with registries for built-in components and actions. That could become a sizeable refactor before an external developer has demonstrated what the public contract must support.

Introduce one narrow extension entry point alongside the existing built-ins. Extract shared machinery where the experiment exposes a concrete need. A registry solves discovery; it does not settle lifecycle, validation, state or rendering semantics.

The same restraint applies to a normalized intermediate model. The project already parses JSON into typed structures. A further representation should earn its place through a concrete requirement, rather than being added solely to accommodate hypothetical authoring formats.

### Explore the executable boundary earlier

Evaluate portable modules during the first external-logic experiment, before committing to an extensive Rust-specific plugin interface. Otherwise, early interfaces may depend on assumptions that do not survive a separately compiled or isolated module boundary.

WebAssembly components are a reasonable candidate to investigate because typed interfaces and import/export composition already address part of the proposed problem. The [Component Model composition documentation](https://component-model.bytecodealliance.org/composing-and-distributing/composing.html) describes these mechanisms. This supports a focused experiment, not an immediate technology commitment or a claim that application permissions and resource governance are solved.

The vision's distinction between explicitly trusted development modules and untrusted distributed extensions should remain in force. Exploring a portable execution boundary early does not require publishing a general-purpose extension loader.

### Include accessibility in the first UI contract

The vision correctly recognizes accessibility, but Phase 6 places accessibility contracts late in the sequence. A custom control's role, label, focus and keyboard behavior should influence the first visible-component prototype.

Full platform coverage and mature assistive-technology integration can come later. The initial interface should already have somewhere for those semantics to live. An opaque drawing surface alone is insufficient as the default model for an interactive control.

### Make state ownership and execution rules explicit

The proposed lifecycle table leaves several important contracts unresolved:

- Does an extension receive selected properties, scoped state handles or broad access to application state?
- During which operations may it request state changes?
- What happens when a callback fails after performing some work?
- How are results rejected after component removal or document replacement?
- Who owns and releases subscriptions, resources and pending operations?

The starting preference is read-only evaluation, with effects committed through the host afterward. Giving evaluation callbacks unrestricted mutation access would complicate reentrancy, dependency tracking and the visibility of intermediate state.

Cleanup must work when an extension's `destroy` callback never completes. The host should own subscriptions, resource handles and pending work, and reject results associated with a removed component or a previous document instance.

These are design questions for the proposed extension system, rather than findings of a security defect in the current implementation.

## Library reuse and runtime service composition

Ordinary library reuse and runtime service composition both support the goal of developers building on each other.

A calculation helper can be packaged with its consumer. An independently loaded and replaceable service deserves runtime imports when that independence is useful. Making every reusable function a runtime service would add unnecessary lifecycle and versioning complexity.

Keep extension-to-extension composition as an explicit goal, while allowing ordinary dependencies to remain implementation details. The first successful composition experiment should demonstrate why independent service identity is valuable for its particular use case.

## Recommended first experiments

### An independently compiled calculation action

The first experiment should load a separately compiled calculation action without rebuilding the browser. JSON supplies typed inputs and names an existing output state key. The module returns a value; the host validates it and applies it through the existing mutation path.

This creates a small, understandable boundary. The module does not need a general engine pointer or unrestricted application-state access to demonstrate useful custom logic.

Success criteria:

- A changed module loads without rebuilding the browser.
- Invalid results or module failures preserve application state.
- Equal results cause no state-update work.
- Surviving node IDs remain stable.
- Unrelated bindings remain untouched.

Keep the experiment local, explicitly selected and experimentally versioned. Package management, a generalized component registry and dynamic unloading are not needed to answer this first question.

### A visible custom component

The following experiment should implement the vision's independently delivered visible component, initially using host-native primitives and persistent nodes.

It should test property updates, emitted events, layout, keyboard focus, accessibility semantics and cleanup. Relevant state changes should update the component; unrelated changes should not needlessly reevaluate it. Surviving runtime and presentation identities should remain stable.

These demonstrations answer distinct questions. A calculation action proves an executable boundary and state integration. A visible component proves UI extensibility. Both should precede commitments to advanced graphics surfaces or a broad extension framework.

## Product focus and developer experience

The vision could answer the initial audience question more sharply: which developers should find their everyday work easier first?

The recommendation is to keep the task manager and a small form or dashboard as the proving ground. Measure authoring effort, debugging clarity and interaction quality alongside engine counters. A technically open platform still needs a compelling everyday development experience.

Useful evidence would include whether an independent developer can understand a module error, discover the available inputs and outputs, and complete a useful extension without learning private engine internals. The architecture should be judged partly by that experience.

## Reconcile the historical snapshot and existing roadmap

The vision's M7.2 snapshot is explicitly historical. It is not misleading on its own, but it should not be used as the current implementation inventory.

The current [M8–M13 roadmap](../planning/finished/m8-m13-application-features/M8-M13-Roadmap.md) records HTTPS document loading and browser navigation/history as implemented in M8 and M9. M10–M13 remain planned, covering images, server communication, persistence and essential controls/accessibility. Plugins remain deferred in that plan.

The proposed extension experiments should be reconciled with this existing roadmap before selecting implementation work. This review does not choose whether an extension experiment should precede or follow the remaining application milestones.

## Questions for independent experts

1. Is a narrow extension entry point alongside the existing built-ins a sound first step, or is there a concrete reason to introduce general registries first?
2. Which module execution boundary best tests independent delivery without prematurely committing the project to a large public API?
3. Should initial modules receive only typed values, or are scoped tracked-state handles necessary for the first useful use case?
4. Which lifecycle, failure, cancellation and resource-ownership rules must be established before the first custom UI component?
5. Which accessibility and input semantics belong in that initial component contract?
6. Where does independently loaded service composition provide enough value to justify its versioning and lifecycle costs?
7. Which reference application and developer-experience measures would most convincingly validate the platform?
8. What result from the proposed experiments would justify rejecting or substantially revising this architecture?

Experts are invited to challenge both the vision and these recommendations, especially where a smaller design could provide the same practical freedom.

## Assessment scope

This assessment is based on the vision document and a read-only review of current repository documentation and relevant protocol, engine and browser code. No implementation was changed, and no new application tests or native GUI checks were performed for this assessment. Existing verification records remain historical evidence; this review is not a fresh performance or security audit.
