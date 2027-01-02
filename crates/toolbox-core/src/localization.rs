use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Chinese,
    English,
    Japanese,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::Chinese, Self::English, Self::Japanese];

    pub fn code(self) -> &'static str {
        match self {
            Self::Chinese => "zh-CN",
            Self::English => "en",
            Self::Japanese => "ja",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code {
            "en" => Self::English,
            "ja" => Self::Japanese,
            _ => Self::Chinese,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Chinese => "中文",
            Self::English => "English",
            Self::Japanese => "日本語",
        }
    }

    pub fn font_family(self) -> &'static str {
        match self {
            Self::Chinese => "Microsoft YaHei UI",
            Self::English => "Segoe UI",
            Self::Japanese => "Yu Gothic UI",
        }
    }

    /// Translate application-owned labels and status messages, never editor content.
    pub fn text(self, source: &str) -> String {
        self.translate(source, 0)
    }

    fn translate(self, source: &str, depth: usize) -> String {
        if self == Self::Chinese || depth > 4 {
            return source.to_owned();
        }
        let catalog = catalog();
        let column = usize::from(self == Self::Japanese);
        if let Some(translations) = catalog.labels.get(source) {
            return translations[column].clone();
        }
        for (source_parts, translations) in &catalog.messages {
            if let Some(mut values) = capture(source_parts, source) {
                // Nested errors are app messages; paths, user names and file contents
                // remain literal values and are never passed through translation.
                for key in [
                    "e",
                    "err",
                    "msg",
                    "label",
                    "action",
                    "mode",
                    "mode_label",
                    "logo_hint",
                ] {
                    if let Some(value) = values.get_mut(key) {
                        *value = self.translate(value, depth + 1);
                    }
                }
                return render(&translations[column], &values);
            }
        }
        source.to_owned()
    }
}

#[derive(Clone, Debug)]
struct Part {
    literal: String,
    argument: Option<String>,
}

fn parts(template: &str) -> Vec<Part> {
    let mut output = Vec::new();
    let mut rest = template;
    let mut positional = 0;
    while let Some(start) = rest.find('{') {
        let Some(end) = rest[start..].find('}').map(|i| start + i) else {
            break;
        };
        let name = rest[start + 1..end].split(':').next().unwrap_or_default();
        let argument = if name.is_empty() {
            let key = positional.to_string();
            positional += 1;
            key
        } else {
            name.to_owned()
        };
        output.push(Part {
            literal: rest[..start].to_owned(),
            argument: Some(argument),
        });
        rest = &rest[end + 1..];
    }
    output.push(Part {
        literal: rest.to_owned(),
        argument: None,
    });
    output
}

fn capture(parts: &[Part], source: &str) -> Option<HashMap<String, String>> {
    let mut values = HashMap::new();
    let mut rest = source;
    for (index, part) in parts.iter().enumerate() {
        rest = rest.strip_prefix(&part.literal)?;
        if let Some(argument) = &part.argument {
            let next = &parts[index + 1].literal;
            let end = if next.is_empty() {
                rest.len()
            } else {
                rest.find(next)?
            };
            values.insert(argument.clone(), rest[..end].to_owned());
            rest = &rest[end..];
        }
    }
    rest.is_empty().then_some(values)
}

fn render(parts: &[Part], values: &HashMap<String, String>) -> String {
    let mut result = String::new();
    for part in parts {
        result.push_str(&part.literal);
        if let Some(key) = &part.argument {
            result.push_str(values.get(key).map(String::as_str).unwrap_or_default());
        }
    }
    result
}

struct Catalog {
    labels: HashMap<String, [String; 2]>,
    messages: Vec<(Vec<Part>, [Vec<Part>; 2])>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let labels: HashMap<String, [String; 2]> =
            serde_json::from_str(include_str!("../locales/desktop.json"))
                .expect("valid embedded desktop translations");
        let mut messages: Vec<_> = labels
            .iter()
            .filter(|(key, _)| key.contains('{'))
            .map(|(key, values)| (parts(key), [parts(&values[0]), parts(&values[1])]))
            .collect();
        messages.sort_by_key(|(source, _)| {
            std::cmp::Reverse(source.iter().map(|part| part.literal.len()).sum::<usize>())
        });
        Catalog { labels, messages }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_messages_preserve_values_and_nested_error_details() {
        assert_eq!(Language::Japanese.text("JSON 工作台"), "JSON ワークベンチ");
        assert_eq!(
            Language::English.text("对比完成 · +2 行 · -3 行"),
            "Comparison complete · +2 lines · -3 lines"
        );
        assert_eq!(
            Language::Japanese.text("处理失败：输入不能超过 2 MB"),
            "処理に失敗しました：入力は 2 MB までです"
        );
        assert_eq!(
            Language::Japanese.text("已导入：C:\\notes\\日本語{e}.txt"),
            "読み込みました：C:\\notes\\日本語{e}.txt"
        );
        assert_eq!(
            Language::Chinese.text("未知のユーザーテキスト"),
            "未知のユーザーテキスト"
        );
    }

    #[test]
    fn catalog_translations_preserve_every_placeholder() {
        for (key, translations) in &catalog().labels {
            let args = |value: &str| {
                let mut args: Vec<_> = parts(value)
                    .into_iter()
                    .filter_map(|p| p.argument)
                    .collect();
                args.sort();
                args
            };
            for value in translations {
                assert!(!value.trim().is_empty(), "{key}");
                assert_eq!(args(key), args(value), "{key}");
            }
        }
    }

    #[test]
    fn language_preferences_are_backward_compatible_and_round_trip() {
        use crate::AppPrefs;
        let legacy = AppPrefs::from_json(r#"{"darkMode":true,"notepadLineNumbers":false}"#);
        assert_eq!(legacy.language, Language::Chinese);
        assert!(legacy.dark_mode);
        assert!(!legacy.notepad_line_numbers);
        assert_eq!(
            AppPrefs::from_json(r#"{"language":"unknown"}"#).language,
            Language::Chinese
        );
        for language in Language::ALL {
            let prefs = AppPrefs { language, ..legacy };
            assert_eq!(AppPrefs::from_json(&prefs.to_json()), prefs);
        }
    }

    #[test]
    fn generated_dates_and_cron_explanations_use_the_selected_language() {
        let japanese =
            crate::convert_timestamps_localized("1735689600", Language::Japanese).unwrap();
        assert!(japanese.contains("ローカル日時"));
        assert!(japanese.starts_with("1735689600\n"));
        let english = crate::explain_cron_localized("*/5 * * * *", 2, Language::English).unwrap();
        assert!(
            english.summary_zh.contains("Every 5 minute"),
            "{}",
            english.summary_zh
        );
        assert!(!english.next_runs[0].contains('周'));
        let japanese = crate::explain_cron_localized("*/5 * * * *", 2, Language::Japanese).unwrap();
        assert!(japanese.summary_zh.contains("5 分ごと"));
        assert!(japanese.next_runs[0].contains("曜日"));
    }
}
