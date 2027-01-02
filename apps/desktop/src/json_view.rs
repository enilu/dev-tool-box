use crate::{JsonViewMode, Toolbox, JSON_SAMPLE, MAX_TREE_LINES};
use gpui_kit::{
    component::{button::*, checkbox::Checkbox, input::Textarea, scroll::ScrollableElement, *},
    prelude::*,
    *,
};
use toolbox_core::{CodeLang, JsonToken, JsonValue};

fn serde_json_quote(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 2);
    out.push('"');
    for ch in key.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Toolbox {
    pub(crate) fn current_json_text(&self) -> Result<String, String> {
        let Some(value) = &self.json.parsed else {
            return Err(self
                .json
                .parse_error
                .clone()
                .unwrap_or_else(|| "请输入 JSON 内容".into()));
        };
        match self.json.mode {
            JsonViewMode::Tree => toolbox_core::json_format(value, false, self.json.sort_keys)
                .map_err(|e| e.to_string()),
            JsonViewMode::Compact => toolbox_core::json_format(value, true, self.json.sort_keys)
                .map_err(|e| e.to_string()),
            JsonViewMode::Escape => toolbox_core::json_escape(value, true, self.json.sort_keys)
                .map_err(|e| e.to_string()),
            JsonViewMode::Xml => Ok(toolbox_core::json_to_xml(value, self.json.sort_keys)),
            JsonViewMode::Yaml => {
                toolbox_core::json_to_yaml(value, self.json.sort_keys).map_err(|e| e.to_string())
            }
            JsonViewMode::Toml => {
                toolbox_core::json_to_toml(value, self.json.sort_keys).map_err(|e| e.to_string())
            }
            JsonViewMode::Code => toolbox_core::json_to_code(value, self.json.code_lang, "Root")
                .map_err(|e| e.to_string()),
        }
    }

    pub(crate) fn sync_json(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.json.copied = false;
        let raw = self.json_in.read(cx).value().to_string();
        if raw.len() > 2_000_000 {
            self.json.parsed = None;
            self.json.parse_error = Some("输入不能超过 2 MB".into());
            self.json.convert_error = None;
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            self.json_out.update(cx, |s, cx| s.set_value("", w, cx));
            cx.notify();
            return;
        }
        if raw.trim().is_empty() {
            self.json.parsed = None;
            self.json.parse_error = None;
            self.json.convert_error = None;
            self.json.collapsed.clear();
            self.error = false;
            self.status = "就绪 · 请输入或粘贴 JSON".into();
            self.json_out.update(cx, |s, cx| s.set_value("", w, cx));
            cx.notify();
            return;
        }
        match toolbox_core::parse_json(&raw, self.json.keep_escapes) {
            Ok(value) => {
                self.json.parsed = Some(value);
                self.json.parse_error = None;
                self.refresh_json_output(w, cx);
            }
            Err(e) => {
                let msg = e.to_string();
                self.json.parsed = None;
                self.json.parse_error = Some(msg.clone());
                self.json.convert_error = None;
                self.error = true;
                self.status = format!("JSON 解析失败：{msg}");
                self.json_out.update(cx, |s, cx| s.set_value("", w, cx));
                cx.notify();
            }
        }
    }

    fn refresh_json_output(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        match self.current_json_text() {
            Ok(text) => {
                let mode = match self.json.mode {
                    JsonViewMode::Tree => "已格式化",
                    JsonViewMode::Compact => "已压缩",
                    JsonViewMode::Escape => "压缩转义",
                    JsonViewMode::Xml => "XML",
                    JsonViewMode::Yaml => "YAML",
                    JsonViewMode::Toml => "TOML",
                    JsonViewMode::Code => self.json.code_lang.label(),
                };
                self.json.convert_error = None;
                self.error = false;
                self.status = format!(
                    "{mode} · {} 字符 · {} 行",
                    text.chars().count(),
                    text.lines().count()
                );
                self.json_out.update(cx, |s, cx| s.set_value(text, w, cx));
            }
            Err(msg) => {
                self.json.convert_error = Some(msg.clone());
                self.error = true;
                self.status = format!("转换失败：{msg}");
                self.json_out.update(cx, |s, cx| s.set_value("", w, cx));
            }
        }
        cx.notify();
    }

    pub(crate) fn copy_json_output(&mut self, cx: &mut Context<Self>) {
        let text = self.json_out.read(cx).value().to_string();
        if text.is_empty() {
            self.json.copied = false;
            self.status = "没有可复制的结果".into();
        } else {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.json.copied = true;
            self.error = false;
            self.status = match self.json.mode {
                JsonViewMode::Compact => "已复制压缩后的 JSON".into(),
                JsonViewMode::Xml => "已复制 XML 结果".into(),
                JsonViewMode::Yaml => "已复制 YAML 结果".into(),
                JsonViewMode::Toml => "已复制 TOML 结果".into(),
                JsonViewMode::Code => format!("已复制 {} 实体类代码", self.json.code_lang.label()),
                JsonViewMode::Escape => "已复制转义后的 JSON".into(),
                JsonViewMode::Tree => "已复制格式化 JSON".into(),
            };
        }
        cx.notify();
    }

    fn toggle_json_fold_all(&mut self, cx: &mut Context<Self>) {
        let Some(value) = &self.json.parsed else {
            return;
        };
        let targets = toolbox_core::collect_collapsible_paths(value, self.json.sort_keys);
        if targets.is_empty() {
            return;
        }
        let all_folded = targets.iter().all(|p| self.json.collapsed.contains(p));
        if all_folded {
            self.json.collapsed.clear();
            self.status = "已展开全部节点".into();
        } else {
            self.json.collapsed = targets.into_iter().collect();
            self.status = "已折叠嵌套节点".into();
        }
        self.error = false;
        cx.notify();
    }

    fn import_alt_format(&mut self, from_toml: bool, w: &mut Window, cx: &mut Context<Self>) {
        let raw = self.json_in.read(cx).value().to_string();
        let converted = if from_toml {
            toolbox_core::toml_to_json(&raw)
        } else {
            toolbox_core::yaml_to_json(&raw)
        };
        match converted {
            Ok(pretty) => {
                self.json.mode = JsonViewMode::Tree;
                self.json_in.update(cx, |s, cx| s.set_value(pretty, w, cx));
                self.sync_json(w, cx);
            }
            Err(e) => {
                self.error = true;
                self.status = format!(
                    "{} 转 JSON 失败：{e}",
                    if from_toml { "TOML" } else { "YAML" }
                );
                cx.notify();
            }
        }
    }

    fn json_btn(
        &self,
        id: &'static str,
        icon: assets::IconName,
        label: &'static str,
        tip: &'static str,
        active: bool,
        accent: bool,
    ) -> Button {
        let btn = Button::new(id)
            .small()
            .compact()
            .icon(Icon::new(icon).size(px(13.)))
            .label(self.tr(label))
            .tooltip(self.tr(tip));
        if active {
            btn.primary()
        } else if accent {
            btn.outline()
        } else {
            btn.ghost()
        }
    }

    fn render_json_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let any_folded = !self.json.collapsed.is_empty();
        let is_compact = self.json.mode == JsonViewMode::Compact;
        let copy_icon = if self.json.copied {
            assets::IconName::CopyCheck
        } else {
            assets::IconName::Copy
        };
        let copy_label = if self.json.copied {
            "已复制"
        } else {
            "复制"
        };
        let fold_icon = if any_folded {
            assets::IconName::UnfoldVertical
        } else {
            assets::IconName::FoldVertical
        };
        let fold_label = if any_folded { "展开" } else { "折叠" };

        let mut bar = v_flex()
            .bg(rgb(p.panel_bar))
            .border_b_1()
            .border_color(rgb(p.line))
            .child(
                h_flex()
                    .px_2p5()
                    .py_1p5()
                    .gap_1()
                    .flex_wrap()
                    .items_center()
                    .child(
                        self.json_btn(
                            "json-compact",
                            assets::IconName::ArrowDownToLine,
                            if is_compact { "展开格式" } else { "压缩" },
                            "切换压缩单行 JSON / 格式化彩色树",
                            is_compact,
                            true,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Compact {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Compact
                            };
                            this.json.copied = false;
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-copy",
                            copy_icon,
                            copy_label,
                            "一键复制当前右侧结果",
                            self.json.copied,
                            true,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.copy_json_output(cx))),
                    )
                    .child(div().w(px(1.)).h(px(15.)).mx_0p5().bg(rgb(p.line)))
                    .child(
                        self.json_btn(
                            "json-fold",
                            fold_icon,
                            fold_label,
                            "一键折叠或展开嵌套节点",
                            any_folded,
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_json_fold_all(cx))),
                    )
                    .child(
                        self.json_btn(
                            "json-xml",
                            assets::IconName::CodeXml,
                            "XML",
                            "转为 XML",
                            self.json.mode == JsonViewMode::Xml,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Xml {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Xml
                            };
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-yaml",
                            assets::IconName::FileCode,
                            "YAML",
                            "转为 YAML",
                            self.json.mode == JsonViewMode::Yaml,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Yaml {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Yaml
                            };
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-toml",
                            assets::IconName::FileCode,
                            "TOML",
                            "转为 TOML",
                            self.json.mode == JsonViewMode::Toml,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Toml {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Toml
                            };
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-code",
                            assets::IconName::Braces,
                            "实体类",
                            "从 JSON 生成 Java / Go / Rust / TS / Python / Kotlin 实体类代码",
                            self.json.mode == JsonViewMode::Code,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Code {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Code
                            };
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-escape",
                            assets::IconName::Quote,
                            "转义",
                            "输出带转义引号的 JSON 字符串",
                            self.json.mode == JsonViewMode::Escape,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.mode = if this.json.mode == JsonViewMode::Escape {
                                JsonViewMode::Tree
                            } else {
                                JsonViewMode::Escape
                            };
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-lines",
                            assets::IconName::ListOrdered,
                            "行号",
                            "显示或隐藏行号",
                            self.json.show_line_numbers,
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.json.show_line_numbers = !this.json.show_line_numbers;
                            cx.notify();
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-sort",
                            assets::IconName::ArrowDownAZ,
                            "排序",
                            "按键名字母序排列对象字段",
                            self.json.sort_keys,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.sort_keys = !this.json.sort_keys;
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        self.json_btn(
                            "json-sample",
                            assets::IconName::Sparkles,
                            "示例",
                            "加载嵌套示例 JSON",
                            false,
                            false,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.json.collapsed.clear();
                            this.json.mode = JsonViewMode::Tree;
                            this.json_in
                                .update(cx, |s, cx| s.set_value(JSON_SAMPLE, w, cx));
                            this.sync_json(w, cx);
                        })),
                    )
                    .child(
                        Checkbox::new("json-keep-escapes")
                            .label(self.tr("保留转义"))
                            .checked(self.json.keep_escapes)
                            .on_click(cx.listener(|this, checked: &bool, w, cx| {
                                this.json.keep_escapes = *checked;
                                this.sync_json(w, cx);
                            })),
                    ),
            );

        if self.json.mode == JsonViewMode::Code {
            let mut langs = h_flex()
                .px_2p5()
                .pb_1p5()
                .gap_1()
                .flex_wrap()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(self.tr("目标语言：")),
                );
            for (id, lang) in [
                ("code-java", CodeLang::Java),
                ("code-go", CodeLang::Go),
                ("code-rust", CodeLang::Rust),
                ("code-ts", CodeLang::TypeScript),
                ("code-py", CodeLang::Python),
                ("code-kt", CodeLang::Kotlin),
            ] {
                let b = Button::new(id)
                    .small()
                    .compact()
                    .label(self.tr(lang.label()));
                let b = if self.json.code_lang == lang {
                    b.primary()
                } else {
                    b.outline()
                };
                langs = langs.child(b.on_click(cx.listener(move |this, _, w, cx| {
                    this.json.code_lang = lang;
                    this.sync_json(w, cx);
                })));
            }
            bar = bar.child(langs);
        }
        bar
    }

    fn render_json_tree(&self, value: &JsonValue, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let (lines, truncated) = toolbox_core::json_render_lines(
            value,
            &self.json.collapsed,
            self.json.sort_keys,
            MAX_TREE_LINES,
        );
        let show_nums = self.json.show_line_numbers;
        let mut container = v_flex()
            .id("json-tree-scroll")
            .flex_1()
            .min_h_0()
            .h_full()
            .py_2()
            .font_family("Consolas")
            .text_size(px(13.))
            .overflow_y_scroll()
            .track_scroll(&self.json.scroll)
            .vertical_scrollbar(&self.json.scroll);

        for (idx, line) in lines.into_iter().enumerate() {
            let mut row = h_flex()
                .min_h(px(22.))
                .px_2()
                .items_start()
                .hover(move |s| s.bg(rgb(p.hover)));
            if show_nums {
                row = row.child(
                    div()
                        .w(px(36.))
                        .flex_shrink_0()
                        .pr_2()
                        .mr_2()
                        .text_right()
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .border_r_1()
                        .border_color(rgb(p.line_subtle))
                        .child(line.line_no.to_string()),
                );
            }
            let indent_px = (line.indent as f32) * 18.0;
            let mut content = h_flex()
                .flex_1()
                .min_w_0()
                .pl(px(indent_px))
                .items_center()
                .flex_wrap()
                .gap_1();

            if line.collapsible {
                let path = line.path.clone();
                let toggle_icon = if line.collapsed {
                    assets::IconName::CirclePlus
                } else {
                    assets::IconName::CircleMinus
                };
                content = content.child(
                    div()
                        .id(("json-toggle", idx))
                        .w(px(16.))
                        .h(px(16.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(rgb(if line.collapsed { p.green } else { p.muted }))
                        .hover(move |s| s.text_color(rgb(p.green)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.json.collapsed.remove(&path) {
                                this.json.collapsed.insert(path.clone());
                            }
                            cx.notify();
                        }))
                        .child(Icon::new(toggle_icon).size(px(13.))),
                );
            } else {
                content = content.child(div().w(px(16.)).flex_shrink_0());
            }

            if let Some(key) = line.key {
                content = content
                    .child(
                        div()
                            .text_color(rgb(p.json_key))
                            .font_weight(FontWeight::MEDIUM)
                            .child(serde_json_quote(&key)),
                    )
                    .child(div().text_color(rgb(p.ink)).child(":"));
            }

            let comma = if line.trailing_comma { "," } else { "" };
            match line.token {
                JsonToken::OpenBrace => {
                    content = content.child(div().text_color(rgb(p.ink)).child("{"));
                }
                JsonToken::CloseBrace => {
                    content =
                        content.child(div().text_color(rgb(p.ink)).child(format!("}}{comma}")));
                }
                JsonToken::EmptyObject => {
                    content =
                        content.child(div().text_color(rgb(p.ink)).child(format!("{{}}{comma}")));
                }
                JsonToken::CollapsedObject(n) => {
                    let path = line.path.clone();
                    content = content
                        .child(
                            div()
                                .id(("json-expand-pill", idx))
                                .px_1p5()
                                .rounded_sm()
                                .bg(rgb(p.green_soft))
                                .text_xs()
                                .text_color(rgb(p.green))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.json.collapsed.remove(&path);
                                    cx.notify();
                                }))
                                .child(format!("{{…}}  {n} keys")),
                        )
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
                JsonToken::OpenBracket => {
                    content = content.child(div().text_color(rgb(p.ink)).child("["));
                }
                JsonToken::CloseBracket => {
                    content =
                        content.child(div().text_color(rgb(p.ink)).child(format!("]{comma}")));
                }
                JsonToken::EmptyArray => {
                    content =
                        content.child(div().text_color(rgb(p.ink)).child(format!("[]{comma}")));
                }
                JsonToken::CollapsedArray(n) => {
                    let path = line.path.clone();
                    content = content
                        .child(
                            div()
                                .id(("json-expand-pill", idx))
                                .px_1p5()
                                .rounded_sm()
                                .bg(rgb(p.green_soft))
                                .text_xs()
                                .text_color(rgb(p.green))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.json.collapsed.remove(&path);
                                    cx.notify();
                                }))
                                .child(format!("[…]  {n} items")),
                        )
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
                JsonToken::String(s) => {
                    content = content
                        .child(div().text_color(rgb(p.green)).child(s))
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
                JsonToken::Number(n) => {
                    content = content
                        .child(div().text_color(rgb(p.json_num)).child(n))
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
                JsonToken::Bool(b) => {
                    content = content
                        .child(
                            div()
                                .text_color(rgb(p.json_num))
                                .font_weight(FontWeight::MEDIUM)
                                .child(if b { "true" } else { "false" }),
                        )
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
                JsonToken::Null => {
                    content = content
                        .child(div().text_color(rgb(p.muted)).child("null"))
                        .child(div().text_color(rgb(p.ink)).child(comma));
                }
            }

            container = container.child(row.child(content));
        }

        if truncated {
            let note = format!(
                "… 树形视图仅渲染前 {MAX_TREE_LINES} 行；点击「复制」或「压缩」可获取完整 JSON"
            );
            container = container.child(
                div()
                    .px_4()
                    .py_2()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(note),
            );
        }

        container
    }

    pub(crate) fn render_json_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let mode_label = match self.json.mode {
            JsonViewMode::Tree => "彩色折叠树",
            JsonViewMode::Compact => "压缩 JSON",
            JsonViewMode::Escape => "转义字符串",
            JsonViewMode::Xml => "XML",
            JsonViewMode::Yaml => "YAML",
            JsonViewMode::Toml => "TOML",
            JsonViewMode::Code => self.json.code_lang.label(),
        };

        let right_body: AnyElement = if let Some(err) = &self.json.parse_error {
            v_flex()
                .flex_1()
                .p_4()
                .gap_2()
                .child(
                    v_flex()
                        .p_3()
                        .gap_2()
                        .rounded_lg()
                        .bg(rgb(p.danger_bg))
                        .border_1()
                        .border_color(rgb(p.danger_border))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.danger))
                                .child(self.tr("JSON 语法有误")),
                        )
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_xs()
                                .text_color(rgb(p.danger_text))
                                .child(self.tr(err.clone())),
                        )
                        .child(div().text_xs().text_color(rgb(p.muted)).child(
                            "提示：若内容含转义引号 \\\"，可取消勾选「保留转义」；若是 YAML/TOML，可点下方「YAML→JSON / TOML→JSON」。",
                        )),
                )
                .into_any_element()
        } else if let Some(err) = &self.json.convert_error {
            v_flex()
                .flex_1()
                .p_4()
                .gap_2()
                .child(
                    v_flex()
                        .p_3()
                        .gap_2()
                        .rounded_lg()
                        .bg(rgb(p.warn_bg))
                        .border_1()
                        .border_color(rgb(p.warn_border))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(p.warn))
                                .child(self.tr(format!("无法转换为 {mode_label}"))),
                        )
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_xs()
                                .text_color(rgb(p.warn_text))
                                .child(self.tr(err.clone())),
                        ),
                )
                .into_any_element()
        } else if self.json.mode != JsonViewMode::Tree {
            div()
                .flex_1()
                .min_h_0()
                .child(Textarea::new(&self.json_out).h_full().bordered(false))
                .into_any_element()
        } else if let Some(value) = &self.json.parsed {
            self.render_json_tree(value, cx).into_any_element()
        } else {
            div()
                .flex_1()
                .p_5()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(self.tr("在左侧输入或粘贴 JSON，右侧将实时解析并彩色高亮展示"))
                .into_any_element()
        };

        let right_pane = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_1p5()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(p.ink))
                            .child(self.tr("解析与视图")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr(mode_label)),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .overflow_hidden()
                    .child(self.render_json_toolbar(cx))
                    .child(right_body),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(self.editor("输入内容（JSON / YAML / TOML）", &self.json_in, cx))
                    .child(right_pane),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("clear")
                                    .small()
                                    .compact()
                                    .label(self.tr("清空"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.json_in.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.json_out.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.json.collapsed.clear();
                                        this.json.parsed = None;
                                        this.json.parse_error = None;
                                        this.json.convert_error = None;
                                        this.json.copied = false;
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
                                        let v = this.json_out.read(cx).value();
                                        this.json_in.update(cx, |s, cx| s.set_value(v, w, cx));
                                        this.sync_json(w, cx);
                                    })),
                            )
                            .child(
                                Button::new("yaml-to-json")
                                    .small()
                                    .compact()
                                    .outline()
                                    .label(self.tr("YAML→JSON"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.import_alt_format(false, w, cx)
                                    })),
                            )
                            .child(
                                Button::new("toml-to-json")
                                    .small()
                                    .compact()
                                    .outline()
                                    .label(self.tr("TOML→JSON"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.import_alt_format(true, w, cx)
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
                            .on_click(cx.listener(|this, _, _, cx| this.copy_json_output(cx))),
                    ),
            )
            .into_any_element()
    }
}
