use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::io::Cursor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QrErrorLevel {
    L,
    M,
    Q,
    H,
}

#[derive(Clone, Debug)]
pub struct QrOptions<'a> {
    pub size: u32,
    pub ecc: QrErrorLevel,
    pub margin: u32,
    pub logo_bytes: Option<&'a [u8]>,
}

fn rounded_rect_contains(x: f32, y: f32, w: f32, h: f32, r: f32) -> bool {
    let rx = if x < r {
        r - x
    } else if x > w - r {
        x - (w - r)
    } else {
        0.0
    };
    let ry = if y < r {
        r - y
    } else if y > h - r {
        y - (h - r)
    } else {
        0.0
    };
    rx * rx + ry * ry <= r * r
}

fn blend_pixel(dst: &mut image::Rgba<u8>, src: image::Rgba<u8>) {
    let a = src[3] as u32;
    if a == 0 {
        return;
    }
    if a == 255 {
        *dst = src;
        return;
    }
    let inv = 255 - a;
    for i in 0..3 {
        dst[i] = ((src[i] as u32 * a + dst[i] as u32 * inv + 127) / 255) as u8;
    }
    dst[3] = 255;
}

/// Generate a high-contrast QR code PNG, optionally embedding a centered logo
/// on a rounded white backing plate.
pub fn generate_qr_png(content: &str, opts: &QrOptions<'_>) -> Result<Vec<u8>> {
    if content.trim().is_empty() {
        bail!("请输入要生成二维码的内容");
    }
    if content.len() > 2953 {
        bail!("内容过长，二维码最多支持约 2953 字节");
    }
    let size = opts.size.clamp(160, 2048);
    let ecc = if opts.logo_bytes.is_some() {
        qrcode::EcLevel::H
    } else {
        match opts.ecc {
            QrErrorLevel::L => qrcode::EcLevel::L,
            QrErrorLevel::M => qrcode::EcLevel::M,
            QrErrorLevel::Q => qrcode::EcLevel::Q,
            QrErrorLevel::H => qrcode::EcLevel::H,
        }
    };
    let code = qrcode::QrCode::with_error_correction_level(content.as_bytes(), ecc)
        .context("二维码生成失败：内容可能超出当前容错率容量限制")?;
    let modules = code.width() as u32;
    let quiet: u32 = opts.margin.min(12);
    let total_modules = modules + quiet * 2;
    let scale = (size / total_modules).max(1);
    let qr_px = total_modules * scale;
    let offset = (size - qr_px) / 2;

    let bg = image::Rgba([255u8, 255, 255, 255]);
    let fg = image::Rgba([23u8, 30, 27, 255]);
    let mut canvas = image::RgbaImage::from_pixel(size, size, bg);

    for my in 0..modules {
        for mx in 0..modules {
            if code[(mx as usize, my as usize)] == qrcode::Color::Dark {
                let px0 = offset + (mx + quiet) * scale;
                let py0 = offset + (my + quiet) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        canvas.put_pixel(px0 + dx, py0 + dy, fg);
                    }
                }
            }
        }
    }

    if let Some(bytes) = opts.logo_bytes {
        let logo = image::load_from_memory(bytes)
            .context("无法读取中心图片，请选择 PNG、JPG、WebP、BMP、GIF 或 ICO 文件")?;
        let inner_px = modules * scale;
        let plate_side = ((inner_px as f32) * 0.24).round().max(24.0) as u32;
        let pad = ((plate_side as f32) * 0.13).round().max(4.0) as u32;
        let max_logo = plate_side.saturating_sub(pad * 2).max(12);
        let resized = logo
            .resize(max_logo, max_logo, image::imageops::FilterType::Lanczos3)
            .to_rgba8();

        let plate_x0 = (size - plate_side) / 2;
        let plate_y0 = (size - plate_side) / 2;
        let radius = ((plate_side as f32) * 0.18).max(4.0);
        let border_color = image::Rgba([226u8, 233, 227, 255]);

        for py in 0..plate_side {
            for px in 0..plate_side {
                let fx = px as f32 + 0.5;
                let fy = py as f32 + 0.5;
                let side_f = plate_side as f32;
                if rounded_rect_contains(fx, fy, side_f, side_f, radius) {
                    let is_border = !rounded_rect_contains(
                        fx - 1.5,
                        fy - 1.5,
                        side_f - 3.0,
                        side_f - 3.0,
                        (radius - 1.5).max(1.0),
                    );
                    canvas.put_pixel(
                        plate_x0 + px,
                        plate_y0 + py,
                        if is_border { border_color } else { bg },
                    );
                }
            }
        }

        let logo_x0 = (size - resized.width()) / 2;
        let logo_y0 = (size - resized.height()) / 2;
        for ly in 0..resized.height() {
            for lx in 0..resized.width() {
                let dst = canvas.get_pixel_mut(logo_x0 + lx, logo_y0 + ly);
                blend_pixel(dst, *resized.get_pixel(lx, ly));
            }
        }
    }

    let mut out = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(canvas)
        .write_to(&mut out, image::ImageFormat::Png)
        .context("PNG 编码失败")?;
    Ok(out.into_inner())
}

// --- Local Image Convert / Resize / Compress / Base64 Data URL ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageOutputFormat {
    Png,
    Jpeg,
    WebP,
}

impl ImageOutputFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::WebP => "image/webp",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPG",
            Self::WebP => "WebP",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageProcessOptions {
    pub format: ImageOutputFormat,
    pub jpeg_quality: u8,
    pub max_width: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct ImageProcessResult {
    pub bytes: Vec<u8>,
    pub preview_png: Vec<u8>,
    pub orig_width: u32,
    pub orig_height: u32,
    pub new_width: u32,
    pub new_height: u32,
    pub orig_bytes: usize,
    pub new_bytes: usize,
    pub data_url: String,
}

pub fn process_image(input_bytes: &[u8], opts: ImageProcessOptions) -> Result<ImageProcessResult> {
    let img = image::load_from_memory(input_bytes)
        .context("无法解析图片，支持 PNG、JPG、WebP、BMP、GIF、ICO")?;
    let (orig_width, orig_height) = (img.width(), img.height());
    let processed = match opts.max_width {
        Some(limit) if limit > 0 && orig_width > limit => {
            let new_h = ((orig_height as f64) * (limit as f64 / orig_width as f64))
                .round()
                .max(1.0) as u32;
            img.resize(limit, new_h, image::imageops::FilterType::Lanczos3)
        }
        _ => img,
    };
    let (new_width, new_height) = (processed.width(), processed.height());

    let mut encoded = Cursor::new(Vec::new());
    match opts.format {
        ImageOutputFormat::Png => {
            processed
                .write_to(&mut encoded, image::ImageFormat::Png)
                .context("PNG 编码失败")?;
        }
        ImageOutputFormat::Jpeg => {
            let rgb = processed.to_rgb8();
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut encoded,
                opts.jpeg_quality.clamp(10, 100),
            );
            enc.encode_image(&rgb).context("JPEG 编码失败")?;
        }
        ImageOutputFormat::WebP => {
            processed
                .write_to(&mut encoded, image::ImageFormat::WebP)
                .context("WebP 编码失败")?;
        }
    }
    let bytes = encoded.into_inner();
    let new_bytes = bytes.len();

    let preview_png = if opts.format == ImageOutputFormat::Png {
        bytes.clone()
    } else {
        let mut p = Cursor::new(Vec::new());
        let thumb = if new_width > 512 || new_height > 512 {
            processed.thumbnail(512, 512)
        } else {
            processed
        };
        thumb
            .write_to(&mut p, image::ImageFormat::Png)
            .context("生成预览图失败")?;
        p.into_inner()
    };

    let data_url = format!(
        "data:{};base64,{}",
        opts.format.mime(),
        STANDARD.encode(&bytes)
    );
    Ok(ImageProcessResult {
        bytes,
        preview_png,
        orig_width,
        orig_height,
        new_width,
        new_height,
        orig_bytes: input_bytes.len(),
        new_bytes,
        data_url,
    })
}

pub fn data_url_to_image_bytes(input: &str) -> Result<Vec<u8>> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("请输入图片 Base64 或 Data URL");
    }
    let b64 = match trimmed.split_once("base64,") {
        Some((_, rest)) => rest,
        None => trimmed,
    };
    let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = STANDARD.decode(&clean).context("无效 Base64 图片数据")?;
    // Verify it is actually a decodable image.
    image::load_from_memory(&bytes).context("解码后的数据不是有效图片格式")?;
    Ok(bytes)
}
