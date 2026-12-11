# Signed local EX1 calculation packages

The opt-in `ex1` browser supports a signed mode alongside the existing [unsigned package format](LOCAL_MODULE_PACKAGES.md). Host launch configuration selects one local application, logical module ID, manifest path, detached signature path and trusted public key. The package supplies no key or trust policy. An accepted signature authenticates the exact selected manifest bytes to that key; the manifest's existing SHA256 binds the component bytes. Existing local authorization, WIT/import checks and execution limits still apply.

## Host configuration

Build with `--features ex1` (or all features), then launch:

```powershell
cargo build --locked -p json-browser --features ex1
& .\target\debug\json-browser.exe --ex1-signed-package examples/task-manager-ex1.json task-summary C:\package\manifest.json C:\package\signature.bin $publicKeyHex
```

`$publicKeyHex` is the trusted raw 32-byte Ed25519 public key encoded as exactly 64 lowercase hexadecimal digits. Obtain it through the host's trusted configuration process, independently of the package being checked. It is decoded and pinned in the local grant at startup; file changes cannot rotate it. The module ID must match the signed manifest and the application's existing calculation declarations. All document/manifest/signature paths must be local. HTTPS and network paths reject, as in the existing local modes.

The corresponding headless check uses the same signed preparation before any browser services start:

```powershell
& .\target\debug\json-browser.exe --check-signed-package ex1 task-summary C:\package\manifest.json C:\package\signature.bin $publicKeyHex
$LASTEXITCODE
```

Exit codes retain the [checker contract](LOCAL_MODULE_PACKAGES.md#headless-package-compatibility-check): `0` preflight passed, `1` package/signature rejection, `2` command/key/path/build-feature error. [Signed EX2 components](SIGNED_EX2_PACKAGES.md) use the same format through their own mode; this document covers EX1. For the EX1 checker command, default/EX2/EX4-only builds report that EX1 is unavailable and do not open a window. Unsigned `--ex1-package`, raw `--ex1-local` and the existing unsigned checker retain their semantics; signed mode never falls back to them.

## Signature and exact bytes

The version-1 manifest and its strict six fields are unchanged. The detached signature file contains exactly **64 raw binary Ed25519 signature bytes**, without a header, hex/base64 encoding, BOM or newline. Its message is the **entire exact manifest file**, with no JSON normalization or separate prehash. Whitespace, line endings and field order are covered. Any rewrite requires a new signature, even when JSON values stay equal.

The shared preparation performs:

1. Read at most 16 KiB plus one sentinel byte from the selected manifest; reject oversized input.
2. Read at most 65 bytes from the selected signature; require exactly 64 and verify against the pinned public key using [ring 0.17.14's Ed25519 verifier](https://docs.rs/ring/0.17.14/ring/signature/static.ED25519.html).
3. Parse that same authenticated manifest buffer and validate schema, module, release version, exact EX1 interface, sibling component filename and digest. It is never reopened after authentication.
4. Read at most 8 MiB of component bytes, verify their SHA256 against the authenticated digest and compile that same owned buffer. Validate the actual no-import calculation WIT without initializing the guest.

Both the browser loader and checker call this function. Invalid/missing signatures, wrong keys, modified manifests, changed components, incompatible metadata and actual imports/WIT fail before component execution or candidate commit. Errors use the existing bounded diagnostics. No signing/private-key operation runs inside the browser.

## Author signing example

Use an existing Ed25519 signing key with a compatible signing tool. For example, with OpenSSL 3+ and an already prepared UTF-8 manifest:

```powershell
# First-time example key generation; select a new filename for your own key.
openssl genpkey -algorithm ED25519 -out author-key.pem
openssl pkey -in author-key.pem -pubout -outform DER -out author-public.der
openssl pkeyutl -sign -rawin -inkey author-key.pem -in C:\package\manifest.json -out C:\package\signature.bin
```

The public DER file is an Ed25519 SubjectPublicKeyInfo, not the browser's raw key encoding. This checked conversion produces the required public argument:

```powershell
$der = [IO.File]::ReadAllBytes((Join-Path $PWD 'author-public.der'))
$hex = [BitConverter]::ToString($der).Replace('-', '').ToLowerInvariant()
if ($der.Length -ne 44 -or -not $hex.StartsWith('302a300506032b6570032100')) { throw 'Expected an Ed25519 public key' }
$publicKeyHex = $hex.Substring(24)
```

Distribute the manifest, component and detached signature; keep the private key with the author. Host operators must choose the trusted public key independently. The verification script below creates disposable test keys in ignored output directories; those keys are only for local fixtures.

## Reload and failure behavior

F5/Ctrl+R rereads the authorized manifest, signature and component while retaining the pinned key. A valid complete candidate replaces the document and module together. This is a fresh document generation with normal persistence restoration, not an in-place migration. Old calculation results/preflights cannot affect the new generation. Current node/subscription behavior for ordinary state updates is unchanged.

Failed signed candidates preserve the existing document, node IDs, edits, committed module, grant and still-valid pending calculation. The title/stderr report the failure; calculations continue using the last authenticated immutable snapshot, even if files on disk are broken. Repairing the package permits reload in the same process. Successful navigation away revokes the local grant, and returning through history does not reauthorize it. The key grants no filesystem/network/WASI or extra application access.

## Verification and optional manual repeat

The [retained verifier](../scripts/verify-signed-ex1-packages.ps1) signs independently compiled Rust EX1 A/B components with OpenSSL and checks one unchanged production executable. It checks 19 valid/rejection/repair/command cases and retains valid, unsigned, wrong-signer and modified fixtures, captured output and disposable keys under ignored `target/ex10-signed-packages/<run>/`.

Setup from the repository root:

```powershell
. .\scripts\use-local-rust.ps1 # only for the optional workspace-local toolchain
cargo build --locked -p json-browser --features ex1
.\scripts\verify-signed-ex1-packages.ps1
```

Prerequisites: OpenSSL 3+ on PATH and compiled `target/ex1-components/default.wasm` / `variant-b.wasm`. If guests are absent, follow the [EX1 A/B build steps](planning/finished/ex6-local-packages/EX6-Versioned-Local-Packages.md#manual-tests-optional-repeat); build the browser after generating guest artifacts. The script accepts `-Checker`, `-ComponentA`, `-ComponentB` and `-OpenSsl` paths. It does not build/download anything, and only writes disposable test output. Expect 19 passing assertions and an unchanged executable SHA256.

For the native repeat, set `$signedRun` to the absolute directory printed by that verifier, then use the following helper and launch command:

```powershell
$publicKeyHex = [IO.File]::ReadAllText((Join-Path $signedRun 'public-key.txt'))
function Publish-SignedCase([string]$name) {
    foreach ($file in @('summary.wasm','manifest.json','signature.bin')) {
        $source = Join-Path $signedRun "$name/$file"
        $destination = Join-Path $signedRun "live/$file"
        if (Test-Path -LiteralPath $source) { Copy-Item -LiteralPath $source -Destination $destination -Force }
        elseif (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination }
    }
}
Publish-SignedCase a
& .\target\debug\json-browser.exe --ex1-signed-package experiments/ex1/worker-smoke.json task-summary (Join-Path $signedRun 'live/manifest.json') (Join-Path $signedRun 'live/signature.bin') $publicKeyHex
```

Keep the browser open; define the same `$signedRun`/helper in a second PowerShell terminal for publishing changes. Do not rebuild the browser between cases:

1. Click **Calculate**. Expect `50% complete; 1 task remaining.`
2. Publish `b`, press **F5**, then Calculate. Expect a fresh document and `Summary B: 50% complete; 1 task remaining.`
3. Edit the note. Publish `unsigned` and press F5. Expect a signature-read error with note/counts/summary retained. **Add one total**, then Calculate: expect B's `33%` summary.
4. Publish `wrong-signer`, press F5. Expect signature verification failure with live values retained. **Add one completed**, then Calculate: expect B's `66%` summary.
5. Publish `manifest-change`, press F5. Expect signature verification failure with the note and B's `66%` summary retained.
6. Publish `component-change`, press **Ctrl+R**. Expect SHA256 mismatch with the same note/counts/summary. Calculate must still use B.
7. Publish `a`, press F5, then Calculate. Expect successful fresh A and its `50%` output. Close the test window.

**Status:** all selected checks above were performed by the agent on Windows and passed. Repeating them is optional; no user acceptance remains pending. See the [EX10 acceptance record](planning/finished/ex10-signed-packages/EX10-Signed-EX1-Packages.md) for dated results. Headless checker evidence and observed native behavior are recorded separately.

## Limits

Signatures bind bytes to the selected key; they add no certificate identity, discovery, rotation, revocation, expiration, freshness or rollback policy. Older compatible signed versions can still be selected explicitly. The local grant remains scoped to one selected application/module. Guest imports remain forbidden and existing worker/fuel/store/stack/output limits are unchanged. Compiler time, host canonical lifting allocations and total process memory are not bounded by this signature check.

Remote fetching, registries, automatic updates, permission delegation and general untrusted distribution remain later work. Signed EX2 is documented separately above; [signed EX4](SIGNED_EX4_PACKAGES.md) uses the same signature format. Filename checks remain lexical without a filesystem sandbox or symlink-containment guarantee.
