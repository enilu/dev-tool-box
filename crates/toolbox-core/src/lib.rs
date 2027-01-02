pub mod convert;
pub mod crypto_encode;
pub mod generators;
pub mod json_tools;
pub mod jwt;
pub mod localization;
pub mod media;
pub mod pipeline;
pub mod time_cron;
pub mod writing;

use anyhow::{bail, Result};

pub use convert::{convert_color, convert_radix, ColorResult, RadixResult};
pub use crypto_encode::{encode, gzip_base64_decode, gzip_base64_encode, hash_file};
pub use generators::{generate_batch, GenKind, GenOptions};
pub use json_tools::{
    collect_collapsible_paths, json, json_escape, json_format, json_render_lines, json_to_code,
    json_to_toml, json_to_xml, json_to_yaml, json_tree, parse_json, sort_json_value, toml_to_json,
    yaml_to_json, CodeLang, JsonRenderLine, JsonToken, JsonValue,
};
pub use jwt::{inspect_jwt, JwtInspectResult, JwtSigStatus};
pub use localization::Language;
pub use media::{
    data_url_to_image_bytes, generate_qr_png, process_image, ImageOutputFormat,
    ImageProcessOptions, ImageProcessResult, QrErrorLevel, QrOptions,
};
pub use pipeline::{run_pipeline, PipelineRun, RecipeStep, StepOutput};
pub use time_cron::{
    convert_timestamps, convert_timestamps_localized, explain_cron, explain_cron_localized,
    now_summary, CronResult, NowSummary,
};
pub use writing::{
    app_data_dir, load_local_text, notepad_dedupe_lines, notepad_now_stamp,
    notepad_remove_blank_lines, notepad_sort_lines, notepad_trim_lines, parse_markdown,
    save_local_text, AppPrefs, MdBlock, MdInline, NoteTab, NotepadDoc, TodoDoc, TodoFilter,
    TodoItem, MAX_NOTE_TABS,
};

pub fn extract(input: &str, pattern: &str) -> Result<String> {
    if pattern.is_empty() {
        bail!("请输入正则表达式");
    }
    let re = regex::Regex::new(pattern)?;
    Ok(re
        .find_iter(input)
        .map(|m| m.as_str())
        .collect::<Vec<_>>()
        .join("\n"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffLineKind {
    Header,
    Added,
    Removed,
    Context,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub text: String,
}

pub fn diff(left: &str, right: &str) -> String {
    similar::TextDiff::from_lines(left, right)
        .unified_diff()
        .header("原始文本", "修改后文本")
        .to_string()
}

pub fn diff_lines(left: &str, right: &str) -> Vec<DiffLine> {
    let raw = diff(left, right);
    raw.lines()
        .map(|line| {
            let kind =
                if line.starts_with("+++") || line.starts_with("---") || line.starts_with("@@") {
                    DiffLineKind::Header
                } else if line.starts_with('+') {
                    DiffLineKind::Added
                } else if line.starts_with('-') {
                    DiffLineKind::Removed
                } else {
                    DiffLineKind::Context
                };
            DiffLine {
                kind,
                text: line.to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn encodings_and_hashes() {
        assert_eq!(json("{\"a\": 1}", true).unwrap(), "{\"a\":1}");
        assert!(json("{", false).is_err());
        for s in ["你好 + & =", "a\nb", ""] {
            assert_eq!(
                encode(&encode(s, "Base64 编码", "").unwrap(), "Base64 解码", "").unwrap(),
                s
            );
            assert_eq!(
                encode(&encode(s, "URL 编码", "").unwrap(), "URL 解码", "").unwrap(),
                s
            );
            assert_eq!(
                encode(&encode(s, "Hex 编码", "").unwrap(), "Hex 解码", "").unwrap(),
                s
            );
            assert_eq!(
                encode(&encode(s, "Unicode 编码", "").unwrap(), "Unicode 解码", "").unwrap(),
                s
            );
        }
        assert_eq!(
            encode("<b>\"Hi\"</b>", "HTML 编码", "").unwrap(),
            "&lt;b&gt;&quot;Hi&quot;&lt;/b&gt;"
        );
        assert_eq!(
            encode("&lt;b&gt;&quot;Hi&quot;&lt;/b&gt;", "HTML 解码", "").unwrap(),
            "<b>\"Hi\"</b>"
        );
        let gz = encode("hello gzip 世界", "Gzip+Base64 压缩", "").unwrap();
        assert_eq!(
            encode(&gz, "Gzip+Base64 解压", "").unwrap(),
            "hello gzip 世界"
        );
        assert_eq!(
            encode("abc", "MD5", "").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert_eq!(
            encode("abc", "SHA-256", "").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(encode("abc", "CRC32", "").unwrap(), "352441c2");
        assert!(encode("abc", "HMAC-SHA256", "secret").unwrap().len() == 64);
        assert!(encode("%gg", "URL 解码", "").is_err());
    }

    #[test]
    fn json_yaml_toml_xml_and_codegen() {
        let raw_escaped = r#"{\"b\":2,\"a\":\"{\\\"nested\\\":true}\"}"#;
        assert!(parse_json(raw_escaped, true).is_err());
        let parsed = parse_json(raw_escaped, false).unwrap();
        assert_eq!(
            json_format(&parsed, true, true).unwrap(),
            r#"{"a":{"nested":true},"b":2}"#
        );
        let v = parse_json(
            r#"{"user_name":"Alice","age":30,"tags":["rust","gpui"],"profile":{"active":true}}"#,
            true,
        )
        .unwrap();
        let yaml = json_to_yaml(&v, false).unwrap();
        assert!(yaml_to_json(&yaml).unwrap().contains("\"Alice\""));
        let toml_s = json_to_toml(&v, false).unwrap();
        assert!(toml_to_json(&toml_s).unwrap().contains("\"Alice\""));
        assert!(json_to_xml(&v, false).contains("<user_name>Alice</user_name>"));
        assert!(json_to_code(&v, CodeLang::Java, "User")
            .unwrap()
            .contains("public class User"));
        assert!(json_to_code(&v, CodeLang::Go, "User")
            .unwrap()
            .contains("type User struct"));
        assert!(json_to_code(&v, CodeLang::Rust, "User")
            .unwrap()
            .contains("pub struct User"));
        assert!(json_to_code(&v, CodeLang::TypeScript, "User")
            .unwrap()
            .contains("export interface User"));
        assert!(json_to_code(&v, CodeLang::Python, "User")
            .unwrap()
            .contains("class User:"));
        assert!(json_to_code(&v, CodeLang::Kotlin, "User")
            .unwrap()
            .contains("data class User("));
        let mut collapsed = HashSet::new();
        collapsed.insert("$.tags".into());
        let (lines, _) = json_render_lines(&v, &collapsed, false, 1000);
        assert!(lines
            .iter()
            .any(|l| l.token == JsonToken::CollapsedArray(2)));
    }

    #[test]
    fn pipeline_cyberchef_chain() {
        // Encode: JSON -> Base64 -> URL, then decode with 3-step recipe.
        let src = r#"{"ok":true,"n":42}"#;
        let b64 = encode(src, "Base64 编码", "").unwrap();
        let url_b64 = encode(&b64, "URL 编码", "").unwrap();
        let run = run_pipeline(
            &url_b64,
            &[
                RecipeStep::UrlDecode,
                RecipeStep::Base64Decode,
                RecipeStep::JsonFormat,
            ],
        );
        assert_eq!(run.steps.len(), 3);
        assert!(run.final_output.unwrap().contains("\"ok\": true"));
    }

    #[test]
    fn jwt_decode_and_hs256_verify() {
        // Standard RFC 7519 HS256 test token with secret "your-256-bit-secret".
        let token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c";
        let ok = inspect_jwt(token, "your-256-bit-secret").unwrap();
        assert_eq!(ok.alg, "HS256");
        assert_eq!(ok.sig_status, JwtSigStatus::Valid);
        assert!(ok.payload_pretty.contains("John Doe"));
        let bad = inspect_jwt(token, "wrong-secret").unwrap();
        assert_eq!(bad.sig_status, JwtSigStatus::Invalid);
    }

    #[test]
    fn timestamps_and_cron_and_generators_and_convert() {
        let ts = convert_timestamps("1700000000\n2026-12-25 12:00:00").unwrap();
        assert!(ts.contains("1700000000"));
        let cron = explain_cron("*/5 * * * *", 5).unwrap();
        assert_eq!(cron.next_runs.len(), 5);
        let spring_cron = explain_cron("0 30 9 * * MON-FRI", 3).unwrap();
        assert_eq!(spring_cron.next_runs.len(), 3);
        // Range 5-7 must include Sunday (0), and Feb 31 must return an explicit error.
        let weekend = explain_cron("0 9 * * 5-7", 7).unwrap();
        assert!(weekend.next_runs.iter().any(|r| r.contains("周日")));
        assert!(explain_cron("0 0 31 2 *", 3).is_err());

        // Codegen must escape quotes in JSON keys safely.
        let weird_key = parse_json(r#"{"a\"b": 1}"#, true).unwrap();
        assert!(json_to_code(&weird_key, CodeLang::Rust, "Weird")
            .unwrap()
            .contains(r#"#[serde(rename = "a\"b")]"#));

        let uuids = generate_batch(GenOptions {
            kind: GenKind::UuidV7,
            count: 3,
            length: 32,
            uppercase: true,
            no_hyphens: true,
        });
        assert_eq!(uuids.lines().count(), 3);
        assert!(uuids.lines().all(|l| l.len() == 32 && !l.contains('-')));

        let rad = convert_radix("0xFF", 16).unwrap();
        assert_eq!(rad.dec, "255");
        assert_eq!(rad.bin, "11111111");
        let col = convert_color("#28745A").unwrap();
        assert_eq!(col.rgb, "rgb(40, 116, 90)");
        assert_eq!(convert_color(&col.rgb).unwrap().hex, "#28745A");
        assert!(convert_color(&col.hsl).unwrap().r.abs_diff(40) <= 2);
    }

    #[test]
    fn qr_and_image_processing() {
        let plain = generate_qr_png(
            "https://toolbox.microapp.store/",
            &QrOptions {
                size: 320,
                ecc: QrErrorLevel::L,
                margin: 0,
                logo_bytes: None,
            },
        )
        .unwrap();
        let wide_margin = generate_qr_png(
            "https://toolbox.microapp.store/",
            &QrOptions {
                size: 320,
                ecc: QrErrorLevel::M,
                margin: 8,
                logo_bytes: None,
            },
        )
        .unwrap();
        assert_ne!(plain, wide_margin);
        let processed = process_image(
            &plain,
            ImageProcessOptions {
                format: ImageOutputFormat::Jpeg,
                jpeg_quality: 80,
                max_width: Some(160),
            },
        )
        .unwrap();
        assert_eq!((processed.new_width, processed.new_height), (160, 160));
        assert!(processed.data_url.starts_with("data:image/jpeg;base64,"));
        let roundtrip = data_url_to_image_bytes(&processed.data_url).unwrap();
        assert_eq!(roundtrip, processed.bytes);
    }

    #[test]
    fn writing_tools_and_markdown_parser() {
        assert_eq!(notepad_remove_blank_lines("a\n\n  \nb"), "a\nb");
        assert_eq!(notepad_trim_lines("  a \n b  "), "a\nb");
        assert_eq!(notepad_dedupe_lines("a\nb\na\nc"), "a\nb\nc");
        assert_eq!(notepad_sort_lines("c\na\nb"), "a\nb\nc");

        let mut note = NotepadDoc::default();
        note.tabs[0].text = "hello".into();
        note.tabs.push(NoteTab {
            id: "n2".into(),
            title: "SQL".into(),
            text: "SELECT 1".into(),
        });
        let raw_note = note.to_json();
        assert_eq!(NotepadDoc::from_json(&raw_note).unwrap(), note);
        let legacy = NotepadDoc::from_json(r#"{"title":"","text":"old draft"}"#).unwrap();
        assert_eq!(legacy.tabs[0].text, "old draft");

        let mut todos = TodoDoc::default();
        todos.add("Write tests").unwrap();
        todos.tasks[0].done = true;
        let raw_todos = todos.to_json();
        let loaded = TodoDoc::from_json(&raw_todos).unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert!(loaded.tasks[0].done);

        let blocks = parse_markdown(
            "# Title\n\n**Bold** and *italic* and `code` [link](https://example.com)\n\n- item 1\n- item 2\n\n> quote\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n",
        );
        assert!(matches!(blocks[0], MdBlock::Heading { level: 1, .. }));
        assert!(blocks.iter().any(|b| matches!(b, MdBlock::Table { .. })));
        assert!(blocks
            .iter()
            .any(|b| matches!(b, MdBlock::CodeBlock { .. })));
        assert!(blocks.iter().any(|b| matches!(b, MdBlock::Quote(_))));
    }

    #[test]
    fn aes_regex_and_diff() {
        let params = "0123456789abcdef|fedcba9876543210";
        let encrypted = encode("你好 Rust", "AES 加密", params).unwrap();
        assert_eq!(encode(&encrypted, "AES 解密", params).unwrap(), "你好 Rust");
        assert_eq!(extract("a12 b34", r"\d+").unwrap(), "12\n34");
        assert!(diff("a\n", "b\n").contains("-a"));
        let lines = diff_lines("a\n", "b\n");
        assert!(lines.iter().any(|l| l.kind == DiffLineKind::Removed));
        assert!(lines.iter().any(|l| l.kind == DiffLineKind::Added));
    }
}
