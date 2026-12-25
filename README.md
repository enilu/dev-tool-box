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

- JSON：格式化、压缩、缩进结构预览，保留对象字段顺序。
- 编码：逐行 Base64、URL 表单编码/解码、MD5、AES-128-CBC/PKCS7。
- 正则：Rust regex 语法提取全部匹配项（不支持前后查找及反向引用）。
- 文本对比：原始文本、修改后文本、Unified diff 三栏显示。
- 数据库：本地 SQLite 文件只读查询，后台执行，最多显示 500 行，约 5 秒执行时间限制。
- 每个工具分别保留本次会话中的输入和结果，支持复制、清空、结果回填；关闭后不保存文本。

`Ctrl+Enter` 执行当前工具的默认操作，`Ctrl+Q` 退出。输入上限为 2 MB。

AES 输入框使用 `Key|IV` 格式，Key 和 IV 分别为 16 个 UTF-8 字节。CBC 仅用于开发兼容性调试，不提供认证加密，勿用于新的敏感数据存储。

## 目录

```text
apps/desktop/         GPUI Kit 桌面界面
crates/toolbox-core/  独立 Rust 文本处理与查询逻辑
docs/                 发版流程与项目文档
installer/windows/    Inno Setup 安装包配置
scripts/              Windows 构建、测试、发版校验与官网生成脚本
website/              零 JS 多语言静态官网源码（部署至 toolbox.microapp.store）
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

额外构建依赖：Inno Setup 6、Python 的 `pefile` 包。发布程序使用 Windows GUI 子系统和静态 MSVC CRT，嵌入正式 ICO 与版本信息；侧栏使用同一设计的 PNG。安装包输出为 `dist/installer/DevToolbox-Setup-0.2.0-x64.exe`，并同步生成 `SHA256SUMS.txt` 与 `.sha256` 文件。

完整发版与官网联动流程见 [docs/RELEASING.md](docs/RELEASING.md) 与 [website/README.md](website/README.md)。

## 开源协议

[MIT License](LICENSE)
