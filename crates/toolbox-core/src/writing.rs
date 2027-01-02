use anyhow::{bail, Result};
use chrono::{DateTime, Local, Utc};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const MAX_NOTE_TABS: usize = 20;
pub const MAX_TODO_ITEMS: usize = 1000;
pub const MAX_TODO_CHARS: usize = 500;
pub const MAX_LOCAL_DRAFT_BYTES: usize = 1024 * 1024;

// =========================================================================
// App preferences & local storage directory
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct AppPrefs {
    pub language: crate::Language,
    pub dark_mode: bool,
    pub notepad_line_numbers: bool,
    pub notepad_mono: bool,
}

impl AppPrefs {
    pub fn default_prefs() -> Self {
        Self {
            language: crate::Language::Chinese,
            dark_mode: false,
            notepad_line_numbers: true,
            notepad_mono: false,
        }
    }

    pub fn from_json(raw: &str) -> Self {
        let mut p = Self::default_prefs();
        if let Ok(v) = serde_json::from_str::<Value>(raw) {
            if let Some(code) = v.get("language").and_then(Value::as_str) {
                p.language = crate::Language::from_code(code);
            }
            if let Some(b) = v.get("darkMode").and_then(|x| x.as_bool()) {
                p.dark_mode = b;
            }
            if let Some(b) = v.get("notepadLineNumbers").and_then(|x| x.as_bool()) {
                p.notepad_line_numbers = b;
            }
            if let Some(b) = v.get("notepadMono").and_then(|x| x.as_bool()) {
                p.notepad_mono = b;
            }
        }
        p
    }

    pub fn to_json(&self) -> String {
        json!({
            "language": self.language.code(),
            "darkMode": self.dark_mode,
            "notepadLineNumbers": self.notepad_line_numbers,
            "notepadMono": self.notepad_mono,
        })
        .to_string()
    }
}

pub fn app_data_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LOCALAPPDATA") {
        if !dir.trim().is_empty() {
            return Some(PathBuf::from(dir).join("DevToolbox"));
        }
    }
    if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
        if !dir.trim().is_empty() {
            return Some(PathBuf::from(dir).join("dev-toolbox"));
        }
    }
    std::env::var("HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|h| PathBuf::from(h).join(".dev-toolbox"))
}

pub fn load_local_text(dir: &Path, filename: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(filename)).ok()
}

pub fn save_local_text(dir: &Path, filename: &str, content: &str) -> Result<()> {
    if content.len() > MAX_LOCAL_DRAFT_BYTES {
        bail!("本地数据超过 1 MiB 上限");
    }
    std::fs::create_dir_all(dir)?;
    let path = dir.join(filename);
    let tmp = dir.join(format!("{filename}.tmp"));
    std::fs::write(&tmp, content.as_bytes())?;
    let _ = std::fs::remove_file(&path);
    std::fs::rename(&tmp, &path).or_else(|_| std::fs::write(&path, content.as_bytes()))?;
    Ok(())
}

// =========================================================================
// Notepad multi-tab model & text-cleanup helpers
// =========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteTab {
    pub id: String,
    pub title: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotepadDoc {
    pub active_id: String,
    pub tabs: Vec<NoteTab>,
}

impl Default for NotepadDoc {
    fn default() -> Self {
        Self {
            active_id: "default".into(),
            tabs: vec![NoteTab {
                id: "default".into(),
                title: String::new(),
                text: String::new(),
            }],
        }
    }
}

impl NotepadDoc {
    pub fn active_tab(&self) -> Option<&NoteTab> {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_id)
            .or_else(|| self.tabs.first())
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut NoteTab> {
        let idx = self
            .tabs
            .iter()
            .position(|t| t.id == self.active_id)
            .unwrap_or(0);
        self.tabs.get_mut(idx)
    }

    pub fn from_json(raw: &str) -> Result<Self> {
        let v: Value = serde_json::from_str(raw)?;
        if let Some(arr) = v.get("tabs").and_then(|x| x.as_array()) {
            if arr.is_empty() || arr.len() > MAX_NOTE_TABS {
                bail!("无效的记事本数据");
            }
            let mut tabs = Vec::with_capacity(arr.len());
            let mut seen = HashSet::new();
            for item in arr {
                let id = item
                    .get("id")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty() && s.len() <= 100)
                    .ok_or_else(|| anyhow::anyhow!("无效的标签 ID"))?;
                if !seen.insert(id.to_string()) {
                    bail!("重复的标签 ID");
                }
                let title = item
                    .get("title")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .chars()
                    .take(100)
                    .collect();
                let text = item
                    .get("text")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                tabs.push(NoteTab {
                    id: id.to_string(),
                    title,
                    text,
                });
            }
            let active_id = v
                .get("activeId")
                .and_then(|x| x.as_str())
                .filter(|id| seen.contains(*id))
                .map(str::to_string)
                .unwrap_or_else(|| tabs[0].id.clone());
            return Ok(Self { active_id, tabs });
        }
        if let Some(text) = v.get("text").and_then(|x| x.as_str()) {
            let title = v
                .get("title")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            return Ok(Self {
                active_id: "default".into(),
                tabs: vec![NoteTab {
                    id: "default".into(),
                    title,
                    text: text.to_string(),
                }],
            });
        }
        bail!("无法解析记事本草稿")
    }

    pub fn to_json(&self) -> String {
        let tabs: Vec<Value> = self
            .tabs
            .iter()
            .map(|t| json!({ "id": t.id, "title": t.title, "text": t.text }))
            .collect();
        json!({
            "version": 2,
            "activeId": self.active_id,
            "tabs": tabs,
        })
        .to_string()
    }
}

pub fn notepad_now_stamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M").to_string()
}

pub fn notepad_remove_blank_lines(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn notepad_trim_lines(text: &str) -> String {
    text.lines()
        .map(|l| l.trim())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn notepad_dedupe_lines(text: &str) -> String {
    let mut seen = HashSet::new();
    text.lines()
        .filter(|l| seen.insert(*l))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn notepad_sort_lines(text: &str) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort_unstable();
    lines.join("\n")
}

// =========================================================================
// Todo list model & JSON backup compatible with Web format
// =========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodoFilter {
    All,
    Active,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodoItem {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub created_at: Option<String>,
}

impl TodoItem {
    pub fn created_short(&self) -> String {
        let Some(raw) = self.created_at.as_deref() else {
            return "—".into();
        };
        DateTime::parse_from_rfc3339(raw)
            .map(|dt| dt.with_timezone(&Local).format("%m/%d %H:%M").to_string())
            .unwrap_or_else(|_| "—".into())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TodoDoc {
    pub tasks: Vec<TodoItem>,
}

impl TodoDoc {
    pub fn add(&mut self, raw_text: &str) -> Result<()> {
        let text = raw_text.trim();
        if text.is_empty() {
            bail!("待办内容不能为空");
        }
        if text.chars().count() > MAX_TODO_CHARS {
            bail!("单条待办不能超过 {MAX_TODO_CHARS} 字符");
        }
        if self.tasks.len() >= MAX_TODO_ITEMS {
            bail!("最多保存 {MAX_TODO_ITEMS} 条待办");
        }
        self.tasks.insert(
            0,
            TodoItem {
                id: uuid::Uuid::new_v4().to_string(),
                text: text.to_string(),
                done: false,
                created_at: Some(Utc::now().to_rfc3339()),
            },
        );
        Ok(())
    }

    pub fn from_json(raw: &str) -> Result<Self> {
        let v: Value = serde_json::from_str(raw)?;
        let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(0);
        if version != 1 {
            bail!("不支持的待办备份版本");
        }
        let arr = v
            .get("tasks")
            .and_then(|x| x.as_array())
            .ok_or_else(|| anyhow::anyhow!("备份缺少 tasks 字段"))?;
        if arr.len() > MAX_TODO_ITEMS {
            bail!("待办数量超过 {MAX_TODO_ITEMS} 上限");
        }
        let mut seen = HashSet::new();
        let mut tasks = Vec::with_capacity(arr.len());
        for item in arr {
            let id = item
                .get("id")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty() && s.len() <= 100)
                .ok_or_else(|| anyhow::anyhow!("待办项缺少有效 ID"))?;
            if !seen.insert(id.to_string()) {
                bail!("备份包含重复待办 ID");
            }
            let text = item
                .get("text")
                .and_then(|x| x.as_str())
                .filter(|s| !s.trim().is_empty() && s.chars().count() <= MAX_TODO_CHARS)
                .ok_or_else(|| anyhow::anyhow!("待办内容无效"))?;
            let done = item
                .get("done")
                .and_then(|x| x.as_bool())
                .ok_or_else(|| anyhow::anyhow!("待办状态无效"))?;
            let created_at = item
                .get("createdAt")
                .and_then(|x| x.as_str())
                .map(str::to_string);
            tasks.push(TodoItem {
                id: id.to_string(),
                text: text.to_string(),
                done,
                created_at,
            });
        }
        Ok(Self { tasks })
    }

    pub fn to_json(&self) -> String {
        let tasks: Vec<Value> = self
            .tasks
            .iter()
            .map(|t| {
                let mut obj = serde_json::Map::new();
                obj.insert("id".into(), Value::String(t.id.clone()));
                obj.insert("text".into(), Value::String(t.text.clone()));
                obj.insert("done".into(), Value::Bool(t.done));
                if let Some(ts) = &t.created_at {
                    obj.insert("createdAt".into(), Value::String(ts.clone()));
                }
                Value::Object(obj)
            })
            .collect();
        serde_json::to_string_pretty(&json!({
            "version": 1,
            "tasks": tasks,
            "draft": "",
            "edit": Value::Null,
        }))
        .unwrap_or_else(|_| "{}".into())
    }
}

// =========================================================================
// Lightweight offline Markdown AST parser (no extra crate dependencies)
// =========================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MdInline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { label: String, url: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MdBlock {
    Heading {
        level: u8,
        spans: Vec<MdInline>,
    },
    Paragraph(Vec<MdInline>),
    CodeBlock {
        lang: String,
        code: String,
    },
    Quote(Vec<Vec<MdInline>>),
    List {
        ordered: bool,
        items: Vec<Vec<MdInline>>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Rule,
}

pub fn parse_inline_md(input: &str) -> Vec<MdInline> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0;

    let flush = |buf: &mut String, out: &mut Vec<MdInline>| {
        if !buf.is_empty() {
            out.push(MdInline::Text(std::mem::take(buf)));
        }
    };

    while i < n {
        // Inline code: `...`
        if chars[i] == '`' {
            if let Some(end) = ((i + 1)..n).find(|&j| chars[j] == '`') {
                flush(&mut buf, &mut out);
                let code: String = chars[(i + 1)..end].iter().collect();
                out.push(MdInline::Code(code));
                i = end + 1;
                continue;
            }
        }
        // Bold: **...**
        if i + 1 < n && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end) =
                ((i + 2)..n.saturating_sub(1)).find(|&j| chars[j] == '*' && chars[j + 1] == '*')
            {
                if end > i + 2 {
                    flush(&mut buf, &mut out);
                    let text: String = chars[(i + 2)..end].iter().collect();
                    out.push(MdInline::Bold(text));
                    i = end + 2;
                    continue;
                }
            }
        }
        // Italic: *...*
        if chars[i] == '*' {
            if let Some(end) = ((i + 1)..n).find(|&j| chars[j] == '*') {
                if end > i + 1 {
                    flush(&mut buf, &mut out);
                    let text: String = chars[(i + 1)..end].iter().collect();
                    out.push(MdInline::Italic(text));
                    i = end + 1;
                    continue;
                }
            }
        }
        // Link: [label](url)
        if chars[i] == '[' {
            if let Some(mid) = ((i + 1)..n).find(|&j| chars[j] == ']') {
                if mid + 1 < n && chars[mid + 1] == '(' {
                    if let Some(end) = ((mid + 2)..n).find(|&j| chars[j] == ')') {
                        flush(&mut buf, &mut out);
                        let label: String = chars[(i + 1)..mid].iter().collect();
                        let url: String = chars[(mid + 2)..end].iter().collect();
                        out.push(MdInline::Link { label, url });
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut out);
    out
}

fn split_table_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_matches('|');
    trimmed
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect()
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return false;
    }
    let cells = split_table_row(trimmed);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let s = c.trim();
            !s.is_empty()
                && s.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
                && s.contains('-')
        })
}

fn is_rule(line: &str) -> bool {
    let t = line.trim();
    if t.len() < 3 {
        return false;
    }
    let mut non_space = t.chars().filter(|c| !c.is_whitespace());
    let Some(first) = non_space.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_')
        && t.chars().filter(|c| *c == first).count() >= 3
        && t.chars().all(|c| c == first || c.is_whitespace())
}

fn strip_ordered_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let digits = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && trimmed.len() > digits + 1 {
        let rest = &trimmed[digits..];
        if let Some(after) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(after);
        }
    }
    None
}

fn strip_unordered_prefix(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
}

pub fn parse_markdown(source: &str) -> Vec<MdBlock> {
    let lines: Vec<&str> = source.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Fenced code block
        if let Some(fence_rest) = trimmed.strip_prefix("```") {
            let lang = fence_rest.trim().to_string();
            i += 1;
            let mut code_lines = Vec::new();
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code_lines.push(lines[i]);
                i += 1;
            }
            if i < lines.len() {
                i += 1;
            }
            blocks.push(MdBlock::CodeBlock {
                lang,
                code: code_lines.join("\n"),
            });
            continue;
        }

        // Horizontal rule
        if is_rule(trimmed) {
            blocks.push(MdBlock::Rule);
            i += 1;
            continue;
        }

        // ATX Heading
        let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
        if (1..=6).contains(&hashes) && trimmed.as_bytes().get(hashes) == Some(&b' ') {
            let title = trimmed[(hashes + 1)..].trim();
            blocks.push(MdBlock::Heading {
                level: hashes as u8,
                spans: parse_inline_md(title),
            });
            i += 1;
            continue;
        }

        // Blockquote
        if trimmed.starts_with('>') {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix('>') {
                    quote_lines.push(parse_inline_md(rest.trim_start()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MdBlock::Quote(quote_lines));
            continue;
        }

        // GFM Table
        if trimmed.contains('|') && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
            let headers = split_table_row(trimmed);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().contains('|') && !lines[i].trim().is_empty() {
                rows.push(split_table_row(lines[i]));
                i += 1;
            }
            blocks.push(MdBlock::Table { headers, rows });
            continue;
        }

        // Unordered list
        if strip_unordered_prefix(line).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                if let Some(rest) = strip_unordered_prefix(lines[i]) {
                    items.push(parse_inline_md(rest.trim()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MdBlock::List {
                ordered: false,
                items,
            });
            continue;
        }

        // Ordered list
        if strip_ordered_prefix(line).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                if let Some(rest) = strip_ordered_prefix(lines[i]) {
                    items.push(parse_inline_md(rest.trim()));
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(MdBlock::List {
                ordered: true,
                items,
            });
            continue;
        }

        // Paragraph
        let mut para = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t.starts_with("```")
                || t.starts_with('>')
                || is_rule(t)
                || strip_unordered_prefix(lines[i]).is_some()
                || strip_ordered_prefix(lines[i]).is_some()
                || ((1..=6).contains(&t.bytes().take_while(|&b| b == b'#').count())
                    && t.as_bytes()
                        .get(t.bytes().take_while(|&b| b == b'#').count())
                        == Some(&b' '))
            {
                break;
            }
            if t.contains('|') && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
                break;
            }
            para.push(t);
            i += 1;
        }
        blocks.push(MdBlock::Paragraph(parse_inline_md(&para.join(" "))));
    }

    blocks
}
