param([switch]$Offline, [string]$GuestToolchain = '1.99.0')
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$taskRepository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$taskHost = Join-Path $PSScriptRoot 'host/Cargo.toml'
$taskTarget = Join-Path $taskRepository 'target'
$taskComponents = Join-Path $taskRepository 'target/component-pilot'
function Invoke-PilotCargo {
    param([string[]]$Arguments)
    if ($Offline) { $Arguments += '--offline' }
    & cargo @Arguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($Arguments -join ' ')" }
}
Invoke-PilotCargo @('build', '--locked', '--manifest-path', $taskHost, '--target-dir', $taskTarget)
$taskExecutable = Join-Path $taskTarget 'debug/json-browser-component-pilot-host.exe'
$taskHash = (Get-FileHash -LiteralPath $taskExecutable -Algorithm SHA256).Hash
$taskCanonical = Join-Path $taskRepository 'docs/component-pilot/component.wit'
$taskGuest = Join-Path $PSScriptRoot 'guest'
if ((Get-FileHash -LiteralPath $taskCanonical).Hash -ne (Get-FileHash -LiteralPath "$taskGuest/wit/component.wit").Hash) { throw 'Guest WIT differs from the public contract' }
$taskIsolated = Join-Path $taskTarget "component-pilot-isolated-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path "$taskIsolated/src", "$taskIsolated/wit", "$taskIsolated/descriptors", $taskComponents -Force | Out-Null
foreach ($file in @('Cargo.toml', 'Cargo.lock', 'src/lib.rs')) { Copy-Item -LiteralPath "$taskGuest/$file" -Destination "$taskIsolated/$file" }
Copy-Item -LiteralPath $taskCanonical -Destination "$taskIsolated/wit/component.wit"
Get-ChildItem -LiteralPath "$taskGuest/descriptors" -Filter '*.json' | Copy-Item -Destination "$taskIsolated/descriptors"
foreach ($variant in @(@('rating-a',''), @('rating-b','variant-b'), @('progress','progress'), @('progress100','progress100'), @('faults','faults'))) {
    $taskArgs = @("+$GuestToolchain", 'build', '--locked', '--manifest-path', "$taskIsolated/Cargo.toml", '--target', 'wasm32-unknown-unknown', '--target-dir', "$taskTarget/component-pilot-guest", '--release')
    if ($variant[1]) { $taskArgs += @('--features', $variant[1]) }
    Invoke-PilotCargo $taskArgs
    & $taskExecutable encode "$taskTarget/component-pilot-guest/wasm32-unknown-unknown/release/component_pilot_guest.wasm" "$taskComponents/$($variant[0]).wasm"
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed: $($variant[0])" }
}
& $taskExecutable prove "$taskComponents/rating-a.wasm" "$taskComponents/rating-b.wasm" "$taskComponents/progress.wasm" "$taskComponents/progress100.wasm" "$taskComponents/faults.wasm"
if ($LASTEXITCODE -ne 0) { throw 'Actual guest proof failed' }
if ((Get-FileHash -LiteralPath $taskExecutable -Algorithm SHA256).Hash -ne $taskHash) { throw 'Proof host changed during guest builds' }
Write-Output "PASS isolated reference guests host_sha256=$taskHash"
Write-Output "isolated_guest=$taskIsolated"
