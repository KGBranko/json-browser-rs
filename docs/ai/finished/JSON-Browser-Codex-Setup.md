# Branko — JSON Browser
## Codex bootstrap and first implementation instructions

**Archive status (2026-10-14):** Finished. This is a historical AI work brief, not an active assignment. The M0–M2 bootstrap scope and acceptance criteria below are complete; later increments through M7.2 are recorded in the [completed implementation record](../../planning/finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md). Automated/native evidence and unverified platform checks are in [verification](../../VERIFICATION.md). For current development scope, use the [roadmap](../../../README.md#roadmap).

**Document purpose:** This is an executable work brief for Codex. Read it, inspect the repository, set up the project, and implement the first working version. Do not stop after generating a plan or skeleton.

**Project status:** New / early prototype  
**Primary platform:** Windows 11 desktop  
**Secondary platform:** Linux desktop (including WSLg where available)  
**Language:** Rust (stable toolchain, Rust 2024 edition)  
**Design priority:** Simple, correct, persistent, incrementally updated native browser engine

---

## 1. Your assignment

Build the foundations of **JSON Browser**, a standalone native desktop application that reads a JSON document and displays its user interface in a window.

This is **not** a website, a browser extension, an Electron/Tauri application, a WebView, or a wrapper around Chrome/Firefox. It is the beginning of a new browser/runtime whose native document format is JSON rather than HTML.

The long-term objective is a real browser: navigation, remote documents, user interaction, state changes, dynamic UI creation/removal, and eventually networking and accessibility. **This first task is much smaller:** create a functioning local-document browser and prove the incremental state/update architecture works.

**Start implementing immediately after examining the repository.** Make reasonable engineering decisions, document them briefly, and do not ask for approval on minor details. If an existing repository already contains useful work, preserve and extend it; do not overwrite it to follow the proposed layout verbatim.

### Non-negotiable project principles

1. **JSON is the UI document format.** No HTML parser, DOM, CSS parser, Chromium, or JavaScript framework.
2. **Native executable.** Double-clicking the compiled program must launch a desktop window using an embedded default demo even when the working directory is not the repository. For development, it also accepts a JSON file path on the command line.
3. **Persistent runtime tree.** Parse/instantiate document nodes once and retain stable node identities during ordinary state updates.
4. **Targeted updates.** A state change must reevaluate only bindings that read the changed state (and recompute layout/paint for genuinely affected nodes or ancestors).
5. **Discover dependencies while evaluating expressions.** Record actual state reads. Do not predict dependencies, scan the whole tree after each change, or rebuild the tree as a shortcut.
6. **Never recreate an unchanged node on a counter click.** It may remain stored in the runtime tree, but must not enter the reevaluation queue merely because another node changed.
7. **No unnecessary complexity.** Build the smallest correct implementation, with clear boundaries that permit growth.
8. **Runnable increments.** Prefer working code and tests to architectural placeholders.

---

## 2. Agreed technical direction

Keep the previously selected three-layer architecture:

```text
JSON file
   |
   v
Protocol / JSON parser + validator
   |
   v
Engine: persistent nodes + state + bindings + dependency index
   |
   v
Layout: Taffy + text measurements
   |
   v
Native renderer: Vello / wgpu
   |
   v
Desktop window + events: winit
```

Use these libraries **where the phase needs them**:

| Area | Technology | Notes |
|---|---|---|
| Language / builds | Rust 2024, Cargo workspace | Use stable Rust; commit `Cargo.lock` for the application. |
| Window and input | `winit` | Native window, resize, mouse events, DPI scaling. |
| GPU / graphics | `wgpu` + Vello family | Use a documented, mutually compatible combination. |
| 2D drawing | Vello | Rectangles, text, button visuals. |
| Layout | `taffy` | Start with column/row flex layout; no custom full layout engine. |
| Text | `parley` | Native shaping, measurement and wrapping; connect measured text size to Taffy. |
| JSON | `serde`, `serde_json` | Typed document structures with useful parse/validation errors. |
| Stable runtime IDs | `slotmap` | Nodes retain identity across updates; released IDs must not accidentally alias live nodes. |
| Diagnostics | `tracing` (if useful) | Make dependency/invalidation behavior inspectable in debug builds. |
| Later: HTTP | `reqwest` + `rustls` | Do **not** implement HTTP in the first milestone. |
| Later: async work | `tokio` | Add only when async/network functionality is needed. |
| Later: accessibility | `accesskit` | Important for a usable browser, not a blocker for first launch. |
| Much later: scripting | Possibly QuickJS | No JS engine or embedded scripting in v0. |

**Important compatibility note (October 2026):** Vello now has distinct `vello_cpu`, `vello_gpu`, and original compute-centric `vello` variants. The original `vello` renderer is experimental; `vello_cpu` is currently the more mature option while `vello_gpu` is developing as the primary GPU path. Investigate current official examples before selecting the exact renderer and `wgpu` versions. Do not blindly mix incompatible crate versions. Use **one working rendering backend** now, behind a modest interface; do not implement three backends. Favor a documented Vello + `winit` integration that successfully compiles on the target machine.

Relevant official references:

- <https://github.com/linebender/vello>
- <https://docs.rs/winit/latest/winit/>
- <https://docs.rs/taffy/latest/taffy/>
- <https://docs.rs/parley/latest/parley/>
- <https://docs.rs/slotmap/latest/slotmap/>

**Do not hardcode crate versions from this document.** Resolve recent, compatible stable versions, test them, and commit the resulting lockfile.

---

## 3. Workspace structure

Create a small Cargo workspace with **three crates**. This is a suggested structure, not a reason to produce empty modules.

```text
json-browser/
├── Cargo.toml                  # Cargo workspace
├── Cargo.lock
├── rust-toolchain.toml         # stable (if helpful)
├── .gitignore
├── AGENTS.md                   # short project rules for later Codex runs
├── README.md                   # actual setup/run/test instructions
├── docs/
│   ├── ARCHITECTURE.md         # short, factual description
│   └── JSON_FORMAT.md          # actual v0 JSON grammar
├── examples/
│   └── hello.json              # required working demo
└── crates/
    ├── protocol/
    │   ├── Cargo.toml          # package: json-browser-protocol
    │   └── src/
    │       └── lib.rs
    ├── engine/
    │   ├── Cargo.toml          # package: json-browser-engine
    │   └── src/
    │       └── lib.rs
    └── browser/
        ├── Cargo.toml          # package/binary: json-browser
        └── src/
            └── main.rs
```

Additional modules should appear when code complexity justifies them. Avoid dozens of one-function files.

### Crate responsibilities

**`protocol`**
- Deserialize the JSON document and its supported node types, expressions, layout/style properties and actions.
- Validate the document: version, required fields, unsupported element/action types and duplicate author IDs.
- Keep the JSON syntax separate from runtime data structures. Never place GPU/window code here.

**`engine`**
- Own the persistent runtime node tree with stable `NodeId`s.
- Own state, expression evaluation, the dependency index, action processing and dirty flags.
- Expose the minimal data needed by layout/rendering and input handling.
- Must be testable headlessly, with no GPU or desktop window required.

**`browser`**
- Load a local JSON document, create the window and dispatch input events.
- Integrate Taffy, text measurement and the chosen Vello renderer.
- Convert pointer hits to engine actions.
- Draw the current computed UI without reparsing or recreating the runtime tree.

---

## 4. Define one small, explicit JSON v0 format

Use this **initial example as the executable contract**. You may adjust minor field names if a clearly simpler model emerges, but keep the features, document the final schema, and update all tests/examples consistently.

Create `examples/hello.json`:

```json
{
  "version": 1,
  "title": "JSON Browser — Hello World",
  "state": {
    "count": 0
  },
  "root": {
    "id": "app",
    "type": "container",
    "layout": {
      "direction": "column",
      "gap": 14,
      "padding": 24
    },
    "children": [
      {
        "id": "heading",
        "type": "text",
        "text": "Hello World",
        "style": {
          "fontSize": 30,
          "color": "#202020"
        }
      },
      {
        "id": "intro",
        "type": "text",
        "text": "Lorem ipsum dolor sit amet consectetur adipiscing elit sed do"
      },
      {
        "id": "counter-label",
        "type": "text",
        "text": ["concat", "Count: ", { "state": "count" }]
      },
      {
        "id": "increment-button",
        "type": "button",
        "text": "Increase count",
        "onClick": {
          "action": "add",
          "path": "count",
          "value": 1
        }
      },
      {
        "id": "static-label",
        "type": "text",
        "text": "I do not depend on count."
      }
    ]
  }
}
```

### Minimal v0 syntax

- `version`: integer protocol version, initially `1`.
- `title`: desktop window title.
- `state`: JSON object with initial values; support **flat top-level keys first**.
- `root`: single root element.
- Node `type`: initially `container`, `text`, `button`.
- Optional document `id`: human-readable author ID; use separate internal stable `NodeId`.
- `children`: ordered child nodes; applies to `container` in v0.
- `layout`: `direction` (`row`/`column`), `gap`, `padding`; use Taffy Flexbox.
- `style`: initially `fontSize`, `color`, and essential button/background properties; sensible defaults are fine.
- `text`: either a literal string or an expression.
- Initial expression grammar: string/number/bool literals, `{ "state": "key" }`, and `["concat", ...expressions]`.
- Initial action grammar: `{ "action": "add", "path": "count", "value": 1 }`.
- Avoid arbitrary code execution, `eval`, raw JavaScript expressions or JavaScript embedded in JSON.

Support graceful errors with the filename and a useful field/path description. Unsupported features must fail explicitly, not silently disappear.

**Later syntax** (do not implement unless required): `set`, `toggle`, `subtract`, `append`, `remove`, `navigate`, `request`; conditionals, collections, new node insertion, and remote documents. Establish no unnecessary grammar for them yet.

---

## 5. Critical design: persistent nodes and exact dependency tracking

This section has priority over convenience abstractions. We explicitly rejected designs that rebuild the full UI tree after every state change.

### 5.1 Persistent runtime tree

Instantiate all nodes **once per initial document load** into an arena/`SlotMap`:

```rust
// Illustrative model. Adapt names/types to idiomatic Rust.
new_key_type! { pub struct NodeId; }

struct RuntimeNode {
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    // Element kind, authored properties, computed properties,
    // layout references, cached visual data, dirty flags ...
}
```

Do not confuse **storing a node** with **updating a node**. Nodes not affected by a state mutation remain in the persistent arena but are **not reevaluated, reconstructed or queued as dirty**.

After a click, node identities (`NodeId`) for `app`, `heading`, `intro`, `increment-button` and `static-label` must remain unchanged. The computed text of `static-label` must remain untouched.

### 5.2 Bindings are tied to node properties

A binding is an expression used for **one property of one runtime node**. For example:

```text
Binding #7:
  target = (NodeId for counter-label, property=text)
  expression = ["concat", "Count: ", {"state":"count"}]
  dependencies = {"count"}
  cached_value = "Count: 0"
```

Suggested internal structures:

```text
Bindings:          BindingId -> { target, expression, dependencies, cached_value }
Dependency index:  StateKey  -> Set<BindingId>
Runtime nodes:     NodeId    -> stable node with computed properties
Dirty work queue:  affected bindings/nodes only
```

A reverse index is the key to avoiding a full-tree scan.

### 5.3 Track real reads during evaluation

Implement expression evaluation through a state reader that records which keys were accessed:

```text
evaluate(expression, state_reader)
  -> (computed_value, actual_state_keys_read)
```

For an expression containing `{ "state": "count" }`, record `count` **at the moment it is read**. Do not infer all possible keys by scanning the expression and then treat them as unconditional dependencies.

On reevaluation:

1. Gather the new set of reads.
2. Remove reverse-index edges for previous dependencies that were not read this time.
3. Add edges for any newly read dependencies.
4. Cache the computed value.
5. Invalidate target properties only when the resulting value changed.

This dynamic subscription replacement matters when conditional/lazy expressions are introduced later. Inactive branches must not subscribe to keys they never read.

### 5.4 What happens when state changes

Use this algorithm (or a semantically equivalent one):

```text
button click
  -> resolve hit node by stable NodeId
  -> execute { action: "add", path: "count", value: 1 }
  -> update state["count"] from 0 to 1
  -> find subscribers in dependency_index["count"]
  -> reevaluate ONLY these bindings
  -> compare each new value with its cached value
  -> update changed node property and mark appropriate dirty flags
  -> let layout recalculate where geometry is affected
  -> request redraw of resulting UI
```

If a state write produces the **same value**, it should be a no-op (no binding reevaluation or repaint caused by that write).

For v0, exact dependency keys can be flat strings. If nested state is added later, correctly account for parent/child path replacement (`user` vs. `user.name`) rather than assuming flat-key behavior already covers it.

### 5.5 Invalidation categories

Keep invalidation practical and narrow, not elaborate:

| Property change | At least mark |
|---|---|
| Dynamic text value | Text measurement if needed, affected layout, paint |
| Color/background/hover | Paint only |
| Size/spacing | Affected layout and paint; related hit geometry |
| Position after layout | Paint/hit testing for moved nodes |
| Future insert/remove | Structural layout, paint, hit testing; clean binding edges on deletion |

Possible flags: `expression`, `layout`, `paint`, `hit_test`, `accessibility` (last one can wait). Avoid setting **all** flags or dirtying **all** nodes for every mutation.

**Important distinction:** A whole GPU frame may legitimately be redrawn in an early renderer. That is not the same as reconstructing every runtime node or reevaluating every expression. Optimize incremental **engine work first**. Implementing dirty-rectangle GPU compositing is *not* part of this task.

### 5.6 Make it measurable

Provide a debug/test hook that reports or counts:

```text
state_write_count
binding_evaluation_count
bindings_recomputed_for_last_change
nodes_created
nodes_removed
nodes_with_changed_computed_properties
```

Simple internal counters are enough; no metrics platform or profiling dashboard. This is how we will confirm targeted updates rather than merely assume they happen.

---

## 6. First implementation milestones

**Implement the milestones in this exact order.** Complete and verify each one before expanding scope. In this Codex session, aim to finish **M0–M2**, producing a native interactive prototype. M3 is the next planned increment, not a reason to postpone M0–M2.

### M0 — Repository, tooling, and protocol engine

1. Inspect the current repo; honor existing `AGENTS.md` and working code.
2. Create/configure the Cargo workspace and three crates only as needed.
3. Define and deserialize the v0 JSON schema.
4. Add `examples/hello.json` exactly or equivalently to section 4.
5. Validate basic document structure and give readable failures.
6. Build runtime node arena with stable IDs and parent/child links.
7. Implement a small binding evaluator plus dynamic read recording and reverse dependency index.
8. Add engine unit tests (headless) before wiring native rendering.

**M0 done when:** `cargo test --workspace` succeeds and a loaded sample produces correct computed text, including `Count: 0`.

### M1 — Native window and static rendering

1. Start a native desktop window using `winit`.
2. Embed the default demo document at compile time (for example via `include_str!` pointing to `examples/hello.json`) so a no-argument launch/double-click works regardless of the current working directory. If a CLI file path is supplied, load **that** document instead.
3. Render a pleasant, readable page: background, heading, paragraph, counter, clickable-looking button, and static label.
4. Use Taffy for flex layout and Parley for real text measurement/shaping. Do not position all elements using arbitrary hardcoded pixel coordinates.
5. Use the chosen working Vello renderer, not an embedded HTML/WebView renderer.
6. Handle the important window cases: resize, logical vs physical pixels / DPI, redraw scheduling, zero-size/minimized surfaces, and clean close.

**M1 done when:** `cargo run -p json-browser -- examples/hello.json` opens a window that visibly matches the JSON structure.

### M2 — Real input, state update, targeted reevaluation

1. Implement pointer hit testing using current layout rectangles.
2. Route the button click through the engine action model (not an ad-hoc UI-specific counter handler).
3. Make every click increment `count` and update `counter-label`.
4. Verify no nondependent binding is reevaluated; all existing node IDs remain stable.
5. Update layout if new text width/line-wrap changes the geometry.
6. Request a redraw without rebuilding the runtime tree.
7. Add headless tests that prove the update and dependency behavior.

**M2 done when:** The native button works, counter text changes after every click, and tests/logs demonstrate that `heading`, `intro`, `static-label` and unrelated nodes are not recomputed.

### M3 — First dynamic structural update (next task, not required now)

This is the core next feature, corresponding to creating new UI elements on click (similar in outcome to `jQuery.append`, but native and JSON-driven):

- Add a minimal JSON action to append a child node (or update a JSON-backed collection that instantiates new child nodes).
- Allocate **only** the new runtime nodes, give them fresh stable `NodeId`s, link to the parent, and update the necessary layout/paint regions.
- Support remove, releasing associated bindings and reverse dependency edges.
- Keep identities and computed values of unrelated sibling nodes intact.
- Add tests showing that insertion/removal does not rebuild all existing nodes.

Prefer designing M3 from the tested M2 core; do not pre-build a generic virtual DOM, reactive framework or diff algorithm.

### Future milestones — explicitly OUT of scope now

HTTP/HTTPS navigation; tabs; history; address bar; cookies; persistence; images/media; browser security model; scripting/QuickJS; full accessibility; complex controls; CSS-like styling; production installers. Note them in the README as future directions if useful, but do not write speculative implementations.

---

## 7. Required automated tests

Create tests under the appropriate crate, primarily `engine`, without requiring a display server.

**Protocol tests**

- A valid v0 document parses and validates.
- Missing required fields, unknown node types, invalid actions and duplicate author IDs produce useful errors.
- Literal and bound text deserialize distinctly.

**Dependency engine tests**

- Initial evaluation of `counter-label` yields `Count: 0` and records exactly one dependency: `count`.
- Updating `count` from `0` to `1` produces `Count: 1`.
- Only the binding(s) subscribed to `count` are reevaluated.
- Unrelated node IDs and unrelated cached values are unchanged.
- Writing `count` to its current value causes no reevaluation.
- Multiple bindings to the same key all update correctly.
- A binding that reads no state subscribes to no keys.
- Deleting a binding (once supported) removes its reverse-index subscriptions.
- Later, when conditional expressions exist: changing the selected branch replaces dependencies, and inactive-branch state writes do not trigger evaluation.

Keep tests deterministic. In particular, assert **reevaluation counts and stable IDs**, not just the final visible string.

**UI smoke check** (manual when a display is available)

- Window launches from the sample JSON.
- Correct text order and a visible button appear.
- Button click updates the count.
- The page remains correct after window resize.
- Window closes without panic.

---

## 8. Local developer experience

Support these commands from the repository root:

```bash
rustup update stable
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo run -p json-browser -- examples/hello.json
```

If `clippy -D warnings` encounters reasonable environment/toolchain limitations, explain them, but do not suppress large categories of warnings to conceal issues.

Add a short `README.md` that covers:

- Project purpose and what is currently implemented.
- Prerequisites (Rust and platform graphics/build dependencies).
- **Windows 11:** Rust toolchain, Microsoft C++ Build Tools / Windows SDK where required; run commands in PowerShell or another supported shell.
- **Linux / WSLg:** note desktop display and native development packages may be needed; document actual prerequisites encountered.
- How to launch the embedded default demo by double-clicking or running with no arguments, and how to open `examples/hello.json` or a custom local JSON file.
- How to run tests and enable dependency debug logs.
- Known limitations and the next milestone (dynamic node insertion).

Keep platform-specific assumptions out of `engine` and `protocol`.

---

## 9. Implementation guidance and guardrails

### Architecture

- Prefer plain Rust structs/enums and explicit control flow.
- Prefer a small `Renderer`/`RenderBackend` boundary over coupling the engine directly to Vello.
- Avoid building a general-purpose framework on top of the framework we are trying to build.
- Do not copy the architecture of React, Vue, a virtual DOM or conventional browser unless one specific idea solves a real problem. We want a persistent data-driven engine with selective invalidation.
- No global mutable singleton holding the entire application state.
- No overuse of `Arc<Mutex<_>>` in the single-threaded initial event path.
- Keep `unsafe` out of protocol and engine unless genuinely unavoidable and documented.
- Do not add a database, web server, Docker, or frontend build tools.

### Correctness and rendering

- State changes must be explicit and observable; no hidden magic or predictive machinery.
- Do not evaluate all expressions on every redraw.
- Do not parse JSON again after a button click.
- When computed text changes, update the node's cached text; do not create a replacement node.
- Keep authored IDs separate from runtime `NodeId`s.
- Input hit testing must use actual current layout coordinates, including viewport scale.
- If renderer compatibility causes trouble, use official up-to-date examples, fix the integration, and document the choice. Do **not** replace the project with an HTML renderer to make the demo easier.
- Handle invalid JSON without crashing; keep errors actionable.

### Scope and maintainability

- Build minimal features end-to-end before starting more abstractions.
- Avoid premature optimization, parallel render scheduling, dirty-rectangle GPU rendering and custom GPU shaders.
- Only create abstractions when they serve more than a hypothetical future use.
- Add helpful comments explaining **why** the dependency/invalidation logic works.
- Keep the JSON format simple and readable enough for a human to author directly.
- Update `docs/ARCHITECTURE.md` and `docs/JSON_FORMAT.md` to describe **implemented behavior**, not aspirational features.

Create an `AGENTS.md` containing a short version of the non-negotiable rules, especially:

> Keep it simple. The JSON Browser must preserve runtime node identity and reevaluate only bindings affected by changed state; never rebuild the entire UI tree as a shortcut.

---

## 10. Expected output from this Codex run

Do not deliver only proposed code or instructions: **make the repository changes and execute the checks available in your environment.**

When finished, report succinctly:

1. **Implemented:** concrete features and working files/crates.
2. **How to run:** exact command to open the demo.
3. **Verification:** `fmt`, `clippy`, `test`, `build`, and GUI smoke status; distinguish failures from checks that could not run.
4. **Incremental-update proof:** the test/assertion or debug counter showing a `count` change updates its subscriber without recomputing unrelated nodes.
5. **Decisions / limitations:** renderer version/integration and any blockers, in a few sentences.
6. **Next step:** M3 dynamic node insertion/removal, only after M0–M2 are genuinely working.

If the environment has no usable GUI/GPU, still complete and test the protocol/engine, compile as far as possible, and clearly state what remains unverified; never claim a visually working window without actually running it.

---

## 11. Acceptance criteria (first useful version)

A successful first implementation satisfies all of these:

- [x] A real native `json-browser` executable builds.
- [x] Opening a local JSON file displays a window, not a console-only output or HTML page.
- [x] `Hello World`, the paragraph, counter and button come from JSON, not hardcoded UI widgets.
- [x] Layout is handled through Taffy; text has real measurement and drawing.
- [x] Clicking the button increments document state and visibly changes the counter.
- [x] The runtime node tree is persistent across clicks.
- [x] Dependencies are recorded when expression evaluation reads state.
- [x] Updating one state key reevaluates only its subscribers.
- [x] Tests verify stable IDs and that unaffected nodes/bindings are untouched.
- [x] The repo contains usable `README.md`, `AGENTS.md`, example JSON and basic documentation.
- [x] Tests/build checks are run, with honest reporting of anything not verified.

**Begin with M0. Continue to M1 and M2 without waiting for another prompt, provided the available development environment permits it. Do not begin M3 or a broader browser feature until these acceptance criteria are met.**
