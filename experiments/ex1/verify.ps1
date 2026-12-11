# Run from any directory. Uses the caller's Rust environment; see README.md.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$experimentRoot = $PSScriptRoot
$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $experimentRoot '../..'))
$hostTarget = Join-Path $repositoryRoot 'target/ex1-host'
$guestTarget = Join-Path $repositoryRoot 'target/ex1-guest'
$componentDirectory = Join-Path $repositoryRoot 'target/ex1-components'
$hostManifest = Join-Path $experimentRoot 'host/Cargo.toml'
$guestManifest = Join-Path $experimentRoot 'guest/Cargo.toml'

function Invoke-Cargo {
    param([string[]]$CargoArguments)
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($CargoArguments -join ' ')" }
}

Invoke-Cargo @('build', '--locked', '--manifest-path', $hostManifest, '--target-dir', $hostTarget)
$hostExecutable = Join-Path $hostTarget 'debug/json-browser-ex1-host.exe'
$hostHash = (Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash
New-Item -ItemType Directory -Path $componentDirectory -Force | Out-Null

foreach ($variant in @('default', 'variant-b', 'fixture-trap', 'fixture-loop', 'fixture-memory', 'fixture-oversized', 'fixture-recursion')) {
    $guestArguments = @('build', '--locked', '--manifest-path', $guestManifest, '--target', 'wasm32-unknown-unknown', '--target-dir', $guestTarget, '--release')
    if ($variant -ne 'default') { $guestArguments += @('--features', $variant) }
    Invoke-Cargo $guestArguments
    $core = Join-Path $guestTarget 'wasm32-unknown-unknown/release/ex1_summary_guest.wasm'
    $component = Join-Path $componentDirectory "$variant.wasm"
    & $hostExecutable encode $core $component
    if ($LASTEXITCODE -ne 0) { throw "Component encoding failed: $variant" }
    & $hostExecutable inspect $component
    if ($LASTEXITCODE -ne 0) { throw "Component inspection failed: $variant" }
}

function Assert-HostCase {
    param([string]$Name, [string[]]$HostArguments, [int]$ExpectedExit, [string]$ExpectedText)
    $output = (& $hostExecutable @HostArguments 2>&1 | Out-String)
    $actualExit = $LASTEXITCODE
    if ($actualExit -ne $ExpectedExit -or $output -notmatch $ExpectedText) {
        throw "$Name failed (exit $actualExit, expected $ExpectedExit):`n$output"
    }
    Write-Output "PASS $Name"
    Write-Output $output.TrimEnd()
}

$normal = Join-Path $componentDirectory 'default.wasm'
$replacement = Join-Path $componentDirectory 'variant-b.wasm'
Assert-HostCase 'normal and repeated fresh stores' @('run', $normal, '2', '1', '100') 0 '50% complete; 1 task remaining\.'
Assert-HostCase 'empty counts' @('run', $normal, '0', '0') 0 'No tasks yet\.'
Assert-HostCase 'floor percentage' @('run', $normal, '3', '1') 0 '33% complete; 2 tasks remaining\.'
Assert-HostCase 'maximum integers' @('run', $normal, '4294967295', '4294967295') 0 '100% complete; 0 tasks remaining\.'
Assert-HostCase 'typed input error' @('run', $normal, '1', '2') 1 'invalid-counts'
Assert-HostCase 'replacement without rebuilding host' @('run', $replacement, '2', '1') 0 'Summary B: 50% complete; 1 task remaining\.'

$faults = @(
    @{ Variant = 'fixture-trap'; Message = 'unreachable|trap' },
    @{ Variant = 'fixture-loop'; Message = 'fuel' },
    @{ Variant = 'fixture-memory'; Message = 'memory|grow' },
    @{ Variant = 'fixture-oversized'; Message = 'output exceeds 1024' },
    @{ Variant = 'fixture-recursion'; Message = 'stack' }
)
foreach ($fault in $faults) {
    $component = Join-Path $componentDirectory "$($fault.Variant).wasm"
    Assert-HostCase $fault.Variant @('run', $component, '2', '1') 1 $fault.Message
}

Assert-HostCase 'valid call after fault probes' @('run', $normal, '2', '1') 0 '50% complete; 1 task remaining\.'
if ((Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash -ne $hostHash) {
    throw 'Host executable changed during independent guest verification.'
}
Write-Output "host_sha256=$hostHash"
Get-ChildItem -LiteralPath $componentDirectory -Filter '*.wasm' | ForEach-Object {
    Write-Output "component=$($_.Name) bytes=$($_.Length) sha256=$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash)"
}
