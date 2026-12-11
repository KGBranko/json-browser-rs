# EX1b B2 local authorization and module preflight

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Scope:** B2 of the [adopted integration contract](../../JSON-Browser-Main-Plan-and-Roadmap.md#ex1b-integration-contract). One explicit local development grant, immutable compatible module snapshot and transactional document lifetime are delivered. B3–B5 and the combined EX1 checkpoint remain pending.

## Delivered behavior

- An opt-in browser feature `ex1` accepts `--ex1-local DOCUMENT MODULE_ID COMPONENT.wasm`. Both paths use existing explicit local-source syntax; remote/network-share sources and invalid logical identifiers are rejected. A feature-enabled launch without that configuration keeps ordinary behavior.
- The selected source and logical module bind host authority. JSON cannot select executable paths or authorize itself. Source identity uses the existing lexical absolute path model; aliases do not broaden the grant. This remains selected local development code, not a filesystem sandbox or untrusted distribution policy.
- The existing loader thread reads/parses the selected document, checks every declaration, and compiles/preflights bounded ordinary binary component bytes. Imports and incompatible contracts are rejected before instantiation. Hidden nodes and nested append payloads cannot bypass authorization. No guest initialization or exported call occurs during preflight.
- Successful commit retains private immutable bytes and compiled pre-instantiation code. Reload reuses the same snapshot even if the component file changes or disappears. Restart is required to select rebuilt bytes. There is one grant/snapshot per launch; session-local identity 1 is not reused for another grant.
- Committed document generation is separate from load-request identity. Only successful replacement advances it. Failed candidates preserve current source, edits, runtime IDs, queued work, grant, snapshot and still-valid pending engine work. Successful reload starts a fresh document generation. Successful navigation away revokes the grant; history cannot restore it.
- Obsolete preflight results are ignored before runtime allocation or authority changes. Event-loop exit invalidates pending loads and engine authority without a worker join. Compilation is serialized on the existing loader thread and cannot be interrupted; one latest pending load can wait behind it.
- Calculation activation currently reports unavailable, consumes its engine request and preserves the last summary. The calculation worker is B3, and no task-manager variant is added in this batch.

The [browser integration](../../../../crates/browser/src/ex1.rs) reuses the [extracted EX1a runtime library](../../../../experiments/ex1/host/src/lib.rs); the standalone CLI calls that same library. Protocol owns the structural logical-module check and engine construction/append reuse it. Handwritten host code retains `deny(unsafe_code)` with only generated bindings allowed, and safe compilation never deserializes precompiled native artifacts. No WASI or host functions are provided.

## Automated verification

Fresh checks used Windows GNU Rust 1.99.0 through the existing local toolchain helper. Workspace tests ran with local network access for the preexisting HTTPS loopback fixtures.

| Configuration/check | Result |
| --- | --- |
| Root formatting | `cargo fmt --all -- --check` passed |
| Default workspace Clippy, warnings denied | Passed |
| Default workspace tests/build | 95 tests passed; build passed |
| `--features ex1 --target-dir target/ex1-host` workspace Clippy, warnings denied | Passed |
| Opt-in workspace tests/build | 102 tests passed: 17 protocol, 32 engine, 53 browser; build passed |
| Excluded EX1 host formatting/Clippy/tests/build | Passed; all eight runtime tests passed from the extracted library |
| Standalone CLI smoke | Default component inspected with zero imports/exact contract; A returned `50% complete; 1 task remaining.`, B returned `Summary B: 50% complete; 1 task remaining.` |
| Default runtime/build dependency tree | No Wasmtime, wit-component or wit-bindgen dependency |
| Lockfile comparison | 82 added optional packages; no existing package name/version pair removed or replaced |
| Markdown/local links and whitespace | Passed |

Seven new browser tests exercise explicit configuration rejection, actual loader-thread event delivery, immutable snapshot reuse, committed generation changes, failed reload preservation, unauthorized hidden/payload/remote candidates, revocation/history, reordered results, close, malformed/truncated/oversized modules, forbidden imports and missing contracts. A real component with trapping initialization successfully preflights, then fails only on an explicit test call, establishing that preflight did not initialize it. Existing host tests retain signature-before-initialization and resource/cleanup recovery coverage. Fake calculation completions inspect pending-result validity without claiming a native worker.

The optional host dependency is absent from default compilation, although Cargo.lock necessarily records it. A pinned `wat` development dependency generates small binary fixtures during tests; production browser dependencies do not include that development tool. The host/guest standalone workspaces and lockfiles remain separate. The unchanged guest sources/variant builds and full EX1a driver were not rerun; the changed host and two existing real guest artifacts were checked as listed above.

## Observed native smoke

The Windows computer-use skill operated the real opt-in Winit window using an ignored synthetic document and a copy of the EX1a default component:

1. Explicit launch preflight loaded the authorized document and displayed its controls/address.
2. A native keypress appended `x` to the editable field. Replacing the document with invalid JSON and pressing F5 reported failure while retaining the edited field and page.
3. Restoring valid JSON and pressing F5 succeeded while the component file contained invalid replacement bytes. Authored field state reset and the retained snapshot remained usable for preflight.
4. Clicking Calculate showed the unavailable-execution title and preserved `Last summary`.
5. Clicking Navigate away loaded the hello document. Back reported missing host authorization while retaining hello and its source/address.
6. Alt+F4 closed the window; the process exited with code 0 and no panic.

The automation's literal text injection produced no visible edit; a normal key-style input was used and observed instead. This does not establish clipboard or IME support. Transient files/logs remain ignored under `target/ex1-b2-native*`; durable evidence is this record. No pending-compilation latency, native execution responsiveness or process-level resource measurement is claimed.

## Remaining limits and next batch

Compilation/code generation and all process allocations remain outside guest fuel/memory limits. Safe compilation cannot currently be cancelled; an obsolete compilation may delay a later load on the single loader thread. UI close requests no join and ignores late results, but does not kill a running compiler. Error acceptance/format truncation is not a compiler/host-allocation cap.

B3 must add one bounded calculation worker, no calculation backlog, interruption, busy admission retained until actual worker exit and event-loop completion. B4 adds the task-manager variant and snapshot/diagnostic presentation. B5 owns full guest/native button-to-summary behavior, pending-work responsiveness and the EX1 checkpoint. M10 and other roadmap work were not started. Changes remain uncommitted.
