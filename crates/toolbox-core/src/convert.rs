use anyhow::{bail, Context, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadixResult {
    pub bin: String,
    pub oct: String,
    pub dec: String,
    pub hex_lower: String,
    pub hex_upper: String,
}

pub fn convert_radix(input: &str, from_base: u32) -> Result<RadixResult> {
    let raw = input.trim().replace(['_', ' '], "");
    if raw.is_empty() {
        bail!("请输入待转换的数字");
    }
    let (neg, body) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw.as_str()),
    };
    let stripped = match from_base {
        2 => body
            .strip_prefix("0b")
            .or_else(|| body.strip_prefix("0B"))
            .unwrap_or(body),
        8 => body
            .strip_prefix("0o")
            .or_else(|| body.strip_prefix("0O"))
            .unwrap_or(body),
        16 => body
            .strip_prefix("0x")
            .or_else(|| body.strip_prefix("0X"))
            .unwrap_or(body),
        _ => body,
    };
    let mag = u128::from_str_radix(stripped, from_base)
        .with_context(|| format!("不是有效的 {from_base} 进制整数"))?;
    let sign = if neg && mag > 0 { "-" } else { "" };
    Ok(RadixResult {
        bin: format!("{sign}{mag:b}"),
        oct: format!("{sign}{mag:o}"),
        dec: format!("{sign}{mag}"),
        hex_lower: format!("{sign}{mag:x}"),
        hex_upper: format!("{sign}{mag:X}"),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorResult {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub u32_rgb: u32,
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h {
        h if h < 60.0 => (c, x, 0.0),
        h if h < 120.0 => (x, c, 0.0),
        h if h < 180.0 => (0.0, c, x),
        h if h < 240.0 => (0.0, x, c),
        h if h < 300.0 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u8, u8) {
    let rf = r as f64 / 255.0;
    let gf = g as f64 / 255.0;
    let bf = b as f64 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d.abs() < 1e-9 {
        return (0, 0, (l * 100.0).round() as u8);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let mut h = if (max - rf).abs() < 1e-9 {
        60.0 * (((gf - bf) / d) % 6.0)
    } else if (max - gf).abs() < 1e-9 {
        60.0 * (((bf - rf) / d) + 2.0)
    } else {
        60.0 * (((rf - gf) / d) + 4.0)
    };
    if h < 0.0 {
        h += 360.0;
    }
    (
        h.round() as u16 % 360,
        (s * 100.0).round() as u8,
        (l * 100.0).round() as u8,
    )
}

pub fn convert_color(input: &str) -> Result<ColorResult> {
    let s = input.trim();
    if s.is_empty() {
        bail!("请输入颜色值（如 #28745A、rgb(40, 116, 90) 或 hsl(159, 49%, 31%)）");
    }
    let (r, g, b) = if let Some(hex_body) = s.strip_prefix('#').or_else(|| {
        if (s.len() == 6 || s.len() == 3) && s.chars().all(|c| c.is_ascii_hexdigit()) {
            Some(s)
        } else {
            None
        }
    }) {
        match hex_body.len() {
            3 => {
                let d: Vec<u8> = hex_body
                    .chars()
                    .map(|c| {
                        let v = c.to_digit(16).context("无效 HEX 颜色")? as u8;
                        Ok(v * 17)
                    })
                    .collect::<Result<_>>()?;
                (d[0], d[1], d[2])
            }
            6 => {
                let r = u8::from_str_radix(&hex_body[0..2], 16).context("无效 HEX 颜色")?;
                let g = u8::from_str_radix(&hex_body[2..4], 16).context("无效 HEX 颜色")?;
                let b = u8::from_str_radix(&hex_body[4..6], 16).context("无效 HEX 颜色")?;
                (r, g, b)
            }
            _ => bail!("HEX 颜色需为 3 位或 6 位（如 #28745A）"),
        }
    } else if s.to_ascii_lowercase().starts_with("rgb(") && s.ends_with(')') {
        let inner = &s[4..s.len() - 1];
        let nums: Vec<u8> = inner
            .split([',', ' '])
            .filter(|p| !p.is_empty())
            .map(|p| p.trim().parse::<u8>().context("RGB 分量需为 0~255"))
            .collect::<Result<_>>()?;
        if nums.len() != 3 {
            bail!("RGB 需包含 3 个数值，例如 rgb(40, 116, 90)");
        }
        (nums[0], nums[1], nums[2])
    } else if s.to_ascii_lowercase().starts_with("hsl(") && s.ends_with(')') {
        let inner = &s[4..s.len() - 1];
        let parts: Vec<&str> = inner.split([',', ' ']).filter(|p| !p.is_empty()).collect();
        if parts.len() != 3 {
            bail!("HSL 需包含 3 个数值，例如 hsl(159, 49%, 31%)");
        }
        let h: f64 = parts[0]
            .trim_end_matches("deg")
            .parse()
            .context("无效色相 H")?;
        let sat: f64 = parts[1]
            .trim_end_matches('%')
            .parse()
            .context("无效饱和度 S")?;
        let lig: f64 = parts[2]
            .trim_end_matches('%')
            .parse()
            .context("无效亮度 L")?;
        hsl_to_rgb(
            h,
            (sat / 100.0).clamp(0.0, 1.0),
            (lig / 100.0).clamp(0.0, 1.0),
        )
    } else {
        bail!("无法识别颜色格式，支持 #RRGGBB、#RGB、rgb(r,g,b)、hsl(h,s%,l%)");
    };

    let (h, sat, lig) = rgb_to_hsl(r, g, b);
    let u32_rgb = ((r as u32) << 16) | ((g as u32) << 8) | (b as u32);
    Ok(ColorResult {
        r,
        g,
        b,
        hex: format!("#{r:02X}{g:02X}{b:02X}"),
        rgb: format!("rgb({r}, {g}, {b})"),
        hsl: format!("hsl({h}, {sat}%, {lig}%)"),
        u32_rgb,
    })
}
