param([switch]$SkipTests)
$ErrorActionPreference = 'Stop'
$previousCFlags = $env:CFLAGS_x86_64_pc_windows_msvc
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (-not $SkipTests) {
        cargo test --locked --workspace --features headless-tests
        if ($LASTEXITCODE -ne 0) { throw 'Core tests failed' }
    }
    # Match bundled SQLite's C runtime to the statically linked Rust executable.
    # cc-rs appends these flags after its /MD default; /MT selects the static CRT.
    $env:CFLAGS_x86_64_pc_windows_msvc = ($previousCFlags + ' /MT').Trim()
    cargo rustc --locked --release -p dev-tool-box -- -C target-feature=+crt-static
    if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed' }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    New-Item -ItemType Directory -Path dist/windows -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $metadata.target_directory 'release/dev-tool-box.exe') -Destination dist/windows/DevToolbox.exe
    Write-Output 'Built: dist/windows/DevToolbox.exe'
} finally {
    $env:CFLAGS_x86_64_pc_windows_msvc = $previousCFlags
    Pop-Location
}
