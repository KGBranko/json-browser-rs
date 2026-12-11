# EX3 - independently replaceable services

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 18 October 2026, following Branko's request to continue after the committed EX2 checkpoint. **Status:** complete within the selected local headless boundary; see the [service-replacement evidence](EX3-Service-Replacement-Evidence.md). All declared checks passed. User repetition is optional; EX4 remains planned and unselected. The [main roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md) and [planning rules](../../README.md) apply.

## Frozen outcome

A separately built Wasm consumer imports `json-browser:ex3/task-service@0.1.0` from a separately loaded local provider. The service accepts total/completed u32 counts and returns a string or a typed unit error for invalid counts. Consumer code adds its own wording. A compatible second provider changes service wording after explicit reload in the same host process without recompiling consumer or host. Wrong versions/signatures/imports fail clearly. Failed provider preflight preserves the selected provider.

Use an excluded synchronous headless experiment under `experiments/ex3`: independent consumer/provider packages and lockfiles, a small standalone host, the installed Windows GNU toolchain and already pinned Wasmtime/wit-bindgen/wit-component versions. No browser, protocol, engine or UI behavior changes. This proof satisfies the roadmap's stated EX3 outcome without adding a registry, resolver, worker, UI or SDK.

## Authority and execution

The trusted CLI explicitly selects both local module files. The consumer may import only the exact versioned task service and its single function. The provider may import nothing; it receives no filesystem/network/WASI/state/engine authority. Its separate administrative marker export is deliberately not delegated. A host adapter forwards only the two scalars and bounded result to the selected provider, using separate fresh stores; it contains no summary implementation. This is host-brokered component execution, not an offline composed binary.

Allow one provider call across consumer initialization, exported work and cleanup. Apply finite fuel/stack/memory/table/instance ceilings separately to each fresh store; document the combined budget. Limit raw file reads and lifted string acceptance. Failed/trapping/fuel-exhausted work is discarded with its store and a later invocation can recover. Compiler/file latency and allocations during lifting are not total process limits. No concurrent requests or persistent provider state are introduced.

## Finite acceptance

1. Build consumer and provider from isolated directories containing only their public source/WIT/manifest/lockfile. Inspect actual imports/exports.
2. Run compatible provider A/B reload in one host process with unchanged hashed host and consumer artifacts. Verify service-dependent output, consumer-owned wording and typed invalid-count behavior.
3. Reject missing authorization, unrelated consumer imports/provider administrative access, provider host imports, wrong version/signature and malformed/oversized modules before invocation where applicable. Verify failed preflight retains the previous provider.
4. Demonstrate delegated-call quota, provider trap/loop/oversized-result failures, consumer execution failure, canonical cleanup limits and subsequent fresh-store recovery. Keep tests focused on this cross-component boundary.
5. Run required workspace checks plus explicit experiment formatting/Clippy/tests/builds and real guest driver. Confirm default normal dependencies and root lockfile remain unchanged. Record measured artifact hashes, commands and limits.
6. Update implementation docs, indexes and completion evidence. No native manual checks are needed for this headless-only change; supply optional exact CLI repeat instructions. Stop after this checkpoint, leaving EX4 unselected and all work uncommitted.
