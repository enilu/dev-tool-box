"""Generate localized browser tools using the existing static site layout."""
from html import escape
import secrets
import hashlib
from pathlib import Path

TOOLS = {
    'json': ('JSON workbench', 'JSON 工作台', 'Format, fold and convert JSON, YAML and TOML; generate entity code.', '格式化、折叠、转换 JSON/YAML/TOML，生成实体类代码。'),
    'encoding': ('Encoding & hashes', '编码与哈希', 'Base64, URL, Hex, Unicode, HTML, Gzip, hashes and AES-CBC.', 'Base64、URL、Hex、Unicode、HTML、Gzip、哈希与 AES-CBC。'),
    'jwt': ('JWT inspector', 'JWT 解析', 'Inspect claims and dates; verify HS256/384/512 signatures locally.', '解析声明和时间，在浏览器本地验证 HS256/384/512 签名。'),
    'uuid': ('UUID & secrets', 'UUID 与密钥', 'Generate UUID v4/v7, NanoID, passwords and random keys.', '批量生成 UUID v4/v7、NanoID、密码与随机密钥。'),
    'timestamp': ('Timestamp converter', '时间戳', 'Convert seconds, milliseconds, microseconds and ISO 8601 dates.', '秒、毫秒、微秒时间戳与 ISO 8601 日期批量互转。'),
    'regex': ('Regex extractor', '正则提取', 'Extract JavaScript regex matches, capture groups and positions.', '提取 JavaScript 正则匹配结果、捕获组与位置。'),
    'diff': ('Text diff', '文本对比', 'Compare two texts and download a unified diff.', '比较两份文本，复制或下载 Unified diff。'),
    'convert': ('Numbers & colors', '进制与颜色', 'Convert large integers between bases, and HEX/RGB/HSL colors.', '大整数二/八/十/十六进制互转，以及 HEX/RGB/HSL 颜色转换。'),
    'qrcode': ('QR codes', '二维码', 'Generate PNG QR codes with custom size, correction and optional logo.', '自定义尺寸、容错等级与中心图片，生成并下载 PNG 二维码。'),
}


def build_tools(output, prefix, language, layout, context, language_context, site_url):
    bundle_dir = Path(__file__).resolve().parents[1] / 'website/static/tools'
    bundle_hash = hashlib.sha256()
    for bundle in sorted(bundle_dir.glob('*.js')):
        bundle_hash.update(bundle.read_bytes())
    asset_version = bundle_hash.hexdigest()[:16]
    zh = language == 'zh-CN'
    def text(en, cn):
        return cn if zh else en
    def nav(route):
        return ''.join(f'<a href="/{prefix}{r}"' + (' aria-current="page"' if r == 'tools/' else '') + f'>{label}</a>' for r, label in [('', text('Home', '首页')), ('tools/', text('Online tools', '在线工具')), ('changelog/', text('Changelog', '更新记录')), ('download/', text('Download', '下载'))])
    def render(route, title, description, content, active=False):
        nonce = secrets.token_urlsafe(18)
        values = context | language_context(language, route) | dict(
            title=escape(title + ' — Dev Toolbox'), description=escape(description, quote=True),
            canonical=site_url + prefix + route, base='/' + prefix, baseassets='/assets',
            navigation=nav(route), content=content,
            script_policy="'self'" if active else "'none'",
            style_policy=f"style-src 'self' 'nonce-{nonce}'; style-src-attr 'unsafe-inline';" if active else "style-src 'self';",
            extra_head='<link rel="stylesheet" href="/assets/tools.css">' + (f'<meta name="tool-style-nonce" content="{nonce}">' if active else ''),
            page_scripts=f'<script type="module" src="/assets/tools/app.js?v={asset_version}"></script>' if active else '',
        )
        destination = output / prefix / route / 'index.html'
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(layout.substitute(values), encoding='utf-8')
    privacy = text('Runs in your browser. No input uploads, account or saved session text.', '在浏览器本地运行，无需上传输入、无需账号，不保存会话文本。')
    cards = ''.join(f'<a class="tool-card" href="/{prefix}tools/{slug}/"><span class="tool-card-number">{i:02}</span><h2>{escape(v[1 if zh else 0])}</h2><p>{escape(v[3 if zh else 2])}</p><span class="tool-card-arrow" aria-hidden="true">↗</span></a>' for i, (slug, v) in enumerate(TOOLS.items(), 1))
    render('tools/', text('Online tools', '在线工具'), privacy,
        '<section class="container tools-intro"><p class="eyebrow">DEV TOOLBOX / WEB</p><h1>' + text('Your everyday workbench.<br>Right in the browser.', '日常开发工具，<br>打开浏览器就能用。') + '</h1><p>' + privacy + '</p></section><section class="container tool-cards" aria-label="' + text('Tools', '工具列表') + '">' + cards + '</section><section class="container tools-bottom"><p>' + text('Need Cron, image processing or transformation pipelines? Try the desktop app.', '需要 Cron、图片处理或链式流水线？可使用桌面版。') + f'</p><a class="text-link" href="/{prefix}download/">' + text('Get Dev Toolbox for Windows →', '下载 Windows 桌面版 →') + '</a></section>')
    hints = {
        'json': text('Large integers are preserved. YAML/TOML conversion rejects numbers it cannot safely represent. Code generation infers types from examples; review generated models before use.', '保留大整数精度；YAML/TOML 转换遇到无法安全表示的数字会报错。实体类按示例推断类型，使用前请检查生成结果。'),
        'encoding': text('AES uses Key|IV, each 16 UTF-8 bytes, with CBC/PKCS7 and Base64 ciphertext. HMAC uses a UTF-8 secret. File hashing is limited to 64 MiB.', 'AES 参数为 Key|IV，各 16 个 UTF-8 字节，采用 CBC/PKCS7 与 Base64 密文。HMAC 使用 UTF-8 密钥。文件哈希上限 64 MiB。'),
        'timestamp': text('ISO dates with Z or offsets are explicit. Date-times without an offset use your browser timezone; date-only values use UTC. Numeric units are inferred by digit count.', '带 Z 或偏移量的 ISO 日期指定时区；无偏移量的日期时间使用浏览器本地时区，纯日期使用 UTC。数字时间戳按位数推断单位。'),
        'regex': text('Uses JavaScript syntax, which differs from the Rust desktop regex engine. Processing stops after 10 seconds. Match positions use UTF-16 offsets.', '使用 JavaScript 正则语法，与桌面版 Rust 引擎有区别。超过 10 秒自动终止，匹配位置为 UTF-16 偏移量。'),
        'uuid': text('Length means bytes for Hex/Base64 keys and characters for NanoID/passwords. Random generation uses browser cryptographic randomness.', 'Hex/Base64 密钥长度按字节计算，NanoID/密码按字符计算，随机数使用浏览器安全随机源。'),
    }
    for slug, v in TOOLS.items():
        title, description = (v[1], v[3]) if zh else (v[0], v[2])
        tabs = ''.join(f'<a href="/{prefix}tools/{s}/"' + (' aria-current="page"' if s == slug else '') + f'>{escape(vv[1 if zh else 0])}</a>' for s, vv in TOOLS.items())
        content = f'<section class="container tool-heading"><a class="text-link" href="/{prefix}tools/">← ' + text('All tools', '全部工具') + f'</a><h1>{escape(title)}</h1></section><div class="container tool-shell"><nav class="tool-tabs" aria-label="' + text('Online tools', '在线工具') + '">' + tabs + f'</nav><div id="tool-app" data-tool="{slug}"></div><noscript>' + text('Enable JavaScript to use this local browser tool.', '请启用 JavaScript 使用此浏览器本地工具。') + '</noscript><details class="tool-help"><summary>' + text('Help & limits', '使用说明与限制') + '</summary><p>' + escape(description) + '</p><p id="tool-hint" class="tool-hint">' + escape(hints.get(slug, text('Input limit: 2 MiB. Ctrl/Cmd+Enter to run. Copy or download results before leaving.', '输入上限 2 MiB，Ctrl/Cmd+Enter 执行。离开页面前请复制或下载结果。'))) + '</p></details><p class="tool-privacy">' + privacy + '</p></div>'
        render(f'tools/{slug}/', title, description, content, True)
