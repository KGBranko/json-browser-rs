# Creates disposable local signing fixtures and verifies an already built EX1 checker.
# OpenSSL 3+ is an author/test tool; the browser does not launch it or handle private keys.
param(
    [string]$Checker = 'target/debug/json-browser.exe',
    [string]$ComponentA = 'target/ex1-components/default.wasm',
    [string]$ComponentB = 'target/ex1-components/variant-b.wasm',
    [string]$OpenSsl = 'openssl'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$utf8 = [Text.UTF8Encoding]::new($false)
function Resolve-Input([string]$Path) {
    $candidate = if ([IO.Path]::IsPathRooted($Path)) { $Path } else { Join-Path $repositoryRoot $Path }
    $resolved = [IO.Path]::GetFullPath($candidate)
    if (-not (Test-Path -LiteralPath $resolved -PathType Leaf)) { throw "Missing input: $resolved" }
    return $resolved
}
$checkerPath = Resolve-Input $Checker
$sourceA = Resolve-Input $ComponentA
$sourceB = Resolve-Input $ComponentB
$opensslPath = (Get-Command $OpenSsl -ErrorAction Stop).Source
$version = (& $opensslPath version | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $version -notmatch '^OpenSSL [3-9]\.') { throw "OpenSSL 3+ required; got $version" }
$outputDirectory = Join-Path $repositoryRoot "target/ex10-signed-packages/$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $outputDirectory | Out-Null
$checkerHash = (Get-FileHash -LiteralPath $checkerPath -Algorithm SHA256).Hash
$signer = Join-Path $outputDirectory 'test-signer.pem'
$otherSigner = Join-Path $outputDirectory 'test-other-signer.pem'
foreach ($key in @($signer, $otherSigner)) {
    & $opensslPath genpkey -algorithm ED25519 -out $key
    if ($LASTEXITCODE -ne 0) { throw 'Disposable test key generation failed' }
}
function Get-PublicKey([string]$PrivateKey) {
    $derPath = "$PrivateKey.public.der"
    & $opensslPath pkey -in $PrivateKey -pubout -outform DER -out $derPath
    if ($LASTEXITCODE -ne 0) { throw 'Public key export failed' }
    $bytes = [IO.File]::ReadAllBytes($derPath)
    $hex = [BitConverter]::ToString($bytes).Replace('-', '').ToLowerInvariant()
    if ($bytes.Length -ne 44 -or -not $hex.StartsWith('302a300506032b6570032100')) { throw 'Expected an Ed25519 SubjectPublicKeyInfo' }
    return $hex.Substring(24)
}
$publicKey = Get-PublicKey $signer
$otherPublicKey = Get-PublicKey $otherSigner
[IO.File]::WriteAllText((Join-Path $outputDirectory 'public-key.txt'), $publicKey, $utf8)
function Sign-Manifest([string]$Directory, [string]$PrivateKey = $signer) {
    & $opensslPath pkeyutl -sign -rawin -inkey $PrivateKey -in (Join-Path $Directory 'manifest.json') -out (Join-Path $Directory 'signature.bin')
    if ($LASTEXITCODE -ne 0) { throw 'Manifest signing failed' }
}
function New-Package([string]$Name, [string]$Component, [string]$Version, [string]$PrivateKey = $signer) {
    $directory = Join-Path $outputDirectory $Name
    New-Item -ItemType Directory -Path $directory | Out-Null
    Copy-Item -LiteralPath $Component -Destination (Join-Path $directory 'summary.wasm')
    $metadata = [ordered]@{ schema_version = 1; module = 'task-summary'; version = $Version; required_interface = 'json-browser:ex1/calculation@0.1.0'; component = 'summary.wasm'; component_sha256 = (Get-FileHash -LiteralPath $Component -Algorithm SHA256).Hash.ToLowerInvariant() }
    [IO.File]::WriteAllText((Join-Path $directory 'manifest.json'), ($metadata | ConvertTo-Json), $utf8)
    Sign-Manifest $directory $PrivateKey
    return $directory
}
$script:assertions = 0
function Assert-Check([string[]]$Arguments, [int]$ExpectedExit, [string]$ExpectedText, [string]$Name) {
    $output = (& $checkerPath @Arguments 2>&1 | Out-String)
    $actualExit = $LASTEXITCODE
    [IO.File]::WriteAllText((Join-Path $outputDirectory "$Name.txt"), "exit=$actualExit`n$output", $utf8)
    if ($actualExit -ne $ExpectedExit -or -not $output.Contains($ExpectedText)) { throw "$Name expected exit=$ExpectedExit and '$ExpectedText'; got exit=$actualExit`n$output" }
    $script:assertions++
    Write-Output "PASS $Name exit=$actualExit"
}
function Test-Package([string]$Name, [string]$Directory, [int]$Exit, [string]$Text, [string]$Key = $publicKey) {
    Assert-Check @('--check-signed-package', 'ex1', 'task-summary', (Join-Path $Directory 'manifest.json'), (Join-Path $Directory 'signature.bin'), $Key) $Exit $Text $Name
}
$packageA = New-Package 'a' $sourceA '1.0.0'
$packageB = New-Package 'b' $sourceB '1.1.0'
Test-Package 'valid-a' $packageA 0 'Package preflight passed'
Test-Package 'valid-b' $packageB 0 'Package preflight passed'
Test-Package 'wrong-host-key' $packageB 1 'signature verification failed' $otherPublicKey
foreach ($case in @('unsigned','wrong-signer','invalid-signature','short-signature','manifest-change','component-change','digest-change','incompatible-interface','incompatible-component','wrong-module','malformed')) {
    $privateKey = if ($case -eq 'wrong-signer') { $otherSigner } else { $signer }
    $directory = New-Package $case $sourceB '1.1.0' $privateKey
    $manifest = Join-Path $directory 'manifest.json'
    $signature = Join-Path $directory 'signature.bin'
    $expected = 'signature verification failed'
    switch ($case) {
        'unsigned' { Remove-Item -LiteralPath $signature; $expected = 'signature read failed' }
        'wrong-signer' { }
        'invalid-signature' { [IO.File]::WriteAllBytes($signature, [byte[]]::new(64)) }
        'short-signature' { [IO.File]::WriteAllBytes($signature, [byte[]]::new(63)); $expected = 'exactly 64' }
        'manifest-change' { [IO.File]::AppendAllText($manifest, "`n", $utf8) }
        'component-change' { Copy-Item -LiteralPath $sourceA -Destination (Join-Path $directory 'summary.wasm') -Force; $expected = 'SHA256 mismatch' }
        'digest-change' {
            Copy-Item -LiteralPath $sourceA -Destination (Join-Path $directory 'summary.wasm') -Force
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.component_sha256 = (Get-FileHash -LiteralPath $sourceA -Algorithm SHA256).Hash.ToLowerInvariant()
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
        }
        'incompatible-interface' {
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.required_interface = 'json-browser:ex1/calculation@9.0.0'
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'Incompatible package interface'
        }
        'incompatible-component' {
            [IO.File]::WriteAllBytes((Join-Path $directory 'summary.wasm'), [byte[]](0,97,115,109,13,0,1,0))
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.component_sha256 = (Get-FileHash -LiteralPath (Join-Path $directory 'summary.wasm') -Algorithm SHA256).Hash.ToLowerInvariant()
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'compatibility preflight'
        }
        'wrong-module' {
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.module = 'other-module'
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'local authorization'
        }
        'malformed' { [IO.File]::WriteAllText($manifest, '{', $utf8); Sign-Manifest $directory; $expected = 'Invalid package manifest' }
    }
    Test-Package $case $directory 1 $expected
}
Test-Package 'repair-a' $packageA 0 'Package preflight passed'
Assert-Check @('--check-signed-package') 2 'usage:' 'usage'
Assert-Check @('--check-signed-package','ex3','task-summary',(Join-Path $packageA 'manifest.json'),(Join-Path $packageA 'signature.bin'),$publicKey) 2 'usage:' 'unsupported-mode'
Assert-Check @('--check-signed-package','ex1','task-summary',(Join-Path $packageA 'manifest.json'),(Join-Path $packageA 'signature.bin'),'bad-key') 2 'public key' 'invalid-key'
Assert-Check @('--check-signed-package','ex1','task-summary',(Join-Path $packageA 'manifest.json'),'https://example.com/signature',$publicKey) 2 'local package signature' 'remote-signature'
if ((Get-FileHash -LiteralPath $checkerPath -Algorithm SHA256).Hash -ne $checkerHash) { throw 'Checker changed during verification' }
$live = Join-Path $outputDirectory 'live'
New-Item -ItemType Directory -Path $live | Out-Null
foreach ($file in @('summary.wasm','manifest.json','signature.bin')) { Copy-Item -LiteralPath (Join-Path $packageA $file) -Destination (Join-Path $live $file) }
Write-Output "PASS $script:assertions assertions checker_sha256=$checkerHash"
Write-Output "openssl=$version"
Write-Output "public_key=$publicKey"
Write-Output "evidence=$outputDirectory"
exit 0
