# JSON Browser — Vision, Principles, and Extensible Runtime Architecture

**Living design document · Version 1.0 (conceptual) · 15 October 2026**  
**Project:** Branko — JSON Browser  
**Status:** Vision and architectural direction, **not** an approved API or implementation specification  
**Scope:** Consolidates our discussions about *why the browser exists, what it is, what it could become, where native behavior ends, how developers remain free, and how an extension ecosystem could work*.

> **North star**  
> Build an open, native application platform where developers can describe simple applications declaratively, implement whatever custom behavior they need, invent new components and capabilities, and build on each other's work—without asking the original browser author for permission.  
> **Standardize communication, not creativity.**

---

## Contents

1. [Executive summary](#1-executive-summary)
2. [Where the idea came from](#2-where-the-idea-came-from)
3. [Vocabulary: what we mean](#3-vocabulary-what-we-mean)
4. [How the proposed application model works](#4-how-the-proposed-application-model-works)
5. [Why JSON—and why JSON is not the whole invention](#5-why-jsonand-why-json-is-not-the-whole-invention)
6. [Declarative applications and the role of custom code](#6-declarative-applications-and-the-role-of-custom-code)
7. [The native-feature boundary: learning from Linux](#7-the-native-feature-boundary-learning-from-linux)
8. [Product and community principles](#8-product-and-community-principles)
9. [Layered platform architecture](#9-layered-platform-architecture)
10. [Extension model](#10-extension-model)
11. [Extensions building on other extensions](#11-extensions-building-on-other-extensions)
12. [Reactive state and incremental updates](#12-reactive-state-and-incremental-updates)
13. [Rendering, layout, accessibility, and alternative engines](#13-rendering-layout-accessibility-and-alternative-engines)
14. [Languages, packaging, and execution](#14-languages-packaging-and-execution)
15. [Trust, security, and user control](#15-trust-security-and-user-control)
16. [Specification, portability, and compatibility](#16-specification-portability-and-compatibility)
17. [Illustrative application and extension examples](#17-illustrative-application-and-extension-examples)
18. [What the project already has (M7.2 snapshot)](#18-what-the-project-already-has-m72-snapshot)
19. [Practical roadmap and experiments](#19-practical-roadmap-and-experiments)
20. [Decisions, proposals, and open questions](#20-decisions-proposals-and-open-questions)
21. [Success criteria and failure modes](#21-success-criteria-and-failure-modes)
22. [How to explain the project to other developers](#22-how-to-explain-the-project-to-other-developers)

---

## 1. Executive summary

JSON Browser began with a simple question: **Why must an interactive application use HTML, CSS, and JavaScript when a native runtime could understand an application description directly?**

The project has already developed into a native Rust renderer and interaction engine for local JSON applications. Through M7.2 it supports interactive UI, state, declarative actions, dependency tracking, and selective updates without an HTML DOM, JavaScript interpreter, or WebView.

Our subsequent conversations exposed a broader ambition:

- A **JSON application document** describes interface elements, state, relationships, and supported actions.
- A **runtime** handles common mechanics: lifecycle, input, state transitions, dependency tracking, layout, rendering, and controlled access to external capabilities.
- A **standard library** offers conveniences, not arbitrary limits on developers.
- **Developer extensions** can add their own logic, controls, drawing, layout, data adapters, and other capabilities.
- **Extensions can export interfaces used by other extensions**, so the ecosystem builds on itself rather than only on the core runtime.
- A separate, open **platform specification** could eventually allow different implementations, distributions, and authoring formats.

The intent is **not** to claim that JSON is inherently superior to HTML, or that the browser can execute arbitrary programs today. It is to explore a different application model, remove repetitive mechanical code when the runtime can do the job, and leave room for unforeseen ideas.

**The core proposition:** Give developers a small set of dependable mechanisms and open interfaces, not a fixed catalog of everything they are permitted to build.

## 2. Where the idea came from

### The original question

Traditional browser applications commonly involve:

```text
HTML structure + CSS styling + JavaScript behavior
                       ↓
         DOM + style/layout + JS runtime
                       ↓
                  rendered UI
```

The alternative under exploration is:

```text
JSON application definition
  (UI + state + bindings + declared actions)
                       ↓
            native application runtime
  (interpret + track + evaluate + lay out + render)
                       ↓
                  rendered UI
```

This is a **different architecture**, not a blanket performance claim. Modern web frameworks already manage much of the same reactive behavior; HTML/CSS/JS also provide mature accessibility, tooling, and interoperability that this new platform would have to earn.

### Why pursue it?

1. **Experiment with a simpler application model.** A developer can describe relationships and behaviors rather than repeatedly wiring low-level UI operations.
2. **Own the full native pipeline.** Explore UI rendering and interaction without relying on an HTML DOM, JavaScript engine, or WebView.
3. **Treat incremental change as a core property.** Preserve surviving nodes and update only affected dependencies where possible.
4. **Enable new kinds of tools.** Business apps, dashboards, file-oriented utilities, server-driven UIs, and potentially AI-generated interfaces are possible areas to explore.
5. **Enable other inventors.** The platform should ultimately support ideas its original author did not anticipate.

**Not a goal:** Compete with Chrome by rendering the existing HTML web. The initial focus is applications deliberately written for this platform.

## 3. Vocabulary: what we mean

### Runtime

A **runtime** is the execution environment and machinery that interprets or executes an application model. It provides the services needed for that program to do useful work.

For JSON Browser this includes reading the application definition, creating UI nodes, responding to events, updating state, managing dependencies, and displaying results. A runtime need not execute text source code: it can operate on parsed descriptions or compiled modules.

It **does not** mean the browser already runs any arbitrary executable, website, or programming language. An application must use capabilities available to the runtime or through supported extensions.

### Application mechanics vs. application logic

- **Mechanics:** How input arrives; which node receives an event; how a state value is stored; how dependencies are tracked; what must be recomputed; whether layout must change; how to paint and focus elements.
- **Application logic:** What the program means to accomplish; pricing rules; who may approve an invoice; how a game enemy behaves; what happens when a user submits a form.

The platform should implement general mechanics. The application or an extension owns its domain-specific meaning.

### DOM and “no manual DOM manipulation”

The **Document Object Model (DOM)** is the object-tree interface of a traditional web document. Manual manipulation includes code such as:

```js
document.querySelector('#counter').textContent = String(counter);
```

JSON Browser currently uses its own internal UI representation, not an HTML DOM. A declared binding lets the runtime propagate changed state to the relevant UI node. **Not manipulating the DOM manually is not unique**—Vue, React, Solid, and others also abstract those updates—but doing so natively without an HTML/JS runtime is an architectural distinction.

### Declarative vs. imperative programming

- **Imperative:** Describe a sequence of steps to carry out.
- **Declarative:** Describe the desired relationship, result, or behavior while an engine supplies the execution steps.

For example, `total = quantity × price` is a relationship; the runtime can evaluate it whenever its inputs change. SQL similarly states *what result* to retrieve while the database determines much of *how* to retrieve it.

The two approaches can coexist. **Declarative does not mean “no logic.”** It means exposing useful intent and letting a runtime handle mechanisms beneath it.

### Browser vs. runtime vs. platform vs. specification

| Term | Meaning in this project |
|---|---|
| **Browser** | The user-facing native program that opens and navigates application documents. |
| **Runtime** | The engine that executes the application's component, state, event, and update semantics. |
| **Application model** | The concepts the runtime understands: state, nodes, bindings, actions, events, capabilities. |
| **Extension API** | Contracts by which separately developed modules participate in the runtime and with one another. |
| **Specification** | A public description of expected platform behavior independent of any one implementation. |
| **Platform/ecosystem** | The runtime(s), tools, extension packages, application format(s), documentation, and community conventions together. |

## 4. How the proposed application model works

Imagine a counter:

```json
{
  "state": { "counter": 0 },
  "ui": [
    { "type": "text", "value": { "bind": "counter" } },
    {
      "type": "button",
      "label": "Increase",
      "onClick": { "action": "increment", "target": "counter" }
    }
  ]
}
```

> **Important:** All JSON examples in this document are *conceptual sketches*, not declarations of the project's actual M7.2 schema or finalized extension API.

The runtime mechanically carries out the following:

1. Loads and validates the document.
2. Creates native representations of the components.
3. Registers or discovers supported actions and properties.
4. Renders the UI and routes pointer/keyboard events.
5. Executes the declared state change.
6. Determines which bindings accessed that state.
7. Reevaluates only the affected work and updates layout/painting as required.

The developer describes **the intended relationship**; the runtime handles **event routing and UI synchronization**.

This basic model can grow into richer applications, but it should not force developers to express every algorithm as a huge, nested JSON tree.

## 5. Why JSON—and why JSON is not the whole invention

JSON is a practical initial authoring/interchange format: familiar, structured, parseable, and easy to generate and validate. Its use does not automatically make an application faster, safer, smaller, or simpler.

The deeper innovation under investigation is **the application model and its runtime**:

- What is a state value, and how is it updated?
- How do UI nodes declare dependencies?
- What events and actions mean what?
- How do new components join the lifecycle?
- How can one extension use another?
- Which host capabilities are available, and under whose control?

In the future, YAML or a domain-specific syntax might compile into the same normalized internal representation. That would not negate the original idea.

**Pragmatic position:** JSON remains the primary format unless evidence favors change. We should avoid making serialization syntax an ideology or allowing parsing concerns to dictate the entire runtime architecture.

## 6. Declarative applications and the role of custom code

### What declarative applications should do well

- Define component trees, layout parameters, text, and bindings.
- Express simple state changes, conditions, collections, and navigation.
- Connect inputs and outputs through declared relationships.
- Compose prebuilt or third-party components and actions.

### When ordinary programming is the right tool

Some behavior is too domain-specific, algorithmic, stateful, or performance-sensitive to express elegantly as declarations. Examples include intricate financial calculations, custom data transformations, simulations, advanced graphical interactions, or application-specific integrations.

We should **not** force developers to encode hundreds of nested conditionals in JSON simply to avoid the presence of conventional code.

A possible application architecture:

```text
JSON document: UI, data bindings, action wiring
       │
       ├── Standard runtime actions (set, navigation, etc.)
       ├── Custom local logic extension (compiled module)
       └── Backend service (for example PHP/Laravel)
```

Backend requests and custom module invocation are **future capabilities**, not current M7.2 guarantees.

**Design principle:** Eliminate repetitive programming that the runtime can already handle generally and correctly; do **not** eliminate developers' ability to program.

## 7. The native-feature boundary: learning from Linux

The analogy is *mechanism versus policy*.

An operating system provides broadly reusable services, such as opening files and managing process access. It does not need a dedicated system operation for `calculateCustomerDiscount()`.

The same distinction is useful here:

| Capability | Preferred home | Why |
|---|---|---|
| State consistency, dependency tracking | Core runtime | Required for correctness across applications and extensions. |
| Event delivery and focus routing | Core runtime | Need shared arbitration and consistent semantics. |
| Rendering/compositing coordination | Core or a well-defined host subsystem | Shared window ownership and cross-component coordination. |
| State `increment` or `toggle` | Standard library or convenient built-in | Usually composable from generic state/arithmetic operations. |
| Email validation widget | Standard library / extension | Broadly reusable, but policy and details vary. |
| Country-specific tax calculation | Application/domain library | Business rules change and differ by context. |
| A new 3D graph UI | Independent extension | No reason to require a browser-core release. |
| Alternative engine implementation | Separate runtime conforming to the specification | A different implementation should not require being loaded as an ordinary app plugin. |

### Criteria for admitting a feature to the core

Ask:

1. Does it protect a necessary invariant—correctness, security, lifecycle, dependency consistency, or interoperability?
2. Does it require coordinated access to underlying engine/OS facilities that extensions should not manage independently?
3. Can it instead be implemented cleanly using existing APIs?
4. Would adding it as a core feature create a long-term compatibility burden that a library could avoid?
5. Is it a generic mechanism or a domain-specific decision?

A feature's popularity **alone** is not enough to make it part of the core. Sometimes the right answer is an excellent standard library.

### A subtle example: increment

A counter increment may be defined using a generic `set(current + 1)` operation. But if multiple concurrent actors can update the same value, **atomic/transactional state updates** may need to be provided as a general mechanism. We should add the *correct primitive*, not dozens of special-case actions.

### Where Linux is and isn't the analogy

Linux has numerous kernel subsystems, not only tiny primitives. Decisions also reflect privilege boundaries, performance, hardware needs, stability, and long-term maintenance—not a single person's universal stopping rule. The lesson is to maintain stable, broadly useful interfaces and let applications solve application-specific problems above them.

## 8. Product and community principles

These are the project's **intended values**, not statements that the current codebase already fulfills them.

1. **Developer freedom:** A developer may create components and behaviors we did not anticipate.
2. **Freedom to build on others:** An extension can publish capabilities for other extensions, not only for the original runtime.
3. **No central permission gate:** A central store, registry, or approval from the original author must not be required to develop or distribute extensions.
4. **User choice and safety:** Creativity does not imply automatic access to another person's files, network, devices, or data.
5. **Small, dependable core:** Put shared mechanics and invariants in the core; prefer libraries and extensions for optional features.
6. **Replaceability:** The architecture should permit alternate components, providers, and ultimately implementations of the runtime itself.
7. **Interoperability over lock-in:** Common contracts should be documented and testable; applications should not depend unnecessarily on private implementation details.
8. **Not Rust-only for developers:** Rust can implement the reference runtime without becoming a prerequisite for every application or extension author.
9. **Evidence over ideology:** Be willing to change JSON, Rust subsystems, extension strategy, and other choices if better approaches are demonstrated.
10. **Evolution with responsibility:** Experimental interfaces can move quickly; published stable contracts need compatibility discipline and a migration story.

**Short statement:** *Built-in features should help developers, never define the ceiling of what developers are allowed to imagine.*

## 9. Layered platform architecture

The platform should distinguish *application descriptions*, *extensible functionality*, *public contracts*, and *engine implementations*.

```mermaid
flowchart TD
    A[Application documents / authoring formats] --> M[Normalized application model]
    M --> R[Runtime host and registries]
    R <--> E[Extensions: UI / actions / data / drawing]
    E <--> C[Versioned extension interfaces]
    R <--> C
    C <--> I[Core runtime services]
    I --> O[OS, windowing and hardware]
    E1[Extension A] <-->|Export / import service| E2[Extension B]
    E1 --> C
    E2 --> C
```

The layers are conceptual boundaries, **not a mandate for a specific crate layout**. An extension may implement more than one category. The same component may combine standard UI, local logic, and data access, provided it uses controlled interfaces.

Suggested responsibilities:

| Layer | Responsibilities |
|---|---|
| Application document | Declare which components, state, bindings, actions, and extension dependencies an application uses. |
| Normalized model | Represent intent independently of JSON syntax or any authoring notation. |
| Host/registries | Resolve types, load and isolate extensions, route events/calls, manage lifecycles. |
| Contracts | Define type signatures, event semantics, capabilities, and compatibility rules. |
| Core services | State transactions, dependency/invalidation semantics, scheduling, UI composition, permissions, platform integration. |
| Extensions | Implement specialized components, services, algorithms, data adapters, and drawing/layout features. |
| Other runtimes | Independently implement published semantics; not necessarily ordinary loadable plugins. |

## 10. Extension model

### 10.1 Extension categories

**A. UI components** — custom controls, tables, calendars, graphs, editors, and new interaction patterns.

**B. Actions and logic** — domain functions, workflow steps, algorithms, reusable calculations, and application-defined behavior.

**C. Layout, drawing, and rendering** — new positioning strategies and visual techniques. Initial extensions might use host drawing primitives; later extensions may need specialized canvases or accelerated surfaces.

**D. Data and services** — API adapters, persistence backends, external service clients, data transformations, and local providers.

**E. Runtime implementations** — alternative renderers or fully independent runtimes, ideally conforming to a shared specification. This is a different level of extension than loading untrusted modules into a running application.

### 10.2 Component lifecycle (candidate, not fixed API)

| Operation | Meaning |
|---|---|
| `create` | Allocate component instance state/resources. |
| `update` | Receive new properties or relevant changes. |
| `measure` | Report sizing preferences/constraints if participating in host layout. |
| `render` | Produce host drawing commands or draw through an authorized surface. |
| `handle_event` | Process an event and request changes / emit domain events. |
| `destroy` | Release resources and cancel in-flight work. |

Some components may not need every operation. Timing, threading, async behavior, cancellation, reentrancy, error propagation, and focus/semantics remain to be designed.

### 10.3 A conceptual extension manifest

```json
{
  "id": "community.network",
  "version": "1.0.0",
  "runtimeApi": "1",
  "module": "./network.wasm",
  "exports": {
    "components": ["graph"],
    "services": ["community.network/layout@1"]
  },
  "requires": {
    "capabilities": ["graphics.2d"]
  }
}
```

This is an **illustration of possible fields**, not a chosen format. We still need to design discovery, manifests, identifiers, dependency resolution, permissions, versions, and validation.

### 10.4 Custom components should be first-class

A custom component should ideally be able to:

- Declare properties and observable outputs.
- Read application state through a tracked or explicitly declared dependency interface.
- Maintain its own private local state.
- Receive user input and publish events.
- Participate in focus, layout, rendering, lifecycle, and accessibility services.
- Compose existing components or use approved lower-level graphics capabilities.
- Expose reusable functionality to other extensions where appropriate.

The host does not need to understand a custom component's business meaning. It does need to understand how to schedule, position, focus, display, and safely manage it.

## 11. Extensions building on other extensions

**This is a preferred direction explicitly identified in our discussion.** Extensions should be able to provide capabilities that other extensions consume.

Example:

```text
Core runtime
  │
  ├── Extension: community.math
  │       exports → pricing.calculation@1
  │
  ├── Extension: community.invoice
  │       imports → pricing.calculation@1
  │       exports → invoice.editor@1
  │
  └── Application: invoice-app.json
          uses → invoice.editor@1
```

This is not just a registry of UI controls; it is a potential **ecosystem of composable software capabilities**.

### Proposed mechanics

- **Named and versioned exports:** Components, functions, data providers, or other services advertise public interfaces.
- **Explicit imports:** A consumer declares the interface and compatible version it requires.
- **Host-mediated resolution:** The runtime resolves imports, checks compatibility, and hands consumers handles to the services they are permitted to use.
- **No shared internal memory assumption:** Extensions communicate through public contracts rather than reaching into each other's internal data structures.
- **Error and lifecycle propagation:** A provider failing, disappearing, or being upgraded must have defined effects on consumers.
- **Dependency graph management:** Cycles, optional dependencies, loading order, updates, and unloading need coherent semantics.

### A critical security property

**Permissions are not automatically inherited through dependencies.** If extension B calls extension A, B should not silently gain access to A's unrelated file, camera, or network permissions. Capability delegation must be explicitly designed and enforceable.

### Why this matters

A developer might invent a superior renderer or graph-layout algorithm. Other developers should be able to use it without copying its source or asking the browser author to merge it. That is the path from *a plugin-enabled product* to *a developer ecosystem*.

## 12. Reactive state and incremental updates

One of the existing browser's key ideas is precise dependency tracking.

### Desired extension-compatible model

```text
Custom / built-in component
          ↓ tracked state read
      Runtime records dependency
          ↓
      State update/transaction
          ↓
      Invalidation of affected work
          ↓
      Reevaluate affected bindings
          ↓
      Update stable nodes as needed
          ↓
      Layout / paint only when necessary
```

For example, an invoice-total component might read `quantity` and `unitPrice`. When `unitPrice` changes, the runtime should invalidate the relevant calculation, not every independent component on the screen.

### Proposed invariants

1. **Shared reactive state changes through runtime-controlled APIs.** An extension must not silently mutate core state behind the dependency tracker.
2. **Dependency reads must have clear tracking semantics.** A read counts as a dependency when performed in a tracked evaluation, or through an explicit subscription mechanism for asynchronous/long-lived work.
3. **Stable identities survive unrelated updates.** Keyed components and surviving nodes should retain state/focus appropriately.
4. **Update granularity should remain observable.** Tests/diagnostics should distinguish evaluation, layout, and rendering work.
5. **Component-local state is permitted.** Animations and implementation details need not become global document state; interactions with shared state still use defined interfaces.
6. **Scheduling and cancellation matter.** Extensions cannot assume a component still exists when an asynchronous result returns.

This section describes architectural requirements; **the external extension-facing contracts do not yet exist**.

## 13. Rendering, layout, accessibility, and alternative engines

Developers should be free to invent new UI. Supporting that freedom responsibly suggests **different levels of rendering capability**, rather than a single rigid widget catalog.

### Possible tiers

1. **Host-composed components:** Extensions build from standard text, shapes, inputs, and layout primitives. This offers consistent focus, styling, and accessibility with comparatively lower complexity.
2. **Custom drawing surfaces:** Extensions receive approved 2D drawing facilities and input events for charts, diagrams, or unusual controls.
3. **Advanced graphics:** Potential 3D/GPU surfaces for complex visualizations and games. These require additional compositing, resource, portability, and security design.
4. **Alternative host implementations:** A different runtime could provide its own layout/rendering backend while implementing published application semantics.

These tiers are possibilities, **not commitments that the current runtime supports advanced GPU or 3D drawing**.

### Shared responsibilities cannot disappear

Even with fully custom components, the host must still address window/input arbitration, event targeting, keyboard focus, scaling, resource limits, accessibility exposure, and safe composition across components. A plugin can invent a visual language without being allowed to corrupt neighboring components or consume unlimited system resources.

### Accessibility is part of extensibility

If every custom component is an opaque bitmap, users of assistive technologies lose important capabilities. Extension contracts should eventually allow components to expose roles, labels, state, navigation structure, and actions. Accessibility remains future work in the current project snapshot, so this must become a first-class design concern rather than an afterthought.

## 14. Languages, packaging, and execution

### Rust is the reference implementation language, not necessarily the extension language

Possible options to evaluate:

- **WebAssembly components with declared interfaces:** A promising approach to language-neutral, sandboxable modules. The WebAssembly Component Model and WIT-style interfaces are candidates to investigate—not selected standards for the project yet.
- **Trusted native modules:** Greater low-level flexibility, but loaded native code executes with substantial host-process authority unless isolated by an additional boundary.
- **Remote/backend handlers:** For logic that naturally runs on a server (e.g., PHP/Laravel), with explicit network contracts and permissions.
- **Optional scripting later:** Should be judged by use cases; adding a scripting engine is not a prerequisite to an extensible first prototype.

**Do not confuse a portable module format with a complete security system.** Even a sandboxed module must have carefully designed host functions, permissions, resource limits, and interface validation.

### Packaging and distribution goals

- Documented, versioned extension packages.
- Stable namespacing to avoid collisions.
- Reproducible application dependencies (for example via explicit versions and eventually a lockfile).
- Local and self-hosted installation; no mandatory central marketplace.
- Optional discovery services or registries that improve convenience without owning the ecosystem.
- Update and compatibility tooling, with clear errors for missing or incompatible interfaces.

It is too early to freeze a manifest schema, package manager, version-resolution algorithm, or official registry policy.

## 15. Trust, security, and user control

The project should remove **unnecessary creative limitations**, not user protections.

### Proposed trust categories

| Mode | Expected treatment |
|---|---|
| Declarative document using only allowed built-ins | Execute within ordinary application permissions and validation rules. |
| Untrusted downloadable extension | Isolate, restrict capabilities, enforce resource limits, and require grants for sensitive operations. |
| Trusted local/native extension | Allow broader capabilities only through explicit user/developer choice, with a clear warning/trust model. |
| Custom browser build or fork | Developer controls their own runtime; cannot be treated as equivalent to a sandboxed application. |

### Candidate capabilities

File access, network destinations, clipboard, notifications, device inputs, persistent storage, GPU resources, and cross-application communication should be surfaced through explicit APIs and appropriate permission controls.

### Security rules worth designing early

- **Least authority by default:** Module can access only the capability it was given.
- **Host mediates sensitive access:** No implicit unrestricted operating-system calls from untrusted modules.
- **No transitive permission escalation:** Importing a service does not grant every capability held by its provider.
- **Resource governance:** Memory, CPU/fuel or time, event spam, recursive dependencies, and excessive drawing must not destabilize the browser.
- **Deterministic cleanup:** Releasing resources, unloading components, and canceling work need defined behavior.
- **Transparent installation and updates:** Users should understand which packages and permissions an application requires.

**Sequencing rule:** Early extension prototypes may run only explicitly trusted local code. Do not distribute an arbitrary third-party module loader as safe for unknown software before sandboxing and permissions are implemented and reviewed.

## 16. Specification, portability, and compatibility

Long term, separate **what applications mean** from **how one Rust program implements them**.

```text
                    PUBLIC SPECIFICATION
      application model · actions · events · extension contracts
                                │
                    conformance test suite
                         ┌──────┴──────┐
                         │             │
                 Rust reference    Other runtime
                 implementation    implementation
                         │             │
                    compatible application definitions
```

Possible deliverables:

1. Versioned application semantics, including state, actions, component behavior, errors, and lifecycle.
2. Extension interface contracts (types, invocation, events, permissions, version negotiation).
3. Conformance cases and example apps shared across implementations.
4. Compatibility policy for stable interfaces, deprecation, and migration.
5. Explicit declarations of experimental features, so early prototypes are not misrepresented as stable standards.

### Why not standardize everything now?

Premature standardization could make the platform rigid. Prototype first, test independent extension authors' needs, then stabilize the smallest proven contracts.

**Replaceability needs boundaries:** A third-party component can be swapped through an extension interface; an entirely different renderer or browser engine usually requires an alternate implementation of host contracts, not simply a file added to the normal extension folder.

## 17. Illustrative application and extension examples

> Everything below is **design exploration**. Names, shapes, and capabilities are not implementation promises.

### Example A: Custom UI component

```json
{
  "extensions": [
    { "id": "community.network", "version": "1.0.0" }
  ],
  "state": {
    "nodes": [],
    "selectedNode": null
  },
  "ui": {
    "type": "community.network/graph",
    "props": {
      "nodes": { "bind": "nodes" }
    },
    "onSelect": {
      "action": "state.set",
      "target": "selectedNode",
      "value": { "event": "nodeId" }
    }
  }
}
```

A third-party component can present a completely novel graph interface; the host passes data, mediates input/state, and coordinates it with other nodes.

### Example B: Extensions composing other extensions

```json
{
  "extensions": [
    {
      "id": "community.math",
      "version": "1.2.0",
      "exports": ["pricing.calculation@1"]
    },
    {
      "id": "community.invoice",
      "version": "2.0.0",
      "imports": ["pricing.calculation@1"]
    }
  ],
  "ui": {
    "type": "community.invoice/editor"
  }
}
```

The invoice extension requests a compatible calculation service from another developer's package. How the host locates and binds that import is a future API design task.

### Example C: Native convenience versus generic primitive

```json
{ "action": "increment", "target": "counter" }
```

Might be shorthand for:

```json
{
  "action": "state.update",
  "target": "counter",
  "transform": { "add": [{ "current": true }, 1] }
}
```

If `state.update` guarantees appropriate transactional semantics, the convenience action does not need bespoke engine machinery.

### Example D: Application-specific logic

```json
{
  "type": "button",
  "label": "Calculate price",
  "onClick": {
    "action": "extension.call",
    "service": "community.pricing/calculate@1"
  }
}
```

The application is declarative about *which operation to invoke*. The developer remains free to implement that operation with ordinary code.

## 18. What the project already has (M7.2 snapshot)

**Source:** Prior project conversation and its referenced M0–M7.2 implementation record, reported on 13 October 2026. This is a **historical development snapshot**, not a fresh audit of the current repository.

| Area | Reported as implemented through M7.2 |
|---|---|
| Native application | Rust browser for local JSON applications; no HTML, JavaScript, or WebView. |
| UI | Flex layout, wrapping, shaped text, resize/DPI handling, vertical scrolling. |
| Interaction | Pointer actions, keyboard focus/Tab navigation, Enter/Space activation, editable single-line fields. |
| Document logic | State actions, lazy conditionals, visibility/enabled/color bindings, keyed collections with task create/remove. |
| Incremental updates | Stable surviving nodes, exact dependency tracking, selective reevaluation, measurable engine/layout/render work. |
| Browser behavior | Local file loading, reload, navigation; failed loads preserve current document. |
| Example app | JSON task manager with notes, counters, filtering, and linked help page. |
| Checks | 79 passing tests and reported formatting, Clippy, build, and Windows GUI smoke checks. |

**Known future work / limitations as discussed:** HTTPS loading, history, persistence, accessibility; collections were limited to flat records and one-level repeats. External plugins, WASM components, component-to-component imports, and an extension marketplace were **not reported as implemented**.

### What to preserve while evolving

- Exact dependency discovery and selective reevaluation.
- Stable node identity where possible.
- Clear separation between evaluation, layout, and painting.
- Predictable loading/error behavior.
- The ability to measure whether an extension makes incremental work better or worse.

Do not rewrite the working core merely because a new architecture diagram looks elegant. Introduce boundaries incrementally and prove them with tests.

## 19. Practical roadmap and experiments

This is a **proposed technical sequence**, not an agreed calendar or final milestone numbering. We can choose M8/M9 labels after checking existing planning documents.

### Phase 0 — Inventory and write down existing invariants

**Goal:** Identify existing component/action dispatch, state-tracking boundaries, node lifecycle, and rendering contracts.

**Deliverables:** Architecture map, state/invalidation invariants, extension-facing risks, baseline tests and measurements.

**Exit test:** We can identify what an external extension would need to do without accessing private Rust fields directly.

### Phase 1 — In-process registries and contracts

**Goal:** Replace or wrap hardcoded dispatch points with registries/traits/interfaces for built-in components and actions, without changing user-visible behavior.

**Deliverables:** Built-in action registry, component registry, minimal host context, documentation and regression tests.

**Exit test:** An additional built-in component/action can be registered through the same abstraction, with no special-case branch elsewhere in the runtime.

### Phase 2 — First custom logic outside core

**Goal:** Load and invoke an external developer-defined action in a controlled, explicitly trusted development environment.

**Deliverables:** Prototype module contract, invocation/errors, managed state updates, version check, test fixture.

**Exit test:** New pricing/calculation action can run without editing the browser's action dispatch or rebuilding its core logic. Whether a browser binary rebuild is still needed depends on the chosen prototype loader; eliminate that dependency by the externally loaded module milestone.

### Phase 3 — First externally loaded UI component

**Goal:** A custom component declares props, receives updates/events, draws itself, and participates in reactive state without patching the browser source.

**Deliverables:** Component lifecycle proof of concept, layout/render integration, event routing, cleanup tests.

**Exit test:** Change a relevant state value and observe the component update; change an unrelated value and verify it is not needlessly reevaluated. Verify keyboard/focus behavior and stable identity where applicable.

### Phase 4 — Extension-to-extension composition

**Goal:** One external extension exports a versioned capability; another imports and uses it.

**Deliverables:** Service/interface registry, imports/exports, namespacing, dependency graph, failure handling, version compatibility tests.

**Exit test:** Replace a provider with a compatible alternate implementation without editing consumer source; incompatibility produces a clear error.

### Phase 5 — Portable modules and safety before broad distribution

**Goal:** Evaluate a cross-language runtime (for example WASM Component Model), establish sandbox boundaries, resource limits, package verification, and permission grants.

**Deliverables:** Security model, packaging experiment, host API boundary, local/self-hosted module installation, abuse tests.

**Exit test:** Untrusted extensions cannot access files/network/other capabilities without grants, cannot silently inherit dependency privileges, and cannot trivially freeze the host through unbounded work.

**Important:** Security design starts in Phase 0–1. Phase 5 marks readiness for broader untrusted distribution, not the first moment safety is considered. Until then, treat external modules as *trusted development modules only*.

### Phase 6 — Advanced surfaces and portability

**Goal:** Evaluate custom layout, richer drawing surfaces, accessibility contracts, and alternative host implementations only where real use cases require them.

**Deliverables:** Independent proof of concept(s), conformance tests, compatibility guidance, candidate specification chapters.

**Exit test:** An independently written component or alternative implementation demonstrates meaningful flexibility without sacrificing established contracts.

### The first decisive demonstration

A third-party developer can build a **new visible component**, deliver it independently, load it in an existing JSON application **without changing or recompiling the browser**, interact with it, and see the native incremental update system still behave correctly.

### The second decisive demonstration

A second developer builds an extension that **uses a capability exported by the first extension**, with documented versioning and without permission from the original author.

These two demonstrations prove that the platform is *extensible* and *composable*, rather than merely configurable.

## 20. Decisions, proposals, and open questions

This section prevents us from mistaking a brainstormed example for an architectural commitment.

### A. Shared direction established in conversation

- The project aims to be an open platform, not a fixed set of UI widgets or actions.
- Developers should be free to invent new UI and custom logic, and to improve the engine itself.
- Extensions should be able to use capabilities exposed by **other extensions**.
- The platform should reduce unnecessary work but must not obstruct conventional programming when needed.
- JSON is the current application language, not an untouchable ideology.
- Existing dependency tracking and incremental updates are important assets.
- The project should evolve if better approaches are demonstrated.
- User safety and application interoperability matter alongside creative freedom.

### B. Proposed design choices—not finalized

- Layered architecture with a small core, standard functionality, and independently developed extensions.
- Registries for component and action discovery.
- Versioned extension imports/exports and host-mediated service resolution.
- Per-component lifecycle contracts and host-managed reactive state APIs.
- A normalized application model separate from the JSON parser.
- WASM components / WIT-like interfaces as a leading cross-language candidate.
- Capability-based permissions and sandboxed untrusted execution.
- A separate platform specification and conformance suite.
- Support for advanced drawing surfaces and alternate renderers when proven useful.

### C. Questions requiring prototypes or further discussion

1. **What is the smallest stable host API?** Which responsibilities truly cannot live in a library?
2. **How should extensions implement UI?** Host primitives first, custom surfaces first, or both?
3. **What is the action/function invocation model?** Synchronous, asynchronous, cancellable, streaming?
4. **How is shared state addressed and owned?** Keys, namespaces, types, transactions, permissions?
5. **How are dependencies discovered?** Tracked reads, explicit subscriptions, or a hybrid?
6. **How do extensions exchange values?** Typed interfaces, serialization, handles, streams, zero-copy where safe?
7. **How does extension-to-extension dependency resolution work?** Versions, optional imports, cycles, lifecycle, conflicts?
8. **How do we avoid confused-deputy issues?** Permission delegation and host mediation across extension calls.
9. **What is the first portable module technology?** Validate actual language/tooling support and maintenance cost.
10. **How are modules installed and updated?** Self-hosted sources, integrity/signatures, lockfiles, offline apps, revocation?
11. **What is the compatibility promise?** Which APIs are experimental, and when is `1.0` warranted?
12. **How does accessibility work for custom-rendered controls?** Roles, semantics, focus, keyboard, screen reader support.
13. **What belongs in the specification vs. the Rust implementation?** Behavior must be portable even when internals differ.
14. **How should powerful trusted/native extensions be distinguished from untrusted downloadable modules?**
15. **Which real apps validate the design?** Task manager first, then a form/dashboard and a custom visualization.

### D. Explicit non-goals at this stage

- Replacing the existing web/HTML ecosystem.
- Claiming universal speed or security advantages merely from using JSON.
- Embedding all business logic into JSON expressions.
- Making every extension unrestricted native code.
- Building a mandatory centralized extension store.
- Declaring a frozen platform standard before independent extension prototypes.
- Rewriting the M7.2 engine from scratch solely to satisfy an abstract design.

## 21. Success criteria and failure modes

### Success looks like

- A normal developer can make useful applications with simple declarative documents and built-ins.
- An advanced developer can add novel UI or logic without asking for core changes.
- Another developer can reuse the first developer's functionality through public, versioned imports.
- Shared state changes remain correct, traceable, and efficiently incremental.
- Applications can depend on clearly defined interfaces rather than private engine details.
- Users retain informed control over sensitive privileges.
- Documentation and tests make implementation alternatives plausible.
- The architecture welcomes superior ideas, including replacements for the reference implementation.

### Watch for these failure modes

| Failure mode | Warning sign | Countermeasure |
|---|---|---|
| A giant built-in catalog | Every new app idea requires another runtime feature. | Move reusable behavior to libraries; improve primitives. |
| JSON becomes a poor scripting language | Complex business rules are deeply nested configuration trees. | Provide clean custom-code integration. |
| Extensions are second-class | They bypass state tracking, layout or input and cause full rerenders. | Shared lifecycle and tracked host APIs. |
| Extension ecosystems fragment | Each package invents incompatible callbacks, versioning or data formats. | Publish minimal common contracts and conformance tests. |
| Untrusted modules gain too much power | Installing a chart also gives broad file/system access. | Capability boundaries, auditing, isolation and user grants. |
| ABI churn blocks adoption | Minor releases break every third-party module. | Versioned interfaces and clear experimental/stable distinction. |
| Premature grand rewrite | Working M7.2 behavior disappears while designing hypothetical plugins. | Small prototypes, baseline tests, incremental changes. |
| Platform depends on one author | Extensions require review/merges from original developer. | Self-hosting, no mandatory central service, documented open APIs. |

## 22. How to explain the project to other developers

### One sentence

> **I'm building a browser where JSON describes the application, not just its data—and an open runtime lets developers add capabilities I never anticipated.**

### Thirty-second version

> I wanted to find out whether interactive applications really need the traditional HTML, CSS, and JavaScript stack. So I built a native Rust browser that reads JSON application definitions and manages rendering, state, interactions, and incremental updates itself. But I don't want it to become a closed set of built-in widgets. The long-term goal is an open application platform where people can create new components, write their own logic, build extensions on top of other extensions, and even improve or replace the runtime.

### Technical description

> JSON Browser explores a declarative application model with native rendering and precise reactive dependency tracking. Its proposed evolution is a small, versioned host core plus language-neutral extension contracts for components, actions, data sources, and drawing, including composable extension imports/exports. JSON remains a primary application format; custom algorithms can live in modules or backend services. The design goal is openness and replaceability, with host-mediated permissions and a future specification independent of the reference Rust implementation.

---

## Appendix A — Reference design rules for future architectural reviews

When considering any new feature, ask:

1. **What problem does this solve for an application author or user?**
2. **Is this a host invariant, a reusable convenience, or app-specific behavior?**
3. **Can a third party implement it cleanly using existing contracts? If not, which lower-level capability is missing?**
4. **Does the proposal preserve dependency tracking, stable identities, input semantics, and accessibility potential?**
5. **Can another extension consume what this new extension provides?**
6. **What permission, resource, versioning, or lifecycle implications does it introduce?**
7. **Could another implementation obey the same observable behavior?**
8. **What is the smallest experiment that would validate it?**
9. **What would convince us to reject or revise it?**

Treat these as engineering prompts, not a bureaucratic gatekeeping procedure. Independent experimentation and forks remain welcome.

## Appendix B — Suggested documents to create as the design matures

This master document records the **why** and **direction**. Later, separate smaller, testable documents can specify the **how**:

- `architecture/runtime-boundaries.md` — core state/event/lifecycle invariants.
- `spec/application-model.md` — data model, component/property semantics, actions and errors.
- `spec/extension-interfaces.md` — manifest, imports/exports, signatures and version compatibility.
- `spec/extension-security.md` — trust levels, capabilities, delegation and resource limits.
- `spec/component-lifecycle.md` — mount/update/measure/render/event/destroy semantics.
- `spec/reactivity.md` — tracking, subscriptions, transactions, invalidation, node identity.
- `spec/rendering-accessibility.md` — drawing surfaces, event targeting and semantics.
- `tests/conformance/` — executable compatibility cases.
- `examples/` — independently built example extensions and applications.
- `decisions/` — short architectural decision records: context, options, trade-offs, chosen experiment.

**Maintenance rule:** Update the decision/status section when a proposal is accepted, changed, rejected, or implemented. Preserve the original motivation so future contributors understand *why* a choice was made.

---

**Closing principle**

> We are not trying to predict every application that developers might invent. We are trying to build the open mechanisms and stable communication contracts that let them invent things we cannot predict—and improve the platform when they discover a better way.
