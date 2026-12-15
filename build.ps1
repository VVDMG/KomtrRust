$ErrorActionPreference = "Stop"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Rust/Cargo is not installed or is not on PATH. Install Rust with rustup, then reopen PowerShell."
}

cargo build --release
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$exe = Join-Path $PSScriptRoot "target\release\KomtrWindows.exe"
Write-Host "Build complete: $exe"
