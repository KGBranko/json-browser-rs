# Signed local EX4 drawing packages

The optional `ex4` feature accepts signed drawing packages with the existing [Ed25519 signature/key format](SIGNED_EX1_PACKAGES.md#signature-and-exact-bytes) and [version-1 manifest](LOCAL_MODULE_PACKAGES.md#manifest-version-1). Host launch configuration selects the local document/module, manifest/signature paths, pinned public key, parent and string/bool property keys. Package metadata cannot select trust or grant permissions.

## Launch and checker

```powershell
cargo build --locked -p json-browser --features ex4
& .\target\debug\json-browser.exe --ex4-signed-package examples/task-status-ex4.json task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex component-slot taskLabel taskDone
& .\target\debug\json-browser.exe --check-signed-package ex4 task-status C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

Syntax: `--ex4-signed-package DOCUMENT MODULE_ID MANIFEST.json SIGNATURE PUBLIC_KEY_HEX PARENT_ID LABEL_KEY COMPLETED_KEY`. All paths must be local. The public key is 32 raw Ed25519 bytes encoded as 64 lowercase hex digits, pinned at launch. The detached signature contains exactly 64 raw bytes over the exact manifest file, including whitespace and line endings. See the existing [author signing commands](SIGNED_EX1_PACKAGES.md#author-signing-example).

The authenticated manifest must declare `required_interface: "json-browser:ex4/drawing@0.1.0"` and the selected module ID. Its SHA256 binds the exact component bytes. The component must export both `json-browser:ex2/composition@0.2.0` and `json-browser:ex4/drawing@0.1.0` with the existing signatures and no imports. A valid signature cannot bypass either contract or the description/resource limits.

The checker supports signed `ex1|ex2|ex4`. Exit codes remain `0` for package preflight success, `1` for signature/manifest/bytes/WIT/description rejection and `2` for invalid command/key/path or unavailable feature. EX4 includes EX2 and works without EX1. A checker pass grants no browser authority and does not validate application properties, drawing target/frame attachment or native behavior. Those document-specific checks run before browser commit.

## Preparation and lifetime

The shared `verified_signed_bytes` authenticates one bounded manifest buffer against the pinned key, parses the same buffer and returns exact digest-checked component bytes. Authentication precedes compilation and guest execution. Existing EX4 preparation checks both actual interfaces before initialization or either bounded description. The complete candidate Engine/mount/View and drawing attachment must pass before replacement. Checked files are never reopened between verification and use.

F5/Ctrl+R reads fresh signed files. Success creates a fresh document/component instance; old work becomes stale. Rejection preserves the live drawing/module, edits, node IDs, authority and valid pending events. Events continue from the committed immutable module even when disk files are invalid. There is no fallback to unsigned loading in signed mode.

The existing host owns Vello CPU rendering, clipping/transforms, input/hit geometry, disabled/hover/pressed states, focus and accessibility. Property updates preserve surviving identities and exact subscriptions; equal writes remain no-ops. Removal cleans up drawing/controls/semantics and invalidates old events; reload can remount. Navigation away revokes the grant; returning does not reauthorize it. Worker and execution limits are unchanged.

## Manual verification

Setup from the repository root, using OpenSSL 3+ and retained EX4 A/B components:

```powershell
. .\scripts\use-local-rust.ps1 # optional workspace-local toolchain
cargo build --locked -p json-browser --features ex4
.\scripts\verify-signed-ex2-packages.ps1 -Mode ex4
```

The shared component verifier defaults to `target/ex4-components/default.wasm` and `variant-b.wasm`, with `target/ex2-components/default.wasm` for a missing-drawing rejection. It accepts `-Checker`, `-ComponentA`, `-ComponentB`, `-CompositionComponent` and `-OpenSsl`. If components are absent, follow the [EX4 guest build](../experiments/ex4/README.md) and [EX2 build](planning/finished/ex7-native-packages/EX7-Native-Component-Packages.md#manual-tests-optional-repeat). Expect **17 passing CLI assertions**, including signed A/B, wrong host key, unsigned/wrong-signer/modified packages, incompatible contracts, repair and command errors on an unchanged checker. Fixtures, disposable keys and outputs stay under ignored `target/ex12-signed-drawing/<run>/`.

Set `$signedRun` to the absolute evidence directory printed by the verifier:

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
& .\target\debug\json-browser.exe --ex4-signed-package examples/task-status-ex4.json task-status (Join-Path $signedRun 'live/manifest.json') (Join-Path $signedRun 'live/signature.bin') $publicKeyHex component-slot taskLabel taskDone
```

Keep the browser open. Use a second terminal with the same `$signedRun` and publishing helper; do not rebuild between cases.

1. A shows the seal drawing as **Complete task**. Activate it: expect the completed frame, **Reopen task**, and checked Host completion. Tab/Shift+Tab should move visible focus; Space on the drawing toggles it.
2. Empty **Task label**: expect disabled input. Restore a label: the drawing becomes interactive. Check that UI Automation exposes a named Button. Native screen-reader speech is separate.
3. Publish `b`, press F5: expect a fresh diamond drawing on the same browser. Activate it and confirm the completion property changes.
4. Edit Task label and increment the host counter. Publish `unsigned`, F5: expect a signature-read error with B, edits and counter preserved. The drawing must still toggle completion.
5. Repeat with `wrong-signer`, `manifest-change`, `component-change`, `incompatible-interface` and `missing-drawing`: expect selected-key/signature, digest or interface errors, preserving the live drawing and events. Ctrl+R also retries safely.
6. Publish `a`, F5: expect fresh A and initial values without restart. Resize/scroll to confirm clipping; the drawing stays within its host surface. **Remove component** removes drawing/controls/semantics; F5 remounts it. Close the test window.

**Status:** all selected automated and native checks were performed successfully by the agent on Windows; repeating is optional and no user acceptance remains pending. See the [EX12 evidence](planning/finished/ex12-signed-drawing/EX12-Signed-EX4-Packages.md). Automated headless/pixel tests, observed native input/semantics and actual screen-reader speech are distinct evidence categories.

## Limits

Local host-selected trust only. No remote delivery, registry, updates, key discovery/rotation/revocation/expiry, freshness/rollback policy or broader permission delegation. Older compatible signed releases remain selectable. Existing compilation/canonical-lifting/whole-process resource limits and lexical filename checks remain; no filesystem sandbox, symlink containment, public SDK or hostile-code distribution guarantee is added.
