use anyhow::{bail, Result};
pub use serde_json::Value as JsonValue;
use std::collections::{HashMap, HashSet};

pub fn json(input: &str, compact: bool) -> Result<String> {
    let v = parse_json(input, true)?;
    json_format(&v, compact, false)
}

fn unescape_json_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn format_json_error(err: &serde_json::Error) -> anyhow::Error {
    anyhow::anyhow!("第 {} 行第 {} 列：{err}", err.line(), err.column())
}

/// Parse JSON input. When `keep_escapes` is false, also unwraps stringified JSON
/// and unescapes raw `\"` sequences copied from code or logs.
pub fn parse_json(input: &str, keep_escapes: bool) -> Result<JsonValue> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("请输入 JSON 内容");
    }
    match serde_json::from_str::<JsonValue>(trimmed) {
        Ok(mut value) => {
            if !keep_escapes {
                for _ in 0..4 {
                    if let JsonValue::String(inner) = &value {
                        if let Ok(parsed) = serde_json::from_str::<JsonValue>(inner.trim()) {
                            value = parsed;
                            continue;
                        }
                    }
                    break;
                }
                value = unwrap_nested_json_strings(value, 0);
            }
            Ok(value)
        }
        Err(first_err) => {
            if !keep_escapes {
                let candidate = unescape_json_text(trimmed);
                let candidate = candidate.trim();
                let unwrapped = candidate
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .unwrap_or(candidate);
                if let Ok(value) = serde_json::from_str::<JsonValue>(candidate) {
                    return Ok(unwrap_nested_json_strings(value, 0));
                }
                if let Ok(value) = serde_json::from_str::<JsonValue>(unwrapped) {
                    return Ok(unwrap_nested_json_strings(value, 0));
                }
            }
            Err(format_json_error(&first_err))
        }
    }
}

fn unwrap_nested_json_strings(value: JsonValue, depth: usize) -> JsonValue {
    if depth >= 6 {
        return value;
    }
    match value {
        JsonValue::Object(map) => JsonValue::Object(
            map.into_iter()
                .map(|(k, v)| (k, unwrap_nested_json_strings(v, depth + 1)))
                .collect(),
        ),
        JsonValue::Array(arr) => JsonValue::Array(
            arr.into_iter()
                .map(|v| unwrap_nested_json_strings(v, depth + 1))
                .collect(),
        ),
        JsonValue::String(s) => {
            let t = s.trim();
            if (t.starts_with('{') && t.ends_with('}')) || (t.starts_with('[') && t.ends_with(']'))
            {
                if let Ok(parsed) = serde_json::from_str::<JsonValue>(t) {
                    return unwrap_nested_json_strings(parsed, depth + 1);
                }
            }
            JsonValue::String(s)
        }
        other => other,
    }
}

pub fn sort_json_value(value: &JsonValue) -> JsonValue {
    match value {
        JsonValue::Object(map) => {
            let mut entries: Vec<(&String, &JsonValue)> = map.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(b.0));
            let mut sorted = serde_json::Map::with_capacity(entries.len());
            for (k, v) in entries {
                sorted.insert(k.clone(), sort_json_value(v));
            }
            JsonValue::Object(sorted)
        }
        JsonValue::Array(arr) => JsonValue::Array(arr.iter().map(sort_json_value).collect()),
        other => other.clone(),
    }
}

pub fn json_format(value: &JsonValue, compact: bool, sort_keys: bool) -> Result<String> {
    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    Ok(if compact {
        serde_json::to_string(target)?
    } else {
        serde_json::to_string_pretty(target)?
    })
}

pub fn json_escape(value: &JsonValue, compact: bool, sort_keys: bool) -> Result<String> {
    let raw = json_format(value, compact, sort_keys)?;
    Ok(serde_json::to_string(&raw)?)
}

pub fn json_to_yaml(value: &JsonValue, sort_keys: bool) -> Result<String> {
    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    Ok(serde_yaml::to_string(target)?)
}

pub fn yaml_to_json(input: &str) -> Result<String> {
    let value: JsonValue = serde_yaml::from_str(input.trim())?;
    Ok(serde_json::to_string_pretty(&value)?)
}

pub fn json_to_toml(value: &JsonValue, sort_keys: bool) -> Result<String> {
    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    let toml_val: toml::Value = serde_json::from_value(target.clone())
        .map_err(|e| anyhow::anyhow!("无法转为 TOML（TOML 根节点需为对象且不支持 null）：{e}"))?;
    toml::to_string_pretty(&toml_val)
        .map_err(|e| anyhow::anyhow!("TOML 序列化失败（TOML 不支持 null 值）：{e}"))
}

pub fn toml_to_json(input: &str) -> Result<String> {
    let toml_val: toml::Value = toml::from_str(input.trim())?;
    let json_val = serde_json::to_value(toml_val)?;
    Ok(serde_json::to_string_pretty(&json_val)?)
}

fn xml_escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_tag_name(raw: &str) -> String {
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        let valid = if i == 0 {
            ch.is_ascii_alphabetic() || ch == '_'
        } else {
            ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.')
        };
        if valid {
            out.push(ch);
        } else if i == 0 {
            out.push('_');
            if ch.is_ascii_alphanumeric() {
                out.push(ch);
            }
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        "item".into()
    } else {
        out
    }
}

pub fn json_to_xml(value: &JsonValue, sort_keys: bool) -> String {
    fn write_node(tag: &str, v: &JsonValue, depth: usize, out: &mut String) {
        let indent = "  ".repeat(depth);
        let safe_tag = xml_tag_name(tag);
        match v {
            JsonValue::Null => out.push_str(&format!("{indent}<{safe_tag} />\n")),
            JsonValue::Bool(b) => out.push_str(&format!("{indent}<{safe_tag}>{b}</{safe_tag}>\n")),
            JsonValue::Number(n) => {
                out.push_str(&format!("{indent}<{safe_tag}>{n}</{safe_tag}>\n"))
            }
            JsonValue::String(s) => out.push_str(&format!(
                "{indent}<{safe_tag}>{}</{safe_tag}>\n",
                xml_escape_text(s)
            )),
            JsonValue::Array(items) => {
                if items.is_empty() {
                    out.push_str(&format!("{indent}<{safe_tag} />\n"));
                } else {
                    for item in items {
                        write_node(&safe_tag, item, depth, out);
                    }
                }
            }
            JsonValue::Object(map) => {
                if map.is_empty() {
                    out.push_str(&format!("{indent}<{safe_tag} />\n"));
                } else {
                    out.push_str(&format!("{indent}<{safe_tag}>\n"));
                    for (k, child) in map {
                        write_node(k, child, depth + 1, out);
                    }
                    out.push_str(&format!("{indent}</{safe_tag}>\n"));
                }
            }
        }
    }

    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    match target {
        JsonValue::Array(items) => {
            out.push_str("<root>\n");
            for item in items {
                write_node("item", item, 1, &mut out);
            }
            out.push_str("</root>\n");
        }
        _ => write_node("root", target, 0, &mut out),
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLang {
    Java,
    Go,
    Rust,
    TypeScript,
    Python,
    Kotlin,
}

impl CodeLang {
    pub fn label(self) -> &'static str {
        match self {
            Self::Java => "Java",
            Self::Go => "Go",
            Self::Rust => "Rust",
            Self::TypeScript => "TypeScript",
            Self::Python => "Python",
            Self::Kotlin => "Kotlin",
        }
    }
}

fn to_pascal(raw: &str) -> String {
    let mut out = String::new();
    let mut cap = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            if cap {
                out.push(ch.to_ascii_uppercase());
                cap = false;
            } else {
                out.push(ch);
            }
        } else {
            cap = true;
        }
    }
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        format!("Item{out}")
    } else {
        out
    }
}

fn to_camel(raw: &str) -> String {
    let p = to_pascal(raw);
    let mut chars = p.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_ascii_lowercase(), chars.as_str()),
        None => "field".into(),
    }
}

fn to_snake(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in raw.chars() {
        if ch.is_ascii_uppercase() {
            if prev_lower && !out.ends_with('_') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
            prev_lower = false;
        } else if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_lower = ch.is_ascii_lowercase();
        } else if !out.is_empty() && !out.ends_with('_') {
            out.push('_');
            prev_lower = false;
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        format!("field_{out}")
    } else if matches!(
        out.as_str(),
        "type" | "match" | "ref" | "mod" | "self" | "fn" | "in" | "class" | "from" | "def"
    ) {
        format!("{out}_value")
    } else {
        out
    }
}

/// Generate strongly-typed entity / struct code from a JSON object or array of objects.
pub fn json_to_code(value: &JsonValue, lang: CodeLang, root_name: &str) -> Result<String> {
    let root_obj = match value {
        JsonValue::Object(m) => m,
        JsonValue::Array(arr) => match arr.first() {
            Some(JsonValue::Object(m)) => m,
            _ => bail!("实体类生成需要根节点为 JSON 对象或对象数组"),
        },
        _ => bail!("实体类生成需要根节点为 JSON 对象或对象数组"),
    };

    let mut defs: Vec<String> = Vec::new();
    let mut used_names: HashMap<String, usize> = HashMap::new();

    fn unique_name(base: &str, used: &mut HashMap<String, usize>) -> String {
        let name = to_pascal(base);
        let count = used.entry(name.clone()).or_insert(0);
        *count += 1;
        if *count == 1 {
            name
        } else {
            format!("{name}{}", *count)
        }
    }

    fn infer_type(
        field_key: &str,
        v: &JsonValue,
        lang: CodeLang,
        defs: &mut Vec<String>,
        used: &mut HashMap<String, usize>,
    ) -> String {
        match v {
            JsonValue::Null => match lang {
                CodeLang::Java => "Object".into(),
                CodeLang::Go => "any".into(),
                CodeLang::Rust => "Option<serde_json::Value>".into(),
                CodeLang::TypeScript => "unknown | null".into(),
                CodeLang::Python => "Any | None".into(),
                CodeLang::Kotlin => "Any?".into(),
            },
            JsonValue::Bool(_) => match lang {
                CodeLang::Java => "Boolean".into(),
                CodeLang::Go => "bool".into(),
                CodeLang::Rust => "bool".into(),
                CodeLang::TypeScript => "boolean".into(),
                CodeLang::Python => "bool".into(),
                CodeLang::Kotlin => "Boolean".into(),
            },
            JsonValue::Number(n) => {
                let is_int = n.is_i64() || n.is_u64();
                match (lang, is_int) {
                    (CodeLang::Java, true) => "Long".into(),
                    (CodeLang::Java, false) => "Double".into(),
                    (CodeLang::Go, true) => "int64".into(),
                    (CodeLang::Go, false) => "float64".into(),
                    (CodeLang::Rust, true) => "i64".into(),
                    (CodeLang::Rust, false) => "f64".into(),
                    (CodeLang::TypeScript, _) => "number".into(),
                    (CodeLang::Python, true) => "int".into(),
                    (CodeLang::Python, false) => "float".into(),
                    (CodeLang::Kotlin, true) => "Long".into(),
                    (CodeLang::Kotlin, false) => "Double".into(),
                }
            }
            JsonValue::String(_) => match lang {
                CodeLang::Java | CodeLang::Kotlin => "String".into(),
                CodeLang::Go => "string".into(),
                CodeLang::Rust => "String".into(),
                CodeLang::TypeScript => "string".into(),
                CodeLang::Python => "str".into(),
            },
            JsonValue::Array(items) => {
                let elem = match items.first() {
                    Some(first) => infer_type(field_key, first, lang, defs, used),
                    None => match lang {
                        CodeLang::Java => "Object".into(),
                        CodeLang::Go => "any".into(),
                        CodeLang::Rust => "serde_json::Value".into(),
                        CodeLang::TypeScript => "unknown".into(),
                        CodeLang::Python => "Any".into(),
                        CodeLang::Kotlin => "Any".into(),
                    },
                };
                match lang {
                    CodeLang::Java => format!("List<{elem}>"),
                    CodeLang::Go => format!("[]{elem}"),
                    CodeLang::Rust => format!("Vec<{elem}>"),
                    CodeLang::TypeScript => format!("{elem}[]"),
                    CodeLang::Python => format!("list[{elem}]"),
                    CodeLang::Kotlin => format!("List<{elem}>"),
                }
            }
            JsonValue::Object(map) => {
                let nested_name = unique_name(field_key, used);
                emit_object(&nested_name, map, lang, defs, used);
                nested_name
            }
        }
    }

    fn emit_object(
        name: &str,
        map: &serde_json::Map<String, JsonValue>,
        lang: CodeLang,
        defs: &mut Vec<String>,
        used: &mut HashMap<String, usize>,
    ) {
        let mut fields = Vec::with_capacity(map.len());
        for (k, v) in map {
            let ty = infer_type(k, v, lang, defs, used);
            fields.push((k.clone(), ty));
        }
        let mut s = String::new();
        match lang {
            CodeLang::Java => {
                s.push_str(&format!("public class {name} {{\n"));
                for (k, ty) in &fields {
                    let fname = to_camel(k);
                    if fname != *k {
                        let qk = serde_json::to_string(k).unwrap_or_else(|_| format!("\"{k}\""));
                        s.push_str(&format!("    @JsonProperty({qk})\n"));
                    }
                    s.push_str(&format!("    private {ty} {fname};\n"));
                }
                s.push_str("}\n");
            }
            CodeLang::Go => {
                s.push_str(&format!("type {name} struct {{\n"));
                for (k, ty) in &fields {
                    let fname = to_pascal(k);
                    let qk = serde_json::to_string(k).unwrap_or_else(|_| format!("\"{k}\""));
                    let safe_tag = qk.replace('`', "");
                    s.push_str(&format!("    {fname} {ty} `json:{safe_tag}`\n"));
                }
                s.push_str("}\n");
            }
            CodeLang::Rust => {
                s.push_str("#[derive(Debug, Clone, Serialize, Deserialize)]\n");
                s.push_str(&format!("pub struct {name} {{\n"));
                for (k, ty) in &fields {
                    let fname = to_snake(k);
                    if fname != *k {
                        let qk = serde_json::to_string(k).unwrap_or_else(|_| format!("\"{k}\""));
                        s.push_str(&format!("    #[serde(rename = {qk})]\n"));
                    }
                    s.push_str(&format!("    pub {fname}: {ty},\n"));
                }
                s.push_str("}\n");
            }
            CodeLang::TypeScript => {
                s.push_str(&format!("export interface {name} {{\n"));
                for (k, ty) in &fields {
                    let valid_ident = k
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
                        && !k.is_empty()
                        && !k.chars().next().unwrap().is_ascii_digit();
                    if valid_ident {
                        s.push_str(&format!("  {k}: {ty};\n"));
                    } else {
                        let qk = serde_json::to_string(k).unwrap_or_else(|_| format!("\"{k}\""));
                        s.push_str(&format!("  {qk}: {ty};\n"));
                    }
                }
                s.push_str("}\n");
            }
            CodeLang::Python => {
                s.push_str("@dataclass\n");
                s.push_str(&format!("class {name}:\n"));
                if fields.is_empty() {
                    s.push_str("    pass\n");
                } else {
                    for (k, ty) in &fields {
                        let fname = to_snake(k);
                        s.push_str(&format!("    {fname}: {ty}\n"));
                    }
                }
            }
            CodeLang::Kotlin => {
                s.push_str(&format!("data class {name}(\n"));
                for (idx, (k, ty)) in fields.iter().enumerate() {
                    let fname = to_camel(k);
                    let comma = if idx + 1 < fields.len() { "," } else { "" };
                    s.push_str(&format!("    val {fname}: {ty}{comma}\n"));
                }
                s.push_str(")\n");
            }
        }
        defs.push(s);
    }

    let root_ident = unique_name(root_name, &mut used_names);
    emit_object(&root_ident, root_obj, lang, &mut defs, &mut used_names);
    // Present root definition first, followed by nested types.
    defs.reverse();

    let header = match lang {
        CodeLang::Java => "import java.util.List;\n\n",
        CodeLang::Go => "package model\n\n",
        CodeLang::Rust => "use serde::{Deserialize, Serialize};\n\n",
        CodeLang::TypeScript => "",
        CodeLang::Python => "from dataclasses import dataclass\nfrom typing import Any\n\n",
        CodeLang::Kotlin => "",
    };
    Ok(format!("{header}{}", defs.join("\n")))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsonToken {
    OpenBrace,
    CloseBrace,
    EmptyObject,
    CollapsedObject(usize),
    OpenBracket,
    CloseBracket,
    EmptyArray,
    CollapsedArray(usize),
    String(String),
    Number(String),
    Bool(bool),
    Null,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonRenderLine {
    pub line_no: usize,
    pub indent: usize,
    pub path: String,
    pub collapsible: bool,
    pub collapsed: bool,
    pub key: Option<String>,
    pub token: JsonToken,
    pub trailing_comma: bool,
}

pub fn collect_collapsible_paths(value: &JsonValue, sort_keys: bool) -> Vec<String> {
    fn walk(v: &JsonValue, path: &str, depth: usize, out: &mut Vec<(usize, String)>) {
        match v {
            JsonValue::Object(map) if !map.is_empty() => {
                out.push((depth, path.to_string()));
                for (k, child) in map {
                    let child_path = format!("{path}.{}", k.replace('.', "\\."));
                    walk(child, &child_path, depth + 1, out);
                }
            }
            JsonValue::Array(items) if !items.is_empty() => {
                out.push((depth, path.to_string()));
                for (i, child) in items.iter().enumerate() {
                    let child_path = format!("{path}[{i}]");
                    walk(child, &child_path, depth + 1, out);
                }
            }
            _ => {}
        }
    }
    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    let mut pairs = Vec::new();
    walk(target, "$", 0, &mut pairs);
    let nested: Vec<String> = pairs
        .iter()
        .filter(|(d, _)| *d >= 1)
        .map(|(_, p)| p.clone())
        .collect();
    if nested.is_empty() {
        pairs.into_iter().map(|(_, p)| p).collect()
    } else {
        nested
    }
}

pub fn json_render_lines(
    value: &JsonValue,
    collapsed: &HashSet<String>,
    sort_keys: bool,
    max_lines: usize,
) -> (Vec<JsonRenderLine>, bool) {
    struct WalkCtx<'a> {
        collapsed: &'a HashSet<String>,
        out: Vec<JsonRenderLine>,
        max_lines: usize,
        truncated: bool,
    }

    impl WalkCtx<'_> {
        fn push_line(
            &mut self,
            indent: usize,
            path: String,
            collapse_state: Option<bool>,
            key: Option<String>,
            token: JsonToken,
            trailing_comma: bool,
        ) {
            let line_no = self.out.len() + 1;
            self.out.push(JsonRenderLine {
                line_no,
                indent,
                path,
                collapsible: collapse_state.is_some(),
                collapsed: collapse_state.unwrap_or(false),
                key,
                token,
                trailing_comma,
            });
        }

        fn walk(
            &mut self,
            v: &JsonValue,
            key: Option<String>,
            path: String,
            indent: usize,
            trailing_comma: bool,
        ) {
            if self.out.len() >= self.max_lines {
                self.truncated = true;
                return;
            }
            match v {
                JsonValue::Object(map) => {
                    if map.is_empty() {
                        self.push_line(
                            indent,
                            path,
                            None,
                            key,
                            JsonToken::EmptyObject,
                            trailing_comma,
                        );
                    } else if self.collapsed.contains(&path) {
                        self.push_line(
                            indent,
                            path,
                            Some(true),
                            key,
                            JsonToken::CollapsedObject(map.len()),
                            trailing_comma,
                        );
                    } else {
                        self.push_line(
                            indent,
                            path.clone(),
                            Some(false),
                            key,
                            JsonToken::OpenBrace,
                            false,
                        );
                        let len = map.len();
                        for (idx, (k, child)) in map.iter().enumerate() {
                            let child_path = format!("{path}.{}", k.replace('.', "\\."));
                            self.walk(
                                child,
                                Some(k.clone()),
                                child_path,
                                indent + 1,
                                idx + 1 < len,
                            );
                            if self.truncated {
                                return;
                            }
                        }
                        if self.out.len() >= self.max_lines {
                            self.truncated = true;
                            return;
                        }
                        self.push_line(
                            indent,
                            format!("{path}#close"),
                            None,
                            None,
                            JsonToken::CloseBrace,
                            trailing_comma,
                        );
                    }
                }
                JsonValue::Array(items) => {
                    if items.is_empty() {
                        self.push_line(
                            indent,
                            path,
                            None,
                            key,
                            JsonToken::EmptyArray,
                            trailing_comma,
                        );
                    } else if self.collapsed.contains(&path) {
                        self.push_line(
                            indent,
                            path,
                            Some(true),
                            key,
                            JsonToken::CollapsedArray(items.len()),
                            trailing_comma,
                        );
                    } else {
                        self.push_line(
                            indent,
                            path.clone(),
                            Some(false),
                            key,
                            JsonToken::OpenBracket,
                            false,
                        );
                        let len = items.len();
                        for (idx, child) in items.iter().enumerate() {
                            let child_path = format!("{path}[{idx}]");
                            self.walk(child, None, child_path, indent + 1, idx + 1 < len);
                            if self.truncated {
                                return;
                            }
                        }
                        if self.out.len() >= self.max_lines {
                            self.truncated = true;
                            return;
                        }
                        self.push_line(
                            indent,
                            format!("{path}#close"),
                            None,
                            None,
                            JsonToken::CloseBracket,
                            trailing_comma,
                        );
                    }
                }
                JsonValue::String(s) => {
                    let encoded = serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""));
                    self.push_line(
                        indent,
                        path,
                        None,
                        key,
                        JsonToken::String(encoded),
                        trailing_comma,
                    );
                }
                JsonValue::Number(n) => {
                    self.push_line(
                        indent,
                        path,
                        None,
                        key,
                        JsonToken::Number(n.to_string()),
                        trailing_comma,
                    );
                }
                JsonValue::Bool(b) => {
                    self.push_line(indent, path, None, key, JsonToken::Bool(*b), trailing_comma);
                }
                JsonValue::Null => {
                    self.push_line(indent, path, None, key, JsonToken::Null, trailing_comma);
                }
            }
        }
    }

    let owned;
    let target = if sort_keys {
        owned = sort_json_value(value);
        &owned
    } else {
        value
    };
    let mut ctx = WalkCtx {
        collapsed,
        out: Vec::new(),
        max_lines,
        truncated: false,
    };
    ctx.walk(target, None, "$".into(), 0, false);
    (ctx.out, ctx.truncated)
}

pub fn json_tree(input: &str) -> Result<String> {
    fn walk(v: &JsonValue, name: &str, depth: usize, out: &mut String) {
        let value = match v {
            JsonValue::Object(m) => format!("{{}} · {} keys", m.len()),
            JsonValue::Array(a) => format!("[] · {} items", a.len()),
            _ => v.to_string(),
        };
        out.push_str(&format!("{}{}  {}\n", "  ".repeat(depth), name, value));
        match v {
            JsonValue::Object(m) => {
                for (k, v) in m {
                    walk(v, k, depth + 1, out);
                }
            }
            JsonValue::Array(a) => {
                for (i, v) in a.iter().enumerate() {
                    walk(v, &format!("[{i}]"), depth + 1, out);
                }
            }
            _ => {}
        }
    }
    let v = serde_json::from_str(input)?;
    let mut out = String::new();
    walk(&v, "root", 0, &mut out);
    Ok(out)
}
