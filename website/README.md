# Dev Toolbox website

Public site: https://toolbox.microapp.store/

Home, Online tools, Changelog and Download are available in English and Simplified Chinese. English is the default at `/`; Simplified Chinese uses `/zh-CN/`. The header language menu keeps visitors on the corresponding page using native HTML disclosure and links.

The site uses HTML/CSS and a Python standard-library builder. Fifteen browser tools live under `/tools/` and `/zh-CN/tools/`: JSON, encoding/hashes, JWT, UUID/secrets, timestamps, regex, diff, numbers/colors, QR codes, PDF merge, PDF page management, images-to-PDF, a plain-text notepad, a Markdown editor and a to-do list. Tool directories load only the small theme controller; individual tool pages also load their tool JavaScript. Developer and PDF processing runs in terminable Workers, using local assets with no external runtime dependencies, uploads, analytics or form submissions. Notepad, Markdown and to-do data use browser localStorage and survive normal browser restarts; other tools do not save session text. Local data does not sync between browsers or devices and is removed when site data is cleared. Document tools are grouped separately on the centered tool directory.

```powershell
# From website/, install the pinned browser dependencies and build local bundles:
npm ci
npm test
npm run build
# From the repository root:
python scripts/build_site.py
python scripts/check_site.py
python -m http.server 8000 --directory dist/site
```

From `website/`, run `npm run test:browser` for Chrome integration tests. CI installs Playwright Chromium instead. Tests cover both languages, Worker processing under the page CSP, regex termination, local file hashing, error states, mobile layout and PNG download. Output and screenshots are stored under ignored `runtime/YYYYMMDD/`.

Tool logic lives in `tools/core.js`, orchestration in `tools/app.js`, specialized result panels in `tools/workspace.js`, and the lazy-loaded CodeMirror adapter in `tools/editor.js`. Page generation lives in `../scripts/web_tools.py`. `build.mjs` bundles pinned npm dependencies into ignored `static/tools/`, including third-party notices. The static builder copies these bundles into `dist/site/assets/tools/`, adding content versions to entry script/worker and stylesheet URLs (CSS edits also invalidate tool asset versions). Marketing pages retain `script-src 'none'`; tool pages and directories permit self-hosted scripts; tool pages also use self-hosted workers. CodeMirror stylesheet elements use a build-generated CSP nonce; inline style attributes support editor measurements and panel resizing on tool pages. `form-action 'none'` applies throughout. Developer tools use `connect-src 'none'`; document pages allow same-origin reads for bundled PDF.js CMaps/standard fonts and local blob image previews. They make no upload or third-party requests.

The directory retains the same centered content width as the home page; individual tools use the full viewport width, including the header brand/navigation aligned to the workspace edge gutters (16 px desktop, 10 px mobile). Individual tools use their current name as the tool-switcher heading, opening a grouped menu on mouse hover or click. Tool-wide actions and compact options sit beside the heading for notepad, Markdown, to-do and developer tools; editor-specific actions stay with their panels, Compare stays between diff sources, and document settings stay with the file workspace. Narrow screens wrap the heading controls onto a second row. The grouped menu includes a tool-directory link; Escape or an outside click closes it, and touch uses click. Text tools have line numbers, syntax highlighting, folding, search, fullscreen and resizable input/output panels. JSON has one compact row of unlabeled conversion/model selectors and quick actions. JSON updates automatically after 200 ms of idle input, without a Run button; conversion/model selections and quick actions apply immediately. Pending work is cancelled on further edits or clearing, and the selected text/tree view is retained. It offers separate conversion/model menus and a tree view. Diff sources are side by side with change highlighting; regex matches are highlighted and listed with capture groups. JWT, UUID, timestamps and colors use dedicated result cards with individual copy actions. Mobile tools switch between Input and Result tabs. Help is collapsed below the workspace.

Online tool directories and individual tools offer a light/dark toggle in the header. Light is the default regardless of the system theme; an explicit preference is saved in localStorage and shared across tools, languages and tabs. `tools/theme.js` runs before first paint, and `static/tools-theme.css` scopes dark styles to tool pages. CodeMirror themes reconfigure in place, retaining text and undo history. PDF/image/QR content keeps its original colors. Home, Download and Changelog retain their existing light styling and load no theme assets. Storage restrictions do not prevent switching for the current page.

Text input is limited to 2 MiB; file SHA-256 to 64 MiB; Gzip output to 8 MiB. Workers stop after 10 seconds. JSON formatting preserves large integers; YAML/TOML export rejects unsafe numeric conversions. Regex uses JavaScript syntax, not the desktop Rust engine. QR margins are adjustable from 0–12 modules (default 4), refresh automatically and apply identically to preview and PNG download without changing the chosen pixel dimensions. QR logos and margins below 4 modules should be scan-tested, especially with low correction levels. Generated entity models infer types from examples and need review before use.

The generated site lives in ignored `dist/site/`. Never publish the repository root, signing keys, app build outputs or verification logs as Pages content.

- Edit the layout, pages and local CSS under `website/`.
- English templates are shared across languages. Maintain matching catalogs under `website/locales/`; keys are the original English strings including placeholders. The builder verifies matching keys, placeholders and changelog bullet translations.
- Each translated page has its own canonical URL, reciprocal `hreflang` links and an English `x-default`. GitHub Pages serves the English root `404.html` for unknown URLs; a Chinese 404 page is also generated at `/zh-CN/404.html`.
- The Changelog page reads the root [CHANGELOG.md](../CHANGELOG.md).
- [release.json](release.json) is a small checked-in snapshot of public GitHub Release metadata for offline local builds.
- The GitHub Pages workflow fetches current published releases during its build and passes that JSON to `scripts/build_site.py --release-data`, validating asset names, repository URLs, sizes and SHA-256 digests before publishing `dist/site`.


## Local document tools

All three document tools start with a centered dropzone and switch to a full-width preview canvas with a sticky right-hand export sidebar (collapsible settings on mobile) once files are loaded. Exporting automatically starts the download while keeping a Download again button available. Every card supports high-resolution lightbox preview (zoom button or double-click) and drag-and-drop reordering alongside move buttons.

- `/tools/pdf-merge/`: choose 2–50 PDFs; sort by filename (A→Z / Z→A), reverse, drag cards (touch grip, keyboard arrows and move buttons supported), add or remove files, inspect pages in the lightbox, then merge and download one PDF. Generation reports reading/file/page progress from the worker, switches to an indeterminate bar while serializing, and reaches 100% only after output is ready. Any file/settings change invalidates the prior download.
- `/tools/pdf-pages/`: manage one PDF; click cards to toggle selection (Shift+click for ranges), select odd/even/all/invert, reverse, apply original page ranges (`3,1-2`), rotate left/right 90°, delete pages, undo (`Ctrl/Cmd+Z`) or restore originals, and export a PDF, per-page ZIP, or grouped ZIP (`1-3;4-6`, with live group preview validation). Export includes only selected, non-deleted pages.
- `/tools/images-to-pdf/`: arrange JPEG/PNG/WebP images, sort by filename, rotate left/right or rotate all, and choose A4/Letter/image-sized paper, auto/portrait/landscape orientation and margins with live WYSIWYG paper-sheet previews. Browser decoding applies EXIF orientation. Images over 24 MP are rejected; the long edge is capped at 4096 px, JPEG re-encoding uses quality 0.94 and other formats become PNG.

Limits: 32 MiB per file, 64 MiB total, 50 files, 300 PDF pages and 128 MiB output. Normalized image bytes are also capped at 64 MiB. Processing runs in `document-worker.js` with a 90-second cancellation limit; Clear/cancel discards document state and releases worker/preview resources. PDFs are copied as pages without rasterizing text; interactive forms, bookmarks and digital signatures are not guaranteed to survive modification. Encrypted PDFs are rejected.

`document-core.js` holds testable PDF/ZIP logic; `documents.js` implements the document workspace and lazily rendered compatibility-build PDF.js thumbnails. `pdf-preview-worker.js`, CMaps and standard fonts are bundled locally. Document bytes never leave the browser. Unit tests validate page counts, page order/rotation and split archives; integration tests reopen downloaded files, verify paper settings, thumbnails, localization, mobile layout and absence of uploads.

## Notepad

`/tools/notepad/` uses a plain-text CodeMirror editor (sharing the existing bundled editor chunk, without syntax-highlighting or fold-gutter noise). It supports multi-tab notes (double-click a tab to rename, `+` to add up to 20 tabs, per-tab undo history), toggleable line numbers, soft wrap, monospace font, find & replace (`Ctrl/Cmd+F`), a lightweight Organize menu (insert timestamp, remove blank lines, trim spaces, deduplicate and sort lines), drag-and-drop UTF-8 text import, fullscreen mode, character/line/byte counts, cursor line/column and selection counts, copy, TXT download (`Ctrl/Cmd+S`) and confirmed clearing. Drafts remain compatible with the original `dev-toolbox.notepad.v1` key and sync across tabs/languages on the same origin; simultaneous edits pause auto-save until the user chooses to save the current tab.

Import and auto-save are limited to 1 MiB. Storage failures leave the note editable and downloadable. Drafts are local to the browser, do not sync between devices, and can disappear when site data is cleared; download important notes. Browser tests cover restoration, imports/downloads, clear confirmation, cross-tab updates, storage failure and mobile layout.

## Markdown editor

`/tools/markdown/` is a full-width, two-column Markdown source/live preview workspace, with a draggable divider (25–75%, arrow keys and Home/End supported, double-click to reset), a preview-only mode that preserves the chosen split width, and Edit/Preview tabs on mobile. It reuses CodeMirror with a lazily loaded Markdown language extension and the existing light/dark theme. Import UTF-8 `.md`, `.markdown` or `.txt`, copy the complete source, search, or download `.md` (Ctrl/Cmd+S). There is no file-name input; downloads use `document.md`. Replacing or clearing text requires confirmation. Content auto-saves locally and restores on reopening. Storage failures preserve the editor and show a backup warning; conflicting tab edits pause saving until the user chooses a version. Clearing content also saves an empty draft. The notepad storage key and data format remain unchanged.

`markdown-worker.js` renders with markdown-it in a terminable worker, debounced by 180 ms, with a 5-second timeout, 1 MiB source/import limit, 20,000-token limit and 4 MiB preview limit. Raw HTML is escaped, automatic image loads are replaced by alt-text placeholders, and relative links are disabled in preview. External links open only when clicked, with `noopener noreferrer`. Browser tests cover Markdown output, imports/downloads, source copy, unsafe content, limits, both languages and mobile layout.

## Local to-do list

`/tools/todos/` uses a task-list workspace with a bottom composer: Enter adds a task and keeps focus for continuous entry. Secondary backup/cleanup actions live in the More options menu. It supports adding, editing, completing and deleting tasks, All/Active/Completed filters, confirmed clearing of completed tasks, and JSON backup import/export. It stores up to 1,000 tasks of 500 characters each. Only submitted tasks and completion state persist locally; typing and unfinished edits stay in memory. New tasks show a subtle creation timestamp; older tasks without a recorded time show a dash. No account or network service is involved.

Markdown and to-do use `local-draft.js`: versioned independent keys, debounced localStorage writes, flush on focus loss/page hide, storage-failure warnings and explicit cross-tab conflict resolution. Existing notepad data remains under its original key. Private browsing and browser cleanup can remove data; keep downloaded/exported backups.

Encoding/hashes, JWT, timestamps, number/color conversion and QR codes update automatically on input or option changes without a Run button; UUID refreshes on option changes while keeping a Generate button, and local-file hashing and QR logos use compact trigger buttons. Encoding hides the secret input unless HMAC or AES is active, conversion hides the input base in color mode, and secret fields include a show/hide toggle. Diff uses Compare and Swap buttons between its two source editors (between the stacked sources on mobile). Document tools highlight the active step dynamically and support card drag reordering alongside left/right move buttons.
