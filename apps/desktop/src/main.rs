#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
extern crate gpui_kit as gpui;

mod json_view;
mod theme;
mod tools_view;
mod window_layout;
mod writing_view;

use gpui_kit::{
    component::{
        button::*,
        input::{EditorState, Input, InputEvent, InputState, Textarea, TextareaState},
        scroll::ScrollableElement,
        *,
    },
    prelude::*,
    *,
};
use std::collections::HashSet;
use std::path::PathBuf;
use theme::{apply_gpui_theme, Palette};
use toolbox_core::{
    AppPrefs, CodeLang, ColorResult, CronResult, DiffLine, DiffLineKind, GenKind, GenOptions,
    ImageOutputFormat, ImageProcessResult, JsonValue, JwtInspectResult, Language, MdBlock,
    NotepadDoc, NowSummary, PipelineRun, QrErrorLevel, QrOptions, RadixResult, RecipeStep, TodoDoc,
    TodoFilter,
};
use writing_view::{initial_markdown_text, initial_notepad_doc, initial_todo_doc, text_stats};

pub(crate) const MAX_TREE_LINES: usize = 1500;
pub(crate) const MAX_MEDIA_BYTES: usize = 20 * 1024 * 1024;
pub(crate) const JSON_SAMPLE: &str = r#"{"name":"Dev Toolbox","version":"0.4.0","native":true,"count":15,"author":null,"tools":["JSON","流水线","JWT","二维码","图片","记事本"],"meta":{"engine":"GPUI Kit","localOnly":true,"shortcuts":{"run":"Ctrl+Enter","quit":"Ctrl+Q"}}}"#;
pub(crate) const QR_SAMPLE: &str = "https://toolbox.microapp.store/";
pub(crate) const JWT_SAMPLE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkRldiBUb29sYm94IiwiaWF0IjoxNzAwMDAwMDAwLCJleHAiOjE5MDAwMDAwMDB9.yJ9xA-5vN-example-signature";

pub(crate) const ENCODE_GROUPS: [(&str, &[&str]); 3] = [
    (
        "编码解码",
        &[
            "Base64 编码",
            "Base64 解码",
            "URL 编码",
            "URL 解码",
            "Hex 编码",
            "Hex 解码",
            "Unicode 编码",
            "Unicode 解码",
            "HTML 编码",
            "HTML 解码",
            "Gzip+Base64 压缩",
            "Gzip+Base64 解压",
        ],
    ),
    ("哈希摘要", &["MD5", "SHA-1", "SHA-256", "SHA-512", "CRC32"]),
    ("加密与签名", &["HMAC-SHA256", "AES 加密", "AES 解密"]),
];

fn encode_needs_secret(op: &str) -> bool {
    matches!(op, "HMAC-SHA256" | "AES 加密" | "AES 解密")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Json,
    Pipeline,
    Diff,
    Encode,
    Jwt,
    Generator,
    Timestamp,
    Regex,
    Cron,
    Convert,
    QrCode,
    ImageTool,
    Notepad,
    Markdown,
    Todo,
}

impl Page {
    #[cfg(all(test, feature = "headless-tests"))]
    pub(crate) const ALL: [Page; 15] = [
        Page::Json,
        Page::Pipeline,
        Page::Diff,
        Page::Encode,
        Page::Jwt,
        Page::Generator,
        Page::Timestamp,
        Page::Regex,
        Page::Cron,
        Page::Convert,
        Page::QrCode,
        Page::ImageTool,
        Page::Notepad,
        Page::Markdown,
        Page::Todo,
    ];

    pub(crate) fn meta(self) -> (assets::IconName, &'static str, &'static str) {
        match self {
            Page::Json => (
                assets::IconName::Braces,
                "JSON 工作台",
                "实时解析、彩色折叠、压缩、XML/YAML/TOML 互转与实体类代码生成",
            ),
            Page::Pipeline => (
                assets::IconName::Workflow,
                "链式流水线",
                "多步编解码、解压与格式化串成菜谱，逐步预览中间结果",
            ),
            Page::Diff => (
                assets::IconName::GitCompare,
                "文本对比",
                "并排编辑两个版本，下方彩色展示逐行 Unified diff",
            ),
            Page::Encode => (
                assets::IconName::ArrowLeftRight,
                "编码与哈希",
                "Base64 / URL / Hex / Unicode / HTML / Gzip / 哈希 / AES 与文件校验",
            ),
            Page::Jwt => (
                assets::IconName::ShieldCheck,
                "JWT 解析",
                "本地拆解 Header / Payload、时间过期判断与 HS256/384/512 验签",
            ),
            Page::Generator => (
                assets::IconName::KeyRound,
                "UUID 与密钥",
                "批量生成 UUID v4/v7、NanoID、随机 Hex/Base64 密钥与密码",
            ),
            Page::Timestamp => (
                assets::IconName::Clock,
                "时间戳",
                "Unix 秒/毫秒/微秒时间戳与本地/UTC/ISO 日期双向批量互转",
            ),
            Page::Regex => (
                assets::IconName::Regex,
                "正则提取",
                "使用 Rust regex 语法从文本中快速提取全部匹配内容",
            ),
            Page::Cron => (
                assets::IconName::CalendarClock,
                "Cron 解析",
                "解析 5/6/7 位标准及 Spring/Quartz Cron，中文解释并预览未来 10 次触发",
            ),
            Page::Convert => (
                assets::IconName::Palette,
                "进制与颜色",
                "2/8/10/16 进制互转与 HEX / RGB / HSL 颜色互转及色块预览",
            ),
            Page::QrCode => (
                assets::IconName::QrCode,
                "二维码",
                "实时生成二维码、调节容错与留白边距、嵌入中心图并导出 PNG",
            ),
            Page::ImageTool => (
                assets::IconName::Image,
                "图片工具",
                "本地 PNG/JPG/WebP 格式转换、缩放压缩与 Base64 Data URL 互转",
            ),
            Page::Notepad => (
                assets::IconName::NotebookPen,
                "记事本",
                "多标签便签、行号与等宽切换、文本整理与本地自动保存",
            ),
            Page::Markdown => (
                assets::IconName::FileText,
                "Markdown 编辑器",
                "左右分栏实时原生预览、仅预览模式与 .md 导入导出",
            ),
            Page::Todo => (
                assets::IconName::ListChecks,
                "待办事项",
                "回车快速新增、状态筛选、创建时间记录与 JSON 备份导入导出",
            ),
        }
    }
}

pub(crate) const NAV_GROUPS: [(&str, &[Page]); 5] = [
    ("数据格式", &[Page::Json, Page::Pipeline, Page::Diff]),
    ("编解码与安全", &[Page::Encode, Page::Jwt, Page::Generator]),
    (
        "开发常用",
        &[Page::Timestamp, Page::Regex, Page::Cron, Page::Convert],
    ),
    ("图像工具", &[Page::QrCode, Page::ImageTool]),
    ("文档与写作", &[Page::Notepad, Page::Markdown, Page::Todo]),
];

assets::icon_assets!(
    MenuIcons,
    [
        Braces,
        Workflow,
        GitCompare,
        ArrowLeftRight,
        ShieldCheck,
        KeyRound,
        Clock,
        Regex,
        CalendarClock,
        Palette,
        QrCode,
        Image,
        NotebookPen,
        FileText,
        ListChecks,
        Sun,
        Moon,
        Eye,
        EyeOff,
        Upload,
        Pencil,
        Check,
        RefreshCw,
        ArrowDownToLine,
        Copy,
        CopyCheck,
        CodeXml,
        FileCode,
        Quote,
        ListOrdered,
        FoldVertical,
        UnfoldVertical,
        ArrowDownAZ,
        Trash,
        Sparkles,
        CircleMinus,
        CirclePlus,
        ImagePlus,
        Download,
        X,
        Plus,
        ArrowUp,
        ArrowDown,
        Hash,
        Play,
    ]
);

struct AppAssets;
impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        match MenuIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => assets::Assets.load(path),
        }
    }
    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        let mut paths = assets::Assets.list(path)?;
        paths.extend(MenuIcons.list(path)?);
        Ok(paths)
    }
}

actions!(toolbox, [Run, Quit]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum JsonViewMode {
    Tree,
    Compact,
    Escape,
    Xml,
    Yaml,
    Toml,
    Code,
}

pub(crate) struct JsonState {
    pub(crate) mode: JsonViewMode,
    pub(crate) code_lang: CodeLang,
    pub(crate) keep_escapes: bool,
    pub(crate) show_line_numbers: bool,
    pub(crate) sort_keys: bool,
    pub(crate) collapsed: HashSet<String>,
    pub(crate) parsed: Option<JsonValue>,
    pub(crate) parse_error: Option<String>,
    pub(crate) convert_error: Option<String>,
    pub(crate) copied: bool,
    pub(crate) scroll: ScrollHandle,
}

impl Default for JsonState {
    fn default() -> Self {
        Self {
            mode: JsonViewMode::Tree,
            code_lang: CodeLang::Java,
            keep_escapes: true,
            show_line_numbers: true,
            sort_keys: false,
            collapsed: HashSet::new(),
            parsed: None,
            parse_error: None,
            convert_error: None,
            copied: false,
            scroll: ScrollHandle::new(),
        }
    }
}

pub(crate) struct PipelineState {
    pub(crate) input: Entity<TextareaState>,
    pub(crate) recipe: Vec<RecipeStep>,
    pub(crate) run: PipelineRun,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct JwtState {
    pub(crate) token: Entity<TextareaState>,
    pub(crate) secret: Entity<InputState>,
    pub(crate) result: Result<JwtInspectResult, String>,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct GeneratorState {
    pub(crate) kind: GenKind,
    pub(crate) count: usize,
    pub(crate) length: usize,
    pub(crate) uppercase: bool,
    pub(crate) no_hyphens: bool,
    pub(crate) list_mode: bool,
    pub(crate) output: Entity<TextareaState>,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct TimestampState {
    pub(crate) now: NowSummary,
    pub(crate) input: Entity<TextareaState>,
    pub(crate) output: Entity<TextareaState>,
}

pub(crate) struct CronState {
    pub(crate) input: Entity<InputState>,
    pub(crate) result: Result<CronResult, String>,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct ConvertState {
    pub(crate) radix_input: Entity<InputState>,
    pub(crate) from_base: u32,
    pub(crate) radix_result: Result<RadixResult, String>,
    pub(crate) color_input: Entity<InputState>,
    pub(crate) color_result: Result<ColorResult, String>,
}

pub(crate) struct QrState {
    pub(crate) input: Entity<TextareaState>,
    pub(crate) size: u32,
    pub(crate) ecc: QrErrorLevel,
    pub(crate) margin: u32,
    pub(crate) logo_name: Option<String>,
    pub(crate) logo_bytes: Option<Vec<u8>>,
    pub(crate) png_bytes: Option<Vec<u8>>,
    pub(crate) preview: Option<std::sync::Arc<Image>>,
    pub(crate) error: Option<String>,
}

pub(crate) struct ImageToolState {
    pub(crate) source_name: Option<String>,
    pub(crate) source_bytes: Option<Vec<u8>>,
    pub(crate) format: ImageOutputFormat,
    pub(crate) jpeg_quality: u8,
    pub(crate) max_width: Option<u32>,
    pub(crate) result: Option<ImageProcessResult>,
    pub(crate) preview: Option<std::sync::Arc<Image>>,
    pub(crate) base64_input: Entity<TextareaState>,
    pub(crate) error: Option<String>,
    pub(crate) job_id: u64,
}

pub(crate) struct NotepadState {
    pub(crate) doc: NotepadDoc,
    pub(crate) editor: Entity<EditorState>,
    pub(crate) rename_input: Entity<InputState>,
    pub(crate) renaming: bool,
    pub(crate) suppress_sync: bool,
}

pub(crate) struct MarkdownState {
    pub(crate) editor: Entity<TextareaState>,
    pub(crate) blocks: Vec<MdBlock>,
    pub(crate) preview_only: bool,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct TodoState {
    pub(crate) doc: TodoDoc,
    pub(crate) filter: TodoFilter,
    pub(crate) composer: Entity<InputState>,
    pub(crate) edit_input: Entity<InputState>,
    pub(crate) editing_id: Option<String>,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) struct Toolbox {
    pub(crate) app_icon: std::sync::Arc<Image>,
    pub(crate) storage_dir: Option<PathBuf>,
    pub(crate) prefs: AppPrefs,
    pub(crate) page: Page,
    pub(crate) nav_scroll: ScrollHandle,
    // Classic text tools (JSON input/output, Encode, Regex, Diff)
    pub(crate) json_in: Entity<TextareaState>,
    pub(crate) json_out: Entity<TextareaState>,
    pub(crate) encode_in: Entity<TextareaState>,
    pub(crate) encode_out: Entity<TextareaState>,
    pub(crate) encode_param: Entity<InputState>,
    pub(crate) encode_group: usize,
    pub(crate) encode_op: &'static str,
    pub(crate) encode_job_id: u64,
    pub(crate) regex_in: Entity<TextareaState>,
    pub(crate) regex_out: Entity<TextareaState>,
    pub(crate) regex_pattern: Entity<InputState>,
    pub(crate) diff_left: Entity<TextareaState>,
    pub(crate) diff_right: Entity<TextareaState>,
    pub(crate) diff_out: Entity<TextareaState>,
    pub(crate) diff_lines: Vec<DiffLine>,
    pub(crate) diff_scroll: ScrollHandle,
    // Dedicated rich tool states
    pub(crate) json: JsonState,
    pub(crate) pipeline: PipelineState,
    pub(crate) jwt: JwtState,
    pub(crate) generator: GeneratorState,
    pub(crate) timestamp: TimestampState,
    pub(crate) cron: CronState,
    pub(crate) convert: ConvertState,
    pub(crate) qr: QrState,
    pub(crate) image_tool: ImageToolState,
    // Writing tools (locally persisted when storage_dir is Some)
    pub(crate) notepad: NotepadState,
    pub(crate) markdown: MarkdownState,
    pub(crate) todo: TodoState,
    pub(crate) file_picker: Option<Task<()>>,
    pub(crate) _subs: Vec<Subscription>,
    pub(crate) status: String,
    pub(crate) error: bool,
    pub(crate) busy: bool,
}

impl Toolbox {
    #[cfg(all(test, feature = "headless-tests"))]
    pub(crate) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new_with_storage(w, cx, None)
    }

    pub(crate) fn new_with_storage(
        w: &mut Window,
        cx: &mut Context<Self>,
        storage_dir: Option<PathBuf>,
    ) -> Self {
        let prefs = Self::load_file(storage_dir.as_deref(), "prefs.json")
            .map(|s| AppPrefs::from_json(&s))
            .unwrap_or_else(AppPrefs::default_prefs);
        let language = prefs.language;

        let json_in = cx.new(|cx| TextareaState::new(w, cx).default_value(JSON_SAMPLE));
        let initial_parsed = toolbox_core::parse_json(JSON_SAMPLE, true).ok();
        let initial_json_out = initial_parsed
            .as_ref()
            .and_then(|v| toolbox_core::json_format(v, false, false).ok())
            .unwrap_or_default();
        let json_out = cx.new(|cx| TextareaState::new(w, cx).default_value(initial_json_out));

        let encode_sample = "Hello, 开发者！";
        let initial_encode_out =
            toolbox_core::encode(encode_sample, "Base64 编码", "").unwrap_or_default();
        let encode_in = cx.new(|cx| TextareaState::new(w, cx).default_value(encode_sample));
        let encode_out = cx.new(|cx| {
            TextareaState::new(w, cx)
                .default_value(initial_encode_out)
                .placeholder(language.text("输入变化后实时输出结果"))
        });
        let encode_param = cx.new(|cx| {
            InputState::new(w, cx)
                .masked(true)
                .placeholder(language.text("HMAC 密钥 或 AES-128 Key|IV（各 16 字节）"))
        });

        let regex_in = cx.new(|cx| {
            TextareaState::new(w, cx).default_value("联系 hello@example.com 或 dev@example.org")
        });
        let regex_out = cx.new(|cx| {
            TextareaState::new(w, cx).placeholder(language.text("运行正则提取后结果显示在这里"))
        });
        let regex_pattern = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(language.text("正则表达式，例如 \\d+"))
                .default_value(r"[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}")
        });

        let diff_left_sample = "Hello, world!\nRust + GPUI\n";
        let diff_right_sample = "Hello, developer!\nRust + GPUI\nEnjoy building.\n";
        let diff_left = cx.new(|cx| TextareaState::new(w, cx).default_value(diff_left_sample));
        let diff_right = cx.new(|cx| TextareaState::new(w, cx).default_value(diff_right_sample));
        let initial_diff = toolbox_core::diff(diff_left_sample, diff_right_sample);
        let initial_diff_lines = toolbox_core::diff_lines(diff_left_sample, diff_right_sample);
        let diff_out = cx.new(|cx| TextareaState::new(w, cx).default_value(initial_diff));

        // Pipeline (Mini CyberChef)
        let sample_pipe_in = toolbox_core::encode(
            &toolbox_core::encode(r#"{"tool":"Dev Toolbox","steps":3}"#, "Base64 编码", "")
                .unwrap_or_default(),
            "URL 编码",
            "",
        )
        .unwrap_or_default();
        let pipe_recipe = vec![
            RecipeStep::UrlDecode,
            RecipeStep::Base64Decode,
            RecipeStep::JsonFormat,
        ];
        let pipe_run = toolbox_core::run_pipeline(&sample_pipe_in, &pipe_recipe);
        let pipe_in = cx.new(|cx| TextareaState::new(w, cx).default_value(sample_pipe_in));

        // JWT
        let jwt_token = cx.new(|cx| TextareaState::new(w, cx).default_value(JWT_SAMPLE));
        let jwt_secret = cx.new(|cx| {
            InputState::new(w, cx)
                .masked(true)
                .placeholder(language.text("可选：输入 Secret 验证 HS256 / HS384 / HS512 签名"))
        });
        let jwt_res = toolbox_core::inspect_jwt(JWT_SAMPLE, "").map_err(|e| e.to_string());

        // Generator
        let gen_opts = GenOptions {
            kind: GenKind::UuidV4,
            count: 5,
            length: 32,
            uppercase: false,
            no_hyphens: false,
        };
        let gen_out = cx.new(|cx| {
            TextareaState::new(w, cx).default_value(toolbox_core::generate_batch(gen_opts))
        });

        // Timestamp
        let now = toolbox_core::now_summary();
        let ts_sample = format!("{}\n{}", now.sec, now.local_str);
        let ts_converted =
            toolbox_core::convert_timestamps_localized(&ts_sample, language).unwrap_or_default();
        let ts_in = cx.new(|cx| TextareaState::new(w, cx).default_value(ts_sample));
        let ts_out = cx.new(|cx| TextareaState::new(w, cx).default_value(ts_converted));

        // Cron
        let cron_sample = "0 */5 * * * *";
        let cron_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(
                    language.text("5 位（分 时 日 月 周）或 6/7 位（秒 分 时 日 月 周 [年]）"),
                )
                .default_value(cron_sample)
        });
        let cron_res = toolbox_core::explain_cron_localized(cron_sample, 10, language)
            .map_err(|e| e.to_string());

        // Radix & Color converter
        let radix_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(language.text("输入整数，如 255、0xFF、1010"))
                .default_value("2026")
        });
        let radix_res = toolbox_core::convert_radix("2026", 10).map_err(|e| e.to_string());
        let color_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder(language.text("#28745A、rgb(40, 116, 90) 或 hsl(159, 49%, 31%)"))
                .default_value("#28745A")
        });
        let color_res = toolbox_core::convert_color("#28745A").map_err(|e| e.to_string());

        // QR Code
        let qr_in = cx.new(|cx| TextareaState::new(w, cx).default_value(QR_SAMPLE));
        let initial_qr_png = toolbox_core::generate_qr_png(
            QR_SAMPLE,
            &QrOptions {
                size: 512,
                ecc: QrErrorLevel::H,
                margin: 4,
                logo_bytes: None,
            },
        )
        .ok();
        let initial_qr_preview = initial_qr_png
            .as_ref()
            .map(|b| std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, b.clone())));

        // Image Tool
        let img_b64 =
            cx.new(|cx| {
                TextareaState::new(w, cx).placeholder(language.text(
                    "选择本地图片后自动生成 Data URL，也可粘贴 Base64 点击「从 Base64 解码」",
                ))
            });

        // Writing tools
        let notepad_doc = initial_notepad_doc(storage_dir.as_deref());
        let notepad_initial = notepad_doc
            .active_tab()
            .map(|t| t.text.clone())
            .unwrap_or_default();
        let notepad_lines = prefs.notepad_line_numbers;
        let notepad_editor = cx.new(|cx| {
            EditorState::new(w, cx)
                .line_number(notepad_lines)
                .soft_wrap(true)
                .placeholder(language.text("随时记录想法、代码片段或临时草稿，内容自动保存在本机…"))
                .default_value(notepad_initial)
        });
        let notepad_rename = cx.new(|cx| {
            InputState::new(w, cx).placeholder(language.text("输入新标签名，按回车确认"))
        });

        let md_initial = initial_markdown_text(storage_dir.as_deref(), language);
        let md_blocks = toolbox_core::parse_markdown(&md_initial);
        let md_editor = cx.new(|cx| {
            TextareaState::new(w, cx)
                .placeholder(language.text("输入 Markdown 内容…"))
                .default_value(md_initial)
        });

        let todo_doc = initial_todo_doc(storage_dir.as_deref());
        let todo_composer = cx.new(|cx| {
            InputState::new(w, cx).placeholder(language.text("输入待办事项，按回车快速添加…"))
        });
        let todo_edit =
            cx.new(|cx| InputState::new(w, cx).placeholder(language.text("修改待办内容…")));

        let subs = vec![
            cx.subscribe_in(&json_in, w, |this, _, event: &InputEvent, w, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_json(w, cx);
                }
            }),
            cx.subscribe_in(&encode_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_encode(cx);
                }
            }),
            cx.subscribe_in(&encode_param, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_encode(cx);
                }
            }),
            cx.subscribe_in(&pipe_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_pipeline(cx);
                }
            }),
            cx.subscribe_in(&jwt_token, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_jwt(cx);
                }
            }),
            cx.subscribe_in(&jwt_secret, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_jwt(cx);
                }
            }),
            cx.subscribe_in(&ts_in, w, |this, _, event: &InputEvent, w, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_timestamp(w, cx);
                }
            }),
            cx.subscribe_in(&cron_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_cron(cx);
                }
            }),
            cx.subscribe_in(&radix_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_radix(cx);
                }
            }),
            cx.subscribe_in(&color_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_color(cx);
                }
            }),
            cx.subscribe_in(&qr_in, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_qr(cx);
                }
            }),
            cx.subscribe_in(&notepad_editor, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_notepad_from_editor(cx);
                }
            }),
            cx.subscribe_in(&notepad_rename, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.notepad_commit_rename(cx);
                }
            }),
            cx.subscribe_in(&md_editor, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_markdown(cx);
                }
            }),
            cx.subscribe_in(&todo_composer, w, |this, _, event: &InputEvent, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.todo_add_from_input(w, cx);
                }
            }),
            cx.subscribe_in(&todo_edit, w, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.todo_commit_edit(cx);
                }
            }),
        ];

        let json = JsonState {
            parsed: initial_parsed,
            ..Default::default()
        };

        Self {
            app_icon: std::sync::Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../resources/dev-toolbox-icon.png").to_vec(),
            )),
            storage_dir,
            prefs,
            page: Page::Json,
            nav_scroll: ScrollHandle::new(),
            json_in,
            json_out,
            encode_in,
            encode_out,
            encode_param,
            encode_group: 0,
            encode_op: "Base64 编码",
            encode_job_id: 0,
            regex_in,
            regex_out,
            regex_pattern,
            diff_left,
            diff_right,
            diff_out,
            diff_lines: initial_diff_lines,
            diff_scroll: ScrollHandle::new(),
            json,
            pipeline: PipelineState {
                input: pipe_in,
                recipe: pipe_recipe,
                run: pipe_run,
                scroll: ScrollHandle::new(),
            },
            jwt: JwtState {
                token: jwt_token,
                secret: jwt_secret,
                result: jwt_res,
                scroll: ScrollHandle::new(),
            },
            generator: GeneratorState {
                kind: gen_opts.kind,
                count: gen_opts.count,
                length: gen_opts.length,
                uppercase: gen_opts.uppercase,
                no_hyphens: gen_opts.no_hyphens,
                list_mode: true,
                output: gen_out,
                scroll: ScrollHandle::new(),
            },
            timestamp: TimestampState {
                now,
                input: ts_in,
                output: ts_out,
            },
            cron: CronState {
                input: cron_in,
                result: cron_res,
                scroll: ScrollHandle::new(),
            },
            convert: ConvertState {
                radix_input: radix_in,
                from_base: 10,
                radix_result: radix_res,
                color_input: color_in,
                color_result: color_res,
            },
            qr: QrState {
                input: qr_in,
                size: 512,
                ecc: QrErrorLevel::H,
                margin: 4,
                logo_name: None,
                logo_bytes: None,
                png_bytes: initial_qr_png,
                preview: initial_qr_preview,
                error: None,
            },
            image_tool: ImageToolState {
                source_name: None,
                source_bytes: None,
                format: ImageOutputFormat::WebP,
                jpeg_quality: 80,
                max_width: None,
                result: None,
                preview: None,
                base64_input: img_b64,
                error: None,
                job_id: 0,
            },
            notepad: NotepadState {
                doc: notepad_doc,
                editor: notepad_editor,
                rename_input: notepad_rename,
                renaming: false,
                suppress_sync: false,
            },
            markdown: MarkdownState {
                editor: md_editor,
                blocks: md_blocks,
                preview_only: false,
                scroll: ScrollHandle::new(),
            },
            todo: TodoState {
                doc: todo_doc,
                filter: TodoFilter::All,
                composer: todo_composer,
                edit_input: todo_edit,
                editing_id: None,
                scroll: ScrollHandle::new(),
            },
            file_picker: None,
            _subs: subs,
            status: "就绪 · 15 项本地工具，所有处理均在本机完成".into(),
            error: false,
            busy: false,
        }
    }

    pub(crate) fn palette(&self) -> Palette {
        if self.prefs.dark_mode {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    pub(crate) fn save_prefs(&self) {
        self.persist_file("prefs.json", &self.prefs.to_json());
    }

    pub(crate) fn tr(&self, source: impl AsRef<str>) -> String {
        self.prefs.language.text(source.as_ref())
    }

    pub(crate) fn set_language(
        &mut self,
        language: Language,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.prefs.language = language;
        self.save_prefs();
        gpui_kit::component::set_locale(language.code());
        Theme::update(cx, |theme| {
            theme.font_family = language.font_family().into()
        });
        w.set_window_title(&self.tr("Dev Toolbox · 开发工具箱"));
        macro_rules! placeholder {
            ($field:expr, $source:literal) => {
                $field.update(cx, |state, cx| {
                    state.set_placeholder(language.text($source), w, cx)
                });
            };
        }
        placeholder!(self.encode_out, "输入变化后实时输出结果");
        placeholder!(
            self.encode_param,
            "HMAC 密钥 或 AES-128 Key|IV（各 16 字节）"
        );
        placeholder!(self.regex_out, "运行正则提取后结果显示在这里");
        placeholder!(self.regex_pattern, "正则表达式，例如 \\d+");
        placeholder!(
            self.jwt.secret,
            "可选：输入 Secret 验证 HS256 / HS384 / HS512 签名"
        );
        placeholder!(
            self.cron.input,
            "5 位（分 时 日 月 周）或 6/7 位（秒 分 时 日 月 周 [年]）"
        );
        placeholder!(self.convert.radix_input, "输入整数，如 255、0xFF、1010");
        placeholder!(
            self.convert.color_input,
            "#28745A、rgb(40, 116, 90) 或 hsl(159, 49%, 31%)"
        );
        placeholder!(
            self.image_tool.base64_input,
            "选择本地图片后自动生成 Data URL，也可粘贴 Base64 点击「从 Base64 解码」"
        );
        placeholder!(
            self.notepad.editor,
            "随时记录想法、代码片段或临时草稿，内容自动保存在本机…"
        );
        placeholder!(self.notepad.rename_input, "输入新标签名，按回车确认");
        placeholder!(self.markdown.editor, "输入 Markdown 内容…");
        placeholder!(self.todo.composer, "输入待办事项，按回车快速添加…");
        placeholder!(self.todo.edit_input, "修改待办内容…");
        self.sync_cron(cx);
        self.sync_timestamp(w, cx);
        self.status = "语言已切换".into();
        self.error = false;
        cx.notify();
    }

    pub(crate) fn toggle_theme(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.prefs.dark_mode = !self.prefs.dark_mode;
        apply_gpui_theme(self.prefs.dark_mode, Some(w), cx);
        Theme::update(cx, |theme| {
            theme.font_family = self.prefs.language.font_family().into()
        });
        self.save_prefs();
        self.error = false;
        self.status = if self.prefs.dark_mode {
            "已切换为暗黑模式".into()
        } else {
            "已切换为浅色模式".into()
        };
        cx.notify();
    }

    pub(crate) fn copy_text(&mut self, text: &str, label: &str, cx: &mut Context<Self>) {
        if text.is_empty() {
            self.status = "没有可复制的结果".into();
        } else {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            self.error = false;
            self.status = format!("已复制{label}");
        }
        cx.notify();
    }

    pub(crate) fn sync_encode(&mut self, cx: &mut Context<Self>) {
        let input = self.encode_in.read(cx).value().to_string();
        if input.len() > 2_000_000 {
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            cx.notify();
            return;
        }
        let action = self.encode_op;
        let param = self.encode_param.read(cx).value().to_string();
        self.encode_job_id = self.encode_job_id.wrapping_add(1);
        let job_id = self.encode_job_id;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { toolbox_core::encode(&input, action, &param) })
                .await;
            let _ = this.update_in(cx, move |this, w, cx| {
                if this.encode_job_id != job_id {
                    return;
                }
                match result {
                    Ok(text) => {
                        if this.page == Page::Encode {
                            this.error = false;
                            this.status = format!(
                                "{action} · {} 字符 · {} 行",
                                text.chars().count(),
                                text.lines().count()
                            );
                        }
                        this.encode_out.update(cx, |s, cx| s.set_value(text, w, cx));
                    }
                    Err(e) => {
                        if this.page == Page::Encode {
                            this.error = true;
                            this.status = format!("{action} 失败：{e}");
                        }
                        this.encode_out.update(cx, |s, cx| s.set_value("", w, cx));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn select_encode_op(&mut self, action: &'static str, cx: &mut Context<Self>) {
        self.encode_op = action;
        self.sync_encode(cx);
        cx.notify();
    }

    pub(crate) fn pick_file_to_hash(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.file_picker.is_some() || self.busy {
            return;
        }
        let response = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.file_picker = Some(cx.spawn_in(w, async move |view, cx| {
            let result = response.await;
            let _ = view.update_in(cx, move |this, _, cx| {
                this.file_picker = None;
                if let Ok(Ok(Some(paths))) = result {
                    if let Some(path) = paths.into_iter().next() {
                        this.busy = true;
                        this.error = false;
                        this.status = "正在计算文件哈希…".into();
                        cx.notify();
                        cx.spawn(async move |view2, cx| {
                            let res = cx
                                .background_executor()
                                .spawn(async move { toolbox_core::hash_file(&path) })
                                .await;
                            let _ = view2.update_in(cx, |this, w, cx| {
                                this.busy = false;
                                this.apply_text_result(&this.encode_out.clone(), res, w, cx);
                            });
                        })
                        .detach();
                    }
                }
            });
        }));
    }

    pub(crate) fn run_regex(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let input = self.regex_in.read(cx).value().to_string();
        let pattern = self.regex_pattern.read(cx).value().to_string();
        if input.len() > 2_000_000 {
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            cx.notify();
            return;
        }
        self.busy = true;
        self.error = false;
        self.status = "正在匹配…".into();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { toolbox_core::extract(&input, &pattern) })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                this.apply_text_result(&this.regex_out.clone(), res, w, cx);
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn run_diff(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let left = self.diff_left.read(cx).value().to_string();
        let right = self.diff_right.read(cx).value().to_string();
        if left.len() > 2_000_000 || right.len() > 2_000_000 {
            self.error = true;
            self.status = "文本不能超过 2 MB".into();
            cx.notify();
            return;
        }
        self.busy = true;
        self.error = false;
        self.status = "正在对比…".into();
        cx.spawn(async move |this, cx| {
            let (raw, lines) = cx
                .background_executor()
                .spawn(async move {
                    let raw = toolbox_core::diff(&left, &right);
                    let lines = toolbox_core::diff_lines(&left, &right);
                    (raw, lines)
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                let added = lines
                    .iter()
                    .filter(|l| l.kind == DiffLineKind::Added)
                    .count();
                let removed = lines
                    .iter()
                    .filter(|l| l.kind == DiffLineKind::Removed)
                    .count();
                this.diff_lines = lines;
                this.diff_out.update(cx, |s, cx| s.set_value(raw, w, cx));
                this.error = false;
                this.status = if added == 0 && removed == 0 {
                    "两段文本完全一致".into()
                } else {
                    format!("对比完成 · +{added} 行 · -{removed} 行")
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn apply_text_result(
        &mut self,
        target: &Entity<TextareaState>,
        result: anyhow::Result<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(text) => {
                self.error = false;
                self.status = format!(
                    "处理完成 · {} 字符 · {} 行",
                    text.chars().count(),
                    text.lines().count()
                );
                target.update(cx, |s, cx| s.set_value(text, w, cx));
            }
            Err(e) => {
                self.error = true;
                self.status = format!("处理失败：{e}");
                target.update(cx, |s, cx| s.set_value("", w, cx));
            }
        }
        cx.notify();
    }

    pub(crate) fn editor(
        &self,
        title: &str,
        state: &Entity<TextareaState>,
        cx: &App,
    ) -> impl IntoElement {
        let p = self.palette();
        let stats = text_stats(&state.read(cx).value());
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_1p5()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.ink))
                            .child(self.tr(title.to_string())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr(stats)),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .overflow_hidden()
                    .child(Textarea::new(state).h_full().bordered(false)),
            )
    }

    fn render_encode_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let active_group = self.encode_group.min(ENCODE_GROUPS.len() - 1);
        let (_, ops) = ENCODE_GROUPS[active_group];

        let mut group_row = h_flex().gap_1p5().items_center().flex_wrap();
        for (g_idx, (g_name, g_ops)) in ENCODE_GROUPS.iter().enumerate() {
            let first_op = g_ops[0];
            let btn = Button::new(("encode-group", g_idx))
                .small()
                .compact()
                .label(self.tr(*g_name));
            let btn = if g_idx == active_group {
                btn.primary()
            } else {
                btn.outline()
            };
            group_row = group_row.child(btn.on_click(cx.listener(move |this, _, _, cx| {
                this.encode_group = g_idx;
                if !ENCODE_GROUPS[g_idx].1.contains(&this.encode_op) {
                    this.select_encode_op(first_op, cx);
                } else {
                    cx.notify();
                }
            })));
        }

        let top_bar = h_flex()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_2()
            .child(group_row)
            .child(
                Button::new("encode-file-hash")
                    .small()
                    .compact()
                    .outline()
                    .icon(Icon::new(assets::IconName::Hash).size(px(13.)))
                    .label(self.tr("文件哈希"))
                    .tooltip(self.tr("选择任意本地文件计算 SHA-256 / SHA-1 / MD5 / CRC32"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, w, cx| this.pick_file_to_hash(w, cx))),
            );

        let mut op_bar = h_flex().flex_wrap().gap_1();
        for (i, &label) in ops.iter().enumerate() {
            let btn = Button::new(("operation", i))
                .small()
                .compact()
                .label(self.tr(label))
                .disabled(self.busy);
            let btn = if self.encode_op == label {
                btn.primary()
            } else {
                btn.ghost()
            };
            op_bar = op_bar.child(
                btn.on_click(cx.listener(move |this, _, _, cx| this.select_encode_op(label, cx))),
            );
        }

        let mut root = v_flex().flex_1().min_h_0().gap_2p5().child(top_bar).child(
            div()
                .px_2p5()
                .py_1p5()
                .rounded_lg()
                .bg(rgb(p.panel_bar))
                .border_1()
                .border_color(rgb(p.line))
                .child(op_bar),
        );

        if encode_needs_secret(self.encode_op) {
            root = root.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr("密钥参数：")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.encode_param).mask_toggle()),
                    ),
            );
        }

        let out_title = format!("处理结果 · {}（实时更新）", self.tr(self.encode_op));
        root.child(
            h_flex()
                .flex_1()
                .min_h_0()
                .gap_3()
                .child(self.editor("输入内容（支持逐行批量）", &self.encode_in, cx))
                .child(self.editor(&out_title, &self.encode_out, cx)),
        )
        .child(
            h_flex()
                .justify_between()
                .gap_2()
                .child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("clear")
                                .small()
                                .compact()
                                .label(self.tr("清空"))
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.encode_in.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.encode_out.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.status = "已清空".into();
                                    this.error = false;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("back")
                                .small()
                                .compact()
                                .label(self.tr("结果用作输入"))
                                .on_click(cx.listener(|this, _, w, cx| {
                                    let v = this.encode_out.read(cx).value();
                                    this.encode_in.update(cx, |s, cx| s.set_value(v, w, cx));
                                    this.sync_encode(cx);
                                })),
                        ),
                )
                .child(
                    Button::new("copy")
                        .small()
                        .compact()
                        .label(self.tr("复制"))
                        .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                        .primary()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let text = this.encode_out.read(cx).value().to_string();
                            this.copy_text(&text, "结果", cx);
                        })),
                ),
        )
        .into_any_element()
    }

    fn render_regex_page(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.regex_pattern)),
                    )
                    .child(
                        Button::new(("operation", 0usize))
                            .primary()
                            .icon(Icon::new(assets::IconName::Play).size(px(13.)))
                            .label(self.tr("提取匹配"))
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, _, cx| this.run_regex(cx))),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(self.editor("输入内容", &self.regex_in, cx))
                    .child(self.editor("匹配结果", &self.regex_out, cx)),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("clear")
                                    .small()
                                    .compact()
                                    .label(self.tr("清空"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.regex_in.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.regex_out.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.status = "已清空".into();
                                        this.error = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("back")
                                    .small()
                                    .compact()
                                    .label(self.tr("结果用作输入"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        let v = this.regex_out.read(cx).value();
                                        this.regex_in.update(cx, |s, cx| s.set_value(v, w, cx));
                                    })),
                            ),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制"))
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.regex_out.read(cx).value().to_string();
                                this.copy_text(&text, "匹配结果", cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn render_diff_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let added = self
            .diff_lines
            .iter()
            .filter(|l| l.kind == DiffLineKind::Added)
            .count();
        let removed = self
            .diff_lines
            .iter()
            .filter(|l| l.kind == DiffLineKind::Removed)
            .count();

        let center_actions = v_flex()
            .justify_center()
            .items_center()
            .gap_2()
            .pt_5()
            .child(
                Button::new(("operation", 0usize))
                    .small()
                    .compact()
                    .primary()
                    .label(self.tr("对比"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| this.run_diff(cx))),
            )
            .child(
                Button::new("diff-swap")
                    .small()
                    .compact()
                    .outline()
                    .icon(Icon::new(assets::IconName::ArrowLeftRight).size(px(12.)))
                    .label(self.tr("交换"))
                    .on_click(cx.listener(|this, _, w, cx| {
                        let left = this.diff_left.read(cx).value();
                        let right = this.diff_right.read(cx).value();
                        this.diff_left.update(cx, |s, cx| s.set_value(right, w, cx));
                        this.diff_right.update(cx, |s, cx| s.set_value(left, w, cx));
                        this.run_diff(cx);
                    })),
            );

        let mut diff_rows = v_flex()
            .id("diff-lines-scroll")
            .flex_1()
            .min_h_0()
            .py_1p5()
            .font_family("Consolas")
            .text_xs()
            .overflow_y_scroll()
            .track_scroll(&self.diff_scroll)
            .vertical_scrollbar(&self.diff_scroll);

        if self.diff_lines.is_empty() {
            diff_rows = diff_rows.child(
                div()
                    .px_3()
                    .py_2()
                    .text_color(rgb(p.muted))
                    .child(self.tr("两段文本完全一致，或点击「对比」查看差异。")),
            );
        } else {
            for line in &self.diff_lines {
                let (bg, fg) = match line.kind {
                    DiffLineKind::Added => (p.diff_add_bg, p.diff_add_fg),
                    DiffLineKind::Removed => (p.diff_del_bg, p.diff_del_fg),
                    DiffLineKind::Header => (p.diff_hdr_bg, p.diff_hdr_fg),
                    DiffLineKind::Context => (p.surface, p.ink),
                };
                let mut row = div()
                    .px_3()
                    .py_0p5()
                    .bg(rgb(bg))
                    .text_color(rgb(fg))
                    .child(line.text.clone());
                if line.kind == DiffLineKind::Header {
                    row = row.font_weight(FontWeight::BOLD);
                }
                diff_rows = diff_rows.child(row);
            }
        }

        let summary = if added == 0 && removed == 0 {
            "完全一致".into()
        } else {
            format!("+{added} / -{removed}")
        };

        let bottom_panel = v_flex()
            .flex_1()
            .min_h_0()
            .rounded_xl()
            .border_1()
            .border_color(rgb(p.line))
            .bg(rgb(p.surface))
            .overflow_hidden()
            .child(
                h_flex()
                    .px_3()
                    .py_1p5()
                    .justify_between()
                    .items_center()
                    .bg(rgb(p.panel_bar))
                    .border_b_1()
                    .border_color(rgb(p.line))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(rgb(p.ink))
                                    .child(self.tr("Unified Diff 差异结果")),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(p.green_soft))
                                    .text_xs()
                                    .text_color(rgb(p.green))
                                    .child(self.tr(summary)),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new("clear")
                                    .small()
                                    .compact()
                                    .ghost()
                                    .label(self.tr("清空"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.diff_left.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.diff_right.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.diff_out.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.diff_lines.clear();
                                        this.status = "已清空".into();
                                        this.error = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("copy")
                                    .small()
                                    .compact()
                                    .primary()
                                    .icon(Icon::new(assets::IconName::Copy).size(px(12.)))
                                    .label(self.tr("复制"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let text = this.diff_out.read(cx).value().to_string();
                                        this.copy_text(&text, "差异结果", cx);
                                    })),
                            ),
                    ),
            )
            .child(diff_rows);

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_2p5()
                    .child(self.editor("原始文本", &self.diff_left, cx))
                    .child(center_actions)
                    .child(self.editor("修改后文本", &self.diff_right, cx)),
            )
            .child(bottom_panel)
            .into_any_element()
    }
}

impl Render for Toolbox {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let page = self.page;
        let (_, title, subtitle) = page.meta();

        let mut nav_list = v_flex()
            .id("nav-scroll")
            .flex_1()
            .min_h_0()
            .gap_0p5()
            .overflow_y_scroll()
            .track_scroll(&self.nav_scroll)
            .vertical_scrollbar(&self.nav_scroll);

        for (g_idx, (group_name, items)) in NAV_GROUPS.iter().enumerate() {
            nav_list = nav_list.child(
                div()
                    .mt(px(if g_idx == 0 { 0. } else { 8. }))
                    .mb_0p5()
                    .px_2()
                    .text_size(px(11.))
                    .text_color(rgb(p.muted))
                    .child(self.tr(*group_name)),
            );
            for &item in *items {
                let (icon, label, _) = item.meta();
                let active = item == page;
                nav_list = nav_list.child(
                    h_flex()
                        .id(("nav", item as usize))
                        .px_2()
                        .h(px(29.))
                        .flex_shrink_0()
                        .gap_2()
                        .text_sm()
                        .whitespace_nowrap()
                        .rounded_lg()
                        .cursor_pointer()
                        .bg(rgb(if active { p.nav_active_bg } else { p.sidebar }))
                        .text_color(rgb(if active { p.green } else { p.nav_muted }))
                        .hover(move |s| s.bg(rgb(p.hover)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.page = item;
                            this.error = false;
                            this.status = "就绪".into();
                            cx.notify();
                        }))
                        .child(Icon::new(icon).size(px(15.)).flex_shrink_0())
                        .child(div().min_w_0().truncate().child(self.tr(label))),
                );
            }
        }

        let theme_icon = if self.prefs.dark_mode {
            assets::IconName::Sun
        } else {
            assets::IconName::Moon
        };
        let theme_label = if self.prefs.dark_mode {
            "浅色模式"
        } else {
            "暗黑模式"
        };

        let mut languages = h_flex().gap_1().items_center();
        for (id, language) in [
            ("language-zh", Language::Chinese),
            ("language-en", Language::English),
            ("language-ja", Language::Japanese),
        ] {
            let button = Button::new(id)
                .small()
                .compact()
                .label(language.name())
                .tooltip(self.tr("界面语言"));
            let button = if self.prefs.language == language {
                button.primary()
            } else {
                button.ghost()
            };
            languages = languages.child(button.on_click(cx.listener(move |this, _, w, cx| {
                this.set_language(language, w, cx);
            })));
        }

        let nav = v_flex()
            .w(px(192.))
            .flex_shrink_0()
            .h_full()
            .p_3()
            .gap_2()
            .bg(rgb(p.sidebar))
            .border_r_1()
            .border_color(rgb(p.line))
            .child(
                h_flex()
                    .gap_2()
                    .mb_1()
                    .child(img(self.app_icon.clone()).size(px(28.)).flex_shrink_0())
                    .child(
                        v_flex()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .child("Dev Toolbox"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .child(self.tr("开发者的随手工具箱")),
                            ),
                    ),
            )
            .child(nav_list)
            .child(
                v_flex()
                    .pt_2()
                    .gap_1p5()
                    .border_t_1()
                    .border_color(rgb(p.line))
                    .child(languages)
                    .child(
                        Button::new("theme-toggle")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(theme_icon).size(px(14.)))
                            .label(self.tr(theme_label))
                            .on_click(cx.listener(|this, _, w, cx| this.toggle_theme(w, cx))),
                    )
                    .child(
                        div()
                            .px_1()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child("DEV TOOLBOX / 0.4.0"),
                    ),
            );

        let page_content: AnyElement = match page {
            Page::Json => self.render_json_page(cx),
            Page::Pipeline => self.render_pipeline_page(cx),
            Page::Diff => self.render_diff_page(cx),
            Page::Encode => self.render_encode_page(cx),
            Page::Jwt => self.render_jwt_page(cx),
            Page::Generator => self.render_generator_page(cx),
            Page::Timestamp => self.render_timestamp_page(cx),
            Page::Regex => self.render_regex_page(cx),
            Page::Cron => self.render_cron_page(cx),
            Page::Convert => self.render_convert_page(cx),
            Page::QrCode => self.render_qr_page(cx),
            Page::ImageTool => self.render_image_page(cx),
            Page::Notepad => self.render_notepad_page(cx),
            Page::Markdown => self.render_markdown_page(cx),
            Page::Todo => self.render_todo_page(cx),
        };

        let body = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .px_5()
            .py_3()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_3()
                    .child(
                        h_flex()
                            .gap_2p5()
                            .items_baseline()
                            .min_w_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .whitespace_nowrap()
                                    .child(self.tr(title)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(p.muted))
                                    .truncate()
                                    .child(self.tr(subtitle)),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .px_2p5()
                            .py_0p5()
                            .rounded_full()
                            .bg(rgb(p.green_soft))
                            .text_xs()
                            .text_color(rgb(p.green))
                            .child(self.tr("● 本地处理")),
                    ),
            )
            .child(page_content);

        h_flex()
            .size_full()
            .text_color(rgb(p.ink))
            .bg(rgb(p.bg))
            .on_action(cx.listener(|this, _: &Run, w, cx| match this.page {
                Page::Json => this.sync_json(w, cx),
                Page::Pipeline => this.sync_pipeline(cx),
                Page::Diff => this.run_diff(cx),
                Page::Encode => this.sync_encode(cx),
                Page::Jwt => this.sync_jwt(cx),
                Page::Generator => this.regenerate_ids(w, cx),
                Page::Timestamp => this.sync_timestamp(w, cx),
                Page::Regex => this.run_regex(cx),
                Page::Cron => this.sync_cron(cx),
                Page::Convert => {
                    this.sync_radix(cx);
                    this.sync_color(cx);
                }
                Page::QrCode => this.sync_qr(cx),
                Page::ImageTool => this.reprocess_image(w, cx),
                Page::Notepad => this.sync_notepad_from_editor(cx),
                Page::Markdown => this.sync_markdown(cx),
                Page::Todo => this.todo_add_from_input(w, cx),
            }))
            .on_action(|_: &Quit, _, cx| cx.quit())
            .child(nav)
            .child(
                v_flex().flex_1().h_full().min_w_0().child(body).child(
                    h_flex()
                        .h_7()
                        .px_5()
                        .items_center()
                        .justify_between()
                        .border_t_1()
                        .border_color(rgb(p.line))
                        .text_xs()
                        .text_color(rgb(if self.error { p.danger } else { p.muted }))
                        .child(self.tr(self.status.clone()))
                        .child(self.tr("Ctrl + Enter 运行  ·  Ctrl + Q 退出")),
                ),
            )
    }
}

fn main() {
    gpui_kit::application().with_assets(AppAssets).run(|cx| {
        gpui_kit::init(cx);
        let storage_dir = toolbox_core::app_data_dir();
        let prefs = Toolbox::load_file(storage_dir.as_deref(), "prefs.json")
            .map(|s| AppPrefs::from_json(&s))
            .unwrap_or_else(AppPrefs::default_prefs);
        apply_gpui_theme(prefs.dark_mode, None, cx);
        gpui_kit::component::set_locale(prefs.language.code());
        Theme::update(cx, |theme| {
            theme.font_family = prefs.language.font_family().into()
        });
        cx.bind_keys([
            KeyBinding::new("ctrl-enter", Run, None),
            KeyBinding::new("ctrl-q", Quit, None),
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let display = cx.primary_display();
        let work_area = display
            .as_ref()
            .map(|display| display.visible_bounds())
            .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1280.), px(800.))));
        let (initial_bounds, minimum_size) = window_layout::initial_window_layout(work_area);
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(initial_bounds)),
                window_min_size: Some(minimum_size),
                display_id: display.map(|display| display.id()),
                titlebar: Some(TitlebarOptions {
                    title: Some(prefs.language.text("Dev Toolbox · 开发工具箱").into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            move |w, cx| cx.new(|cx| Toolbox::new_with_storage(w, cx, storage_dir.clone())),
        )
        .detach_and_log_err(cx);
    });
}

#[cfg(all(test, feature = "headless-tests"))]
mod headless_tests;
