param(
    [string]$Clang = 'C:\projects\json-browser\.tools\ex5\wasi-sdk-34.0-x86_64-windows\bin\clang.exe',
    [string]$Bindgen = 'C:\projects\json-browser\.tools\ex5\wit-bindgen\wit-bindgen-0.63.0-x86_64-windows\wit-bindgen.exe',
    [string]$HostExecutable = 'C:\projects\json-browser\target\ex1-host\debug\json-browser-ex1-host.exe',
    [string]$FixtureDirectory = 'C:\projects\json-browser\target\ex5-components',
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'reproduced-output'),
    [string]$ExpectedHostHash = '688270E0EE1F65F28EE68C51904699A65EF35BF765B36397084C184BD019E9AE'
)
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot 'build.ps1') -Clang $Clang -Bindgen $Bindgen -HostExecutable $HostExecutable -WitDirectory (Join-Path $PSScriptRoot 'wit') -SourceDirectory $PSScriptRoot -GeneratedDirectory (Join-Path $OutputDirectory 'generated') -OutputDirectory $OutputDirectory -ExpectedHostHash $ExpectedHostHash
& (Join-Path $PSScriptRoot 'verify.ps1') -HostExecutable $HostExecutable -FixtureDirectory $FixtureDirectory -ComponentDirectory $OutputDirectory -SourceDirectory $PSScriptRoot -OutputDirectory $OutputDirectory -ExpectedHostHash $ExpectedHostHash
