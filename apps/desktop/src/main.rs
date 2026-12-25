#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
extern crate gpui_kit as gpui;
use gpui_kit::{
    component::{
        button::*,
        input::{Input, InputState, Textarea, TextareaState},
        *,
    },
    prelude::*,
    *,
};
const INK: u32 = 0x23342e;
const GREEN: u32 = 0x28745a;
const MUTED: u32 = 0x7b8983;
const LINE: u32 = 0xe2e9e3;
const TOOLS: [(assets::IconName, &str, &str); 5] = [
    (
        assets::IconName::Braces,
        "JSON 工作台",
        "格式化、压缩与结构预览",
    ),
    (
        assets::IconName::ArrowLeftRight,
        "编码转换",
        "常用编码与逐行批量转换",
    ),
    (
        assets::IconName::Regex,
        "正则提取",
        "从文本中快速找到需要的内容",
    ),
    (
        assets::IconName::GitCompare,
        "文本对比",
        "逐行查看两个版本的变化",
    ),
    (assets::IconName::Database, "数据库", "本地 SQLite 只读查询"),
];
// Bundle only the menu SVGs alongside the standard component assets.
assets::icon_assets!(
    MenuIcons,
    [Braces, ArrowLeftRight, Regex, GitCompare, Database]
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
struct Toolbox {
    app_icon: std::sync::Arc<Image>,
    page: usize,
    source: Vec<Entity<TextareaState>>,
    secondary: Entity<TextareaState>,
    output: Vec<Entity<TextareaState>>,
    param: Vec<Entity<InputState>>,
    status: String,
    error: bool,
    busy: bool,
}
impl Toolbox {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let samples=["{\"name\":\"Dev Toolbox\",\"version\":\"0.2.0\",\"native\":true,\"tools\":[\"JSON\",\"编码\",\"正则\",\"Diff\"]}","Hello, 开发者！","联系 hello@example.com 或 dev@example.org","Hello, world!\nRust + GPUI\n","SELECT name, type FROM sqlite_master ORDER BY name;"];
        let source = samples
            .iter()
            .map(|v| cx.new(|cx| TextareaState::new(w, cx).default_value(*v)))
            .collect();
        let output = (0..5)
            .map(|i| {
                cx.new(|cx| {
                    TextareaState::new(w, cx)
                        .placeholder("运行工具后，结果将显示在这里")
                        .default_value(if i == 0 {
                            toolbox_core::json(samples[0], false).unwrap_or_default()
                        } else {
                            String::new()
                        })
                })
            })
            .collect();
        let param = [
            "AES-128：Key|IV（各 16 字节，仅 AES 操作需要）",
            "正则表达式，例如 \\d+",
            "SQLite 文件的完整路径",
        ]
        .iter()
        .map(|hint| cx.new(|cx| InputState::new(w, cx).placeholder(*hint)))
        .collect::<Vec<_>>();
        param[1].update(cx, |s, cx| {
            s.set_value(r"[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}", w, cx)
        });
        let secondary = cx.new(|cx| {
            TextareaState::new(w, cx)
                .default_value("Hello, developer!\nRust + GPUI\nEnjoy building.\n")
        });
        Self {
            app_icon: std::sync::Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../resources/dev-toolbox-icon.png").to_vec(),
            )),
            page: 0,
            source,
            output,
            param,
            secondary,
            status: "就绪 · 所有文本处理均在本机完成".into(),
            error: false,
            busy: false,
        }
    }
    fn perform(&mut self, action: &str, _w: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let input = self.source[self.page].read(cx).value().to_string();
        if input.len() > 2_000_000 {
            self.status = "输入不能超过 2 MB".into();
            self.error = true;
            cx.notify();
            return;
        }
        let page = self.page;
        let params = self
            .param
            .iter()
            .map(|p| p.read(cx).value().to_string())
            .collect::<Vec<_>>();
        let right = self.secondary.read(cx).value().to_string();
        if page == 3 && right.len() > 2_000_000 {
            self.status = "修改后文本不能超过 2 MB".into();
            self.error = true;
            cx.notify();
            return;
        }
        let action = action.to_string();
        self.busy = true;
        self.error = false;
        self.status = "正在处理…".into();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    match page {
                        0 => {
                            if action == "结构预览" {
                                toolbox_core::json_tree(&input)
                            } else {
                                toolbox_core::json(&input, action == "压缩")
                            }
                        }
                        1 => toolbox_core::encode(&input, &action, &params[0]),
                        2 => toolbox_core::extract(&input, &params[1]),
                        3 => Ok(toolbox_core::diff(&input, &right)),
                        4 => toolbox_core::query(&params[2], &input),
                        _ => unreachable!(),
                    }
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = false;
                this.apply(page, result, w, cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn apply(
        &mut self,
        page: usize,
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
                self.output[page].update(cx, |s, cx| s.set_value(text, w, cx));
            }
            Err(e) => {
                self.error = true;
                self.status = format!("处理失败：{e}");
                self.output[page].update(cx, |s, cx| s.set_value("", w, cx));
            }
        }
        cx.notify();
    }
    fn button(&self, id: usize, label: &'static str, cx: &mut Context<Self>) -> Button {
        Button::new(("operation", id))
            .label(label)
            .on_click(cx.listener(move |this, _, w, cx| this.perform(label, w, cx)))
    }
    fn editor(&self, title: &str, state: &Entity<TextareaState>) -> impl IntoElement {
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_3()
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
}
impl Render for Toolbox {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let mut nav = v_flex()
            .w(px(200.))
            .flex_shrink_0()
            .h_full()
            .p_3()
            .gap_1()
            .bg(rgb(0xf0f4ef))
            .border_r_1()
            .border_color(rgb(LINE))
            .child(
                h_flex()
                    .gap_2()
                    .mb_5()
                    .child(img(self.app_icon.clone()).size(px(32.)).flex_shrink_0())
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
            .child(
                div()
                    .mb_2()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("WORKSPACE / 工作空间"),
            );
        for (i, (icon, title, _)) in TOOLS.iter().enumerate() {
            nav = nav.child(
                h_flex()
                    .id(("nav", i))
                    .px_2()
                    .h(px(36.))
                    .flex_shrink_0()
                    .gap_2()
                    .text_sm()
                    .whitespace_nowrap()
                    .rounded_lg()
                    .cursor_pointer()
                    .bg(rgb(if i == page { 0xddebe1 } else { 0xf0f4ef }))
                    .text_color(rgb(if i == page { GREEN } else { 0x64736a }))
                    .hover(|s| s.bg(rgb(0xe4ede3)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = i;
                        this.error = false;
                        this.status = "就绪".into();
                        cx.notify();
                    }))
                    .child(Icon::new(*icon).size(px(18.)).flex_shrink_0())
                    .child(*title),
            );
        }
        nav = nav
            .child(div().flex_1())
            .child(
                v_flex()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(0xe5ede2))
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(GREEN))
                            .child("少一点切换，多一点专注"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child("Native Rust · GPUI"),
                    ),
            )
            .child(
                div()
                    .mt_3()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("DEV TOOLBOX / 0.2.0"),
            );
        let actions: Vec<&'static str> = match page {
            0 => vec!["格式化", "压缩", "结构预览"],
            1 => vec![
                "Base64 编码",
                "Base64 解码",
                "URL 编码",
                "URL 解码",
                "MD5",
                "AES 加密",
                "AES 解密",
            ],
            2 => vec!["提取匹配"],
            3 => vec!["比较文本"],
            _ => vec!["执行查询"],
        };
        let mut toolbar = h_flex().flex_wrap().gap_2();
        for (i, label) in actions.iter().enumerate() {
            toolbar = toolbar.child(self.button(i, label, cx).disabled(self.busy));
        }
        let mut body = v_flex().flex_1().min_w_0().h_full().p_8().gap_5().child(
            h_flex()
                .justify_between()
                .items_start()
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(GREEN))
                                .child("DEVELOPER UTILITIES"),
                        )
                        .child(
                            div()
                                .text_3xl()
                                .font_weight(FontWeight::BOLD)
                                .child(TOOLS[page].1),
                        )
                        .child(div().text_sm().text_color(rgb(MUTED)).child(TOOLS[page].2)),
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
        );
        if page == 1 || page == 2 || page == 4 {
            let i = if page == 1 {
                0
            } else if page == 2 {
                1
            } else {
                2
            };
            body = body.child(Input::new(&self.param[i]));
        }
        body = body.child(toolbar);
        let mut editors = h_flex().flex_1().min_h_0().gap_5().child(self.editor(
            if page == 3 {
                "原始文本"
            } else if page == 4 {
                "SQL 查询"
            } else {
                "输入内容"
            },
            &self.source[page],
        ));
        if page == 3 {
            editors = editors.child(self.editor("修改后文本", &self.secondary));
        }
        editors = editors.child(self.editor(
            if page == 3 {
                "差异 / Unified diff"
            } else {
                "处理结果"
            },
            &self.output[page],
        ));
        body =
            body.child(editors).child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Button::new("clear").label("清空").on_click(cx.listener(
                                move |this, _, w, cx| {
                                    this.source[page].update(cx, |s, cx| s.set_value("", w, cx));
                                    this.output[page].update(cx, |s, cx| s.set_value("", w, cx));
                                    if page == 3 {
                                        this.secondary.update(cx, |s, cx| s.set_value("", w, cx));
                                    }
                                    this.status = "已清空".into();
                                    this.error = false;
                                    cx.notify();
                                },
                            )))
                            .child(Button::new("back").label("结果用作输入").on_click(
                                cx.listener(move |this, _, w, cx| {
                                    let v = this.output[page].read(cx).value();
                                    this.source[page].update(cx, |s, cx| s.set_value(v, w, cx));
                                }),
                            )),
                    )
                    .child(
                        Button::new("copy")
                            .label("复制结果")
                            .primary()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let text = this.output[page].read(cx).value().to_string();
                                if text.is_empty() {
                                    this.status = "没有可复制的结果".into();
                                } else {
                                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                                    this.status = "已复制到剪贴板".into();
                                }
                                cx.notify();
                            })),
                    ),
            );
        h_flex()
            .size_full()
            .text_color(rgb(INK))
            .bg(rgb(0xf9faf7))
            .on_action(cx.listener(|this, _: &Run, w, cx| {
                let action = match this.page {
                    0 => "格式化",
                    1 => "Base64 编码",
                    2 => "提取匹配",
                    3 => "比较文本",
                    _ => "执行查询",
                };
                this.perform(action, w, cx);
            }))
            .on_action(|_: &Quit, _, cx| cx.quit())
            .child(nav)
            .child(
                v_flex().flex_1().h_full().min_w_0().child(body).child(
                    h_flex()
                        .h_9()
                        .px_8()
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
