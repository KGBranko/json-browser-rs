# JSON Browser Main Plan and Roadmap

**Adopted:** 17 October 2026, following Branko's instruction to reconcile the consultation documents, decide the project direction and start implementation.

**Authority:** This is the execution plan and status index. The [M8–M13 plan](finished/m8-m13-application-features/M8-M13-Roadmap.md) supplies the detailed application milestones. Brainstorming documents remain dated design evidence; their suggested instructions do not override this plan or a later user request.

**Foundation phase: COMPLETE within scope - 20 October 2026.** Branko explicitly closed this phase after EX13. All selected implementation and acceptance batches through EX13 are complete within their recorded boundaries. No required implementation or acceptance work remains in that phase.

**P1 developer preview finished on 5 December 2026.** All nine acceptance items are covered within their recorded scopes. The preview remains internal. [P1 acceptance register](Developer-Preview-Plan.md#acceptance-register-and-manual-handoff)

**OS1 public developer preview was published on 11 December 2026.** [v0.1.0-preview.1](https://github.com/KGBranko/json-browser-rs/releases/tag/v0.1.0-preview.1) ships the default browser from source. It covers running and authoring version-1 JSON applications, saving state and exchanging data with a server. The [release record](verification/os1-public-preview/Release-Plan.md) distinguishes native Windows checks on `b154bf7` from verification of the released tag at `11f3408`. Development continues on the public `main` branch.

The completed phase includes the native JSON browser foundation, [M8-M13 application acceptance](finished/m8-m13-application-features/Acceptance.md), local EX1-EX4 extension proofs, EX5's language/independent-agent reproduction and the subsequently selected EX6-EX13 package/checker/signature work. The [planning index](README.md) and completed milestone table retain their evidence.

The foundation records retain their local, opt-in, headless or Windows limits. P1 subsequently added separate evidence for the Windows preview, independent component authoring and one Linux desktop.

## Product direction

Build a native browser for JSON applications that handles state, input, layout and rendering predictably, while allowing developers to independently deliver new logic and UI. JSON remains the runtime application document. Conventional code belongs behind explicit module interfaces when declarations cease to be a useful way to express behavior.

Success has three horizons:

1. **Useful applications:** the task manager works locally and over HTTPS, can communicate with a server, save data and provide usable native controls and accessibility.
2. **Independent invention:** developers deliver logic, visible components, interchangeable services and custom drawing without patching or recompiling the browser for each extension.
3. **Interoperability:** another language and independent authors can use proven interfaces; compatibility, permissions and distribution are supported by evidence before stable public promises.

The core owns shared correctness and coordination. Libraries and extensions own specialized behavior. Keep standard controls convenient, but do not make them the permanent ceiling for application authors. Custom rendering still participates in host input, clipping, lifecycle and accessibility rules.

## Baseline and nonnegotiable invariants

Planning began at HEAD `2d3b6293bbb6020ae5da0b5f7175605ed06ae437`, with the user-supplied brainstorming directory untracked. M0–M9 are implemented; their [completion records](finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md), [M8 record](finished/m8-m13-application-features/M8-HTTPS-Document-Loading.md), [M9 record](finished/m8-m13-application-features/M9-Browser-Navigation.md) and [verification log](../VERIFICATION.md) distinguish historical checks from new work.

- Preserve surviving runtime/Taffy IDs, exact actual-read subscriptions and equal-write no-ops. Never rebuild the UI tree for ordinary state updates.
- Validate before runtime allocation or state commit. Remove subscriptions, presentation data and resources when their owners disappear.
- Keep protocol, headless engine and browser responsibilities separate. Loading and guest execution belong to the host; state mutation belongs to the engine.
- Keep JSON, Taffy, Parley and the existing Vello backend. No HTML, WebView, JavaScript or virtual DOM.
- Keep document replacement transactional: failed candidates preserve the current document. A committed replacement starts a new instance.
- Measure evaluation, structural work, layout/shaping and rendering separately. Full-frame rendering remains the current implementation; selective evaluation is not incremental rasterization.
- Preserve unrelated user work and leave changes uncommitted unless requested.

## Decisions from the consultation

| Question | Adopted decision |
| --- | --- |
| Start by converting built-ins to registries? | No. Prove one independent execution boundary alongside built-ins. Extract an abstraction only when implementation demonstrates a need. |
| Add another normalized application representation? | No. Reuse the typed protocol and persistent runtime. Revisit only for a concrete requirement. |
| Which executable boundary first? | Wasmtime Component Model with a small WIT contract, experimentally versioned. Pin a released implementation and test the existing Windows GNU environment. |
| What does the first action receive? | Exactly two checked scalar values; one typed result or error. No general state, collection or engine access. |
| Automatic reactive guest computations? | Separate future contract. EX1 is explicitly invoked and produces a snapshot. |
| Native modules as a quick fallback? | No unrestricted native loader as an implicit substitute. A failed experiment produces a bounded revision decision. |
| Local files imply permission? | No. EX1b requires explicit host-owned authorization tied to the selected local application and module. HTTPS documents cannot use it. |
| Accessibility later? | Native accessibility is delivered in M13 and included in the first EX2 component contract. |
| Does host composition limit future components? | No. EX4 separately proves independent custom drawing. |
| Does ordinary library reuse prove service composition? | No. EX3 requires independent provider replacement without recompiling its consumer. |
| What follows EX1? | Resume M10–M13 by default, then EX2–EX4. Move EX2 earlier only to resolve a named ownership/composition risk before further UI work. |

The new implementation handoff's precise input/output conflict rules and transactional grant lifetime are adopted for EX1b. Its broad acceptance matrix is supporting design material, not a reason to build navigation, scheduling or authorization machinery into EX1a.

## Completed milestones

The table records the selected work delivered in this completed phase. Later package/signature stages were separately approved additions, each with its own exit criterion. There is no automatic successor to EX13.

| Stage | Recorded status | Completed outcome and evidence |
| --- | --- | --- |
| M0–M9 | Implemented | Native JSON UI and state, keyed collections, local/HTTPS loading, navigation/history. Historical evidence remains linked above. |
| EX1a | Complete; proceed | An isolated opt-in host executes separately compiled guests on Windows GNU; replacement, contract checks, execution limits and recovery are demonstrated. See the [evidence](finished/ex1-local-calculations/EX1a-Independent-Module-Feasibility.md). |
| EX1b | Complete; B1–B5 | State boundary, local preflight, bounded worker, task-manager variant/diagnostics and combined acceptance delivered. Native worker occupancy uses a test gate; real guest limits/interruption have separate evidence. |
| EX1 checkpoint | Complete; retain local opt-in proof | [Checkpoint evidence](finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) assesses correctness, cost and authoring. Returned to the application roadmap; M10 is completed separately below. |
| M10 | Complete | Static PNG/JPEG/WebP images/icons, contain/cover, bounded background loading/decoding/cache and stable nodes. See [evidence/manual checklist](finished/m8-m13-application-features/M10-Static-Native-Images.md). |
| M11 | Complete | Same-origin task load/save, explicit GET/POST actions, loading/error feedback, atomic validated response mapping and stale-response rejection. See [evidence/manual checklist](finished/m8-m13-application-features/M11-Server-Communication.md). |
| M12 | Complete | Isolated, validated selected application data, coalesced bounded atomic saves, restart/transition restore and reset. Grants, pending work and executable state remain session-owned. See [evidence/manual checklist](finished/m8-m13-application-features/M12-Persistent-Application-State.md). |
| M13.1 | Complete | Strict checkbox/select state/item bindings, labels, disabled/hidden behavior, Tab/keyboard/pointer interaction and bounded native select popup. Task completion/priority example and API updated. See [evidence/manual checklist](finished/m8-m13-application-features/m13-native-controls/M13.1-Checkbox-and-Select.md). |
| M13.2a | Complete | Multiline textarea state/item editing, wrapping/growth, caret/selection and line navigation; task notes/API updated. See [evidence/manual checklist](finished/m8-m13-application-features/m13-native-controls/M13.2a-Multiline-Editing.md). |
| M13.2b | Complete | Explicit text copy/cut/paste shortcuts, normalized/bounded ingress, safe failures, stable identity and address isolation. See [evidence/manual checklist](finished/m8-m13-application-features/m13-native-controls/M13.2b-Clipboard-Support.md). |
| M13.2c | Complete | Bounded per-field text history, selection restoration, checked replay, external-write invalidation and cleanup. See [evidence/manual checklist](finished/m8-m13-application-features/m13-native-controls/M13.2c-Undo-Redo.md). |
| M13.3 | Complete | [Native accessibility](finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md): roles, values, labels, focus and actions; Windows UI Automation inspector and Narrator verification. Other platforms unverified. |
| M8-M13 application closure | Complete within scope | [C1-C4 combined Windows acceptance](finished/m8-m13-application-features/Acceptance.md) passed: local editing/persistence, layout/navigation, reference-app Narrator and ordinary-browser public HTTPS document/images/API/restart/failure recovery. |
| EX2 | Complete within local opt-in Windows scope | [Plan](finished/ex2-native-components/EX2-Native-Components.md), [composition](finished/ex2-native-components/EX2a-Composition-Feasibility.md), [events](finished/ex2-native-components/EX2b-Interactive-Events.md) and [native acceptance/manual checklist](finished/ex2-native-components/EX2c-Native-Integration.md). Independent A/B, properties/events, keyboard/focus, actual Narrator output and deterministic cleanup passed. |
| EX3 | Complete within local headless scope | [Plan](finished/ex3-replaceable-services/EX3-Replaceable-Services.md) and [evidence](finished/ex3-replaceable-services/EX3-Service-Replacement-Evidence.md): independently loaded A calls a versioned service from B. Compatible A/B provider reload on one unchanged host/consumer, strict interface/authority checks, delegated budgets and failure/recovery passed. |
| EX4 | Complete within local opt-in Windows scope | [Plan](finished/ex4-custom-drawing/EX4-Custom-Drawing.md) and [acceptance/manual checklist](finished/ex4-custom-drawing/EX4-Acceptance.md): independent A/B custom frames on one unchanged browser, host clipping/scale, input/focus/semantics and deterministic cleanup through the existing Vello CPU backend. |
| EX5a C guest interoperability | Complete within local headless scope | [Evidence](finished/ex5-language-interop/EX5a-C-Guest.md): C implements the existing EX1 WIT through generated bindings, with zero imports, Rust parity, bounded faults, an isolated guest build and substitution on one unchanged host binary. |
| EX5b independent-agent reproduction | Accepted within local headless agent scope | [Evidence](finished/ex5-language-interop/EX5b-Acceptance.md): fresh conversation context, own A/B source, 26 author cases, identical reviewer rebuild, fixed-host hashes and retained raw results. Automatically supplied project context disclosed; human developer usability unverified/deferred. |
| EX6 versioned local packages | Complete within local opt-in EX1/Windows scope | [Evidence/manual repeat](finished/ex6-local-packages/EX6-Versioned-Local-Packages.md): bounded manifest, exact WIT/SHA-256, explicit local grant, native A/B reload on one unchanged browser, rejection preserving live state/execution and repair/recovery. Broader distribution remains later scope. |
| EX7 native component packages | Complete within local opt-in EX2/Windows scope | [Evidence/manual repeat](finished/ex7-native-packages/EX7-Native-Component-Packages.md): strict manifest/WIT/SHA-256, native A/B reload on one unchanged browser, properties/events/keyboard/semantics, rejection preserving live edits/execution and removal/remount recovery. |
| EX8 custom drawing packages | Complete within local opt-in EX4/Windows scope | [Evidence/manual repeat](finished/ex8-drawing-packages/EX8-Custom-Drawing-Packages.md): both actual contracts before descriptions, manifest/SHA-256 and atomic drawing attachment, native seal/diamond replacement, invalid interface/bytes/target preserving UI/events, clipping/input/semantics and removal/remount. |
| EX9 local package checker | Complete within local headless Windows scope | [Evidence and optional CLI repeat](finished/ex9-package-checker/EX9-Package-Compatibility-Checker.md): existing EX1/EX2/EX4 manifest/digest/actual WIT and bounded description checks; 27 Rust/C/composition/drawing CLI assertions on one unchanged production checker. Document-specific mount/native behavior and broader conformance/distribution remain separate. |
| EX10 signed local EX1 packages | Complete within local opt-in EX1/Windows scope | [Evidence and optional manual repeat](finished/ex10-signed-packages/EX10-Signed-EX1-Packages.md): host-pinned key, exact-manifest detached signature, 19 signed checker cases and native signed A/B/rejection/repair on one unchanged browser. Broader key management/distribution remains separate. |
| EX11 signed local EX2 packages | Complete within local opt-in EX2/Windows scope | [Evidence and optional manual repeat](finished/ex11-signed-native/EX11-Signed-EX2-Packages.md): shared exact-manifest authentication before composition code, 16 signed checker cases and native A/B/rejection/continued events/repair/remount on one unchanged EX2-only browser. Broader distribution remains separate. |
| EX12 signed local EX4 packages | Complete within local opt-in EX4/Windows scope | [Evidence and optional manual repeat](finished/ex12-signed-drawing/EX12-Signed-EX4-Packages.md): shared pinned-key signatures, both actual contracts, 17 checker assertions and native A/B/rejection/continued events/repair/remount on one unchanged EX4-only browser. Broader distribution remains separate. |
| EX13 signed local EX3 providers | Complete within standalone local headless Windows scope | [Evidence and optional CLI repeat](finished/ex13-signed-services/EX13-Signed-EX3-Providers.md): shared pinned-key authentication, exact service WIT, 26 checker and 47 live-session assertions for A/B/rejection/repair and unchanged authority/resource budgets. Browser integration remains separate. |

"Complete" on an individual milestone row means its bounded feature checkpoint is complete. The separate M8-M13 application acceptance row now has its own passed evidence. Folder/status conventions are defined in the [planning index](README.md).

Each stage ends when its stated result and checks are complete. Do not turn the milestone list into a continuous rewrite. Advanced 3D/GPU surfaces, alternative hosts, registries and a public SDK require their own demonstrated need and scope.

## P1 developer preview (finished)

The [P1 plan and acceptance register](Developer-Preview-Plan.md) turns the 20 October project review into a finite workstream. Its goal is a browser that people can run, author applications for, contribute to and extend. P1.1-P1.3/A1-A3, P1.5/B2 and P1.6/B3 are complete within Windows scope; P1.4/B1 is complete within revised local scope with hosted CI deferred. B4, C1 and D1 also have recorded outcomes. The parent plan closed after review of all nine items.

| Phase | Planned scope | Finish line |
| --- | --- | --- |
| A - Browser essentials | P1.1 scrollbar/page navigation; P1.2 native Open/Ctrl+O; P1.3 visible loading/errors | Open and navigate a document, understand a rejection and keep using the preserved application. |
| B - Developer workflow | P1.4 license/contributor guidance/CI; P1.5 tutorial/validator/second example; P1.6 explicit loopback API mode; P1.7 reproducible Windows preview and human author trial | An independently usable Windows developer preview artifact and documented authoring workflow. Publication is separate. |
| C - Reusable components | P1.8 typed properties/events, two different examples, multiple instances and independent replacement | A bounded experimental contract works beyond task-specific completion behavior on one unchanged extension-enabled browser; default builds remain separate. |
| D - Linux verification | P1.9 one declared Linux desktop and default-browser acceptance | Reproducible build and observed native/accessibility behavior within that environment. |

P1.1-P1.6 are finished within their recorded scopes; Branko accepted the second-PC and agent evidence for P1.7/B4. P1.8's [typed component contract](../COMPONENT_PILOT.md) and [runtime implementation](finished/p1-developer-preview/P1.8-Component-Implementation.md) are complete within recorded local Windows scope. The [independent-agent trial](finished/p1-developer-preview/P1.8-Independent-Author.md) passed C1 on the frozen Windows executable. Keep core invariants, existing rendering choices and layer boundaries. Hosted CI is deferred; the prepared Windows/Linux jobs have no hosted result and do not count as native acceptance. P1.9 passed on the declared Ubuntu X11 desktop. The [acceptance register](Developer-Preview-Plan.md#acceptance-register-and-manual-handoff) records the scope of each result.

P1 established the dual license and reporting policy. GitHub private vulnerability reporting is enabled. OS1 still needs confirmation that a signed-in non-maintainer can open the form. Hosted CI/clean hosted runner reproduction is deferred until the maintainer selects its resumption. Do not silently substitute evidence or enlarge acceptance when a prerequisite is unavailable. Bookmarks, tabs, broader distribution, stable SDK promises and speculative engine/rendering changes remain outside P1 acceptance.

## Browser bookmarks

Finished on 5 December 2026. The browser can save, open, rename and remove bookmarks in the local profile. [Scope and verification](finished/b1-browser-bookmarks/Bookmarks.md)

## Mouse drag selection

Finished on 5 December 2026. A mouse drag selects text within one editable field, including across lines in notes. [Scope and verification](finished/b2-text-selection/Mouse-Drag-Selection.md)

## Numeric input

Finished on 5 December 2026. Each reading journal book has a whole-number pages-read field. Older saved journals retain their books. [Scope and verification](finished/b3-numeric-input/Numeric-Input.md)

## Reload on save

Finished on 5 December 2026. Authors can use `--watch` to reload a local document on save and recover from an invalid edit in the same window. [Scope and verification](finished/b4-reload-on-save/Reload-on-Save.md)

## Browser tabs

Finished on 5 December 2026. A single browser window supports opening, switching and closing live tabs with independent edits, scroll positions and navigation histories. [Scope and verification](finished/b5-browser-tabs/Browser-Tabs.md)

## Session restore

Finished on 5 December 2026. After a normal exit, the browser can reopen the previous documents in order, keep the selected tab and report skipped files. [Scope and verification](finished/b6-session-restore/Session-Restore.md)

## Document zoom

Finished on 5 December 2026. Each open tab can zoom its document from 50% to 200% with the browser controls at their usual size. [Scope and verification](finished/b7-document-zoom/Document-Zoom.md)

## File drop

Finished on 5 December 2026. A single file dragged from Windows Explorer opens in a new tab. If loading fails, the current tab keeps its edits and shows the error. [Scope and verification](finished/b8-file-drop/File-Drop.md)

## Reopen closed tab

Finished on 5 December 2026. Ctrl+Shift+T returns the most recently closed tab to its place with its edits, zoom, scroll position and navigation history. [Scope and verification](finished/b9-reopen-closed-tab/Reopen-Closed-Tab.md)

## Recent documents

Finished on 5 December 2026. Recent reopens one of the last five local files in the current tab, including after a restart. [Scope and verification](finished/b10-recent-documents/Recent-Documents.md)

## Document state inspector

Finished on 5 December 2026. **Inspect state** shows the active document's live JSON and stays open while the author interacts with the document or switches tabs. [Scope and verification](finished/b11-state-inspector/State-Inspector.md)

## Inspect element

Finished on 5 December 2026. Authors can pick an element to see its type, optional ID and current state reads. [Scope and verification](finished/b12-inspect-element/Inspect-Element.md)

## Last action

Finished on 5 December 2026. The inspector shows the active tab's most recent document button action and its dispatch result. [Scope and verification](finished/b13-last-action/Last-Action.md)

## Document links

Finished on 5 December 2026. A document can declare a link with a visible destination. Click or Enter opens it in place, and Ctrl+click opens it in an adjacent background tab. [Scope and verification](finished/b14-document-links/Document-Links.md)

## History scroll position

Finished on 5 December 2026. Back and Forward restore the vertical scroll position of each visit in its tab, clamped to the current document height. [Scope and verification](finished/b15-history-scroll/History-Scroll.md)

## Document text selection

Finished on 5 December 2026. Readers can drag across a single document text block and copy the selected text, including across wrapped lines. [Scope and verification](finished/b16-document-text-selection/Document-Text-Selection.md)

## Named styles

The reading journal and task manager share static styles through document-scoped names. Inline values override individual properties, and dynamic color bindings retain precedence. [Scope and verification](finished/b17-named-styles/Named-Styles.md)

## Document alerts

The declarative `alert` button action shows a native message dialog on activation. The controls example displays the current priority. [Scope and verification](finished/b18-document-alerts/Document-Alerts.md)

## Document confirmation

The `confirm` action runs a button's nested action once when the user chooses OK. The reading journal asks for confirmation before resetting saved books and notes. [Scope and verification](finished/b19-document-confirmation/Document-Confirmation.md)

## Basic form and list actions

The packing list demonstrates ten document actions for form updates, focus, clipboard writes and keyed list editing. [Scope and verification](finished/b20-basic-actions/Basic-Actions.md)

## Removal previews

The packing list's **Remove packed** confirmation shows the number and names of the matching rows before removal. Authors can use the same preview for any confirmation directly wrapping `removeby`. [Scope and verification](finished/b21-removal-previews/Removal-Previews.md)

## Skip offscreen drawing

The renderer skips nodes whose drawing falls outside the viewport. The 1,000-row packing list submitted 37 of 13,015 visited nodes at its midpoint. [Benchmark and verification](finished/b22-viewport-culling/Viewport-Culling.md)

## Middle-click autoscroll

A middle click anchors vertical scrolling in the document. Distance above or below the marker controls speed. [Interaction checks and manual repeat](finished/b23-middle-click-autoscroll/Autoscroll.md)

## Find in page

Ctrl+F searches displayed text in the current document and follows live edits. The Windows checks cover the VRT page at two zoom levels and a task rename. [Evidence and manual repeat](active/vrt1-page-fidelity/Plan.md#find-in-page)

## Section link history

Back and Forward restore reading position and focus after an in-page link. The document stays live through the traversal. [VRT and editable notebook verification](active/vrt1-page-fidelity/Plan.md#section-link-history)

## VRT page fidelity

The VRT page conversion identified five gaps. The five implemented slices cover typography and local fonts, responsive layout, section navigation, external links and static SVG artwork. Hosted pages can now use the same packaged fonts as local documents. The [gap plan](active/vrt1-page-fidelity/Plan.md) records the Windows comparisons and the remaining acceptance checks.

## First application tutorial

DX1 finished the three-example walkthrough and Windows checks on 11 December 2026. The [verification record](finished/dx1-first-application/README.md) distinguishes native observations from the deferred first-time developer trial. The ten-minute goal remains unmeasured.

## Showcase examples

DX2 delivered three [reusable conference examples](finished/dx2-hosted-examples/README.md) on 11 December 2026. Windows checks passed locally and over loopback. The maintainer then published the [live demos](../../examples/showcase/README.md#open-the-live-demos) on 2doworx. All three opened in JSON Browser on Windows.

## Optional future work (unselected)

These are remaining directions beyond the completed foundation and developer preview. They are not required P1 acceptance, an ordered backlog or approved implementation batches. No EX14 is selected; signed EX3 consumer packages remain an optional proposal. P1's [later-options table](Developer-Preview-Plan.md#later-options-outside-p1-acceptance) records the bookmark selection and the remaining optional directions.

| Possible direction | Boundary requiring a separate decision |
| --- | --- |
| Signed EX3 consumers | Authenticate consumer packages alongside providers; current EX13 explicitly selects a local raw consumer. |
| Browser service integration | Bring an EX3 service into a concrete browser application; the completed EX3/EX13 proofs remain standalone and headless. |
| Local JavaScript experiment | Consider an opt-in Windows prototype for a trusted local document. Evaluate Boa as an embedded engine and expose a native `alert` function. One document-level script such as `alert('Hello')` should show one dialog after a successful open or reload. Repainting, changing state and running `--validate` must produce no dialog. |
| Broader interoperability and authoring | Beyond P1's application-author trial and two-component pilot: additional language/interface conformance and stable public contract/SDK claims. Existing independent-agent reproduction keeps its disclosed limits. |
| Distribution and permissions | Remote delivery, registries, updates, key lifecycle/freshness policy, broader permissions/delegation and resource review for untrusted distribution. |
| Platform and release readiness | Beyond P1's Windows preview and one Linux environment: wider platform coverage, production releases or advanced rendering when a product need justifies them. |

For the JavaScript experiment, first verify that the engine builds with the project's pinned Rust toolchain. Before offering local scripting to developers, test that a looping script can be stopped while the window remains responsive, errors identify the document and script line, and closing or navigating a tab cancels its pending effects. Running scripts from HTTPS documents would require a separate decision. The initial estimate was one to two developer days for the alert prototype and one to two weeks for a usable local feature, subject to the toolchain trial.

Start further work only after the user selects a concrete problem or outcome. Define its included/excluded scope and finite acceptance criteria before implementation. Status and next-work advice must distinguish the completed foundation and preview from unselected options. Listing an idea or finding another gap does not reopen a phase or authorize implementation. P1's planning request does not start any code batch or public release.

The EX1a, EX1b and extension contracts below remain references for completed work. Their historical sequencing language does not create outstanding batches.

## EX1a implementation scope

Use a standalone host and independently buildable guest under `experiments/ex1`, excluded from normal workspace membership and dependencies. Normal browser builds must not compile Wasmtime or require the guest target. Keep separate lockfiles and explicit commands.

The initial candidate is released Wasmtime 49.0.3, wit-bindgen 0.63.0 and wit-component 0.262.0, with Rust 1.99.0 on `x86_64-pc-windows-gnu`. The guest uses `wasm32-unknown-unknown` and is componentized from ordinary Wasm bytes. Verify these selections through the actual build; they are experimental implementation choices, not a platform ABI promise.

### Contract

The experimental `json-browser:ex1@0.1.0` interface accepts total/completed values as `u32` and returns a string or a small typed invalid-count error. The guest owns percentages and wording. The host owns limits and validation.

Guest A must handle zero tasks, floor percentages, invalid counts and maximum integers without unchecked overflow. Guest B changes behavior while retaining the interface. Both run against an identical host executable. Build the guest from an isolated directory with only its source, WIT, manifest and lockfile; it must not depend on private browser crates.

The produced component must have no host imports. Do not satisfy unexpected imports with a general WASI context. Inspect exports and reject incompatible contracts before invocation. Use safe component compilation; never load arbitrary serialized native/precompiled artifacts through unsafe deserialization.

### Lifecycle and limits

Compile immutable module bytes once per harness session. Create a fresh store/instance for each call. Apply finite fuel, memory/table/instance and stack limits before instantiation, and include applicable result cleanup in the metered call. Drop per-call resources after success or failure; demonstrate a valid call after failures.

Starting limits are an 8 MiB bounded component read, 1,024-byte success result, 16 MiB per linear memory and at most two memories. Select explicit table/instance, stack and fuel limits from the emitted component and fixtures, and record the final values in the evidence. Avoid a scheduler or worker framework for this headless proof; UI cancellation/deadlines belong to EX1b.

The result length check may occur after canonical ABI lifting allocates a host string. Report that exposure honestly; a 1 KiB application-result limit is not a 1 KiB host-allocation cap. Guest limits do not bound compiler allocations, code generation or total process memory. Fuel bounds guest work, not compilation wall time. This is selected development code, not a hostile-code distribution product.

### Required evidence

1. Reproducible pinned host/guest builds on the existing Windows GNU environment, with emitted imports/exports recorded.
2. Isolated guest build and A/B execution against the same hashed host binary.
3. Success, typed error, incompatible interface/import, malformed/oversized module, trap, infinite exported work, nonterminating initialization, memory growth, oversized output and stack-exhaustion behavior. Exercise result-cleanup failure where the binding path supports it.
4. Repeat-call recovery using fresh stores. Do not claim a process-level leak proof merely from successful repetitions.
5. Cold compilation and warm-call timing observations, binary/build costs, configured resource ceilings and explicit limitations.
6. Standard workspace checks plus separate harness/guest checks; confirm the normal dependency graph remains unaffected.

Stop at this evidence checkpoint. Record a proceed/revise decision and what is left for EX1b. A failure requiring broad toolchain migration, a runtime fork or expanded host authority ends this experiment with findings rather than an unbounded search for alternatives.

## EX1b integration contract

EX1b begins after the recorded EX1a checkpoint establishes that the selected boundary is viable. This is an engineering dependency, not an additional permission requirement imposed by a consultation document. Keep implementation in the following reviewable batches.

| Batch | Deliverable |
| --- | --- |
| B1 | Narrow protocol action and headless request/completion boundary, tested with a controllable fake runner. |
| B2 | Explicit local development grant, module-byte snapshot, compatible candidate preflight and committed document generation. |
| B3 | One bounded worker, no calculation backlog, execution interruption and event-loop completion without blocking UI joins. |
| B4 | Task-manager variant, understandable last-calculated snapshot and bounded host diagnostics. |
| B5 | Default and opt-in checks, observed native workflow/responsiveness, evidence and EX1 checkpoint. |

B1–B5 completed on 17 October 2026; see the [B1 evidence](finished/ex1-local-calculations/EX1b-B1-Headless-Calculation-Boundary.md), [B2 evidence](finished/ex1-local-calculations/EX1b-B2-Local-Authorization-and-Preflight.md) and [B3 evidence/manual checklist](finished/ex1-local-calculations/EX1b-B3-Calculation-Worker.md). [B4 evidence/manual checklist](finished/ex1-local-calculations/EX1b-B4-Task-Manager-and-Diagnostics.md) records the task-manager variant and bounded diagnostics. [B5 acceptance/checkpoint](finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) completes the local integration proof. Ordinary browser builds do not compile Wasmtime and reject experimental actions. The opt-in build executes authorized calculations on one bounded worker. B5 records observed native interactions with a test-gated occupied worker, production A/B native runs and separate real Wasm interruption probes. Sustained native interaction during a real long-running guest is not claimed.

### State semantics

- Exactly two document-scoped pure scalar input expressions, checked as `u32`; output is one declared top-level string key. No item-scoped lifetime or generic JSON transport.
- Evaluate inputs at invocation without installing guest subscriptions. Reevaluate the same expressions at completion; matching effective values are sufficient for this stateless calculation. Input A→B→A may be accepted.
- Reject completion after any real intervening output-key mutation, including output A→B→A. Equal writes remain no-ops. A small pending-output guard in the centralized write path is sufficient; no global revision framework.
- Validate request identity, document generation, grant/module identity, inputs, output guard and result in one state-owning turn, then commit once through the existing mutation path.
- A failed/discarded result contributes no output write and never rolls back user edits. An equal accepted output causes no downstream state invalidation, although guest execution and transient input checks still happened.
- Place the demonstration action outside repeats and use the existing `count` expressions. The current action language has no sequences; do not add one for this experiment.

### Authority and lifetime

Require explicit developer configuration binding one selected local document, logical module identifier and module path. The application cannot select arbitrary paths or authorize itself. Hold authorized bytes immutable for the session; restart is sufficient to load a rebuilt guest.

| Event | Behavior |
| --- | --- |
| Successful reload of authorized source | Retain the grant/module snapshot if applicable; create a fresh document generation and reject old completions. |
| Successful navigation away | Revoke the grant and invalidate/interrupt pending work. Returning through history does not reauthorize. |
| Failed candidate load/reload | Preserve the current document, grant and still-valid invocation. |
| HTTPS or unauthorized declaration | Reject structurally before candidate commit, including inactive branches, without executing those branches. |
| Close | Invalidate results and request interruption without blocking the UI thread. |

Do not reuse the existing load-request counter as committed document identity: it advances when loading starts, including failed candidates. Advance the new document generation only after successful replacement.

Keep one outstanding calculation and no backlog. Busy activations return bounded feedback. Invalidating a result does not mean the worker has released capacity; do not spawn replacement workers while cancelled work still runs. Keep expensive loading/compilation away from the UI thread, reject obsolete preflight results and document compiler-cancellation limits.

### Acceptance

Use deterministic fake completions for identity/conflict/navigation races and real Wasm fixtures for executable limits. Cover unauthorized local/remote use, successful and failed navigation/reload, input equivalence, output mutation, duplicate completions, busy admission, failure recovery and repeated cancellation without accumulating workers. Preserve IDs/subscriptions and test the native button-to-summary workflow with two guest versions and one browser binary.

Native checks must observe editing, scrolling, resizing and navigation while work is pending. B5 adopts a test-only pause on the actual worker to make those observations repeatable under the unchanged finite production budgets; real guest interruption is checked separately. This is not evidence of sustained native interaction during a real long-running guest. See the [acceptance-method revision](finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) and its explicit limits. Accessibility is not claimed for EX1. Existing title/status facilities should carry diagnostics without replacing the last valid summary with an error value.

## Later extension proofs

EX2 establishes persistent component ownership before a general component registry is considered. A task-status control is an appropriate starting case. Its properties, emitted events, focus, keyboard actions, accessibility exposure and cleanup must all work through host contracts. Evaluation/measurement cannot mutate shared state; effects are requested separately. Host cleanup must not depend on a faulty guest completing `destroy`.

EX3 establishes genuinely replaceable services. Ordinary libraries remain valid dependencies, but a bundled helper alone does not meet this milestone. Define explicit provider authority and delegation; importing a service does not grant all of its provider's unrelated permissions. Use explicit versions and local providers before dependency resolution infrastructure.

EX4 tests UI that native composition cannot adequately express, using bounded 2D drawing commands or an equivalent host-owned surface. Preserve clipping, hit targeting, scale, focus and semantic exposure. Keep one renderer; do not introduce GPU/3D or alternate-engine abstractions in anticipation.

EX5a proves another language; EX5b completes the selected independent-agent technical reproduction with automatic-context caveats. Human developer usability remains unverified/deferred, and must be explicitly reconsidered before any public authoring-usability claim. Before a stable public contract, assess the evidence for the specific promised interfaces without private implementation knowledge. Then publish only the smallest proven semantics and conformance cases. Untrusted distribution requires its own permission, package integrity, upgrade and resource review; EX1's local development grant is not that system.

The later selected [EX9 checker](finished/ex9-package-checker/EX9-Package-Compatibility-Checker.md) exposes those existing local package preflight rules through a headless command and documented compatibility cases. Its completed bounded evidence does not establish full application/native conformance or a stable public SDK.

The selected [EX10 signed EX1 slice](finished/ex10-signed-packages/EX10-Signed-EX1-Packages.md) adds host-pinned-key authentication for local calculation packages and checker agreement. Its completed native/headless boundary does not add remote delivery, key lifecycle/rollback policy, new guest permissions or untrusted-distribution resource guarantees.

## Verification and completion policy

For code changes, run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` and `cargo build --workspace`. Run equivalent explicit commands for excluded experiments and relevant optional features. Use focused tests for actual invariants/failures. Do not rerun unchanged checks without a reason.

For native behavior, record observed GUI evidence separately from headless tests. For docs-only edits, check Markdown, local links and `git diff --check`. Do not present old verification as a fresh run.

Each stage updates this status table, implementation docs affected by its behavior, and a concise completion/evidence record. No code commits, deployment, marketplace or public release are implicit in this plan. Keep measurements diagnostic; optimize only when they expose a material problem.

## Source decisions

- [Vision](../brainstorming/JSON-Browser-Vision-and-Extensible-Runtime-Architecture-v1.md): retain developer freedom, native JSON, independent composition and alternative implementations as the direction; supersede registry-first sequencing.
- [Codex review](../brainstorming/JSON-Browser-Extensible-Runtime-Architecture-Review-2026-10-17.md): adopt narrow entry points, explicit ownership and early component semantics.
- ChatGPT response (privately archived): adopt local-only EX1, resource controls and the action/reactivity distinction.
- [Discussion synthesis](../brainstorming/JSON-Browser-Discussion-Synthesis-and-Proposed-Roadmap-2026-10-17.md): adopt EX1a/EX1b and the product-first return to M10–M13.
- Implementation handoff (privately archived): adopt initialization/cleanup limits, precise completion conflicts, immutable module selection and transactional grants. Keep its detailed EX1b cases within that stage.

The consultation files remain unchanged historical inputs. This plan resolves their sequencing differences and is the place to record subsequent execution decisions.
