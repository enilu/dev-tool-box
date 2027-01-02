# Dev Toolbox

[English](README.md) | 简体中文 | [日本語](README.ja.md)

<img src="apps/desktop/resources/dev-toolbox-icon.png" width="72" alt="Dev Toolbox icon">

**Rust + GPUI Kit 原生开发工具箱。**

[Website](https://toolbox.microapp.store/) · [Online Tools](https://toolbox.microapp.store/zh-CN/tools/) · [Download](https://toolbox.microapp.store/zh-CN/download/) · [Changelog](https://toolbox.microapp.store/zh-CN/changelog/)

无需 JRE、Node.js 或 WebView。

## 运行

Windows 11 x64，支持 Direct3D 11 的显卡驱动。安装 Rust/MSVC、Visual Studio C++ Build Tools 和 Windows SDK 后，在仓库根目录执行：

```powershell
cargo run --locked -p dev-tool-box
# 测试并构建发布版本
./scripts/Build-Windows.ps1
```

工具链固定为 Rust 1.100.1；GPUI Kit 固定为 0.13.0。构建产物位于 `dist/windows/DevToolbox.exe`。首次构建需要下载依赖。

## 语言

桌面端支持简体中文、英语和日语。在侧栏底部选择语言，设置会自动保存并在下次启动时恢复；已有安装默认保留中文。切换后会更新界面文案、输入提示、状态信息与生成的时间/Cron 说明，保留已有输入、笔记和待办内容。日语界面使用 Windows 的 Yu Gothic UI 字体。

网站同样提供三种语言：[English](https://toolbox.microapp.store/)、[简体中文](https://toolbox.microapp.store/zh-CN/)和[日本語](https://toolbox.microapp.store/ja/)。

## 功能

共集成 **15 项** 100% 本地执行的桌面工具，按 **5 个分组** 收进轻量侧栏，并支持 **浅色 / 暗黑模式** 一键切换与多屏自适应窗口尺寸：

- **数据格式**：
  - **JSON 工作台**：实时解析、彩色可折叠树、压缩/展开切换、一键复制、去转义/转义、行号与键排序、XML/YAML/TOML 互转、一键生成 Java/Go/Rust/TypeScript/Python/Kotlin 实体类。
  - **链式流水线（迷你 CyberChef）**：将 URL/Base64/Hex/Unicode/Gzip/JSON 等操作串成多步菜谱，逐步预览每一步中间结果，内置常用预设。
  - **文本对比**：上方原始文本与修改后文本并排编辑、中间提供「对比 / 交换」快捷按钮，下方以彩色高亮展示逐行 Unified diff（含 `+ / -` 统计）。
- **编解码与安全**：
  - **编码与哈希**：按「编码解码 / 哈希摘要 / 加密与签名」分组展示，输入或选项变更后后台实时更新；支持逐行 Base64、URL、Hex、Unicode、HTML 实体、Gzip+Base64、MD5、SHA-1/256/512、CRC32、HMAC-SHA256、AES-128-CBC（密钥按需显示并支持显隐切换），以及本地文件多算法哈希校验。
  - **JWT 解析**：本地拆解 Header/Payload、自动解析 `iat/nbf/exp` 时间与过期状态、支持 HS256/384/512 验签（密钥支持显隐切换）。
  - **UUID 与密钥**：批量生成 UUID v4/v7、NanoID、高熵随机 Hex/Base64 密钥与随机密码，支持「列表逐条复制 / 原文」双视图切换。
- **开发常用**：
  - **时间戳**：Unix 秒/毫秒/微秒时间戳与本地/UTC/ISO 8601 日期双向批量互转，带当前时间快捷复制。
  - **正则提取**：Rust regex 语法提取全部匹配项（不支持前后查找及反向引用）。
  - **Cron 解析**：支持 5/6/7 位标准及 Spring/Quartz Cron，按界面语言输出解释并预览未来 10 次触发时间。
  - **进制与颜色**：2/8/10/16 进制互转，以及 HEX / RGB / HSL 颜色互转与实时色块预览。
- **图像工具**：
  - **二维码**：实时生成高对比度二维码，支持自定义尺寸、`L/M/Q/H` 容错级别、`0–12` 格可调留白边距（小于 4 格时提醒扫码风险）、中心嵌入 Logo 图片并导出 PNG。
  - **图片工具**：本地 PNG/JPG/WebP 格式转换与缩放压缩、图片 ↔ Base64 Data URL 互转并导出本地。
- **文档与写作**：
  - **记事本**：多标签新建/重命名/关闭、原生左侧行号与等宽字体切换、文本整理（插入时间 / 去空行 / 去空格 / 行去重 / 排序）、TXT 导入导出，内容自动保存至本机。
  - **Markdown 编辑器**：左右分栏编辑与原生 GPUI 实时预览（标题、粗斜体、行内代码、链接、引用、列表、表格、代码块与分割线），支持「仅预览」和 `.md` 导入导出，自动保存至本机。
  - **待办事项**：底部输入框回车快速新增、全部/未完成/已完成筛选与计数、行内编辑、右侧创建时间记录、清理已完成，以及与网页版兼容的 JSON 备份导入导出。

所有处理均在本机完成，无任何网络上传或遥测。语言、主题偏好与「文档与写作」数据自动保存在 `%LOCALAPPDATA%\DevToolbox\`；其余开发工具的输入文本仅驻留内存，关闭后不保存。

`Ctrl+Enter` 执行当前工具的默认操作，`Ctrl+Q` 退出。文本类工具输入上限为 2 MB。

AES 输入框使用 `Key|IV` 格式，Key 和 IV 分别为 16 个 UTF-8 字节。CBC 仅用于开发兼容性调试，不提供认证加密，勿用于新的敏感数据存储。

## 目录

```text
apps/desktop/         GPUI Kit 桌面界面
crates/toolbox-core/  独立 Rust 文本处理、媒体处理与写作工具核心逻辑
docs/                 发版流程与项目文档
installer/windows/    Inno Setup 安装包配置
scripts/              Windows 构建、测试、发版校验与官网生成脚本
website/              多语言静态官网与十五项浏览器本地工具（部署至 toolbox.microapp.store）
```

## 验证

```powershell
python scripts/check_project.py
cargo fmt --all -- --check
cargo test --locked -p toolbox-core
cargo check --locked --workspace
```

后台测试（不打开原生窗口，不操作系统鼠标、键盘或剪贴板）：

```powershell
./scripts/Test-Background.ps1
```

`headless-tests` 使用 GPUI 的内存 TestPlatform 渲染真实组件、分发虚拟事件，验证全部 15 个工具页的操作、语言与深浅色切换、语言偏好重启恢复、异步文件选择器、错误状态，以及三种语言在多种窗口尺寸下的控件边界。

## Windows 安装包与发版

```powershell
./scripts/Build-Installer.ps1
# 已构建发布版时：
./scripts/Build-Installer.ps1 -SkipAppBuild
# 在隔离目录中静默验证安装与卸载：
./scripts/Verify-Installer.ps1
```

额外构建依赖：Inno Setup 6、Python 的 `pefile` 包。发布程序使用 Windows GUI 子系统和静态 MSVC CRT，嵌入正式 ICO 与版本信息；侧栏使用同一设计的 PNG。安装包输出为 `dist/installer/DevToolbox-Setup-0.4.0-x64.exe`，并同步生成 `SHA256SUMS.txt` 与 `.sha256` 文件。

完整发版与官网联动流程见 [docs/RELEASING.md](docs/RELEASING.md) 与 [website/README.md](website/README.md)。

## 开源协议

[MIT License](LICENSE)
