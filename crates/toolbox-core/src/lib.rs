use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};

pub fn json(input: &str, compact: bool) -> Result<String> {
    let v: serde_json::Value = serde_json::from_str(input)?;
    Ok(if compact {
        serde_json::to_string(&v)?
    } else {
        serde_json::to_string_pretty(&v)?
    })
}
pub fn json_tree(input: &str) -> Result<String> {
    fn walk(v: &serde_json::Value, name: &str, depth: usize, out: &mut String) {
        let value = match v {
            serde_json::Value::Object(m) => format!("{{}} · {} keys", m.len()),
            serde_json::Value::Array(a) => format!("[] · {} items", a.len()),
            _ => v.to_string(),
        };
        out.push_str(&format!("{}{}  {}\n", "  ".repeat(depth), name, value));
        match v {
            serde_json::Value::Object(m) => {
                for (k, v) in m {
                    walk(v, k, depth + 1, out);
                }
            }
            serde_json::Value::Array(a) => {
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
pub fn encode(input: &str, action: &str, iv: &str) -> Result<String> {
    input
        .split('\n')
        .map(|s| {
            let s = s.trim_end_matches('\r');
            Ok(match action {
                "Base64 编码" => STANDARD.encode(s),
                "Base64 解码" => String::from_utf8(STANDARD.decode(s)?)?,
                "URL 编码" => url::form_urlencoded::byte_serialize(s.as_bytes()).collect(),
                "URL 解码" => {
                    // Validate percent escapes before decoding; malformed input must not silently pass.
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
                "MD5" => format!("{:x}", md5::compute(s)),
                "AES 加密" | "AES 解密" => {
                    let (key, iv) = iv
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
                                .decrypt_padded_vec_mut::<Pkcs7>(&STANDARD.decode(s)?)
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
pub fn diff(left: &str, right: &str) -> String {
    similar::TextDiff::from_lines(left, right)
        .unified_diff()
        .header("原始文本", "修改后文本")
        .to_string()
}
pub fn query(path: &str, sql: &str) -> Result<String> {
    if path.trim().is_empty() {
        bail!("请选择 SQLite 数据库文件");
    }
    use rusqlite::{types::ValueRef, Connection, OpenFlags};
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    conn.busy_timeout(std::time::Duration::from_secs(3))?;
    // Limit runaway queries as well as output size.
    let started = std::time::Instant::now();
    conn.progress_handler(
        1000,
        Some(move || started.elapsed() > std::time::Duration::from_secs(5)),
    );
    conn.set_db_config(rusqlite::config::DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    let mut stmt = conn.prepare(sql)?;
    if !stmt.readonly() {
        bail!("当前工作台只执行只读查询");
    }
    let names = stmt
        .column_names()
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<_>>();
    let count = names.len();
    let mut output = names.join("\t");
    output.push('\n');
    let mut rows = stmt.query([])?;
    let mut n = 0;
    while let Some(row) = rows.next()? {
        if n >= 500 {
            output.push_str("… 仅显示前 500 行\n");
            break;
        }
        for i in 0..count {
            if i > 0 {
                output.push('\t');
            }
            output.push_str(&match row.get_ref(i)? {
                ValueRef::Null => "NULL".into(),
                ValueRef::Integer(v) => v.to_string(),
                ValueRef::Real(v) => v.to_string(),
                ValueRef::Text(v) => String::from_utf8_lossy(v).into_owned(),
                ValueRef::Blob(v) => format!("[BLOB {} bytes]", v.len()),
            });
        }
        output.push('\n');
        n += 1;
        if output.len() > 2_000_000 {
            bail!("查询结果过大，请缩小查询范围");
        }
    }
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transformations() {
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
        }
        assert_eq!(
            encode("abc", "MD5", "").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        assert!(encode("%gg", "URL 解码", "").is_err());
    }
    #[test]
    fn aes_roundtrip() {
        let params = "0123456789abcdef|fedcba9876543210";
        let encrypted = encode("你好 Rust", "AES 加密", params).unwrap();
        assert_eq!(encode(&encrypted, "AES 解密", params).unwrap(), "你好 Rust");
        assert!(encode("test", "AES 加密", "").is_err());
    }
    #[test]
    fn sqlite_readonly() {
        assert!(query("", "SELECT 1").is_err());
        let path = std::env::temp_dir().join(format!("toolbox-test-{}.db", std::process::id()));
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE test(id INTEGER); INSERT INTO test VALUES(42);")
            .unwrap();
        drop(conn);
        assert!(query(path.to_str().unwrap(), "SELECT * FROM test")
            .unwrap()
            .contains("42"));
        assert!(query(path.to_str().unwrap(), "DELETE FROM test").is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn regex_and_diff() {
        assert_eq!(extract("a12 b34", r"\d+").unwrap(), "12\n34");
        assert!(extract("x", "[").is_err());
        assert!(diff("a\n", "b\n").contains("-a"));
    }
}
