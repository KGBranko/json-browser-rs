# EX5a C guest interoperability

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

Selected on 20 October 2026 by the request to continue with the next implementation. Status: **finished within the declared local headless scope**. This finishes EX5a only; independent-author acceptance and distribution remain open/unselected.

## Scope

Implement the existing `json-browser:ex1/calculation@0.1.0` interface in C, using generated bindings and a pinned workspace-local WASI SDK. Keep the EX1 host, browser and WIT unchanged. The resulting component must have no imports; using the SDK's C compiler/libc does not authorize WASI services.

Deliver a reproducible guest-only build, normal and replacement variants, and trap/fuel/memory/oversized-output probes. Verify empty, fractional, maximum and invalid counts, repeated fresh stores, compatible replacement on one hashed host executable, and recovery. Copy only the guest sources/WIT/build script to an isolated directory and build there with the same tools.

## Acceptance boundary

- Required: generated C bindings, compiled components and real headless execution through the existing EX1 CLI; all listed assertions pass with unchanged host hash.
- Required: normal workspace checks, isolated guest build, implementation documentation and reproducible commands with tool versions/hashes.
- No native GUI changes or required GUI checks in this slice.
- Independent-author reproduction remains a separate, unperformed interoperability gate. An agent building an isolated copy is not an independent author.
- Distribution, public ABI/SDK promises, permissions/packages/updates and other WIT interfaces remain deferred.

## Evidence

Tested on baseline `9c003f6bdc7aef0e8861baaf8d2af325817489af` plus the uncommitted EX5a additions, on Windows x64 GNU Rust 1.99.0. [Runnable instructions and optional repeat checklist](../../../../experiments/ex5/README.md) describe setup, expected outputs and remaining boundaries.

Official WASI SDK 34.0 Windows x64 (Clang 23.1.0-rc3) and wit-bindgen-cli 0.63.0 archives were downloaded into `.tools/ex5`, checked against their published SHA256 digests and extracted. [Setup script](../../../../experiments/ex5/setup-tools.ps1) records URLs/digests. C code and generated ABI glue compile with `-std=c11 -O2 -Wall -Wextra -Werror`; libc supplies allocation/string operations, without WASI services. Generated post-return frees owned returned strings. WIT text equality with EX1 is asserted before building.

`. .\scripts\use-local-rust.ps1; .\experiments\ex5\verify.ps1` passed **35 assertions**. Seven components (Rust reference and six C variants), plus the isolated C copy, passed the existing host's import/signature preflight with `imports=0`. Six exact summary cases and two typed-error cases each passed for Rust and C. C A/B substitution, 100 repeated fresh stores, trap, fuel exhaustion, denied 32 MiB growth, oversized output and valid invocations after each fault passed. Each fault/recovery pair launches separate CLI processes; repeated fresh-store execution is inside one process. This does not claim new same-process C fault/recovery or leak evidence.

The verifier copied only `guest/` source/WIT/build script into a fresh ignored `target/ex5-isolated/<run>/guest` directory and compiled all six variants there with explicitly supplied tools; its default component passed preflight and execution. This establishes source independence, **not independent-author reproduction**.

The unchanged EX1 host binary SHA256 throughout substitution was `688270E0EE1F65F28EE68C51904699A65EF35BF765B36397084C184BD019E9AE`. C default component: 52,522 bytes, SHA256 `0F00322E1A762597B9049FA5E4BBCAA6F1D6F45DC49FCFD06E65E4263C30970A`; C B: 52,557 bytes, SHA256 `B5E196876F86AF7D49A0CF80AFA6CA3735271162324094C056B30B484D97989C`. Representative C normal call: 5,207 fuel, 180.561 ms preparation, 0.229 ms first store, 0.068 ms mean repeated store. These observations are diagnostic, not performance guarantees. Full local transcript: ignored `target/ex5-verification.log`.

Required normal workspace checks passed: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo test --workspace --offline` (**148 passed, one existing manual fixture ignored**) and `cargo build --workspace --offline`. The first sandboxed test run stalled in existing loopback TLS fixtures and was interrupted; rerunning tests/build outside the network sandbox passed. Clippy reported environment hard-link cache fallback warnings, with no source lint failures. The normal workspace/manifests/lockfiles, EX1 host/guest and browser source are unchanged. New C builds and real guest checks are covered by the EX5 verifier; unchanged optional browser features were not rerun. Markdown/local links, PowerShell parsing and `git diff --check` were also checked.

No native GUI check was performed or required. No manual tests are needed for this change: the bounded implementation is headless and all required behavior has executable assertions. The README offers optional CLI repeats with exact expected results. Independent-author reproduction remains an explicitly unperformed later gate; no public interoperability/distribution closure is claimed. The host's existing compiler/process-memory/post-lift-allocation limits still apply; C-specific initialization/post-return fault injection, stack probes and other interfaces/platforms were not added to this slice.
