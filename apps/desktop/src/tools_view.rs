use crate::{Toolbox, MAX_MEDIA_BYTES, QR_SAMPLE};
use gpui_kit::{
    component::{button::*, checkbox::Checkbox, input::Input, scroll::ScrollableElement, *},
    prelude::*,
    *,
};
use toolbox_core::{
    GenKind, GenOptions, ImageOutputFormat, ImageProcessOptions, JwtSigStatus, QrErrorLevel,
    QrOptions, RecipeStep,
};

impl Toolbox {
    // =========================================================================
    // 1. Mini CyberChef Pipeline
    // =========================================================================
    pub(crate) fn sync_pipeline(&mut self, cx: &mut Context<Self>) {
        let input = self.pipeline.input.read(cx).value().to_string();
        if input.len() > 2_000_000 {
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            self.pipeline.run = toolbox_core::PipelineRun {
                steps: Vec::new(),
                final_output: Err("输入不能超过 2 MB".into()),
            };
            cx.notify();
            return;
        }
        let run = toolbox_core::run_pipeline(&input, &self.pipeline.recipe);
        match &run.final_output {
            Ok(out) => {
                self.error = false;
                self.status = format!(
                    "流水线完成 · {} 步 · 输出 {} 字符",
                    run.steps.len(),
                    out.chars().count()
                );
            }
            Err(e) => {
                self.error = true;
                self.status = e.clone();
            }
        }
        self.pipeline.run = run;
        cx.notify();
    }

    pub(crate) fn render_pipeline_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let presets = h_flex()
            .gap_1p5()
            .flex_wrap()
            .items_center()
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("常用菜谱：")),
            )
            .child(
                Button::new("pipe-preset-url-b64-json")
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr("URL解码 → Base64解码 → JSON格式化"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pipeline.recipe = vec![
                            RecipeStep::UrlDecode,
                            RecipeStep::Base64Decode,
                            RecipeStep::JsonFormat,
                        ];
                        this.sync_pipeline(cx);
                    })),
            )
            .child(
                Button::new("pipe-preset-gzip-json")
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr("Gzip+B64解压 → JSON格式化"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pipeline.recipe =
                            vec![RecipeStep::GzipBase64Decode, RecipeStep::JsonFormat];
                        this.sync_pipeline(cx);
                    })),
            )
            .child(
                Button::new("pipe-preset-unescape")
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr("去空白 → JSON去转义 → JSON压缩"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pipeline.recipe = vec![
                            RecipeStep::Trim,
                            RecipeStep::JsonUnescape,
                            RecipeStep::JsonMinify,
                        ];
                        this.sync_pipeline(cx);
                    })),
            );

        let mut add_bar = h_flex().gap_1().flex_wrap().items_center().child(
            div()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("添加步骤：")),
        );
        for (idx, step) in RecipeStep::all().iter().enumerate() {
            let st = step.clone();
            add_bar = add_bar.child(
                Button::new(("pipe-add", idx))
                    .small()
                    .compact()
                    .ghost()
                    .icon(Icon::new(assets::IconName::Plus).size(px(12.)))
                    .label(self.tr(step.label()))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.pipeline.recipe.push(st.clone());
                        this.sync_pipeline(cx);
                    })),
            );
        }

        let mut recipe_list = v_flex().gap_1();
        if self.pipeline.recipe.is_empty() {
            recipe_list = recipe_list.child(
                div()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("尚未添加步骤，请点击上方按钮向菜谱追加操作。")),
            );
        } else {
            let total = self.pipeline.recipe.len();
            for (idx, step) in self.pipeline.recipe.iter().enumerate() {
                recipe_list = recipe_list.child(
                    h_flex()
                        .px_2p5()
                        .py_1()
                        .rounded_lg()
                        .bg(rgb(p.raised))
                        .border_1()
                        .border_color(rgb(p.line))
                        .justify_between()
                        .items_center()
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .px_1p5()
                                        .rounded_sm()
                                        .bg(rgb(p.green_soft))
                                        .text_xs()
                                        .text_color(rgb(p.green))
                                        .child(format!("#{}", idx + 1)),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.ink))
                                        .child(self.tr(step.label())),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .child(
                                    Button::new(("pipe-up", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .icon(Icon::new(assets::IconName::ArrowUp).size(px(12.)))
                                        .disabled(idx == 0)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if idx > 0 {
                                                this.pipeline.recipe.swap(idx - 1, idx);
                                                this.sync_pipeline(cx);
                                            }
                                        })),
                                )
                                .child(
                                    Button::new(("pipe-down", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .icon(Icon::new(assets::IconName::ArrowDown).size(px(12.)))
                                        .disabled(idx + 1 >= total)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if idx + 1 < this.pipeline.recipe.len() {
                                                this.pipeline.recipe.swap(idx, idx + 1);
                                                this.sync_pipeline(cx);
                                            }
                                        })),
                                )
                                .child(
                                    Button::new(("pipe-del", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .icon(Icon::new(assets::IconName::X).size(px(12.)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.pipeline.recipe.remove(idx);
                                            this.sync_pipeline(cx);
                                        })),
                                ),
                        ),
                );
            }
        }

        let left = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2p5()
            .child(self.editor("原始输入", &self.pipeline.input, cx))
            .child(
                v_flex()
                    .p_2p5()
                    .gap_1p5()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .child(
                        h_flex()
                            .justify_between()
                            .child(div().text_xs().font_weight(FontWeight::BOLD).child(
                                self.tr(format!("当前菜谱（{} 步）", self.pipeline.recipe.len())),
                            ))
                            .child(
                                Button::new("pipe-clear-steps")
                                    .small()
                                    .compact()
                                    .ghost()
                                    .label(self.tr("清空步骤"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.pipeline.recipe.clear();
                                        this.sync_pipeline(cx);
                                    })),
                            ),
                    )
                    .child(recipe_list),
            );

        let mut steps_view = v_flex()
            .id("pipe-steps-scroll")
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_2()
            .overflow_y_scroll()
            .track_scroll(&self.pipeline.scroll)
            .vertical_scrollbar(&self.pipeline.scroll);

        for (i, step_out) in self.pipeline.run.steps.iter().enumerate() {
            let (badge_bg, badge_fg, body_text, copy_payload) = match &step_out.result {
                Ok(v) => {
                    let preview = if v.chars().count() > 2000 {
                        let head: String = v.chars().take(2000).collect();
                        format!(
                            "{head}\n{}",
                            self.tr(format!(
                                "… 预览已截断（共 {} 字符），点右上角「复制」获取完整结果",
                                v.chars().count()
                            ))
                        )
                    } else {
                        v.clone()
                    };
                    (p.green_soft, p.green, preview, Some(v.clone()))
                }
                Err(e) => (p.danger_bg, p.danger, self.tr(e), None),
            };
            let mut card_head = h_flex().justify_between().items_center().child(
                div()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .bg(rgb(badge_bg))
                    .text_xs()
                    .text_color(rgb(badge_fg))
                    .child(self.tr(format!("步骤 {} · {}", i + 1, self.tr(step_out.step_label)))),
            );
            if let Some(payload) = copy_payload {
                let lbl = step_out.step_label;
                card_head = card_head.child(
                    Button::new(("pipe-step-copy", i))
                        .small()
                        .compact()
                        .ghost()
                        .icon(Icon::new(assets::IconName::Copy).size(px(12.)))
                        .label(self.tr("复制"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_text(&payload, lbl, cx);
                        })),
                );
            }
            steps_view = steps_view.child(
                v_flex()
                    .p_2p5()
                    .gap_1p5()
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.raised))
                    .child(card_head)
                    .child(
                        div()
                            .font_family("Consolas")
                            .text_xs()
                            .text_color(rgb(if step_out.result.is_ok() {
                                p.ink
                            } else {
                                p.danger
                            }))
                            .child(body_text),
                    ),
            );
        }

        let right = v_flex()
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
                            .child(self.tr("逐步中间结果")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr("每一步实时可见")),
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
                    .child(steps_view),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2p5()
            .child(presets)
            .child(add_bar)
            .child(h_flex().flex_1().min_h_0().gap_3().child(left).child(right))
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.pipeline
                                    .input
                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                this.sync_pipeline(cx);
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制"))
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this
                                    .pipeline
                                    .run
                                    .final_output
                                    .as_deref()
                                    .unwrap_or("")
                                    .to_string();
                                this.copy_text(&text, "流水线最终结果", cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 2. JWT Inspector & Verifier
    // =========================================================================
    pub(crate) fn sync_jwt(&mut self, cx: &mut Context<Self>) {
        let token = self.jwt.token.read(cx).value().to_string();
        if token.len() > 2_000_000 {
            self.error = true;
            self.status = "JWT 输入不能超过 2 MB".into();
            self.jwt.result = Err("JWT 输入不能超过 2 MB".into());
            cx.notify();
            return;
        }
        let secret = self.jwt.secret.read(cx).value().to_string();
        let res = toolbox_core::inspect_jwt(&token, &secret).map_err(|e| e.to_string());
        match &res {
            Ok(info) => {
                self.error = false;
                self.status = format!("JWT 解析成功 · 算法 {}", info.alg);
            }
            Err(e) => {
                self.error = !token.trim().is_empty();
                self.status = e.clone();
            }
        }
        self.jwt.result = res;
        cx.notify();
    }

    pub(crate) fn render_jwt_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let left = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2p5()
            .child(self.editor("JWT Token（支持 Bearer 前缀）", &self.jwt.token, cx))
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr("验签密钥（可选，仅本地验证 HS256 / HS384 / HS512）")),
                    )
                    .child(Input::new(&self.jwt.secret).mask_toggle()),
            );

        let right_content: AnyElement = match &self.jwt.result {
            Ok(info) => {
                let (sig_bg, sig_fg, sig_label) = match &info.sig_status {
                    JwtSigStatus::NotChecked => (p.raised, p.muted, "未填密钥（跳过验签）".into()),
                    JwtSigStatus::Valid => (
                        p.green_soft,
                        p.green,
                        format!("签名验证通过 ({})", info.alg),
                    ),
                    JwtSigStatus::Invalid => (p.danger_bg, p.danger, "签名验证失败".into()),
                    JwtSigStatus::UnsupportedAlg(a) => (
                        p.warn_bg,
                        p.warn,
                        format!("算法 {a} 暂不支持本地 HMAC 验签"),
                    ),
                };
                let mut scroll = v_flex()
                    .id("jwt-scroll")
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2p5()
                    .overflow_y_scroll()
                    .track_scroll(&self.jwt.scroll)
                    .vertical_scrollbar(&self.jwt.scroll)
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(rgb(p.green_soft))
                                    .text_xs()
                                    .text_color(rgb(p.green))
                                    .child(format!("ALG: {}", info.alg)),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_md()
                                    .bg(rgb(sig_bg))
                                    .text_xs()
                                    .text_color(rgb(sig_fg))
                                    .child(self.tr(sig_label)),
                            ),
                    );
                if !info.time_claims.is_empty() {
                    let mut tc = v_flex()
                        .p_2p5()
                        .gap_1()
                        .rounded_lg()
                        .bg(rgb(p.raised))
                        .border_1()
                        .border_color(rgb(p.line));
                    for line in &info.time_claims {
                        tc = tc.child(
                            div()
                                .text_xs()
                                .text_color(rgb(p.ink))
                                .child(self.tr(line.clone())),
                        );
                    }
                    scroll = scroll.child(tc);
                }
                let header_copy = info.header_pretty.clone();
                let payload_copy = info.payload_pretty.clone();
                scroll = scroll
                    .child(
                        v_flex()
                            .p_2p5()
                            .gap_1p5()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(p.line))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.green))
                                            .child("HEADER"),
                                    )
                                    .child(
                                        Button::new("jwt-copy-header")
                                            .small()
                                            .compact()
                                            .ghost()
                                            .label(self.tr("复制"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.copy_text(&header_copy, "JWT Header", cx);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .child(info.header_pretty.clone()),
                            ),
                    )
                    .child(
                        v_flex()
                            .p_2p5()
                            .gap_1p5()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(p.line))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(p.green))
                                            .child("PAYLOAD"),
                                    )
                                    .child(
                                        Button::new("jwt-copy-payload")
                                            .small()
                                            .compact()
                                            .ghost()
                                            .label(self.tr("复制"))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.copy_text(&payload_copy, "JWT Payload", cx);
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .font_family("Consolas")
                                    .text_xs()
                                    .child(info.payload_pretty.clone()),
                            ),
                    );
                scroll.into_any_element()
            }
            Err(err) => div()
                .p_4()
                .text_sm()
                .text_color(rgb(p.danger))
                .child(self.tr(err.clone()))
                .into_any_element(),
        };

        let right = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_1p5()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.ink))
                    .child(self.tr("解析结果")),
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
                    .child(right_content),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(h_flex().flex_1().min_h_0().gap_3().child(left).child(right))
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.jwt.token.update(cx, |s, cx| s.set_value("", w, cx));
                                this.jwt.secret.update(cx, |s, cx| s.set_value("", w, cx));
                                this.sync_jwt(cx);
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制 Payload"))
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Ok(info) = &this.jwt.result {
                                    let payload = info.payload_pretty.clone();
                                    this.copy_text(&payload, "JWT Payload", cx);
                                }
                            })),
                    ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 3. UUID & Random Key / Password Generator (List + Raw views)
    // =========================================================================
    pub(crate) fn regenerate_ids(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let out = toolbox_core::generate_batch(GenOptions {
            kind: self.generator.kind,
            count: self.generator.count,
            length: self.generator.length,
            uppercase: self.generator.uppercase,
            no_hyphens: self.generator.no_hyphens,
        });
        self.generator
            .output
            .update(cx, |s, cx| s.set_value(out, w, cx));
        self.error = false;
        self.status = format!(
            "已生成 {} 条 {}",
            self.generator.count,
            self.tr(self.generator.kind.label())
        );
        cx.notify();
    }

    pub(crate) fn render_generator_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let mut kind_bar = h_flex().gap_1().flex_wrap();
        for (id, kind) in [
            ("gen-uuid4", GenKind::UuidV4),
            ("gen-uuid7", GenKind::UuidV7),
            ("gen-nano", GenKind::NanoId),
            ("gen-hex", GenKind::RandomHex),
            ("gen-b64", GenKind::RandomBase64),
            ("gen-pwd", GenKind::RandomPassword),
        ] {
            let b = Button::new(id)
                .small()
                .compact()
                .label(self.tr(kind.label()));
            let b = if self.generator.kind == kind {
                b.primary()
            } else {
                b.outline()
            };
            kind_bar = kind_bar.child(b.on_click(cx.listener(move |this, _, w, cx| {
                this.generator.kind = kind;
                this.regenerate_ids(w, cx);
            })));
        }

        let mut opt_left = h_flex().gap_1p5().flex_wrap().items_center().child(
            div()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("数量：")),
        );
        for (id, c) in [
            ("gen-c-1", 1usize),
            ("gen-c-5", 5),
            ("gen-c-10", 10),
            ("gen-c-20", 20),
        ] {
            let b = Button::new(id)
                .small()
                .compact()
                .label(self.tr(format!("{c} 条")));
            let b = if self.generator.count == c {
                b.primary()
            } else {
                b.ghost()
            };
            opt_left = opt_left.child(b.on_click(cx.listener(move |this, _, w, cx| {
                this.generator.count = c;
                this.regenerate_ids(w, cx);
            })));
        }

        if !matches!(self.generator.kind, GenKind::UuidV4 | GenKind::UuidV7) {
            opt_left = opt_left.child(
                div()
                    .ml_2()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("长度：")),
            );
            for (id, l) in [
                ("gen-l-16", 16usize),
                ("gen-l-21", 21),
                ("gen-l-32", 32),
                ("gen-l-64", 64),
            ] {
                let b = Button::new(id)
                    .small()
                    .compact()
                    .label(self.tr(format!("{l}")));
                let b = if self.generator.length == l {
                    b.primary()
                } else {
                    b.ghost()
                };
                opt_left = opt_left.child(b.on_click(cx.listener(move |this, _, w, cx| {
                    this.generator.length = l;
                    this.regenerate_ids(w, cx);
                })));
            }
        } else {
            opt_left = opt_left.child(
                Checkbox::new("gen-no-hyphens")
                    .label(self.tr("去除横杠"))
                    .checked(self.generator.no_hyphens)
                    .on_click(cx.listener(|this, checked: &bool, w, cx| {
                        this.generator.no_hyphens = *checked;
                        this.regenerate_ids(w, cx);
                    })),
            );
        }

        if matches!(
            self.generator.kind,
            GenKind::UuidV4 | GenKind::UuidV7 | GenKind::RandomHex
        ) {
            opt_left = opt_left.child(
                Checkbox::new("gen-upper")
                    .label(self.tr("大写"))
                    .checked(self.generator.uppercase)
                    .on_click(cx.listener(|this, checked: &bool, w, cx| {
                        this.generator.uppercase = *checked;
                        this.regenerate_ids(w, cx);
                    })),
            );
        }

        let opt_bar = h_flex()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_2()
            .child(opt_left)
            .child(
                h_flex()
                    .gap_1()
                    .child({
                        let b = Button::new("gen-mode-list")
                            .small()
                            .compact()
                            .label(self.tr("列表"));
                        let b = if self.generator.list_mode {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.generator.list_mode = true;
                            cx.notify();
                        }))
                    })
                    .child({
                        let b = Button::new("gen-mode-raw")
                            .small()
                            .compact()
                            .label(self.tr("原文"));
                        let b = if !self.generator.list_mode {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.generator.list_mode = false;
                            cx.notify();
                        }))
                    }),
            );

        let result_body: AnyElement = if self.generator.list_mode {
            let raw = self.generator.output.read(cx).value().to_string();
            let items: Vec<String> = raw
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            let mut list = v_flex()
                .id("gen-list-scroll")
                .flex_1()
                .min_h_0()
                .p_3()
                .gap_1p5()
                .overflow_y_scroll()
                .track_scroll(&self.generator.scroll)
                .vertical_scrollbar(&self.generator.scroll);
            for (i, item) in items.into_iter().enumerate() {
                let copy_val = item.clone();
                list = list.child(
                    h_flex()
                        .px_3()
                        .py_1p5()
                        .rounded_lg()
                        .bg(rgb(p.raised))
                        .border_1()
                        .border_color(rgb(p.line))
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_2p5()
                                .items_center()
                                .child(
                                    div()
                                        .w(px(26.))
                                        .flex_shrink_0()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(format!("#{}", i + 1)),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .font_family("Consolas")
                                        .text_sm()
                                        .text_color(rgb(p.ink))
                                        .truncate()
                                        .child(item),
                                ),
                        )
                        .child(
                            Button::new(("gen-copy-row", i))
                                .small()
                                .compact()
                                .ghost()
                                .icon(Icon::new(assets::IconName::Copy).size(px(12.)))
                                .label(self.tr("复制"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.copy_text(&copy_val, &format!("第 {} 项", i + 1), cx);
                                })),
                        ),
                );
            }
            v_flex()
                .flex_1()
                .min_h_0()
                .rounded_xl()
                .border_1()
                .border_color(rgb(p.line))
                .bg(rgb(p.surface))
                .overflow_hidden()
                .child(list)
                .into_any_element()
        } else {
            self.editor("生成结果", &self.generator.output, cx)
                .into_any_element()
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2p5()
            .child(kind_bar)
            .child(opt_bar)
            .child(result_body)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::new("gen-run")
                            .small()
                            .compact()
                            .outline()
                            .icon(Icon::new(assets::IconName::Sparkles).size(px(13.)))
                            .label(self.tr("重新生成"))
                            .on_click(cx.listener(|this, _, w, cx| this.regenerate_ids(w, cx))),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制全部"))
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.generator.output.read(cx).value().to_string();
                                this.copy_text(&text, "生成结果", cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 4. Timestamp Converter
    // =========================================================================
    pub(crate) fn sync_timestamp(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let raw = self.timestamp.input.read(cx).value().to_string();
        if raw.trim().is_empty() {
            self.timestamp
                .output
                .update(cx, |s, cx| s.set_value("", w, cx));
            self.error = false;
            self.status = "就绪 · 请输入时间戳或日期".into();
            cx.notify();
            return;
        }
        if raw.len() > 2_000_000 {
            self.error = true;
            self.status = "输入不能超过 2 MB".into();
            self.timestamp
                .output
                .update(cx, |s, cx| s.set_value("", w, cx));
            cx.notify();
            return;
        }
        let res = toolbox_core::convert_timestamps_localized(&raw, self.prefs.language);
        self.apply_text_result(&self.timestamp.output.clone(), res, w, cx);
    }

    pub(crate) fn render_timestamp_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let now_sec = self.timestamp.now.sec.to_string();
        let now_ms = self.timestamp.now.millis.to_string();
        let now_local = self.timestamp.now.local_str.clone();

        let now_banner = h_flex()
            .px_3()
            .py_2()
            .gap_3()
            .flex_wrap()
            .items_center()
            .justify_between()
            .rounded_xl()
            .bg(rgb(p.raised))
            .border_1()
            .border_color(rgb(p.line))
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.green))
                            .child(self.tr(format!("当前时间：{now_local}"))),
                    )
                    .child(
                        div()
                            .font_family("Consolas")
                            .text_xs()
                            .child(self.tr(format!("秒：{now_sec}"))),
                    )
                    .child(
                        div()
                            .font_family("Consolas")
                            .text_xs()
                            .child(self.tr(format!("毫秒：{now_ms}"))),
                    ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("ts-refresh")
                            .small()
                            .compact()
                            .outline()
                            .icon(Icon::new(assets::IconName::RefreshCw).size(px(12.)))
                            .label(self.tr("刷新"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.timestamp.now = toolbox_core::now_summary();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("ts-copy-sec")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("复制秒"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let s = toolbox_core::now_summary().sec.to_string();
                                this.copy_text(&s, "当前秒时间戳", cx);
                            })),
                    )
                    .child(
                        Button::new("ts-copy-ms")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("复制毫秒"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let s = toolbox_core::now_summary().millis.to_string();
                                this.copy_text(&s, "当前毫秒时间戳", cx);
                            })),
                    )
                    .child(
                        Button::new("ts-fill-now")
                            .small()
                            .compact()
                            .outline()
                            .label(self.tr("填入当前"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let now = toolbox_core::now_summary();
                                let v = format!("{}\n{}", now.sec, now.local_str);
                                this.timestamp.now = now;
                                this.timestamp
                                    .input
                                    .update(cx, |s, cx| s.set_value(v, w, cx));
                                this.sync_timestamp(w, cx);
                            })),
                    ),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(now_banner)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(self.editor(
                        "输入时间戳或日期（支持多行、秒/毫秒/微秒/ISO 8601）",
                        &self.timestamp.input,
                        cx,
                    ))
                    .child(self.editor("转换结果", &self.timestamp.output, cx)),
            )
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.timestamp
                                    .input
                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                this.timestamp
                                    .output
                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                this.error = false;
                                this.status = "已清空".into();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制"))
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.timestamp.output.read(cx).value().to_string();
                                this.copy_text(&text, "时间转换结果", cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 5. Cron Expression Explainer
    // =========================================================================
    pub(crate) fn sync_cron(&mut self, cx: &mut Context<Self>) {
        let expr = self.cron.input.read(cx).value().to_string();
        let res = toolbox_core::explain_cron_localized(&expr, 10, self.prefs.language)
            .map_err(|e| e.to_string());
        match &res {
            Ok(c) => {
                self.error = false;
                self.status = format!(
                    "{} · 已计算未来 {} 次触发",
                    self.tr(c.dialect),
                    c.next_runs.len()
                );
            }
            Err(e) => {
                self.error = true;
                self.status = e.clone();
            }
        }
        self.cron.result = res;
        cx.notify();
    }

    pub(crate) fn render_cron_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let mut presets = h_flex().gap_1p5().flex_wrap().items_center().child(
            div()
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("常用模板：")),
        );
        for (id, label, expr) in [
            ("cron-5m", "每 5 分钟", "*/5 * * * *"),
            ("cron-1h", "每小时整点", "0 * * * *"),
            ("cron-day9", "每天 09:00", "0 9 * * *"),
            ("cron-work", "工作日 09:30", "0 30 9 * * MON-FRI"),
            ("cron-mon", "每周一 08:00", "0 8 * * 1"),
            ("cron-month", "每月 1 日零点", "0 0 1 * *"),
        ] {
            presets = presets.child(
                Button::new(id)
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr(label))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.cron.input.update(cx, |s, cx| s.set_value(expr, w, cx));
                        this.sync_cron(cx);
                    })),
            );
        }

        let result_panel: AnyElement = match &self.cron.result {
            Ok(info) => {
                let mut runs = v_flex()
                    .id("cron-scroll")
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap_2()
                    .overflow_y_scroll()
                    .track_scroll(&self.cron.scroll)
                    .vertical_scrollbar(&self.cron.scroll)
                    .child(
                        div()
                            .px_2p5()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(p.green_soft))
                            .text_xs()
                            .text_color(rgb(p.green))
                            .child(self.tr(info.dialect)),
                    )
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.ink))
                            .child(info.summary_zh.clone()),
                    )
                    .child(
                        div()
                            .mt_1()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(self.tr("未来 10 次触发时间（本地时区）：")),
                    );
                for (i, r) in info.next_runs.iter().enumerate() {
                    runs = runs.child(
                        h_flex()
                            .px_3()
                            .py_1p5()
                            .rounded_md()
                            .bg(rgb(p.raised))
                            .gap_3()
                            .child(
                                div()
                                    .w(px(28.))
                                    .text_xs()
                                    .text_color(rgb(p.green))
                                    .child(format!("#{}", i + 1)),
                            )
                            .child(div().font_family("Consolas").text_xs().child(r.clone())),
                    );
                }
                runs.into_any_element()
            }
            Err(err) => div()
                .p_4()
                .text_sm()
                .text_color(rgb(p.danger))
                .child(self.tr(err.clone()))
                .into_any_element(),
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2p5()
            .child(Input::new(&self.cron.input))
            .child(presets)
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .overflow_hidden()
                    .child(result_panel),
            )
            .child(
                h_flex().justify_end().child(
                    Button::new("copy")
                        .small()
                        .compact()
                        .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                        .label(self.tr("复制触发时间"))
                        .primary()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Ok(info) = &this.cron.result {
                                let text =
                                    format!("{}\n{}", info.summary_zh, info.next_runs.join("\n"));
                                this.copy_text(&text, "Cron 触发时间", cx);
                            }
                        })),
                ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 6. Radix & Color Converter
    // =========================================================================
    pub(crate) fn sync_radix(&mut self, cx: &mut Context<Self>) {
        let raw = self.convert.radix_input.read(cx).value().to_string();
        self.convert.radix_result =
            toolbox_core::convert_radix(&raw, self.convert.from_base).map_err(|e| e.to_string());
        cx.notify();
    }

    pub(crate) fn sync_color(&mut self, cx: &mut Context<Self>) {
        let raw = self.convert.color_input.read(cx).value().to_string();
        self.convert.color_result = toolbox_core::convert_color(&raw).map_err(|e| e.to_string());
        cx.notify();
    }

    pub(crate) fn render_convert_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let mut base_row = h_flex().gap_1p5().flex_wrap();
        for (id, base, label) in [
            ("rad-2", 2u32, "二进制"),
            ("rad-8", 8, "八进制"),
            ("rad-10", 10, "十进制"),
            ("rad-16", 16, "十六进制"),
        ] {
            let b = Button::new(id).small().compact().label(self.tr(label));
            let b = if self.convert.from_base == base {
                b.primary()
            } else {
                b.outline()
            };
            base_row = base_row.child(b.on_click(cx.listener(move |this, _, _, cx| {
                this.convert.from_base = base;
                this.sync_radix(cx);
            })));
        }

        let radix_rows: AnyElement = match &self.convert.radix_result {
            Ok(r) => {
                let mut rows = v_flex().gap_1p5();
                for (id, label, val) in [
                    ("copy-bin", "二进制 (BIN)", r.bin.clone()),
                    ("copy-oct", "八进制 (OCT)", r.oct.clone()),
                    ("copy-dec", "十进制 (DEC)", r.dec.clone()),
                    ("copy-hex", "十六进制 (HEX)", format!("0x{}", r.hex_upper)),
                ] {
                    let v_copy = val.clone();
                    rows = rows.child(
                        h_flex()
                            .px_3()
                            .py_1p5()
                            .rounded_lg()
                            .bg(rgb(p.raised))
                            .justify_between()
                            .items_center()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .child(self.tr(label)),
                                    )
                                    .child(div().font_family("Consolas").text_sm().child(val)),
                            )
                            .child(
                                Button::new(id)
                                    .small()
                                    .compact()
                                    .ghost()
                                    .icon(Icon::new(assets::IconName::Copy).size(px(12.)))
                                    .label(self.tr("复制"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.copy_text(&v_copy, label, cx);
                                    })),
                            ),
                    );
                }
                rows.into_any_element()
            }
            Err(e) => div()
                .text_xs()
                .text_color(rgb(p.danger))
                .child(self.tr(e.clone()))
                .into_any_element(),
        };

        let radix_card = v_flex()
            .flex_1()
            .min_w_0()
            .p_4()
            .gap_2p5()
            .rounded_xl()
            .border_1()
            .border_color(rgb(p.line))
            .bg(rgb(p.surface))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .child(self.tr("进制转换")),
            )
            .child(base_row)
            .child(Input::new(&self.convert.radix_input))
            .child(radix_rows);

        let color_rows: AnyElement = match &self.convert.color_result {
            Ok(c) => {
                let mut rows = v_flex().gap_1p5().child(
                    h_flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .w(px(56.))
                                .h(px(40.))
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(p.line))
                                .bg(rgb(c.u32_rgb)),
                        )
                        .child(
                            v_flex()
                                .child(
                                    div()
                                        .font_family("Consolas")
                                        .text_base()
                                        .font_weight(FontWeight::BOLD)
                                        .child(c.hex.clone()),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(format!("R {} · G {} · B {}", c.r, c.g, c.b)),
                                ),
                        ),
                );
                for (id, label, val) in [
                    ("copy-hex-col", "HEX", c.hex.clone()),
                    ("copy-rgb-col", "RGB", c.rgb.clone()),
                    ("copy-hsl-col", "HSL", c.hsl.clone()),
                ] {
                    let v_copy = val.clone();
                    rows = rows.child(
                        h_flex()
                            .px_3()
                            .py_1p5()
                            .rounded_lg()
                            .bg(rgb(p.raised))
                            .justify_between()
                            .items_center()
                            .child(
                                h_flex()
                                    .gap_3()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(36.))
                                            .text_xs()
                                            .text_color(rgb(p.muted))
                                            .child(self.tr(label)),
                                    )
                                    .child(div().font_family("Consolas").text_sm().child(val)),
                            )
                            .child(
                                Button::new(id)
                                    .small()
                                    .compact()
                                    .ghost()
                                    .icon(Icon::new(assets::IconName::Copy).size(px(12.)))
                                    .label(self.tr("复制"))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.copy_text(&v_copy, label, cx);
                                    })),
                            ),
                    );
                }
                rows.into_any_element()
            }
            Err(e) => div()
                .text_xs()
                .text_color(rgb(p.danger))
                .child(self.tr(e.clone()))
                .into_any_element(),
        };

        let color_card = v_flex()
            .flex_1()
            .min_w_0()
            .p_4()
            .gap_2p5()
            .rounded_xl()
            .border_1()
            .border_color(rgb(p.line))
            .bg(rgb(p.surface))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .child(self.tr("颜色转换")),
            )
            .child(Input::new(&self.convert.color_input))
            .child(color_rows);

        h_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .items_start()
            .child(radix_card)
            .child(color_card)
            .into_any_element()
    }

    // =========================================================================
    // 7. QR Code Generator (with ECC L/M/Q/H + adjustable white-border margin)
    // =========================================================================
    pub(crate) fn sync_qr(&mut self, cx: &mut Context<Self>) {
        let content = self.qr.input.read(cx).value().to_string();
        if content.trim().is_empty() {
            self.qr.png_bytes = None;
            self.qr.preview = None;
            self.qr.error = None;
            if self.page == crate::Page::QrCode {
                self.error = false;
                self.status = "就绪 · 请输入要生成二维码的内容".into();
            }
            cx.notify();
            return;
        }
        let opts = QrOptions {
            size: self.qr.size,
            ecc: self.qr.ecc,
            margin: self.qr.margin,
            logo_bytes: self.qr.logo_bytes.as_deref(),
        };
        match toolbox_core::generate_qr_png(&content, &opts) {
            Ok(bytes) => {
                let len = bytes.len();
                self.qr.preview = Some(std::sync::Arc::new(Image::from_bytes(
                    ImageFormat::Png,
                    bytes.clone(),
                )));
                self.qr.png_bytes = Some(bytes);
                self.qr.error = None;
                if self.page == crate::Page::QrCode {
                    self.error = false;
                    let logo_hint = self
                        .qr
                        .logo_name
                        .as_deref()
                        .map(|n| format!(" · 中心图：{n}"))
                        .unwrap_or_default();
                    self.status = format!(
                        "二维码已生成 · {}×{} px · 留白 {} 格 · {:.1} KB{logo_hint}",
                        self.qr.size,
                        self.qr.size,
                        self.qr.margin,
                        len as f64 / 1024.0
                    );
                }
            }
            Err(e) => {
                let msg = e.to_string();
                self.qr.png_bytes = None;
                self.qr.preview = None;
                self.qr.error = Some(msg.clone());
                if self.page == crate::Page::QrCode {
                    self.error = true;
                    self.status = format!("二维码生成失败：{msg}");
                }
            }
        }
        cx.notify();
    }

    pub(crate) fn pick_qr_logo(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.file_picker.is_some() {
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
                        match std::fs::metadata(&path) {
                            Ok(meta) if meta.len() as usize > MAX_MEDIA_BYTES => {
                                this.error = true;
                                this.status = "中心图片不能超过 20 MB".into();
                                cx.notify();
                                return;
                            }
                            Ok(_) => {}
                            Err(e) => {
                                this.error = true;
                                this.status = format!("无法读取图片：{e}");
                                cx.notify();
                                return;
                            }
                        }
                        match std::fs::read(&path) {
                            Ok(bytes) => {
                                let name = path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("logo")
                                    .to_string();
                                let prev_bytes = this.qr.logo_bytes.replace(bytes);
                                let prev_name = this.qr.logo_name.replace(name);
                                let prev_ecc = this.qr.ecc;
                                this.qr.ecc = QrErrorLevel::H;
                                this.sync_qr(cx);
                                if this.qr.error.is_some() && this.qr.png_bytes.is_none() {
                                    let err_msg = this.qr.error.clone().unwrap_or_default();
                                    this.qr.logo_bytes = prev_bytes;
                                    this.qr.logo_name = prev_name;
                                    this.qr.ecc = prev_ecc;
                                    this.sync_qr(cx);
                                    this.error = true;
                                    this.status = err_msg;
                                    cx.notify();
                                }
                            }
                            Err(e) => {
                                this.error = true;
                                this.status = format!("无法读取图片：{e}");
                                cx.notify();
                            }
                        }
                    }
                }
            });
        }));
    }

    pub(crate) fn save_qr_png(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.file_picker.is_some() {
            return;
        }
        let Some(bytes) = self.qr.png_bytes.clone() else {
            self.error = true;
            self.status = "没有可保存的二维码".into();
            cx.notify();
            return;
        };
        let response = cx.prompt_for_new_path(std::path::Path::new(""), Some("qrcode.png"));
        self.file_picker = Some(cx.spawn_in(w, async move |view, cx| {
            let result = response.await;
            let _ = view.update_in(cx, move |this, _, cx| {
                this.file_picker = None;
                if let Ok(Ok(Some(mut path))) = result {
                    if path.extension().is_none() {
                        path.set_extension("png");
                    }
                    match std::fs::write(&path, &bytes) {
                        Ok(()) => {
                            this.error = false;
                            this.status = format!("已导出二维码：{}", path.display());
                        }
                        Err(e) => {
                            this.error = true;
                            this.status = format!("导出二维码失败：{e}");
                        }
                    }
                    cx.notify();
                }
            });
        }));
    }

    pub(crate) fn render_qr_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let ecc_label = match self.qr.ecc {
            QrErrorLevel::L => "L (7%)",
            QrErrorLevel::M => "M (15%)",
            QrErrorLevel::Q => "Q (25%)",
            QrErrorLevel::H => "H (30%)",
        };
        let has_logo = self.qr.logo_bytes.is_some();
        let logo_status = self
            .qr
            .logo_name
            .as_deref()
            .map(|name| format!("已选：{name}"))
            .unwrap_or_else(|| "未选择".into());

        let mut size_row = h_flex().gap_1p5().items_center().flex_wrap().child(
            div()
                .w(px(58.))
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("输出尺寸")),
        );
        for (id, sz, label) in [
            ("qr-size-320", 320u32, "320 px"),
            ("qr-size-512", 512u32, "512 px"),
            ("qr-size-1024", 1024u32, "1024 px"),
        ] {
            let btn = Button::new(id).small().compact().label(self.tr(label));
            let btn = if self.qr.size == sz {
                btn.primary()
            } else {
                btn.outline()
            };
            size_row = size_row.child(btn.on_click(cx.listener(move |this, _, _, cx| {
                this.qr.size = sz;
                this.sync_qr(cx);
            })));
        }

        let mut ecc_row = h_flex().gap_1p5().items_center().flex_wrap().child(
            div()
                .w(px(58.))
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("容错级别")),
        );
        for (id, level, label) in [
            ("qr-ecc-l", QrErrorLevel::L, "L 7%"),
            ("qr-ecc-m", QrErrorLevel::M, "M 15%"),
            ("qr-ecc-q", QrErrorLevel::Q, "Q 25%"),
            ("qr-ecc-h", QrErrorLevel::H, "H 30%"),
        ] {
            let active = if has_logo {
                level == QrErrorLevel::H
            } else {
                self.qr.ecc == level
            };
            let btn = Button::new(id).small().compact().label(self.tr(label));
            let btn = if active { btn.primary() } else { btn.outline() };
            ecc_row = ecc_row.child(btn.disabled(has_logo && level != QrErrorLevel::H).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.qr.ecc = level;
                    this.sync_qr(cx);
                }),
            ));
        }

        let mut margin_row = h_flex()
            .gap_1p5()
            .items_center()
            .flex_wrap()
            .child(
                div()
                    .w(px(58.))
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("留白边距")),
            )
            .child(
                Button::new("qr-margin-dec")
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr("-"))
                    .disabled(self.qr.margin == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.qr.margin = this.qr.margin.saturating_sub(1);
                        this.sync_qr(cx);
                    })),
            )
            .child(
                div()
                    .w(px(40.))
                    .text_center()
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(rgb(p.ink))
                    .child(self.tr(format!("{} 格", self.qr.margin))),
            )
            .child(
                Button::new("qr-margin-inc")
                    .small()
                    .compact()
                    .outline()
                    .label(self.tr("+"))
                    .disabled(self.qr.margin >= 12)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.qr.margin = (this.qr.margin + 1).min(12);
                        this.sync_qr(cx);
                    })),
            )
            .child(
                Button::new("qr-margin-0")
                    .small()
                    .compact()
                    .ghost()
                    .label(self.tr("无留白"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.qr.margin = 0;
                        this.sync_qr(cx);
                    })),
            )
            .child(
                Button::new("qr-margin-4")
                    .small()
                    .compact()
                    .ghost()
                    .label(self.tr("标准 4"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.qr.margin = 4;
                        this.sync_qr(cx);
                    })),
            );
        if self.qr.margin < 4 {
            margin_row = margin_row.child(
                div()
                    .text_xs()
                    .text_color(rgb(p.warn))
                    .child(self.tr("留白小于 4 格可能影响扫码识别")),
            );
        }

        let mut logo_row = h_flex()
            .gap_1p5()
            .items_center()
            .flex_wrap()
            .child(
                div()
                    .w(px(58.))
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("中心图片")),
            )
            .child(
                Button::new("qr-pick-logo")
                    .small()
                    .compact()
                    .outline()
                    .icon(Icon::new(assets::IconName::ImagePlus).size(px(13.)))
                    .label(self.tr("选择图片"))
                    .on_click(cx.listener(|this, _, w, cx| this.pick_qr_logo(w, cx))),
            );
        if has_logo {
            logo_row = logo_row.child(
                Button::new("qr-clear-logo")
                    .small()
                    .compact()
                    .ghost()
                    .icon(Icon::new(assets::IconName::X).size(px(13.)))
                    .label(self.tr("移除"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.qr.logo_bytes = None;
                        this.qr.logo_name = None;
                        this.sync_qr(cx);
                    })),
            );
        }
        logo_row = logo_row.child(
            div()
                .text_xs()
                .text_color(rgb(if has_logo { p.green } else { p.muted }))
                .child(logo_status),
        );

        let left = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2p5()
            .child(self.editor("二维码内容（文本 / 网址 · 实时生成）", &self.qr.input, cx))
            .child(
                v_flex()
                    .p_3()
                    .gap_2()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .child(size_row)
                    .child(ecc_row)
                    .child(margin_row)
                    .child(logo_row),
            );

        let preview_body: AnyElement = if let Some(err) = &self.qr.error {
            div()
                .text_sm()
                .text_color(rgb(p.danger))
                .child(self.tr(err.clone()))
                .into_any_element()
        } else if let Some(image) = &self.qr.preview {
            let meta = format!(
                "{} × {} px · PNG · 容错 {ecc_label} · 留白 {} 格",
                self.qr.size, self.qr.size, self.qr.margin
            );
            v_flex()
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .p_2p5()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(p.line))
                        .bg(rgb(0xffffff))
                        .child(img(image.clone()).size(px(220.))),
                )
                .child(div().text_xs().text_color(rgb(p.muted)).child(meta))
                .into_any_element()
        } else {
            div()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(self.tr("输入内容后实时预览二维码"))
                .into_any_element()
        };

        let right = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_1p5()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.ink))
                    .child(self.tr("二维码预览")),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.raised))
                    .items_center()
                    .justify_center()
                    .p_3()
                    .child(preview_body),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(h_flex().flex_1().min_h_0().gap_3().child(left).child(right))
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("clear")
                                    .small()
                                    .compact()
                                    .label(self.tr("清空"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.qr.input.update(cx, |s, cx| s.set_value("", w, cx));
                                        this.qr.logo_bytes = None;
                                        this.qr.logo_name = None;
                                        this.qr.png_bytes = None;
                                        this.qr.preview = None;
                                        this.qr.error = None;
                                        this.status = "已清空".into();
                                        this.error = false;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("qr-sample")
                                    .small()
                                    .compact()
                                    .label(self.tr("示例"))
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.qr
                                            .input
                                            .update(cx, |s, cx| s.set_value(QR_SAMPLE, w, cx));
                                        this.sync_qr(cx);
                                    })),
                            ),
                    )
                    .child(
                        Button::new("qr-save")
                            .small()
                            .compact()
                            .label(self.tr("导出 PNG"))
                            .icon(Icon::new(assets::IconName::Download).size(px(13.)))
                            .primary()
                            .disabled(self.qr.png_bytes.is_none())
                            .on_click(cx.listener(|this, _, w, cx| this.save_qr_png(w, cx))),
                    ),
            )
            .into_any_element()
    }

    // =========================================================================
    // 8. Local Image Tool (Convert / Resize / Compress / Base64 Data URL)
    // =========================================================================
    pub(crate) fn reprocess_image(&mut self, _w: &mut Window, cx: &mut Context<Self>) {
        let Some(src) = self.image_tool.source_bytes.clone() else {
            return;
        };
        let opts = ImageProcessOptions {
            format: self.image_tool.format,
            jpeg_quality: self.image_tool.jpeg_quality,
            max_width: self.image_tool.max_width,
        };
        self.image_tool.job_id = self.image_tool.job_id.wrapping_add(1);
        let job_id = self.image_tool.job_id;
        self.error = false;
        self.status = "正在处理图片…".into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { toolbox_core::process_image(&src, opts) })
                .await;
            let _ = this.update_in(cx, move |this, w, cx| {
                if this.image_tool.job_id != job_id {
                    return;
                }
                match outcome {
                    Ok(res) => {
                        let preview = std::sync::Arc::new(Image::from_bytes(
                            ImageFormat::Png,
                            res.preview_png.clone(),
                        ));
                        let b64_preview = if res.data_url.len() > 200_000 {
                            this.tr(format!(
                                "{}…（完整 Data URL 共 {} 字符，请点击「复制 Base64」）",
                                &res.data_url[..2000],
                                res.data_url.len()
                            ))
                        } else {
                            res.data_url.clone()
                        };
                        this.image_tool
                            .base64_input
                            .update(cx, |s, cx| s.set_value(b64_preview, w, cx));
                        let delta = if res.orig_bytes > 0 {
                            ((res.new_bytes as f64 - res.orig_bytes as f64) / res.orig_bytes as f64)
                                * 100.0
                        } else {
                            0.0
                        };
                        this.status = format!(
                            "已转换 {} · {}×{} → {}×{} · {:.1} KB → {:.1} KB ({:+.1}%)",
                            this.tr(opts.format.label()),
                            res.orig_width,
                            res.orig_height,
                            res.new_width,
                            res.new_height,
                            res.orig_bytes as f64 / 1024.0,
                            res.new_bytes as f64 / 1024.0,
                            delta
                        );
                        this.image_tool.preview = Some(preview);
                        this.image_tool.result = Some(res);
                        this.image_tool.error = None;
                        this.error = false;
                    }
                    Err(e) => {
                        let msg = e.to_string();
                        this.image_tool.error = Some(msg.clone());
                        this.error = true;
                        this.status = msg;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn pick_image_file(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.file_picker.is_some() {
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
            let _ = view.update_in(cx, move |this, w, cx| {
                this.file_picker = None;
                if let Ok(Ok(Some(paths))) = result {
                    if let Some(path) = paths.into_iter().next() {
                        match std::fs::metadata(&path) {
                            Ok(meta) if meta.len() as usize > MAX_MEDIA_BYTES => {
                                this.error = true;
                                this.status = "图片大小不能超过 20 MB".into();
                                cx.notify();
                                return;
                            }
                            Ok(_) => {}
                            Err(e) => {
                                this.error = true;
                                this.status = format!("无法读取图片：{e}");
                                cx.notify();
                                return;
                            }
                        }
                        match std::fs::read(&path) {
                            Ok(bytes) => {
                                this.image_tool.source_name = path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .map(|s| s.to_string());
                                this.image_tool.source_bytes = Some(bytes);
                                this.reprocess_image(w, cx);
                            }
                            Err(e) => {
                                this.error = true;
                                this.status = format!("读取图片失败：{e}");
                                cx.notify();
                            }
                        }
                    }
                }
            });
        }));
    }

    pub(crate) fn save_processed_image(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.file_picker.is_some() {
            return;
        }
        let Some(res) = &self.image_tool.result else {
            return;
        };
        let bytes = res.bytes.clone();
        let ext = self.image_tool.format.ext();
        let default_name = format!("converted.{ext}");
        let response = cx.prompt_for_new_path(std::path::Path::new(""), Some(&default_name));
        self.file_picker = Some(cx.spawn_in(w, async move |view, cx| {
            let result = response.await;
            let _ = view.update_in(cx, move |this, _, cx| {
                this.file_picker = None;
                if let Ok(Ok(Some(mut path))) = result {
                    if path.extension().is_none() {
                        path.set_extension(ext);
                    }
                    match std::fs::write(&path, &bytes) {
                        Ok(()) => {
                            this.error = false;
                            this.status = format!("已导出图片：{}", path.display());
                        }
                        Err(e) => {
                            this.error = true;
                            this.status = format!("导出图片失败：{e}");
                        }
                    }
                    cx.notify();
                }
            });
        }));
    }

    pub(crate) fn render_image_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let mut fmt_row = h_flex().gap_1p5().items_center().flex_wrap().child(
            div()
                .w(px(58.))
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("输出格式")),
        );
        for (id, fmt, label) in [
            ("img-fmt-webp", ImageOutputFormat::WebP, "WebP (无损)"),
            ("img-fmt-jpg", ImageOutputFormat::Jpeg, "JPG"),
            ("img-fmt-png", ImageOutputFormat::Png, "PNG"),
        ] {
            let b = Button::new(id).small().compact().label(self.tr(label));
            let b = if self.image_tool.format == fmt {
                b.primary()
            } else {
                b.outline()
            };
            fmt_row = fmt_row.child(b.on_click(cx.listener(move |this, _, w, cx| {
                this.image_tool.format = fmt;
                this.reprocess_image(w, cx);
            })));
        }

        let mut width_row = h_flex().gap_1p5().items_center().flex_wrap().child(
            div()
                .w(px(58.))
                .text_xs()
                .text_color(rgb(p.muted))
                .child(self.tr("最大宽度")),
        );
        for (id, mw, label) in [
            ("img-w-orig", None, "原尺寸"),
            ("img-w-1280", Some(1280u32), "1280 px"),
            ("img-w-800", Some(800u32), "800 px"),
            ("img-w-512", Some(512u32), "512 px"),
        ] {
            let b = Button::new(id).small().compact().label(self.tr(label));
            let b = if self.image_tool.max_width == mw {
                b.primary()
            } else {
                b.outline()
            };
            width_row = width_row.child(b.on_click(cx.listener(move |this, _, w, cx| {
                this.image_tool.max_width = mw;
                this.reprocess_image(w, cx);
            })));
        }

        let mut controls = v_flex()
            .p_3()
            .gap_2()
            .rounded_xl()
            .border_1()
            .border_color(rgb(p.line))
            .bg(rgb(p.surface))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(
                        Button::new("img-pick")
                            .small()
                            .compact()
                            .primary()
                            .icon(Icon::new(assets::IconName::ImagePlus).size(px(13.)))
                            .label(self.tr("选择图片"))
                            .on_click(cx.listener(|this, _, w, cx| this.pick_image_file(w, cx))),
                    )
                    .child(
                        Button::new("img-from-b64")
                            .small()
                            .compact()
                            .outline()
                            .label(self.tr("从 Base64 解码"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let raw = this.image_tool.base64_input.read(cx).value().to_string();
                                match toolbox_core::data_url_to_image_bytes(&raw) {
                                    Ok(bytes) => {
                                        this.image_tool.source_name = Some("base64-decoded".into());
                                        this.image_tool.source_bytes = Some(bytes);
                                        this.reprocess_image(w, cx);
                                    }
                                    Err(e) => {
                                        this.error = true;
                                        this.status = e.to_string();
                                        cx.notify();
                                    }
                                }
                            })),
                    )
                    .child(
                        div().text_xs().text_color(rgb(p.muted)).child(
                            self.image_tool
                                .source_name
                                .clone()
                                .unwrap_or_else(|| "未选择图片".into()),
                        ),
                    ),
            )
            .child(fmt_row)
            .child(width_row);

        if self.image_tool.format == ImageOutputFormat::Jpeg {
            let mut q_row = h_flex().gap_1p5().items_center().child(
                div()
                    .w(px(58.))
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.tr("JPG 质量")),
            );
            for (id, q, label) in [
                ("img-q-90", 90u8, "90%"),
                ("img-q-80", 80, "80%"),
                ("img-q-65", 65, "65%"),
            ] {
                let b = Button::new(id).small().compact().label(self.tr(label));
                let b = if self.image_tool.jpeg_quality == q {
                    b.primary()
                } else {
                    b.outline()
                };
                q_row = q_row.child(b.on_click(cx.listener(move |this, _, w, cx| {
                    this.image_tool.jpeg_quality = q;
                    this.reprocess_image(w, cx);
                })));
            }
            controls = controls.child(q_row);
        }

        let left = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_2p5()
            .child(controls)
            .child(self.editor(
                "Base64 / Data URL（双向）",
                &self.image_tool.base64_input,
                cx,
            ));

        let preview: AnyElement = if let Some(img_handle) = &self.image_tool.preview {
            let info_text = self
                .image_tool
                .result
                .as_ref()
                .map(|r| {
                    format!(
                        "{}×{} → {}×{} · {:.1} KB → {:.1} KB",
                        r.orig_width,
                        r.orig_height,
                        r.new_width,
                        r.new_height,
                        r.orig_bytes as f64 / 1024.0,
                        r.new_bytes as f64 / 1024.0
                    )
                })
                .unwrap_or_default();
            v_flex()
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .p_2p5()
                        .rounded_xl()
                        .border_1()
                        .border_color(rgb(p.line))
                        .bg(rgb(p.surface))
                        .child(img(img_handle.clone()).max_w(px(280.)).max_h(px(220.))),
                )
                .child(div().text_xs().text_color(rgb(p.muted)).child(info_text))
                .into_any_element()
        } else {
            div()
                .text_sm()
                .text_color(rgb(p.muted))
                .child(self.tr("选择本地图片或粘贴 Base64 解码后在此预览"))
                .into_any_element()
        };

        let right = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .gap_1p5()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(p.ink))
                    .child(self.tr("图片预览")),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.raised))
                    .items_center()
                    .justify_center()
                    .p_3()
                    .child(preview),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(h_flex().flex_1().min_h_0().gap_3().child(left).child(right))
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.image_tool.job_id = this.image_tool.job_id.wrapping_add(1);
                                this.image_tool.source_name = None;
                                this.image_tool.source_bytes = None;
                                this.image_tool.result = None;
                                this.image_tool.preview = None;
                                this.image_tool.error = None;
                                this.image_tool
                                    .base64_input
                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                this.error = false;
                                this.status = "已清空".into();
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("img-copy-b64")
                                    .small()
                                    .compact()
                                    .outline()
                                    .label(self.tr("复制 Base64"))
                                    .disabled(self.image_tool.result.is_none())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        if let Some(res) = &this.image_tool.result {
                                            let url = res.data_url.clone();
                                            this.copy_text(&url, "图片 Data URL", cx);
                                        }
                                    })),
                            )
                            .child(
                                Button::new("img-save")
                                    .small()
                                    .compact()
                                    .label(self.tr("导出图片"))
                                    .icon(Icon::new(assets::IconName::Download).size(px(13.)))
                                    .primary()
                                    .disabled(self.image_tool.result.is_none())
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.save_processed_image(w, cx)
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}
