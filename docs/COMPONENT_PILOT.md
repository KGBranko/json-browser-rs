# P1.8 experimental component contract

**Contract checkpoint: 22 October 2026, baseline `536f7c9`.** The experimental
`@0.1.0` interface is now implemented by the separately selected runtime sub-batch.
[Build, grant syntax, host operations and manual checks](../experiments/component-pilot/README.md)
describe that implementation; its [evidence](planning/finished/p1-developer-preview/P1.8-Component-Implementation.md)
records the local implementation checks. The [independent-agent trial](planning/finished/p1-developer-preview/P1.8-Independent-Author.md) completed C1 on Windows.
There is no pilot package-checker/signature mode.

## Boundary and existing code

The pilot uses JSON applications, the persistent engine, Taffy, Parley and the
existing Vello CPU renderer. It adds independently compiled local components
under the optional `component-pilot` feature.
Default builds and the P1.7 archive remain independent of Wasmtime.

[EX2](../experiments/ex2/README.md) already validates composition before mounting,
scopes IDs and commits checked boolean events.
[EX4](../experiments/ex4/README.md) attaches cached drawing to a button and selects
static frames by its computed name. Neither supplies this contract: EX2's
`label`/`completed` slots are fixed, EX4 cannot generate a new numeric frame from
changed properties, and their browser reload replaces the document. Reuse their
validated geometry, budget and lifetime patterns without changing their WIT,
launch paths, packages or signed-manifest meanings.

The common host recognizes declared scalar domains, primitive node kinds,
button activation and checked event mappings. It must never dispatch on a module
name, `rating`/`progress` name or task-specific `completed` property. Guest code
chooses text, composition, event values and drawing geometry.

## Two reference components

| Mount | Declared properties | Event and host mapping | Presentation |
| --- | --- | --- | --- |
| `rating-a` | `label`: string; `value`: u32 0..5; `enabled`: bool | `change`, carrying the `value` domain, writes `ratingA` | Clear and five native rating buttons; selected value included in their names. |
| `rating-b` | Same declaration; independent snapshot and binding | `change` writes `ratingB` | A second instance of the same interactive component. |
| `progress-a` | `label`: string; `value`: u32 0..5 | No events | A read-only ranged surface whose fill is computed by the guest from `value / 5`. |

The two ratings bind to separate existing top-level state keys. Progress binds
to `ratingA`, so changing A updates A and progress; B and unrelated edits retain
their values and IDs. Literal labels and `enabled: true` need no subscriptions.
No item/repeat mounts or computed property expressions are added in this pilot.
The progress reference must also be built with a 0..100 descriptor and exercised
with 0, 37, 63 and 100, to demonstrate generated numeric geometry beyond a few
named frames. The host code is identical for both declared ranges.

## Wire interface and declared domains

The authoritative [WIT](component-pilot/component.wit) is
`json-browser:component-pilot/component@0.1.0`, world `widget`. All three functions
are synchronous exports; there are no imports, WASI services, resources or guest
handles. Check exact signatures/imports before initialization. Use ordinary
component Wasm bytes, never native serialized compiler artifacts.

- `describe()` returns strict descriptor JSON, independent of application state.
- `present(properties)` returns strict presentation JSON for that complete
  snapshot. It cannot emit effects or change topology.
- `activate(properties, source)` receives a confirmed native button activation
  and returns no emission or one declared semantic event with one scalar value.
  It cannot return state paths, actions or executable data.

Every call uses a fresh limited store, including initialization and post-return.
Compiled code/bytes may be shared; mutable Wasm memory is never shared between
calls or mounts. There is no persistent private guest state or destroy callback.
All needed state is declared input; opaque instance/request identities stay in
the host. Guests receive only property names/values and a local button ID, never
document state-key names, runtime IDs or access to another mount.

Descriptor `properties` is a map of names to domains:

| Domain JSON | WIT scalar | Accepted values |
| --- | --- | --- |
| `{"type":"string","maxBytes":256}` | `text` | UTF-8 string, 0..maxBytes; maxBytes is 1..256. No control characters. Accessible labels must additionally be nonempty. |
| `{"type":"bool"}` | `flag` | Exactly a boolean. |
| `{"type":"u32","min":0,"max":5}` | `unsigned` | JSON integer representation with 0 <= min < max <= 4,294,967,295 and min <= value <= max. No negative/floating representation, coercion or clamping. |

No null, arrays, objects, signed numbers or floats are property values. An unknown
field/domain, duplicate JSON key, missing/extra/duplicate property or mismatched
variant rejects. WIT property lists contain each declared property once, sorted
by ASCII name. Host mappings provide either one literal or one direct existing
scalar state key per property; event destinations must be existing keys.

Register mapped domains as live constraints before mount commit. Initial values,
ordinary writes, API transactions, reset and persistence restoration must satisfy
all live constraints on a shared key before any mutation/allocation; reject the
whole transaction on failure. A prospective mount/replacement checks restored
values too. Removal releases only its own constraints. Never allow an invalid
value to reach a guest and silently clamp it there.

## Descriptor JSON and immutable topology

Top-level fields are exactly `version: 1`, `properties`, `events` and `root`.
`events` maps an event name to a declared property name, which supplies the
event's scalar domain; it does not make that property writable. Only the host's
explicit event-to-state mapping grants a write. Every declared event must have
one mapping, and each destination's current value must satisfy that domain.
Literal input mappings do not imply an event destination.

For example, this complete small descriptor demonstrates the same primitives
used by the six-button rating; it has only Clear and Set five buttons:

```json
{
  "version": 1,
  "properties": {
    "enabled": {"type": "bool"},
    "label": {"type": "string", "maxBytes": 256},
    "value": {"type": "u32", "min": 0, "max": 5}
  },
  "events": {"change": "value"},
  "root": {
    "type": "container", "id": "root",
    "layout": {"direction": "row", "gap": 4, "padding": 0},
    "children": [
      {"type": "text", "id": "caption"},
      {"type": "button", "id": "clear", "event": "change", "enabled": "enabled"},
      {"type": "button", "id": "five", "event": "change", "enabled": "enabled"}
    ]
  }
}
```

Allowed nodes have a required unique local `id` and the following exact fields;
`style` is optional and uses existing literal `fontSize`/`color`/`background`.

| `type` | Additional fields | Meaning |
| --- | --- | --- |
| `container` | `children`, optional existing literal `layout` | Fixed ordered children; existing row wrapping/column layout. |
| `text` | None | Text supplied by `present`. |
| `button` | `event`, optional `enabled` | One declared event; `enabled` names a bool property, otherwise true. Native text supplied by `present`. |
| `surface` | `width`, `height`, `semantics` | Fixed logical drawing area; semantics described below. |

No application expressions, state references, `onClick` actions, collections,
images, nested surfaces or other node fields are accepted. A surface is a leaf.
Its mandatory semantics object is exactly
`{"role":"progress","label":"label","value":"value"}`: `label` names a string
property and `value` names a u32 property. These are property references, not
reserved names. The host exposes the current name, value, minimum and maximum
through AccessKit's read-only ProgressIndicator role. This primitive authorizes
no effects, focus stop or pointer handling; the guest supplies its pixels.

All nodes and IDs are checked before allocation. Namespace author IDs as
`pilot/INSTANCE/LOCAL-ID`, with host-owned document identity, generational root
and mount generation. Instance/local/property/event names use 1..64 ASCII letters,
digits, underscore or hyphen. Reject collisions before inserting any node.
Topology, IDs, node kinds, styles, layout, roles and surface dimensions stay fixed
for the lifetime of a mount. Compatible replacement is the only topology change.

## Presentation from changing properties

`present` returns exactly `{"version":1,"nodes":[...]}` with one entry per leaf,
no missing/extra/duplicate targets. Text/button entries contain exactly `id` and
`text`; surface entries contain exactly `id` and `commands`. The descriptor's
container nodes have no presentation entry. Text is plain UTF-8, at most 512 bytes
per leaf, with no controls except LF in text leaves. Button names are nonempty
and single-line. Fonts/text remain rendered by Parley and native control paint.

Surface commands use EX4's validated `rect`/`circle`/`polygon` objects and RGB
colors, documented in the [geometry parser](../experiments/ex4/host/src/lib.rs).
For example, `{"op":"rect","bounds":[0,0,37,32],"color":[32,96,160]}`
fills the rectangle from (0, 0) to (37, 32). The three color values are RGB bytes.
A surface has 1..64 commands per snapshot; at most 256 polygon vertices in total.
The host clips to that surface and viewport, uniformly scales/centers the logical
geometry, restores clip/transform state and retains rectangular layout bounds.
There are no frame names, renderer handles, images, glyph commands or callbacks
from layout/paint. For progress value 37 in range 0..100, the guest generates a
background plus a fill ending at 37 percent of its logical inner width. Zero uses
background alone, avoiding an invalid zero-width rectangle.

At mount, validate the descriptor and initial presentation before live insertion.
On a real property change, read exactly this mount's declared mapped keys and
schedule `present` off the UI thread. All supplied keys are actual host reads and
subscribe this mount; there is no claim of tracking reads inside Wasm. Literals
subscribe to nothing, duplicate keys are deduplicated, unrelated keys subscribe
to nothing, and equal writes schedule no work. Existing application bindings keep
their own lazy actual-read subscription rules.

Validate the entire response before applying it atomically to existing leaves.
Do not allocate/remove runtime or Taffy nodes for presentation updates. Equal
text/drawing stays a no-op; reshape only changed text, layout only when required,
and replace only the affected surface's cached drawing. Focus and unrelated
presentation remain stable. Painting consumes cached validated data only.

Use one in-flight guest job and one coalesced presentation-dirty bit per mount,
with round-robin servicing. Never queue every state change. A completion carries
document identity, mount generation, module snapshot, input revision and request
serial. Every real mapped-input mutation advances that mount's input revision,
including A-B-A; equal writes do not. Discard obsolete results and service the
latest dirty snapshot without letting an old response clear newer work.

While presentation is pending/failed, preserve its last valid frame but mark that
mount busy/unavailable in host feedback and accessibility; block its buttons.
Expose that displayed data is stale rather than presenting it as current. Other
mounts and application controls remain usable. Guest failure never rolls back
an already committed application edit. A later changed valid input or explicit
targeted retry can recover; there is no automatic failure/retry loop.

## Semantic events and state commits

Native pointer press/release on the same enabled button or focused Enter/Space
activation produces exactly one `activate` call with its local ID and a current
property snapshot. Preserve existing key-repeat/release and disabled/hidden rules.
The returned event must match that source's declared `event`; its value must
match the event domain and all live destination constraints. `none` is a no-op.

One event is admitted at a time with no event backlog; busy activation produces
bounded feedback. Capture opaque document/mount/source/module/request identity,
input revision and an output-mutation guard. Before commit, require all to match,
source still visible/enabled and current presentation ready. Any real intervening
input or output mutation, including A-B-A, invalidates it; unrelated edits and
equal writes do not. Mismatched or duplicate completions cannot consume newer
requests. A checked result commits exactly one host-mapped scalar through the
ordinary engine mutation/persistence path. Equal accepted values are no-ops.

No guest can request navigation, files, network, timers, another event, arbitrary
actions or multiple writes. Host-owned failure/conflict consumes the matched
request, preserves application values and reports a bounded diagnostic. A write
may invalidate presentations of explicitly sharing mounts, using the same input
subscription path as ordinary application actions.

## Keyboard, focus and accessibility

The rating is a labeled group of native buttons, not a new slider. Tab/Shift+Tab
follow authored button order; Enter/Space and AccessKit Click use the same checked
activation path. Each button's guest-supplied name includes the instance label,
chosen value and selected status, for example `Quality A: 3 of 5, selected`.
Clear names the zero state. There is no extra wrapper focus stop or bespoke arrow
key behavior. Hidden/disabled buttons follow existing focus/hit rules.

Progress has a readable label and numeric range/value with no interactive action.
Property updates preserve surviving accessibility IDs. Busy/error status is
host-owned and does not steal focus. On targeted replacement, focus transfers
only to a compatible same-local-ID button; otherwise use the existing nearest
surviving application/browser focus fallback. Removal cannot leave a stale focus
or accessibility target. Reader behavior still requires observed Windows evidence.

## Authorization, replacement and cleanup

Launch must explicitly select one local application and a bounded host-owned
grant file. It maps each instance to an existing container, property literals or
state keys, event destinations and up to four allowed local candidate paths.
Paths resolve relative to the grant file using existing local-source restrictions;
reject remote/network-share paths. Application/guest JSON cannot authorize mounts.
The [implementation guide](../experiments/component-pilot/README.md#explicit-authority-and-operations)
documents actual grant syntax and build/mount/replace/remove/remount commands;
existing EX flags do not accept this contract. No new package or signature
interpretation is selected.

Expose explicit host operations targeting one authorized instance. Replacement
reads one allowed candidate into an immutable bounded buffer, hashes/compiles it,
checks actual WIT, validates its descriptor against existing property/event maps
and prepares its presentation/View against current state. Recheck target/input
identity at commit. An invalid/obsolete candidate preserves the live component,
edits, IDs, focus and valid pending work. A successful replacement atomically
removes only the target's owned subtree/constraints/presentation and installs the
candidate, advancing its generation. Unrelated instances and application IDs,
values and persistence remain untouched; whole-document reload is not replacement.

Remove invalidates that mount's work and drops its nodes, subscriptions, domain
constraints, hit geometry, cached frames/text, focus/accessibility entries and
private host metadata. Cancellation never frees the actual occupied worker slot
until matching execution ends. Remount from the authorized snapshot gets a new
generation; stale callbacks cannot target it. No guest cleanup call is required.

Failed document navigation/reload preserves the live grant. Successful reload of
the selected document may remount all instances with new document identity and
existing persistence semantics. Successful departure revokes the grant; Back and
restart do not restore permission. Close cancels work without joining on the UI
thread. No grant, bytecode or pending work enters persisted application data.

## Concrete budgets

These are initial pilot acceptance limits, not measured performance guarantees.
Changing one requires a recorded contract revision before the fixed-host check.

| Resource | Limit |
| --- | --- |
| Grant file / mounts / allowed candidates | 16 KiB; at most 8 live mounts; 1..4 paths per mount |
| Ordinary component bytes | 8 MiB, bounded read of limit + 1; immutable snapshot after checking |
| Each guest call | 100,000 fuel including initialization/post-return; 1-second admission deadline; scheduled 10 ms epoch checks |
| Guest store | 64 KiB Wasm stack; at most 2 memories of 16 MiB each; 2 tables of 4,096 elements; 8 core instances |
| Descriptor / presentation / guest error | 16 KiB / 16 KiB / 1 KiB UTF-8, checked after lifting |
| Declared properties / events | At most 8 / 4; one scalar per property/event |
| Topology per mount | At most 64 nodes, depth 8 including root, at most one surface |
| Surface | Width/height 32..512; finite coordinates -2,048..2,048; radius 0..2,048; increasing rectangle bounds; polygons at least 3 points |
| Outstanding work | One execution worker/job, one pending event globally, one latest dirty snapshot per mount; bounded candidate loader with one latest replacement request |

Compilation/preflight remains serialized off the UI thread; do not spawn compilers
per request. Compilation cannot presently be interrupted. Canonical lifting and
JSON parsing allocate before response acceptance. Fuel/epochs do not bound
compilation, filesystem latency or whole-process memory and are not hard real-time
deadlines. These limits retain the existing selected-local-development trust
boundary; this is not an untrusted distribution or stable SDK claim.

## Implementation and reproduction acceptance

The implementation sub-batch must supply focused conformance fixtures for:

1. Valid typed snapshots; missing/extra/duplicate/wrong-type/out-of-range values;
   incompatible WIT/imports; malformed/oversized data and bounded guest faults.
2. Two rating instances plus shared progress; changing A preserves B/unrelated
   edits and IDs; equal/unrelated writes invoke no guest; 37/63 produce different
   generated geometry on the same host.
3. Event domains/destinations, disabled/hidden/busy activation, conflicts/A-B-A,
   duplicate/obsolete completions, render failure and recovery with stable IDs.
4. Targeted compatible replacement; incompatible candidate preserving live work;
   remove/remount cleanup and stale-result rejection without a document reload.
5. Required default/optional/affected experiment checks and observed Windows
   pointer/keyboard, clipping/resize, accessibility names/ranges and reader output.

Then freeze/hash the common host executable and interface/fixtures for the
separate independent-author sub-batch. Build A/B guests from the public handoff,
replace one mount on that exact host and record guest/host hashes, author type,
provided context, assistance, questions and outcomes. Any host fix invalidates
that freeze and requires affected checks before a new one. Reference builds do
not establish independent authorship. C1 passed with a separate agent. The [P1 register](planning/Developer-Preview-Plan.md#acceptance-register-and-manual-handoff) records the completed preview and the limits of the Windows trial.

The original contract-only checkpoint needed no manual tests. Runtime manual
checks and their performed/pending status belong to the linked implementation
guide/evidence; this contract alone supplies no acceptance claim.
