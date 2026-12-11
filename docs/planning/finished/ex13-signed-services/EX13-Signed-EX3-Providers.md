# EX13 signed local EX3 service providers

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following the user's explicit implementation request.
**Status:** Complete within standalone local headless Windows scope on 20 October 2026. Tested baseline `8e7fd96` plus these uncommitted changes; no commit was created.

## Scope and exit

Reuse version-1 manifests, SHA256, exact-byte detached Ed25519 signatures and host-pinned keys for EX3 provider selection. Authenticate before compilation/execution, retain actual service WIT and import checks, and replace a provider only after full preflight. Add a matching standalone checker and synchronous reload session. Preserve explicit consumer selection, restricted delegation, fresh stores and resource budgets.

**Exit:** compatible signed A/B providers on one unchanged EX3 host and consumer; reject unsigned, wrong-key, modified or incompatible candidates while the current provider remains callable; repair/recovery and checker agreement.

- [x] Shared package authentication and signed provider configuration/preflight.
- [x] Focused authentication, immutable selection, contract/authority and failure/recovery tests.
- [x] Production signed A/B, rejection/preservation and repair on one unchanged host/consumer; checker agreement.
- [x] Required workspace, shared verifier and excluded EX3 host checks; existing guest/runtime regression driver.
- [x] Implementation docs, optional CLI repeats, status/index and Markdown/local-link/diff checks.

This is standalone and headless. No browser service integration, signed consumers, remote delivery, registry, updates, key lifecycle, broader permissions, new interfaces or public SDK. [Roadmap](../../JSON-Browser-Main-Plan-and-Roadmap.md); [existing EX3 scope](../ex3-replaceable-services/EX3-Replaceable-Services.md).

## Implementation and boundary

The existing browser manifest/SHA256/Ed25519 verification was extracted unchanged into the small excluded `experiments/local-package` library. A direct comparison with the original verifier confirmed identical source logic after removing browser-only EX1 adapters. Browser EX1/EX2/EX4 reuse that library through their existing optional features; default browser dependencies exclude it and all extension hosts. The standalone EX3 host depends on it without browser/engine/protocol dependencies. The root lockfile adds only this local package; the EX3 lockfile adds existing-version ring/platform dependencies. No existing registry packages were upgraded.

`SignedProvider` pins local module/manifest/signature/key configuration. The standalone `--check-signed-package ex3` and `Session::reload_signed_provider` share authentication and actual `Prepared::new` validation, before provider execution. Replacement commits only after preflight. The synchronous `signed-session` accepts `call TOTAL COMPLETED`, `reload` and `quit`, retaining the consumer and pinned selection throughout. Failed admission leaves the selected immutable provider callable. Signed mode has no raw/unsigned fallback. Resource ceilings, restricted import/delegation and fresh-store recovery are unchanged; runtime failures do not automatically roll back an accepted provider.

The checker does not initialize/invoke code. Signed trap/spin/oversized-result providers therefore pass compatible preflight and fail only when called. Initial production fault checks exposed long Wasm backtraces hiding the cause in the bounded diagnostic; preserving both the beginning and end within 1,024 characters fixed this. The final production verifier passed all runtime error/recovery cases.

## Checks and evidence

Required commands passed with the existing GNU Rust toolchain, cached dependencies and `CARGO_INCREMENTAL=0`:

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace --quiet
cargo build --offline --locked --workspace
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo test --offline --locked --workspace --all-features --quiet
cargo build --offline --locked --workspace --all-features
# Also all-target Clippy for browser ex1, ex2 and ex4 individually.
cargo fmt --manifest-path experiments/ex3/host/Cargo.toml --all -- --check
cargo clippy --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target --quiet
cargo build --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target
# Shared library: separate fmt, all-target Clippy, test and build also passed.
.\experiments\ex3\verify.ps1 -Offline
.\scripts\verify-signed-ex3-providers.ps1 -HostExecutable target/ex13-host/ex3-host.exe
```

Default workspace: **150 passed, one existing ignored native fixture**. All features: **202 passed, three existing ignored native fixtures**. EX3 host: **8 passed**, including four new focused signed-provider tests. The shared library has no own test cases; both host/browser production callers exercise it. Full workspace tests and OpenSSL ran with normal access for the already-known storage/loopback/MSYS prerequisites. Logs: ignored `target/ex13-default-tests.log` and `target/ex13-all-features-tests.log`.

Focused signed cases cover host-only local paths/key/module selection; signature sizes and exact authenticated bytes; wrong keys, module/interface mismatch, unknown metadata fields, manifest/component bounds, actual WIT/signature/import rejection before initialization; immutable A/B snapshots, failed-reload identity preservation and repair; signed initialization/call/cleanup/output faults with unchanged budgets and explicit recovery. Mixed-slash UNC paths also reject.

The original EX3 driver rebuilt consumer/provider guests from isolated public source under ignored `target/ex3-isolated-62b94c5dc8eb4cd28a9cf652d8522f19/`; imports/exports, A/B, typed errors, provider trap/fuel/output and consumer quota/trap recovery passed. Log: `target/ex13-ex3-driver.log`. The final unchanged EX3 executable repeated all six raw proof/recovery commands with those same components after the diagnostic correction. This does not claim a new independent-author exercise or other-platform evidence.

The OpenSSL 3.5.5 signed verifier passed **26 production checker assertions** and **47 assertions in one live session**. Retained fixtures, disposable keys/public key, checker output and `session.txt`: ignored `target/ex13-signed-services/5f03a2e181f1422da257a219f967a465/`.

| Scenario | Observed headless result |
| --- | --- |
| Signed A / B | A returns `Consumer: 2 remaining (provider A)`; reload B returns `Consumer: 1/3 completed; 2 left (provider B)` in the same process/consumer. |
| Typed invalid counts | `call 1 2` returns `RESULT Err(())` before and after replacement/repair. |
| Rejected candidates | All 13 invalid signed/missing/modified/incompatible candidates fail both checker and live reload. B remains callable after every rejection. |
| Runtime faults | Signed trap/spin/oversized-result packages pass compatible checker preflight, fail on invocation, then recover through explicit signed B reload. |
| Repair | Repaired files at the same authorized live path reload signed A; calls and checker succeed. |
| Host configuration | Invalid keys/commands and remote paths reject with exit 2; no provider permissions are inferred from metadata. |

The production EX3 host and consumer hashes were unchanged throughout signed A/B/rejection/repair:

```text
host     D0383CC00A8ACA58CE2918A8D7F37D92E7CFCC8CE4C6A9D4884038CF42AE5796
consumer C1FC6969E7056212B7A2A8B4B3EDD93FD2FFEF56F72F2E23F1D3834947EC3B24
```

Provider A SHA256: `5C46F9DB4599F104AB6CC29A4A09EED225E448E32665686E3B0A87C595DEA886`; B: `E32E40C46A0C0C704D521AE6DF56693084180D2D9A6B804230BB6F0C72000320`.

Browser package regressions on unchanged all-feature executable `A7EA6E2E4D83C528CBD0E5F12079F5C04004DF1D18A92B5042A8C300047987B3` passed **19 signed EX1**, **16 signed EX2**, **17 signed EX4** and **27 unsigned checker** assertions. Retained output directories: `target/ex10-signed-packages/610aa0e6be754467a1db1362a41ab88f/`, `target/ex11-signed-native/cc58127d23b64c7cbb65eda585b2dfb6/`, `target/ex12-signed-drawing/af054f0f42744b21bf9be930eaaa0e30/` and `target/ex9-package-checker/38a2c0d849954a028cdfd600ef70d40a/`.

Formatting, PowerShell syntax, Markdown structure/local links and `git diff --check` passed. No native GUI was started or required for this headless-only scope; browser verifier extraction changed no native behavior.

## Manual handoff and checkpoint

**No manual tests are needed for this change:** focused host tests and the automated production checker/live-session driver cover the selected headless behavior. The [exact setup, commands, optional interactive steps and expected results](../../../SIGNED_EX3_PROVIDERS.md#automated-acceptance-and-optional-cli-repeat) allow reproduction. User repetition is optional; no selected acceptance remains pending.

EX13 is complete within its standalone local headless Windows boundary. Signing authenticates selected provider bytes only; it does not authenticate consumers, grant new authority, enforce freshness/rollback, bound compilation/whole-process memory or establish safe public distribution. Existing lexical file checks do not guarantee symlink containment. No subsequent roadmap work was started.
