# EX10 signed local EX1 packages

> Historical milestone record. Status, next-work and commit-state statements below describe the recorded run. See the [planning index](../../README.md) for current status and outstanding acceptance.

**Selected:** 20 October 2026, following the user's approval.
**Status:** Complete within the local opt-in EX1/Windows boundary on 20 October 2026. Verified baseline `96cd05f` plus these uncommitted changes; no commit was created.

## Scope and contract

Implemented `--ex1-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX` and `--check-signed-package ex1 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX`. They pin a host-selected raw Ed25519 public key (64 lowercase hex digits) with the selected local document/module/path. A detached file contains exactly 64 raw signature bytes over the exact bounded version-1 manifest bytes. No metadata selects keys or grants trust; unsigned modes retain their existing behavior. See the [signature contract, author setup and optional manual repeat](../../../SIGNED_EX1_PACKAGES.md).

Verify with the existing cached `ring` 0.17.14 library, optional under EX1. Authenticate before component compilation, then parse the same owned manifest buffer and hash/compile the same owned component bytes. Retain exact WIT/import checks, local authorization, budgets and transactional replacement. Signed reloads always validate fresh manifest/signature/component bytes against the pinned key. Missing, invalid, wrong-key or modified packages preserve the running document/module, edits, IDs, authority and still-valid pending work.

**Exit criterion:** load and replace two compatible, correctly signed EX1 packages on one unchanged browser; reject unsigned, wrongly signed or modified packages in signed mode without disturbing the current application. The checker must agree on those cases.

## Acceptance checklist

- [x] Shared authenticated preparation, bounded files and exact-byte verification; command/key/local-source selection and unchanged unsigned behavior.
- [x] Focused real component tests: signature, signer, manifest/component changes, actual WIT, immutable snapshots, A/B, pending work, revocation/recovery and checker agreement.
- [x] Production checker cases using independent OpenSSL signatures on compiled EX1 A/B packages, one unchanged executable.
- [x] Required default/all-feature formatting, Clippy, tests, builds; EX1 and EX2/EX4 feature separation.
- [x] Observed native A/B, unsigned/wrong-key/modified rejection retaining edits and continued execution, repair on one unchanged browser; exact manual repeat.
- [x] Documentation, planning/status reconciliation, Markdown/local links and diff check.

## Boundary

This proves possession of the host-selected signing key and integrity of the signed metadata/component. It adds no certificate identity, key discovery/rotation/revocation, expiry/freshness/rollback policy, downloads, registries, automatic updates, broader permissions or untrusted-code resource isolation. Compatible older signed releases remain selectable. Compiler time, canonical lifting and total process memory keep existing limits. Successful reload is a fresh document, not state migration; failed candidates preserve the current instance. EX2/EX4 signed packages are outside this slice.

## Automated evidence

Four focused signed-package tests passed with real Wasm components:

- Explicit document/module/manifest/signature/key selection and checker command errors; decoded key pinning and invalid key encodings.
- Exact signature/manifest bytes, missing/empty/oversized/invalid signatures, another signer, altered whitespace, changed components/digests, signed incompatible metadata/malformed JSON/actual WIT/imports, repair and checker agreement. A signed trap-on-initialization component passes preflight and traps only when explicitly invoked.
- A/B replacement, new authority generation, stale-result rejection, changing all package files after preparation without affecting the committed immutable snapshot, compatible older release selection, navigation revocation and obsolete preflight rejection.
- Failed signed candidates retain runtime nodes, edits, authority, snapshot and valid pending work; old committed code continues executing through the existing worker after each rejection.

Required commands passed with the local GNU Rust environment and cached locked dependencies (`CARGO_INCREMENTAL=0`):

```powershell
cargo fmt --all -- --check
cargo clippy --offline --locked --workspace --all-targets -- -D warnings
cargo test --offline --locked --workspace --quiet
cargo build --offline --locked --workspace
cargo clippy --offline --locked --workspace --all-targets --all-features -- -D warnings
cargo test --offline --locked --workspace --all-features --quiet
cargo build --offline --locked --workspace --all-features
# Also clippy --all-targets and build -p json-browser --features ex1, ex2, ex4 individually.
.\scripts\verify-signed-ex1-packages.ps1 -Checker target/ex10-host/json-browser.exe
.\scripts\verify-package-checker.ps1
```

Default: **150 passed, one existing native fixture ignored**. All features: **195 passed, three existing native fixtures ignored**. Tests ran outside the sandbox for existing persistence/loopback fixture access already established earlier in this session. No new fixture failures were accepted. Logs: ignored `target/ex10-default-tests.log` and `target/ex10-all-features-tests.log`. Default/EX2/EX4-only production checkers reject signed EX1 with exit 2. EX2/EX4 normal dependency trees exclude EX1. The sole lockfile change adds the already locked `ring` dependency to the browser's optional EX1 graph; no versions changed. Excluded experiment sources were unchanged, so standalone host/guest suites were not rerun.

The retained [signed verifier](../../../../scripts/verify-signed-ex1-packages.ps1) passed **19 production CLI assertions** using independently generated OpenSSL 3.5.5 Ed25519 signatures and retained compiled Rust EX1 A/B artifacts. It covers valid A/B, wrong host key, missing signature, another signer, invalid/short signatures, manifest/component/digest changes, signed incompatible interface/component/module/malformed metadata, repair and command errors. No guest rebuild or independent-author usability exercise is claimed. The same EX1-only production executable later drove native acceptance:

```text
53EE52F08B6473BEC2577976B9B8252D327D63F0AAF7993650DEF5201178A7FE
```

Fixture/output directory: ignored `target/ex10-signed-packages/1218de54ae4a43b6a90bc821e2e8edec/`. It includes separate cases, disposable test keys, the public key and a live copy for native changes. Public key for this throwaway run: `78bf0ff5e0bf6b5ea8df2b792ff466f2bbc6ff755abd39e686a09f69bbd000e9`. A component SHA256: `904498ABB64CF56B7293AB5EF8CB6475445E16703CDD7A5F526D83AF1CD569AB`; B: `87C9565A64819B2A6ACA94AD8699FFB5B50D59FCDC562CCAD3FBBA3D92EBA6A1`.

All **27 unsigned checker regression cases** also passed against the final all-feature executable (`4B53B9D168E2CA228083115D10173A4A8CFA87B03E7EB35841172D0DA4F2772A`), with outputs in ignored `target/ex9-package-checker/2bd49cefe1a74c74941eb6f902ed41a8/`. PowerShell syntax, Markdown/local links and diff checks passed.

## Observed native acceptance

The agent used the computer-use skill to operate one production EX1-only browser/window on Windows with `experiments/ex1/worker-smoke.json`. OpenSSL and native execution required normal desktop access outside the sandbox; the first sandbox browser launch exposed no targetable window. No production behavior or execution budget was changed. The working window and binary stayed unchanged throughout A/B, rejection and repair; its SHA256 above matched before/after. The test window was closed after acceptance.

| Scenario | Observed result |
| --- | --- |
| Signed A `1.0.0`, Calculate | `50% complete; 1 task remaining.` |
| Publish signed B `1.1.0`, F5, Calculate | Fresh document and `Summary B: 50% complete; 1 task remaining.` on the same browser. |
| Edit note, remove signature, F5 | Signature-read error; edited note, counts and B summary retained. Add one total and Calculate produced B's `33% complete; 2 tasks remaining.` |
| Publish B signed by a different key, F5 | Selected-key signature verification error; note and values retained. Add one completed and Calculate produced B's `66% complete; 1 task remaining.` |
| Alter exact manifest bytes without resigning, F5 | Signature verification error; note, counts and B's `66%` summary retained. |
| Change component bytes under valid signed B metadata, Ctrl+R | SHA256 mismatch; note/counts/summary retained. Calculate continued using authenticated B from memory. |
| Repair with signed A, F5, Calculate | Successful fresh A returned its original `50%` summary without restart/rebuild. |

UI Automation trees and native screenshots were observed. No new Narrator, other-platform, native long-running-guest or hostile-distribution evidence is claimed.

## Manual tests and checkpoint

**Status:** the agent performed all selected headless and native checks successfully. Repeating them is optional; no user acceptance check remains pending. The [manual setup, exact commands, steps and expected results](../../../SIGNED_EX1_PACKAGES.md#verification-and-optional-manual-repeat) cover the same finite cases, including fixture prerequisites and cleanup by closing the test window.

The selected exit criterion passed: two compatible signed packages loaded/replaced on one unchanged browser; unsigned, wrong-key and modified packages rejected without disturbing the running application; the checker agreed. This closes EX10 within scope and starts no subsequent roadmap slice. Broader interoperability/distribution and human developer usability remain separately scoped.
