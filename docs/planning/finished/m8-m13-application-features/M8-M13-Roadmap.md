# JSON Browser — M8–M13 plan

**Status:** Complete within scope. Implementation, individual feature checkpoints and combined Windows C1-C4 application acceptance passed. See [acceptance evidence and optional repeat instructions](Acceptance.md) and the [grouped evidence](README.md).
**Completed:** 18 October 2026. This plan and its acceptance record are archived under `finished/m8-m13-application-features/`.
**Execution order:** The [main plan](../../JSON-Browser-Main-Plan-and-Roadmap.md), adopted 17 October 2026, inserts bounded EX1a/EX1b experiments before M10. This file retains the detailed application milestones.
**Date:** 2026-10-14.  
**Starting point:** [M0–M7.2 are implemented](../../finished/core-browser-foundation/JSON-Browser-M0-M7.2-Implementation-Record.md): native rendering, selective state updates, editable fields, keyed collections, local reload and local navigation.

## Goal

Open a task manager from an HTTPS URL, use it through native controls, communicate with its server and restore explicitly saved data after restarting. No HTML, JavaScript or WebView.

Use the existing [task manager](../../../../examples/task-manager.json) as the reference application. Extend it only when a milestone needs a concrete demonstration. Implement one milestone at a time; this plan does not authorize starting all six together.

## M8 — HTTPS document loading

**Status:** Implemented. See the [completion record](M8-HTTPS-Document-Loading.md) and [verification](../../../VERIFICATION.md). Address bar and Refresh button were delivered in M9.

**Outcome:** A remote JSON document opens and behaves like a local document.

- Accept a local path or HTTPS URL at startup. Track the document source explicitly; resolve remote relative navigation against its URL.
- Fetch outside the UI thread. Show a simple loading/error status and ignore responses belonging to an abandoned load.
- Parse, validate and prepare the candidate before replacing the current document. Failed loading or reload keeps the live document, state and source.
- Start with fixed request limits: a 10-second total timeout and a 2 MiB decoded document limit. Accept successful JSON responses; report network, HTTP and validation errors clearly.
- Verify TLS certificates. Reject URL credentials, non-HTTPS schemes and automatic redirects. Restrict connections to public network addresses, including DNS-resolved destinations; checking the URL text alone is insufficient.
- Remote document actions may navigate to HTTPS documents, but cannot open local paths, file URLs or private-network destinations. Keep filesystem and network loading in the browser crate.

These destination and redirect restrictions follow the relevant principles in the [OWASP request destination guidance](https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html). No user-facing network configuration or exception system is needed initially.

**Done when:** The hosted task manager opens, edits normally and reloads. Invalid JSON, timeout, oversized responses and blocked destinations leave the current application usable. Controlled network tests cover the restrictions, including DNS resolution, without relying on the public internet.

## M9 — Browser navigation

**Status:** Implemented. See the [completion record](M9-Browser-Navigation.md) and [verification](../../../VERIFICATION.md).

**Outcome:** Documents can be opened and revisited without restarting the browser.

- Add a small native browser bar: address field, Back, Forward and Refresh. Enter opens the entered local path or HTTPS URL.
- Keep browser controls separate from document content, with predictable keyboard focus and viewport sizing.
- Add history only after successful navigation. A new navigation clears the forward entries; refresh does not add an entry.
- Back/Forward load fresh document instances. State and scroll restoration are deferred. Failed navigation preserves the document and history position.
- Apply M8 source restrictions to document actions. A user explicitly entering a local path in the browser bar is allowed.

**Done when:** Local and remote navigation, Back/Forward and Refresh work through pointer and keyboard. Failed loads and late responses do not change the displayed source or corrupt history.

## M10 — Images and icons

**Status:** Implemented. See the [completion record and manual checklist](M10-Static-Native-Images.md).

**Outcome:** JSON applications can display ordinary static images natively.

- Add an image node with a literal source, explicit sizing, aspect-ratio preservation and a simple contain/cover choice.
- Decode PNG, JPEG and WebP outside the UI thread. Bound download bytes, decoded pixel count and the in-memory cache; reuse decoded images within the current document.
- Local documents may use local images relative to their source. Remote documents may use same-origin HTTPS images only, using M8 request restrictions.
- Show a stable placeholder on loading or failure. Completing an image load updates presentation without replacing the runtime node or reevaluating unrelated bindings.
- Use small image assets for icons through the same image node. Defer SVG, animated images, icon fonts and a separate icon system.

**Done when:** The reference app shows an icon and image, repeated sources reuse decoding, sizing is correct, and broken or oversized images remain bounded and nonfatal.

## M11 — Server communication

**Status:** Implemented. See the [completion record and manual checklist](M11-Server-Communication.md).

**Outcome:** The remote task manager can load and save tasks through a JSON API.

- Add explicit declarative GET/POST actions with a URL, optional JSON body and named response destinations in existing state.
- Support same-origin HTTPS requests only. Reuse M8 limits and destination checks; no cookies, arbitrary headers, cross-origin requests or authentication framework initially.
- Expose loading and error values so the document can disable a button and show feedback. Allow one active application request initially; do not retry POST automatically.
- Validate mapped response values against the declared state/collection types before applying them together through existing mutation paths.
- Keep networking in the browser; the engine produces requests and receives validated results. Discard results after document replacement.

**Done when:** A small reference API can load/save tasks. Network or response-validation failure preserves existing task data, feedback is visible, and successful updates preserve surviving node IDs and selective binding evaluation.

## M12 — Persistent application state

**Status:** Implemented. See the [completion record and manual checklist](M12-Persistent-Application-State.md).

**Outcome:** Explicitly selected task data survives browser restarts.

- Let a document declare which state keys/collections to persist. Save only those values in a browser-managed local JSON store.
- Isolate storage by document identity: origin plus normalized document path for HTTPS documents, normalized absolute source path for local documents. A document cannot choose another application's storage location.
- Validate stored data before using it. Missing, corrupt or incompatible data falls back to authored defaults with a clear status.
- Use bounded files and atomic replacement; preserve the previous valid file if saving fails. Save after committed changes, coalescing rapid edits, and flush pending saves on normal exit.
- Provide an explicit reset of this application's saved data. Defer migrations, cloud sync and a general database API.

**Done when:** Tasks survive restart, two applications remain isolated, reset restores defaults, and malformed data or failed writes do not break document loading or destroy a valid save.

## M13 — Essential UI controls

**Status:** [M13.1 checkbox/select](m13-native-controls/M13.1-Checkbox-and-Select.md) is complete. [M13.2a textarea/editing](m13-native-controls/M13.2a-Multiline-Editing.md) is complete; [M13.2b clipboard](m13-native-controls/M13.2b-Clipboard-Support.md) is complete; [M13.2c undo/redo](m13-native-controls/M13.2c-Undo-Redo.md) is complete; [M13.3 native accessibility](m13-native-controls/M13.3-Native-Accessibility.md) is complete, with Windows inspector and Narrator evidence.

**Outcome:** Common application input works without awkward substitutes.

Deliver this milestone in three small increments:

1. **Checkbox and select:** boolean/string state binding, visible labels, disabled behavior, Tab focus and keyboard interaction.
2. **Textarea and editing:** M13.2a multiline values, caret/selection and line navigation are complete. M13.2b cut/copy/paste is complete. M13.2c bounded undo/redo is complete. Clipboard access requires an explicit user editing gesture. Keep single-line inputs single-line.
3. **Native accessibility:** expose roles, labels, values, focus and control actions for the supported widgets. Verify with an accessibility inspector and a screen reader on the development platform; record platform coverage honestly.

Add each control to the task manager only where it fits: completion checkbox, a declared priority field/select, and multiline notes. Defer rich text, drag selection and full IME composition.

**Done when:** The reference app's controls work by keyboard and pointer, edit only the intended state, retain node identity, and expose useful native accessibility information. Each increment is reviewable independently.

## Rules for completing a milestone

- Preserve actual-read subscriptions, same-value no-ops and surviving runtime/Taffy IDs. Explicit document replacement still creates a new instance.
- Use existing instrumentation to demonstrate selective updates. Keep binding evaluations, structural changes, layout and painting costs separate.
- Add focused regression tests for new behavior and concrete failure cases. Run the required format, Clippy, workspace tests and build checks for code changes, plus an observed native smoke check for the user-visible flow.
- Update [JSON_FORMAT.md](../../../JSON_FORMAT.md), [ARCHITECTURE.md](../../../ARCHITECTURE.md) and [VERIFICATION.md](../../../VERIFICATION.md) as behavior lands. Mark completed increments here; archive this plan only after its selected work is finished.

## Deferred scope

Tabs, animations, GPU optimization, scripting, advanced CSS-like styling, nested collections/scrolling, general plugin infrastructure and further expression-engine expansion. The main plan makes a narrow exception for EX1's independently loaded local calculation; it does not turn these application milestones into plugin projects. Add no capability without a concrete use in the reference app or a requirement of the selected milestone.

**Application milestone checkpoint:** Complete. The observed Windows [C1-C4 acceptance](Acceptance.md) includes editing/clipboard/undo, local reload/restart/reset, narrow layout/navigation, actual Narrator phrases, and the ordinary-browser public HTTPS task manager with images, real API and restart persistence. Alternate platforms and release readiness remain separate limits; later experiments require separate selection.
