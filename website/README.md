# Dev Toolbox website

Public site: https://toolbox.microapp.store/

Home, Changelog and Download are available in English and Simplified Chinese. English is the default at `/`; Simplified Chinese uses `/zh-CN/`. The header language menu keeps visitors on the corresponding page using native HTML disclosure and links, with no JavaScript, browser-language redirect or stored preference.

The source is HTML/CSS with a Python standard-library builder. There is no JavaScript, client-side API fetch, analytics, external font service or form submission.

```powershell
python scripts/build_site.py
python scripts/check_site.py
python -m http.server 8000 --directory dist/site
```

The generated site lives in ignored `dist/site/`. Never publish the repository root, signing keys, app build outputs or verification logs as Pages content.

- Edit the layout, pages and local CSS under `website/`.
- English templates are shared across languages. Maintain matching catalogs under `website/locales/`; keys are the original English strings including placeholders. The builder verifies matching keys, placeholders and changelog bullet translations.
- Each translated page has its own canonical URL, reciprocal `hreflang` links and an English `x-default`. GitHub Pages serves the English root `404.html` for unknown URLs; a Chinese 404 page is also generated at `/zh-CN/404.html`.
- The Changelog page reads the root [CHANGELOG.md](../CHANGELOG.md).
- [release.json](release.json) is a small checked-in snapshot of public GitHub Release metadata for offline local builds.
- The GitHub Pages workflow fetches current published releases during its build and passes that JSON to `scripts/build_site.py --release-data`, validating asset names, repository URLs, sizes and SHA-256 digests before publishing `dist/site`.
