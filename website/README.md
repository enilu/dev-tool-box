# Dev Toolbox website

Public site: https://toolbox.microapp.store/

Home, Online tools, Changelog and Download are available in English and Simplified Chinese. English is the default at `/`; Simplified Chinese uses `/zh-CN/`. The header language menu keeps visitors on the corresponding page using native HTML disclosure and links.

The site uses HTML/CSS and a Python standard-library builder. Nine browser tools live under `/tools/` and `/zh-CN/tools/`: JSON, encoding/hashes, JWT, UUID/secrets, timestamps, regex, diff, numbers/colors and QR codes. Only individual tool pages load JavaScript. Processing runs in a terminable Worker, using local assets with no external runtime dependencies, uploads, analytics, form submissions or saved session text.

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

Tool logic lives in `tools/core.js`, orchestration in `tools/app.js`, specialized result panels in `tools/workspace.js`, and the lazy-loaded CodeMirror adapter in `tools/editor.js`. Page generation lives in `../scripts/web_tools.py`. `build.mjs` bundles pinned npm dependencies into ignored `static/tools/`, including third-party notices. The static builder copies these bundles into `dist/site/assets/tools/`, adding a content version to entry script/worker URLs. Marketing pages retain `script-src 'none'`; tool pages permit only self-hosted scripts/workers. CodeMirror stylesheet elements use a build-generated CSP nonce; inline style attributes support editor measurements and panel resizing on tool pages. `connect-src 'none'` and `form-action 'none'` apply throughout.

The directory retains the same centered content width as the home page; individual tools use the full viewport width. Text tools have line numbers, syntax highlighting, folding, search, fullscreen and resizable input/output panels. JSON offers quick actions, separate conversion/model menus and a tree view. Diff sources are side by side with change highlighting; regex matches are highlighted and listed with capture groups. JWT, UUID, timestamps and colors use dedicated result cards with individual copy actions. Mobile tools switch between Input and Result tabs. Help is collapsed below the workspace.

Text input is limited to 2 MiB; file SHA-256 to 64 MiB; Gzip output to 8 MiB. Workers stop after 10 seconds. JSON formatting preserves large integers; YAML/TOML export rejects unsafe numeric conversions. Regex uses JavaScript syntax, not the desktop Rust engine. QR logos should be scan-tested, especially with low correction levels. Generated entity models infer types from examples and need review before use.

The generated site lives in ignored `dist/site/`. Never publish the repository root, signing keys, app build outputs or verification logs as Pages content.

- Edit the layout, pages and local CSS under `website/`.
- English templates are shared across languages. Maintain matching catalogs under `website/locales/`; keys are the original English strings including placeholders. The builder verifies matching keys, placeholders and changelog bullet translations.
- Each translated page has its own canonical URL, reciprocal `hreflang` links and an English `x-default`. GitHub Pages serves the English root `404.html` for unknown URLs; a Chinese 404 page is also generated at `/zh-CN/404.html`.
- The Changelog page reads the root [CHANGELOG.md](../CHANGELOG.md).
- [release.json](release.json) is a small checked-in snapshot of public GitHub Release metadata for offline local builds.
- The GitHub Pages workflow fetches current published releases during its build and passes that JSON to `scripts/build_site.py --release-data`, validating asset names, repository URLs, sizes and SHA-256 digests before publishing `dist/site`.
