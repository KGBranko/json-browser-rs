# Signed local EX3 service providers

The excluded standalone EX3 host supports signed provider packages. It reuses the existing [version-1 manifest](LOCAL_MODULE_PACKAGES.md#manifest-version-1) and [exact-byte Ed25519 signature/key format](SIGNED_EX1_PACKAGES.md#signature-and-exact-bytes). The consumer remains an explicitly selected local component. This adds no browser service support or application JSON fields.

## Build and check

From the repository root, with the installed GNU Rust toolchain and cached dependencies:

```powershell
. .\scripts\use-local-rust.ps1 # optional workspace-local toolchain
cargo build --offline --locked --manifest-path experiments/ex3/host/Cargo.toml --target-dir target
& .\target\debug\json-browser-ex3-host.exe --check-signed-package ex3 task-service C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

The manifest's `module` must match the host-selected identifier, with `required_interface` exactly `json-browser:ex3/task-service@0.1.0`. For example:

```json
{
  "schema_version": 1,
  "module": "task-service",
  "version": "1.0.0",
  "required_interface": "json-browser:ex3/task-service@0.1.0",
  "component": "provider.wasm",
  "component_sha256": "REPLACE_WITH_64_LOWERCASE_SHA256_DIGITS"
}
```

Set the digest from the provider file, then use the existing [author signing commands](SIGNED_EX1_PACKAGES.md#author-signing-example). The detached signature is exactly 64 raw bytes over the entire manifest file; whitespace/line-ending changes require a new signature. The trusted public key is exactly 64 lowercase hex digits representing 32 raw Ed25519 bytes, selected independently of package metadata. Both library API and CLI pin it in the provider selection. No key file is reread on reload.

The checker exits `0` for authenticated manifest/component/actual provider contract success, `1` for package/runtime-preparation rejection and `2` for command/key/local-path errors. It never initializes or invokes a guest. A compatible signed provider can still trap, exhaust fuel or return oversized output when called. The checker does not certify execution behavior, authenticate the consumer, or grant browser authority. Use the EX3 executable; `json-browser --check-signed-package ex3` remains unsupported.

## Synchronous signed session

```powershell
& .\target\debug\json-browser-ex3-host.exe signed-session C:\components\consumer.wasm task-service C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

All selected paths must be local. URLs, network/device paths and alternate data streams reject. The module ID is 1–64 ASCII letters, digits, dots, underscores or hyphens. The existing consumer must import exactly the task-service interface and export `client.render`; providers may import nothing. Provider administrative exports are not delegated.

Startup authenticates and prepares the first provider, then prints `READY`. Type one command per line:

| Command | Expected response |
| --- | --- |
| `call 3 1` | `RESULT Ok("Consumer: 2 remaining (provider A)")` for the reference A provider |
| `call 1 2` | `RESULT Err(())`, the existing typed invalid-count error |
| `reload` | `OK reload` after fresh authentication and actual WIT validation; otherwise `ERROR ...` with the previous provider retained |
| `quit` | Clean exit; end-of-input also closes the session |

`SignedProvider` holds the selected module, absolute manifest/signature paths and decoded key. Shared `verified_signed_bytes` authenticates/parses one bounded manifest buffer, reads/hash-checks the selected sibling component and passes that exact owned buffer to existing `Prepared::new`. Authentication precedes provider compilation. Actual no-import service names/signatures are checked before initialization. No verified file is reopened before compilation/use.

Only a fully prepared candidate replaces the selected provider. Failed reload preserves its compiled snapshot, and calls keep using that snapshot even if disk files are invalid. Repair the authorized files and reload to recover. A successful reload selects fresh provider code; a later execution failure does not automatically roll back. Explicit reload is required to replace a failing provider.

The consumer, host route, typed result, one delegated call per invocation and separate fresh bounded stores are unchanged. Provider code gets no filesystem/network/WASI/state/engine access. Calls/reloads remain synchronous, with no concurrent requests or persistent guest state. The original [EX3 resource ceilings and limitations](../experiments/ex3/README.md#resource-boundary-and-limits) still apply.

## Automated acceptance and optional CLI repeat

Prepare the reference components using the existing EX3 isolated build/verification driver, then run the signed verifier:

```powershell
. .\scripts\use-local-rust.ps1
$env:CARGO_INCREMENTAL = '0'
.\experiments\ex3\verify.ps1 -Offline
.\scripts\verify-signed-ex3-providers.ps1
```

Prerequisites: OpenSSL 3+ and the existing EX3 guest/toolchain setup. The signed verifier accepts `-HostExecutable`, `-Components` and `-OpenSsl`. It never builds/downloads code; the original EX3 driver supplies the components. The signed verifier generates disposable keys and signed A/B/invalid/runtime-fault fixtures under ignored `target/ex13-signed-services/<run>/` and retains checker output plus `session.txt`.

It checks A/B, wrong keys, missing/invalid/short/long signatures, changed manifest/digest/component bytes, incompatible declared/actual contracts, wrong module, malformed metadata, forbidden imports and command errors. A single production `signed-session` loads A, replaces it with B, rejects every invalid candidate while B remains callable, tests typed errors and runtime failure/recovery, then repairs the same live path to A. Checker agreement and host/consumer SHA256 invariance are required. **Status:** the agent passed 26 checker and 47 live-session assertions on Windows; all selected checks are complete and repeating is optional. See the [EX13 evidence](planning/finished/ex13-signed-services/EX13-Signed-EX3-Providers.md).

For an optional interactive repeat, set `$signedRun` to the printed absolute fixture directory and use two PowerShell terminals:

```powershell
$publicKeyHex = [IO.File]::ReadAllText((Join-Path $signedRun 'public-key.txt'))
function Publish-SignedProvider([string]$name) {
    foreach ($file in @('provider.wasm','manifest.json','signature.bin')) {
        $source = Join-Path $signedRun "$name/$file"
        $destination = Join-Path $signedRun "live/$file"
        if (Test-Path -LiteralPath $source) { Copy-Item -LiteralPath $source -Destination $destination -Force }
        elseif (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination }
    }
}
Publish-SignedProvider a
& .\target\debug\json-browser-ex3-host.exe signed-session target/ex3-components/consumer.wasm task-service (Join-Path $signedRun 'live/manifest.json') (Join-Path $signedRun 'live/signature.bin') $publicKeyHex
```

1. Type `call 3 1`: expect A wording. Type `call 1 2`: expect `RESULT Err(())`.
2. In the second terminal define the same `$signedRun` and publishing helper; publish `b`. In the running session type `reload`, then `call 3 1`: expect B wording without restarting/rebuilding.
3. Publish `unsigned`, `wrong-signer`, `manifest-change`, `component-change` and `incompatible-component` in turn. After each, type `reload`: expect `ERROR ...`; `call 3 1` must keep returning B wording.
4. Publish `a`, then type `reload` and `call 3 1`: expect successful repair to A. Type `quit`.

**Manual status:** no manual tests are needed for this headless change; automated production CLI/session checks cover the selected behavior. The interactive repeat is optional. No native GUI acceptance is required or claimed.

## Limits

Local developer-selected provider authentication only. Signed consumer packages, browser integration, remote distribution, registries, updates, key rotation/revocation/expiry, freshness/rollback policy and additional permissions remain separate. Existing lexical filename checks do not establish symlink containment or a filesystem sandbox. Compiler/lifting/whole-process limits, synchronous CLI input and absent epoch watchdog remain as documented. No public SDK or hostile-code distribution guarantee is added.
