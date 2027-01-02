"""Generate localized browser tools using the existing static site layout."""
from html import escape
import json
import secrets
import hashlib
from pathlib import Path

DOCUMENT_TOOLS = {'pdf-merge', 'pdf-pages', 'images-to-pdf'}

DOCUMENT_CARDS = DOCUMENT_TOOLS | {'notepad', 'markdown', 'todos'}

TOOLS = {
    'pdf-merge': ('Merge PDFs', 'PDF 合并', 'Merge local PDFs in the order you choose, with page previews.', '按自定义文件顺序合并 PDF，支持页面缩略图预览。'),
    'pdf-pages': ('PDF page manager', 'PDF 页面管理', 'Select, extract, reorder, rotate and delete pages; split into PDFs or ZIP groups.', '选择、提取、排序、旋转、删除页面，逐页或按分组拆分导出。'),
    'images-to-pdf': ('Images to PDF', '图片转 PDF', 'Turn JPEG, PNG and WebP images into a PDF with custom paper, orientation and margins.', '将 JPEG、PNG、WebP 图片合成 PDF，自定义纸张、方向和边距。'),
    'notepad': ('Notepad', '记事本', 'A fast plain-text notepad with local auto-save, copy and TXT import/export.', '轻量纯文本记事，支持本地自动保存、复制与 TXT 导入导出。'),
    'markdown': ('Markdown editor', 'Markdown 编辑器', 'Edit Markdown with a live side-by-side preview; import, copy and download local files.', '双栏 Markdown 编辑与实时预览，支持本地文件导入、复制全文与下载。'),
    'todos': ('To-do list', '待办事项', 'A lightweight to-do list with local auto-save, completion filters and backup import/export.', '轻量待办管理，支持本地自动保存、完成状态、筛选与备份导入导出。'),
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
    for stylesheet in sorted(bundle_dir.parent.glob('*.css')):
        bundle_hash.update(stylesheet.read_bytes())
    asset_version = bundle_hash.hexdigest()[:16]
    tools_catalogs = {
        lang: json.loads((bundle_dir.parents[1] / 'locales' / f'tools.{lang}.json').read_text(encoding='utf-8'))
        for lang in ('ja', 'es', 'pt-BR', 'de', 'fr', 'ko')
    }
    def text(en, cn):
        return cn if language == 'zh-CN' else (tools_catalogs[language][en] if language in tools_catalogs else en)
    def nav(route):
        return ''.join(f'<a href="/{prefix}{r}"' + (' aria-current="page"' if r == 'tools/' else '') + f'>{label}</a>' for r, label in [('', text('Home', '首页')), ('tools/', text('Online tools', '在线工具')), ('changelog/', text('Changelog', '更新记录')), ('download/', text('Download', '下载'))])
    theme_toggle = '<button type="button" id="tools-theme-toggle" aria-pressed="false">' + text('☾ Dark mode', '☾ 暗黑模式') + '</button>'
    def render(route, title, description, content, active=False):
        nonce = secrets.token_urlsafe(18)
        document_page = route in {f'tools/{slug}/' for slug in DOCUMENT_TOOLS}
        values = context | language_context(language, route) | dict(
            title=escape(title + ' — Dev Toolbox'), description=escape(description, quote=True),
            canonical=site_url + prefix + route, base='/' + prefix, baseassets='/assets',
            navigation=nav(route), header_tools=theme_toggle, content=content,
            connection_policy="connect-src 'self'; img-src 'self' blob:;" if document_page else "connect-src 'none'; img-src 'self';",
            script_policy="'self'",
            style_policy=f"style-src 'self' 'nonce-{nonce}'; style-src-attr 'unsafe-inline';" if active else "style-src 'self';",
            extra_head=f'<link rel="stylesheet" href="/assets/tools.css?v={asset_version}"><link rel="stylesheet" href="/assets/tools-theme.css?v={asset_version}">' + (f'<link rel="stylesheet" href="/assets/markdown.css?v={asset_version}">' if route == 'tools/markdown/' else '') + (f'<link rel="stylesheet" href="/assets/todo.css?v={asset_version}">' if route == 'tools/todos/' else '') + f'<script src="/assets/tools/theme.js?v={asset_version}"></script>' + (f'<meta name="tool-style-nonce" content="{nonce}">' if active else ''),
            page_scripts=f'<script type="module" src="/assets/tools/app.js?v={asset_version}"></script>' if active else '',
        )
        destination = output / prefix / route / 'index.html'
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(layout.substitute(values), encoding='utf-8')
    privacy = text('Runs in your browser. No input uploads, account or saved session text.', '在浏览器本地运行，无需上传输入、无需账号，不保存会话文本。')
    index_privacy = text('Runs locally in your browser. No uploads or account. Notepad, Markdown and to-do data stay on this device.', '在浏览器本地处理，无需上传或账号；记事本、Markdown 和待办数据仅保存在当前设备。')
    def cards_for(document):
        return ''.join(f'<a class="tool-card" href="/{prefix}tools/{slug}/"><span class="tool-card-number">{i:02}</span><h2>{escape(text(v[0], v[1]))}</h2><p>{escape(text(v[2], v[3]))}</p><span class="tool-card-arrow" aria-hidden="true">↗</span></a>' for i, (slug, v) in enumerate(((slug,v) for slug,v in TOOLS.items() if (slug in DOCUMENT_CARDS) == document), 1))
    render('tools/', text('Online tools', '在线工具'), index_privacy,
        '<section class="container tools-intro"><p class="eyebrow">DEV TOOLBOX / WEB</p><h1>' + text('Your everyday workbench.<br>Right in the browser.', '日常开发工具，<br>打开浏览器就能用。') + '</h1><p>' + index_privacy + '</p></section><section class="container tool-category"><h2>' + text('Documents & writing', '文档与写作') + '</h2><p>' + text('Local PDF, image and writing tools. Files and drafts stay on your device.', 'PDF、图片与文字记录均在浏览器本地处理，文件与草稿仅留在当前设备。') + '</p></section><section class="container tool-cards" aria-label="' + text('Documents & writing','文档与写作') + '">' + cards_for(True) + '</section><section class="container tool-category"><h2>' + text('Developer tools','开发工具') + '</h2></section><section class="container tool-cards" aria-label="' + text('Developer tools', '开发工具') + '">' + cards_for(False) + '</section><section class="container tools-bottom"><p>' + text('Need Cron, image processing or transformation pipelines? Try the desktop app.', '需要 Cron、图片处理或链式流水线？可使用桌面版。') + f'</p><a class="text-link" href="/{prefix}download/">' + text('Get Dev Toolbox for Windows →', '下载 Windows 桌面版 →') + '</a></section>')
    hints = {
        'todos': text('Only submitted tasks and completion state are saved in this browser. Press Enter to add a task; unsubmitted input is not saved. Creation timestamps appear on the right; older tasks without a recorded time show a dash. Up to 1,000 tasks, 500 characters each. Export JSON backups for migration or recovery. Clearing browser/site data removes the list; there is no account or cloud sync.', '回车提交后保存待办清单和完成状态，输入中的文字不保存。右侧显示创建时间；旧待办未记录时间时显示横线。最多 1000 项，每项 500 字符。可导出 JSON 备份迁移或恢复。清理浏览器或站点数据会删除清单，不提供账号或云同步。'),
        'qrcode': text('Preview updates automatically as you edit text or options. Adjust the white border from 0 to 12 modules, default 4. A module is one small square in the QR code; retain at least 4 for reliable scanning where possible.', '修改文本或选项后自动刷新预览。白边可调整为 0–12 个模块，默认为 4。模块是二维码中的一个小方格，建议尽量保留至少 4 个模块以便稳定扫码。'),
        'markdown': text('Drag the divider to resize the editor and preview; double-click to restore equal widths. Preview only hides the editor, and Back to split view restores it. Mobile has Edit/Preview tabs. UTF-8 import and preview limit: 1 MiB. Ctrl/Cmd+S downloads .md. Content auto-saves in this browser and restore after reopening. Clearing site data removes drafts; download important work. Raw HTML is shown as text; images are represented by their alt text without network requests. Relative links are not opened in preview.', '拖动中间分隔线调整双栏宽度，双击恢复均分；点击“仅预览”隐藏编辑器，“返回双栏”恢复。手机使用编辑/预览标签。UTF-8 导入和预览上限 1 MiB，Ctrl/Cmd+S 下载 .md。内容自动保存在当前浏览器，重新打开可恢复；清理站点数据会删除草稿，重要内容请及时下载。原始 HTML 按文本展示，图片仅显示替代文字，不发起网络请求；预览中不打开相对路径链接。'),
        'pdf-merge': text('2–50 PDFs, 32 MiB per file, 64 MiB total, up to 300 pages. Encrypted PDFs are not supported. Only static pages are guaranteed; review forms, bookmarks and signatures after export.', '支持 2–50 个 PDF，单文件 32 MiB，总计 64 MiB，最多 300 页。暂不支持加密 PDF，面向静态页面处理，表单、书签和签名需在导出后核对。'),
        'pdf-pages': text('Select one PDF. Page ranges refer to original page numbers. Example: 3,1-2; grouped split example: 1-3;4-6. Files are processed locally.', '选择一个 PDF，页码均指原始页码。选择示例：3,1-2；分组拆分示例：1-3;4-6。文件在浏览器本地处理。'),
        'images-to-pdf': text('JPEG, PNG and WebP. Up to 50 images, 32 MiB each, 64 MiB total. Images are normalized locally with orientation correction before PDF creation.', '支持 JPEG、PNG、WebP，最多 50 张，单文件 32 MiB，总计 64 MiB。导出前在浏览器本地校正图片方向并生成 PDF。'),
        'notepad': text('Supports up to 20 note tabs (double-click a tab to rename), line numbers, find & replace (Ctrl/Cmd+F), monospace font, drag-and-drop UTF-8 text import and quick line cleanup. Auto-save uses this browser’s local storage (1 MiB total), not cloud sync. Ctrl/Cmd+S downloads a TXT copy.', '支持最多 20 个记事标签（双击标签改名）、行号、查找与替换（Ctrl/Cmd+F）、等宽字体、拖入文本导入及快捷文本整理。草稿自动保存在当前浏览器（总上限 1 MiB），非云同步，重要内容请按 Ctrl/Cmd+S 下载 TXT 备份。'),
        'json': text('Results update automatically as you edit. Operation and model selections apply immediately. Large integers are preserved. YAML/TOML conversion rejects numbers it cannot safely represent. Code generation infers types from examples; review generated models before use.', '编辑内容后自动更新结果，切换转换格式或实体类语言立即生效。保留大整数精度；YAML/TOML 转换遇到无法安全表示的数字会报错。实体类按示例推断类型，使用前请检查生成结果。'),
        'encoding': text('Results update automatically when input, operation or secret changes. AES uses Key|IV, each 16 UTF-8 bytes, with CBC/PKCS7 and Base64 ciphertext. HMAC uses a UTF-8 secret. File hashing is limited to 64 MiB.', '输入、操作项目或密钥变化后自动更新结果。AES 参数为 Key|IV，各 16 个 UTF-8 字节，采用 CBC/PKCS7 与 Base64 密文。HMAC 使用 UTF-8 密钥。文件哈希上限 64 MiB。'),
        'jwt': text('Claims and timestamps update automatically as you edit the token or secret. HS256/384/512 verification runs locally in your browser. Input limit: 2 MiB.', '输入 Token 或 Secret 后自动更新解析与验签结果。HS256/384/512 签名验证在浏览器本地完成。输入上限 2 MiB。'),
        'timestamp': text('Results update automatically as you edit. ISO dates with Z or offsets are explicit. Date-times without an offset use your browser timezone; date-only values use UTC. Numeric units are inferred by digit count.', '输入后自动更新转换结果。带 Z 或偏移量的 ISO 日期指定时区；无偏移量的日期时间使用浏览器本地时区，纯日期使用 UTC。数字时间戳按位数推断单位。'),
        'convert': text('Results update automatically when input, mode or base changes. Large integers convert cleanly between bases 2, 8, 10 and 16. Color conversion supports HEX, RGB and HSL.', '输入、模式或进制变化后自动更新结果。支持大整数在 2/8/10/16 进制间无损互转，以及 HEX/RGB/HSL 颜色互转。'),
        'regex': text('Uses JavaScript syntax, which differs from the Rust desktop regex engine. Processing stops after 10 seconds. Match positions use UTF-16 offsets.', '使用 JavaScript 正则语法，与桌面版 Rust 引擎有区别。超过 10 秒自动终止，匹配位置为 UTF-16 偏移量。'),
        'uuid': text('Options update results automatically; click Generate for a new batch. Length means bytes for Hex/Base64 keys and characters for NanoID/passwords. Random generation uses browser cryptographic randomness.', '修改选项后自动刷新结果，点击“生成”可获取新一批。Hex/Base64 密钥长度按字节计算，NanoID/密码按字符计算，随机数使用浏览器安全随机源。'),
    }
    hints['convert'] += ' ' + text('Pick a color anywhere on your screen in a supported browser over HTTPS or localhost. Press Esc to cancel. The palette is available when screen picking is unsupported.', '在支持的浏览器中，通过 HTTPS 或 localhost 可选取屏幕任意位置的颜色，按 Esc 取消。不支持屏幕取色时可使用调色板。')
    for slug, v in TOOLS.items():
        title, description = (text(v[0], v[1]), text(v[2], v[3]))
        page_privacy = text('Data auto-saves in this browser on this device. No uploads or account.', '内容自动保存在当前设备的浏览器中，无需上传或账号。') if slug in {'notepad', 'markdown', 'todos'} else privacy
        groups = ''
        for document, label in [(True, text('Documents & writing', '文档与写作')), (False, text('Developer tools', '开发工具'))]:
            links = ''.join(f'<a href="/{prefix}tools/{key}/"' + (' aria-current="page"' if key == slug else '') + f'>{escape(text(value[0], value[1]))}</a>' for key, value in TOOLS.items() if (key in DOCUMENT_CARDS) == document)
            groups += f'<section><h2>{label}</h2>{links}</section>'
        picker_label = f'<h1>{escape(title)}</h1>'
        picker = '<details class="tool-picker"><summary>' + picker_label + '</summary><nav class="tool-picker-panel" aria-label="' + text('Online tools', '在线工具') + '"><a class="tool-directory-link" href="/' + prefix + 'tools/">' + text('Browse all tools', '查看工具目录') + '</a><div class="tool-picker-groups">' + groups + '</div></nav></details>'
        heading = picker
        content = '<section class="container tool-heading">' + heading + f'</section><div class="container tool-shell"><div id="tool-app" data-tool="{slug}" data-asset-version="{asset_version}"></div><noscript>' + text('Enable JavaScript to use this local browser tool.', '请启用 JavaScript 使用此浏览器本地工具。') + '</noscript><details class="tool-help"><summary>' + text('Help & limits', '使用说明与限制') + '</summary><p>' + escape(description) + '</p><p id="tool-hint" class="tool-hint">' + escape(hints.get(slug, text('Input limit: 2 MiB. Ctrl/Cmd+Enter to run. Copy or download results before leaving.', '输入上限 2 MiB，Ctrl/Cmd+Enter 执行。离开页面前请复制或下载结果。'))) + '</p></details><p class="tool-privacy">' + page_privacy + '</p></div>'
        render(f'tools/{slug}/', title, description, content, True)
