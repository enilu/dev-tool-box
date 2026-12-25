use crate::crypto_encode::encode;
use crate::json_tools::{json_format, parse_json};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipeStep {
    UrlDecode,
    UrlEncode,
    Base64Decode,
    Base64Encode,
    HexDecode,
    HexEncode,
    UnicodeDecode,
    UnicodeEncode,
    GzipBase64Decode,
    GzipBase64Encode,
    JsonUnescape,
    JsonFormat,
    JsonMinify,
    Trim,
    Uppercase,
    Lowercase,
    Sha256,
    Md5,
}

impl RecipeStep {
    pub fn all() -> &'static [RecipeStep] {
        &[
            Self::UrlDecode,
            Self::UrlEncode,
            Self::Base64Decode,
            Self::Base64Encode,
            Self::HexDecode,
            Self::HexEncode,
            Self::UnicodeDecode,
            Self::UnicodeEncode,
            Self::GzipBase64Decode,
            Self::GzipBase64Encode,
            Self::JsonUnescape,
            Self::JsonFormat,
            Self::JsonMinify,
            Self::Trim,
            Self::Uppercase,
            Self::Lowercase,
            Self::Sha256,
            Self::Md5,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::UrlDecode => "URL 解码",
            Self::UrlEncode => "URL 编码",
            Self::Base64Decode => "Base64 解码",
            Self::Base64Encode => "Base64 编码",
            Self::HexDecode => "Hex 解码",
            Self::HexEncode => "Hex 编码",
            Self::UnicodeDecode => "Unicode 解码",
            Self::UnicodeEncode => "Unicode 编码",
            Self::GzipBase64Decode => "Gzip+B64 解压",
            Self::GzipBase64Encode => "Gzip+B64 压缩",
            Self::JsonUnescape => "JSON 去转义",
            Self::JsonFormat => "JSON 格式化",
            Self::JsonMinify => "JSON 压缩",
            Self::Trim => "去除首尾空白",
            Self::Uppercase => "转大写",
            Self::Lowercase => "转小写",
            Self::Sha256 => "SHA-256",
            Self::Md5 => "MD5",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StepOutput {
    pub step_label: &'static str,
    pub result: Result<String, String>,
}

#[derive(Clone, Debug)]
pub struct PipelineRun {
    pub steps: Vec<StepOutput>,
    pub final_output: Result<String, String>,
}

pub fn run_pipeline(input: &str, recipe: &[RecipeStep]) -> PipelineRun {
    if recipe.is_empty() {
        return PipelineRun {
            steps: Vec::new(),
            final_output: Ok(input.to_string()),
        };
    }
    let mut current = input.to_string();
    let mut outputs = Vec::with_capacity(recipe.len());
    for step in recipe {
        let next = match step {
            RecipeStep::UrlDecode => encode(&current, "URL 解码", ""),
            RecipeStep::UrlEncode => encode(&current, "URL 编码", ""),
            RecipeStep::Base64Decode => encode(&current, "Base64 解码", ""),
            RecipeStep::Base64Encode => encode(&current, "Base64 编码", ""),
            RecipeStep::HexDecode => encode(&current, "Hex 解码", ""),
            RecipeStep::HexEncode => encode(&current, "Hex 编码", ""),
            RecipeStep::UnicodeDecode => encode(&current, "Unicode 解码", ""),
            RecipeStep::UnicodeEncode => encode(&current, "Unicode 编码", ""),
            RecipeStep::GzipBase64Decode => encode(&current, "Gzip+Base64 解压", ""),
            RecipeStep::GzipBase64Encode => encode(&current, "Gzip+Base64 压缩", ""),
            RecipeStep::JsonUnescape => {
                parse_json(&current, false).and_then(|v| json_format(&v, false, false))
            }
            RecipeStep::JsonFormat => {
                parse_json(&current, true).and_then(|v| json_format(&v, false, false))
            }
            RecipeStep::JsonMinify => {
                parse_json(&current, true).and_then(|v| json_format(&v, true, false))
            }
            RecipeStep::Trim => Ok(current.trim().to_string()),
            RecipeStep::Uppercase => Ok(current.to_uppercase()),
            RecipeStep::Lowercase => Ok(current.to_lowercase()),
            RecipeStep::Sha256 => encode(&current, "SHA-256", ""),
            RecipeStep::Md5 => encode(&current, "MD5", ""),
        };
        match next {
            Ok(val) => {
                current = val.clone();
                outputs.push(StepOutput {
                    step_label: step.label(),
                    result: Ok(val),
                });
            }
            Err(e) => {
                let msg = e.to_string();
                outputs.push(StepOutput {
                    step_label: step.label(),
                    result: Err(msg.clone()),
                });
                return PipelineRun {
                    steps: outputs,
                    final_output: Err(format!("步骤「{}」失败：{msg}", step.label())),
                };
            }
        }
    }
    PipelineRun {
        steps: outputs,
        final_output: Ok(current),
    }
}
