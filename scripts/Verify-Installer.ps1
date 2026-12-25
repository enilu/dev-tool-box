# Silent install/uninstall using a disposable AppIdentity in runtime/; never touches a user install or starts the GUI.
param([string]$Compiler)
$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
Push-Location $projectRoot
try {
    if (-not (Test-Path -LiteralPath dist/windows/DevToolbox.exe)) { throw 'Build the Windows application first' }
    if (-not $Compiler) {
        $Compiler = @("$env:LOCALAPPDATA/Programs/Inno Setup 6/ISCC.exe", "${env:ProgramFiles(x86)}/Inno Setup 6/ISCC.exe", "$env:ProgramFiles/Inno Setup 6/ISCC.exe") | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
    if (-not $Compiler) { throw 'Inno Setup 6 is required; alternatively pass -Compiler' }
    $tag = [guid]::NewGuid().ToString('N').Substring(0, 12)
    $identity = "DevToolbox.Verification.$tag"
    $uninstallKey = "HKCU:/Software/Microsoft/Windows/CurrentVersion/Uninstall/${identity}_is1"
    if (Test-Path -LiteralPath $uninstallKey) { throw 'Disposable verification identity already registered' }
    $testRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot ("runtime/{0}/installer-smoke-{1}" -f (Get-Date -Format yyyyMMdd), $tag)))
    $runtimeRoot = [IO.Path]::GetFullPath((Join-Path $projectRoot 'runtime')) + [IO.Path]::DirectorySeparatorChar
    if (-not $testRoot.StartsWith($runtimeRoot, [StringComparison]::OrdinalIgnoreCase)) { throw 'Test directory must be inside project runtime' }
    New-Item -ItemType Directory -Path $testRoot | Out-Null
    $verifyInstallerName = "DevToolbox-Verify-$tag"
    $verifyInstallerPath = Join-Path $projectRoot "dist/installer/$verifyInstallerName.exe"
    & $Compiler /Qp "/DAppIdentity=$identity" "/DAppDisplayName=Dev Toolbox Verify $tag" "/DOutputName=$verifyInstallerName" installer/windows/DevToolbox.iss
    if ($LASTEXITCODE -ne 0) { throw 'Verification installer compilation failed' }
    try {
        $installDir = Join-Path $testRoot 'installed'
        Write-Output 'Testing silent installation in an isolated runtime directory...'
        $installArgs = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-', '/NOICONS', '/TASKS=""', "/DIR=`"$installDir`"", "/LOG=`"$testRoot/install.log`"")
        $installProcess = Start-Process -FilePath $verifyInstallerPath -ArgumentList $installArgs -WindowStyle Hidden -PassThru -Wait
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
        @{ verificationTag=$tag; installedExeSha256=$actual.ToLowerInvariant(); installExit=0; uninstallExit=0; nativeApplicationStarted=$false } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $testRoot 'verification.json') -Encoding utf8
        Write-Output "PASS: isolated silent install, identical payload/icon and silent uninstall. Logs: $testRoot"
    } finally {
        if (Test-Path -LiteralPath $verifyInstallerPath) { Remove-Item -LiteralPath $verifyInstallerPath -Force }
    }
} finally { Pop-Location }
