# Writing the VRT V3 sample

On 7 December 2026 I used the version-1 features shipped on 6–7 December, through commit `3129665`, to write a third version of the VRT conference page. Open `json-browser/vrt-v3.page.json` in the VRT preview folder alongside `index-v2.json`. Both use the same local assets. Choose **Merkzettel** in the header to jump to the new section.

The exercise was to give a conference visitor a personal preparation list. Two example tasks make the first visit usable. Visitors can add their own tasks, budget minutes, reorder entries and review completed tasks before removing them. Only the task list is saved on the device. The home, programme, participation and archive content remain available for comparison with V2.

## Findings from the original authoring trial

| Priority | What happened while writing the page | What would help the next author |
| --- | --- | --- |
| 1 | **Submitting the form takes two buttons.** `insert` reads the draft title and minutes. A successful insert leaves both values in place, so pressing **Hinzufügen** again adds a duplicate. **Eingabe leeren** runs a separate `setmany` to restore the initial values. | Let an insert reset selected draft fields to their declared defaults after it succeeds. Keep the draft intact on failure. This would remove a button and the second copy of the defaults. |
| 2 | **A required title takes a long expression and still accepts spaces.** The enabled binding for **Hinzufügen** is `["if", ["eq", {"state":"draftTitle"}, ""], false, true]`. An empty title disabled the button. Two spaces enabled it. | Give authors a nonblank-text predicate that can drive an enabled binding and be reused for form validation. |
| 3 | **Repeated disclosures lose the row name.** The row heading can read `{"item":"title"}`. Using the same expression in a disclosure summary failed validation. All task editors therefore say **Eintrag bearbeiten**. | Let a summary use the existing text expressions. An author could write **Anreise zur WU planen bearbeiten**, and the accessible name could follow the edited title. |
| 4 | **Each field needs two labels to read well on screen and with assistive technology.** The draft and row editors each have a visible text node followed by a control with a separately authored accessible label. “Zeit in Minuten” occurs in both places. | Allow a visible label to name its control by ID, including IDs scoped to a repeated row. Keep an explicit accessible label available where the wording needs to differ. |
| 5 | **Part of the confirmation cannot follow the page language.** The page supplied **Diese erledigten Aufgaben entfernen?** and German task titles. The browser added **4 of 4 items will be removed.** | Localize the browser-supplied count and paging instructions while keeping the count and preview under browser control. |

## Follow-up on form submission

V3 now uses one button for the first two findings. Its enabled binding is `["nonblank", {"state":"draftTitle"}]`. Its insert action reads the title and minutes and specifies `"resetState": ["draftTitle", "draftMinutes"]`. After adding a task, the visitor gets an empty title and the original ten-minute default. A second activation cannot add the same draft. The separate **Eingabe leeren** button has been removed. The other three findings remain open. [Collection actions and expressions](../../../JSON_FORMAT.md#collections-and-keyed-repeats-m63)

The follow-up native trial opened the delivered V3 file in a 1150 × 860 Windows window on display 2 with an isolated, unsaved session. Keyboard input verified the disabled button for a spaces-only title, added one 25-minute task, and checked both displayed draft values after submission. Pressing Enter again left the row count unchanged. Engine tests also rejected an invalid row and an invalid reset destination without changing the draft, rows or next generated key.

## Fragment inputs, checklist controls and asset paths

- In a VS Code extension-host window, an unsaved V3 copy offered `icon` and `title` for `panelCard`. Typing `titel` flagged the unknown input and missing title. Fixing the spelling cleared both. Renaming the placeholder in the definition updated the caller diagnostics.
- The checklist now enables **Erledigte entfernen …** with `["any", "notes", "done"]`. In a native Windows window on display 2, Space toggled a task and the removal button followed its state.
- The task cards keep their original move declarations. In the native trial, Tab from **Duplizieren** skipped **Nach oben** on the first task. Enter on **Nach unten** moved it to last. Tab from **Duplizieren** then reached **Nach oben**, and Enter returned the same task to first.
- The release CLI accepted V3 with `--validate --assets`. In a disposable copy, a misspelled programme-card icon returned exit 1 and identified `root.children[3].children[2].children[0].props["icon"]` and the missing SVG path. Correcting the prop cleared the error.

**Optional manual repeat.** Open a copy of V3 beside its assets. In VS Code remove one `panelCard` prop and use Ctrl+Space in `props` to restore it. In JSON Browser open **Merkzettel**, expand a task, and try the above keyboard sequence. Change the card's icon filename in the copy and compare `--validate` with `--validate --assets`. The latter should identify the missing file.

## What already saved work

- Five sections now use one `contentBand` fragment for the full-width background, insets and centered content. A caller supplies the background and ordinary child nodes. The existing `sectionHeading` works directly in that slot.
- Three programme cards share the same icon and title layout. Each card supplies its own description as child content. The new FAQ answer used the same pattern as the original eight and includes an inline link back to the checklist.
- A single `noteCard` is the repeat template. Its title, editor, copy action and minutes counter all read the current row. Moving or sorting a row required no index arithmetic in the page.
- In the installed VS Code JSON language service, completion offered `field` for `setall`, `previewLabel` for the removal confirmation, `children` for a programme card and `target` for the new menu link. In a scratch copy, the browser validator suggested `notes-title` for a misspelled `note-title`. Omitting the card's `icon` input also identified the offending instance.

## Feature coverage and verification

| Features shipped on 6–7 December | Where V3 uses them and what was checked |
| --- | --- |
| Named styles, colors and layouts, document font and typography, responsive grids and images, grouped rows | V2's hero, image crops, fluid headings, Manrope default and icon-label rows carry over. The new form and task list share card spacing and colors. A native Windows window on display 2 put the list beside the form at 1400 × 900 client pixels and 100% zoom, and below it at 720 × 900 and 200% zoom. The declared font also loaded byte-for-byte through the browser's same-origin HTTPS font loader against a local TLS fixture. |
| Fragments, named inputs and child slots, disclosures, headings, linked groups, inline and external links | The page has five shared section wrappers, three programme cards, nine FAQ disclosures and one reusable task-row template. The V2 linked wordmarks, publication link, venue URL, email and local calendar destinations carry over. The new menu, hero and FAQ link target the checklist heading. CLI validation reported no warnings. In both native window configurations, Tab and Enter activated the menu link, Back restored focus to it and Forward returned to the heading. |
| Find, section history and middle-click autoscroll | In both native windows, Ctrl+F found **Programmheft durchsehen** once. The browser's middle-click scroll handler advanced the document when the simulated pointer moved below the anchor. Input was dispatched through the browser. Physical mouse and keyboard operation was not part of this run. |
| Static SVG, visible-first images, offscreen paint culling | At the photo section the first request selected a visible WebP. All 12 distinct image sources decoded, including SVG. In the same top-of-page frame, culling reduced painted nodes from 144 to 116 in the wide window and from 144 to 110 in the narrow window. These are counts, not frame timings. |
| Ten form and list actions, alert, confirmation and removal preview | The checklist exercises `focus`, `copytext`, `setmany`, `additem`, `resetitem`, `duplicateitem`, `moveitem`, `sortitems`, `setall` and `removeby`. The app/engine trial checked their results on V3, including the copy payload, evaluated alert, labeled removal preview, cancellation and acceptance. A separate app instance reopened the saved four-row list from an isolated store. |
| Offline editor schema and broken-target warnings | The delivered page passed the installed VS Code JSON language service and the release browser's CLI validator. Deliberately broken copies exercised the warning and error paths described above. |

The native trial observed rendering, geometry, focus and browser action dispatch. OS dialog appearance, speech output, receiving apps and the system clipboard remain manual checks. HTTPS used a local fixture. No public deployment was involved.

## Try the authoring workflow

1. Open the VRT preview's `json-browser` folder in VS Code. Copy `vrt-v3.page.json` to `trial.page.json` beside it so the folder schema and assets apply and the trial gets its own saved state.
2. Find **Wo werden meine Aufgaben gespeichert?**. Change the question and its inline link text. Open the copy in JSON Browser, follow **FAQ** and expand the last question. The link should move focus to **Mein Merkzettel**. Back should return to the answer.
3. Find the three uses of `panelCard`. Edit one title and description, then change the padding in the fragment definition. Reload. The copy edit should affect one card and the padding should affect all three. To try the diagnostics, temporarily change the checklist link target to `note-title` and run `json-browser --validate trial.page.json`. Restore `notes-title` to clear the warning.
4. On **Merkzettel**, enter two spaces as the title. **Hinzufügen** should stay disabled. Replace them with a task, enter 25 minutes and activate **Hinzufügen**. One new row should show the task and 25 minutes. The draft title should clear, the minutes should return to 10 and the button should disable again. Expand a row, add five minutes and duplicate it. Reopen the same file to confirm the rows persisted.
5. Mark one row complete. Under **Liste verwalten**, choose **Erledigte entfernen …**. Verify that the preview names that row, cancel once and then accept. The other rows should remain. **Stand anzeigen** opens the progress dialog. **Eintrag kopieren** on a row should paste its title and minutes into an editor.
