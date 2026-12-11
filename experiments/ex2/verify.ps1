# Run from any directory after enabling the repository's Rust environment.
param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$hostManifest = Join-Path $PSScriptRoot 'host/Cargo.toml'
$guestManifest = Join-Path $PSScriptRoot 'guest/Cargo.toml'
$hostTarget = Join-Path $repositoryRoot 'target'
$guestTarget = Join-Path $repositoryRoot 'target/ex2-guest'
$components = Join-Path $repositoryRoot 'target/ex2-components'

function Invoke-Cargo {
    param([string[]]$CargoArguments)
    if ($Offline) { $CargoArguments += '--offline' }
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($CargoArguments -join ' ')" }
}

Invoke-Cargo @('build', '--locked', '--manifest-path', $hostManifest, '--target-dir', $hostTarget)
$hostExecutable = Join-Path $hostTarget 'debug/json-browser-ex2-host.exe'
$hostHash = (Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash
New-Item -ItemType Directory -Path $components -Force | Out-Null

# Build the default guest from a new isolated directory containing only its
# public source/contract/manifest/lockfile, never private browser crates.
$isolated = Join-Path $repositoryRoot "target/ex2-isolated-$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path "$isolated/src", "$isolated/wit" -Force | Out-Null
Copy-Item -LiteralPath $guestManifest -Destination "$isolated/Cargo.toml"
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'guest/Cargo.lock') -Destination "$isolated/Cargo.lock"
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'guest/src/lib.rs') -Destination "$isolated/src/lib.rs"
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'guest/wit/status.wit') -Destination "$isolated/wit/status.wit"

$outputs = @{}
foreach ($variant in @('default', 'variant-b')) {
    $manifest = if ($variant -eq 'default') { "$isolated/Cargo.toml" } else { $guestManifest }
    $guestArguments = @('build', '--locked', '--manifest-path', $manifest, '--target', 'wasm32-unknown-unknown', '--target-dir', $guestTarget, '--release')
    if ($variant -eq 'variant-b') { $guestArguments += @('--features', 'variant-b') }
    Invoke-Cargo $guestArguments
    $core = Join-Path $guestTarget 'wasm32-unknown-unknown/release/ex2_status_guest.wasm'
    $component = Join-Path $components "$variant.wasm"
    & $hostExecutable encode $core $component
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed: $variant" }
    $output = (& $hostExecutable prove $component 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $output -notmatch 'PASS isolated properties' -or $output -notmatch 'PASS host-owned completion events' -or $output -notmatch 'PASS repeated descriptions') {
        throw "Proof failed: $variant`n$output"
    }
    $expected = if ($variant -eq 'default') { 'initial="Open: Review Complete task"' } else { 'initial="In progress Review Finish task"' }
    if (-not $output.Contains($expected)) { throw "Guest composition did not match $variant`n$output" }
    $outputs[$variant] = $output
    Write-Output "variant=$variant"
    Write-Output $output.TrimEnd()
    Write-Output "component_bytes=$((Get-Item -LiteralPath $component).Length) component_sha256=$((Get-FileHash -LiteralPath $component -Algorithm SHA256).Hash)"
}
if ($outputs['default'] -eq $outputs['variant-b']) { throw 'Guest replacement did not change composition.' }
if ((Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash -ne $hostHash) {
    throw 'Host changed during independent guest replacement.'
}
Write-Output "PASS isolated guest A/B replacement host_sha256=$hostHash"
Write-Output "isolated_guest=$isolated"
