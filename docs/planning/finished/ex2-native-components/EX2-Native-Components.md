# EX2 - independently delivered native components

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Prepared:** 18 October 2026, following the request to continue the main plan and roadmap.

**Status:** Complete within the local opt-in Windows boundary on 18 October 2026. [EX2a composition](EX2a-Composition-Feasibility.md), [EX2b interactive events](EX2b-Interactive-Events.md) and [EX2c native integration/acceptance](EX2c-Native-Integration.md) have their declared evidence. The parent EX2 outcome is closed. Manual repetition is optional; user acceptance has not been separately reported. EX3/EX4 remain planned and unselected.

**Authority:** The [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) and [planning status rules](../../README.md) apply. M8-M13 remains complete within its recorded Windows boundary. This plan does not reopen that acceptance or start EX3/EX4.

## Outcome

An independently built local component supplies a task-status interface composed from the existing native primitives. The host owns persistent runtime/Taffy nodes, application state, input, focus, accessibility and cleanup. Replacing the component with a compatible second build changes its interface without rebuilding the host.

Complete EX2 only after properties, semantic events, native keyboard/focus/accessibility and removal/replacement have their own evidence. A successful Wasm call or headless subtree test alone cannot close EX2.

## Existing implementation to reuse

- `json-browser-protocol` supplies the typed JSON node/expression grammar and validation. Do not add another normalized application representation.
- `Engine::append_child` validates candidate subtrees and live author-ID collisions before runtime allocation. `remove_subtree` releases owned nodes, bindings, reverse subscriptions and author IDs, and reports presentation cleanup.
- `Engine::write_state` already provides checked writes, exact actual-read subscriptions and equal-write no-ops. Property updates should use those paths rather than asking a guest to return a replacement tree.
- The browser already presents persistent native primitives through Taffy, Parley and Vello CPU and exposes standard controls through AccessKit. Extension semantics must participate in that same path.
- EX1 establishes separately compiled Wasmtime components, no-import preflight, finite execution limits and explicit local host authorization. Its calculation WIT contract and grants do not implicitly authorize components.

## Reviewable batches

| Batch | Frozen outcome | Exit evidence |
| --- | --- | --- |
| EX2a - composition feasibility (complete) | An excluded standalone host loads a separately built, experimentally versioned component description and mounts a bounded read-only native subtree into the existing engine. | [Passed headless evidence](EX2a-Composition-Feasibility.md): independent guest A/B on one host, property isolation, stable runtime identity, exact subscriptions, preflight rejection and deterministic removal. |
| EX2b - interactive contract (complete) | Extend the proven boundary with one task-status interaction: a semantic completion request that the host validates and applies. Define properties, instance/event identity, failure behavior and native control semantics together. | [Passed headless evidence](EX2b-Interactive-Events.md): scoped authority, stale-instance/conflict/failure rejection, incremental checked effects, real guest recovery and cleanup. |
| EX2c - native integration (complete) | Explicit local opt-in authorization and a native task-status example using the existing presentation, input and accessibility paths. | [Passed Windows evidence and repeat instructions](EX2c-Native-Integration.md): pointer/keyboard, focus, narrow layout, actual Narrator output, focused removal, lifecycle and A/B on one unchanged host. |

Stop after the selected batch and reconcile status. If EX2a exposes a different ownership or event design requirement, revise this plan with evidence before implementing EX2b. Do not solve uncertain contracts by expanding the first batch.

## EX2a adopted implementation boundary

Keep the first proof under `experiments/ex2` with separately buildable host and guest packages excluded from ordinary workspace builds. Reuse the installed Windows GNU environment and the released versions already proven by EX1; verify their actual builds and record lockfiles. Default browser builds must retain their current dependency graph and document grammar.

Use a small WIT interface, experimentally versioned as `json-browser:ex2@0.1.0`, that returns a JSON subtree description. The guest defines the composition; the host must not hardcode its visible tree. The guest has no host imports, shared state access, filesystem, network or presentation handles. Description is an initialization operation, not a callback on every property update, layout pass or paint.

The first candidate uses only containers and text. Its declared property slots are a string task label and a boolean completion value. Expressions may read those slots and use existing pure scalar expressions; undeclared state/collection/item reads are rejected, including inactive branches. No control actions, resource loading, collections, structural actions, navigation or nested executable components enter this first proof.

The host explicitly maps property slots to existing application scalar keys. It scopes all guest author IDs to the selected component instance and resolves property references in the typed candidate before insertion. This is bounded source preparation, not a second live runtime or a virtual DOM. Validate the complete description, property types, mapping and scoped IDs before appending it. Failed candidates preserve the live tree and state.

Ordinary engine bindings then own reactive display. Changed properties retain surviving runtime IDs, allocate no replacement nodes and reevaluate only actual subscribers. An inactive property branch stays unsubscribed. Same-value and unrelated writes cause no component work. Two component instances may use the same guest IDs without colliding or acquiring each other's property mappings.

The host owns the mounted root and cleans it through the existing subtree removal path. No guest `destroy` callback is required for release. Guest execution/store lifetime ends before the mounted subtree begins its ordinary engine lifetime. Removing it must not remove siblings or leave bindings, reverse edges or author IDs behind. Presentation cleanup and Taffy identity are separately verified in EX2c.

### Bounds and failures

Start with EX1's finite Wasm file, fuel, memory/table/instance and stack ceilings; record the actual EX2 configuration. Apply limits before initialization and include canonical result cleanup in the metered work. Never load arbitrary serialized native artifacts.

Bound the returned JSON description at 16 KiB, with at most 64 nodes and a nesting depth of 8, before runtime allocation. Check byte length before JSON decoding and apply structural/property checks before mounting. The host may allocate during Wasm result lifting and JSON decoding; these limits are not a total process-memory or compiler-time cap. Keep the proof synchronous and headless. UI scheduling and explicit local source/module grants belong to EX2c.

Reject malformed/incompatible/importing components before invocation where their contract permits preflight. Reject invalid description JSON, forbidden primitives/actions/reads, wrong property types, duplicate IDs and over-limit descriptions before mounting. Demonstrate a valid component after guest or candidate failure. EX1's older fault evidence is supporting precedent, not a new EX2 test result.

### Finite EX2a acceptance checklist

1. Build the guest from an isolated directory containing only its source, WIT, manifest and lockfile; no private browser-crate dependency. Inspect the actual component imports/exports.
2. Run guest A and a visibly different guest B against the same hashed standalone host executable. The host compiles the selected ordinary Wasm bytes; no host rebuild occurs between runs.
3. Mount two instances beside unrelated host content. Confirm scoped IDs, separate property mappings and unchanged sibling IDs.
4. Change relevant properties, same values and unrelated state. Assert surviving runtime IDs, zero update allocations/removals and exact actual-read subscriptions, including a branch switch whose effective text stays equal.
5. Reject invalid descriptions and failed guest calls without changing live state, nodes or subscriptions. Include an inactive forbidden read, a duplicate ID, wrong mapped property types and finite-bound violations.
6. Remove one instance. Its nodes, bindings, subscriptions and IDs disappear; its sibling survives. Re-mounting uses fresh generational IDs. Recover with a valid guest after a failure.
7. Run the required workspace checks and equivalent explicit experiment formatting/Clippy/tests/build commands. Confirm ordinary browser dependencies remain unaffected. Record the tested revision plus the uncommitted diff and the limits of headless evidence.

EX2a needs no native manual tests: it does not change browser behavior. Provide exact repeat commands with its evidence. Do not claim visible pixels, Taffy identity, keyboard/focus or accessibility from these engine checks.

## Event and native contracts

### Selected EX2b contract - 18 October 2026

Keep EX2b headless. Extend the experimental WIT interface to `json-browser:ex2@0.2.0`, adding a synchronous completion-request function that accepts the current boolean and returns a requested boolean through a fresh limited store. Guest A/B retain separate compositions. Descriptions may add existing native buttons whose only action is experimental `ex2emit` with the fixed `toggle-completed` event. The adapter rejects arbitrary guest actions; normal document construction, appends and direct action execution cannot authorize event emission.

The trusted host mounts a component with an explicit boolean output-key mapping. The engine owns opaque document/instance identities, generational source IDs and one pending event with no backlog. A button activation captures its current completion flag without writing state or adding subscriptions. The host dispatches once and completes by identity; only the engine's checked write path applies a successful boolean result. Wrong/duplicate/old-document completions cannot consume newer work. Matching failed/conflicting completions are consumed without a write. Any actual intervening output mutation, including A-B-A, rejects the result; same-value and unrelated/label writes do not. Removal, replacement, cancellation and loss of source interactivity reject late results. Host worker occupancy/cancellation remains EX2c.

Use an ordinary native button, with computed Complete/Reopen wording and a separate status line. Its role is Button, its accessible name comes from computed text, and existing host focus/keyboard/hidden/disabled rules apply. No checkbox state or extra wrapper focus stop is invented. Native observation remains EX2c; EX2b proves the action/ownership rules headlessly.

Acceptance is finite: typed/preflighted WIT and independent A/B execution on one hashed host; ordinary-document rejection before allocation; scoped activation and host-only completion; stable IDs/exact subscriptions/no-op effects; cross-instance/document/duplicate/cancellation/removal/hidden/disabled/conflict rejection; real guest failure/recovery; workspace and excluded experiment checks; updated implementation/status/evidence and repeat instructions. Do not implement browser loading, workers, native interaction, EX3 or EX4 in this batch.

- One host-owned component-instance identity and document generation must guard emitted events and any asynchronous completions. Removed/replaced instances cannot affect current state; failed candidate loads preserve current instances.
- A semantic event requests an effect. The host chooses allowed application actions; declaring an event does not confer arbitrary state, navigation, file or service authority. Define rejection and same-value behavior explicitly.
- Property evaluation and layout/measurement remain pure. Guest event handling may return a bounded request, but only the state owner commits validated changes.
- Use existing native primitive semantics for focus order, keyboard activation, labels, values and accessibility actions. State which control represents the task status and what a reader announces. Do not add inaccessible wrapper focus stops.
- Source/module authorization, worker occupancy, cancellation and failed/successful reload/navigation must have explicit lifetimes. Reuse existing mechanisms only when their component semantics match; EX1's calculation grant is not a generic permission system.
- Host removal must release presentation/focus/accessibility data even after a guest trap or nonterminating cleanup. Native checks must observe this behavior, including removal while focused.

These are bounded questions for later batches, not authorization for a general registry, reusable plugin framework, automatic guest reactivity, service composition or custom rendering.

## EX2 completion boundary

### Selected EX2c scope - 18 October 2026

Add an opt-in `ex2` browser feature and explicit `--ex2-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY` launch configuration. Bind one local application, immutable module snapshot and named native container/two state properties. JSON cannot select module paths or authorize itself. Keep ordinary builds free of the Wasmtime host dependency. Use the existing loader for serialized background preflight/description generation. Commit the complete mounted candidate transactionally; failed candidates preserve the live source, state, grant and valid event. Successful same-source reload retains the module snapshot but creates fresh engine/component identity. Successful navigation away revokes the grant; history cannot reauthorize.

Run completion requests on one bounded worker with no backlog or UI-thread join, finite production fuel/memory limits and explicit epoch cancellation/deadline checks. Engine invalidation and actual worker occupancy remain separate. Drop late results after removal/reload/navigation/close; preserve busy capacity until the matching completion is consumed. Native primitives continue through the existing View/Taffy/Parley/Vello/input/AccessKit paths. Provide one local example with label/completion properties, host hide/disable/remove controls, unrelated content and navigation.

Finite acceptance: automated source/grant/preflight/stale/worker/cleanup and native-presentation regressions; required default/optional/experiment checks; observed Windows A/B execution on one opt-in binary; property updates and repeated completion/reopen; Tab/Shift+Tab and Enter/Space; pointer targeting after scroll/narrow resize; hidden/disabled behavior; accessibility inspection and actual reader output; removal while focused; failed load/reload/recovery and navigation/revocation. Record any unavailable scenario as pending, not passed. Worker occupancy/cancellation races use deterministic headless gates; sustained native interaction during long guest execution is not claimed without separate observation. Stop at this EX2 checkpoint; no EX3/EX4 or distribution work starts automatically.

EX2c must provide a finite manual checklist with setup, exact commands, steps, expected results and performed/pending status. Cover property updates, repeated activation, Tab/Shift+Tab and keyboard activation, pointer targeting after scroll/resize, disabled/hidden behavior, reader exposure, removal while focused, navigation/reload/failure recovery and compatible A/B replacement.

Record headless results, agent-observed native evidence and user acceptance separately. Keep the plan under `active/` while implementation/checks remain; move it to `verification/` when only declared acceptance is outstanding. Move it to `finished/` only when this EX2 outcome has evidence, repairing incoming links and updating both indexes.

The checkpoint does not establish other-platform behavior, untrusted distribution, a stable public SDK, package installation, hot swapping, EX3 service replacement, EX4 custom drawing or production/release readiness. No commits or deployment are implicit.
