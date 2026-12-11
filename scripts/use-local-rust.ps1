# Dot-source from PowerShell: . .\scripts\use-local-rust.ps1
# Session-only environment; normal system Rust installations need no helper.
$taskRoot = Split-Path $PSScriptRoot -Parent
if (-not (Test-Path -LiteralPath "$taskRoot\.tools\cargo\bin\rustup.exe")) {
    throw 'Workspace-local Rust is absent. Install stable Rust normally or bootstrap .tools as described in README.md.'
}
$env:RUSTUP_HOME = "$taskRoot\.tools\rustup"
$env:CARGO_HOME = "$taskRoot\.tools\cargo"
$env:PATH = "$taskRoot\.tools\cargo\bin;$taskRoot\.tools\w64devkit\bin;$env:PATH"
$taskRustc = & "$taskRoot\.tools\cargo\bin\rustup.exe" which rustc
$taskToolchain = Split-Path (Split-Path $taskRustc -Parent) -Parent
$taskHost = ((& $taskRustc -vV | Select-String '^host:').ToString() -replace '^host:\s*', '')
$taskLinker = Join-Path $taskToolchain "lib\rustlib\$taskHost\bin\self-contained\x86_64-w64-mingw32-gcc.exe"
if (Test-Path -LiteralPath $taskLinker) {
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = $taskLinker
}
