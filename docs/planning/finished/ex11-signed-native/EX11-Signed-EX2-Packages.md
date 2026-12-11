# EX11 signed local EX2 packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following the user's approval of this bounded slice.
**Status:** Complete within the local opt-in EX2/Windows boundary on 20 October 2026. Verified baseline `14f363d` plus these uncommitted changes; no commit was created.

## Scope and exit

Implemented `--ex2-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX PARENT_ID LABEL_KEY COMPLETED_KEY` and `--check-signed-package ex2 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX`. They reuse EX10's exact-manifest detached Ed25519 signatures, bounded files and host-pinned keys. Authentication precedes compilation/initialization/description, followed by existing digest, actual no-import composition WIT and bounded JSON description/mount validation. EX2 properties, events, focus, semantics, lifetime, local authority and execution budgets retain their existing paths. Signed EX4 remains unselected. See the [implementation contract and optional native repeat](../../../SIGNED_EX2_PACKAGES.md).

**Exit criterion:** load and replace two compatible signed EX2 packages on one unchanged browser; reject unsigned, wrong-key or modified packages without disturbing the running UI. The checker must agree.

## Acceptance checklist

- [x] Shared authentication for EX1/EX2 with no new algorithm/schema/trust rules; explicit local launch/key/module/property mapping and no signed-to-unsigned fallback.
- [x] Focused real-component tests for authentication before guest code, actual WIT/descriptions/limits, immutable snapshots, replacement, rejection preserving state/mount/events and lifecycle cleanup/revocation.
- [x] Independently generated OpenSSL signatures on compiled EX2 A/B packages; valid/rejection/repair checker cases on one unchanged executable.
- [x] Required default/all-feature checks and individual EX1/EX2/EX4 feature checks; EX2-only operation without EX1, EX1 and unsigned regression cases.
- [x] Native signed A/B/rejection/continued events/repair, properties, keyboard/focus/semantics and removal/remount on one unchanged production browser; clear manual repeat.
- [x] Implementation docs, status/index reconciliation, Markdown/local links, PowerShell syntax and diff check.

## Boundary

Same local developer-selected trust model as EX10. A key is selected by host configuration and pinned in the grant, never supplied by metadata. Signatures grant no extra application/host permissions and add no key lifecycle, freshness/rollback, registry, remote delivery or automatic-update policy. Existing compiler/canonical-lifting/whole-process resource limits remain. Successful explicit reload is a fresh document/component instance; failure preserves the current UI and valid pending events. Native UI Automation evidence is distinct from actual Narrator output or other-platform acceptance.

## Automated evidence

Four new focused tests passed in EX2-only and all-feature configurations:

- Host-selected local paths, module/key/property mappings, invalid encodings and unsupported signed EX4 checker mode.
- Authentication before guest initialization, then actual composition WIT/import validation before descriptions; missing/wrong signatures, altered manifest/digest/component, signed incompatible contracts with trapping initialization, initialization failure, malformed JSON and fuel exhaustion. Browser/checker results agree, and repair succeeds.
- Compatible A/B replacement, stale preflight/event rejection and compiling/committing only the authenticated snapshot even when all disk files change after preparation. Failed candidates preserve document generation, runtime nodes, mount identity, edits, module and valid pending events; the old worker/event path still executes.
- Removal invalidates old events; reload remounts with the same pinned key. Navigation revokes the grant, stale preflight cannot commit, and Back returns to an unmounted host document. A checker pass cannot reauthorize it.

Required commands passed with the local GNU Rust toolchain, cached locked dependencies and `CARGO_INCREMENTAL=0`:

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace --quiet
cargo build --offline --locked --workspace
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo test --offline --locked --workspace --all-features --quiet
cargo build --offline --locked --workspace --all-features
# Also clippy --all-targets and build -p json-browser --features ex1, ex2, ex4 individually.
.\scripts\verify-signed-ex2-packages.ps1 -Checker target/ex11-host/json-browser.exe
.\scripts\verify-signed-ex1-packages.ps1
.\scripts\verify-package-checker.ps1
```

Default: **150 passed, one existing native fixture ignored**. All features: **199 passed, three existing native fixtures ignored**. Full suites ran outside the sandbox for existing storage/loopback fixture access already established in this session. No new environment failures were accepted. Logs: ignored `target/ex11-default-tests.log` and `target/ex11-all-features-tests.log`. Default production rejects signed EX2 with exit 2. EX2/EX4-only normal dependency trees exclude EX1. The EX2-only production browser/checker handles signatures without EX1; the existing locked `ring` is enabled under EX2 without changing Cargo.lock or package versions. Excluded host/guest sources were unchanged and their standalone suites were not rerun.

The [signed EX2 verifier](../../../../scripts/verify-signed-ex2-packages.ps1) passed **16 production CLI assertions** using OpenSSL 3.5.5 signatures and retained independently compiled Rust A/B components. These cover valid A/B, wrong selected key, missing/other/invalid signatures, manifest/component/digest changes, incompatible declared/actual contracts, repair and command errors. Generated fixtures, disposable keys/public key and outputs are under ignored `target/ex11-signed-native/92733efb962c4130b683688eb22688e6/`. No fresh guest rebuild or new independent-author usability exercise is claimed.

The same unchanged EX2-only executable was used for the signed checker cases and native acceptance, with matching SHA256 before/after:

```text
774F5BEBDE5FABBC76BE18611A411D5DEF3F3E7C0D93FE1E282CFA523464B7ED
```

Throwaway public key: `2a9f9b5175a64c58ddf6dc3230324c909f4c747a12546b874b7827a6a648831b`. Component A SHA256: `B4C552344A57ACC029BE59BFC4C958771B9C5E0EBDD9B7AF32E8C65725B0E87C`; B: `114BB3A25267EEA050B5B1D0C7A98B01294F01E5529127631130506D588004E0`.

The final all-feature executable (`3A081862EE301BA1C835D927EC19D3EC22C676DDF3D009BA81B41D70F1827CF2`) also passed **19 signed EX1** and **27 unsigned checker** regression assertions. Outputs: ignored `target/ex10-signed-packages/360564a54bc6471489d191c3f7d25416/` and `target/ex9-package-checker/e29919cc4f96462fa4892f2c66a04e18/`. The EX1 verifier's unsupported-mode case now uses EX4 because signed EX2 is supported. PowerShell syntax, Markdown/local links and diff checks passed.

## Observed native acceptance

The agent operated one EX2-only production browser/window through the computer-use skill with `examples/task-status-ex2.json`, normal desktop access and the OpenSSL-signed fixture above. The binary/window remained unchanged throughout replacement, rejection and recovery. Screenshots and UI Automation trees were observed; state changes were confirmed after completion rather than inferred from attempted input. The window was closed after acceptance.

| Scenario | Observed result |
| --- | --- |
| Signed A `1.0.0` | A column with `Open: Review the component contract` and native Complete task Button. Activation produced Completed/Reopen task. Tab/Shift+Tab and Space reopened the task. |
| Properties and semantics | Empty Task label disabled the native Button; restoring a label updated the component and enabled it. Button names and host completion followed guest events. |
| Signed B `1.1.0`, F5 | Fresh B row with In progress/Finish task on the same browser. Activation produced Finished/Reopen task. |
| Edit label, remove signature, F5 | Clear signature-read title error with B and edited label retained. Host counter incremented to 1; B still reopened the task. |
| Publish another signer's B, F5 | Selected-key verification failure; edited label, counter 1 and B mount retained. B still completed the task. |
| Alter exact manifest bytes, F5 | Signature verification failure; B's Finished state, label and counter remained. |
| Alter component under authentic signed manifest, Ctrl+R | SHA256 mismatch; B, label and counter retained. B still emitted an event and returned to In progress using its immutable snapshot. |
| Repair signed A, F5 | Fresh A column, initial label/completion and counter 0 returned without restart/rebuild. |
| Remove component, F5 | Component controls/semantics disappeared while host controls remained; reload remounted fresh authenticated A. |

No new actual Narrator output, other-platform, sustained native long-running-guest or untrusted-distribution evidence is claimed.

## Manual tests and checkpoint

**Status:** all selected automated and native checks were performed successfully by the agent. Repeating is optional; no user acceptance task remains pending. The [manual setup, exact commands, steps and expected results](../../../SIGNED_EX2_PACKAGES.md#verification-and-optional-native-repeat) reproduce this finite scope.

The exit criterion passed: compatible signed EX2 A/B packages loaded/replaced on one unchanged browser; unsigned, wrong-key and modified packages were rejected without disturbing the running UI, and the checker agreed. EX11 is complete within scope. Broader key management, signed EX4, permissions and distribution remain separate; no subsequent slice was started.
