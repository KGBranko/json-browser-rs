# EX3 - service replacement evidence

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Completed:** 18 October 2026. **Revision:** HEAD `6c975e8` plus this uncommitted EX3 experiment/documentation diff. **Status:** complete within the selected synchronous local headless scope. The [plan](EX3-Replaceable-Services.md) and [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) define this boundary. EX4 remains planned and unselected.

## Outcome

An independently built consumer imports a versioned task-summary service from an independently loaded provider. One host process reloads provider A then compatible B without recompiling/replacing consumer or host. Results change from `Consumer: 2 remaining (provider A)` to `Consumer: 1/3 completed; 2 left (provider B)`. The `Consumer: ` prefix is consumer-owned; all service wording comes from real provider Wasm. The host adapter only forwards arguments and checked results.

The explicit CLI selects modules; no guest can select paths. Consumer imports are restricted to the exact versioned single-function service. Provider imports are forbidden. Its unrelated administrative marker export is not forwarded. Exact versions/nested signatures are checked before guest initialization. Failed provider preflight leaves the previous selection intact. Runtime failure after successful selection is reported without automatic rollback. Fresh stores permit later invocation/reload recovery.

This is host-brokered execution through separate stores, not an offline linked binary. It establishes EX3's stated service-substitution outcome without introducing browser integration, persistent provider state, asynchronous services, registry/resolution or new JSON syntax. The administrative marker is synthetic and pure; actual privileged-provider delegation remains outside this proof.

## Performed automated checks

Commands used the installed Windows GNU Rust 1.99.0 environment, pinned Wasmtime 49.0.3/wit-bindgen 0.63.0/wit-component 0.262.0 and cached dependencies with offline/locked flags. Each excluded package owns a lockfile. Root lockfile and browser normal dependencies are unchanged.

| Check | Result |
| --- | --- |
| Workspace formatting | Passed |
| Default workspace Clippy, all targets, warnings denied | Passed |
| Default workspace tests | 148 passed; one existing manual fixture ignored |
| Default workspace build | Passed |
| EX3 host formatting/Clippy/tests/build | Passed; four host regressions |
| Consumer/provider formatting and Wasm-target Clippy, all targets/features, warnings denied | Passed |
| Native consumer/provider unit-test commands, all features | Passed; zero consumer cases, one provider summary case |
| Independent isolated release guest builds and real service driver | Passed |
| Default normal dependency tree and root lockfile | No optional Wasmtime host; root lock unchanged |

Four host regressions cover exact version/signature/authority rejection before initialization, missing explicit provider selection, immutable compiled selection and failed-reload preservation, provider/consumer initialization/call/canonical-cleanup fuel limits, result bounds and fresh-store recovery. The independent driver also exercises real delegated provider traps/fuel/oversized strings and conditional consumer traps/second-call quota, followed by successful recovery. Unit tests do not depend on prebuilt guest files; real guest behavior is separately exercised by the driver.

Unchanged EX1/EX2 feature matrices were not rerun; this addition creates no workspace feature or application behavior. No native GUI or user acceptance was performed or claimed.

Documentation checks passed: UTF-8/fenced Markdown in 43 files, 417 local links, 42 anchors, PowerShell driver syntax, new-file whitespace and `git diff --check`.

## Actual component interfaces and artifact evidence

The driver copied only source, WIT, manifest and lockfile into fresh isolated consumer/provider directories. Neither guest depends on a private browser crate. Inspection of emitted components reported:

```text
consumer imports=["json-browser:ex3/task-service@0.1.0"]
consumer exports=["json-browser:ex3/client@0.1.0"]
provider imports=[]
provider exports=["json-browser:ex3/task-service@0.1.0", "json-browser:ex3/provider-admin@0.1.0"]
```

Both providers had those same interface names. Strict signature/authority checks accompany name inspection. The final driver completed A/B reload and all failure/recovery cases with these unchanged host/base-consumer hashes:

| Artifact | Bytes / SHA-256 |
| --- | --- |
| `target/debug/json-browser-ex3-host.exe` | `2E6E2805C8958570C4CA3765851CB316BD8F156471DF436F5842361AC7E11491` |
| `target/ex3-components/consumer.wasm` | 25,445 / `C1FC6969E7056212B7A2A8B4B3EDD93FD2FFEF56F72F2E23F1D3834947EC3B24` |
| `target/ex3-components/provider-a.wasm` | 26,616 / `5C46F9DB4599F104AB6CC29A4A09EED225E448E32665686E3B0A87C595DEA886` |
| `target/ex3-components/provider-b.wasm` | 26,681 / `E32E40C46A0C0C704D521AE6DF56693084180D2D9A6B804230BB6F0C72000320` |

Driver markers included provider A/B reload/typed errors/failed-preflight preservation, delegated `unreachable`, `fuel` and `result exceeds` failures with fresh-store recovery, consumer `quota exceeded` and `unreachable` failures with recovery on the same session, and `PASS isolated service replacement`. Temporary detailed logs/artifacts are under ignored `target/`; this record is the durable outcome.

## Limits and repeat instructions

One provider call is allowed across consumer initialization, exported work and cleanup. Each store receives 100,000 fuel including its own initialization/cleanup; at most 200,000 total guest fuel is available through this route. Each store has a 64 KiB Wasm stack, two memories of at most 16 MiB, two tables of at most 4,096 elements and eight core instances. Input file admission is 8 MiB; accepted provider strings are at most 1,024 UTF-8 bytes before forwarding and consumer strings at most 2,048. Compiler/file latency and host lifting allocations are outside these limits. The synchronous proof has no wall-time watchdog, cancellation scheduler or native responsiveness claim.

**No manual tests are needed for this change:** the implementation is headless and its stated outcome is covered by automated tests and real compiled components. The [experiment guide](../../../../experiments/ex3/README.md) provides exact setup, optional CLI repeat commands and expected output. The agent performed all declared checks; no declared acceptance remains pending. User repetition is optional.

The checkpoint retains EX3 as a standalone local experiment. Browser integration, persistent/asynchronous/concurrent services, actual privileged providers, other platforms/languages/authors, distribution/hardening and a stable public SDK remain unverified or outside scope. No native UI work, EX4 work or commit is implicit.
