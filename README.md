# Dev Toolbox

<img src="apps/desktop/resources/dev-toolbox-icon.png" width="72" alt="Dev Toolbox icon">

**Rust + GPUI Kit 原生开发工具箱。**

[Website](https://toolbox.microapp.store/) · [Download](https://toolbox.microapp.store/download/) · [Changelog](https://toolbox.microapp.store/changelog/)

参考 [Hexa](https://github.com/enilu/hexa) 的组件选型、浅色工作台布局与开源发版规范。无需 JRE、Node.js 或 WebView。

## 运行

Windows 11 x64，支持 Direct3D 11 的显卡驱动。安装 Rust/MSVC、Visual Studio C++ Build Tools 和 Windows SDK 后，在仓库根目录执行：

```powershell
cargo run --locked -p dev-tool-box
# 测试并构建发布版本
./scripts/Build-Windows.ps1
```

工具链固定为 Rust 1.100.1；GPUI Kit 固定为 0.13.0。构建产物位于 `dist/windows/DevToolbox.exe`。首次构建需要下载依赖。

## 功能

共集成 12 项 100% 本地执行的开发工具，按 4 个分组收进轻量侧栏：

- **数据格式**：
  - JSON 工作台：实时解析、彩色可折叠树、压缩/展开切换、一键复制、去转义/转义、行号与键排序、XML/YAML/TOML 互转、一键生成 Java/Go/Rust/TypeScript/Python/Kotlin 实体类。
  - 链式流水线（迷你 CyberChef）：将 URL/Base64/Hex/Unicode/Gzip/JSON 等操作串成多步菜谱，逐步预览每一步中间结果，内置常用预设。
  - 文本对比：原始文本、修改后文本、Unified diff 三栏显示。
- **编解码与安全**：
  - 编码与哈希：逐行 Base64、URL、Hex、Unicode、HTML 实体、Gzip+Base64、MD5、SHA-1/256/512、CRC32、HMAC-SHA256、AES-128-CBC，以及本地文件多算法哈希校验。
  - JWT 解析：本地拆解 Header/Payload、自动解析 `iat/nbf/exp` 时间与过期状态、支持 HS256/384/512 验签。
  - UUID 与密钥：批量生成 UUID v4/v7、NanoID、高熵随机 Hex/Base64 密钥与随机密码。
- **开发常用**：
  - 时间戳：Unix 秒/毫秒时间戳与本地/UTC/ISO 8601 日期双向批量互转，带当前时间快捷复制。
  - 正则提取：Rust regex 语法提取全部匹配项（不支持前后查找及反向引用）。
  - Cron 解析：支持 5/6/7 位标准及 Spring/Quartz Cron，输出中文解释并预览未来 10 次触发时间。
  - 进制与颜色：2/8/10/16 进制互转，以及 HEX / RGB / HSL 颜色互转与实时色块预览。
- **图像工具**：
  - 二维码：实时生成高对比度二维码，支持自定义尺寸、容错率、中心嵌入 Logo 图片并保存 PNG。
  - 图片工具：本地 PNG/JPG/WebP 格式转换与缩放压缩、图片 ↔ Base64 Data URL 互转并保存本地。
- 所有处理均在本机完成，关闭后不保存输入文本。

`Ctrl+Enter` 执行当前工具的默认操作，`Ctrl+Q` 退出。输入上限为 2 MB。

AES 输入框使用 `Key|IV` 格式，Key 和 IV 分别为 16 个 UTF-8 字节。CBC 仅用于开发兼容性调试，不提供认证加密，勿用于新的敏感数据存储。

## 目录

```text
apps/desktop/         GPUI Kit 桌面界面
crates/toolbox-core/  独立 Rust 文本处理与查询逻辑
docs/                 发版流程与项目文档
installer/windows/    Inno Setup 安装包配置
scripts/              Windows 构建、测试、发版校验与官网生成脚本
website/              多语言静态官网与十二项浏览器本地工具（部署至 toolbox.microapp.store）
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

`headless-tests` 使用 GPUI 的内存 TestPlatform 渲染真实组件、分发虚拟事件，验证工具操作、异步结果、错误状态和窗口尺寸下的控件边界。

## Windows 安装包与发版

```powershell
./scripts/Build-Installer.ps1
# 已构建发布版时：
./scripts/Build-Installer.ps1 -SkipAppBuild
# 在隔离目录中静默验证安装与卸载：
./scripts/Verify-Installer.ps1
```

额外构建依赖：Inno Setup 6、Python 的 `pefile` 包。发布程序使用 Windows GUI 子系统和静态 MSVC CRT，嵌入正式 ICO 与版本信息；侧栏使用同一设计的 PNG。安装包输出为 `dist/installer/DevToolbox-Setup-0.3.0-x64.exe`，并同步生成 `SHA256SUMS.txt` 与 `.sha256` 文件。

完整发版与官网联动流程见 [docs/RELEASING.md](docs/RELEASING.md) 与 [website/README.md](website/README.md)。

## 开源协议

[MIT License](LICENSE)
