# Optional Windows x64 setup. Downloads only into the ignored workspace .tools.
$ErrorActionPreference = 'Stop'
$toolRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../.tools/ex5'))
New-Item -ItemType Directory -Force $toolRoot | Out-Null
$downloads = @(
    @{ Name = 'wasi-sdk.tar.gz'; Url = 'https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sdk-34.0-x86_64-windows.tar.gz'; Hash = 'cccb5c323a9b34f0349a9b09e8804a0a7632c68c3310f4b5f437ed57d7e71d8f' },
    @{ Name = 'wit-bindgen.zip'; Url = 'https://github.com/bytecodealliance/wit-bindgen/releases/download/v0.63.0/wit-bindgen-0.63.0-x86_64-windows.zip'; Hash = '213393e4a8b4875a3f19856e943e43067d0315141fca5743e4cfb7795bc9af14' }
)
foreach ($download in $downloads) {
    $archive = Join-Path $toolRoot $download.Name
    if (-not (Test-Path -LiteralPath $archive)) {
        Invoke-WebRequest $download.Url -OutFile $archive
    }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $download.Hash) {
        throw "Checksum mismatch: $archive. Remove that archive and rerun setup."
    }
}
& tar -xzf (Join-Path $toolRoot 'wasi-sdk.tar.gz') -C $toolRoot
if ($LASTEXITCODE -ne 0) { throw 'WASI SDK extraction failed' }
Expand-Archive -LiteralPath (Join-Path $toolRoot 'wit-bindgen.zip') -DestinationPath (Join-Path $toolRoot 'wit-bindgen') -Force
Write-Output "Verified tool archives extracted to $toolRoot"
