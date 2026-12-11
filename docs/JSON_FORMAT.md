# JSON document format (version 1)

Documents use `"version": 1`. See [a simple page](../examples/simple-page.json) for text and layout, [the counter](../examples/hello.json) for a button action and [the task manager](../examples/task-manager.json) for a larger application. The parser rejects other versions and all unspecified fields, element types, actions and expression operators.

Start with the [first-application tutorial](FIRST_APPLICATION.md) for copy/run/edit/
reload/error recovery, or [reading-journal.json](../examples/reading-journal.json)
for a small persistent collection app. Run `json-browser --validate FILE.json`
to use this same parser/validator on one local file without starting the browser.
It prints an advisory warning for each broken section link. Warnings also appear in the browser under **Inspect state**.
Exit 0 accepts grammar, 1 rejects content/read failures, and 2 rejects command or
source misuse. It does not fetch URLs/resources, instantiate an Engine, open
storage or execute guests. Runtime behavior and host/package authorization need
separate checks. Document version 1 is distinct from snapshot, package-manifest
and WIT versions; see the [compatibility policy](../CONTRIBUTING.md#issues-pull-requests-and-compatibility).

For a local page, run `json-browser --validate --assets FILE.json` before sharing the folder. It checks local images, fonts, linked documents and PDF/calendar files, including references in closed disclosures, repeat templates and append actions. A missing file reports its JSON property and resolved path and exits with status 1. For a path supplied through a fragment input, the diagnostic identifies the caller's prop. This check skips network and email destinations. It checks image and font files for presence, and applies the browser's usual PDF/calendar checks.

Document scrolling, the right-hand scrollbar and page-navigation keys are browser presentation, with no JSON configuration or application state. The browser reserves a fixed gutter, clamps after content/viewport changes and retains existing editor/select key precedence. See the [controls](../README.md#controls-and-document-lifecycle) and [P1.1 evidence/manual repeat](planning/finished/p1-developer-preview/P1.1-Document-Scrolling.md).

Ctrl+F searches the displayed text of the current document, including control labels and editor values. Offscreen text participates. Content hidden by a visibility binding becomes searchable when shown. Find uses the current evaluated text after edits or other actions. The query and highlight belong to the browser. Every document supports this shortcut without a declaration.

Open/Ctrl+O is also browser-owned. Applications cannot invoke the native file picker or gain local file authority by declaring an action. A user-selected file follows the same validation/transactional navigation rules as an explicitly entered local address.

## Editor completion

Open the repository folder in VS Code to get completions in the example pages and in files named `*.page.json`. Inside a link, press Ctrl+Space to see `target` for a heading on this page, `href` for another JSON document, and `external` for a destination opened by the system. The same choices appear inside paragraph links. A fragment use offers `use`, `props` and `children`. Its definition offers `$prop` in scalar fields and `$children` in child lists.

For a separate project, copy the [version-1 schema](../schemas/page-v1.schema.json) to `schemas/page-v1.schema.json` in that project. Add this entry to `.vscode/settings.json` and open that folder in VS Code. Adjust `fileMatch` to the names you use. For example, `/index-v2.json` matches a VRT page at the workspace root.

```json
{
  "json.schemas": [
    {
      "fileMatch": ["**/*.page.json", "/index-v2.json"],
      "url": "./schemas/page-v1.schema.json"
    }
  ]
}
```

The association lives in the editor settings. Keep the page in ordinary version-1 JSON. The schema provides field names, types and structural diagnostics while typing. The names of individual fragment props and heading IDs come from your page. Run `json-browser --validate FILE.json` to check those names, expanded child content, and state references. [VS Code schema mapping](https://code.visualstudio.com/docs/languages/json#_mapping-to-a-schema-in-the-workspace)

The optional **JSON Browser Fragment Inputs** VS Code extension reads the current editor buffer. In a fragment use, put the cursor inside `props` and press Ctrl+Space. The suggestions come from the selected definition's `$prop` placeholders. Unknown and missing props appear in Problems as you edit. Changing the definition updates every use in that document.

Install the local `json-browser-fragments.vsix` using **Extensions → Install from VSIX…**. To build it from source, run these commands from [the extension directory](../editors/vscode-fragments/package.json).

```sh
npm ci
npx --yes --package=@vscode/vsce@4.1.1 vsce package --allow-missing-repository --skip-license
```

Contributors can run the completion regression in a VS Code extension-host window. From the extension directory, pass its absolute path to `code --extensionDevelopmentPath` and the absolute path of [test.js](../editors/vscode-fragments/test.js) to `--extensionTestsPath`.

## Document

The optional [component pilot](../experiments/component-pilot/README.md) mounts
host-authorized guests into ordinary containers. Its descriptors, property maps,
events and candidate paths belong to a separate host grant, not version-1
application JSON. Active mounts constrain mapped scalar keys across actions,
API commits and persistence restoration; invalid writes reject atomically and
removal releases those constraints. Grammar-only validation does not check a
pilot grant, actual WIT or runtime domain admission.

Required fields: `version` (integer 1), `title` (string), `root` (single node). Optional `state` holds an object and defaults to `{}` when omitted, so static documents need no state field. Explicit `state: null` and other non-object values are rejected. State keys must be nonempty; ordinary values are string, number or boolean. Optional `collections` declares the state keys containing arrays of flat records (see M6.3 below). Undeclared arrays, standalone object/null values and nested records are unsupported. Keys are literal top-level names; no dotted-path interpretation exists. State/action references must name existing keys, including when state is omitted.

## Persistent application state (M12)

Optional `persist` is an array of at most 64 unique existing state/collection names, for example `"persist": ["tasks", "name"]`. Omission or `[]` disables persistence. Explicit null, duplicate/unknown names and non-array values reject. Selection is at whole-key granularity; a selected collection includes all its records/fields. Request `loading` and `error` keys cannot be persisted, including in hidden/append/repeat content. Runtime nodes, subscriptions, presentation, browser history, pending jobs and extension grants are never serialized.

```json
{"type":"button","text":"Reset local data","onClick":{"action":"resetpersisted"}}
```

`resetpersisted` has no other fields and requires a nonempty persist declaration. The browser validates authored selected defaults, removes this document's snapshot, then restores those defaults through the ordinary atomic state-write path. Unselected state remains unchanged; surviving keyed runtime/Taffy IDs and exact subscriptions remain. Failure preserves live state and reports status. Reset rejects while this engine has a pending API request, calculation or component event, preventing a late completion from undoing it. It does not reset the server.

The browser owns the store and chooses SHA-256 filenames from source identity. Local identity is the absolute path with lexical `.`/`..` normalization and ASCII case folding on Windows; symlinks and non-ASCII case aliases are not canonicalized. HTTPS identity is normalized origin (including effective port) plus URL path; query variants intentionally share state. Distinct origins/paths have separate snapshots. Embedded documents have no storage identity. Documents cannot supply a storage directory or another application's identity.

On startup and successful reload/navigation, saved values must have exactly the current selected keys and satisfy existing scalar types, input/textarea character constraints and full collection schemas/unique keys. Validation precedes saved-state mutation and repeat allocation; values commit together through existing selective updates before presentation is built. Missing, corrupt, oversized, unsupported-version or incompatible data leaves all authored defaults intact and displays an explanatory window-title status. Merely opening/closing such a document does not overwrite its file.

A collection can list newly added fields in `restoreDefaults`, for example `"restoreDefaults":["pagesRead"]`. Restore fills missing listed fields from their declared defaults before validating the complete snapshot. Existing values, other required fields and authored or API records still undergo full validation. Restore bounds the total added data across records.

Only committed, changed selected values advance the persistence revision. Same-value or unselected writes schedule nothing. Saves coalesce until 250 ms after the last observed selected change; successful document replacement and normal exit flush even a change not yet observed by the timer. Navigation/reload flushes the old instance before loading the destination's selected values. A save failure blocks replacement, keeps live edits and the previous file, reports title/stderr status, and retries on a later selected change, transition or close. Close still exits after a failed final attempt. Reset clears pending saves so an old debounce cannot recreate its snapshot.

Files use a version-1 envelope containing document identity and selected state, bounded to 2 MiB including metadata. Saving serializes through a bounded writer, writes/syncs/closes a new same-directory temporary file and atomically renames it over the target. Failure never deletes the old target as a fallback; ordinary errors clean up temporary files. The byte bound is per file, not a global store quota. Crashes can leave temporary files; abrupt termination/power loss and simultaneous processes have no recovery/locking guarantee. Last successful writer wins.

Default folders: Windows `%LOCALAPPDATA%\JSON Browser\state`; macOS `~/Library/Application Support/JSON Browser/state`; Linux `$XDG_DATA_HOME/json-browser/state` or `~/.local/share/json-browser/state`. Host environment `JSON_BROWSER_DATA_DIR` overrides the folder; empty/unavailable paths produce status rather than silently choosing another location. Serialization and bounded local file I/O are synchronous on the state owner; slow storage can pause native interaction. No database, encryption, cloud sync or executable-state restore is provided. See the [M12 manual checklist](planning/finished/m8-m13-application-features/M12-Persistent-Application-State.md).

## Reusable page fragments

Define an ordinary node once under `fragments`. In its definition, `{"$prop":"title"}` takes the value of the `title` input at each use. This example creates two separate headings.

```json
{
  "version": 1,
  "title": "Reading shelf",
  "fragments": {
    "bookTitle": {
      "type": "text", "headingLevel": 2,
      "id": {"$prop": "headingId"}, "text": {"$prop": "title"}
    }
  },
  "root": {
    "type": "container",
    "children": [
      {"type": "fragment", "use": "bookTitle", "props": {"title": "The Waves", "headingId": "waves"}},
      {"type": "fragment", "use": "bookTitle", "props": {"title": "Kindred", "headingId": "kindred"}}
    ]
  }
}
```

Placeholder names define the required inputs. Each use supplies exactly those names in `props`, with string, number or boolean values. A placeholder replaces a whole value. The receiving node field determines its type. A fragment with no inputs can omit `props`. Names are case-sensitive and local to the page. The [reading shelf example](../examples/reading-shelf.json) uses the same approach for whole cards.

Use a fragment at the root, in a container or disclosure, as a repeat template, or as the node of an append action. Its body can use ordinary bindings, styles and layouts. Keep each fragment definition self-contained: fragment uses inside another definition are unsupported. The browser bounds the total expansion before creating runtime nodes. Expanded IDs follow the same scope rules as handwritten IDs. Pass distinct IDs when several headings need independent link targets.

### Fragments with child content

Put `{"$children": true}` in a fragment's child list where the caller's nodes belong. For example, a page can define the following `fragments` object.

```json
{
  "faqItem": {
    "type": "disclosure",
    "summary": {"$prop": "question"},
    "layout": {"padding": 10},
    "children": [{"$children": true}]
  }
}
```

Each use supplies its own answer:

```json
{
  "type": "fragment", "use": "faqItem",
  "props": {"question": "When does registration open?"},
  "children": [
    {"type": "paragraph", "runs": ["In April. See ", {"text": "Registration", "target": "registration"}, "."]}
  ]
}
```

A definition can have one child slot in the `children` of a container, disclosure or group link, including a nested one. Fixed siblings before and after the slot retain their order. A use with a slot requires a `children` array. Use `[]` for zero supplied children when the resulting node accepts an empty list. Omit `children` when the definition has no slot. Caller-supplied nodes can include fragment uses, bindings and links. They follow the same scope, validation and keyboard behavior as nodes written directly in that position. The [reading shelf](../examples/reading-shelf.json) puts the book title before the slot and supplies the author as card content.

## Nodes

Every node type in the table also accepts one optional `styleRef` naming a [document style](#named-styles).
Containers, repeats, disclosures and links with children also accept `layoutRef` naming a [document layout](#named-layouts).

| Type | Required fields | Optional fields |
| --- | --- | --- |
| `container` | `type`, `children` array | `id`, `layout`, `style`, `bindings`, `headingLevel`, heading `label` |
| `text` | `type`, `text` expression | `id`, `style`, `bindings`, `headingLevel` |
| `paragraph` | `type`, `runs` array of strings and inline links | `id`, `style`, `bindings` |
| `link` | `type`, either a `text` expression or `children` with an accessible `label`, and exactly one of `href` (document path), `target` (heading ID) or `external` (system app destination) | `id`, `style`, `bindings`; links with children also accept `layout` and `layoutRef` |
| `button` | `type`, `text` expression, `onClick` action | `id`, `style`, `bindings` |
| `disclosure` | `type`, literal `summary`, `children` array | `id`, `open`, `layout`, `style`, `bindings` |
| `input` | `type`, `value` direct string state binding | `id`, `style`, `bindings`, literal `label` |
| `number` | `type`, `value` direct nonnegative integer state/item binding | `id`, `style`, `bindings`, literal `label` |
| `textarea` | `type`, `value` direct string state/item binding | `id`, `style`, `bindings`, literal `label` |
| `checkbox` | `type`, literal `label`, `value` direct boolean binding | `id`, `style`, `bindings` |
| `select` | `type`, literal `label`, `value` direct string binding, `options` array | `id`, `style`, `bindings` |
| `image` | `type`, literal `source`, numeric `width` and `height` | `id`, `style`, `bindings`, `responsive`, `fit` (`contain` or `cover`), literal `alt` |
| `repeat` | `type`, `collection` name, `template` node | `id`, `layout`, `style`, `bindings` |

`id` is a nonempty unique author string (or omitted/null). It is never the runtime NodeId. Repeat-template IDs have their own local scope for each repeat/key. Children retain authored order. Leaf nodes cannot have children or layout. Repeat nodes use container layout and take their child order from the collection.

Container `layout`: `direction` is `column` (default), `row` or `grid`; `gap` and `padding` are nonnegative finite numbers in logical pixels (default 0). Rows and columns use Taffy Flexbox. Grids use Taffy Grid. The root fills the viewport width (an image root retains its explicit size up to viewport width); height follows content. Text wraps at available content width. Buttons align at the start with intrinsic width bounded by the container, 10 logical pixels of padding and a 6-pixel corner radius.

Rows automatically wrap children onto additional lines in authored order when their minimum content widths and gaps no longer fit. The same `gap` separates items and lines. Text and containers share each line's remaining width; buttons keep their intrinsic width where possible. All children are bounded by their container width, and a label wider than a full line can break within a word. Columns retain complete content height, so following nodes move below the wrapped rows. No new JSON field is required. Fixed-size text keeps its authored size; a viewport must still accommodate the authored horizontal padding and at least one glyph to display text fully.

#### Row groups and vertical alignment

Set `alignItems` to `"top"`, `"center"` or `"bottom"` on a row to align its direct children vertically within each line. For an icon and label, place both inside a nested row with `keepTogether: true`. The outer row moves the group to the next line if its natural width fits there. When the whole line is too narrow, the label wraps beside the icon. Leave enough width for the icon, gap and at least one glyph.

```json
{
  "type": "container",
  "layout": { "direction": "row", "alignItems": "center", "gap": 12 },
  "children": [
    {
      "type": "container",
      "layout": { "direction": "row", "keepTogether": true, "alignItems": "center", "gap": 8 },
      "children": [
        { "type": "image", "source": "assets/task-icon.png", "width": 32, "height": 32 },
        { "type": "text", "text": "My tasks" }
      ]
    },
    { "type": "link", "text": "Help", "href": "task-manager-help.json" }
  ]
}
```

These row options are independent. Omitting them keeps ordinary wrapping and the existing per-node alignment. A group adds no keyboard stop. Its buttons and links retain their authored focus order. [Working task toolbar](../examples/task-manager.json)

#### Named layouts

Define a layout once in the document's optional `layouts` object. Use `layoutRef` wherever a node accepts `layout`. For example:

```json
{
  "version": 1,
  "title": "Field guide",
  "layouts": {
    "sectionSpacing": { "padding": 32 },
    "iconLabelRow": { "direction": "row", "gap": 10, "keepTogether": true, "alignItems": "center" }
  },
  "root": {
    "type": "container", "layoutRef": "sectionSpacing",
    "children": [
      { "type": "container", "layoutRef": "iconLabelRow", "layout": { "gap": 6 }, "children": [
        { "type": "image", "source": "calendar.svg", "width": 20, "height": 20 },
        { "type": "text", "text": "18 October" }
      ] }
    ]
  }
}
```

The row keeps its shared alignment and uses a six-pixel gap. Inline properties override the named values individually. Names are case-sensitive and local to the document. Each definition must be a valid layout on its own, and the merged layout must also be valid. A reference on a disclosure arranges its body. References work in repeat templates and appended subtrees, including inside confirmation actions. Existing inline layouts keep their behavior.

#### Responsive layout

Use `layout.maxWidth` to cap a container in logical pixels. A capped page root or child of a column is centered. To keep a section background full width, put the cap on an inner container.

A grid places children in authored order, left to right and then on the next row. Supply 1–16 positive finite relative column weights. For example, `{"direction":"grid","columns":[2,1],"gap":16,"stackAt":600}` splits available width two to one after the gap. At or below 600 logical pixels it uses one column. The breakpoint uses the document viewport after zoom and the scrollbar gutter. The same layout works on a repeat.

M4 adds vertical scrolling of the whole document through the native mouse wheel/trackpad, automatically when content exceeds viewport height. This adds no JSON field, action or state key. The root keeps its full content height (including padding); presentation stores a separate offset clamped between zero and content height minus viewport height. Resizing/reflowing, changing text or removing content reclamps it; appended content preserves the current offset rather than automatically following the bottom. Painting and pointer input clip to the viewport and apply the same offset. Nested/horizontal scrolling, scrollbars and animations are unsupported. See [scrolling.json](../examples/scrolling.json).

### Links around groups

To turn an existing container into a link, change its `type` to `link`, give it a `label` that describes the destination, and add `href`, `target` or `external`. Keep its layout and children.

```json
{
  "type": "link", "href": "guide.json", "label": "Open the field guide",
  "layout": { "direction": "row", "keepTogether": true, "alignItems": "center", "gap": 8 },
  "children": [
    { "type": "image", "source": "guide.svg", "width": 24, "height": 24 },
    { "type": "text", "text": "Field guide" }
  ]
}
```

The whole rectangle, including gaps and padding, activates one destination. Tab focuses the group once, and Enter activates it. Children keep their own text and image styles. A group requires at least one child at load time. Use non-interactive content inside it. The validator reports nested controls, disclosures and inline links at their location, including inside fragments and repeat templates. The [reading shelf](../examples/reading-shelf.json) uses the same feature for linked cards.

### Section navigation

A link with `target` moves to a heading within the current document. Give the heading an `id` and a numeric `headingLevel` from 1 to 6. A text heading gets its accessible name from its evaluated text. For a heading spanning several styled children, put `headingLevel` and a single-line accessible `label` on their container. Heading levels carry meaning independently of the visual style.

The author check resolves targets on plain links, linked groups and inline paragraph links after fragment expansion. It checks each repeat template once, even for an empty collection, and looks up row IDs before page IDs. Closed disclosures, conditionally hidden headings and headings declared in append actions count as possible destinations. The check reports missing IDs and IDs belonging to ordinary elements, with the link location and a spelling suggestion when available. Warnings preserve exit code 0 for a valid page. Reload after editing to refresh the inspector.

```json
{
  "version": 1,
  "title": "Field guide",
  "root": {
    "type": "container",
    "children": [
      { "type": "link", "text": "Skip to field notes", "target": "notes" },
      { "type": "text", "id": "notes", "headingLevel": 2, "text": "Field notes" }
    ]
  }
}
```

Click the link or press Enter while it has focus. The browser aligns the heading with the top of the document viewport, up to the maximum scroll offset, and moves keyboard and accessibility focus there. Tab continues to the next control in reading order. Shift+Tab goes to the preceding control. Headings are skipped during ordinary tabbing. Following a section link adds one history entry. Back restores the originating link and reading position. Forward returns to the destination. Both keep the same live document, including edits and expanded sections. If the saved node has disappeared or become hidden, the browser restores the saved scroll offset within the current page bounds. Ordinary focus actions, scrolling and Find results add no section history. The target ID is literal. In a repeat, the current row is searched first and then the document. An unavailable, hidden or non-heading destination causes no jump.

### Inline links in paragraphs

```json
{
  "type": "paragraph",
  "runs": [
    "Den aktuellen Stand finden Sie unter ",
    { "text": "Teilnahme & Anmeldung", "target": "participation-title" },
    "."
  ]
}
```

The strings and link labels form one paragraph in authored order. Include spaces and punctuation exactly where they should appear. Each link has a literal, nonblank, single-line `text` label and exactly one destination. Use `target` for a heading ID, `href` for another document, or `external` for a system-app destination. The same destination rules apply as for standalone links.

The paragraph controls typography and wrapping. A link can span several lines and still takes one Tab stop. Enter or a click opens it. Dragging selects paragraph text in either direction, including across link boundaries. Ctrl+C copies the selected text and Ctrl+F finds phrases across those boundaries.

### External links

Use `external` on a link to hand a destination to the system when the reader activates it. Any version-1 JSON page can use these forms.

```json
[
  { "type": "link", "text": "Register", "external": "https://example.org/register" },
  { "type": "link", "text": "Read the programme", "external": "https://example.org/download/52" },
  { "type": "link", "text": "Email the organizer", "external": "mailto:events@example.org" },
  { "type": "link", "text": "Add to calendar", "external": "downloads/meeting.ics" }
]
```

These four nodes can go in a container’s `children` array. HTTPS destinations open in the default browser, including PDF downloads, queries and fragments. The browser’s settings determine how a download is displayed. A `mailto:` destination accepts a single plain recipient with no headers. The mail app opens a draft.

Relative PDF and ICS resources use forward slashes. In a local page the resource must exist under the page’s directory and have a matching file signature. For a hosted page the browser resolves the resource against the page URL and hands that URL to the system. Absolute file paths, parent traversal and other file types or schemes are rejected.

Click or focus the link and press Enter. The JSON page keeps its state, scroll position and history. The receiving app handles viewing, sending or importing. If the system reports a failure, JSON Browser displays the reason above the live page.

### Typography

All nodes accept `style`. Text uses the system default face at 16 logical pixels unless the author supplies typography. Colors are opaque `#RRGGBB`, case-insensitive hex. Omitted/null colors select defaults: dark text, white button text, blue button background, white input background and transparent container/text backgrounds over an off-white page. Background covers the computed node rectangle. Text styles apply to the node's own text, including a select's options. Children use their own styles.

| Typography property | Value |
| --- | --- |
| `fontFamily` | One literal family name, either installed or declared in `fonts`. Parley uses fallback faces for unavailable system families or missing glyphs. |
| `fontSize` | Positive finite size in logical pixels. |
| `fluidFontSize` | On a text element, choose a size from the viewport width. For example, `{"min":32,"max":72,"viewportPercent":6}` uses 6% of document width, clamped to 32–72 logical pixels. For different width ranges, use an array of up to 16 such objects. Give each except the last an increasing, inclusive `upTo` width. The last covers wider viewports. |
| `fontWeight` | Integer 1–1000. The shaper matches an available face or the weight axis of a variable font. |
| `lineHeight` | Positive finite multiplier of the font size. Omission uses the face's normal line metrics. |
| `letterSpacing` | A finite number adds logical pixels between letters. An object such as `{"em":-0.067}` scales spacing with the effective font size. Negative values tighten spacing. |

Set the optional document field `defaultFontFamily` to choose one family for page text, inline links, and controls, including dropdown options. Use an installed family name or an alias declared in `fonts`. An explicit inline `fontFamily` takes precedence over a named style, which in turn takes precedence over the page default. Omitting the page default uses the browser's usual system fallback.

A local document can carry its own typeface. For example:

```json
{
  "version": 1,
  "title": "Conference",
  "fonts": { "Manrope": "assets/fonts/manrope-latin.ttf" },
  "defaultFontFamily": "Manrope",
  "styles": {
    "heroTitle": { "fontSize": 63, "fontWeight": 800,
      "lineHeight": 1.01, "letterSpacing": -4.221, "color": "#25313C" }
  },
  "root": { "type": "container", "children": [
    { "type": "text", "styleRef": "heroTitle", "text": "Verkehrsrecht" },
    { "type": "text", "styleRef": "heroTitle", "style": { "color": "#BF4900" }, "text": "im Dialog." }
  ] }
}
```

Place the corresponding font file alongside the document at the indicated relative path. The optional top-level `fonts` map accepts up to eight family names and one single-face TrueType or OpenType file per family, including variable fonts. The combined limit is 8 MiB per document. Local font files must be regular files inside the document directory. Paths use forward slashes and exclude absolute paths and dot segments. Missing or unreadable declared fonts reject the candidate document. The grammar checker validates declarations, while opening the document also checks the files. The same declaration works from disk and over HTTPS. On the server, keep the same relative directory layout and serve uncompressed TrueType or OpenType files with `font/ttf` or `font/otf`. The browser also accepts `application/font-sfnt` and `application/octet-stream` and checks the actual font data. It fetches fonts from the document’s exact origin before displaying the page. Each request uses the browser’s 10-second timeout, TLS and destination checks, and redirect policy. Explicit loopback development uses its authorized origin. Pages can also select installed families without packaging a font.

### Named colors

Define colors once in the document's optional `colors` object. Use a name directly in either `color` or `background` in a named style or an inline `style`.

```json
{
  "version": 1,
  "title": "Registration",
  "colors": { "accent": "#BF4900" },
  "styles": { "register": { "color": "#FFFFFF", "background": "accent" } },
  "root": { "type": "container", "children": [
    { "type": "text", "text": "Open for registration", "style": { "color": "accent" } },
    { "type": "link", "text": "Register", "href": "registration.json", "styleRef": "register" }
  ] }
}
```

Each name maps directly to a literal `#RRGGBB`. Names are case-sensitive, must contain a non-whitespace character, and cannot start with `#`. A page can give the same hex value two names when the roles should be editable independently. Inline colors override named styles per property, and inline `null` restores the element's default. Dynamic color bindings continue to use literal hex values in their expressions.

### Named styles

Define reusable styles in the document's optional `styles` object. Set `styleRef` on a node to use one of them. Names are case-sensitive, must contain a non-whitespace character, and belong to that document.

```json
{
  "version": 1,
  "title": "Library",
  "styles": { "heading": { "fontSize": 22, "color": "#174A7E" } },
  "root": {
    "type": "container",
    "children": [
      { "type": "text", "text": "Books", "styleRef": "heading" },
      { "type": "text", "text": "Notes", "styleRef": "heading", "style": { "color": "#334455" } }
    ]
  }
}
```

Both headings use size 22. The Notes heading overrides only the text color. Named styles accept the same typography, color and background fields as inline styles. An explicit inline `null` color or background restores the node type's default for that property. A dynamic `bindings.color` or `bindings.background` takes precedence over its static value.

References also work in repeat templates and in nodes supplied by an `append` action. Validation checks every definition, including unused styles, and reports the node path for a missing reference. Earlier browser builds reject documents that use these new fields.

## Expandable sections

```json
{
  "type": "disclosure",
  "summary": "Field notes",
  "children": [
    { "type": "textarea", "label": "Observation", "value": { "state": "observation" } }
  ]
}
```

Declare `observation` as a string in document state for this example. Each section starts collapsed unless it sets `"open": true`. Click its summary or focus it with Tab and press Enter or Space. The summary is a nonempty, single-line string. The browser supplies the indicator and exposes the expanded state to assistive technology. Open sections operate independently, including inside keyed repeats.

Collapsed children keep their edits and bindings. They leave the layout, Tab order, Find results and accessibility tree until reopened. A fresh document load uses the authored initial state. `layout` arranges the body, while `style`, `styleRef` and color/background bindings style the summary. A visibility binding hides the whole section. An enabled binding controls summary activation. A `focus` action targeting the disclosure ID focuses its summary, and an `append` targeting that ID adds to its body.

## Checkbox and select (M13.1)

```json
{"type":"checkbox","label":"Completed","value":{"state":"done"}}
```

```json
{"type":"select","label":"Priority","value":{"item":"priority"},"options":[{"value":"normal","label":"Normal"},{"value":"high","label":"High"}]}
```

`value` must be a direct reference to an existing boolean (checkbox) or string (select) state key, or a mutable field of that type inside a repeat. Item keys, expressions and literals are rejected. These controls have no `onClick` action: user changes write the bound value through existing validated state/field mutations. Labels are required literal nonempty single-line strings, at most 256 UTF-8 bytes. Checkbox shows its label and check mark; select shows its label and the chosen option label. Dynamic labels/options, multi-select, option groups and per-option disabling are unsupported.

Select `options` contains 1–64 objects with exactly `value` and `label`. Both are nonempty single-line strings of at most 256 bytes; values must be unique. Initial state, schema defaults and every current record must name a listed option. Host writes, API responses and persisted restoration enforce membership for live controls and repeat templates, including empty repeats, before mutation or allocation. Multiple selects sharing a destination must accept its value in every control. Removed controls release their subscriptions/constraints. Deferred append payloads validate on admission but constrain writes only once instantiated; a later append fails if its current data no longer fits.

Controls support `bindings.visible`, `enabled`, `color` and `background` and follow ordinary hidden/disabled hit/focus rules. Checkbox changes repaint without reshaping its unchanged label; changed select labels reshape just that node. Surviving runtime/Taffy IDs persist. Tab/Shift+Tab include enabled visible controls in authored order. Enter/Space toggle a checkbox once on release; repeat key events do not toggle again. Pointer press/release must hit the same control, including its label.

Enter/Space opens a focused select; pointer activation opens it too. While closed, Up/Down and Home/End choose immediately, clamped at the ends. While open, those keys move the highlighted candidate without writing state; Enter/Space commits once on release and Escape cancels while retaining focus. Clicking the same option on press/release commits it. Tab/focus loss and outside clicks dismiss without committing; outside clicks are consumed, avoiding activation behind the popup. The popup draws within the document viewport above content, prefers space below/above the control, and shows up to eight rows. Arrow/Home/End navigation and wheel input move through longer lists; wheel input while open changes only the candidate. Popup labels are single-line and clipped to its width. No type-ahead, scrollbar or OS widget is used.

Changing the bound value externally, hiding/disabling/removing the control, explicit document replacement, viewport resize or document scrolling discards the popup and its held activation. Popup candidates, focus and option paragraphs are presentation data, never persisted or added to runtime/Taffy trees. Tiny viewports may clip even one option row. Native roles, labels, values and popup options are exposed through M13.3 below.

See [controls.json](../examples/controls.json), the task manager's completion/priority fields and the [M13.1 manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.1-Checkbox-and-Select.md). The task manager adds `priority` (`low`, `normal`, `high`, default `normal`) to its task schema and reference API. Older M12 task snapshots lacking this field fall back to authored defaults with status; no migration is added.

## Static images and icons (M10)

```json
{"type":"image","source":"assets/task-icon.png","width":32,"height":32,"fit":"contain"}
```

`source` is a nonempty literal path or HTTPS URL, at most 4096 UTF-8 bytes, using the navigation syntax restrictions. Expressions are unsupported. Width and height are required positive finite logical-pixel sizes, each at most 16384. With `"responsive": true`, the box fills its available width and its height follows the authored width-to-height ratio, including while the image is loading. For example, a 450 by 300 box becomes 600 by 400 in a 600-pixel column. By default the image box retains its height and requested width up to its container width; it does not grow into spare row space. `contain` (default) centers the full image inside the box; `cover` centers and clips it to fill the box. Both preserve the decoded aspect ratio. An optional background fills unused space. Images do not take keyboard focus. Visibility/background bindings use the existing property rules; `color` and `fontSize` do not tint or resize images.

Static PNG, JPEG and WebP are decoded outside the UI thread, including alpha premultiplication and orientation metadata. APNG, animated WebP and GIF are unsupported. Small raster icons use the same image node. See [images.json](../examples/images.json) and the [task manager](../examples/task-manager.json).

Local documents use local images, resolving relative paths against the document's directory. HTTPS documents use only same-origin HTTPS images (same scheme, host and effective port), resolving relative URLs against the document URL. Embedded documents have no image source base. Local-to-HTTPS image requests are unsupported. Images inherit M8 certificate, public destination/DNS, credential, fragment, redirect and proxy restrictions. Responses must have `image/png`, `image/jpeg`, `image/webp` or `image/svg+xml` Content-Type; compressed HTTP bodies are rejected. Format decoding also validates the actual bytes.

Raster sources are limited to 8 MiB, 4,194,304 decoded pixels and 8192 pixels per dimension. HTTPS requests time out after 10 seconds. Each document retains at most 128 literal source entries (including failures) and 32 MiB of shared raster pixels and vector geometry. Identical source strings share one load/decode while referenced; aliases are separate cache keys. One background request runs at a time. The browser requests images that intersect the current document viewport first, including partially visible images. It breaks ties in document order, then loads offscreen images in document order and finally images hidden by visibility bindings. Scrolling, resizing, zooming or jumping to a section changes the priority of the next request. An in-flight request runs to completion. Pages get this behavior automatically. A full cache leaves excess images as placeholders; it does not evict live images or retry failures automatically. Removing the last referencing node releases its entry/pixels; successful reload/navigation starts a new cache. Failed document loading preserves the live cache.

Loading, failed, rejected and excess images use the same stable gray placeholder box. Image completion only repaints: runtime/Taffy IDs, expressions, layout and text shaping remain unchanged. Errors go to stderr; debug presentation logs include image attempts, successful decodes and retained bytes. HTTP/source/decode failures never replace the document or mutate state.

### Static SVG

```json
{"type":"image","source":"assets/diagram.svg","width":120,"height":90,"fit":"contain","alt":"Two intersecting routes"}
```

SVG uses the same sizing, alt text, source permissions and cache lifetime as other images. The browser draws vector paths at the current display scale and document zoom. Local files and same-origin HTTPS responses can both provide an SVG.

Use an uncompressed UTF-8 SVG with the SVG namespace. This first version supports paths, rectangles, circles, ellipses, lines, polygons, polylines, groups, transforms and view boxes. Use presentation attributes for solid fills and strokes, even-odd fills, fill/stroke opacity, stroke width, caps and joins. Set the accessible description on the JSON image node. Scripts, animation, text, stylesheets, inline CSS, referenced assets, gradients, filters, masks and clip paths fall outside this profile.

Limits per SVG are 512 KiB of source, 4,096 XML nodes, 32 nested element levels, 32,768 normalized path segments and an 8,192-unit maximum viewport dimension. Geometry extending more than 64 viewport widths or heights from the origin is rejected. Unsupported artwork uses the normal image placeholder.

## Dynamic properties and visibility (M6.2)

All nodes accept an optional `bindings` object. Omitted `bindings` and omitted/null members leave defaults/static styles in effect; explicit `bindings` must be an object, and unknown members are rejected.

```json
"bindings": {
  "visible": ["if", { "state": "hideCompleted" }, ["if", { "state": "done" }, false, true], true],
  "background": ["if", { "state": "done" }, "#E8F4EA", "#F0F2F7"]
}
```

| Property | Valid results | Applies to | Default |
| --- | --- | --- | --- |
| `visible` | Boolean expression, including item fields, `eq`/`has` or boolean-result `if` | All nodes | `true` |
| `enabled` | Same boolean grammar | Buttons/inputs/numbers/textareas/checkboxes/selects | `true` |
| `color` | Literal `#RRGGBB` or nested `if` with literal color leaves | All nodes | Static `style.color`/type default |
| `background` | Same color palette grammar | All nodes | Static `style.background`/type default |

Colors override the corresponding static style when bound. All possible palette leaves validate before initial or appended node allocation. Arbitrary color state reads and concatenated colors are unsupported, so later state writes cannot produce an invalid color. Conditions use the existing strict boolean expression grammar. Font size, layout and other property bindings are unsupported.

Each property subscribes only to actual reads in its condition and active branch. Evaluations replace subscriptions even when the computed result remains equal; equivalent RGB values with different hex case cause no paint. Color changes require paint only. Enabled changes refresh paint/input without layout or shaping. Visibility changes update layout and clamp scrolling without reshaping unchanged text.

`visible: false` removes the entire subtree from layout space, painting, hits and Tab order. Runtime/Taffy nodes, subscriptions and text contexts remain allocated. Hidden bindings keep their current values and selectively reevaluate on subscribed writes; changed hidden text still shapes normally. A child's own visibility remains intact while its ancestor is hidden. Showing a subtree restores its current state with the same IDs and does not restore previous focus.

Disabled controls retain layout space, draw muted feedback colors, and ignore pointer/keyboard activation and user text edits. Hiding or disabling a focused/pressed control clears its focus, edit selection and held activation before the next input event. Host state writes and direct action execution can still update hidden/disabled nodes; the engine's user-facing `click`/`edit_text` paths enforce interaction eligibility. Hidden sections can still be appended to or removed through structural actions, with the usual complete cleanup on removal.

See [task-manager.json](../examples/task-manager.json): completion binds card/label colors and editing eligibility; Show notes controls actual sections; Hide completed tasks controls card visibility and an empty-state label. Visibility does not create or delete tasks.

## Native accessibility (M13.3)

The host uses AccessKit to expose the existing native window and JSON controls to platform assistive technology. Text uses its computed value; buttons use their computed text; checkboxes/selects use their existing literal labels and expose checked/selected/expanded state. Optional literal `label` on `input`/`textarea` names an editor without painting another label. Omission retains compatibility with generic "Text input"/"Multiline text input" names; authors should provide meaningful labels. Optional image `alt` supplies its accessible name; omission marks an image decorative and excludes it from the semantic tree. These new strings must be nonblank, single-line text of at most 256 UTF-8 bytes; explicit null, expressions and other types reject. Initial, append and repeat-template validation precedes allocation.

Hidden subtrees are absent; disabled controls expose disabled state and reject actions. Bounds follow physical DPI, document scroll and viewport clipping. Browser Back/Forward/Refresh and the labeled Address editor occupy a separate semantic group. Accessibility focus follows native keyboard/pointer focus; open selects expose option roles, selected state and candidate focus without committing the candidate. Focus/scroll-to-control, button invoke, checkbox toggle, select expansion/cancellation/option selection and text editing use existing host/engine paths. Select `SetValue` accepts the declared option **value**, while its exposed display value is the option label. Old IDs from removed/hidden controls, closed options and replaced documents cannot target new controls.

Editors expose text values, visual line text runs, cluster byte lengths and caret/selection ranges. Accessible `SetValue` replaces the whole field; `ReplaceSelectedText` replaces its selection. Text ingress uses clipboard-style newline/tab/control normalization and the same 2 MiB request/result bounds, checked engine writes, exact subscriptions, undo history and persistence revisions. Empty replacement intentionally clears the selected range/field. These actions never read or write the system clipboard, and editing Address does not navigate until Enter. Selection updates affect presentation only and reject stale/foreign text positions. Text remains ordinary JSON-driven native content.

Only Windows UI Automation and Narrator have observed platform evidence. Other platform adapters are provided by the dependency but remain unverified. This increment does not add live-region announcements, semantic headings/tables, authored relationships/focus order, IME, rich text, or per-character/word geometry for precise magnifier tracking. See [accessibility.json](../examples/accessibility.json) and the [completion record/manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.3-Native-Accessibility.md).

## Editable input and keyboard behavior (M5)

The `number` control binds directly to a JSON integer from 0 to 18446744073709551615. For example, the [reading journal](../examples/reading-journal.json) uses `{"type":"number","label":"Pages read","value":{"item":"pagesRead"}}`. The editor accepts ASCII digits, trims leading zeros and displays zero when cleared. An invalid edit or paste preserves the selection and previous value. Selection, clipboard and undo shortcuts work as in the single-line editor.

```json
{ "id": "name-field", "type": "input", "value": { "state": "name" } }
```

`value` must be exactly a direct state reference to an existing string key, or a direct `{"item":"field"}` reference to a mutable string field inside a repeat template. Literals, concatenations, numeric/boolean fields, immutable item keys and missing keys are rejected. Values are single-line strings: control characters and Unicode line/paragraph separators are unsupported. Initial loading and appended subtrees validate this before allocation. Host writes enforce it for scalar/item values while a live input or repeat-template input binds that destination. Collection string fields may contain LF, but keys remain single-line. Keyboard text filters unsupported characters.

The input uses a normal cached state binding. User edits immediately write the complete new string through the engine's existing state-write path. Every field/label subscribed to that key updates; unrelated bindings remain untouched. Host writes and JSON `set` actions update the same field, and same-value writes remain no-ops. There is no `onInput` action or separate input buffer in document state.

Inputs fill their available width, have 10 logical pixels of padding, a border and a minimum height based on `fontSize`. Their text stays on one line and clips inside the control. A focused field shifts only its text presentation horizontally to keep the caret visible. Empty fields retain height and a visible caret. Input color/background respect `style`; selection and focus use the native browser's fixed feedback colors.

Visible, enabled buttons, inputs, textareas, checkboxes and selects are focusable in live document order. Tab/Shift+Tab cycle and wrap, skipping other nodes and revealing offscreen controls through viewport scrolling. Clicking a control focuses it; clicking empty space or Escape clears focus. Keyboard button focus shows a border. Enter/Space press shows feedback and matching release activates once; repeat presses do not repeat the action. Changing focus, scrolling, focus loss/suspension, hiding, disabling or removal cancels held activation.

Fields accept committed keyboard text, including Unicode text supplied by Winit. Left/Right move through Parley clusters; Home/End move to line boundaries. Backspace/Delete remove the selected range or adjacent logical cluster. Shift extends navigation/click selections; Ctrl+A (Super+A where exposed) selects all. These presentation changes write no state. Removed fields release their bindings/text contexts/hit geometry and clear focus; reused author IDs do not restore focus onto a replacement runtime node.

### Multiline editing (M13.2a)

```json
{ "id": "notes", "type": "textarea", "value": { "item": "notes" } }
```

`textarea` is a strict leaf with the same fields, direct string state/item binding, styling, enabled/visible behavior and mutation path as `input`. It accepts LF (`\n`) plus single-line characters. CR, tabs, other controls and Unicode line/paragraph separators reject on load, append, host writes, API mapping and persisted restore. Values shared with a single-line input must satisfy both controls. Repeat defaults and incoming records validate even when the repeat is empty. Removed controls release their constraints/subscriptions. Deferred append payloads gain constraints only when instantiated.

Textareas fill the available width, wrap through Parley, have 10-pixel padding and a minimum height of three font-based lines. They grow with all their content and use whole-document scrolling. There is no `rows`, fixed height, internal scrollbar or nested scrolling. Empty values retain a visible caret. Enter inserts one LF on key press (including normal key repeat); release does not insert another. Up/Down preserve the horizontal caret goal across visual lines; Home/End move to visual line boundaries. Ctrl+Home/End (Super where exposed) move to value boundaries. Shift extends these movements; Ctrl+A selects the whole value. Backspace/Delete can remove LF and join lines using the existing cluster/selection editing path. Tab/Shift+Tab move focus instead of inserting a tab.

Caret/selection remain presentation state. Keyboard focus and editing/navigation reveal the textarea caret in the document viewport; wheel scrolling alone does not force it back into view. Pointer placement and drag selection use paragraph line geometry and the same origin/scroll/DPI conversion as input. No extra runtime nodes are allocated for lines. See [textarea.json](../examples/textarea.json) and the [completion/manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2a-Multiline-Editing.md). Task-manager notes use this control; the API accepts LF in notes while retaining single-line title/key validation. Existing single-line saved notes remain compatible; no schema migration is needed.

A left-button drag extends the selection in its starting field across wrapped lines and explicit newlines. Numeric/password controls, IME composition and authored focus-order fields remain unsupported. See [inputs.json](../examples/inputs.json).

### Clipboard editing (M13.2b)

The native browser handles clipboard access when a reader activates a `copytext` button or uses an editing shortcut. Ctrl+C/X/V (Super equivalents where exposed) copy/cut/paste in a focused, enabled editor, including the browser address. Ctrl+Insert, Shift+Delete and Shift+Insert are alternatives. A reader can also drag across one visible document `text` element and copy the selection with Ctrl+C or Ctrl+Insert. Copy preserves the original text, including authored newlines. Visual wrapping adds no characters. Clicking elsewhere or changing the selected element’s text clears the selection.

Copy and cut use the exact selected UTF-8 range; collapsed selections do nothing and leave the clipboard intact. Copy changes no state, layout or selection. Cut writes the selected text first and only then attempts deletion through the checked editor path. A failed clipboard write preserves text and selection. If the engine rejects deletion (for example, a shared select disallows the resulting value), the original editor value/selection stay intact but the selected text has been copied.

Paste reads plain text and replaces the selection, or inserts at the caret. CRLF is one line break; lone CR, LF and Unicode line/paragraph separators become LF in textarea or a space in single-line input/address. Tabs become one space; other unsupported controls are dropped. This normalization applies to clipboard and accessibility text ingress: authored JSON, API responses, host writes and persisted values retain their existing strict character validation. Empty/control-only clipboard text does not erase a selection. Plain text is not interpreted as markup or JSON. Pasting an address edits it without navigating; Enter still submits and Escape restores the live address.

Selected copy/cut text, incoming clipboard text and resulting pasted values are each limited to 2 MiB of UTF-8. Paste checks its resulting size before constructing the replacement. The system library materializes incoming text before this admission check; this is not a bound on OS/library allocations. All normal engine validation still applies, including constraints from other controls bound to the destination. Rejected text leaves state/selection unchanged. Successful paste/cut uses existing immediate state/item writes, exact subscribers, same-value no-ops and caret reveal; surviving runtime/Taffy IDs remain stable. An equal replacement can collapse selection without engine/layout work.

Unavailable, busy, non-text or oversized clipboard results are nonfatal and leave the editor unchanged, with static title/stderr feedback that excludes clipboard contents. The next accepted clipboard shortcut or successful document replacement clears that feedback. Clipboard calls are synchronous on the UI thread; OS/backend latency can pause interaction. The browser opens its text-only clipboard adapter lazily and retains it across document replacement; it performs no polling, background read or automatic retry loop. The configured Linux backend is X11/XWayland; native Wayland data-control is not enabled. Only Windows has observed native evidence. See the [completion record/manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2b-Clipboard-Support.md).

### Undo/redo (M13.2c)

Ctrl+Z undoes the focused text field's most recent recorded edit. Ctrl+Y or Ctrl+Shift+Z redoes it; Super equivalents are accepted where exposed. Only initial key presses act; releases, held-key repeats and Alt-modified variants do nothing. The target must be a visible, enabled `input` or `textarea`, including the browser address. Noneditable controls and absent/stale focus have no text history action. There is no JSON undo action or undo of application actions, checkbox/select changes, task creation/removal or navigation.

Each successful changed text event is one step: committed keyboard text (including text repeats), Enter in textarea, Backspace/Delete, selection replacement, cut or paste. There is no timing-based typing coalescing. Copy, selection/caret movement, equal-value replacements and failed edits do not add a step or clear redo. A new changed edit clears only that field's redo. Undo/redo of cut/paste restores text only and never reads or writes the system clipboard.

History is per runtime field and survives focus loss, Tab traversal, resize and hiding/disabling. A hidden/disabled field cannot replay until made interactive again. Replay uses the ordinary checked state/item write path: state validation, exact actual-read subscriptions, same-value no-ops and surviving runtime/Taffy IDs remain intact. Before/after byte positions and cursor affinities restore caret/selection, including direction, against the newly shaped paragraph; the existing editor reveals that selection's focus. Rejected replay leaves value, selection and undo/redo position intact and reports through existing keyboard diagnostics.

Any external changed write to that field invalidates its history, including host/action/API/restore writes, another editor sharing the same destination, and an A-to-B-to-A sequence before presentation sync. Invalidation uses the existing text-binding evaluation revision, not text equality alone. Same-value writes and unrelated state/property changes retain history. Removed fields release their deltas; reusing an author ID creates no old history. Successful document replacement starts fresh application history and clears address history; failed replacement preserves the live application's history. Address Escape clears its temporary editing history. History is session-only and is never persisted; replayed application values follow ordinary selected-state persistence.

Each View (application document and browser bar separately) retains at most 128 changes across undo and redo and 4 MiB of removed/inserted UTF-8 text. Deltas store only replaced text rather than whole-field snapshots. When a field's new edit exceeds its limits, the oldest undo steps are dropped. To enforce the aggregate limit, older touched fields are evicted as whole histories. A single edit whose removed+inserted text exceeds 4 MiB is still validated/applied but clears that field's history and is not recorded. These are retained-delta limits, excluding container overhead and temporary strings/layout allocation; a large edit/reshaping/replay can still pause the UI. See the [completion record/manual checklist](planning/finished/m8-m13-application-features/m13-native-controls/M13.2c-Undo-Redo.md).

## Text expressions

```json
"literal text"
42
true
{ "state": "count" }
["concat", "Count: ", { "state": "count" }]
["if", { "state": "done" }, "Completed", "In progress"]
```

String/number/boolean literals, a direct `state` or scoped `item` reference, `concat`, `if`, `eq`, `nonblank`, `count`, `any` and `has` are the expression grammar. Collection arrays cannot be read/displayed through an ordinary `state` expression. Concat can contain nested expressions or zero arguments (empty string) and returns a string. Scalars convert to text when displayed; state strings appear without JSON quotes. Repeated reads subscribe once to a dependency. A plain string node property is stored without a binding. Other expressions, including constants, have cached bindings; constants subscribe to no keys.

`["if", condition, then, else]` requires exactly three arguments. The condition must produce a boolean, with no string/number truthiness. Conditions may be boolean literals, boolean state reads or nested boolean-result conditionals. Only the selected branch is evaluated: a binding subscribes to reads in its condition and active branch, and replaces those subscriptions on each evaluation, even when its displayed text stays equal. The inactive branch's keys do not trigger reevaluation. Both branches still undergo protocol validation, so invalid inactive syntax/references fail on load or before subtree allocation. Display branches may return different scalar types; the selected result converts to text. This changes text values, not node visibility or structure.

## Collections and keyed repeats (M6.3)

Declare each collection's immutable string key field and scalar field defaults. Its matching state array may start empty. Every initial/replacement record must contain exactly the key and declared fields, with their fixed scalar types; keys must be unique nonempty strings. String fields permit LF but no other control characters or Unicode line/paragraph separators; record keys remain single-line. Bound input/select controls impose their additional restrictions. Defaults apply when inserting a record, not when loading an incomplete record.

```json
{
  "version": 1,
  "title": "Tasks",
  "collections": {
    "tasks": { "key": "id", "fields": { "title": "", "notes": "", "done": false } }
  },
  "state": { "tasks": [] },
  "root": {
    "id": "task-list",
    "type": "repeat",
    "collection": "tasks",
    "layout": { "gap": 12 },
    "template": {
      "id": "card",
      "type": "container",
      "children": [
        { "id": "title", "type": "input", "value": { "item": "title" } },
        { "type": "button", "text": "Complete", "onClick": { "action": "toggleitem", "path": "done" } },
        { "type": "button", "text": "Remove", "onClick": { "action": "removeitem" } }
      ]
    }
  }
}
```

`repeat.collection` names a declared state collection. One template subtree is instantiated per record, in array order. Templates validate even for empty arrays, including inactive expressions/actions. Nested repeats are unsupported. A template's author IDs must be locally unique; instances of the same template and different repeat views can reuse them. They are separate from global author IDs. Rust callers use `find_repeated(repeat_node_id, record_key, local_author_id)` to resolve a particular instance; no JSON selectors are added.

`{"item":"field"}` reads the current record's scalar field, including its immutable key. It is valid only inside a repeat template. Reads subscribe to that exact collection/key/field. Inactive conditional branches do not subscribe. Inputs and textareas edit a mutable string item field through the same selective state-update path. Removing the record makes its runtime IDs stale; inserting that key later creates fresh IDs. Reordering and changing other records retain surviving runtime/Taffy IDs and text contexts.

Additional scalar expressions needed by the reference app:

| Expression | Result and reads |
| --- | --- |
| `["eq", left, right]` | Boolean scalar equality; both operands must have the same scalar type. Reads both operands. |
| `["nonblank", text]` | True when a string contains a character other than Unicode whitespace. For example, `"bindings": {"enabled": ["nonblank", {"state":"draftTitle"}]}` enables a submit button as soon as the title has content. The entered text is preserved verbatim. |
| `["count", "tasks"]` | Number of records; reads collection membership/order. |
| `["count", "tasks", "done"]` | Number with the boolean field equal to true; reads membership plus each record's `done` field. |
| `["any", "tasks"]` | True when the collection contains at least one row. |
| `["any", "tasks", "done"]` | True when at least one row has the named boolean field set. Stops reading rows at the first match. An empty collection returns false. |
| `["has", "tasks", key_expression]` | Boolean key existence; reads the string key expression and membership/order. |

Equality follows JSON scalar value equality, consistent with same-value writes. These expressions can appear in text, property conditions or action values. `count` supports one named boolean field rather than arbitrary filter callbacks; `has` does not read record fields. For example, `["eq", ["count", "tasks"], 0]` controls an empty section, and `["eq", {"state":"selected"}, {"item":"id"}]` controls a selected preview.

Collection actions:

```json
{ "action": "insert", "collection": "tasks", "value": { "title": { "state": "draft" } } }
{ "action": "setitem", "path": "title", "value": { "state": "draft" } }
{ "action": "toggleitem", "path": "done" }
{ "action": "removeitem" }
```

`insert.value` is an object of expression-valued mutable fields. Missing fields use the declared defaults; unknown fields, supplying the key or possible wrong result types are rejected. Values evaluate once against current state/item scope. The engine assigns a fresh session key `item-N`, skipping collisions with live keys. By default, insertion preserves the current selection and draft. The complete candidate array validates before state changes or runtime allocation. An invalid runtime string leaves state/tree/pending work intact.

Add `resetState` to a form's insert button to restore selected scalar keys to their values in the page's original `state` declaration. For example, with `"draftTitle": ""` and `"draftMinutes": 10` in state, this button inserts the entered title and minutes and prepares the form for the next entry.

```json
{
  "action": "insert",
  "collection": "tasks",
  "value": {"title": {"state": "draftTitle"}, "minutes": {"state": "draftMinutes"}},
  "resetState": ["draftTitle", "draftMinutes"]
}
```

The list accepts distinct scalar state keys. Omitting it or supplying an empty list keeps the draft. The new row and resets commit together. If the row or a reset would violate a control's constraints, the draft and collection keep their previous values. A saved draft still resets to the authored defaults.

`setitem`, `toggleitem` and `removeitem` require a repeat-item context and target that record, without index-based paths. `setitem` validates every possible result type; `toggleitem` requires a boolean field. Neither may mutate the key. `removeitem` deletes the record from every live repeat view and cleans every associated binding, subscription, author-ID lookup, text context and hit rectangle. Deleting the triggering button's own record is safe. Showing/hiding retains records; removing deletes them.

Ordinary `append`/`remove` actions are rejected inside repeat templates, and direct structural APIs cannot alter individual repeated subtrees or append children to a repeat. Collection state owns those rows. An outer repeat node can be appended or removed through the existing structural APIs. Other live views of the collection remain independent.

Host `write_item(collection, key, field, value)` uses a keyed lookup and notifies only that field's subscribers, with no row reconciliation. Host `write_state(collection, record_array)` validates the entire replacement and reconciles membership/order by key, comparing fields of surviving records for exact notifications. Same-value writes are no-ops. Insert/remove/replacement are linear collection operations; filtered counts also read all relevant boolean fields. Layout/full-frame painting may still visit more nodes, separately from binding evaluation. Collections have fixed schemas and no nested arrays/objects, index expressions, sort/filter nodes or action sequences.

## Action

Use an `alert` action on a button to show a native information dialog with an OK button.

```json
{ "type": "button", "text": "Say hello", "onClick": { "action": "alert", "message": "Hello" } }
```

`message` accepts the same expressions as document text. For example, `["concat", "Current priority: ", {"state": "priority"}]` reads the value when the user activates the button. In a repeat, `{"item": "name"}` reads the clicked row. Dismissing the dialog returns to the current document. Loading, validating, and updating state do not open it. Try **Show priority** in the [controls example](../examples/controls.json). On Linux the current native dialog backend requires Zenity.

### Confirmation

A button can ask before running one action. The [reading journal](../examples/reading-journal.json) uses this for its reset button.

```json
{
  "action": "confirm",
  "message": "Reset your saved journal? This replaces your books and notes with the starter book.",
  "then": { "action": "resetpersisted" }
}
```

`message` is a text expression evaluated when the button is activated. `then` is a required action validated with the original button's state, repeat-item scope and authorization rules. OK runs it once. Cancel, Escape, closing the dialog, or an unavailable dialog discards it. A message can refer to the current row, for example `["concat", "Remove ", {"item": "title"}, "?"]` with `{"action":"removeitem"}` as its `then` action. Linux uses Zenity for this dialog.

#### Preview a removal

When `then` is a `removeby` action, the confirmation shows how many rows match, the total number of rows in the collection, and the matching rows in collection order. The [packing list](../examples/packing-list.json) displays each item's name:

```json
{
  "action": "confirm",
  "message": "Remove packed items?",
  "previewLabel": "name",
  "then": { "action": "removeby", "collection": "items", "field": "packed", "value": true }
}
```

`previewLabel` optionally names a string field or the key of the collection being changed. Omit it to display keys. Blank labels also fall back to the row key. Each line starts with its position in the full collection so duplicate names remain distinguishable. Labels display on one line, shortened after 80 characters.

An empty match shows an informational count. For more than eight matches, OK advances through the preview pages. Only the final OK approves removal. Cancel on any page keeps the list intact. If the count, row identities, positions or labels change before approval, the engine discards the decision and the user can open a fresh preview.

### State and structural actions

The [packing list](../examples/packing-list.json) demonstrates these ten button actions. Each example is the value of a button's `onClick`.

| Action | Example | Behavior |
| --- | --- | --- |
| Focus a control or heading | `{"action":"focus","target":"name"}` | Moves keyboard focus and scrolls the target into view. Headings use the same top alignment as section links. Inside a repeat, the clicked row's ID takes precedence over a document ID. A hidden, disabled or non-focusable target is skipped. A missing ID reports an activation error. |
| Copy text | `{"action":"copytext","text":["concat",{"item":"quantity"}," × ",{"item":"name"}]}` | Evaluates the text on activation and writes plain text to the system clipboard. Uses the 2 MiB clipboard limit. |
| Set several values | `{"action":"setmany","values":{"draft":"","quantity":1}}` | Assigns one or more declared scalar state keys together. Every expression reads the same pre-click values. If a destination rejects a value, all keep their previous values. |
| Add to a row number | `{"action":"additem","path":"quantity","value":-1}` | Adds a signed numeric literal to the clicked row's numeric field, with the same overflow and control checks as other numeric writes. |
| Reset a row field | `{"action":"resetitem","path":"quantity"}` | Restores that field's collection schema default. Other fields and rows keep their values. |
| Duplicate a row | `{"action":"duplicateitem"}` | Appends a copy of the clicked row's current fields with a fresh key. The copy can be edited independently. |
| Move a row | `{"action":"moveitem","direction":"up"}` | Swaps the clicked row with its preceding or following neighbor in collection order. Accepts `up` and `down`. A direct move button disables at the corresponding edge and is skipped by Tab. A single row has both directions disabled. An authored enabled condition must also be true. |
| Sort a collection | `{"action":"sortitems","collection":"items","field":"name","order":"ascending"}` | Sorts by a declared field or the key. Ascending is the default. Use `descending` to reverse the comparison. Ties keep their previous order. Strings sort case-sensitively by Unicode scalar value, numbers numerically, and false before true. |
| Set a field on every row | `{"action":"setall","collection":"items","field":"packed","value":true}` | Evaluates the value once in the button's scope, then updates that field across the collection in one validated write. Keys are immutable. |
| Remove matching rows | `{"action":"removeby","collection":"items","field":"packed","value":true}` | Removes every row whose field or key equals the evaluated value under the existing `eq` rules. Surviving rows keep their order and identity. Wrap this in `confirm` to ask first. |

`additem`, `resetitem`, `duplicateitem` and `moveitem` require a button in a repeat template. Collection-wide actions use the entire named collection, including rows hidden by a view filter. They use the normal persistence rules when the collection is listed in `persist`.

```json
{ "action": "add", "path": "count", "value": 1 }
```

`path` must name an existing numeric top-level state key. `value` must be a JSON number. Negative/fractional increments are supported; a zero increment ordinarily produces a no-op. Integer sums preserve exactness within the supported i64/u64 range and reject overflow. Sums involving fractional values use f64 and reject nonfinite results. Errors leave state unchanged and are reported to stderr. Writes preserve the initial scalar type.

M6.1 adds state assignment and boolean toggling:

```json
{ "action": "set", "path": "draft", "value": "" }
{ "action": "set", "path": "title", "value": { "state": "draft" } }
{ "action": "toggle", "path": "done" }
```

`set.path` must name an existing scalar key. `value` uses the same expression grammar as text, but retains its string/number/boolean result instead of converting it to display text. Every possible result branch must match the target key's scalar type, including inactive branches. The expression is evaluated once against current state before the write, so self-referencing assignments read the previous value. Action reads create no persistent binding subscriptions. Writes share the engine's existing subscriber lookup and input restrictions; same-value assignments queue no binding/layout work. Integer literals/state values remain exact, including u64 values. Invalid expressions, missing keys, type changes or input-incompatible strings fail without changing state/tree or discarding previously queued work.

`toggle.path` must name an existing boolean key and flips its value through that same write path. There are no truthy coercions, action sequences or dynamic target paths.

M3 adds two structural actions:

```json
{
  "action": "append",
  "parent": "cards",
  "node": {
    "id": "card",
    "type": "container",
    "layout": { "gap": 10, "padding": 14 },
    "children": [
      { "type": "text", "text": ["concat", "Count: ", { "state": "count" }] },
      { "type": "button", "text": "Remove", "onClick": { "action": "remove", "target": "card" } }
    ]
  }
}
```

`append.parent` is a nonempty author ID resolved to a live container at execution time. `node` is one complete node/subtree using the same grammar and state context as the document. The entire candidate must validate, including unique IDs within it and no conflicts with live IDs, before anything is allocated. Children are appended at the end. Only the new subtree is instantiated and evaluated; existing nodes/bindings persist.

```json
{ "action": "remove", "target": "card" }
```

`remove.target` is a nonempty author ID resolved at execution time. Removal deletes the target and all descendants, unlinks them from the parent, releases their bindings/subscriptions and makes their runtime IDs stale. Surviving sibling IDs are unchanged. A button may remove its own ancestor subtree. Removing the document root is rejected.

Action payloads are templates, with their own ID-validation scope; their IDs become live only when appended. Structural target existence/type and live-ID conflicts are checked during execution, since a target may be created or removed after initial load. Missing targets, non-container parents and root removal are explicit errors. Authored IDs can be reused after deletion, but new runtime/binding IDs never alias the old ones. Repeating a named append while its IDs are live fails atomically; anonymous payloads can be appended repeatedly. No generated author IDs or selector language exists.

`add`, `set`, `toggle`, `append`, `remove`, `insert`, `setitem`, `toggleitem`, `removeitem`, `navigate` and `request` are the ordinary browser's JSON actions. Dynamic font/layout properties, nested collections and arbitrary code evaluation remain unsupported. The experimental headless calculation boundary is described below. See [dynamic.json](../examples/dynamic.json) for structural actions and [task-manager.json](../examples/task-manager.json) for the application reference.

Button hover/press feedback is independent of the action's effects. A zero increment, same-value assignment or failed action still clears the pressed appearance on release. Clicking empty space causes no action; clearing existing focus/feedback can repaint. The Rust engine reports state and presentation changes separately.

## Application GET/POST requests (M11)

```json
{
  "action": "request",
  "method": "POST",
  "url": "api/tasks",
  "body": {"tasks": {"state": "tasks"}},
  "response": {"serverMessage": "message"},
  "loading": "requestLoading",
  "error": "requestError"
}
```

`method` is exactly `GET` or `POST`; `url` is a nonempty literal relative URL or HTTPS URL, at most 4096 UTF-8 bytes. Outside explicit loopback development, a request requires an HTTPS document and the same origin (scheme, host and effective port). Local/embedded documents report an error without sending. M8 public-IP/DNS, verified TLS, credential/fragment, no-redirect and no-proxy rules apply. There are no cookies, user-specified headers, authentication, cross-origin requests or automatic retries, including POST retries.

`body` is optional for POST and forbidden for GET. Omitted/null means no body. A supplied JSON value may contain objects of exactly the shape `{"state":"existingKey"}` at any position; those objects snapshot the complete scalar or collection value at activation. All other objects, arrays and scalars are literal JSON. This is body interpolation, not the text expression grammar: item references/operators and an escape for a literal one-member `state` object are unsupported. References validate before node allocation, nesting is limited to 64, and serialization stops at 2 MiB without constructing an unbounded expanded body. POST bodies use `application/json`.

`response` maps existing destination state keys to literal top-level fields in a JSON response object; no dotted paths or JSON Pointer interpretation. It is required, may be empty, and has at most 64 destinations. Every mapped field must exist and preserve the destination's scalar type or complete collection schema, including unique string keys and single-line record strings. Inputs retain their single-line constraint. Extra response fields are ignored. All destinations validate before data changes; values/indexes commit before keyed reconciliation or binding evaluation. Each affected existing binding reevaluates once against the final batch; surviving keyed runtime/Taffy IDs persist and same-value destinations do no work.

`loading` names an existing boolean state key; `error` names an existing string key. They must be distinct and separate from response destinations. On admission loading becomes true and error clears together. Bind button enabled state and feedback text as in [task-manager.json](../examples/task-manager.json). One application request may be active; repeated activation cannot enqueue another request even if authored feedback was changed manually. Completion sets loading false. Success clears error and applies mappings in the same batch. Network, HTTP, MIME, JSON, schema, source or worker-admission failures preserve data destinations and set error; local body-size failure also sets feedback without dispatch. Error feedback is single-line and limited to 1024 characters for completion errors.

Requests run outside the UI thread with M8's 10-second total network timeout and 2 MiB streamed response limit. Success requires HTTP 2xx and uncompressed UTF-8 JSON with `application/json` or `application/*+json` Content-Type, including for POST acknowledgements. HTTP 204/no JSON is an error. Closing or committing a replacement document discards its UI result; failed navigation leaves the old request valid. A superseded request retains the worker slot until completion/timeout, so the new document receives busy feedback instead of building a backlog. The server may already have applied a POST even when its response is lost or its document is replaced; the browser does not retry or roll it back.

Mapped response destinations are authoritative at completion; edits to those destinations during a GET can be replaced. Other state is preserved. The reference Save action sends a snapshot and only maps the acknowledgement message, so later task edits stay local. No auto-load, auto-save, polling, conflict merge or persistent store is added. See the [M11 completion/manual checklist](planning/finished/m8-m13-application-features/M11-Server-Communication.md).

## Experimental EX1 calculation boundary (B1)

The existing action can also be backed by a [versioned local module package](LOCAL_MODULE_PACKAGES.md) through host-owned `--ex1-package` configuration. No package metadata or executable path is added to the application JSON syntax.

The host may instead select [signed EX1 packages](SIGNED_EX1_PACKAGES.md) through `--ex1-signed-package`, pinning a trusted public key and detached manifest signature. Signature verification adds no application JSON fields or permissions; the existing action/module/local-authorization contract remains unchanged.

The parser recognizes this experimental action; the ordinary browser rejects documents containing it before runtime node allocation. An opt-in `ex1` build with explicit `--ex1-local DOCUMENT MODULE_ID COMPONENT.wasm` configuration preflights and loads the selected local application, then executes its calculations on one bounded worker. The engine requires explicit host-supplied authority for the logical module. JSON cannot grant that authority or choose a module file.

```json
{
  "action": "ex1calculate",
  "module": "task-summary",
  "inputs": [["count", "tasks"], ["count", "tasks", "done"]],
  "output": "summary"
}
```

`module` is a logical identifier of 1–64 ASCII letters, digits, dots, underscores or hyphens. Exactly two numeric expressions are required; every branch validates, and each effective value must be an unsigned 32-bit integer at invocation and completion. Negative, fractional, floating-point-encoded and out-of-range values are rejected without coercion. `output` names one declared top-level string key. Actions are document-scoped and forbidden in repeat templates. Unknown fields, paths and generic JSON arguments are unsupported.

Invocation snapshots inputs without subscribing to them or writing state. One calculation may be outstanding; another activation reports busy. Completion must match request, committed document generation, grant and immutable module snapshot identity. Effective input equality is sufficient, including A→B→A. Any real intervening write to the output key rejects the result, including output A→B→A; equal writes do not conflict. Accepted strings are limited to 1,024 UTF-8 bytes and use the ordinary state-write path, including input-control restrictions and equal-write no-ops. Failure/discard preserves edits and the previous summary. The result bound limits accepted output, not host allocation.

The headless boundary supports cancellation/revocation and consumes each matching dispatched completion once. B2 binds the logical module to the selected local source and an immutable, preflighted component snapshot. The grant survives successful reload of that source and failed candidate loads. Successful navigation away revokes it permanently for the session; history does not reauthorize. Every successful document replacement receives a new committed generation; starting/failing a load does not change that generation. HTTPS documents and unauthorized declarations are rejected structurally, including hidden content and action payloads.

B3 admits one calculation per browser host, with no backlog. Cancelled work keeps capacity until its matching completion is consumed; a new document cannot spawn a replacement worker while it runs. The event loop commits valid owned results through the same engine state-write path; equal output remains a no-op. Busy/error status appears in the title without writing an error into summary state. Reload/navigation commit and close invalidate old work and request interruption; failed candidates preserve valid pending work. A 10 ms epoch-driving interval and one-second deadline target supplement fuel/resource limits. Actual interruption can be delayed by event-loop scheduling or host work, and compilation remains outside this mechanism. The [B4 task-manager variant](../examples/task-manager-ex1.json) demonstrates these count expressions outside repeats. Its Last calculated summary explicitly describes the last successful calculation; filtering and task edits do not refresh that snapshot. EX1 diagnostics are normalized to one line and capped during formatting at 2,048 characters, with calculation title status capped at 240. The [B5 acceptance/checkpoint](planning/finished/ex1-local-calculations/EX1b-B5-Acceptance-and-Checkpoint.md) completes the local proof using test-gated native worker occupancy, separate real Wasm interruption tests and production A/B runs. No test-gate syntax or production capability is added to JSON.

## Experimental EX2 component event contract

The optional EX4 custom-drawing proof builds on this same component/event contract. See [bounded custom paint](#experimental-ex4-custom-paint); it adds no ordinary-document node or permission field.

The [standalone EX2 experiment](../experiments/ex2/README.md) admits native buttons in a host-selected component description with exactly this semantic action:

```json
{
  "type": "button",
  "id": "toggle",
  "text": ["if", {"state":"completed"}, "Reopen task", "Complete task"],
  "onClick": {"action":"ex2emit", "event":"toggle-completed"}
}
```

This is experimental component-source syntax, not authorization to place executable components in an ordinary document. Unknown event names, action fields and payloads are rejected. Ordinary engine construction, appends and action/template payloads reject event declarations before allocation; direct action execution cannot emit. Only a trusted host component mount registers live event sources and maps the completion output to one existing top-level boolean key. The guest has no state-path selector or general action/state access. Component descriptions still use only `label:string` and `completed:bool` property slots; the event handler receives only the current completion flag.

A visible enabled native Button emits a host request, without changing state, evaluating bindings or allocating/removing nodes. It retains the ordinary button role/name and host keyboard/focus semantics; it is not a checkbox. The current experimental WIT interface `json-browser:ex2@0.2.0` adds `request-completion(completed: bool) -> bool` to `describe() -> string`. The host invokes it explicitly in a fresh limited store; property evaluation, layout and measurement cannot invoke it. A returned boolean is a requested effect, which only the matching engine completion can apply.

One event may be outstanding per engine, with no backlog. Requests carry opaque document/component identity, a generational source and request serial. Removal, document replacement and cancellation reject late results. At completion the source must still belong to the same live component and currently be interactive. Any real intervening mapped-output mutation rejects the effect, including A-B-A; equal, label and unrelated writes do not. A matching failed/conflicting completion consumes the request without a write; mismatched/duplicate completions cannot consume newer work. An accepted equal boolean is a no-op; a changed boolean uses the ordinary checked mutation/subscription/persistence path. Reset persisted data waits for active events to finish.

EX2c adds an optional native browser host, enabled with `--features ex2` and `--ex2-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY`. Both sources must be local files. The host explicitly selects one named container and maps label/completion to existing string/boolean state; this adds no executable-path or permission declaration to JSON. The example's empty label disables the guest button; its host can hide/remove the mounted subtree through existing operations.

The same interface also supports [versioned local packages](LOCAL_MODULE_PACKAGES.md) through `--ex2-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY`. Explicit reload validates fresh manifest/component bytes and bounded composition before transactional replacement. Failed candidates preserve the current application and component. This adds no package fields or permissions to application JSON.

Host-selected [signed EX2 packages](SIGNED_EX2_PACKAGES.md) additionally pin a trusted public key and detached exact-manifest signature. Authentication precedes all guest code; the same property/event/mount rules apply, without new JSON fields or permissions.

Background preflight and complete candidate preparation precede commit. Failed loads preserve the live component/state/grant. Same-source reload reuses the immutable module snapshot with fresh identity. Successful navigation away revokes the grant, including for subsequent Back/reload. Completion uses one bounded worker; cancellation does not release actual capacity until its matching result arrives. Native roles, computed names, focus and keyboard actions follow ordinary host controls. See the [manual checklist and observed Windows evidence](planning/finished/ex2-native-components/EX2c-Native-Integration.md). The earlier EX2a `@0.1.0` interface remains dated experimental evidence; compatibility with it is not promised by `@0.2.0`.

## Experimental EX4 custom paint

The opt-in `ex4` browser accepts `--ex4-local DOCUMENT COMPONENT.wasm PARENT_ID LABEL_KEY COMPLETED_KEY`. It reuses EX2's explicit local grant, typed composition, checked completion event and stable host runtime. The guest additionally exports `json-browser:ex4/drawing@0.1.0` `describe() -> string`, returning bounded display metadata rather than a replacement application tree. An abbreviated example is:

```json
{
  "target": "toggle",
  "width": 180,
  "height": 140,
  "frames": [
    {
      "name": "Complete task",
      "commands": [
        {"op":"circle", "center":[90,70], "radius":54, "color":[99,179,255]}
      ]
    }
  ]
}
```

The target must be one scoped component Button with a matching initial computed name. Frame selection uses that already-computed text, preserving exact subscriptions; an unknown later name falls back to native button paint. The host owns dimensions/placement, mandatory surface/viewport clipping, scale, rectangular hit area, disabled/hover/pressed treatment and focus/accessibility. Showing/removing/replacing it follows existing host lifetimes. No paint callback can mutate state or invoke guest execution.

Host launch configuration also supports [versioned local drawing packages](LOCAL_MODULE_PACKAGES.md) through `--ex4-package DOCUMENT MODULE_ID MANIFEST.json PARENT_ID LABEL_KEY COMPLETED_KEY`. It validates manifest/bytes and both actual interfaces before descriptions, then prepares the drawing attachment before transactional reload. Rejected packages preserve the live UI/drawing and valid pending events. No package fields or additional authority enter application JSON.

The host may select [signed drawing packages](SIGNED_EX4_PACKAGES.md) through `--ex4-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX PARENT_ID LABEL_KEY COMPLETED_KEY`. This authenticates the exact manifest and component bytes against a host-pinned key before the same EX4 preflight/attachment. It adds no application JSON fields or guest permissions.

Descriptions are limited to 16 KiB, 1..4 uniquely named frames, 64 total commands and 256 total polygon vertices. Logical dimensions are each 32..512; coordinates must be finite and within -2,048..2,048. Accepted operations are filled `rect` (`bounds:[x0,y0,x1,y1]` with increasing bounds), `circle` (`center`, radius 0..2,048) and `polygon` (at least three points), each with RGB `color` bytes. Frame names are nonempty, at most 128 UTF-8 bytes without controls; targets use the existing local ID alphabet/64-byte limit. Unknown fields/operations reject. Geometry outside the surface is clipped and grants no extra hit area. The [experiment guide](../experiments/ex4/README.md) and [native acceptance/manual checklist](planning/finished/ex4-custom-drawing/EX4-Acceptance.md) record exact setup, evidence and limits. This is experimental component output, not self-authorizing application JSON or a stable drawing SDK.

## Document reload (M7.1)

F5 (without modifiers) or Ctrl+R reloads the current document (the CLI document initially, then the last successfully navigated destination). Super+R is also recognized on platforms exposing Super. Key repeats/releases do not reload. This is a browser shortcut; it adds no JSON action, state key or protocol field, and works with or without a focused control. Ordinary typing of r remains text input.

The browser retains the source's lexical absolute file path or normalized HTTPS URL after successful loading/navigation. Reload rereads that file, including after it has been replaced on disk, or refetches the HTTPS URL. A no-argument launch restores the compiled-in hello demo until it navigates to another document; embedded reload does not read examples/hello.json from disk. During an HTTPS startup load, the demo remains the live document until the remote candidate succeeds.

The replacement must pass parsing/protocol validation, engine instantiation, text shaping and initial layout at the current viewport size before it replaces the live document. A read, parse, validation or preparation error reports to stderr with its source/path and leaves the current document/state and presentation intact. Reload errors do not close the window; the user can repair the file and retry.

Success starts a new document instance with the authored initial state, clears session-created content, scroll offset, focus/selection and held keyboard/pointer activation, updates the window title and redraws in the same native window. The cursor position is retained and hover recomputed against fresh geometry. Runtime IDs are scoped to a document instance; stable-node/selective-update guarantees apply to mutations within that instance, not across explicit reload. Selected persistent values are restored through the ordinary persistence path. Authors can launch a local document with `json-browser --watch FILE.json` to trigger this same reload on save. Watching is a browser option.

## Local document navigation (M7.2)

A native link such as `{"type":"link","text":"Help","href":"help.json"}` displays the label and authored destination. A visible, enabled link is keyboard focusable and exposes a hyperlink role, label and URL to accessibility clients. Click it or press Enter while focused to navigate in the same tab. Ctrl+click opens the destination in an adjacent background tab with independent history. A new tab starts with ordinary browser permissions. Both paths use the same local-file and HTTPS resolution rules as the navigate action.

```json
{ "action": "navigate", "path": "task-manager-help.json" }
```

A visible, enabled button can navigate through pointer release or Enter/Space activation. `path` is a nonempty literal local file path or HTTPS URL; expressions/dynamic destinations and extra fields are rejected. For local sources, relative paths resolve from the current document's directory, including `..`; native absolute paths are accepted. File extensions are unrestricted, but the destination must validate as a JSON Browser document. An embedded document has no directory, so it requires an absolute path or HTTPS URL. No fallback to the process working directory is used.

Paths reject control characters/line separators, schemes other than HTTPS (including file:), drive-relative Windows paths, extra colons/alternate stream syntax and explicit network-share/device path prefixes (including mixed slash forms). HTTPS URLs reject credentials, fragments, backslashes and surrounding whitespace. Ordinary rooted Windows drive paths are allowed for local sources on Windows. Protocol validation performs no I/O; missing files and invalid destination documents fail on activation, not when loading the referring document. File access follows OS permissions and path/symlink behavior; this is not a filesystem sandbox.

The engine emits a host navigation request without state writes, binding reevaluation, node allocation/removal or dirty work. The browser consumes it and uses the same prepare-before-replace transaction as reload. Success updates the current source/title and starts with destination state, empty focus/held input and scroll offset zero in the same window. Reload and later relative links use the new source. Failure leaves the current source/document/state intact and reports to stderr; normal button feedback still clears/repaints. Repairing the destination and activating again can succeed.

M9 adds browser history of sources; there is no cached previous page or automatic return-state restoration. A Back to tasks button is an ordinary authored link and creates a fresh task-manager instance. See [task-manager-help.json](../examples/task-manager-help.json) and its link from the task manager.

## Explicit loopback development (P1.6)

The host launch option `--dev-loopback http://127.0.0.1:8080/task-manager.json` authorizes one literal HTTP loopback origin after the selected starting document commits. This does not extend version-1 JSON syntax: use relative document, image and API references. Images/API stay on the exact origin. Document navigation can leave for ordinary public HTTPS; a successful departure, including an explicit local file opening, revokes development authority. Failed navigation preserves active authority. History and saved application data never reauthorize it; explicitly relaunch. Ordinary browsing keeps the HTTPS/public-destination rules below. See the [launch instructions](../README.md#local-api-development) and [architecture](ARCHITECTURE.md#p16-explicit-loopback-development).

Loopback persistence uses a separate identity containing scheme, literal address, effective port and normalized document path. Query strings are ignored, matching existing HTTPS storage. The host grant is session-only. Existing limits, no proxies/redirects, stale-result checks and the separation of document validation from host authorization remain in force.

## HTTPS document loading (M8)

```json
{ "action": "navigate", "path": "https://your-domain.example/app.json" }
```

The browser accepts HTTPS URLs at startup and in navigation actions. For a remote document, relative paths (including `..` and `/`-rooted paths) resolve as URLs against the current remote source. Native file paths, backslashes, file URLs and other schemes cannot become local sources through remote navigation. DNS and IP checks apply to every HTTPS destination, including links to another origin.

Fetches run outside the UI thread. One fetch is active at a time, with only the latest pending request retained. Each fetch has a 10-second total deadline through DNS, connection, headers and body reading, and a 2 MiB body limit checked while streaming. UTF-8 JSON with application/json or application/*+json content type is required; compression is unsupported. TLS certificates are verified, automatic redirects and system proxies are disabled, and public-address checks reject loopback, private, link-local, multicast and reserved destinations. DNS-validated addresses are passed directly to the connector, avoiding a separate unchecked lookup.

The current document stays interactive while loading. Successful parsing, validation, engine construction and view preparation are required before committing source/document together. Failed or superseded loads cannot overwrite the live document, edits, focus, scroll or pending engine work. P1.3 adds browser-owned document loading/error feedback below navigation, retaining title/stderr diagnostics with no document-state writes or binding evaluation. Refresh shortcuts use the last successfully committed source. M9 browser controls are described below; M11 application requests use separate document-state feedback as described above.

## Browser controls and history (M9)

The native browser bar contains Open, Back, Forward, Refresh and an editable address field. It is outside the application's JSON tree and remains fixed while the document scrolls. It reuses native input/rendering controls with separate browser state; address edits do not write application state or reevaluate application bindings. No new document syntax or action is required.

Ctrl/Super+L focuses/selects the address. Enter submits a literal local path or HTTPS URL; relative local addresses use the launching directory, while JSON relative navigation continues using the current document source. Escape restores the committed source. Tab/Shift+Tab cycle across enabled browser buttons, the address and visible/enabled document controls; Enter/Space activate browser buttons on release. Focus/held activation cannot carry between browser and document controls or across successful replacement.

History records successful sources, including the embedded demo, for the current session. Back and Forward create fresh instances, restore valid selected M12 data over authored defaults and restore the vertical scroll position for that visit within the current scroll range. Refresh keeps the history position/entries. A new successful navigation truncates forward entries; opening the current source creates no adjacent duplicate. Failure preserves document, source and history position. An asynchronous result carries its navigation intent and can commit only while its request ID is current.

The address field displays the committed source, with an empty value for the embedded demo. Typed text is a temporary edit; submission restores the live address until success. Loading/errors show the attempted source separately in the P1.3 area below navigation, with title/stderr diagnostics retained. Browser address entry, Open/Ctrl+O and Back/Forward are explicit user commands and may open local sources even from a remote page. Remote document actions keep M8 restrictions. P1.2 adds the native single-file picker with cancellation/rejection preserving the live app and stale results ignored. M13.2b adds explicit clipboard editing shortcuts to the address field. Each browser tab retains its live document and history until closed. Tab management is a browser control and requires no document syntax.

**Restore previous session** reopens document locations in their saved order and selects the previously active tab. Each restored document starts a fresh instance with its declared persistent data. Scroll position, undo history and transient edits belong to the previous instance.

Document zoom is a browser preference for each open tab. Text and controls reflow in the available viewport at the chosen zoom. Authored font sizes, layout values and application state keep their original values.

Ctrl+Shift+T reopens the most recently closed tab in the current window. Its in-memory document state, zoom, scroll position and history are available immediately, even if the source file has moved. Pending requests and launch grants end when the tab closes.

Recent lists up to five successfully opened local documents across browser restarts. Choosing a file loads it in the current tab. A missing or invalid file shows a load error and preserves the current document and its edits.

**Inspect state** displays the current tab's scalar and collection values as read-only JSON. The open panel follows edits, actions, navigation and tab selection. Longer JSON is paged so the document remains available while inspecting it.

Choose **Pick element** and click a document element to inspect its type, optional authored ID and current binding reads. Conditional bindings show keys from the active branch. A repeated row can show an individual field such as `books["starter"].finished`. A button with only a literal label and an action has no binding reads. Escape cancels a pending pick and **Show state** returns to the state JSON.

**Last action** shows the tab's most recent document button activation, including actions taken while the inspector was closed. It uses the button's ID or label, the action name and the dispatch result. Scalar and item writes show value previews, equal-value writes show **No change**, and failures show the error. **Requested** means the button handed work to the host. Later worker results use the document's normal feedback.

Dropping one local file onto the window opens a new tab when the document passes ordinary loading and validation. Only a native user gesture can initiate a file drop.

## Load errors

The loader reports the filename, relevant JSON property/child path and a useful reason; JSON syntax errors also include line/column where available. Examples: duplicate `root.children[1].id`, negative `root.layout.gap`, unknown state in text, unsupported `children[3].onClick.action`, missing text, malformed color or unsupported node type. Invalid local startup input or rejected source syntax exits with code 1. An asynchronous HTTPS startup failure retains the embedded demo.

After the window opens, document loading/navigation errors appear in a compact browser-owned status area. It exposes a polite accessible status with a width-bounded preview preserving the beginning and end of the source/reason. Copy details is an explicit keyboard-accessible action: it copies the live source, attempted source and diagnostic, bounded to 16 KiB (source labels up to 1 KiB each, diagnostic up to 12 KiB). These limits retain diagnostic text rather than full document contents. This adds no JSON fields or application action.

Tab/Shift+Tab reach Copy details and Dismiss; Enter/Space activate them. Feedback changes do not move focus. Dismiss hides the area without changing application data, cancelling pending work or clearing the existing title/stderr diagnostic; dismissing a focused feedback button returns focus to Address. New requests replace feedback, obsolete results are ignored, a current request failure can reappear after dismissal, and success clears the area. Storage/candidate-commit, clipboard and extension diagnostics retain their existing channels. See the [Windows evidence and optional manual repeat](planning/finished/p1-developer-preview/P1.3-Load-Feedback.md).
