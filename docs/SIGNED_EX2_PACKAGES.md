# Signed local EX2 native component packages

The `ex2` feature accepts signed native composition packages using EX10's [signature/key format](SIGNED_EX1_PACKAGES.md#signature-and-exact-bytes). No new algorithm, manifest schema or trust mechanism is introduced. Host configuration selects one local document/module, manifest/signature paths, a pinned public key, mount parent and label/completion property keys. Package metadata supplies none of those permissions or mappings.

## Launch and checker

```powershell
cargo build --locked -p json-browser --features ex2
& .\target\debug\json-browser.exe --ex2-signed-package examples/task-status-ex2.json task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex component-slot taskLabel taskDone
& .\target\debug\json-browser.exe --check-signed-package ex2 task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

The trusted public key is exactly 64 lowercase hexadecimal digits encoding 32 raw Ed25519 bytes, selected independently of the package and pinned in the grant at startup. The detached signature is exactly 64 raw bytes over the entire exact UTF-8 version-1 manifest file. Any JSON whitespace, field order or line-ending change needs a fresh signature. The manifest's `module` must match the launch argument and `required_interface` must be `json-browser:ex2/composition@0.2.0`; its authenticated SHA256 selects exact component bytes. The remaining manifest rules are the existing [local package contract](LOCAL_MODULE_PACKAGES.md#manifest-version-1). Use the [author signing commands](SIGNED_EX1_PACKAGES.md#author-signing-example) for the same manifest/signature encoding.

Syntax: `--ex2-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX PARENT_ID LABEL_KEY COMPLETED_KEY`. All paths must be local; URLs and network paths reject. Only the host selects the mount parent and existing string/bool state keys. EX2-only builds support this without EX1; the default build reports an unavailable EX2 checker mode. The `ex4` feature includes EX2, and supports [signed drawing packages](SIGNED_EX4_PACKAGES.md). Raw and unsigned modes retain their existing behavior; signed EX2 never falls back to them.

The checker uses `--check-signed-package ex1|ex2|ex4 MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX`, with existing exit codes: `0` package preflight passed, `1` package/signature/WIT/description rejected, `2` invalid command/key/local path or unavailable feature. A checker pass does not bind an application, grant authority, mount controls or certify native behavior. Application parent/property/mount validation still occurs before browser commit.

## Preparation and lifetime

`local_package::verified_signed_bytes` is shared with signed EX1. It reads the bounded manifest once, verifies a bounded detached signature against the pinned key, parses that same authenticated buffer, validates the selected module/interface and reads/hash-checks the component. EX2 compiles that exact owned component buffer using its existing `Module::prepare`. No manifest/component reopen occurs between verification and use. Signature verification precedes compilation, guest initialization and all description code. The actual no-import composition WIT/signatures are checked before initialization; `describe` then executes in a fresh limited store with the existing JSON constraints. Signed metadata cannot bypass those checks.

The ordinary EX2 candidate Engine/mount/View path validates the parent, property types and subtree before transactional commit. F5/Ctrl+R rereads the manifest/signature/component against the pinned key. Success is a fresh document/component generation and invalidates old work; state migration is outside scope. Failure preserves the mounted component, current edits, node IDs, authority, immutable snapshot and still-valid pending event. Titles/stderr explain the failure; events continue using the last committed module even when disk files are invalid.

Property updates, exact actual-read subscriptions, same-value no-ops, event identity/conflict checks, the single occupied worker slot and fuel/store/stack/output/deadline limits remain unchanged. Native layout, keyboard/focus and AccessKit semantics remain host-owned. Removing the component cleans up its controls/semantics and invalidates old events; reload can remount. Navigation away revokes the grant. Returning to the host document leaves the component unmounted; checking a package does not reauthorize it.

## Verification and optional native repeat

The [EX2 signed verifier](../scripts/verify-signed-ex2-packages.ps1) signs retained independently compiled Rust EX2 A/B components with OpenSSL 3+ and checks one unchanged production executable. It generates disposable keys, valid/rejection fixtures and command outputs under ignored `target/ex11-signed-native/<run>/`; it does not build or download anything.

Setup from the repository root:

```powershell
. .\scripts\use-local-rust.ps1 # only for the optional workspace-local toolchain
cargo build --locked -p json-browser --features ex2
.\scripts\verify-signed-ex2-packages.ps1
```

Prerequisites: OpenSSL 3+ on PATH and `target/ex2-components/default.wasm` / `variant-b.wasm`. If needed, use the [existing EX2 build steps](planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md#manual-tests-optional-repeat) first, then build the browser. The verifier accepts `-Checker`, `-ComponentA`, `-ComponentB` and `-OpenSsl` paths. Expect **16 passing assertions**: valid A/B, wrong host key, missing/another-signer/invalid signatures, manifest/component/digest changes, incompatible metadata/actual contract, repair and command errors. The executable SHA256 must remain unchanged.

Set `$signedRun` to the absolute fixture directory printed by the verifier, then launch A with the same browser throughout:

```powershell
$publicKeyHex = [IO.File]::ReadAllText((Join-Path $signedRun 'public-key.txt'))
function Publish-SignedCase([string]$name) {
    foreach ($file in @('component.wasm','manifest.json','signature.bin')) {
        $source = Join-Path $signedRun "$name/$file"
        $destination = Join-Path $signedRun "live/$file"
        if (Test-Path -LiteralPath $source) { Copy-Item -LiteralPath $source -Destination $destination -Force }
        elseif (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination }
    }
}
Publish-SignedCase a
& .\target\debug\json-browser.exe --ex2-signed-package examples/task-status-ex2.json task-status (Join-Path $signedRun 'live/manifest.json') (Join-Path $signedRun 'live/signature.bin') $publicKeyHex component-slot taskLabel taskDone
```

Keep the browser open. Define the same `$signedRun` and publishing helper in a second terminal; do not rebuild between cases:

1. A shows a column with `Open: Review the component contract` and **Complete task**. Click it; expect **Completed/Reopen task** and checked Host completion. Tab/Shift+Tab should move visible focus; Space on the focused component button reopens it.
2. Empty **Task label**; expect a disabled component Button. Restore a nonempty label; the component updates and becomes interactive.
3. Publish `b`, press **F5**. Expect a fresh document, B's row with **In progress/Finish task**, and no browser restart. Click Finish task; expect **Finished/Reopen task**.
4. Edit Task label and increment the host counter (scroll if necessary). Publish `unsigned`, then F5. Expect a signature-read error while the label, counter and mounted B remain. B's button must still toggle completion.
5. Publish `wrong-signer`, then F5. Expect selected-key signature verification failure with the same live values; B remains usable.
6. Publish `manifest-change`, then F5. Expect signature verification failure with edits retained. Publish `component-change`, then **Ctrl+R**; expect SHA256 mismatch and continued B events from memory.
7. Publish `a`, F5. Expect a fresh A with initial properties. **Remove component** should remove its native controls/semantics; F5 remounts them. Close the test window.

**Status:** all selected checks above were performed successfully by the agent on Windows. Repeating is optional; no user acceptance remains pending. See the [EX11 acceptance record](planning/finished/ex11-signed-native/EX11-Signed-EX2-Packages.md) for dated results. Headless cases, observed Windows input/semantics and actual screen-reader speech remain separate evidence categories.

## Limits

Same local trust boundary as EX10: key possession and signed bytes, without certificate identity, key discovery/rotation/revocation, expiry, freshness/rollback, remote delivery, registries, updates or broader permission delegation. Compatible older signed releases remain selectable. Guests still import no host services. Compiler time, canonical lifting and whole-process memory retain existing limits; filename checks remain lexical without a filesystem sandbox or symlink-containment guarantee. Signed EX4 has its [own contract and acceptance](SIGNED_EX4_PACKAGES.md); public untrusted distribution remains outside these slices.
