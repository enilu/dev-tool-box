use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};
use std::io::{Read, Write};
use std::path::Path;

type HmacSha256 = Hmac<Sha256>;

fn unicode_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii() {
            out.push(ch);
        } else {
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

fn unicode_unescape(s: &str) -> Result<String> {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 5 < bytes.len() && bytes[i + 1] == b'u' {
            let hex_str = std::str::from_utf8(&bytes[i + 2..i + 6])?;
            let first = u16::from_str_radix(hex_str, 16).context("无效 \\uXXXX 转义")?;
            i += 6;
            if (0xD800..=0xDBFF).contains(&first)
                && i + 5 < bytes.len()
                && bytes[i] == b'\\'
                && bytes[i + 1] == b'u'
            {
                let hex2 = std::str::from_utf8(&bytes[i + 2..i + 6])?;
                let second = u16::from_str_radix(hex2, 16).context("无效代理对 \\uXXXX")?;
                if (0xDC00..=0xDFFF).contains(&second) {
                    let cp = 0x10000 + (((first as u32 - 0xD800) << 10) | (second as u32 - 0xDC00));
                    if let Some(c) = char::from_u32(cp) {
                        out.push(c);
                        i += 6;
                        continue;
                    }
                }
            }
            let c = char::from_u32(first as u32).context("无效 Unicode 码点")?;
            out.push(c);
        } else {
            let rest = &s[i..];
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    Ok(out)
}

fn html_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn html_decode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        if let Some(end) = rest.find(';') {
            let entity = &rest[1..end];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{00A0}'),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => {
                    entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                }
                _ => None,
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &rest[end + 1..];
                continue;
            }
        }
        out.push('&');
        rest = &rest[1..];
    }
    out.push_str(rest);
    out
}

pub fn gzip_base64_encode(s: &str) -> Result<String> {
    let mut enc = GzEncoder::new(Vec::new(), Compression::default());
    enc.write_all(s.as_bytes())?;
    let compressed = enc.finish()?;
    Ok(STANDARD.encode(compressed))
}

pub fn gzip_base64_decode(s: &str) -> Result<String> {
    const MAX_DECOMPRESSED: u64 = 8 * 1024 * 1024;
    let raw = STANDARD.decode(s.trim()).context("无效 Base64 数据")?;
    let mut dec = GzDecoder::new(&raw[..]);
    let mut buf = Vec::new();
    // Guard against zip bombs: read 1 byte past the cap to detect overflow explicitly.
    dec.by_ref()
        .take(MAX_DECOMPRESSED + 1)
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_DECOMPRESSED {
        bail!("解压后数据超过 8 MB 限制");
    }
    Ok(String::from_utf8(buf)?)
}

pub fn encode(input: &str, action: &str, param: &str) -> Result<String> {
    input
        .split('\n')
        .map(|s| {
            let s = s.trim_end_matches('\r');
            Ok(match action {
                "Base64 编码" => STANDARD.encode(s),
                "Base64 解码" => String::from_utf8(STANDARD.decode(s.trim())?)?,
                "URL 编码" => url::form_urlencoded::byte_serialize(s.as_bytes()).collect(),
                "URL 解码" => {
                    let b = s.as_bytes();
                    for i in 0..b.len() {
                        if b[i] == b'%'
                            && (i + 2 >= b.len()
                                || !b[i + 1].is_ascii_hexdigit()
                                || !b[i + 2].is_ascii_hexdigit())
                        {
                            bail!("无效 URL 转义");
                        }
                    }
                    url::form_urlencoded::parse(format!("v={}", s.replace('&', "%26")).as_bytes())
                        .next()
                        .context("解码失败")?
                        .1
                        .into_owned()
                }
                "Hex 编码" => hex::encode(s.as_bytes()),
                "Hex 解码" => {
                    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
                    String::from_utf8(hex::decode(clean)?)?
                }
                "Unicode 编码" => unicode_escape(s),
                "Unicode 解码" => unicode_unescape(s)?,
                "HTML 编码" => html_encode(s),
                "HTML 解码" => html_decode(s),
                "Gzip+Base64 压缩" => gzip_base64_encode(s)?,
                "Gzip+Base64 解压" => gzip_base64_decode(s)?,
                "MD5" => format!("{:x}", md5::compute(s)),
                "SHA-1" => format!("{:x}", Sha1::digest(s.as_bytes())),
                "SHA-256" => format!("{:x}", Sha256::digest(s.as_bytes())),
                "SHA-512" => format!("{:x}", Sha512::digest(s.as_bytes())),
                "CRC32" => format!("{:08x}", crc32fast::hash(s.as_bytes())),
                "HMAC-SHA256" => {
                    if param.is_empty() {
                        bail!("请在上方参数栏输入 HMAC 密钥");
                    }
                    let mut mac = HmacSha256::new_from_slice(param.as_bytes())
                        .map_err(|_| anyhow::anyhow!("HMAC 密钥无效"))?;
                    mac.update(s.as_bytes());
                    hex::encode(mac.finalize().into_bytes())
                }
                "AES 加密" | "AES 解密" => {
                    let (key, iv) = param
                        .split_once('|')
                        .context("请输入 AES Key|IV（UTF-8，各 16 字节）")?;
                    let key = key.as_bytes();
                    let iv = iv.trim();
                    if key.len() != 16 || iv.len() != 16 {
                        bail!("AES-128 Key 和 IV 均须为 16 字节");
                    }
                    if action == "AES 加密" {
                        STANDARD.encode(
                            cbc::Encryptor::<aes::Aes128>::new_from_slices(key, iv.as_bytes())
                                .map_err(|_| anyhow::anyhow!("AES 参数无效"))?
                                .encrypt_padded_vec_mut::<Pkcs7>(s.as_bytes()),
                        )
                    } else {
                        String::from_utf8(
                            cbc::Decryptor::<aes::Aes128>::new_from_slices(key, iv.as_bytes())
                                .map_err(|_| anyhow::anyhow!("AES 参数无效"))?
                                .decrypt_padded_vec_mut::<Pkcs7>(&STANDARD.decode(s.trim())?)
                                .map_err(|_| anyhow::anyhow!("AES 解密失败"))?,
                        )?
                    }
                }
                _ => bail!("未知操作"),
            })
        })
        .collect::<Result<Vec<_>>>()
        .map(|v| v.join("\n"))
}

/// Stream a local file and return formatted SHA-256, SHA-1, MD5, CRC32 and byte size.
pub fn hash_file(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path).with_context(|| format!("无法打开文件：{path:?}"))?;
    let mut sha256 = Sha256::new();
    let mut sha1 = Sha1::new();
    let mut md5_ctx = md5::Context::new();
    let mut crc = crc32fast::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        sha256.update(chunk);
        sha1.update(chunk);
        md5_ctx.consume(chunk);
        crc.update(chunk);
        total += n as u64;
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    Ok(format!(
        "文件：{name}\n大小：{total} 字节 ({:.2} MiB)\nSHA-256：{:x}\nSHA-1：  {:x}\nMD5：    {:x}\nCRC32：  {:08x}",
        total as f64 / 1048576.0,
        sha256.finalize(),
        sha1.finalize(),
        md5_ctx.compute(),
        crc.finalize(),
    ))
}
