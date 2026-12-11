param([switch]$Offline)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$hostTarget = Join-Path $repositoryRoot 'target'
$guestTarget = Join-Path $repositoryRoot 'target/ex3-guests'
$components = Join-Path $repositoryRoot 'target/ex3-components'

function Invoke-Cargo {
    param([string[]]$CargoArguments)
    if ($Offline) { $CargoArguments += '--offline' }
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) { throw "cargo failed: $($CargoArguments -join ' ')" }
}

Invoke-Cargo @('build', '--locked', '--manifest-path', "$PSScriptRoot/host/Cargo.toml", '--target-dir', $hostTarget)
$hostExecutable = Join-Path $hostTarget 'debug/json-browser-ex3-host.exe'
$hostHash = (Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash
New-Item -ItemType Directory -Path $components -Force | Out-Null
$isolated = Join-Path $repositoryRoot "target/ex3-isolated-$([Guid]::NewGuid().ToString('N'))"
foreach ($package in @('consumer', 'provider')) {
    New-Item -ItemType Directory -Path "$isolated/$package/src", "$isolated/$package/wit" -Force | Out-Null
    foreach ($file in @('Cargo.toml', 'Cargo.lock', 'src/lib.rs', 'wit/services.wit')) {
        Copy-Item -LiteralPath "$PSScriptRoot/$package/$file" -Destination "$isolated/$package/$file"
    }
}

function Build-Component {
    param([string]$Package, [string]$Name, [string]$Feature)
    $buildArgs = @('build', '--locked', '--manifest-path', "$isolated/$Package/Cargo.toml", '--target', 'wasm32-unknown-unknown', '--target-dir', $guestTarget, '--release')
    if ($Feature) { $buildArgs += @('--features', $Feature) }
    Invoke-Cargo $buildArgs
    & $hostExecutable encode "$guestTarget/wasm32-unknown-unknown/release/ex3_$Package.wasm" "$components/$Name.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Encoding failed: $Name" }
    Write-Output "component=$Name bytes=$((Get-Item -LiteralPath "$components/$Name.wasm").Length) sha256=$((Get-FileHash -LiteralPath "$components/$Name.wasm" -Algorithm SHA256).Hash)"
}

Build-Component consumer consumer ''
$consumerPath = "$components/consumer.wasm"
$consumerHash = (Get-FileHash -LiteralPath $consumerPath -Algorithm SHA256).Hash
Build-Component provider provider-a ''
Build-Component provider provider-b variant-b
foreach ($name in @('consumer', 'provider-a', 'provider-b')) {
    Write-Output "interface=$name"
    & $hostExecutable inspect "$components/$name.wasm"
    if ($LASTEXITCODE -ne 0) { throw "Interface inspection failed: $name" }
}
& $hostExecutable prove $consumerPath "$components/provider-a.wasm" "$components/provider-b.wasm"
if ($LASTEXITCODE -ne 0) { throw 'Provider reload proof failed' }

foreach ($case in @(@('trap', 'unreachable'), @('spin', 'fuel'), @('oversized', 'result exceeds'))) {
    Build-Component provider "provider-$($case[0])" $case[0]
    & $hostExecutable recover $consumerPath "$components/provider-a.wasm" "$components/provider-$($case[0]).wasm" $case[1]
    if ($LASTEXITCODE -ne 0) { throw "Provider failure/recovery failed: $($case[0])" }
}
foreach ($case in @(@('double-call', 'quota exceeded'), @('trap', 'unreachable'))) {
    Build-Component consumer "consumer-$($case[0])" $case[0]
    & $hostExecutable consumer-fault "$components/consumer-$($case[0]).wasm" "$components/provider-a.wasm" $case[1]
    if ($LASTEXITCODE -ne 0) { throw "Consumer failure/recovery failed: $($case[0])" }
}

if ((Get-FileHash -LiteralPath $hostExecutable -Algorithm SHA256).Hash -ne $hostHash -or
    (Get-FileHash -LiteralPath $consumerPath -Algorithm SHA256).Hash -ne $consumerHash) {
    throw 'Host or base consumer changed during provider substitution'
}
Write-Output "PASS isolated service replacement host_sha256=$hostHash consumer_sha256=$consumerHash"
Write-Output "isolated_sources=$isolated"
