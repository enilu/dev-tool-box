# Changelog

## 0.4.0 — 2027-01-02

- Expand to fifteen local desktop tools by adding a native multi-tab Notepad with line numbers and text cleanup, a split-view Markdown editor with live preview, and a local To-Do list with JSON backup import/export.
- Add persisted light and dark theme switching, compact single-line page headers, live editor line/character/byte counts and multi-display safe initial window sizing.
- Upgrade Encoding & Hashes with grouped live updates and conditional masked secret inputs, Text Diff with side-by-side inputs plus color-coded Unified Diff output, UUID with per-row copy list mode, and QR codes with L-level correction and 0–12 module margins.
- Persist theme preferences and writing tool drafts locally under %LOCALAPPDATA%\DevToolbox\ while keeping developer tool sessions in memory only.
- Add Japanese interface and localized documentation across the desktop app and website, with all fifteen online tools available in Japanese alongside English and Simplified Chinese.

## 0.3.0 — 2026-12-25

- Expand to twelve local tools with timestamps, JWT inspection and HMAC verification, UUID and random key generation, Cron previews, number bases and colors, QR codes and image conversion.
- Add JSON/YAML/TOML conversion, entity code generation, extended encodings and hashes, file checksums and a step-by-step transformation pipeline.
- Improve large-input limits, decompression errors, conversion feedback, Cron Sunday ranges and background image processing; extend regression coverage.

## 0.2.0 — 2026-12-25

- First open-source native Windows release built with Rust and GPUI Kit.
- Provide five local utilities: JSON workbench, line-by-line encoding, regex extractor, unified diff and read-only SQLite query.
- Support Base64, URL encoding/decoding, MD5 and AES-128-CBC/PKCS7 with explicit user-supplied parameters.
- Ship a statically linked Windows x64 GUI executable and per-user Inno Setup installer with published SHA-256 checksums.
- Add headless GPUI component tests, automated CI checks and the public product website.
