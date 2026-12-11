# EX4 - independently delivered custom drawing

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 18 October 2026, following Branko's request to continue with EX4. **Status:** complete within the local opt-in Windows boundary; see [acceptance evidence and manual repeats](EX4-Acceptance.md). All declared checks passed. User acceptance has not been separately reported. Interoperability/distribution remain deferred and unselected. The [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) and [planning rules](../../README.md) apply.

## Frozen outcome

A separately built local guest supplies a bounded 2D display list for a custom task-status control. Compatible guest A/B changes its visual language on one unchanged native browser. Use the existing Vello CPU renderer, host clipping/transforms, persistent engine/Taffy ownership, button input/focus/accessibility and checked EX2 completion events. JSON remains the application document. No HTML, WebView, JavaScript, second renderer, GPU/3D, registry or distribution work.

The optional `ex4` browser feature extends the existing explicit local component path with `--ex4-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY`. EX4 guests retain the EX2 `composition@0.2.0` interface and add experimental `json-browser:ex4/drawing@0.1.0` with a bounded description export. The host validates both interfaces before invocation, obtains immutable composition/display data in background preflight and commits the complete candidate transactionally. Reuse EX2 snapshots, worker limits, checked events, reload/navigation grants and cleanup rather than duplicating them.

## Drawing and semantics contract

The description names one scoped native event button as its interaction/semantic anchor and supplies logical dimensions plus a small set of display frames keyed by the anchor's computed accessible name. This reuses its existing exact-read binding; painting cannot read arbitrary state, invoke guest code or allocate runtime nodes. The guest owns finite rectangle/circle/polygon geometry and RGB colors. The host owns clipping, placement, scale, disabled/hover/pressed treatment and visible keyboard focus. An unknown current frame falls back to ordinary native button painting. Validate the initial target/frame before committing.

No glyph/image/resource imports, arbitrary renderer handles, transforms or clip-stack operations are exposed. Bound description bytes, frame/command/vertex counts, coordinates and dimensions before accepting display data. Geometry may extend outside the surface so tests can establish host clipping. The View owns attachment metadata keyed by a generational runtime ID; removal releases it with presentation/focus/semantic data. The semantic anchor remains a Button with computed Complete/Reopen naming and the existing completion event, not an inaccessible bitmap or an extra wrapper focus stop.

## Finite acceptance

1. Build isolated independent guests A/B and inspect their real imports/exports. Run both against one hashed host/browser binary without rebuilding it.
2. Reject incompatible/importing components, malformed/oversized/over-complex drawing data and invalid targets before live commit. Failed loads preserve the live document and paint. Reuse finite EX2 execution limits; do not claim compiler/whole-process limits.
3. Headless pixel tests establish surface and viewport clipping, translation/scroll/scale, state-frame selection, disabled/focus appearance and no painting into neighbors. Verify surviving runtime/Taffy IDs, no guest calls on ordinary updates, exact subscriptions/no-ops and removal cleanup.
4. Run required default/optional workspace and excluded experiment formatting/Clippy/tests/builds and real guest driver.
5. Observe native A/B visuals, repeated pointer/Enter/Space, Tab/Shift+Tab, narrow resize/scroll targeting, hidden/disabled behavior, useful accessibility semantics, focused removal, failed load/reload/recovery, navigation revocation and clean close. Record native evidence separately from tests and label unavailable declared checks pending.
6. Provide manual setup/steps/expected results/performed status; reconcile plan/indexes only after declared acceptance. Stop at this EX4 checkpoint. Interoperability, privileged distribution and production/release readiness require separate selection; leave changes uncommitted.
