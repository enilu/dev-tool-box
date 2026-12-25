# Releasing Dev Toolbox

This repository contains source code, build scripts and website templates. It does not contain release binaries, local SDK caches or private signing keys. Distributable packages belong in GitHub Release assets rather than the source history. Publishing a GitHub release is a separate maintainer action.

## Version and validation

Update the version across `apps/desktop/Cargo.toml`, `crates/toolbox-core/Cargo.toml`, `installer/windows/DevToolbox.iss`, `installer/windows/INSTALL-NOTES.txt`, `apps/desktop/src/main.rs` and `scripts/Verify-Windows.py` together, and record user-facing changes in [CHANGELOG.md](../CHANGELOG.md).

Run full local verification before packaging:

```powershell
python scripts/check_project.py
./scripts/Test-Background.ps1
./scripts/Build-Windows.ps1
./scripts/Build-Installer.ps1 -SkipAppBuild
./scripts/Verify-Installer.ps1
```

- `Test-Background.ps1` checks formatting, unit tests, headless GPUI tests and workspace compilation without opening a desktop window.
- `Build-Windows.ps1` compiles a release binary with the Windows GUI subsystem and static MSVC CRT (`/MT` + `+crt-static`), copying it to `dist/windows/DevToolbox.exe`.
- `Build-Installer.ps1` runs `scripts/Verify-Windows.py`, collects third-party license notices via `scripts/Package-Notices.py`, compiles `installer/windows/DevToolbox.iss` with Inno Setup 6, and writes both `DevToolbox-Setup-<version>-x64.exe.sha256` and `SHA256SUMS.txt`.
- `Verify-Installer.ps1` validates silent install, payload/icon hash identity, bundled notices and silent uninstall in an isolated `runtime/` directory without launching the GUI.

## Release contents

Attach the following assets to the GitHub Release tagged `v<version>`:

- `DevToolbox-Setup-<version>-x64.exe` — Windows 11 x64 per-user installer (contains `DevToolbox.exe`, icon and `licenses/`).
- `SHA256SUMS.txt` — SHA-256 checksum for the installer.

Keep the Windows code-signing status explicit in release notes and on the website; this project does not currently configure Authenticode signing. Never attach private keys, local database files or runtime logs to a release.

## Publishing and website sync

1. Push the release commit to `main` and confirm CI passes.
2. Create the GitHub Release for tag `v<version>` with `DevToolbox-Setup-<version>-x64.exe` and `SHA256SUMS.txt`.
3. Publishing or editing a GitHub Release automatically triggers `.github/workflows/pages.yml`, which fetches live release metadata from GitHub, rebuilds and validates the static site, and deploys it to `https://toolbox.microapp.store/`.
4. Optionally refresh the checked-in local preview snapshot `website/release.json` from the published GitHub Release API response so offline local site builds match the latest version:

```powershell
gh api 'repos/enilu/dev-tool-box/releases?per_page=100' | Set-Content -LiteralPath website/release.json -Encoding utf8
python scripts/build_site.py
python scripts/check_site.py
```
