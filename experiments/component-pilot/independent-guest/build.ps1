param([string]$Toolchain = 'stable')
$ErrorActionPreference = 'Stop'
$repo = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../..'))
$encoder = Join-Path $repo 'target/debug/json-browser-component-pilot-host.exe'
$cache = Join-Path $repo 'target/independent-guest-build'
$out = Join-Path $repo 'artifacts/component-pilot/independent'
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
if (-not (Test-Path -LiteralPath $encoder)) { throw "Missing encoder: $encoder" }
New-Item -ItemType Directory -Path $out -Force | Out-Null

$variants = [ordered]@{
    'rating-a' = ''
    'rating-b' = 'ballot'
    'progress' = 'progress'
    'progress100' = 'percent'
}
foreach ($name in $variants.Keys) {
    $cargoArgs = @("+$Toolchain", 'build', '--locked', '--offline', '--release',
        '--target', 'wasm32-unknown-unknown', '--manifest-path', $manifest, '--target-dir', $cache)
    if ($variants[$name]) { $cargoArgs += @('--features', $variants[$name]) }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "Build failed for $name" }
    & $encoder encode "$cache/wasm32-unknown-unknown/release/independent_pilot_widget.wasm" "$out/$name.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed for $name" }
    $digest = (Get-FileHash -LiteralPath "$out/$name.wasm" -Algorithm SHA256).Hash.ToLowerInvariant()
    Write-Output "$digest  $name.wasm"
}
