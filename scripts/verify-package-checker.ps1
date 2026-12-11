# Checks already built, independently compiled guests against one production checker.
# Run from any directory; no builds, downloads or browser windows are started.
param(
    [string]$Checker = 'target/debug/json-browser.exe',
    [string]$RustCalculation = 'target/ex1-components/isolated-default.wasm',
    [string]$CCalculation = 'target/ex5-components/default.wasm',
    [string]$Composition = 'target/ex2-components/default.wasm',
    [string]$Drawing = 'target/ex4-components/default.wasm'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
function Resolve-Input([string]$Path) {
    $candidate = if ([IO.Path]::IsPathRooted($Path)) { $Path } else { Join-Path $repositoryRoot $Path }
    $resolved = [IO.Path]::GetFullPath($candidate)
    if (-not (Test-Path -LiteralPath $resolved -PathType Leaf)) { throw "Missing input: $resolved. See docs/LOCAL_MODULE_PACKAGES.md for setup." }
    return $resolved
}
$checkerPath = Resolve-Input $Checker
$cases = @(
    @{ Name = 'rust-ex1'; Mode = 'ex1'; Interface = 'json-browser:ex1/calculation@0.1.0'; Source = (Resolve-Input $RustCalculation) },
    @{ Name = 'c-ex1'; Mode = 'ex1'; Interface = 'json-browser:ex1/calculation@0.1.0'; Source = (Resolve-Input $CCalculation) },
    @{ Name = 'ex2'; Mode = 'ex2'; Interface = 'json-browser:ex2/composition@0.2.0'; Source = (Resolve-Input $Composition) },
    @{ Name = 'ex4'; Mode = 'ex4'; Interface = 'json-browser:ex4/drawing@0.1.0'; Source = (Resolve-Input $Drawing) }
)
$checkerHash = (Get-FileHash -LiteralPath $checkerPath -Algorithm SHA256).Hash
$outputDirectory = Join-Path $repositoryRoot "target/ex9-package-checker/$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null
$utf8 = [Text.UTF8Encoding]::new($false)
$script:assertions = 0
function Assert-Check([string[]]$Arguments, [int]$ExpectedExit, [string]$ExpectedText, [string]$Name) {
    $output = (& $checkerPath @Arguments 2>&1 | Out-String)
    $actualExit = $LASTEXITCODE
    [IO.File]::WriteAllText((Join-Path $outputDirectory "$Name.txt"), "exit=$actualExit`n$output", $utf8)
    if ($actualExit -ne $ExpectedExit -or -not $output.Contains($ExpectedText)) {
        throw "$Name failed: expected exit=$ExpectedExit and '$ExpectedText'; actual exit=$actualExit`n$output"
    }
    $script:assertions++
    Write-Output "PASS $Name exit=$actualExit"
}
foreach ($case in $cases) {
    $directory = Join-Path $outputDirectory $case.Name
    New-Item -ItemType Directory -Path $directory | Out-Null
    $component = Join-Path $directory 'component.wasm'
    $manifest = Join-Path $directory 'package.json'
    Copy-Item -LiteralPath $case.Source -Destination $component
    $metadata = [ordered]@{ schema_version = 1; module = 'module'; version = '1.0.0'; required_interface = $case.Interface; component = 'component.wasm'; component_sha256 = (Get-FileHash -LiteralPath $component -Algorithm SHA256).Hash.ToLowerInvariant() }
    $good = $metadata | ConvertTo-Json
    [IO.File]::WriteAllText($manifest, $good, $utf8)
    $arguments = @('--check-package', $case.Mode, 'module', $manifest)
    Assert-Check $arguments 0 'Package preflight passed' "$($case.Name)-valid"
    [IO.File]::WriteAllText($manifest, '{', $utf8)
    Assert-Check $arguments 1 'Invalid package manifest' "$($case.Name)-malformed"
    $metadata.required_interface = 'json-browser:unknown/interface@9.0.0'
    [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
    Assert-Check $arguments 1 'Incompatible package interface' "$($case.Name)-interface"
    [IO.File]::WriteAllText($manifest, $good, $utf8)
    $bytes = [IO.File]::ReadAllBytes($component)
    [IO.File]::WriteAllBytes($component, [byte[]]($bytes + [byte]0))
    Assert-Check $arguments 1 'SHA256 mismatch' "$($case.Name)-modified"
    [IO.File]::WriteAllBytes($component, $bytes)
    Assert-Check $arguments 0 'Package preflight passed' "$($case.Name)-repaired"
    # Matching metadata/digest cannot make a different actual WIT contract pass.
    $otherMode = if ($case.Mode -eq 'ex1') { 'ex2' } else { 'ex1' }
    $metadata.required_interface = if ($otherMode -eq 'ex1') { 'json-browser:ex1/calculation@0.1.0' } else { 'json-browser:ex2/composition@0.2.0' }
    [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
    Assert-Check @('--check-package', $otherMode, 'module', $manifest) 1 'preflight' "$($case.Name)-actual-contract"
    [IO.File]::WriteAllText($manifest, $good, $utf8)
}
Assert-Check @('--check-package') 2 'usage:' 'usage'
Assert-Check @('--check-package', 'ex3', 'module', 'unused.json') 2 'usage:' 'unsupported-mode'
Assert-Check @('--check-package', 'ex1', 'module', 'https://example.com/package.json') 2 'local package manifest' 'remote-path'
if ((Get-FileHash -LiteralPath $checkerPath -Algorithm SHA256).Hash -ne $checkerHash) { throw 'Checker changed during conformance cases.' }
Write-Output "PASS $script:assertions assertions checker_sha256=$checkerHash"
Write-Output "evidence=$outputDirectory"
exit 0
