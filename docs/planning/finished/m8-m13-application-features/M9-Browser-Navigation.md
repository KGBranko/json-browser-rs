# M9 — Browser navigation

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Status:** Implemented.  
**Date:** 2026-10-14.  
**Scope:** Native address field, Back/Forward/Refresh buttons, keyboard focus and session history of document sources.

The fixed browser bar uses existing native controls with state isolated from the application's Engine/View. Ctrl/Super+L selects the address; Enter opens a local path or HTTPS URL. Tab/Shift+Tab traverse browser and document controls. Painting, hit testing and caret placement account for the document viewport below the bar.

History and the displayed source commit only after candidate loading/validation/preparation succeeds. Failed and stale loads preserve the live document and history position. Refresh adds no entry; new navigation clears forward entries and avoids adjacent duplicate sources. Back/Forward reload fresh instances rather than restoring edits or scroll positions.

Browser commands may explicitly open local files from a remote page; remote document actions remain restricted to HTTPS. Stable application and browser nodes survive ordinary state updates, and address editing does not reevaluate application bindings.

See [verification](../../../VERIFICATION.md), [format](../../../JSON_FORMAT.md) and [architecture](../../../ARCHITECTURE.md) for checks and contracts. Clipboard, persistent history, tabs and a file picker remain deferred. The [roadmap](../../finished/m8-m13-application-features/M8-M13-Roadmap.md) stays active for M10–M13.
