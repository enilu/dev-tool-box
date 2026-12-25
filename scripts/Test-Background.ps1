# Headless GPUI TestPlatform only; never launches the desktop application.
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { throw 'Formatting check failed' }
    cargo test --locked --workspace --features headless-tests
    if ($LASTEXITCODE -ne 0) { throw 'Background tests failed' }
    cargo check --locked --workspace
    if ($LASTEXITCODE -ne 0) { throw 'Desktop compile check failed' }
    Write-Output 'Background checks passed. No native desktop window was opened.'
} finally { Pop-Location }
