# Silent install/uninstall in a new runtime directory; never starts the GUI.
param([string]$Installer = 'dist/installer/DevToolbox-Setup-0.2.0-x64.exe')
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    $uninstallKey = 'HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/DevToolbox.Desktop_is1'
    if (Test-Path -LiteralPath $uninstallKey) { throw 'An existing installation is registered; skip isolated test to preserve it' }
    $testRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot ("runtime/{0}/installer-smoke-{1}" -f (Get-Date -Format yyyyMMdd), (Get-Date -Format HHmmss))))
    $runtimeRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot 'runtime')) + [IO.Path]::DirectorySeparatorChar
    if (-not $testRoot.StartsWith($runtimeRoot, [StringComparison]::OrdinalIgnoreCase)) { throw 'Test directory must be inside project runtime' }
    if (Test-Path -LiteralPath $testRoot) { throw 'Test directory already exists' }
    New-Item -ItemType Directory -Path $testRoot | Out-Null
    $installDir = Join-Path $testRoot 'installed'
    $installerPath = (Resolve-Path -LiteralPath $Installer).Path
    Write-Output 'Testing silent installation in an isolated runtime directory...'
    $installArgs = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/NOICONS', '/TASKS=""', "/DIR=`"$installDir`"", "/LOG=`"$testRoot/install.log`"")
    $installProcess = Start-Process -FilePath $installerPath -ArgumentList $installArgs -WindowStyle Hidden -PassThru -Wait
    if ($installProcess.ExitCode -ne 0) { throw "Installer failed: $($installProcess.ExitCode)" }
    $expected = (Get-FileHash -LiteralPath dist/windows/DevToolbox.exe -Algorithm SHA256).Hash
    $actual = (Get-FileHash -LiteralPath (Join-Path $installDir 'DevToolbox.exe') -Algorithm SHA256).Hash
    if ($expected -ne $actual) { throw 'Installed executable differs from the verified release' }
    if (-not (Test-Path -LiteralPath (Join-Path $installDir 'licenses/THIRD-PARTY-NOTICES.txt'))) { throw 'Installed license notices are missing' }
    $iconHash = (Get-FileHash -LiteralPath apps/desktop/resources/dev-toolbox-icon.ico -Algorithm SHA256).Hash
    if ((Get-FileHash -LiteralPath (Join-Path $installDir 'dev-toolbox-icon.ico') -Algorithm SHA256).Hash -ne $iconHash) { throw 'Installed icon differs from the approved design' }
    Write-Output 'Installed payload and icon match; testing silent uninstall...'
    $uninstaller = [IO.Path]::GetFullPath((Join-Path $installDir 'unins000.exe'))
    if (-not $uninstaller.StartsWith($testRoot + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'Uninstaller must remain inside the isolated test directory' }
    $uninstallProcess = Start-Process -FilePath $uninstaller -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$testRoot/uninstall.log`"") -WindowStyle Hidden -PassThru -Wait
    if ($uninstallProcess.ExitCode -ne 0) { throw "Uninstaller failed: $($uninstallProcess.ExitCode)" }
    if ((Test-Path -LiteralPath (Join-Path $installDir 'DevToolbox.exe')) -or (Test-Path -LiteralPath $uninstallKey)) { throw 'Test installation was not fully removed' }
    @{ installer=$installerPath; installedExeSha256=$actual.ToLowerInvariant(); installExit=0; uninstallExit=0; nativeApplicationStarted=$false } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $testRoot 'verification.json') -Encoding utf8
    Write-Output "PASS: silent install, identical payload/icon and silent uninstall. Logs: $testRoot"
} finally { Pop-Location }
