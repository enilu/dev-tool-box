"""Validate static Pages output, local navigation and absence of runtime scripts."""
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit
import argparse
import re
import hashlib
import json
from build_site import LANGUAGES, SITE_URL, SOURCE, tr
from web_tools import TOOLS, DOCUMENT_TOOLS


class Page(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.links = []
        self.ids = set()
        self.headings = 0
        self.main = 0
        self.language = None
        self.scripts = 0
        self.script_sources = []
        self.stylesheets = []
        self.csp = ''
        self.style_nonce = None
        self.passwords = 0
        self.alternates = {}
        self.canonical = None
        self.language_links = {}

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == 'link' and attrs.get('rel') == 'stylesheet':
            self.stylesheets.append(attrs.get('href'))
        if tag == 'html':
            self.language = attrs.get('lang')
        if tag == 'h1':
            self.headings += 1
        if tag == 'main':
            self.main += 1
        if tag in {'script', 'iframe'}:
            self.scripts += 1
            self.script_sources.append(attrs.get('src'))
        if tag == 'meta' and attrs.get('http-equiv') == 'Content-Security-Policy':
            self.csp = attrs.get('content', '')
        if tag == 'meta' and attrs.get('name') == 'tool-style-nonce':
            self.style_nonce = attrs.get('content')
        if tag == 'script' and attrs.get('src'):
            self.links.append(attrs['src'])
        if tag == 'input' and attrs.get('type') == 'password':
            self.passwords += 1
        if tag == 'link' and attrs.get('rel') == 'alternate':
            self.alternates[attrs.get('hreflang')] = attrs.get('href')
        if tag == 'link' and attrs.get('rel') == 'canonical':
            self.canonical = attrs.get('href')
        if tag == 'a' and attrs.get('hreflang'):
            self.language_links[attrs['hreflang']] = attrs.get('href')
        if 'id' in attrs:
            self.ids.add(attrs['id'])
        if tag in {'a', 'link'} and attrs.get('href'):
            self.links.append(attrs['href'])
        if tag == 'img' and attrs.get('src'):
            assert 'alt' in attrs, 'Image missing alternative text'
            self.links.append(attrs['src'])


def check_catalogs():
    reference_tools = json.loads((SOURCE / 'locales/tools.ja.json').read_text(encoding='utf-8'))
    for lang in LANGUAGES:
        if lang in {'en', 'zh-CN'}:
            continue
        tool_catalog = json.loads((SOURCE / f'locales/tools.{lang}.json').read_text(encoding='utf-8'))
        assert tool_catalog.keys() == reference_tools.keys(), f'Incomplete tool labels for {lang}'
        for key, value in tool_catalog.items():
            placeholders = sorted(re.findall(r'\{\d+\}', key))
            assert value.strip() and sorted(re.findall(r'\{\d+\}', value)) == placeholders, (lang, key)


def check(root):
    check_catalogs()
    root = root.resolve()
    expected = {'.nojekyll', 'assets/style.css', 'assets/logo.png', 'assets/favicon.ico', 'assets/og-preview.png'}
    expected.add('assets/tools.css')
    expected.add('assets/tools-theme.css')
    expected.add('assets/markdown.css')
    expected.add('assets/todo.css')
    expected.update('assets/tools/' + p.relative_to(SOURCE / 'static/tools').as_posix() for p in (SOURCE / 'static/tools').rglob('*') if p.is_file())
    for _, (prefix, _, _) in LANGUAGES.items():
        expected.update(prefix + name for name in ['index.html', 'changelog/index.html', 'download/index.html', '404.html'])
        expected.add(prefix + 'tools/index.html')
        expected.update(prefix + 'tools/' + slug + '/index.html' for slug in TOOLS)
    actual = {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file()}
    assert actual == expected, f'Unexpected/missing published files: {actual ^ expected}'
    parsed = {}
    style_version = hashlib.sha256((root / 'assets/style.css').read_bytes()).hexdigest()[:16]
    for path in root.rglob('*.html'):
        parser = Page()
        source = path.read_text(encoding='utf-8')
        assert not re.search(r'\$[A-Za-z_]\w*', source), f'Unexpanded template: {path}'
        parser.feed(source)
        relative = path.relative_to(root).as_posix()
        language = next((lang for lang, (prefix, _, _) in LANGUAGES.items() if prefix and relative.startswith(prefix)), 'en')
        prefix = LANGUAGES[language][0]
        route = relative.removeprefix(prefix).removesuffix('index.html')
        assert parser.language == language and parser.headings == 1 and parser.main == 1, path
        active = route in {f'tools/{slug}/' for slug in TOOLS}
        tool_page = route == 'tools/' or active
        assert parser.scripts == int(active) + int(tool_page), path
        expected_scripts = ['theme', 'app'] if active else ['theme'] if tool_page else []
        assert len(parser.script_sources) == len(expected_scripts) and all(re.fullmatch(fr'/assets/tools/{name}\.js\?v=[a-f0-9]{{16}}', src) for name, src in zip(expected_scripts, parser.script_sources)), path
        assert ('tools-theme-toggle' in parser.ids) == tool_page, path
        expected_styles = [f'/assets/style.css?v={style_version}']
        if tool_page:
            tool_version = parser.script_sources[0].split('?v=')[1]
            expected_styles += [f'/assets/{name}.css?v={tool_version}' for name in ['tools', 'tools-theme'] + (['markdown'] if route == 'tools/markdown/' else ['todo'] if route == 'tools/todos/' else [])]
        assert parser.stylesheets == expected_styles, f'Unversioned or unexpected stylesheets: {path}'
        if language != 'en' and route == '':
            assert f'>{tr("Open online tools", language)}<' in source and '>Open online tools<' not in source, path
            assert f'>{tr("Download & Checksums", language)}<' in source, path
        if active:
            assert parser.style_nonce and f"'nonce-{parser.style_nonce}'" in parser.csp, path
            assert "style-src-attr 'unsafe-inline'" in parser.csp, path
        else:
            assert "style-src 'self';" in parser.csp and 'unsafe-inline' not in parser.csp, path
        assert ("script-src 'self'" if tool_page else "script-src 'none'") in parser.csp, path
        document_page = route in {f'tools/{slug}/' for slug in DOCUMENT_TOOLS}
        assert ("connect-src 'self'" if document_page else "connect-src 'none'") in parser.csp, path
        assert "form-action 'none'" in parser.csp, path
        assert parser.canonical == SITE_URL + (prefix if route == '404.html' else prefix + route), path
        assert parser.alternates == {**{lang: SITE_URL + p + route for lang, (p, _, _) in LANGUAGES.items()}, 'x-default': SITE_URL + route}, path
        assert parser.language_links == {lang: '/' + p + route for lang, (p, _, _) in LANGUAGES.items()}, path
        parsed[path] = parser
    for path, page in parsed.items():
        for link in page.links:
            url = urlsplit(link)
            if url.scheme:
                assert url.scheme == 'https', f'Insecure URL: {link}'
                continue
            assert not url.netloc, f'External protocol-relative URL: {link}'
            raw = unquote(url.path)
            if raw.startswith('/'):
                target = (root / raw.lstrip('/')).resolve()
            else:
                target = (path.parent / raw).resolve() if raw else path
            assert target.is_relative_to(root), f'Link escapes published site: {link}'
            if target.is_dir():
                target /= 'index.html'
            assert target.is_file(), f'Missing local destination in {path.name}: {link}'
            if url.fragment and target in parsed:
                assert unquote(url.fragment) in parsed[target].ids, f'Missing anchor: {link}'
    css = (root / 'assets/style.css').read_text(encoding='utf-8')
    assert '@import' not in css and 'url(http' not in css
    print('PASS: localized tools and marketing pages, navigation, canonical/hreflang, local assets, page-specific script policy')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path, nargs='?', default=Path(__file__).resolve().parents[1] / 'dist/site')
    check(parser.parse_args().directory)
