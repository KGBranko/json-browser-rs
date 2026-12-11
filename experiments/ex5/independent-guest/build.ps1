param(
    [Parameter(Mandatory=$true)][string]$Clang,
    [Parameter(Mandatory=$true)][string]$Bindgen,
    [Parameter(Mandatory=$true)][string]$HostExecutable,
    [Parameter(Mandatory=$true)][string]$WitDirectory,
    [Parameter(Mandatory=$true)][string]$SourceDirectory,
    [Parameter(Mandatory=$true)][string]$GeneratedDirectory,
    [Parameter(Mandatory=$true)][string]$OutputDirectory,
    [Parameter(Mandatory=$true)][string]$ExpectedHostHash,
    [switch]$GenerateOnly
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
New-Item -ItemType Directory -Path $GeneratedDirectory, $OutputDirectory -Force | Out-Null
$buildLog = Join-Path $OutputDirectory 'build-transcript.txt'
$buildRecords = [System.Collections.Generic.List[object]]::new()
function Invoke-BuildCommand([string]$Executable, [string[]]$Arguments) {
    $line = '& ' + (($Executable, $Arguments | ForEach-Object { ConvertTo-Json -InputObject $_ -Compress }) -join ' ')
    Add-Content -LiteralPath $buildLog -Value $line
    $captured = @(& $Executable @Arguments 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    foreach ($entry in $captured) { Add-Content -LiteralPath $buildLog -Value $entry; Write-Output $entry }
    Add-Content -LiteralPath $buildLog -Value "exit=$code"
    $buildRecords.Add([pscustomobject]@{ executable=$Executable; arguments=$Arguments; output=$captured; exitCode=$code })
    if ($code -ne 0) { throw "Command failed with exit ${code}: $Executable" }
}
$before = (Get-FileHash -LiteralPath $HostExecutable -Algorithm SHA256).Hash
Add-Content -LiteralPath $buildLog -Value "hostBefore=$before"
if ($before -ne $ExpectedHostHash) { throw 'Frozen host hash mismatch' }
try {
    Invoke-BuildCommand $Clang @('--version')
    Invoke-BuildCommand $Bindgen @('--version')
    Invoke-BuildCommand $Bindgen @('c', $WitDirectory, '--world', 'task-summary', '--out-dir', $GeneratedDirectory)
    if (-not $GenerateOnly) {
        foreach ($variant in @('a', 'b')) {
            $core = Join-Path $OutputDirectory "$variant.core.wasm"
            $component = Join-Path $OutputDirectory "$variant.wasm"
            Invoke-BuildCommand $Clang @('--target=wasm32-wasip1', '-mexec-model=reactor', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-I', $GeneratedDirectory, (Join-Path $SourceDirectory "summary-$variant.c"), (Join-Path $GeneratedDirectory 'task_summary.c'), (Join-Path $GeneratedDirectory 'task_summary_component_type.o'), '-o', $core)
            Invoke-BuildCommand $HostExecutable @('encode', $core, $component)
            Invoke-BuildCommand $HostExecutable @('inspect', $component)
        }
    }
} finally {
    $after = (Get-FileHash -LiteralPath $HostExecutable -Algorithm SHA256).Hash
    Add-Content -LiteralPath $buildLog -Value "hostAfter=$after"
    $recordName = if ($GenerateOnly) { 'generation-results.json' } else { 'build-results.json' }
    [pscustomobject]@{ hostBefore=$before; hostAfter=$after; hostUnchanged=($before -eq $after); commands=@($buildRecords.ToArray()) } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $OutputDirectory $recordName)
    if ($before -ne $after) { throw 'Frozen host changed during build' }
}
