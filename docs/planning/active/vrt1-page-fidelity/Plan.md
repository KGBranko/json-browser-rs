# VRT page fidelity

This record refers to a separate conference preview. The event name and date are omitted from this source snapshot. The page and its external assets are not distributed here.

Use the local VRT homepage as a reference for improvements to authoring real pages. The original HTML, photographs and design files live with the site. Each slice should replace a specific workaround, retain existing version-1 documents, and be checked against the HTML and the native browser before moving on.

| Order | Gap on the VRT page | Proposed scope and acceptance |
| --- | --- | --- |
| 1. Typography | The two-color headline was a PNG to retain its Manrope lettering. | **Implemented and verified on Windows.** Native text uses the supplied variable face, weight, tracking, line height and colors. See the comparison below. |
| 2. Responsive layout | The HTML limits content width, changes column proportions and reorders sections at narrow widths. Converted photos have fixed box heights. | **Implemented and verified on Windows.** Section contents are centered and capped. Weighted grids stack at the authored widths, photographs keep their aspect ratio, and the headline follows the HTML size ranges. See the responsive comparison below. |
| 3. Section navigation and semantics | Menu actions focus the nearest control. The original links land on a titled section and offer a skip link. | **Implemented and verified on Windows.** Section links align and focus named headings. The VRT skip link, menu and in-page calls to action use the generic feature. See the section navigation checks below. |
| 4. External resources | Registration, PDFs, email and the calendar used copy actions. | **Implemented.** Windows display 2 verified the outgoing destinations. Opening the receiving apps and cancelling there remain manual checks. |
| 5. Vector artwork | The logo and programme icons use raster exports. The campus composition combines photography, curves and a colored shape. | **Static SVG implemented and checked on Windows.** The header/footer mark and civil-law programme icon use the original SVGs. The campus composition remains raster artwork. |

All five initial slices are implemented. Receiving-app verification remains open. Campus layering remains a separate design question.

## Typography implementation and evidence

The original hero uses Manrope 800 with tracking of −0.067 em and a unitless line height of 1.01. The first typography version used a shared 63-pixel style with −4.221 logical pixels of tracking. Its second line overrides only the color. Both lines are ordinary text elements and can be selected individually. The site carries the same Latin variable font from the HTML preview in TrueType format together with its OFL license. The browser registers it for that document before measuring or painting text. [Format and example](../../../JSON_FORMAT.md#typography)

On Windows at 125% display scaling and 100% document zoom, the release browser was captured at 1280 × 850 and 720 × 850 window pixels. The previous headline artwork was captured from the HTML during conversion. At both widths the visible ink of the old and new first lines measured 482 and 484 physical pixels respectively. The orange line measured 321 pixels in both versions. The two line tops stayed within two pixels of the reference. Windows UI Automation exposed both lines as text, and a native mouse drag visibly selected part of the first word. Each line uses its own text selection range. The fixed author size follows the previous JSON composition. The HTML's fluid sizing and breakpoints belong to the responsive layout slice.

## Optional typography repeat

1. In the updated release browser, open the VRT preview's `json-browser/index.json` with its `assets/fonts` folder present. Expect **Verkehrsrecht** in dark ink above **im Dialog.** in orange, with the descender of the g visible.
2. Drag across a few letters on either line. Only those letters should highlight. Compare the headline with the original HTML at a similar content width.
3. Use Ctrl+= to enlarge the page and Ctrl+0 to reset it. The letters should render at the new size. Typography is native at both sizes. Each line has its own selection range.

## Responsive layout and verification

The JSON sections keep full-width backgrounds around centered contents capped at 1240 logical pixels. The hero uses 1.02:1 columns, the programme three equal tracks and the gallery 1.14:1. The hero and programme stack at a document width of 768 logical pixels and the gallery at 600. Five large images reserve height from the authored aspect ratio. The headline uses the original three size formulas and −0.067 em tracking. [Responsive grammar](../../../JSON_FORMAT.md#responsive-layout)

On Windows at 125% scaling and 100% document zoom, a release-mode test launcher used the browser's regular document, layout, rendering and accessibility paths. Its only startup change placed the window on display 2 without activating it. Native captures and Windows accessibility bounds confirmed the following results on the delivered page. The original HTML was checked separately in headless Edge at 1398, 656 and 492 CSS pixels and showed the same wide, intermediate and narrow column arrangements.

| Native outer width in physical pixels | Hero | Programme | Gallery |
| --- | --- | --- | --- |
| 1800 | Two columns, campus image 747 × 508 | Three cards across | Two photos, 813 and 713 pixels wide |
| 1150 | Two columns, campus image 488 × 332 | Three cards across | Two photos, 535 and 469 pixels wide |
| 880 | Campus below headline, 756 × 514 | One card per row | Two photos, 391 and 343 pixels wide |
| 640 | Campus below headline, 517 × 351 | One card per row | Stacked photos, both 517 pixels wide |

The narrow introduction keeps the photo before its copy. The HTML puts the copy first. Other differences include the wrapping header menu, fixed section gutters, programme icons above their text and the tablet crop of the precomposed campus image. These remain documented fidelity gaps.

### Optional responsive layout repeat

Open the updated release browser and use Ctrl+O to open the VRT preview's `json-browser/index.json`. Set document zoom to 100% with Ctrl+0. Start with a wide window and gradually narrow it. The campus image should move under the headline and all three programme cards should stack while the gallery still has two columns. Narrow it further and the gallery should stack too. Widen it again to restore the side-by-side layouts. The breakpoints refer to document width, so outer-window pixel counts depend on display scaling. The Windows comparison above has been performed.

## Section navigation and verification

Any JSON page can point a link’s `target` at a text or container heading’s `id`. The two colored title lines on VRT remain separate selectable text elements inside one labeled level-one heading. The five menu destinations use level two. The skip link is the first document tab stop. The hero links and FAQ cross-references use the same section IDs. [Authoring example](../../../JSON_FORMAT.md#section-navigation)

On display 2 at 125% scaling, the five menu items, skip link and registration/programme calls to action reached their headings at both 1450 × 900 and 700 × 900 window pixels. Windows UI Automation exposed each destination as a named heading, with its top exactly at the document viewport’s top. Tab from the programme heading continued to its programme booklet control. A release-mode test driver sent the browser’s internal Enter and Tab events and read Windows accessibility bounds with the test window disabled for desktop input. An earlier accessibility invoke briefly activated the test window. Screen-reader speech was not tested.

A separate field-guide fixture exercises the same behavior on an unrelated document, including forward and reverse Tab, hiding the heading and preserving application state. Another fixture covers pointer activation and clamping when a heading near the document end cannot reach the top.

### Optional section navigation repeat

Start the updated release executable in a fresh process and open the VRT preview’s `json-browser/index.json`. Choose **Programm** in the top menu. The programme heading should appear at the top of the document area. Press Tab to move to the programme booklet control. Return to the top and choose **Zum Inhalt springen**. Focus should move to the two-color headline and the next Tab should reach the registration link in the hero. The five menu destinations and skip destination were checked on Windows.

## External links and verification

Fifteen VRT controls now use the general external link syntax. Their destinations match the original HTML. The homepage registration shortcut still leads to the participation heading. The official registration link in that section opens the website. Both email controls use the same mail address. The two sibling HTML catalogue tools retain their copy-path controls. [External link examples](../../../JSON_FORMAT.md#external-links)

On Windows display 2, a passive release-mode test window exposed registration, both PDF offers, email and calendar as native hyperlinks. Enter on each reached the system-launch boundary with the original HTTPS URL, mail recipient or resolved ICS file, and the VRT page stayed open. The driver captured the outgoing argument so the receiving apps could not take focus on display 1. A separate read-only Windows association lookup identified Chrome for HTTPS and PDF, Outlook (classic) for mail and Outlook for ICS.

Headless tests on an unrelated event page cover cancelled key activation, disabled links, pointer activation with an unavailable launcher, and preservation of the document and its history. Resolver tests cover local PDF and ICS signatures, missing files and a relative resource on an HTTPS page.

### Receiving-app manual check (pending)

Start a fresh release browser, open the VRT `json-browser/index.json` and use **Teilnahme** to reach **Zur offiziellen Anmeldeseite**. The official site should open in the default browser. Choose **Programmheft 2026 (PDF)** and the **Inhaltsverzeichnis** PDF in **Publikationen**. Both should follow the browser’s PDF viewing or download settings. Choose **E-Mail schreiben** and check the draft recipient, then close the draft. Choose **Kalenderdatei** and check that the associated app offers the expected event, then cancel. Return to the still-open VRT page after each handoff.

## Vector artwork and zoom comparison

The VRT preview includes byte-identical copies of the original HTML assets `mark.svg` and `law.svg`. The header and footer pair the mark with native Manrope text. The civil-law card retains its 91 × 68 logical-pixel image box. Other programme artwork and the campus photograph retain their existing sources. [Image authoring](../../../JSON_FORMAT.md#static-svg)

The native Windows release-mode test window ran on display 2 at 125% scaling. The test driver used the browser’s zoom shortcut path and captured the original PNG page and updated SVG page at each zoom. At 200%, one straight outer edge of the orange mark transitioned from white to solid orange in one intermediate pixel with SVG and two with the old PNG. The original HTML specifies a larger mark than the previous composite logo export. Native text alongside it stays readable at both zooms.

| Document zoom | SVG mark box in physical pixels | Programme icon box in physical pixels | Visual comparison |
| --- | --- | --- | --- |
| 100% | 47.5 × 47.5 | 113.75 × 85 | Both graphics show the original shapes and colors. |
| 200% | 95 × 95 | 227.5 × 170 | The logo stems and programme curves have crisp edges. Both boxes double in each dimension. |

### Optional manual repeat

Open the updated release browser in a fresh process and load the VRT preview’s `json-browser/index.json` with its `assets/graphics` directory present. Press Ctrl+0 and inspect the orange-and-charcoal mark beside the wordmark. Choose **Programm** and find the three-color icon above **Ziviles Verkehrsrecht**. Use Ctrl+plus until the title shows 200%, then inspect both graphics again. Their curves should remain smooth, and the programme cards can stack as the document viewport narrows. Ctrl+0 restores 100%. The two zoom comparisons have been performed on Windows.

## Row grouping after the SVG comparison

The VRT header now groups the original SVG mark with the two native wordmark labels. The label row can break between the two labels while the icon stays beside it. The task manager uses the same layout for its icon and “My tasks” label alongside Load, Save and Reset. Both pages use centered vertical alignment. [Shared format](../../../JSON_FORMAT.md#row-groups-and-vertical-alignment)

On Windows display 2 at 125% scaling, both native pages were checked in 1100-, 760- and 540-pixel-wide windows at 100% and 200% document zoom. At 760 pixels and 200%, the VRT wordmark and “My tasks” each fit on one line. At 540 pixels and 200%, both labels took two lines beside their icons. The VRT mark stayed 38 logical pixels wide and the task icon stayed 32. The native test driver checked Tab from the skip link through Programm and Teilnahme and from Load through Save and Reset at all six sizes. The test windows stayed off the primary display.

To repeat, open each page in a fresh release browser, set the window to a narrow width, and use Ctrl+plus until the title shows 200%. Check that the mark stays centered beside its label, then tab through the controls in reading order. Widen the window to see the labels return to a single line. Ctrl+0 restores 100%.

## Visible images on a slow connection

Image loading now follows the viewport on every page. The VRT document and its images needed no edits. [Image loading rules](../../../JSON_FORMAT.md#static-images-and-icons-m10)

On 6 December 2026, two instrumented Windows release builds opened the same VRT page on display 2. A loopback server added 200 ms per request and paced response bodies at 1.5 Mbit/s. Both builds used the original image bytes and system font fallback because those builds supported packaged fonts on local documents only. At 100% zoom and 125% display scaling, the 1475 × 925 client area gave a document viewport of 1164 × 624 logical pixels. Six distinct images intersected it: the SVG mark, calendar, pin, rule, campus image and part of the forum photograph.

The timer started at the first opportunity to schedule a VRT image after layout and stopped when the browser presented a frame with all six ready. It includes image transfer, decoding and presentation. Browser startup and fetching the JSON precede this interval. Each trial used a fresh process and profile. Run order alternated within seven pairs.

| Release build | Times for all six visible images (seconds) | Median | Images decoded by that frame |
| --- | --- | ---: | ---: |
| Before (`2be94a9`) | 5.411, 5.088, 4.934, 5.411, 5.411, 5.411, 5.413 | 5.411 s | 11–12 |
| Visible images first | 3.507, 3.508, 3.511, 3.505, 3.512, 3.506, 3.506 | 3.507 s | 6 |

The median wait fell by 1.904 s (35.2%). All seven updated runs finished decoding the visible images before any offscreen image. Total page load time was outside the measurement.

To check interactively, serve a VRT preview copy with system fonts and its original image assets on a throttled loopback server. Open the copy in a fresh release process with `--dev-loopback http://127.0.0.1:8080/index.json` (adjust the port as needed). Leave the page at the top to see its visible placeholders fill first. On a fresh load, jump to **Programm** while a photo is transferring. Once that transfer finishes, the browser should request a visible programme image next if one is still missing. The native timing trial stayed at the top of the page. Scroll reprioritization is covered by a headless regression.

## Find in page

Ctrl+F opens a search field in the browser toolbar. It finds literal occurrences within each rendered text element or control, including offscreen content. Matching ignores case using Unicode lowercase mappings. The counter shows the active occurrence and total. Enter and Shift+Enter in the query field step forward and back, wrapping at either end. Previous and Next also work with the pointer. Escape clears the highlight and keeps the reading position.

On 6 December 2026 a release-mode native test window on Windows display 2 opened the original VRT document with its packaged fonts. With the FAQ collapsed, the toolbar reported **1 of 1** for **Teilnahmegebühren** at both 100% and 200% zoom. Both presented frames contained highlight pixels inside the matched word. Escape at 200% cleared the highlight and preserved the scroll offset.

A second native run on display 2 used the task manager with a fresh, isolated profile. Searching for **Review Vienna programme** initially gave **No matches**. With the query still open, editing **Review the project plan** in its title field changed the counter to **1 of 4**. The four occurrences were the overview button, selected-task preview, task label and editable title. Enter advanced to **2 of 4** with a visible highlight. The driver dispatched shortcuts and the edit through the browser's keyboard and pointer handlers without sending system-wide input.

### Optional manual repeat

1. Start a fresh release browser, open the VRT preview's original `json-browser/index.json`, leave its FAQ collapsed and press Ctrl+0. Press Ctrl+F and type **Teilnahmegebühren**. Expect **1 of 1** and a highlight in the registration paragraph. Zoom to 200% with Ctrl+plus. The word should stay visible. Press Escape and check that the toolbar closes at the same reading position.
2. Open the [task manager](../../../../examples/task-manager.json) with its default sample tasks. Search for **Review Vienna programme**. While Find stays open, click the first task's title field, select its text with Ctrl+A and enter the new name. Expect **No matches** to change to **1 of 4**. Press Ctrl+F to return to the query, then Enter and Shift+Enter to check both directions. Restore the original title if using your regular profile.

## Section link history

Following a section link adds a stop to the tab’s Back and Forward history. Back restores the originating link and its reading position. Forward returns to the destination. The link needs only its existing target, including when the link itself has no author ID. [Section navigation rules](../../../JSON_FORMAT.md#section-navigation)

On 6 December 2026 a release-mode native test window opened the original VRT document on Windows display 2. At 100% and again at 200% zoom, the driver opened **FAQ**, expanded **Ab wann kann ich mich anmelden?**, followed **Teilnahme & Anmeldung**, and clicked the browser’s Back and Forward buttons. It dispatched pointer input through the browser and checked the focused node and scroll offset after each presented frame. The FAQ stayed expanded and the document instance stayed live throughout both runs.

| Document zoom | FAQ link before departure and after Back | Teilnahme heading on arrival and after Forward |
| --- | ---: | ---: |
| 100% | 2659.639 | 1405.221 |
| 200% | 4769.051 | 2504.647 |

Offsets are vertical logical pixels from the top of the document. Back focused **Teilnahme & Anmeldung** in the answer. Forward focused the participation heading.

A separate native run on display 2 opened the [field notebook](../../../../crates/browser/tests/fixtures/section-notebook.json) with an empty observation. The driver typed **Surveyed the eastern entrance** in the field, followed **Review this observation**, then clicked Back and Forward. The field and its summary kept the entered text on every step, without saving. The entire notebook fit in the viewport, so this run also verified that history restores focus when no scrolling is necessary.

### Optional manual repeat

1. Open VRT in the updated release browser. At 100% zoom, choose **FAQ**, expand **Ab wann kann ich mich anmelden?** and follow **Teilnahme & Anmeldung**. Click **Back**. The expanded answer and its link should be visible with keyboard focus on the link. Click **Forward** to return to the Teilnahme heading. Repeat at 200% zoom.
2. Open the field notebook linked above, type an observation, and select **Review this observation**. Use **Back**, then **Forward**. The field and the summary should still contain your text.

## Hosted fonts

The same `fonts` declaration can now load TrueType and OpenType faces from a document’s HTTPS origin. VRT used its original JSON, relative paths and Manrope file for both disk and HTTPS runs. [Font declarations and hosting rules](../../../JSON_FORMAT.md#typography)

On 6 December 2026 a release-mode test browser on Windows display 2 opened each source in a fresh profile. The client area was 1375 × 900 physical pixels at 125% display scaling. A local TLS server added 200 ms per response and paced each body at 1.5 Mbit/s. Only the test executable mapped the fixture hostname to the local server and trusted its temporary certificate. Certificate verification remained enabled.

| Page and font | 100% document zoom | 200% document zoom |
| --- | --- | --- |
| VRT, Manrope | Both headline lines matched disk pixel for pixel. Text advances were 389.36 and 266.21 logical pixels. | Both matched disk again, at 288.53 and 197.27 logical pixels. The narrower logical viewport selected the smaller responsive headline size. |
| Trail journal, Cantarell Regular | The heading matched disk pixel for pixel with a 473.11 logical-pixel advance. | The same heading matched at the larger display size and retained its 473.11 logical-pixel advance. |

The comparison checked font file hashes in the actual glyph runs, line breaks, baselines, document rectangles and rendered RGB values inside each tested headline rectangle. The trail journal declared Cantarell under its own family name, **Trail Sans**, from `type/trail.ttf`. The comparison covered the headings. The earlier visible-image timings remain a separate measurement.

### Optional manual repeat

1. Serve the original VRT `json-browser` directory on a trusted HTTPS origin with its original font and image assets. Open the local and HTTPS copies in fresh instances of the updated release browser on the same display and set equal window sizes.
2. At Ctrl+0 and again at 200% zoom, compare **Verkehrsrecht** and **im Dialog.**. The disk and HTTPS copies should use the same letterforms and line breaks at each zoom. On a slow connection the current page stays available while the next page and its declared fonts download.
3. For an independent check, give another page a `fonts` entry pointing to its own relative `.ttf` or `.otf` file and use that family in a heading. Compare the local and HTTPS copies. Both should display the chosen face.

## Expandable sections

The eight VRT FAQ questions now use the version-1 `disclosure` element. Each declares its summary once and keeps the original answer text, links and named styles. The browser manages opening and closing independently for each question. [Format and example](../../../JSON_FORMAT.md#expandable-sections)

On 6 December 2026 a release-mode native test window on Windows display 2 (1231 × 813 client pixels) opened the local VRT page. At both 100% and 200% zoom, keyboard navigation reached **Ab wann kann ich mich anmelden?**. Enter opened the answer and it intersected the document viewport. Tab reached **Teilnahme & Anmeldung**, Shift+Tab returned to the question, and Space closed it. The next Tab reached **Was kostet die Teilnahme?**. The driver dispatched keys through the browser's keyboard handler and checked the presented layout and focus after each step.

On the same display, the [field notebook](../../../../crates/browser/tests/fixtures/section-notebook.json) retained **Keep this unsaved observation.** character for character after closing and reopening **Field notes**. Tab returned to the same editable control. A separate headless AccessKit regression covers the summary's expanded state, hidden editor and focus return. Screen-reader speech remains unverified.

### Optional manual repeat

1. In the updated release browser, open the VRT preview's `json-browser/index.json` on display 2. Press Ctrl+0. Tab to **FAQ**, press Enter, then Tab four times to **Ab wann kann ich mich anmelden?**. Repeat the Enter, Tab, Shift+Tab and Space sequence above. Press Ctrl+= four times and repeat at 200%.
2. Open the field notebook linked above. Tab to **Field notes**, press Space, then Tab into the editor and type a note. Shift+Tab to the summary, press Enter to close, and press Space to reopen. Tab into the editor and continue typing after the original note.

## Inline links in FAQ answers

The venue and registration answers each use one paragraph. Their original HTML wording, spaces, punctuation and destinations are preserved. Authors can use the same [paragraph runs](../../../JSON_FORMAT.md#inline-links-in-paragraphs) anywhere in a version-1 page.

On 6 December 2026 a release-mode native test window opened the original VRT JSON on Windows display 2 at 125% display scaling. Both link labels wrapped onto two lines at each document zoom. Tab focused each link and both fragments hit the same link. Enter on **Teilnahme & Anmeldung** focused the participation heading. Back restored the inline link. Enter on **Informationen zur Anreise** produced the original HTTPS destination, checked before the system-app handoff.

| Answer | Client width at 100% | Client width at 200% | Text copied from the answer and pasted into Find |
| --- | ---: | ---: | --- |
| Venue | 1170 px | 1170 px | `Wien. Informationen zur Anreise` |
| Registration | 645 px | 1170 px | `unter Teilnahme & Anmeldung.` |

Client height was 1000 physical pixels. Pointer selection crossed from ordinary text into the link. Ctrl+C wrote the phrase to the Windows clipboard. Ctrl+F and Ctrl+V found **1 of 1** and highlighted the phrase on both lines in all four cases. Keyboard and pointer events were dispatched inside the test window.

### Optional manual repeat

1. Open the VRT preview's `json-browser/index.json` in the updated release browser on display 2. Start at Ctrl+0 and open **Ab wann kann ich mich anmelden?** in the FAQ. Narrow the window until **Teilnahme & Anmeldung** wraps. Tab from the question to the link and press Enter. The participation heading should receive focus. Choose **Back** to return to the link.
2. Drag from **unter** through the period after **Anmeldung**. Press Ctrl+C, Ctrl+F and Ctrl+V. Expect the complete phrase and **1 of 1**. Press Escape, then repeat at 200% zoom. For the venue answer, use the other phrase in the table.

## Reusable layouts in VRT V2

V2 uses `sectionSpacing` for the padding around eight sections and `iconLabelRow` for eleven icon-and-text groups. Both wordmarks override the shared gap of 10 with 9, and the date and location rows use 8. The [named layout syntax](../../../JSON_FORMAT.md#named-layouts) is available to every version-1 document.

On 6 December 2026 a release-mode native window on Windows display 2 compared V2 before and after the conversion. All 174 element rectangles and all document frames matched at the same scroll positions from the top of the page to the bottom.

| Client size (physical pixels) | Document zoom | Document width (logical pixels) | Matching document frames |
| --- | ---: | ---: | ---: |
| 1450 × 940 | 100% | 1144 | 5 |
| 720 × 940 | 100% | 560 | 9 |
| 1450 × 940 | 200% | 564 | 18 |
| 720 × 940 | 200% | 272 | 23 |

**Optional manual repeat.** Open `json-browser/index-v2.json` from the VRT preview folder in the updated release browser on display 2. At Ctrl+0, check the header wordmark, date and location rows, and section headings in a wide window and again in a narrow one. Zoom to 200% and repeat. Each icon should stay with its label, and the eight sections should retain their shared inset. To try editing, change `layouts.sectionSpacing.padding` in a copy alongside the original and reload the copy. All eight section insets should change together.

## Page-wide font in VRT V2

V2 now sets `defaultFontFamily` to its packaged Manrope family once. Sixteen named styles keep their individual sizes, weights and spacing. Any version-1 page can use the [page-wide font setting](../../../JSON_FORMAT.md#typography).

On 6 December 2026 a release-mode native window on Windows display 2 compared V2 before and after the edit at both client widths and both zoom levels in the table above. All 174 element rectangles and all 55 document frames matched. A second page used Courier New for ordinary text, an input and a paragraph containing a link. Two labels displaying the same text selected Georgia via a named style and Arial via an inline override of that style. All four views matched a version with explicit per-element fonts, and the three label widths differed.

**Optional manual repeat.** Open the VRT preview's `json-browser/index-v2.json` in the updated release browser on display 2. Check the headline, FAQ questions and inline links at 100% and 200% zoom. To try an override, save a copy beside the original, add `"fontFamily": "Georgia"` to its `heroTitle` style, and open the copy. The headline should switch to Georgia while the FAQ continues to use Manrope.

## Reusable headings in VRT V2

The six section headings use one page-local `sectionHeading` fragment. Each instance supplies the label, title and target ID. The [fragment syntax](../../../JSON_FORMAT.md#reusable-page-fragments) also supports uses in disclosures, repeats and appended nodes.

On 6 December 2026 a release-mode native window on Windows display 2 compared V2 before and after the edit. At 720 and 1450 physical pixels wide, each at 100% and 200% zoom, all 174 rectangles and all 55 document frames matched across the page. In each view all seven header links focused their intended visible headings. Five fragment headings are header destinations, registration shares the participation target, and the skip link targets the hero. The introduction retained its original level and ID. A separate [reading shelf](../../../../examples/reading-shelf.json) displayed two book cards with independent titles, authors and IDs.

**Optional manual repeat.** In the updated release browser on display 2, open the VRT preview's `json-browser/index-v2.json`. Choose **Programm**, then use Back and choose **FAQ**. Each link should bring its heading into view. Zoom to 200% and repeat. Open the reading shelf example to see a different fragment. In a copy, remove the second card's `title` input and reload. The load error should identify the second use of `bookCard` and the missing input.

## Named colors in VRT V2

The page declares 12 [named colors](../../../JSON_FORMAT.md#named-colors) for its 35 static foreground and background fields. The registration links, resource text and the second line of the main heading use `accent`. Body headings and the footer background have separate names for their shared dark hex value.

On 6 December 2026 a release-mode native window on display 2 compared V2 before and after the conversion at 720 and 1450 physical pixels wide and 940 pixels high, each at 100% and 200% zoom. All 174 element rectangles and all 55 document frames matched. A second comparison changed only `colors.accent` from `#BF4900` to `#007F79` in a test copy. All four views showed the new RGB value in the backgrounds of **Zur Anmeldung** and **Zur offiziellen Anmeldeseite**, and in the glyphs of **im Dialog.** At 1450 pixels and 100% zoom the respective exact-color pixel counts were 7,350, 12,062 and 8,792 in each color variant.

**Optional manual repeat.** Open a copy of `json-browser/index-v2.json` saved next to the original in the updated release browser on display 2. Change `colors.accent` in the copy to `#007F79` and reload. The header registration link, the registration link in the participation section, and **im Dialog.** should all turn teal. The original page uses the conference orange.

## Linked VRT wordmarks and reading-shelf cards

Both VRT V2 wordmarks use a [link with children](../../../JSON_FORMAT.md#links-around-groups) targeting the main heading, `hero-title`. The two [reading-shelf cards](../../../../examples/reading-shelf.json) link to their respective Open Library searches.

On 6 December 2026 a release-mode native window on display 2 compared V2 at 720 and 1450 physical pixels wide and 940 pixels high, each at 100% and 200% zoom. All 55 unfocused document frames matched the original. For both wordmarks, dispatching clicks on the logo, title, subtitle and gap focused the main heading. Each wordmark contributed one Tab stop and showed the focus ring around the group. Enter activated the same target. The first label stayed on one line above the subtitle. For each shelf card, hits on its title, author and padding and activation with Enter produced the expected URL, checked before the system browser handoff.

**Optional manual repeat.** Open VRT's `json-browser/index-v2.json` in the updated release browser on display 2. Tab from **Zum Inhalt springen** to the header wordmark and press Enter. The main heading should receive focus. Repeat using the footer wordmark and click between the icon and the lettering. At 200% zoom narrow the window and check that the focus ring surrounds both pieces. In the reading shelf example, Tab through the two cards. Activating a card should open its book search with the system browser.

## Broken section links

The [section link author check](../../../JSON_FORMAT.md) runs on every parsed page. Both the local validator and the browser inspector report the link location, label when available, and missing or non-heading target. A repeat template is checked once in its own row scope.

On 6 December 2026 a temporary copy of VRT V2 used `participaton-title` in the closed FAQ answer **Ab wann kann ich mich anmelden?**. The validator exited 0 with one warning naming **Teilnahme & Anmeldung** and suggesting `participation-title`. The release-mode native browser rendered that warning under **Inspect state** in a 1450 × 940 window on Windows display 2. Restoring the original spelling in the copy and reloading cleared the inspector warning. Both the corrected page and a separate two-row page passed the CLI check without warnings. The two-row page also showed no inspector warning on display 2, and activating each row’s link resolved to the heading in that row.

**Manual repeat.** Save a copy of VRT V2 alongside its assets. In the FAQ inline link labeled **Teilnahme & Anmeldung**, change `participation-title` to `participaton-title`. Run `json-browser --validate` with the copy’s path, then open the copy and choose **Inspect state**. Both should identify the FAQ link and suggest the original ID. Restore the spelling, save, reload, and run validation again. The warning should clear in both places.

## Child content in the FAQ and reading shelf

On 7 December 2026 all eight VRT V2 questions moved to a single `faqItem` disclosure fragment. Each use supplies the question and its original answer nodes. Expanding those eight uses reproduced the previous JSON structure, wording and destinations exactly. The [reading shelf](../../../../examples/reading-shelf.json) uses the same [child slot](../../../JSON_FORMAT.md#fragments-with-child-content) after a fixed heading in each linked card. Both pages passed CLI validation without warnings.

A release-mode driver opened both edited files in a native Windows window on display 2 (1150 × 860 client pixels). At 100% and 200% zoom it dispatched key presses and releases through the browser and checked the focused node and expanded state after redrawing. Tab from the FAQ heading reached all eight questions in order. Enter opened each answer and Space closed it. All five inline links were reachable with Tab and Shift+Tab returned to the question. Programme, participation and publications landed on their respective headings. Back restored the originating link each time. The venue URL, email recipient and both Open Library search URLs matched the requests produced by Enter before the system-app handoff. Tab moved directly between the two shelf cards and Shift+Tab returned to the first. Receiving apps and screen-reader speech were outside this check.

**Optional manual repeat.** Open the VRT preview's `json-browser/index-v2.json` in the updated browser. Tab to **FAQ**, press Enter, then Tab through the questions. On **Ab wann kann ich mich anmelden?**, press Enter to expand, Tab to **Teilnahme & Anmeldung**, and Enter to reach the participation heading. Choose **Back**, then Shift+Tab to return to the question and Space to collapse it. Open the reading shelf, Tab to **The Waves**, Tab to **Kindred**, and Shift+Tab back. Pressing Enter on either card should open its matching Open Library search in the default browser. Repeat at 200% zoom if desired.

## Editor completion and shared content width

On 7 December 2026 the version-1 editor schema was checked with the installed VS Code JSON language server over its stdio protocol. The trial selected suggested properties to add a ninth linked FAQ answer and a third reading-shelf card in temporary copies. Completion offered descriptions for `target`, `href` and `external`, fragment `props` and caller `children`, plus `$children` inside the card definition. The server flagged a misspelled field and two destinations in an unsaved link. The completed copies and all 21 repository example pages passed editor diagnostics and `--validate`. The two VRT pages passed using their folder-local settings. The trial exercised the editor service headlessly.

The delivered V2 page uses `layouts.contentWidth.maxWidth` for the header and eight section interiors. Comparing the complete page structures after resolving named layouts gave an exact match with the preceding V2 file. This check covered layout declarations. Native rendering was last exercised in the preceding child-content trial.

**Optional manual repeat.** Open the VRT preview's `json-browser` folder in VS Code. In a copy of `index-v2.json` named `trial.page.json`, remove the `target` field from an inline FAQ link. Press Ctrl+Space inside the link object to see the three destination choices. Restore `target`, then add `external` to see the conflict diagnostic before saving. Remove the extra destination and run `json-browser --validate trial.page.json`. The page should validate without warnings. [Setup for another project](../../../JSON_FORMAT.md#editor-completion)

## V3 authoring trial

On 7 December 2026 a separate VRT preview page added a persistent conference checklist and exercised the features shipped on 6–7 December. The report records the JSON patterns that reduced duplication, five points of authoring friction, native and headless checks, and steps to try the workflow in a copy. [V3 authoring report](V3-Authoring-Report.md)
