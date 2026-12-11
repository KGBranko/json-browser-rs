# Real C/Rust component execution on the existing EX1 host. No GUI required.
param(
    [string]$WasiSdk = "$PSScriptRoot/../../.tools/ex5/wasi-sdk-34.0-x86_64-windows",
    [string]$WitBindgen = "$PSScriptRoot/../../.tools/ex5/wit-bindgen/wit-bindgen-0.63.0-x86_64-windows/wit-bindgen.exe"
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output = Join-Path $repository 'target/ex5-components'
$hostTarget = Join-Path $repository 'target/ex1-host'
$hostExecutable = Join-Path $hostTarget 'debug/json-browser-ex1-host.exe'
$guestTarget = Join-Path $repository 'target/ex1-guest'
function Invoke-Cargo {
    param([string[]]$CargoArguments)
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($CargoArguments -join ' ')" }
}
function Assert-HostCase {
    param([string]$Name, [string[]]$HostArguments, [int]$ExpectedExit, [string]$ExpectedPattern)
    $text = (& $hostExecutable @HostArguments 2>&1 | Out-String)
    if ($LASTEXITCODE -ne $ExpectedExit -or $text -notmatch $ExpectedPattern) {
        throw "$Name failed (exit $LASTEXITCODE):`n$text"
    }
    Write-Output "PASS $Name"
    Write-Output $text.TrimEnd()
}
function Encode-And-Inspect {
    param([string]$Core, [string]$Component)
    & $hostExecutable encode $Core $Component
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed: $Core" }
    Assert-HostCase "zero-import contract: $Component" @('inspect', $Component) 0 '(?m)^imports=0\r?$'
}

$canonicalWit = (Get-Content -Raw (Join-Path $repository 'experiments/ex1/guest/wit/summary.wit')).Replace("`r`n", "`n")
$guestWit = (Get-Content -Raw (Join-Path $PSScriptRoot 'guest/wit/summary.wit')).Replace("`r`n", "`n")
if ($canonicalWit -cne $guestWit) { throw 'EX5 WIT differs from the existing EX1 contract' }
Invoke-Cargo @('build', '--locked', '--offline', '--manifest-path', (Join-Path $repository 'experiments/ex1/host/Cargo.toml'), '--target-dir', $hostTarget)
$hostHash = (Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash
& (Join-Path $WasiSdk 'bin/clang.exe') --version
if ($LASTEXITCODE -ne 0) { throw 'WASI SDK compiler unavailable; run setup-tools.ps1' }
& (Join-Path $PSScriptRoot 'guest/build.ps1') -WasiSdk $WasiSdk -WitBindgen $WitBindgen -OutputDirectory $output

# Build the reference Rust guest with its existing locked dependencies.
Invoke-Cargo @('build', '--locked', '--offline', '--manifest-path', (Join-Path $repository 'experiments/ex1/guest/Cargo.toml'), '--target', 'wasm32-unknown-unknown', '--target-dir', $guestTarget, '--release')
$rust = Join-Path $output 'rust-reference.wasm'
Encode-And-Inspect (Join-Path $guestTarget 'wasm32-unknown-unknown/release/ex1_summary_guest.wasm') $rust
foreach ($variant in @('default', 'variant-b', 'fixture-trap', 'fixture-loop', 'fixture-memory', 'fixture-oversized')) {
    Encode-And-Inspect (Join-Path $output "$variant.core.wasm") (Join-Path $output "$variant.wasm")
}
$normal = Join-Path $output 'default.wasm'
$cases = @(
    @{ Name = 'empty'; Total = '0'; Completed = '0'; Result = 'No tasks yet.' },
    @{ Name = 'singular'; Total = '2'; Completed = '1'; Result = '50% complete; 1 task remaining.' },
    @{ Name = 'floor percentage'; Total = '3'; Completed = '1'; Result = '33% complete; 2 tasks remaining.' },
    @{ Name = 'zero completed maximum total'; Total = '4294967295'; Completed = '0'; Result = '0% complete; 4294967295 tasks remaining.' },
    @{ Name = 'maximum near complete'; Total = '4294967295'; Completed = '4294967294'; Result = '99% complete; 1 task remaining.' },
    @{ Name = 'maximum complete'; Total = '4294967295'; Completed = '4294967295'; Result = '100% complete; 0 tasks remaining.' }
)
foreach ($component in @($rust, $normal)) {
    foreach ($case in $cases) {
        $pattern = '(?m)^result="' + [regex]::Escape($case.Result) + '"\r?$'
        Assert-HostCase "$component $($case.Name)" @('run', $component, $case.Total, $case.Completed) 0 $pattern
    }
    Assert-HostCase "$component invalid counts" @('run', $component, '1', '2') 1 'invalid-counts'
    Assert-HostCase "$component invalid empty counts" @('run', $component, '0', '1') 1 'invalid-counts'
}
Assert-HostCase 'C repeated fresh stores' @('run', $normal, '2', '1', '100') 0 'calls=100'
Assert-HostCase 'C replacement on unchanged host' @('run', (Join-Path $output 'variant-b.wasm'), '2', '1') 0 '(?m)^result="Summary C-B: 50% complete; 1 task remaining\."\r?$'
foreach ($fault in @(
    @{ Variant = 'fixture-trap'; Pattern = 'unreachable|trap' },
    @{ Variant = 'fixture-loop'; Pattern = 'fuel' },
    @{ Variant = 'fixture-memory'; Pattern = 'memory|grow' },
    @{ Variant = 'fixture-oversized'; Pattern = 'output exceeds 1024' }
)) {
    Assert-HostCase $fault.Variant @('run', (Join-Path $output "$($fault.Variant).wasm"), '2', '1') 1 $fault.Pattern
    Assert-HostCase "valid C call after $($fault.Variant)" @('run', $normal, '2', '1') 0 '(?m)^result="50% complete; 1 task remaining\."\r?$'
}

# A guest-only copy has no relative dependency on any private repository source.
$isolated = Join-Path $repository "target/ex5-isolated/$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Force $isolated | Out-Null
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'guest') -Destination (Join-Path $isolated 'guest') -Recurse
$isolatedOutput = Join-Path $isolated 'output'
& (Join-Path $isolated 'guest/build.ps1') -WasiSdk $WasiSdk -WitBindgen $WitBindgen -OutputDirectory $isolatedOutput
$isolatedComponent = Join-Path $isolatedOutput 'default.wasm'
Encode-And-Inspect (Join-Path $isolatedOutput 'default.core.wasm') $isolatedComponent
Assert-HostCase 'isolated guest-only build' @('run', $isolatedComponent, '3', '1') 0 '(?m)^result="33% complete; 2 tasks remaining\."\r?$'
if ((Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash -ne $hostHash) {
    throw 'Host binary changed during guest substitution'
}
Write-Output "host_sha256=$hostHash"
Get-ChildItem -LiteralPath $output -Filter '*.wasm' | ForEach-Object {
    Write-Output "component=$($_.Name) bytes=$($_.Length) sha256=$((Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash)"
}
Write-Output 'EX5a headless checks passed; independent-author reproduction was not performed.'
