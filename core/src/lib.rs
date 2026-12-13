//! Masukaba core: free, open-source QR codes that never expire.
//! Copyright (C) 2026 KoolHippo LLC. Licensed under the Apache License 2.0.
//!
//! No network code lives here (or anywhere in Masukaba). Codes are *static*: the data is
//! in the picture, so nobody can switch them off, cap their scans or redirect them.

pub mod batch;
pub mod inspect;
pub mod payload;
pub mod print;
pub mod render;
pub mod verify;

pub use payload::{Kind, PayApp, Payload, PayloadError, WifiSecurity};
pub use render::{Dots, Style, StyleWarning};
pub use verify::Scan;

use image::RgbaImage;
use serde::{Deserialize, Serialize};

/// One saved design ("My codes").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Design {
    pub name: String,
    pub payload: Payload,
    pub style: Style,
    /// PNG bytes of the center logo, if any (base64 in JSON).
    #[serde(default, with = "opt_b64", skip_serializing_if = "Option::is_none")]
    pub logo_png: Option<Vec<u8>>,
}

/// Saved colors, dots and logo ("brand kit"), applied to any code in one click.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BrandKit {
    pub name: String,
    pub style: Style,
    #[serde(default, with = "opt_b64", skip_serializing_if = "Option::is_none")]
    pub logo_png: Option<Vec<u8>>,
}

impl Design {
    pub fn new(payload: Payload) -> Self {
        Design {
            name: String::new(),
            payload,
            style: Style::default(),
            logo_png: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BuildError {
    Payload(PayloadError),
    TooLong,
    BadLogo,
}

/// A rendered, scan-checked code ready to show or export.
pub struct Built {
    pub text: String,
    pub matrix: render::Matrix,
    pub image: RgbaImage,
    pub scan: Scan,
    pub warnings: Vec<StyleWarning>,
}

pub fn load_logo(png_or_jpeg: &[u8]) -> Result<RgbaImage, BuildError> {
    // Refuse oversized pictures (and "decompression bombs") before decoding.
    if png_or_jpeg.len() > 20 * 1024 * 1024 {
        return Err(BuildError::BadLogo);
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(300 * 1024 * 1024);
    let mut reader = image::ImageReader::new(std::io::Cursor::new(png_or_jpeg))
        .with_guessed_format()
        .map_err(|_| BuildError::BadLogo)?;
    reader.limits(limits);
    reader
        .decode()
        .map(|i| i.to_rgba8())
        .map_err(|_| BuildError::BadLogo)
}

/// Re-encodes any supported logo picture as a small PNG (max 512 px) for saving.
pub fn normalize_logo(bytes: &[u8]) -> Result<Vec<u8>, BuildError> {
    let img = load_logo(bytes)?;
    let img = if img.width().max(img.height()) > 512 {
        image::imageops::resize(
            &img,
            512.min(img.width()),
            512.min(img.height()),
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let (w, h) = img.dimensions();
    let s = w.max(h);
    let img = if w != h && s <= 512 {
        let mut sq = RgbaImage::new(s, s);
        image::imageops::overlay(&mut sq, &img, ((s - w) / 2) as i64, ((s - h) / 2) as i64);
        sq
    } else {
        img
    };
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .map_err(|_| BuildError::BadLogo)?;
    Ok(out)
}

/// Encodes, draws at `size` px, and scan-checks the result.
pub fn build(d: &Design, size: u32) -> Result<Built, BuildError> {
    let text = d.payload.encode().map_err(BuildError::Payload)?;
    let logo = match &d.logo_png {
        Some(b) => Some(load_logo(b)?),
        None => None,
    };
    let m = render::matrix(&text, logo.is_some()).map_err(|_| BuildError::TooLong)?;
    let image = render::raster(&m, &d.style, size, logo.as_ref());
    // Scan-check on a copy flattened onto the background a printer/screen would use.
    let scan = verify::check(&image, &text);
    Ok(Built {
        warnings: d.style.warnings(),
        text,
        matrix: m,
        image,
        scan,
    })
}

pub fn png_bytes(img: &RgbaImage) -> Vec<u8> {
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .expect("in-memory PNG");
    out
}

mod opt_b64 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &Option<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(b) => s.serialize_some(&crate::render::base64(b)),
            None => s.serialize_none(),
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<u8>>, D::Error> {
        let o: Option<String> = Option::deserialize(d)?;
        Ok(o.and_then(|s| unb64(&s)))
    }
    fn unb64(s: &str) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(s.len() / 4 * 3);
        let mut buf = 0u32;
        let mut n = 0;
        for c in s.bytes() {
            let v = match c {
                b'A'..=b'Z' => c - b'A',
                b'a'..=b'z' => c - b'a' + 26,
                b'0'..=b'9' => c - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                b'=' => break,
                b'\r' | b'\n' => continue,
                _ => return None,
            } as u32;
            buf = buf << 6 | v;
            n += 6;
            if n >= 8 {
                n -= 8;
                out.push((buf >> n) as u8);
            }
        }
        Some(out)
    }
}
