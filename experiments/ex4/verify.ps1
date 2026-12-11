param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$hostTarget = Join-Path $repositoryRoot 'target'
$guestTarget = Join-Path $repositoryRoot 'target/ex4-guest'
$components = Join-Path $repositoryRoot 'target/ex4-components'
function Invoke-Cargo {
    param([string[]]$CargoArguments)
    if ($Offline) { $CargoArguments += '--offline' }
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($CargoArguments -join ' ')" }
}
Invoke-Cargo @('build','--locked','--manifest-path',"$PSScriptRoot/host/Cargo.toml",'--target-dir',$hostTarget)
$hostExecutable = "$hostTarget/debug/json-browser-ex4-host.exe"
$hostHash = (Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash
$isolated = "$hostTarget/ex4-isolated-$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path "$isolated/src", "$isolated/wit/deps/ex2", $components -Force | Out-Null
foreach ($file in @('Cargo.toml','Cargo.lock','src/lib.rs','wit/drawing.wit','wit/deps/ex2/status.wit')) {
    Copy-Item -LiteralPath "$PSScriptRoot/guest/$file" -Destination "$isolated/$file"
}
$outputs = @{}
foreach ($variant in @('default','variant-b')) {
    $buildArgs = @('build','--locked','--manifest-path',"$isolated/Cargo.toml",'--target','wasm32-unknown-unknown','--target-dir',$guestTarget,'--release')
    if ($variant -eq 'variant-b') { $buildArgs += @('--features','variant-b') }
    Invoke-Cargo $buildArgs
    & $hostExecutable encode "$guestTarget/wasm32-unknown-unknown/release/ex4_drawing_guest.wasm" "$components/$variant.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed: $variant" }
    $output = (& $hostExecutable prove "$components/$variant.wasm" 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0 -or $output -notmatch 'PASS bounded display data' -or $output -notmatch 'PASS host-owned completion events') { throw "Proof failed: $variant`n$output" }
    $outputs[$variant] = $output
    Write-Output "variant=$variant"
    Write-Output $output.TrimEnd()
    Write-Output "component_bytes=$((Get-Item -LiteralPath "$components/$variant.wasm").Length) component_sha256=$((Get-FileHash -LiteralPath "$components/$variant.wasm" -Algorithm SHA256).Hash)"
}
if ($outputs['default'] -eq $outputs['variant-b']) { throw 'A/B drawing output did not change' }
if ((Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash -ne $hostHash) { throw 'Host changed during replacement' }
Write-Output "PASS isolated custom drawing A/B host_sha256=$hostHash"
Write-Output "isolated_guest=$isolated"
