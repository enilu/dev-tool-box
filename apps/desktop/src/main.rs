#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
extern crate gpui_kit as gpui;

mod json_view;
mod tools_view;

use gpui_kit::{
    component::{
        button::*,
        input::{Input, InputEvent, InputState, Textarea, TextareaState},
        scroll::ScrollableElement,
        *,
    },
    prelude::*,
    *,
};
use std::collections::HashSet;
use toolbox_core::{
    CodeLang, ColorResult, CronResult, GenKind, GenOptions, ImageOutputFormat, ImageProcessResult,
    JsonValue, JwtInspectResult, NowSummary, PipelineRun, QrErrorLevel, QrOptions, RadixResult,
    RecipeStep,
};

pub(crate) const INK: u32 = 0x23342e;
pub(crate) const GREEN: u32 = 0x28745a;
pub(crate) const MUTED: u32 = 0x7b8983;
pub(crate) const LINE: u32 = 0xe2e9e3;
pub(crate) const JSON_KEY: u32 = 0x8c2d8f;
pub(crate) const JSON_NUM: u32 = 0xc94a38;
pub(crate) const MAX_TREE_LINES: usize = 1500;
pub(crate) const MAX_MEDIA_BYTES: usize = 20 * 1024 * 1024;
pub(crate) const JSON_SAMPLE: &str = r#"{"name":"Dev Toolbox","version":"0.3.0","native":true,"count":12,"author":null,"tools":["JSON","流水线","JWT","二维码","图片"],"meta":{"engine":"GPUI Kit","localOnly":true,"shortcuts":{"run":"Ctrl+Enter","quit":"Ctrl+Q"}}}"#;
pub(crate) const QR_SAMPLE: &str = "https://toolbox.microapp.store/";
pub(crate) const JWT_SAMPLE: &str = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkRldiBUb29sYm94IiwiaWF0IjoxNzAwMDAwMDAwLCJleHAiOjE5MDAwMDAwMDB9.yJ9xA-5vN-example-signature";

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
}

impl Page {
    #[cfg(all(test, feature = "headless-tests"))]
    pub(crate) const ALL: [Page; 12] = [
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
                "迷你 CyberChef：将多步编解码、解压与格式化串成菜谱，逐步预览中间结果",
            ),
            Page::Diff => (
                assets::IconName::GitCompare,
                "文本对比",
                "逐行查看两个版本的变化（Unified diff）",
            ),
            Page::Encode => (
                assets::IconName::ArrowLeftRight,
                "编码与哈希",
                "Base64 / URL / Hex / Unicode / HTML / Gzip / 哈希摘要 / AES 与本地文件校验",
            ),
            Page::Jwt => (
                assets::IconName::ShieldCheck,
                "JWT 解析",
                "本地拆解 Header / Payload、时间过期判断与 HS256/384/512 验签",
            ),
            Page::Generator => (
                assets::IconName::KeyRound,
                "UUID 与密钥",
                "批量生成 UUID v4/v7、NanoID、高熵随机 Hex/Base64 密钥与密码",
            ),
            Page::Timestamp => (
                assets::IconName::Clock,
                "时间戳",
                "Unix 秒/毫秒时间戳与本地/UTC/ISO 日期双向批量互转",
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
                "实时生成二维码、嵌入中心图片并保存 PNG 到本机",
            ),
            Page::ImageTool => (
                assets::IconName::Image,
                "图片工具",
                "本地 PNG/JPG/WebP 格式转换、缩放压缩与 Base64 Data URL 互转",
            ),
        }
    }
}

pub(crate) const NAV_GROUPS: [(&str, &[Page]); 4] = [
    ("数据格式", &[Page::Json, Page::Pipeline, Page::Diff]),
    ("编解码与安全", &[Page::Encode, Page::Jwt, Page::Generator]),
    (
        "开发常用",
        &[Page::Timestamp, Page::Regex, Page::Cron, Page::Convert],
    ),
    ("图像工具", &[Page::QrCode, Page::ImageTool]),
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
    pub(crate) output: Entity<TextareaState>,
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

pub(crate) struct Toolbox {
    pub(crate) app_icon: std::sync::Arc<Image>,
    pub(crate) page: Page,
    pub(crate) nav_scroll: ScrollHandle,
    // Classic text tools (JSON input/output, Encode, Regex, Diff)
    pub(crate) json_in: Entity<TextareaState>,
    pub(crate) json_out: Entity<TextareaState>,
    pub(crate) encode_in: Entity<TextareaState>,
    pub(crate) encode_out: Entity<TextareaState>,
    pub(crate) encode_param: Entity<InputState>,
    pub(crate) regex_in: Entity<TextareaState>,
    pub(crate) regex_out: Entity<TextareaState>,
    pub(crate) regex_pattern: Entity<InputState>,
    pub(crate) diff_left: Entity<TextareaState>,
    pub(crate) diff_right: Entity<TextareaState>,
    pub(crate) diff_out: Entity<TextareaState>,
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
    pub(crate) file_picker: Option<Task<()>>,
    pub(crate) _subs: Vec<Subscription>,
    pub(crate) status: String,
    pub(crate) error: bool,
    pub(crate) busy: bool,
}

impl Toolbox {
    pub(crate) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let json_in = cx.new(|cx| TextareaState::new(w, cx).default_value(JSON_SAMPLE));
        let initial_parsed = toolbox_core::parse_json(JSON_SAMPLE, true).ok();
        let initial_json_out = initial_parsed
            .as_ref()
            .and_then(|v| toolbox_core::json_format(v, false, false).ok())
            .unwrap_or_default();
        let json_out = cx.new(|cx| TextareaState::new(w, cx).default_value(initial_json_out));

        let encode_in = cx.new(|cx| TextareaState::new(w, cx).default_value("Hello, 开发者！"));
        let encode_out =
            cx.new(|cx| TextareaState::new(w, cx).placeholder("点击上方操作按钮查看结果"));
        let encode_param = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("参数：HMAC 密钥 或 AES-128 Key|IV（各 16 字节，仅对应操作需要）")
        });

        let regex_in = cx.new(|cx| {
            TextareaState::new(w, cx).default_value("联系 hello@example.com 或 dev@example.org")
        });
        let regex_out =
            cx.new(|cx| TextareaState::new(w, cx).placeholder("运行正则提取后结果显示在这里"));
        let regex_pattern = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("正则表达式，例如 \\d+")
                .default_value(r"[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}")
        });

        let diff_left =
            cx.new(|cx| TextareaState::new(w, cx).default_value("Hello, world!\nRust + GPUI\n"));
        let diff_right = cx.new(|cx| {
            TextareaState::new(w, cx)
                .default_value("Hello, developer!\nRust + GPUI\nEnjoy building.\n")
        });
        let diff_out =
            cx.new(|cx| TextareaState::new(w, cx).placeholder("点击「比较文本」查看差异"));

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
            InputState::new(w, cx).placeholder("可选：输入 Secret 验证 HS256 / HS384 / HS512 签名")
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
        let ts_converted = toolbox_core::convert_timestamps(&ts_sample).unwrap_or_default();
        let ts_in = cx.new(|cx| TextareaState::new(w, cx).default_value(ts_sample));
        let ts_out = cx.new(|cx| TextareaState::new(w, cx).default_value(ts_converted));

        // Cron
        let cron_sample = "0 */5 * * * *";
        let cron_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("5 位（分 时 日 月 周）或 6/7 位（秒 分 时 日 月 周 [年]）")
                .default_value(cron_sample)
        });
        let cron_res = toolbox_core::explain_cron(cron_sample, 10).map_err(|e| e.to_string());

        // Radix & Color converter
        let radix_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("输入整数，如 255、0xFF、1010")
                .default_value("2026")
        });
        let radix_res = toolbox_core::convert_radix("2026", 10).map_err(|e| e.to_string());
        let color_in = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("#28745A、rgb(40, 116, 90) 或 hsl(159, 49%, 31%)")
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
                logo_bytes: None,
            },
        )
        .ok();
        let initial_qr_preview = initial_qr_png
            .as_ref()
            .map(|b| std::sync::Arc::new(Image::from_bytes(ImageFormat::Png, b.clone())));

        // Image Tool
        let img_b64 = cx.new(|cx| {
            TextareaState::new(w, cx).placeholder(
                "选择本地图片后自动生成 Data URL，也可粘贴 Base64 点击「从 Base64 解码」",
            )
        });

        let subs = vec![
            cx.subscribe_in(&json_in, w, |this, _, event: &InputEvent, w, cx| {
                if matches!(event, InputEvent::Change) {
                    this.sync_json(w, cx);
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
            page: Page::Json,
            nav_scroll: ScrollHandle::new(),
            json_in,
            json_out,
            encode_in,
            encode_out,
            encode_param,
            regex_in,
            regex_out,
            regex_pattern,
            diff_left,
            diff_right,
            diff_out,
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
                output: gen_out,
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
            file_picker: None,
            _subs: subs,
            status: "就绪 · 12 项本地开发工具，所有处理均在本机完成".into(),
            error: false,
            busy: false,
        }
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

    pub(crate) fn run_encode_action(&mut self, action: &'static str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let input = self.encode_in.read(cx).value().to_string();
        if input.len() > 2_000_000 {
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            cx.notify();
            return;
        }
        let param = self.encode_param.read(cx).value().to_string();
        self.busy = true;
        self.error = false;
        self.status = "正在处理…".into();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { toolbox_core::encode(&input, action, &param) })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                this.apply_text_result(&this.encode_out.clone(), result, w, cx);
            });
        })
        .detach();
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
            let res = cx
                .background_executor()
                .spawn(async move { Ok(toolbox_core::diff(&left, &right)) })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                this.apply_text_result(&this.diff_out.clone(), res, w, cx);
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

    pub(crate) fn editor(&self, title: &str, state: &Entity<TextareaState>) -> impl IntoElement {
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(INK))
                            .child(title.to_string()),
                    )
                    .child(div().text_xs().text_color(rgb(MUTED)).child("UTF-8")),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(LINE))
                    .bg(rgb(0xffffff))
                    .overflow_hidden()
                    .child(Textarea::new(state).h_full()),
            )
    }

    fn render_encode_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let actions: &[&'static str] = &[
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
            "MD5",
            "SHA-1",
            "SHA-256",
            "SHA-512",
            "CRC32",
            "HMAC-SHA256",
            "AES 加密",
            "AES 解密",
        ];
        let mut toolbar = h_flex().flex_wrap().gap_1p5();
        for (i, &label) in actions.iter().enumerate() {
            toolbar = toolbar.child(
                Button::new(("operation", i))
                    .small()
                    .compact()
                    .label(label)
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, _, cx| this.run_encode_action(label, cx))),
            );
        }
        toolbar = toolbar.child(
            Button::new("encode-file-hash")
                .small()
                .compact()
                .outline()
                .icon(Icon::new(assets::IconName::Hash).size(px(14.)))
                .label("本地文件算哈希")
                .tooltip("选择任意本地文件计算 SHA-256 / SHA-1 / MD5 / CRC32")
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, w, cx| this.pick_file_to_hash(w, cx))),
        );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_4()
            .child(Input::new(&self.encode_param))
            .child(toolbar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .child(self.editor("输入内容（支持逐行批量）", &self.encode_in))
                    .child(self.editor("处理结果", &self.encode_out)),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Button::new("clear").label("清空").on_click(cx.listener(
                                |this, _, w, cx| {
                                    this.encode_in.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.encode_out.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.status = "已清空".into();
                                    this.error = false;
                                    cx.notify();
                                },
                            )))
                            .child(Button::new("back").label("结果用作输入").on_click(
                                cx.listener(|this, _, w, cx| {
                                    let v = this.encode_out.read(cx).value();
                                    this.encode_in.update(cx, |s, cx| s.set_value(v, w, cx));
                                }),
                            )),
                    )
                    .child(
                        Button::new("copy")
                            .label("复制结果")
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
            .gap_4()
            .child(Input::new(&self.regex_pattern))
            .child(
                h_flex().gap_2().child(
                    Button::new(("operation", 0usize))
                        .label("提取匹配")
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.run_regex(cx))),
                ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .child(self.editor("输入内容", &self.regex_in))
                    .child(self.editor("匹配结果", &self.regex_out)),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Button::new("clear").label("清空").on_click(cx.listener(
                                |this, _, w, cx| {
                                    this.regex_in.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.regex_out.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.status = "已清空".into();
                                    this.error = false;
                                    cx.notify();
                                },
                            )))
                            .child(Button::new("back").label("结果用作输入").on_click(
                                cx.listener(|this, _, w, cx| {
                                    let v = this.regex_out.read(cx).value();
                                    this.regex_in.update(cx, |s, cx| s.set_value(v, w, cx));
                                }),
                            )),
                    )
                    .child(
                        Button::new("copy")
                            .label("复制结果")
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
        v_flex()
            .flex_1()
            .min_h_0()
            .gap_4()
            .child(
                h_flex().gap_2().child(
                    Button::new(("operation", 0usize))
                        .label("比较文本")
                        .disabled(self.busy)
                        .on_click(cx.listener(|this, _, _, cx| this.run_diff(cx))),
                ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .child(self.editor("原始文本", &self.diff_left))
                    .child(self.editor("修改后文本", &self.diff_right))
                    .child(self.editor("差异 / Unified diff", &self.diff_out)),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Button::new("clear").label("清空").on_click(cx.listener(
                                |this, _, w, cx| {
                                    this.diff_left.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.diff_right.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.diff_out.update(cx, |s, cx| s.set_value("", w, cx));
                                    this.status = "已清空".into();
                                    this.error = false;
                                    cx.notify();
                                },
                            )))
                            .child(Button::new("back").label("结果用作输入").on_click(
                                cx.listener(|this, _, w, cx| {
                                    let v = this.diff_out.read(cx).value();
                                    this.diff_left.update(cx, |s, cx| s.set_value(v, w, cx));
                                }),
                            )),
                    )
                    .child(
                        Button::new("copy")
                            .label("复制结果")
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.diff_out.read(cx).value().to_string();
                                this.copy_text(&text, "差异结果", cx);
                            })),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Toolbox {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .mt(px(if g_idx == 0 { 0. } else { 10. }))
                    .mb_1()
                    .px_2()
                    .text_size(px(11.))
                    .text_color(rgb(MUTED))
                    .child(*group_name),
            );
            for &item in *items {
                let (icon, label, _) = item.meta();
                let active = item == page;
                nav_list = nav_list.child(
                    h_flex()
                        .id(("nav", item as usize))
                        .px_2()
                        .h(px(31.))
                        .flex_shrink_0()
                        .gap_2()
                        .text_sm()
                        .whitespace_nowrap()
                        .rounded_lg()
                        .cursor_pointer()
                        .bg(rgb(if active { 0xddebe1 } else { 0xf0f4ef }))
                        .text_color(rgb(if active { GREEN } else { 0x5c6b63 }))
                        .hover(|s| s.bg(rgb(0xe4ede3)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.page = item;
                            this.error = false;
                            this.status = "就绪".into();
                            cx.notify();
                        }))
                        .child(Icon::new(icon).size(px(16.)).flex_shrink_0())
                        .child(label),
                );
            }
        }

        let nav = v_flex()
            .w(px(196.))
            .flex_shrink_0()
            .h_full()
            .p_3()
            .gap_2()
            .bg(rgb(0xf0f4ef))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                h_flex()
                    .gap_2()
                    .mb_2()
                    .child(img(self.app_icon.clone()).size(px(30.)).flex_shrink_0())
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
                                    .text_color(rgb(MUTED))
                                    .child("开发者的随手工具箱"),
                            ),
                    ),
            )
            .child(nav_list)
            .child(
                div()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("DEV TOOLBOX / 0.3.0"),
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
        };

        let body = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .px_7()
            .py_5()
            .gap_4()
            .child(
                h_flex()
                    .justify_between()
                    .items_start()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(div().text_2xl().font_weight(FontWeight::BOLD).child(title))
                            .child(div().text_xs().text_color(rgb(MUTED)).child(subtitle)),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(0xe6efe4))
                            .text_xs()
                            .text_color(rgb(GREEN))
                            .child("●  本地处理"),
                    ),
            )
            .child(page_content);

        h_flex()
            .size_full()
            .text_color(rgb(INK))
            .bg(rgb(0xf9faf7))
            .on_action(cx.listener(|this, _: &Run, w, cx| match this.page {
                Page::Json => this.sync_json(w, cx),
                Page::Pipeline => this.sync_pipeline(cx),
                Page::Diff => this.run_diff(cx),
                Page::Encode => this.run_encode_action("Base64 编码", cx),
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
            }))
            .on_action(|_: &Quit, _, cx| cx.quit())
            .child(nav)
            .child(
                v_flex().flex_1().h_full().min_w_0().child(body).child(
                    h_flex()
                        .h_8()
                        .px_7()
                        .items_center()
                        .justify_between()
                        .border_t_1()
                        .border_color(rgb(LINE))
                        .text_xs()
                        .text_color(rgb(if self.error { 0xb74e42 } else { MUTED }))
                        .child(self.status.clone())
                        .child("Ctrl + Enter 运行  ·  Ctrl + Q 退出"),
                ),
            )
    }
}

fn main() {
    gpui_kit::application().with_assets(AppAssets).run(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Light, None, cx);
        Theme::update(cx, |t| {
            t.font_family = "Microsoft YaHei UI".into();
            t.font_size = px(14.);
            t.radius = px(8.);
            t.primary = rgb(GREEN).into();
            t.button_primary = rgb(GREEN).into();
            t.button_primary_foreground = rgb(0xffffff).into();
            t.border = rgb(LINE).into();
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
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(1320.), px(860.)), cx)),
                window_min_size: Some(size(px(1100.), px(700.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Dev Toolbox · 开发工具箱".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |w, cx| cx.new(|cx| Toolbox::new(w, cx)),
        )
        .detach_and_log_err(cx);
    });
}

#[cfg(all(test, feature = "headless-tests"))]
mod headless_tests;
