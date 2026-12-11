param(
    [Parameter(Mandatory=$true)][string]$HostExecutable,
    [Parameter(Mandatory=$true)][string]$FixtureDirectory,
    [Parameter(Mandatory=$true)][string]$ComponentDirectory,
    [Parameter(Mandatory=$true)][string]$SourceDirectory,
    [Parameter(Mandatory=$true)][string]$OutputDirectory,
    [Parameter(Mandatory=$true)][string]$ExpectedHostHash
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$verifyLog = Join-Path $OutputDirectory 'verify-transcript.txt'
$results = [System.Collections.Generic.List[object]]::new()
$before = (Get-FileHash -LiteralPath $HostExecutable -Algorithm SHA256).Hash
Add-Content -LiteralPath $verifyLog -Value "hostBefore=$before"
if ($before -ne $ExpectedHostHash) { throw 'Frozen host hash mismatch' }
function Invoke-Case([string]$Name, [string[]]$Arguments, [int]$ExpectedExit, [string]$ExpectedText, [string]$ExpectedPattern) {
    Add-Content -LiteralPath $verifyLog -Value ('& ' + (ConvertTo-Json -InputObject $HostExecutable -Compress) + ' ' + (($Arguments | ForEach-Object { ConvertTo-Json -InputObject $_ -Compress }) -join ' '))
    $captured = @(& $HostExecutable @Arguments 2>&1 | ForEach-Object { $_.ToString() })
    $code = $LASTEXITCODE
    $combined = $captured -join "`n"
    foreach ($entry in $captured) { Add-Content -LiteralPath $verifyLog -Value $entry }
    Add-Content -LiteralPath $verifyLog -Value "exit=$code"
    $passed = $code -eq $ExpectedExit
    if ($ExpectedText) { $passed = $passed -and $combined.Contains($ExpectedText) }
    if ($ExpectedPattern) { $passed = $passed -and ($combined -match $ExpectedPattern) }
    $results.Add([pscustomobject]@{ name=$Name; executable=$HostExecutable; arguments=$Arguments; expectedExit=$ExpectedExit; expectedText=$ExpectedText; expectedPattern=$ExpectedPattern; exitCode=$code; output=$captured; passed=$passed })
    Write-Output "$Name passed=$passed exit=$code"
}
try {
    $cases = @(
        @{ total='0'; completed='0'; percent='0'; remaining='0' },
        @{ total='2'; completed='1'; percent='50'; remaining='1' },
        @{ total='3'; completed='1'; percent='33'; remaining='2' },
        @{ total='4294967295'; completed='0'; percent='0'; remaining='4294967295' },
        @{ total='4294967295'; completed='4294967294'; percent='99'; remaining='1' },
        @{ total='4294967295'; completed='4294967295'; percent='100'; remaining='0' },
        @{ total='1'; completed='2'; error=$true },
        @{ total='0'; completed='1'; error=$true }
    )
    foreach ($variant in @('a','b')) {
        $component = Join-Path $ComponentDirectory "$variant.wasm"
        $label = $variant.ToUpperInvariant()
        foreach ($case in $cases) {
            $caseArgs = @('run', $component, $case.total, $case.completed)
            if ($case.error) {
                Invoke-Case "$label/$($case.total)/$($case.completed)" $caseArgs 1 '' 'invalid-counts'
            } else {
                $expected = 'result="Author ' + $label + ': complete=' + $case.percent + '%; remaining=' + $case.remaining + '."'
                Invoke-Case "$label/$($case.total)/$($case.completed)" $caseArgs 0 $expected ''
            }
        }
        Invoke-Case "$label/100-calls" @('run', $component, '2', '1', '100') 0 ('result="Author ' + $label + ': complete=50%; remaining=1."') '\bcalls=100\b'
    }
    $faults = @(
        @{ name='fixture-trap'; pattern='unreachable|trap' },
        @{ name='fixture-loop'; pattern='fuel' },
        @{ name='fixture-memory'; pattern='memory.*grow|grow.*memory|memory.*limit|memory.*fail|failed.*memory' },
        @{ name='fixture-oversized'; pattern='output exceeds 1024' }
    )
    foreach ($fault in $faults) {
        Invoke-Case $fault.name @('run', (Join-Path $FixtureDirectory "$($fault.name).wasm"), '2', '1') 1 '' $fault.pattern
        Invoke-Case "recovery-after-$($fault.name)" @('run', (Join-Path $ComponentDirectory 'a.wasm'), '2', '1') 0 'result="Author A: complete=50%; remaining=1."' ''
    }
} finally {
    $after = (Get-FileHash -LiteralPath $HostExecutable -Algorithm SHA256).Hash
    Add-Content -LiteralPath $verifyLog -Value "hostAfter=$after"
    $hashPaths = @($HostExecutable, (Join-Path $ComponentDirectory 'a.wasm'), (Join-Path $ComponentDirectory 'b.wasm'), (Join-Path $SourceDirectory 'summary-a.c'), (Join-Path $SourceDirectory 'summary-b.c'), (Join-Path $SourceDirectory 'author-summary.h'), (Join-Path $SourceDirectory 'build.ps1'), (Join-Path $SourceDirectory 'verify.ps1'), (Join-Path $SourceDirectory 'wit/summary.wit'))
    $hashes = @($hashPaths | ForEach-Object { $hash = Get-FileHash -LiteralPath $_ -Algorithm SHA256; [pscustomobject]@{ path=$hash.Path; sha256=$hash.Hash } })
    $failures = @($results.ToArray() | Where-Object { -not $_.passed })
    $allPassed = $results.Count -eq 26 -and $failures.Count -eq 0 -and $before -eq $after
    [pscustomobject]@{ hostBefore=$before; hostAfter=$after; hostUnchanged=($before -eq $after); passed=$allPassed; expectedCaseCount=26; caseCount=$results.Count; failureCount=$failures.Count; hashes=$hashes; results=@($results.ToArray()) } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $OutputDirectory 'verification-results.json')
    if (-not $allPassed) { throw 'Acceptance did not pass; inspect verification-results.json and raw transcript' }
}
