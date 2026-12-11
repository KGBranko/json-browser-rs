# EX1b B1 headless calculation boundary

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 17 October 2026.

**Scope:** B1 of the [adopted EX1b integration contract](../../JSON-Browser-Main-Plan-and-Roadmap.md#ex1b-integration-contract). Protocol and headless state semantics are delivered. B2–B5 and the combined EX1 checkpoint remain pending; this is not browser module execution.

## Delivered

- Strict experimental `ex1calculate` syntax: one logical module, exactly two numeric expressions and one declared top-level string output. Every branch validates; repeat-scoped actions are rejected.
- Ordinary engine construction rejects calculation declarations, including hidden nodes and nested append payloads. Dynamic append checks authority before node allocation. No browser path opts in.
- An explicit trusted-host engine constructor accepts document generation, grant and module-snapshot identity. Invocation checks actual `u32` values, snapshots them and emits one consumable request. One pending request is admitted; busy activation creates no backlog.
- Completion checks dispatched request/authority identity, current effective inputs, intervening real output writes and result size before one ordinary state write. Input A→B→A is allowed; output A→B→A conflicts. Equal writes remain no-ops.
- Cancellation/revocation invalidate engine results. Errors, conflicts, stale/duplicate results and invalid strings do not overwrite edits or the last summary. A matching failed/discarded completion releases the engine pending slot; mismatched completions preserve the current request.

Implementation is confined to [protocol](../../../../crates/protocol/src/lib.rs), the [engine calculation boundary](../../../../crates/engine/src/calculation.rs) and its centralized construction/append/write/action integration. No manifest, lockfile, browser implementation or EX1a harness changed. The workspace gains no dependencies.

## Verification

Fresh checks used the existing Windows GNU environment through `scripts/use-local-rust.ps1`:

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass; no source lint suppressions |
| `cargo test --workspace` | Pass: 95 tests, comprising 17 protocol, 32 engine and 46 browser tests |
| `cargo build --workspace` | Pass |
| Markdown/local links and `git diff --check` | Pass |

The eight new headless tests use a controllable fake host: dispatch is separate from completion. They cover strict grammar/inactive branches, repeat rejection, structural authorization rejection, exact integer bounds, count expressions, no persistent input subscriptions, one pending request, input equivalence/conflicts, output edits through host/action/input paths, equal results, stable runtime IDs, exact downstream reevaluation, duplicate/stale identities, cancellation/revocation, replacement generations, failures and recovery. Existing browser tests exercise layout/rendering/navigation regressions headlessly; no native window was observed in this batch.

The first full test run stalled in the two existing loopback HTTPS fixtures under network restriction and was interrupted. The full suite then passed with local network access. The compiler reported incremental-cache hard-link fallback warnings and copied cache files; these were environment diagnostics, not source lints or failing checks. An initial Clippy finding in the new output guard was corrected before the passing run.

## Remaining boundaries

B2 must bind a selected local document and module path through explicit developer configuration, snapshot immutable bytes, preflight compatible candidates off the UI thread and assign committed generations transactionally. Failed candidates must preserve live authority and valid pending work; successful navigation away must revoke it. HTTPS and unauthorized declarations must be rejected before candidate commit. B1's explicit constructor is a trusted engine API, not proof of those browser policies.

B3 must implement one bounded worker, interruption and event-loop delivery. Engine cancellation does not establish worker exit or free host capacity. B4 must add the task-manager variant, last-calculated explanation and bounded diagnostics. B5 must verify the real guest/native workflow, responsiveness, two guest versions with one browser binary, and the EX1 checkpoint. EX1a remains the separate evidence for Wasm resource limits; it was unchanged and was not rerun.

No worker, module I/O, Wasm execution, local grant UI/CLI, native responsiveness, successful/failed navigation grant lifetime or process-level resource guarantee is claimed here. B2 is the next bounded batch; M10 and later roadmap stages were not started. Changes remain uncommitted.
