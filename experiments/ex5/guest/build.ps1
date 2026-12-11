param(
    [Parameter(Mandatory)][string]$WasiSdk,
    [Parameter(Mandatory)][string]$WitBindgen,
    [Parameter(Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$clang = Join-Path $WasiSdk 'bin/clang.exe'
$generatorVersion = & $WitBindgen --version
if ($LASTEXITCODE -ne 0 -or $generatorVersion -notmatch '^wit-bindgen(?:-cli)? 0\.63\.0(?: |$)') {
    throw "Expected wit-bindgen 0.63.0, got: $generatorVersion"
}
New-Item -ItemType Directory -Force $OutputDirectory | Out-Null
$output = (Resolve-Path -LiteralPath $OutputDirectory).Path
$generated = Join-Path $output 'generated'
& $WitBindgen c (Join-Path $PSScriptRoot 'wit') --world task-summary --out-dir $generated
if ($LASTEXITCODE -ne 0) { throw 'C binding generation failed' }
foreach ($variant in @('default', 'variant-b', 'fixture-trap', 'fixture-loop', 'fixture-memory', 'fixture-oversized')) {
    $arguments = @('--target=wasm32-wasip1', '-mexec-model=reactor', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror',
        '-I', $generated, (Join-Path $PSScriptRoot 'summary.c'), (Join-Path $generated 'task_summary.c'),
        (Join-Path $generated 'task_summary_component_type.o'), '-o', (Join-Path $output "$variant.core.wasm"))
    if ($variant -ne 'default') { $arguments += "-D$($variant.ToUpperInvariant().Replace('-', '_'))" }
    & $clang @arguments
    if ($LASTEXITCODE -ne 0) { throw "C compilation failed: $variant" }
}
Write-Output "C cores built in $output"
