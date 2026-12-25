use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::Rng;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenKind {
    UuidV4,
    UuidV7,
    NanoId,
    RandomHex,
    RandomBase64,
    RandomPassword,
}

impl GenKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::UuidV4 => "UUID v4",
            Self::UuidV7 => "UUID v7（有序）",
            Self::NanoId => "NanoID",
            Self::RandomHex => "随机 Hex 密钥",
            Self::RandomBase64 => "随机 Base64 密钥",
            Self::RandomPassword => "高强度随机密码",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GenOptions {
    pub kind: GenKind,
    pub count: usize,
    pub length: usize,
    pub uppercase: bool,
    pub no_hyphens: bool,
}

const NANO_ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_-";
const PASS_ALPHABET: &[u8] =
    b"23456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz!@#$%^&*-_=+";

pub fn generate_batch(opts: GenOptions) -> String {
    let count = opts.count.clamp(1, 200);
    let len = opts.length.clamp(8, 128);
    let mut rng = rand::rng();
    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        let mut item = match opts.kind {
            GenKind::UuidV4 => {
                let u = Uuid::new_v4();
                if opts.no_hyphens {
                    u.simple().to_string()
                } else {
                    u.hyphenated().to_string()
                }
            }
            GenKind::UuidV7 => {
                let u = Uuid::now_v7();
                if opts.no_hyphens {
                    u.simple().to_string()
                } else {
                    u.hyphenated().to_string()
                }
            }
            GenKind::NanoId => (0..len)
                .map(|_| NANO_ALPHABET[rng.random_range(0..NANO_ALPHABET.len())] as char)
                .collect(),
            GenKind::RandomHex => {
                let byte_len = len.div_ceil(2);
                let mut bytes = vec![0u8; byte_len];
                rng.fill(&mut bytes[..]);
                let mut s = hex::encode(bytes);
                s.truncate(len);
                s
            }
            GenKind::RandomBase64 => {
                let byte_len = (len * 3).div_ceil(4);
                let mut bytes = vec![0u8; byte_len];
                rng.fill(&mut bytes[..]);
                let mut s = URL_SAFE_NO_PAD.encode(bytes);
                s.truncate(len);
                s
            }
            GenKind::RandomPassword => (0..len)
                .map(|_| PASS_ALPHABET[rng.random_range(0..PASS_ALPHABET.len())] as char)
                .collect(),
        };
        if opts.uppercase
            && matches!(
                opts.kind,
                GenKind::UuidV4 | GenKind::UuidV7 | GenKind::RandomHex
            )
        {
            item = item.to_ascii_uppercase();
        }
        out.push(item);
    }
    out.join("\n")
}
