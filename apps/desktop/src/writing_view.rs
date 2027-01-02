use crate::{Toolbox, MAX_MEDIA_BYTES};
use gpui_kit::{
    component::{
        button::*,
        checkbox::Checkbox,
        input::{Editor, Input, Textarea},
        scroll::ScrollableElement,
        *,
    },
    prelude::*,
    *,
};
use toolbox_core::{
    load_local_text, notepad_dedupe_lines, notepad_now_stamp, notepad_remove_blank_lines,
    notepad_sort_lines, notepad_trim_lines, parse_markdown, save_local_text, MdBlock, MdInline,
    NoteTab, NotepadDoc, TodoDoc, TodoFilter,
};

pub(crate) const MD_SAMPLE: &str = "# Dev Toolbox Markdown 编辑器\n\n支持 **粗体**、*斜体*、`行内代码` 与 [项目链接](https://toolbox.microapp.store/)，所有内容均在本地自动保存。\n\n## 常用语法\n\n- 左侧编写，右侧实时预览\n- 支持导入与导出 `.md` 文件\n- 点击上方「仅预览」可切换全宽阅读视图\n\n> 离线可用，零数据上传。\n\n| 功能 | 说明 |\n| --- | --- |\n| 记事本 | 多标签、行号、文本整理 |\n| 待办事项 | 回车新增、筛选、备份导入导出 |\n\n```rust\nfn main() {\n    println!(\"Hello, Dev Toolbox!\");\n}\n```\n";

pub(crate) fn text_stats(text: &str) -> String {
    let lines = if text.is_empty() {
        0
    } else {
        text.lines().count()
    };
    let chars = text.chars().count();
    let bytes = text.len();
    format!("{lines} 行 · {chars} 字符 · {bytes} 字节")
}

fn markdown_sample(language: toolbox_core::Language) -> &'static str {
    match language {
        toolbox_core::Language::Chinese => MD_SAMPLE,
        toolbox_core::Language::English => "# Dev Toolbox Markdown Editor\n\nWrite on the left and preview on the right. **Bold**, *italic*, `inline code` and [links](https://toolbox.microapp.store/) are supported.\n\n## Getting started\n\n- Import or export `.md` files\n- Choose Preview only for a full-width reading view\n- Drafts autosave on this device\n\n> Works offline. No uploads.\n\n| Tool | Features |\n| --- | --- |\n| Notepad | Multiple tabs, line numbers, text cleanup |\n| To-Do | Enter to add, filters, JSON backups |\n\n```rust\nfn main() {\n    println!(\"Hello, Dev Toolbox!\");\n}\n```\n",
        toolbox_core::Language::Japanese => "# Dev Toolbox Markdown エディター\n\n左側で編集し、右側でプレビューします。**太字**、*斜体*、`インラインコード`、[リンク](https://toolbox.microapp.store/ja/)に対応しています。\n\n## はじめに\n\n- `.md` ファイルを読み込み・書き出し\n- 「プレビューのみ」で全幅の表示に切り替え\n- 下書きはこの端末に自動保存\n\n> オフラインで使用でき、アップロードはありません。\n\n| ツール | 機能 |\n| --- | --- |\n| メモ帳 | 複数タブ、行番号、テキスト整理 |\n| ToDo | Enter で追加、絞り込み、JSON バックアップ |\n\n```rust\nfn main() {\n    println!(\"Hello, Dev Toolbox!\");\n}\n```\n",
    }
}

impl Toolbox {
    // =========================================================================
    // Storage helpers (isolated in tests when storage_dir is None)
    // =========================================================================
    pub(crate) fn persist_file(&self, file_name: &str, content: &str) {
        if let Some(dir) = &self.storage_dir {
            let _ = save_local_text(dir, file_name, content);
        }
    }

    pub(crate) fn load_file(
        storage_dir: Option<&std::path::Path>,
        file_name: &str,
    ) -> Option<String> {
        storage_dir.and_then(|dir| load_local_text(dir, file_name))
    }

    // =========================================================================
    // 1. Notepad (multi-tab, line numbers, monospace, organize, import/export)
    // =========================================================================
    pub(crate) fn sync_notepad_from_editor(&mut self, cx: &mut Context<Self>) {
        if self.notepad.suppress_sync {
            return;
        }
        let val = self.notepad.editor.read(cx).value().to_string();
        if let Some(tab) = self.notepad.doc.active_tab_mut() {
            tab.text = val;
        }
        self.persist_file("notepad.json", &self.notepad.doc.to_json());
        cx.notify();
    }

    pub(crate) fn load_active_notepad_tab(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let text = self
            .notepad
            .doc
            .active_tab()
            .map(|t| t.text.clone())
            .unwrap_or_default();
        self.notepad.suppress_sync = true;
        self.notepad
            .editor
            .update(cx, |s, cx| s.set_value(text, w, cx));
        self.notepad.suppress_sync = false;
        self.persist_file("notepad.json", &self.notepad.doc.to_json());
        cx.notify();
    }

    pub(crate) fn notepad_select_tab(
        &mut self,
        idx: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.notepad.doc.tabs.get(idx) {
            self.notepad.doc.active_id = tab.id.clone();
            self.notepad.renaming = false;
            self.load_active_notepad_tab(w, cx);
        }
    }

    pub(crate) fn notepad_add_tab(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let next_num = self.notepad.doc.tabs.len() + 1;
        let id = format!("tab-{}", uuid_simple_id());
        self.notepad.doc.tabs.push(NoteTab {
            id: id.clone(),
            title: self.tr(format!("便签 {next_num}")),
            text: String::new(),
        });
        self.notepad.doc.active_id = id;
        self.notepad.renaming = false;
        self.load_active_notepad_tab(w, cx);
        self.error = false;
        self.status = format!("已新建标签「便签 {next_num}」");
        cx.notify();
    }

    pub(crate) fn notepad_close_tab(&mut self, idx: usize, w: &mut Window, cx: &mut Context<Self>) {
        if self.notepad.doc.tabs.len() <= 1 || idx >= self.notepad.doc.tabs.len() {
            return;
        }
        let removed = self.notepad.doc.tabs.remove(idx);
        if self.notepad.doc.active_id == removed.id {
            let next_idx = idx.min(self.notepad.doc.tabs.len() - 1);
            self.notepad.doc.active_id = self.notepad.doc.tabs[next_idx].id.clone();
        }
        self.notepad.renaming = false;
        self.load_active_notepad_tab(w, cx);
        self.error = false;
        self.status = "已关闭标签".into();
        cx.notify();
    }

    pub(crate) fn notepad_start_rename(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let current = self
            .notepad
            .doc
            .active_tab()
            .map(|t| t.title.clone())
            .unwrap_or_default();
        self.notepad
            .rename_input
            .update(cx, |s, cx| s.set_value(current, w, cx));
        self.notepad.renaming = true;
        cx.notify();
    }

    pub(crate) fn notepad_commit_rename(&mut self, cx: &mut Context<Self>) {
        let next = self
            .notepad
            .rename_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        if !next.is_empty() {
            if let Some(tab) = self.notepad.doc.active_tab_mut() {
                tab.title = next;
            }
            self.persist_file("notepad.json", &self.notepad.doc.to_json());
        }
        self.notepad.renaming = false;
        cx.notify();
    }

    pub(crate) fn notepad_apply_transform(
        &mut self,
        label: &str,
        f: impl FnOnce(&str) -> String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let raw = self.notepad.editor.read(cx).value().to_string();
        let next = f(&raw);
        if let Some(tab) = self.notepad.doc.active_tab_mut() {
            tab.text = next.clone();
        }
        self.notepad.suppress_sync = true;
        self.notepad
            .editor
            .update(cx, |s, cx| s.set_value(next, w, cx));
        self.notepad.suppress_sync = false;
        self.persist_file("notepad.json", &self.notepad.doc.to_json());
        self.error = false;
        self.status = format!("已完成：{label}");
        cx.notify();
    }

    pub(crate) fn import_text_file(
        &mut self,
        target: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                                this.status = "文件不能超过 20 MB".into();
                                cx.notify();
                                return;
                            }
                            Ok(_) => {}
                            Err(e) => {
                                this.error = true;
                                this.status = format!("读取文件失败：{e}");
                                cx.notify();
                                return;
                            }
                        }
                        match std::fs::read_to_string(&path) {
                            Ok(content) => match target {
                                "notepad" => {
                                    if let Some(tab) = this.notepad.doc.active_tab_mut() {
                                        tab.text = content.clone();
                                    }
                                    this.load_active_notepad_tab(w, cx);
                                    this.error = false;
                                    this.status = format!("已导入：{}", path.display());
                                }
                                "markdown" => {
                                    this.markdown
                                        .editor
                                        .update(cx, |s, cx| s.set_value(content, w, cx));
                                    this.sync_markdown(cx);
                                    this.error = false;
                                    this.status = format!("已导入 Markdown：{}", path.display());
                                }
                                "todo" => match TodoDoc::from_json(&content) {
                                    Ok(doc) => {
                                        this.todo.doc = doc;
                                        this.persist_file("todos.json", &this.todo.doc.to_json());
                                        this.error = false;
                                        this.status = format!(
                                            "已导入待办备份（{} 项）",
                                            this.todo.doc.tasks.len()
                                        );
                                    }
                                    Err(e) => {
                                        this.error = true;
                                        this.status = format!("导入待办备份失败：{e}");
                                    }
                                },
                                _ => {}
                            },
                            Err(e) => {
                                this.error = true;
                                this.status = format!("读取 UTF-8 文本失败：{e}");
                            }
                        }
                        cx.notify();
                    }
                }
            });
        }));
    }

    pub(crate) fn export_text_file(
        &mut self,
        default_name: &str,
        ext: &'static str,
        content: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.file_picker.is_some() {
            return;
        }
        let response = cx.prompt_for_new_path(std::path::Path::new(""), Some(default_name));
        self.file_picker = Some(cx.spawn_in(w, async move |view, cx| {
            let result = response.await;
            let _ = view.update_in(cx, move |this, _, cx| {
                this.file_picker = None;
                if let Ok(Ok(Some(mut path))) = result {
                    if path.extension().is_none() {
                        path.set_extension(ext);
                    }
                    match std::fs::write(&path, &content) {
                        Ok(()) => {
                            this.error = false;
                            this.status = format!("已导出：{}", path.display());
                        }
                        Err(e) => {
                            this.error = true;
                            this.status = format!("导出失败：{e}");
                        }
                    }
                    cx.notify();
                }
            });
        }));
    }

    pub(crate) fn render_notepad_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let tab_count = self.notepad.doc.tabs.len();
        let active_id = self.notepad.doc.active_id.as_str();
        let current_text = self.notepad.editor.read(cx).value().to_string();

        // Tab strip
        let mut tabs_bar = h_flex().gap_1().items_center().flex_wrap();
        for (i, tab) in self.notepad.doc.tabs.iter().enumerate() {
            let active = tab.id == active_id;
            let display_title = if tab.title.trim().is_empty() {
                self.tr(format!("便签 {}", i + 1))
            } else {
                tab.title.clone()
            };
            let mut pill = h_flex()
                .id(("notepad-tab", i))
                .px_2p5()
                .h(px(28.))
                .gap_1p5()
                .items_center()
                .rounded_md()
                .cursor_pointer()
                .border_1()
                .border_color(rgb(if active { p.green } else { p.line }))
                .bg(rgb(if active { p.green_soft } else { p.surface }))
                .text_xs()
                .text_color(rgb(if active { p.green } else { p.ink }))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.notepad_select_tab(i, w, cx);
                }))
                .child(display_title);
            if tab_count > 1 {
                pill = pill.child(
                    div()
                        .id(("notepad-tab-close", i))
                        .px_0p5()
                        .rounded_sm()
                        .text_color(rgb(p.muted))
                        .hover(|s| s.text_color(rgb(p.danger)))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.notepad_close_tab(i, w, cx);
                        }))
                        .child("×"),
                );
            }
            tabs_bar = tabs_bar.child(pill);
        }
        tabs_bar = tabs_bar
            .child(
                Button::new("notepad-add-tab")
                    .small()
                    .compact()
                    .outline()
                    .icon(Icon::new(assets::IconName::Plus).size(px(12.)))
                    .tooltip(self.tr("新建标签"))
                    .on_click(cx.listener(|this, _, w, cx| this.notepad_add_tab(w, cx))),
            )
            .child(
                Button::new("notepad-rename-btn")
                    .small()
                    .compact()
                    .ghost()
                    .icon(Icon::new(assets::IconName::Pencil).size(px(12.)))
                    .label(self.tr("重命名"))
                    .on_click(cx.listener(|this, _, w, cx| {
                        if this.notepad.renaming {
                            this.notepad_commit_rename(cx);
                        } else {
                            this.notepad_start_rename(w, cx);
                        }
                    })),
            );

        // Action toolbar
        let toolbar = h_flex()
            .gap_1()
            .flex_wrap()
            .items_center()
            .justify_between()
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .items_center()
                    .child(
                        Button::new("notepad-import")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Upload).size(px(13.)))
                            .label(self.tr("导入"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.import_text_file("notepad", w, cx)
                            })),
                    )
                    .child(
                        Button::new("notepad-export")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Download).size(px(13.)))
                            .label(self.tr("导出"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let title = this
                                    .notepad
                                    .doc
                                    .active_tab()
                                    .map(|t| t.title.clone())
                                    .unwrap_or_else(|| "notepad".into());
                                let content = this.notepad.editor.read(cx).value().to_string();
                                this.export_text_file(
                                    &format!("{title}.txt"),
                                    "txt",
                                    content,
                                    w,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.notepad.editor.read(cx).value().to_string();
                                this.copy_text(&text, "记事本内容", cx);
                            })),
                    )
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Trash).size(px(13.)))
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.notepad_apply_transform("已清空", |_| String::new(), w, cx);
                            })),
                    )
                    .child(div().w(px(1.)).h(px(14.)).mx_0p5().bg(rgb(p.line)))
                    .child(
                        Button::new("notepad-stamp")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("插入时间"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let stamp = notepad_now_stamp();
                                this.notepad_apply_transform(
                                    "插入时间",
                                    move |s| {
                                        if s.is_empty() {
                                            stamp
                                        } else if s.ends_with('\n') {
                                            format!("{s}{stamp}")
                                        } else {
                                            format!("{s}\n{stamp}")
                                        }
                                    },
                                    w,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("notepad-blank")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("去空行"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.notepad_apply_transform(
                                    "去除空行",
                                    notepad_remove_blank_lines,
                                    w,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("notepad-trim")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("去空格"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.notepad_apply_transform(
                                    "去除首尾空格",
                                    notepad_trim_lines,
                                    w,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("notepad-dedupe")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("行去重"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.notepad_apply_transform("行去重", notepad_dedupe_lines, w, cx);
                            })),
                    )
                    .child(
                        Button::new("notepad-sort")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("排序"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.notepad_apply_transform("按行排序", notepad_sort_lines, w, cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child({
                        let b = Button::new("notepad-lines")
                            .small()
                            .compact()
                            .icon(Icon::new(assets::IconName::ListOrdered).size(px(13.)))
                            .label(self.tr("行号"));
                        let b = if self.prefs.notepad_line_numbers {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, w, cx| {
                            this.prefs.notepad_line_numbers = !this.prefs.notepad_line_numbers;
                            let show = this.prefs.notepad_line_numbers;
                            this.notepad
                                .editor
                                .update(cx, |s, cx| s.set_line_number(show, w, cx));
                            this.save_prefs();
                            cx.notify();
                        }))
                    })
                    .child({
                        let b = Button::new("notepad-mono")
                            .small()
                            .compact()
                            .label(self.tr("等宽"));
                        let b = if self.prefs.notepad_mono {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.prefs.notepad_mono = !this.prefs.notepad_mono;
                            this.save_prefs();
                            cx.notify();
                        }))
                    }),
            );

        let mut root = v_flex().flex_1().min_h_0().gap_2p5().child(tabs_bar);

        if self.notepad.renaming {
            root = root.child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .w(px(240.))
                            .child(Input::new(&self.notepad.rename_input)),
                    )
                    .child(
                        Button::new("notepad-rename-ok")
                            .small()
                            .compact()
                            .primary()
                            .label(self.tr("确定"))
                            .on_click(cx.listener(|this, _, _, cx| this.notepad_commit_rename(cx))),
                    )
                    .child(
                        Button::new("notepad-rename-cancel")
                            .small()
                            .compact()
                            .ghost()
                            .label(self.tr("取消"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.notepad.renaming = false;
                                cx.notify();
                            })),
                    ),
            );
        }

        let font = if self.prefs.notepad_mono {
            "Consolas"
        } else {
            self.prefs.language.font_family()
        };

        root.child(
            v_flex()
                .flex_1()
                .min_h_0()
                .rounded_xl()
                .border_1()
                .border_color(rgb(p.line))
                .bg(rgb(p.surface))
                .overflow_hidden()
                .child(
                    div()
                        .px_2p5()
                        .py_1p5()
                        .bg(rgb(p.panel_bar))
                        .border_b_1()
                        .border_color(rgb(p.line))
                        .child(toolbar),
                )
                .child(
                    div().flex_1().min_h_0().child(
                        Editor::new(&self.notepad.editor)
                            .h_full()
                            .bordered(false)
                            .font_family(font),
                    ),
                )
                .child(
                    h_flex()
                        .px_3()
                        .py_1()
                        .justify_between()
                        .bg(rgb(p.panel_bar))
                        .border_t_1()
                        .border_color(rgb(p.line))
                        .text_xs()
                        .text_color(rgb(p.muted))
                        .child(text_stats(&current_text))
                        .child(self.tr("自动保存到本机")),
                ),
        )
        .into_any_element()
    }

    // =========================================================================
    // 2. Markdown Editor (split source + live native preview, import/export)
    // =========================================================================
    pub(crate) fn sync_markdown(&mut self, cx: &mut Context<Self>) {
        let src = self.markdown.editor.read(cx).value().to_string();
        self.markdown.blocks = parse_markdown(&src);
        self.persist_file("markdown.md", &src);
        cx.notify();
    }

    fn render_md_inlines(&self, inlines: &[MdInline]) -> AnyElement {
        let p = self.palette();
        let mut row = h_flex().flex_wrap().items_center().gap_0p5();
        for tok in inlines {
            match tok {
                MdInline::Text(t) => {
                    row = row.child(div().text_sm().text_color(rgb(p.ink)).child(t.clone()));
                }
                MdInline::Bold(t) => {
                    row = row.child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.ink))
                            .child(t.clone()),
                    );
                }
                MdInline::Italic(t) => {
                    row = row.child(
                        div()
                            .text_sm()
                            .italic()
                            .text_color(rgb(p.ink))
                            .child(t.clone()),
                    );
                }
                MdInline::Code(t) => {
                    row = row.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded_sm()
                            .bg(rgb(p.code_bg))
                            .border_1()
                            .border_color(rgb(p.line))
                            .font_family("Consolas")
                            .text_xs()
                            .text_color(rgb(p.green))
                            .child(t.clone()),
                    );
                }
                MdInline::Link { label, url } => {
                    row = row.child(
                        div()
                            .text_sm()
                            .text_color(rgb(p.green))
                            .underline()
                            .child(format!("{label} ({url})")),
                    );
                }
            }
        }
        row.into_any_element()
    }

    pub(crate) fn render_markdown_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let src = self.markdown.editor.read(cx).value().to_string();

        let toolbar = h_flex()
            .gap_1()
            .flex_wrap()
            .items_center()
            .justify_between()
            .child(
                h_flex()
                    .gap_1()
                    .flex_wrap()
                    .items_center()
                    .child(
                        Button::new("md-import")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Upload).size(px(13.)))
                            .label(self.tr("导入"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.import_text_file("markdown", w, cx)
                            })),
                    )
                    .child(
                        Button::new("md-export")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Download).size(px(13.)))
                            .label(self.tr("导出"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let content = this.markdown.editor.read(cx).value().to_string();
                                this.export_text_file("document.md", "md", content, w, cx);
                            })),
                    )
                    .child(
                        Button::new("copy")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Copy).size(px(13.)))
                            .label(self.tr("复制"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let text = this.markdown.editor.read(cx).value().to_string();
                                this.copy_text(&text, "Markdown 源码", cx);
                            })),
                    )
                    .child(
                        Button::new("md-sample")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Sparkles).size(px(13.)))
                            .label(self.tr("示例"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.markdown.editor.update(cx, |s, cx| {
                                    s.set_value(markdown_sample(this.prefs.language), w, cx)
                                });
                                this.sync_markdown(cx);
                                this.error = false;
                                this.status = "已填入 Markdown 示例".into();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("clear")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Trash).size(px(13.)))
                            .label(self.tr("清空"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.markdown
                                    .editor
                                    .update(cx, |s, cx| s.set_value("", w, cx));
                                this.sync_markdown(cx);
                                this.error = false;
                                this.status = "已清空".into();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.muted))
                            .child(text_stats(&src)),
                    )
                    .child({
                        let b = Button::new("md-preview-only")
                            .small()
                            .compact()
                            .icon(
                                Icon::new(if self.markdown.preview_only {
                                    assets::IconName::EyeOff
                                } else {
                                    assets::IconName::Eye
                                })
                                .size(px(13.)),
                            )
                            .label(self.tr(if self.markdown.preview_only {
                                "返回双栏"
                            } else {
                                "仅预览"
                            }));
                        let b = if self.markdown.preview_only {
                            b.primary()
                        } else {
                            b.outline()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.markdown.preview_only = !this.markdown.preview_only;
                            cx.notify();
                        }))
                    }),
            );

        let mut preview_list = v_flex()
            .id("md-preview-scroll")
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_2p5()
            .overflow_y_scroll()
            .track_scroll(&self.markdown.scroll)
            .vertical_scrollbar(&self.markdown.scroll);

        if self.markdown.blocks.is_empty() {
            preview_list = preview_list.child(
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.tr("在左侧输入 Markdown，右侧实时预览排版效果")),
            );
        } else {
            for block in &self.markdown.blocks {
                match block {
                    MdBlock::Heading { level, spans } => {
                        let sz = match level {
                            1 => px(22.),
                            2 => px(18.),
                            3 => px(16.),
                            _ => px(14.),
                        };
                        let plain: String = spans
                            .iter()
                            .map(|s| match s {
                                MdInline::Text(t)
                                | MdInline::Bold(t)
                                | MdInline::Italic(t)
                                | MdInline::Code(t) => t.as_str(),
                                MdInline::Link { label, .. } => label.as_str(),
                            })
                            .collect();
                        let mut el = div()
                            .text_size(sz)
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(p.ink))
                            .child(plain);
                        if *level <= 2 {
                            el = el.pb_1().border_b_1().border_color(rgb(p.line));
                        }
                        preview_list = preview_list.child(el);
                    }
                    MdBlock::Paragraph(inlines) => {
                        preview_list = preview_list.child(self.render_md_inlines(inlines));
                    }
                    MdBlock::CodeBlock { lang, code } => {
                        let mut box_el = v_flex()
                            .p_3()
                            .gap_1()
                            .rounded_lg()
                            .bg(rgb(p.code_bg))
                            .border_1()
                            .border_color(rgb(p.line));
                        if !lang.is_empty() {
                            box_el = box_el.child(
                                div().text_xs().text_color(rgb(p.muted)).child(lang.clone()),
                            );
                        }
                        box_el = box_el.child(
                            div()
                                .font_family("Consolas")
                                .text_xs()
                                .text_color(rgb(p.ink))
                                .child(code.clone()),
                        );
                        preview_list = preview_list.child(box_el);
                    }
                    MdBlock::Quote(lines) => {
                        let mut q = v_flex()
                            .pl_3()
                            .py_1p5()
                            .gap_1()
                            .border_l_2()
                            .border_color(rgb(p.green))
                            .bg(rgb(p.raised))
                            .rounded_r_md();
                        for spans in lines {
                            q = q.child(self.render_md_inlines(spans));
                        }
                        preview_list = preview_list.child(q);
                    }
                    MdBlock::List { ordered, items } => {
                        let mut ul = v_flex().gap_1().pl_2();
                        for (idx, item) in items.iter().enumerate() {
                            let bullet = if *ordered {
                                format!("{}.", idx + 1)
                            } else {
                                "•".into()
                            };
                            ul = ul.child(
                                h_flex()
                                    .gap_2()
                                    .items_start()
                                    .child(div().text_sm().text_color(rgb(p.green)).child(bullet))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(self.render_md_inlines(item)),
                                    ),
                            );
                        }
                        preview_list = preview_list.child(ul);
                    }
                    MdBlock::Table { headers, rows } => {
                        let mut tbl = v_flex()
                            .rounded_lg()
                            .border_1()
                            .border_color(rgb(p.line))
                            .overflow_hidden();
                        let mut hdr = h_flex()
                            .bg(rgb(p.panel_bar))
                            .border_b_1()
                            .border_color(rgb(p.line));
                        for h in headers {
                            hdr = hdr.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px_2p5()
                                    .py_1p5()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(p.ink))
                                    .child(h.clone()),
                            );
                        }
                        tbl = tbl.child(hdr);
                        for r in rows {
                            let mut tr = h_flex().border_b_1().border_color(rgb(p.line_subtle));
                            for cell in r {
                                tr = tr.child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px_2p5()
                                        .py_1p5()
                                        .text_xs()
                                        .text_color(rgb(p.ink))
                                        .child(cell.clone()),
                                );
                            }
                            tbl = tbl.child(tr);
                        }
                        preview_list = preview_list.child(tbl);
                    }
                    MdBlock::Rule => {
                        preview_list = preview_list.child(div().h(px(1.)).bg(rgb(p.line)));
                    }
                }
            }
        }

        let preview_pane = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .rounded_xl()
            .border_1()
            .border_color(rgb(p.line))
            .bg(rgb(p.surface))
            .overflow_hidden()
            .child(preview_list);

        let body: AnyElement = if self.markdown.preview_only {
            preview_pane.into_any_element()
        } else {
            let source_pane = div()
                .flex_1()
                .min_w_0()
                .h_full()
                .rounded_xl()
                .border_1()
                .border_color(rgb(p.line))
                .bg(rgb(p.surface))
                .overflow_hidden()
                .child(
                    Textarea::new(&self.markdown.editor)
                        .h_full()
                        .bordered(false),
                );
            h_flex()
                .flex_1()
                .min_h_0()
                .gap_3()
                .child(source_pane)
                .child(preview_pane)
                .into_any_element()
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2p5()
            .child(toolbar)
            .child(body)
            .into_any_element()
    }

    // =========================================================================
    // 3. To-Do List (quick Enter composer, filters, timestamps, backup JSON)
    // =========================================================================
    pub(crate) fn todo_add_from_input(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let text = self.todo.composer.read(cx).value().to_string();
        match self.todo.doc.add(&text) {
            Ok(()) => {
                self.todo
                    .composer
                    .update(cx, |s, cx| s.set_value("", w, cx));
                self.persist_file("todos.json", &self.todo.doc.to_json());
                self.error = false;
                self.status = "已添加待办".into();
                cx.notify();
            }
            Err(e) => {
                if !text.trim().is_empty() {
                    self.error = true;
                    self.status = e.to_string();
                    cx.notify();
                }
            }
        }
    }

    pub(crate) fn todo_commit_edit(&mut self, cx: &mut Context<Self>) {
        let Some(edit_id) = self.todo.editing_id.take() else {
            return;
        };
        let next = self.todo.edit_input.read(cx).value().trim().to_string();
        if !next.is_empty() {
            if let Some(item) = self.todo.doc.tasks.iter_mut().find(|x| x.id == edit_id) {
                item.text = next;
            }
            self.persist_file("todos.json", &self.todo.doc.to_json());
        }
        cx.notify();
    }

    pub(crate) fn render_todo_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.palette();
        let total = self.todo.doc.tasks.len();
        let done_count = self.todo.doc.tasks.iter().filter(|x| x.done).count();
        let open_count = total - done_count;

        let filter_bar = h_flex()
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap_2()
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child({
                        let b = Button::new("todo-filter-all")
                            .small()
                            .compact()
                            .label(self.tr(format!("全部 ({total})")));
                        let b = if self.todo.filter == TodoFilter::All {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.todo.filter = TodoFilter::All;
                            cx.notify();
                        }))
                    })
                    .child({
                        let b = Button::new("todo-filter-open")
                            .small()
                            .compact()
                            .label(self.tr(format!("未完成 ({open_count})")));
                        let b = if self.todo.filter == TodoFilter::Active {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.todo.filter = TodoFilter::Active;
                            cx.notify();
                        }))
                    })
                    .child({
                        let b = Button::new("todo-filter-done")
                            .small()
                            .compact()
                            .label(self.tr(format!("已完成 ({done_count})")));
                        let b = if self.todo.filter == TodoFilter::Done {
                            b.primary()
                        } else {
                            b.ghost()
                        };
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.todo.filter = TodoFilter::Done;
                            cx.notify();
                        }))
                    }),
            )
            .child(
                h_flex()
                    .gap_1()
                    .items_center()
                    .child(
                        Button::new("todo-clear-done")
                            .small()
                            .compact()
                            .ghost()
                            .disabled(done_count == 0)
                            .label(self.tr("清理已完成"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.todo.doc.tasks.retain(|x| !x.done);
                                this.persist_file("todos.json", &this.todo.doc.to_json());
                                this.error = false;
                                this.status = "已清理已完成项".into();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("todo-import")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Upload).size(px(13.)))
                            .label(self.tr("导入"))
                            .on_click(
                                cx.listener(|this, _, w, cx| this.import_text_file("todo", w, cx)),
                            ),
                    )
                    .child(
                        Button::new("todo-export")
                            .small()
                            .compact()
                            .ghost()
                            .icon(Icon::new(assets::IconName::Download).size(px(13.)))
                            .label(self.tr("导出"))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let json = this.todo.doc.to_json();
                                this.export_text_file("todos-backup.json", "json", json, w, cx);
                            })),
                    ),
            );

        let visible: Vec<_> = self
            .todo
            .doc
            .tasks
            .iter()
            .filter(|item| match self.todo.filter {
                TodoFilter::All => true,
                TodoFilter::Active => !item.done,
                TodoFilter::Done => item.done,
            })
            .cloned()
            .collect();

        let mut list = v_flex()
            .id("todo-scroll")
            .flex_1()
            .min_h_0()
            .p_3()
            .gap_1p5()
            .overflow_y_scroll()
            .track_scroll(&self.todo.scroll)
            .vertical_scrollbar(&self.todo.scroll);

        if visible.is_empty() {
            list = list.child(
                div()
                    .p_6()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.tr("暂无待办事项，在下方输入框输入内容后按回车即可添加。")),
            );
        } else {
            for (idx, item) in visible.into_iter().enumerate() {
                let id_toggle = item.id.clone();
                let id_edit = item.id.clone();
                let id_del = item.id.clone();
                let is_editing = self.todo.editing_id.as_deref() == Some(item.id.as_str());
                let text_for_edit = item.text.clone();

                let mut row = h_flex()
                    .px_3()
                    .py_2()
                    .gap_2p5()
                    .items_center()
                    .justify_between()
                    .rounded_lg()
                    .bg(rgb(p.raised))
                    .border_1()
                    .border_color(rgb(p.line));

                if is_editing {
                    row = row
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&self.todo.edit_input)),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .child(
                                    Button::new(("todo-save", idx))
                                        .small()
                                        .compact()
                                        .primary()
                                        .icon(Icon::new(assets::IconName::Check).size(px(12.)))
                                        .label(self.tr("保存"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.todo_commit_edit(cx);
                                        })),
                                )
                                .child(
                                    Button::new(("todo-cancel", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .label(self.tr("取消"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.todo.editing_id = None;
                                            cx.notify();
                                        })),
                                ),
                        );
                } else {
                    let mut label = div()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .text_color(rgb(if item.done { p.muted } else { p.ink }))
                        .child(item.text.clone());
                    if item.done {
                        label = label.line_through();
                    }
                    row = row
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_2()
                                .items_center()
                                .child(
                                    Checkbox::new(("todo-chk", idx))
                                        .checked(item.done)
                                        .on_click(cx.listener(
                                            move |this, checked: &bool, _, cx| {
                                                if let Some(it) = this
                                                    .todo
                                                    .doc
                                                    .tasks
                                                    .iter_mut()
                                                    .find(|x| x.id == id_toggle)
                                                {
                                                    it.done = *checked;
                                                }
                                                this.persist_file(
                                                    "todos.json",
                                                    &this.todo.doc.to_json(),
                                                );
                                                cx.notify();
                                            },
                                        )),
                                )
                                .child(label),
                        )
                        .child(
                            h_flex()
                                .gap_1p5()
                                .items_center()
                                .flex_shrink_0()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(p.muted))
                                        .child(item.created_short()),
                                )
                                .child(
                                    Button::new(("todo-edit", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .icon(Icon::new(assets::IconName::Pencil).size(px(12.)))
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.todo.editing_id = Some(id_edit.clone());
                                            this.todo.edit_input.update(cx, |s, cx| {
                                                s.set_value(text_for_edit.clone(), w, cx)
                                            });
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new(("todo-del", idx))
                                        .small()
                                        .compact()
                                        .ghost()
                                        .icon(Icon::new(assets::IconName::X).size(px(12.)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.todo.doc.tasks.retain(|x| x.id != id_del);
                                            this.persist_file(
                                                "todos.json",
                                                &this.todo.doc.to_json(),
                                            );
                                            cx.notify();
                                        })),
                                ),
                        );
                }

                list = list.child(row);
            }
        }

        let composer = h_flex()
            .gap_2()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.todo.composer)),
            )
            .child(
                Button::new("todo-add")
                    .primary()
                    .icon(Icon::new(assets::IconName::Plus).size(px(14.)))
                    .label(self.tr("添加"))
                    .on_click(cx.listener(|this, _, w, cx| this.todo_add_from_input(w, cx))),
            );

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_2p5()
            .child(filter_bar)
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .rounded_xl()
                    .border_1()
                    .border_color(rgb(p.line))
                    .bg(rgb(p.surface))
                    .overflow_hidden()
                    .child(list),
            )
            .child(composer)
            .into_any_element()
    }
}

fn uuid_simple_id() -> String {
    toolbox_core::generate_batch(toolbox_core::GenOptions {
        kind: toolbox_core::GenKind::UuidV4,
        count: 1,
        length: 8,
        uppercase: false,
        no_hyphens: true,
    })
}

pub(crate) fn initial_notepad_doc(storage_dir: Option<&std::path::Path>) -> NotepadDoc {
    Toolbox::load_file(storage_dir, "notepad.json")
        .and_then(|s| NotepadDoc::from_json(&s).ok())
        .unwrap_or_default()
}

pub(crate) fn initial_markdown_text(
    storage_dir: Option<&std::path::Path>,
    language: toolbox_core::Language,
) -> String {
    Toolbox::load_file(storage_dir, "markdown.md")
        .unwrap_or_else(|| markdown_sample(language).to_string())
}

pub(crate) fn initial_todo_doc(storage_dir: Option<&std::path::Path>) -> TodoDoc {
    Toolbox::load_file(storage_dir, "todos.json")
        .and_then(|s| TodoDoc::from_json(&s).ok())
        .unwrap_or_else(|| {
            let mut doc = TodoDoc::default();
            let _ = doc.add("尝试按回车快速新增一条待办");
            doc
        })
}
