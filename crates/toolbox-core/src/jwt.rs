use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{DateTime, Local, Utc};
use hmac::{Hmac, Mac};
use serde_json::Value as JsonValue;
use sha2::{Sha256, Sha384, Sha512};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JwtSigStatus {
    NotChecked,
    Valid,
    Invalid,
    UnsupportedAlg(String),
}

#[derive(Clone, Debug)]
pub struct JwtInspectResult {
    pub alg: String,
    pub header_pretty: String,
    pub payload_pretty: String,
    pub time_claims: Vec<String>,
    pub expired: Option<bool>,
    pub sig_status: JwtSigStatus,
}

fn decode_b64url(seg: &str) -> Result<Vec<u8>> {
    let trimmed = seg.trim().trim_end_matches('=');
    URL_SAFE_NO_PAD
        .decode(trimmed)
        .context("无效 Base64URL 编码")
}

fn verify_hmac(alg: &str, signing_input: &[u8], sig: &[u8], secret: &[u8]) -> JwtSigStatus {
    match alg {
        "HS256" => {
            let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret) else {
                return JwtSigStatus::Invalid;
            };
            mac.update(signing_input);
            if mac.verify_slice(sig).is_ok() {
                JwtSigStatus::Valid
            } else {
                JwtSigStatus::Invalid
            }
        }
        "HS384" => {
            let Ok(mut mac) = Hmac::<Sha384>::new_from_slice(secret) else {
                return JwtSigStatus::Invalid;
            };
            mac.update(signing_input);
            if mac.verify_slice(sig).is_ok() {
                JwtSigStatus::Valid
            } else {
                JwtSigStatus::Invalid
            }
        }
        "HS512" => {
            let Ok(mut mac) = Hmac::<Sha512>::new_from_slice(secret) else {
                return JwtSigStatus::Invalid;
            };
            mac.update(signing_input);
            if mac.verify_slice(sig).is_ok() {
                JwtSigStatus::Valid
            } else {
                JwtSigStatus::Invalid
            }
        }
        other => JwtSigStatus::UnsupportedAlg(other.to_string()),
    }
}

pub fn inspect_jwt(token: &str, secret: &str) -> Result<JwtInspectResult> {
    let cleaned = token.trim().strip_prefix("Bearer ").unwrap_or(token.trim());
    if cleaned.is_empty() {
        bail!("请输入 JWT Token");
    }
    let parts: Vec<&str> = cleaned.split('.').collect();
    if parts.len() != 3 {
        bail!("JWT 必须由三段组成（header.payload.signature）");
    }
    let header_bytes = decode_b64url(parts[0]).context("Header Base64URL 解码失败")?;
    let payload_bytes = decode_b64url(parts[1]).context("Payload Base64URL 解码失败")?;
    let header_val: JsonValue =
        serde_json::from_slice(&header_bytes).context("Header 不是有效 JSON")?;
    let payload_val: JsonValue =
        serde_json::from_slice(&payload_bytes).context("Payload 不是有效 JSON")?;

    let alg = header_val
        .get("alg")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let now = Utc::now().timestamp();
    let mut time_claims = Vec::new();
    let mut expired = None;

    for (claim, label) in [
        ("iat", "签发时间 (iat)"),
        ("nbf", "生效时间 (nbf)"),
        ("exp", "过期时间 (exp)"),
    ] {
        if let Some(ts) = payload_val.get(claim).and_then(|v| v.as_i64()) {
            if let Some(dt_utc) = DateTime::from_timestamp(ts, 0) {
                let dt_local: DateTime<Local> = dt_utc.with_timezone(&Local);
                let mut line = format!(
                    "{label}: {}  (本地 {} / UTC {})",
                    ts,
                    dt_local.format("%Y-%m-%d %H:%M:%S"),
                    dt_utc.format("%Y-%m-%d %H:%M:%SZ")
                );
                if claim == "exp" {
                    let is_exp = ts < now;
                    expired = Some(is_exp);
                    line.push_str(if is_exp {
                        " · 已过期"
                    } else {
                        " · 未过期"
                    });
                }
                time_claims.push(line);
            }
        }
    }

    let sig_status = if secret.is_empty() {
        JwtSigStatus::NotChecked
    } else {
        match decode_b64url(parts[2]) {
            Ok(sig_bytes) => {
                let signing_input = format!("{}.{}", parts[0], parts[1]);
                verify_hmac(
                    &alg,
                    signing_input.as_bytes(),
                    &sig_bytes,
                    secret.as_bytes(),
                )
            }
            Err(_) => JwtSigStatus::Invalid,
        }
    };

    Ok(JwtInspectResult {
        alg,
        header_pretty: serde_json::to_string_pretty(&header_val)?,
        payload_pretty: serde_json::to_string_pretty(&payload_val)?,
        time_claims,
        expired,
        sig_status,
    })
}
