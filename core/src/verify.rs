//! Scan check: decode the picture we just drew, like a phone camera would, and make sure
//! it reads back exactly the text we meant. Masukaba never saves a code that fails this.
//!
//! Two independent decoders are used: rxing (a Rust port of ZXing, the reader inside
//! most Android phones) and rqrr. A code passes if either reads it back exactly; a
//! *wrong* read from either one is always reported.

use image::RgbaImage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scan {
    /// Read back exactly the expected text.
    Ok,
    /// No code found (too little contrast, logo too big, colors inverted...).
    Unreadable,
    /// Found a code but the text differs (should never happen; reported as a bug).
    Mismatch(String),
}

/// Flattens onto white (transparent PNGs are printed/shown on white), converts to grey.
fn luma(img: &RgbaImage) -> Vec<u8> {
    img.pixels()
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            let c = |v: u8| v as f32 * a + 255.0 * (1.0 - a);
            (0.299 * c(p[0]) + 0.587 * c(p[1]) + 0.114 * c(p[2])) as u8
        })
        .collect()
}

fn decode_zxing(img: &RgbaImage) -> Option<String> {
    let (w, h) = img.dimensions();
    let mut hints = rxing::DecodeHints::default()
        .with(rxing::DecodeHintValue::TryHarder(true))
        .with(rxing::DecodeHintValue::CharacterSet("UTF-8".to_string()));
    rxing::helpers::detect_in_luma_with_hints(
        luma(img),
        w,
        h,
        Some(rxing::BarcodeFormat::QR_CODE),
        &mut hints,
    )
    .ok()
    .map(|r| r.getText().to_string())
}

pub fn decode(img: &RgbaImage) -> Vec<String> {
    let mut out: Vec<String> = decode_zxing(img).into_iter().collect();
    let (w, h) = img.dimensions();
    let grey = |x: usize, y: usize| {
        let p = img.get_pixel(x as u32, y as u32);
        let a = p[3] as f32 / 255.0;
        let c = |v: u8| v as f32 * a + 255.0 * (1.0 - a);
        (0.299 * c(p[0]) + 0.587 * c(p[1]) + 0.114 * c(p[2])) as u8
    };
    let mut prep = rqrr::PreparedImage::prepare_from_greyscale(w as usize, h as usize, grey);
    out.extend(
        prep.detect_grids()
            .into_iter()
            .filter_map(|g| g.decode().ok().map(|(_, s)| s)),
    );
    out
}

/// Tries the picture as drawn, then smaller and softer copies (closer to what a phone
/// camera sees), because some decoders are stricter than real phones about crisp
/// rounded corners. Any exact read counts; a wrong read is always reported.
pub fn check(img: &RgbaImage, expected: &str) -> Scan {
    let mut found = decode(img);
    if !found.iter().any(|s| s == expected) {
        let (w, h) = img.dimensions();
        for f in [0.5f32, 0.35] {
            let small = image::imageops::resize(
                img,
                ((w as f32 * f) as u32).max(64),
                ((h as f32 * f) as u32).max(64),
                image::imageops::FilterType::Triangle,
            );
            found.extend(decode(&small));
            if found.iter().any(|s| s == expected) {
                break;
            }
        }
    }
    if let Some(s) = found.iter().find(|s| *s != expected) {
        return Scan::Mismatch(s.clone());
    }
    if found.iter().any(|s| s == expected) {
        Scan::Ok
    } else if let Some(s) = found.into_iter().next() {
        Scan::Mismatch(s)
    } else {
        Scan::Unreadable
    }
}
