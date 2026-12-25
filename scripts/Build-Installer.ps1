param([switch]$SkipAppBuild, [string]$Compiler)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if (-not $SkipAppBuild) { & ./scripts/Build-Windows.ps1 }
    if (-not (Test-Path -LiteralPath dist/windows/DevToolbox.exe)) { throw 'Build the Windows application first' }
    python scripts/Verify-Windows.py
    if ($LASTEXITCODE -ne 0) { throw 'Windows executable verification failed' }
    python scripts/Package-Notices.py
    if ($LASTEXITCODE -ne 0) { throw 'Notice packaging failed' }
    if (-not $Compiler) {
        $Compiler = @("$env:LOCALAPPDATA/Programs/Inno Setup 6/ISCC.exe", "${env:ProgramFiles(x86)}/Inno Setup 6/ISCC.exe", "$env:ProgramFiles/Inno Setup 6/ISCC.exe") | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
    if (-not $Compiler) { throw 'Inno Setup 6 is required; alternatively pass -Compiler' }
    $version = (cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages | Where-Object name -eq 'dev-tool-box' | Select-Object -ExpandProperty version
    & $Compiler /Qp "/DAppVersion=$version" installer/windows/DevToolbox.iss
    if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
    $installer = Get-Item "dist/installer/DevToolbox-Setup-$version-x64.exe"
    $hash = (Get-FileHash -LiteralPath $installer.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($installer.Name)" | Set-Content -LiteralPath "$($installer.FullName).sha256" -Encoding ascii
    "$hash  $($installer.Name)" | Set-Content -LiteralPath "dist/installer/SHA256SUMS.txt" -Encoding ascii
    $installer | Select-Object FullName, Length
} finally { Pop-Location }
