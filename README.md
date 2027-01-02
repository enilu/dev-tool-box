# Dev Toolbox

English | [简体中文](README.zh-CN.md) | [日本語](README.ja.md)

<img src="apps/desktop/resources/dev-toolbox-icon.png" width="72" alt="Dev Toolbox icon">

**A native developer toolbox built with Rust and GPUI Kit.**

[Website](https://toolbox.microapp.store/) · [Online Tools](https://toolbox.microapp.store/tools/) · [Download](https://toolbox.microapp.store/download/) · [Changelog](https://toolbox.microapp.store/changelog/)

No JRE, Node.js or WebView required to run the desktop app.

## Run

Requires Windows 11 x64 and a graphics driver with Direct3D 11 support. Install Rust/MSVC, Visual Studio C++ Build Tools and the Windows SDK, then run from the repository root:

```powershell
cargo run --locked -p dev-tool-box
# Test and build the release executable
./scripts/Build-Windows.ps1
```

The toolchain is pinned to Rust 1.100.1 and GPUI Kit to 0.13.0. The executable is written to `dist/windows/DevToolbox.exe`. The first build downloads dependencies.

## Languages

The desktop app supports Simplified Chinese, English and Japanese. Choose a language at the bottom of the sidebar; the setting is saved locally and restored on the next launch. Existing installations keep Chinese until another language is selected. Switching updates interface labels, input hints, status messages and generated date/Cron descriptions while preserving your input, notes and tasks. Japanese uses the Windows Yu Gothic UI font.

The website also supports all three languages: [English](https://toolbox.microapp.store/), [简体中文](https://toolbox.microapp.store/zh-CN/) and [日本語](https://toolbox.microapp.store/ja/).

## Features

**15 desktop tools** run entirely on your machine, organized into **5 sidebar groups**, with **light and dark themes** and window sizing that adapts to multiple displays:

- **Data formats**:
  - **JSON Workbench**: live parsing, a colorful collapsible tree, compact/expanded views, one-click copying, escaping/unescaping, line numbers, key sorting, XML/YAML/TOML conversion, and Java/Go/Rust/TypeScript/Python/Kotlin model generation.
  - **Pipeline (mini CyberChef)**: chain URL/Base64/Hex/Unicode/Gzip/JSON operations into recipes, inspect intermediate results at each step, and start from built-in presets.
  - **Text Diff**: edit original and modified text side by side, compare or swap inputs, and view a color-coded Unified Diff with added/deleted line counts.
- **Encoding and security**:
  - **Encoding & Hashes**: operations grouped into encoding/decoding, hashes, and encryption/signing, with automatic background updates as inputs or options change. Supports line-by-line Base64, URL, Hex, Unicode, HTML entities, Gzip+Base64, MD5, SHA-1/256/512, CRC32, HMAC-SHA256 and AES-128-CBC, plus local file checksums using multiple algorithms. Secret inputs appear when needed and can be shown or hidden.
  - **JWT Inspector**: decode headers and payloads locally, interpret `iat/nbf/exp` timestamps and expiration status, and verify HS256/384/512 signatures with a show/hide secret field.
  - **UUID & Keys**: generate batches of UUID v4/v7, NanoID, high-entropy random Hex/Base64 keys and passwords. Switch between a list with per-item copying and raw text.
- **Developer utilities**:
  - **Timestamps**: batch conversion between Unix seconds/milliseconds/microseconds and local/UTC/ISO 8601 dates, with shortcuts to copy the current time.
  - **Regex Extractor**: extract all matches using Rust regex syntax; lookaround and backreferences are not supported.
  - **Cron Parser**: parse standard and Spring/Quartz expressions with 5, 6 or 7 fields, display an explanation in the selected interface language, and preview the next 10 trigger times.
  - **Number Bases & Colors**: convert between binary, octal, decimal and hexadecimal, and between HEX/RGB/HSL colors with a live swatch.
- **Image tools**:
  - **QR Codes**: generate high-contrast QR codes with custom dimensions, `L/M/Q/H` error correction, margins of `0–12` modules, an optional center logo and PNG export. Margins below 4 modules display a scanning warning.
  - **Image Tools**: convert, resize and compress local PNG/JPG/WebP images; convert between images and Base64 Data URLs and export locally.
- **Documents and writing**:
  - **Notepad**: create, rename and close multiple tabs; toggle native line numbers and a monospace font; insert timestamps, remove blank lines, trim whitespace, deduplicate or sort lines; import/export TXT files and save content automatically on your machine.
  - **Markdown Editor**: edit alongside a live native GPUI preview supporting headings, bold/italic text, inline code, links, quotes, lists, tables, code blocks and horizontal rules. Includes a preview-only mode, `.md` import/export and local autosave.
  - **To-Do List**: press Enter in the bottom input to add tasks; filter and count all, active or completed items; edit inline, view creation timestamps, clear completed tasks, and import/export JSON backups compatible with the web version.

All processing is local, with no uploads or telemetry. Language and theme preferences and writing data are saved under `%LOCALAPPDATA%\DevToolbox\`. Input text in the other developer tools stays in memory and is discarded when the app closes.

`Ctrl+Enter` runs the current tool's default action; `Ctrl+Q` quits. Text tools accept up to 2 MB of input.

AES inputs use the `Key|IV` format, with both Key and IV consisting of 16 UTF-8 bytes. CBC is intended for development compatibility testing, does not provide authenticated encryption, and should not be used for new sensitive data storage.

## Project layout

```text
apps/desktop/         GPUI Kit desktop interface
crates/toolbox-core/  Independent Rust core for text, media and writing tools
docs/                 Release process and project documentation
installer/windows/    Inno Setup installer configuration
scripts/              Windows builds, tests, release checks and site generation
website/              Multilingual static site and 15 browser-local tools
                      (deployed to toolbox.microapp.store)
```

## Validation

```powershell
python scripts/check_project.py
cargo fmt --all -- --check
cargo test --locked -p toolbox-core
cargo check --locked --workspace
```

Run background tests without opening a native window or interacting with the system mouse, keyboard or clipboard:

```powershell
./scripts/Test-Background.ps1
```

The `headless-tests` feature uses GPUI's in-memory TestPlatform to render real components and dispatch virtual events. It covers all 15 tool pages, language and theme switching, saved language restoration, asynchronous file pickers, error states and control bounds at multiple window sizes in all three languages.

## Windows installer and releases

```powershell
./scripts/Build-Installer.ps1
# If the release executable is already built:
./scripts/Build-Installer.ps1 -SkipAppBuild
# Verify silent installation and uninstallation in an isolated directory:
./scripts/Verify-Installer.ps1
```

Additional build dependencies: Inno Setup 6 and Python's `pefile` package. The release executable uses the Windows GUI subsystem and static MSVC CRT, with embedded ICO and version resources; the sidebar uses a matching PNG. The installer is written to `dist/installer/DevToolbox-Setup-0.4.0-x64.exe`, alongside `SHA256SUMS.txt` and a `.sha256` file.

See [docs/RELEASING.md](docs/RELEASING.md) and [website/README.md](website/README.md) for the complete release and website workflow.

## License

[MIT License](LICENSE)
