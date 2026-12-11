# Disposable OpenSSL fixtures, production checker and one live signed EX3 session.
# No builds or downloads; private test keys stay in the ignored evidence directory.
param(
    [string]$HostExecutable = 'target/debug/json-browser-ex3-host.exe',
    [string]$Components = 'target/ex3-components',
    [string]$OpenSsl = 'openssl'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$repositoryRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$utf8 = [Text.UTF8Encoding]::new($false)
function Resolve-Input([string]$Path) {
    $candidate = if ([IO.Path]::IsPathRooted($Path)) { $Path } else { Join-Path $repositoryRoot $Path }
    $resolved = [IO.Path]::GetFullPath($candidate)
    if (-not (Test-Path -LiteralPath $resolved)) { throw "Missing input: $resolved" }
    return $resolved
}
$hostPath = Resolve-Input $HostExecutable
$componentDirectory = Resolve-Input $Components
$sourceA = Resolve-Input (Join-Path $componentDirectory 'provider-a.wasm')
$sourceB = Resolve-Input (Join-Path $componentDirectory 'provider-b.wasm')
$consumer = Resolve-Input (Join-Path $componentDirectory 'consumer.wasm')
$opensslPath = (Get-Command $OpenSsl -ErrorAction Stop).Source
$version = (& $opensslPath version | Out-String).Trim()
if ($LASTEXITCODE -ne 0 -or $version -notmatch '^OpenSSL [3-9]\.') { throw "OpenSSL 3+ required; got $version" }
$outputDirectory = Join-Path $repositoryRoot "target/ex13-signed-services/$([Guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Path $outputDirectory | Out-Null
$hostHash = (Get-FileHash -LiteralPath $hostPath -Algorithm SHA256).Hash
$consumerHash = (Get-FileHash -LiteralPath $consumer -Algorithm SHA256).Hash
function New-Signer([string]$Name) {
    $path = Join-Path $outputDirectory "$Name.pem"
    & $opensslPath genpkey -algorithm ED25519 -out $path
    if ($LASTEXITCODE -ne 0) { throw 'Disposable key generation failed' }
    & $opensslPath pkey -in $path -pubout -outform DER -out "$path.public.der"
    if ($LASTEXITCODE -ne 0) { throw 'Public key export failed' }
    $bytes = [IO.File]::ReadAllBytes("$path.public.der")
    $hex = [BitConverter]::ToString($bytes).Replace('-', '').ToLowerInvariant()
    if ($bytes.Length -ne 44 -or -not $hex.StartsWith('302a300506032b6570032100')) { throw 'Expected Ed25519 public key' }
    return @{ Path=$path; PublicKey=$hex.Substring(24) }
}
$signer = New-Signer 'test-signer'
$otherSigner = New-Signer 'test-other-signer'
$publicKey = $signer.PublicKey
[IO.File]::WriteAllText((Join-Path $outputDirectory 'public-key.txt'), $publicKey, $utf8)
function Sign-Manifest([string]$Directory, [string]$KeyPath = $signer.Path) {
    & $opensslPath pkeyutl -sign -rawin -inkey $KeyPath -in (Join-Path $Directory 'manifest.json') -out (Join-Path $Directory 'signature.bin')
    if ($LASTEXITCODE -ne 0) { throw 'Signing failed' }
}
function New-Package([string]$Name, [string]$Component, [string]$Version = '1.0.0') {
    $directory = Join-Path $outputDirectory $Name
    New-Item -ItemType Directory -Path $directory | Out-Null
    Copy-Item -LiteralPath $Component -Destination (Join-Path $directory 'provider.wasm')
    $metadata = [ordered]@{ schema_version=1; module='task-service'; version=$Version; required_interface='json-browser:ex3/task-service@0.1.0'; component='provider.wasm'; component_sha256=(Get-FileHash -LiteralPath $Component -Algorithm SHA256).Hash.ToLowerInvariant() }
    [IO.File]::WriteAllText((Join-Path $directory 'manifest.json'), ($metadata | ConvertTo-Json), $utf8)
    Sign-Manifest $directory
    return $directory
}
$script:checkerAssertions = 0
function Assert-Check([string[]]$Arguments, [int]$Exit, [string]$Text, [string]$Name) {
    $output = (& $hostPath @Arguments 2>&1 | Out-String)
    $actual = $LASTEXITCODE
    [IO.File]::WriteAllText((Join-Path $outputDirectory "$Name.txt"), "exit=$actual`n$output", $utf8)
    if ($actual -ne $Exit -or -not $output.Contains($Text)) { throw "$Name expected exit=$Exit and '$Text'; got exit=$actual`n$output" }
    $script:checkerAssertions++
    Write-Output "PASS $Name exit=$actual"
}
function Test-Package([string]$Name, [string]$Directory, [int]$Exit, [string]$Text, [string]$Key = $publicKey) {
    Assert-Check @('--check-signed-package','ex3','task-service',(Join-Path $Directory 'manifest.json'),(Join-Path $Directory 'signature.bin'),$Key) $Exit $Text $Name
}
$packageA = New-Package 'a' $sourceA
$packageB = New-Package 'b' $sourceB '1.1.0'
Test-Package 'valid-a' $packageA 0 'Package preflight passed'
Test-Package 'valid-b' $packageB 0 'Package preflight passed'
Test-Package 'wrong-host-key' $packageB 1 'signature verification failed' $otherSigner.PublicKey
$badCases = @('unsigned','wrong-signer','invalid-signature','short-signature','long-signature','manifest-change','component-change','digest-change','incompatible-interface','incompatible-component','wrong-module','malformed','provider-imports')
foreach ($case in $badCases) {
    $directory = New-Package $case $sourceB '1.1.0'
    $manifest = Join-Path $directory 'manifest.json'
    $signature = Join-Path $directory 'signature.bin'
    $component = Join-Path $directory 'provider.wasm'
    $expected = 'signature verification failed'
    switch ($case) {
        'unsigned' { Remove-Item -LiteralPath $signature; $expected = 'signature read failed' }
        'wrong-signer' { Sign-Manifest $directory $otherSigner.Path }
        'invalid-signature' { [IO.File]::WriteAllBytes($signature, [byte[]]::new(64)) }
        'short-signature' { [IO.File]::WriteAllBytes($signature, [byte[]]::new(63)); $expected = 'exactly 64' }
        'long-signature' { [IO.File]::WriteAllBytes($signature, [byte[]]::new(65)); $expected = 'exactly 64' }
        'manifest-change' { [IO.File]::AppendAllText($manifest, "`n", $utf8) }
        'component-change' { Copy-Item -LiteralPath $sourceA -Destination $component -Force; $expected = 'SHA256 mismatch' }
        'digest-change' {
            Copy-Item -LiteralPath $sourceA -Destination $component -Force
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.component_sha256 = (Get-FileHash -LiteralPath $sourceA -Algorithm SHA256).Hash.ToLowerInvariant()
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
        }
        'incompatible-interface' {
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.required_interface = 'json-browser:ex3/task-service@0.2.0'
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'Incompatible package interface'
        }
        'wrong-module' {
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.module = 'other-service'
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'module does not match'
        }
        'incompatible-component' {
            [IO.File]::WriteAllBytes($component, [byte[]](0,97,115,109,13,0,1,0))
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.component_sha256 = (Get-FileHash -LiteralPath $component -Algorithm SHA256).Hash.ToLowerInvariant()
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'missing exact'
        }
        'provider-imports' {
            Copy-Item -LiteralPath $consumer -Destination $component -Force
            $metadata = [IO.File]::ReadAllText($manifest) | ConvertFrom-Json
            $metadata.component_sha256 = (Get-FileHash -LiteralPath $component -Algorithm SHA256).Hash.ToLowerInvariant()
            [IO.File]::WriteAllText($manifest, ($metadata | ConvertTo-Json), $utf8)
            Sign-Manifest $directory
            $expected = 'provider imports are forbidden'
        }
        'malformed' { [IO.File]::WriteAllText($manifest, '{', $utf8); Sign-Manifest $directory; $expected = 'Invalid package manifest' }
    }
    Test-Package $case $directory 1 $expected
}
Test-Package 'repair-a' $packageA 0 'Package preflight passed'
Assert-Check @('--check-signed-package') 2 'usage:' 'usage'
Assert-Check @('--check-signed-package','ex4','task-service',(Join-Path $packageA 'manifest.json'),(Join-Path $packageA 'signature.bin'),$publicKey) 2 'usage:' 'unsupported-mode'
Assert-Check @('--check-signed-package','ex3','task-service',(Join-Path $packageA 'manifest.json'),(Join-Path $packageA 'signature.bin'),'bad-key') 2 'public key' 'invalid-key'
Assert-Check @('--check-signed-package','ex3','task-service',(Join-Path $packageA 'manifest.json'),'https://example.com/signature',$publicKey) 2 'local file path' 'remote-signature'
Assert-Check @('signed-session','https://example.com/consumer','task-service',(Join-Path $packageA 'manifest.json'),(Join-Path $packageA 'signature.bin'),$publicKey) 2 'local file path' 'remote-consumer'
foreach ($fault in @('trap','spin','oversized')) {
    $directory = New-Package "runtime-$fault" (Resolve-Input (Join-Path $componentDirectory "provider-$fault.wasm"))
    Test-Package "runtime-$fault-preflight" $directory 0 'Package preflight passed'
}
$live = Join-Path $outputDirectory 'live'
New-Item -ItemType Directory -Path $live | Out-Null
function Publish([string]$Name) {
    foreach ($file in @('provider.wasm','manifest.json','signature.bin')) {
        $source = Join-Path $outputDirectory "$Name/$file"
        $destination = Join-Path $live $file
        if (Test-Path -LiteralPath $source) { Copy-Item -LiteralPath $source -Destination $destination -Force }
        elseif (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination }
    }
}
Publish a
$start = [Diagnostics.ProcessStartInfo]::new($hostPath)
$start.UseShellExecute = $false
$start.CreateNoWindow = $true
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
$start.RedirectStandardError = $true
foreach ($arg in @('signed-session',$consumer,'task-service',(Join-Path $live 'manifest.json'),(Join-Path $live 'signature.bin'),$publicKey)) { $start.ArgumentList.Add($arg) }
$process = [Diagnostics.Process]::new()
$process.StartInfo = $start
$script:sessionAssertions = 0
$transcript = [Collections.Generic.List[string]]::new()
function Read-Session([string]$Expected) {
    $read = $process.StandardOutput.ReadLineAsync()
    if (-not $read.Wait(15000)) { throw 'Signed session output timed out' }
    $line = $read.Result
    if ($null -eq $line -or -not $line.Contains($Expected)) { throw "Expected '$Expected'; got '$line'" }
    $transcript.Add($line)
    $script:sessionAssertions++
}
function Send-Session([string]$Command, [string]$Expected) {
    $transcript.Add("> $Command")
    $process.StandardInput.WriteLine($Command)
    $process.StandardInput.Flush()
    Read-Session $Expected
}
try {
    if (-not $process.Start()) { throw 'Signed session failed to start' }
    $stderr = $process.StandardError.ReadToEndAsync()
    Read-Session 'READY signed provider'
    Send-Session 'call 3 1' 'Consumer: 2 remaining (provider A)'
    Send-Session 'call 1 2' 'RESULT Err(())'
    Publish b
    Send-Session 'reload' 'OK reload'
    Send-Session 'call 3 1' 'Consumer: 1/3 completed; 2 left (provider B)'
    foreach ($case in $badCases) {
        Publish $case
        Send-Session 'reload' 'ERROR '
        Send-Session 'call 3 1' 'Consumer: 1/3 completed; 2 left (provider B)'
    }
    foreach ($case in @(@('runtime-trap','unreachable'),@('runtime-spin','fuel'),@('runtime-oversized','result exceeds'))) {
        Publish $case[0]
        Send-Session 'reload' 'OK reload'
        Send-Session 'call 3 1' $case[1]
        Publish b
        Send-Session 'reload' 'OK reload'
        Send-Session 'call 3 1' 'Consumer: 1/3 completed; 2 left (provider B)'
    }
    Send-Session 'call invalid 1' 'ERROR call requires two u32 values'
    Publish a
    Send-Session 'reload' 'OK reload'
    Send-Session 'call 3 1' 'Consumer: 2 remaining (provider A)'
    Send-Session 'call 1 2' 'RESULT Err(())'
    $process.StandardInput.WriteLine('quit')
    $process.StandardInput.Close()
    if (-not $process.WaitForExit(10000) -or $process.ExitCode -ne 0) { throw 'Signed session did not exit successfully' }
    [IO.File]::WriteAllText((Join-Path $outputDirectory 'session-stderr.txt'), $stderr.Result, $utf8)
    Test-Package 'repaired-live' $live 0 'Package preflight passed'
} finally {
    [IO.File]::WriteAllText((Join-Path $outputDirectory 'session.txt'), ($transcript -join "`n"), $utf8)
    if ($process.Id -and -not $process.HasExited) { $process.Kill() }
    $process.Dispose()
}
if ((Get-FileHash -LiteralPath $hostPath -Algorithm SHA256).Hash -ne $hostHash -or (Get-FileHash -LiteralPath $consumer -Algorithm SHA256).Hash -ne $consumerHash) { throw 'Host or consumer changed during verification' }
Write-Output "PASS $script:checkerAssertions checker assertions; $script:sessionAssertions live-session assertions"
Write-Output "host_sha256=$hostHash consumer_sha256=$consumerHash"
Write-Output "openssl=$version"
Write-Output "evidence=$outputDirectory"
exit 0
