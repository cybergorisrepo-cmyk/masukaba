//! Turns text into a QR matrix and draws it (PNG pixels or SVG), with colors, round dots
//! and an optional center logo. Every drawing is checked by `verify` before it is saved.

use image::{imageops, Rgba, RgbaImage};
use qrcode::{Color, EcLevel, QrCode};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dots {
    Square,
    Rounded,
    Circle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// Code color, RGB.
    pub fg: [u8; 3],
    /// Background, RGB. `None` = transparent (PNG/SVG only; printing uses white).
    pub bg: Option<[u8; 3]>,
    pub dots: Dots,
    /// Rounded finder (corner) squares.
    pub round_corners: bool,
    /// White margin around the code, in modules. 4 is the standard; fewer can fail to scan.
    pub quiet_zone: u32,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            fg: [0x1b, 0x16, 0x3a],
            bg: Some([255, 255, 255]),
            dots: Dots::Square,
            round_corners: false,
            quiet_zone: 4,
        }
    }
}

/// Things that make a code hard or impossible to scan. Shown as gentle warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StyleWarning {
    /// Code is lighter than its background ("inverted"); many scanners can't read it.
    Inverted,
    /// Not enough contrast between code and background.
    LowContrast,
    /// Quiet zone smaller than 2 modules.
    ThinMargin,
}

fn lum(c: [u8; 3]) -> f64 {
    let f = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}

/// WCAG contrast ratio, 1.0 ..= 21.0.
pub fn contrast(a: [u8; 3], b: [u8; 3]) -> f64 {
    let (x, y) = (lum(a), lum(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

impl Style {
    pub fn warnings(&self) -> Vec<StyleWarning> {
        let bg = self.bg.unwrap_or([255, 255, 255]);
        let mut w = Vec::new();
        if lum(self.fg) > lum(bg) {
            w.push(StyleWarning::Inverted);
        }
        if contrast(self.fg, bg) < 4.0 {
            w.push(StyleWarning::LowContrast);
        }
        if self.quiet_zone < 2 {
            w.push(StyleWarning::ThinMargin);
        }
        w
    }
}

/// A finished QR matrix.
#[derive(Clone, Debug)]
pub struct Matrix {
    pub width: usize,
    dark: Vec<bool>,
    pub ec: EcLevel,
}

impl Matrix {
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.width + x]
    }
    /// True when (x, y) is inside one of the three 7x7 corner finder patterns.
    pub fn in_finder(&self, x: usize, y: usize) -> bool {
        let w = self.width;
        (x < 7 && y < 7) || (x >= w - 7 && y < 7) || (x < 7 && y >= w - 7)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// Text is too long to fit in any QR code at this error-correction level.
    TooLong,
}

/// Builds the matrix. With a logo we use level H (30% recovery) so the covered middle
/// still reads; otherwise M (15%), which keeps codes smaller and easier to scan.
pub fn matrix(text: &str, with_logo: bool) -> Result<Matrix, RenderError> {
    let ec = if with_logo { EcLevel::H } else { EcLevel::M };
    let code = if text.is_ascii() {
        QrCode::with_error_correction_level(text.as_bytes(), ec)
            .map_err(|_| RenderError::TooLong)?
    } else {
        utf8_code(text, ec)?
    };
    let width = code.width();
    let dark = code
        .to_colors()
        .into_iter()
        .map(|c| c == Color::Dark)
        .collect();
    Ok(Matrix { width, dark, ec })
}

/// Non-English text gets an ECI "this is UTF-8" marker so phones don't guess another
/// character set (without it, Japanese or emoji can come out garbled).
fn utf8_code(text: &str, ec: EcLevel) -> Result<QrCode, RenderError> {
    use qrcode::bits::Bits;
    use qrcode::Version;
    for v in 1..=40 {
        let mut bits = Bits::new(Version::Normal(v));
        let ok = bits.push_eci_designator(26).is_ok()
            && bits.push_byte_data(text.as_bytes()).is_ok()
            && bits.push_terminator(ec).is_ok();
        if ok {
            return QrCode::with_bits(bits, ec).map_err(|_| RenderError::TooLong);
        }
    }
    Err(RenderError::TooLong)
}

/// Fraction of the code's width the logo may cover (by side). 0.22 side = ~5% area,
/// well inside what level H can repair.
pub const LOGO_SIDE: f32 = 0.22;

/// Draws the code as an RGBA image `size` x `size` pixels (best at multiples of the module count).
pub fn raster(m: &Matrix, style: &Style, size: u32, logo: Option<&RgbaImage>) -> RgbaImage {
    let total = m.width as u32 + 2 * style.quiet_zone;
    let px = size as f32 / total as f32;
    let bg = match style.bg {
        Some(c) => Rgba([c[0], c[1], c[2], 255]),
        None => Rgba([0, 0, 0, 0]),
    };
    let fg = Rgba([style.fg[0], style.fg[1], style.fg[2], 255]);
    let mut img = RgbaImage::from_pixel(size, size, bg);
    let off = style.quiet_zone as f32 * px;
    let mut cover = vec![0f32; (size * size) as usize];

    for y in 0..m.width {
        for x in 0..m.width {
            if m.in_finder(x, y) {
                continue;
            }
            if m.get(x, y) {
                let (x0, y0) = (off + x as f32 * px, off + y as f32 * px);
                match style.dots {
                    Dots::Circle => {
                        let inset = px * 0.06;
                        fill_into(
                            &mut cover,
                            size,
                            x0 + inset,
                            y0 + inset,
                            px - 2.0 * inset,
                            0.5,
                        );
                    }
                    Dots::Rounded => fill_into(&mut cover, size, x0, y0, px, 0.32),
                    // square modules: pad by a hair so neighbours join without seams
                    Dots::Square => {
                        fill_into(&mut cover, size, x0 - 0.01, y0 - 0.01, px + 0.02, 0.0)
                    }
                }
            }
        }
    }
    // Finder patterns: 7x7 ring, 3x3 eye.
    let finders = [(0usize, 0usize), (m.width - 7, 0), (0, m.width - 7)];
    let rk = if style.round_corners { 0.15 } else { 0.0 };
    let mut ring = vec![0f32; (size * size) as usize];
    {
        for &(fx, fy) in &finders {
            let x0 = off + fx as f32 * px;
            let y0 = off + fy as f32 * px;
            // outer 7x7 into `ring`, inner 5x5 hole subtracted, 3x3 eye added
            let mut tmp = vec![0f32; (size * size) as usize];
            fill_into(&mut tmp, size, x0, y0, 7.0 * px, rk);
            let mut hole = vec![0f32; (size * size) as usize];
            fill_into(&mut hole, size, x0 + px, y0 + px, 5.0 * px, rk);
            for i in 0..tmp.len() {
                ring[i] = (ring[i] + (tmp[i] - hole[i]).max(0.0)).min(1.0);
            }
            fill_into(&mut ring, size, x0 + 2.0 * px, y0 + 2.0 * px, 3.0 * px, rk);
        }
        for i in 0..cover.len() {
            cover[i] = (cover[i] + ring[i]).min(1.0);
        }
    }
    for (i, p) in img.pixels_mut().enumerate() {
        let a = cover[i];
        if a > 0.0 {
            *p = blend(*p, fg, a);
        }
    }
    if let Some(logo) = logo {
        stamp_logo(&mut img, logo, style, size);
    }
    img
}

/// Anti-aliased fill (4x4 subsamples per pixel) of a rounded square; `round` = corner
/// radius as a fraction of the side (0 = square, 0.5 = circle).
fn fill_into(buf: &mut [f32], size: u32, x0: f32, y0: f32, s: f32, round: f32) {
    let r = s * round;
    let (ix0, iy0) = (x0.floor().max(0.0) as u32, y0.floor().max(0.0) as u32);
    let (ix1, iy1) = (
        ((x0 + s).ceil() as u32).min(size),
        ((y0 + s).ceil() as u32).min(size),
    );
    for py in iy0..iy1 {
        for pxl in ix0..ix1 {
            let mut hit = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let fx = pxl as f32 + (sx as f32 + 0.5) / 4.0 - x0;
                    let fy = py as f32 + (sy as f32 + 0.5) / 4.0 - y0;
                    if fx < 0.0 || fy < 0.0 || fx > s || fy > s {
                        continue;
                    }
                    if r > 0.0 {
                        let cx = fx.clamp(r, s - r);
                        let cy = fy.clamp(r, s - r);
                        if (fx - cx).powi(2) + (fy - cy).powi(2) > r * r {
                            continue;
                        }
                    }
                    hit += 1;
                }
            }
            let i = (py * size + pxl) as usize;
            buf[i] = (buf[i] + hit as f32 / 16.0).min(1.0);
        }
    }
}

fn blend(under: Rgba<u8>, over: Rgba<u8>, a: f32) -> Rgba<u8> {
    let ua = under[3] as f32 / 255.0;
    let oa = a;
    let out_a = oa + ua * (1.0 - oa);
    if out_a <= 0.0 {
        return Rgba([0, 0, 0, 0]);
    }
    let mix = |o: u8, u: u8| ((o as f32 * oa + u as f32 * ua * (1.0 - oa)) / out_a).round() as u8;
    Rgba([
        mix(over[0], under[0]),
        mix(over[1], under[1]),
        mix(over[2], under[2]),
        (out_a * 255.0).round() as u8,
    ])
}

/// Puts the logo in the middle on a rounded plate in the background color.
fn stamp_logo(img: &mut RgbaImage, logo: &RgbaImage, style: &Style, size: u32) {
    let total = size as f32;
    let side =
        (total * LOGO_SIDE * (1.0 - 2.0 * style.quiet_zone as f32 / 50.0).max(0.6)).round() as u32;
    let plate = side + (side as f32 * 0.16) as u32;
    let bg = style.bg.unwrap_or([255, 255, 255]);
    let px0 = (size - plate) / 2;
    let rad = plate as f32 * 0.22;
    for y in 0..plate {
        for x in 0..plate {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let cx = fx.clamp(rad, plate as f32 - rad);
            let cy = fy.clamp(rad, plate as f32 - rad);
            if (fx - cx).powi(2) + (fy - cy).powi(2) <= rad * rad {
                img.put_pixel(px0 + x, px0 + y, Rgba([bg[0], bg[1], bg[2], 255]));
            }
        }
    }
    let (lw, lh) = logo.dimensions();
    if lw == 0 || lh == 0 {
        return;
    }
    let scale = side as f32 / lw.max(lh) as f32;
    let (nw, nh) = (
        ((lw as f32 * scale).round() as u32).max(1),
        ((lh as f32 * scale).round() as u32).max(1),
    );
    let small = imageops::resize(logo, nw, nh, imageops::FilterType::Lanczos3);
    let (x, y) = ((size - nw) / 2, (size - nh) / 2);
    imageops::overlay(img, &small, x as i64, y as i64);
}

/// Encapsulated PostScript (vector), for print shops and older design programs.
/// The code is 3 inches wide; any logo is embedded as a picture on its plate.
pub fn eps(m: &Matrix, style: &Style, logo: Option<&RgbaImage>) -> String {
    let total = m.width as f32 + 2.0 * style.quiet_zone as f32;
    let size = 216.0_f32; // points = 3 in
    let u = size / total;
    let q = style.quiet_zone as f32;
    let rgb = |c: [u8; 3]| {
        format!(
            "{:.4} {:.4} {:.4} setrgbcolor",
            c[0] as f32 / 255.0,
            c[1] as f32 / 255.0,
            c[2] as f32 / 255.0
        )
    };
    let mut s = String::new();
    s.push_str("%!PS-Adobe-3.0 EPSF-3.0\n");
    s.push_str(&format!(
        "%%BoundingBox: 0 0 {} {}\n",
        size as u32, size as u32
    ));
    s.push_str(&format!("%%HiResBoundingBox: 0 0 {size:.2} {size:.2}\n"));
    s.push_str("%%Title: QR code made with Masukaba\n%%Creator: Masukaba by KoolHippo LLC\n%%Pages: 1\n%%EndComments\n");
    // Flip to a top-left origin and work in module units.
    s.push_str(&format!(
        "gsave 0 {size} translate {u:.6} {neg:.6} scale\n",
        neg = -u
    ));
    // rr: x y w h r -> rounded-rectangle path
    s.push_str("/rr { /r exch def /h exch def /w exch def /y exch def /x exch def\n x r add y moveto x w add y x w add y h add r arct x w add y h add x y h add r arct\n x y h add x y r arct x y x w add y r arct closepath } bind def\n");
    if let Some(bg) = style.bg {
        s.push_str(&format!("{} 0 0 {total} {total} rectfill\n", rgb(bg)));
    }
    s.push_str(&format!("{}\n", rgb(style.fg)));
    for y in 0..m.width {
        for x in 0..m.width {
            if !m.get(x, y) || m.in_finder(x, y) {
                continue;
            }
            let (fx, fy) = (x as f32 + q, y as f32 + q);
            match style.dots {
                Dots::Square => s.push_str(&format!("{fx} {fy} 1 1 rectfill\n")),
                Dots::Rounded => s.push_str(&format!("newpath {fx} {fy} 1 1 0.32 rr fill\n")),
                Dots::Circle => s.push_str(&format!(
                    "newpath {} {} 0.44 0 360 arc fill\n",
                    fx + 0.5,
                    fy + 0.5
                )),
            }
        }
    }
    let rk = if style.round_corners { 0.15 } else { 0.0 };
    for (fx, fy) in [(0usize, 0usize), (m.width - 7, 0), (0, m.width - 7)] {
        let (x, y) = (fx as f32 + q, fy as f32 + q);
        // Ring: outer 7x7 minus inner 5x5 (even-odd fill), then the 3x3 eye.
        if rk > 0.0 {
            s.push_str(&format!(
                "newpath {x} {y} 7 7 {} rr {} {} 5 5 {} rr eofill\n",
                7.0 * rk,
                x + 1.0,
                y + 1.0,
                5.0 * rk
            ));
            s.push_str(&format!(
                "newpath {} {} 3 3 {} rr fill\n",
                x + 2.0,
                y + 2.0,
                3.0 * rk
            ));
        } else {
            s.push_str(&format!(
                "newpath {x} {y} moveto 7 0 rlineto 0 7 rlineto -7 0 rlineto closepath {} {} moveto 5 0 rlineto 0 5 rlineto -5 0 rlineto closepath eofill\n",
                x + 1.0,
                y + 1.0
            ));
            s.push_str(&format!("{} {} 3 3 rectfill\n", x + 2.0, y + 2.0));
        }
    }
    if let Some(logo) = logo {
        let side = total * LOGO_SIDE * (1.0 - 2.0 * q / 50.0).max(0.6);
        let plate = side * 1.16;
        let c = total / 2.0;
        let bg = style.bg.unwrap_or([255, 255, 255]);
        s.push_str(&format!(
            "{} newpath {} {} {plate} {plate} {} rr fill\n",
            rgb(bg),
            c - plate / 2.0,
            c - plate / 2.0,
            plate * 0.22
        ));
        // Fit the logo in a square, flattened onto the plate color.
        let (lw, lh) = logo.dimensions();
        if lw > 0 && lh > 0 {
            let scale = 256.0 / lw.max(lh) as f32;
            let (nw, nh) = if scale < 1.0 {
                (
                    ((lw as f32 * scale).round() as u32).max(1),
                    ((lh as f32 * scale).round() as u32).max(1),
                )
            } else {
                (lw, lh)
            };
            let small = imageops::resize(logo, nw, nh, imageops::FilterType::Lanczos3);
            let fit = side / nw.max(nh) as f32;
            let (dw, dh) = (nw as f32 * fit, nh as f32 * fit);
            s.push_str(&format!(
                "gsave {} {} translate {dw} {dh} scale\n/pic {} string def\n{nw} {nh} 8 [{nw} 0 0 {nh} 0 0] {{ currentfile pic readhexstring pop }} false 3 colorimage\n",
                c - dw / 2.0,
                c - dh / 2.0,
                nw * 3
            ));
            let mut line = 0;
            for p in small.pixels() {
                let a = p[3] as u32;
                for k in 0..3 {
                    let v = (p[k] as u32 * a + bg[k] as u32 * (255 - a)) / 255;
                    s.push_str(&format!("{v:02x}"));
                }
                line += 1;
                if line % 24 == 0 {
                    s.push('\n');
                }
            }
            s.push_str("\ngrestore\n");
        }
    }
    s.push_str("grestore\nshowpage\n%%EOF\n");
    s
}

/// Vector SVG. Logos are embedded as a PNG data URI so the file stays self-contained.
pub fn svg(m: &Matrix, style: &Style, logo_png: Option<&[u8]>) -> String {
    let total = m.width as u32 + 2 * style.quiet_zone;
    let q = style.quiet_zone as f32;
    let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {t} {t}\" width=\"{w}\" height=\"{w}\" shape-rendering=\"{sr}\">\n<title>QR code made with Masukaba (KoolHippo LLC)</title>\n",
        t = total,
        w = total * 10,
        sr = if style.dots == Dots::Square && !style.round_corners { "crispEdges" } else { "geometricPrecision" }
    );
    if let Some(bg) = style.bg {
        s.push_str(&format!(
            "<rect width=\"{t}\" height=\"{t}\" fill=\"{}\"/>\n",
            hex(bg),
            t = total
        ));
    }
    let fg = hex(style.fg);
    let mut path = String::new();
    for y in 0..m.width {
        for x in 0..m.width {
            if !m.get(x, y) || m.in_finder(x, y) {
                continue;
            }
            let (fx, fy) = (x as f32 + q, y as f32 + q);
            match style.dots {
                Dots::Square => path.push_str(&format!("M{fx} {fy}h1v1h-1z")),
                Dots::Rounded => {
                    let r = 0.32;
                    path.push_str(&format!(
                        "M{a} {fy}h{b}a{r} {r} 0 0 1 {r} {r}v{b}a{r} {r} 0 0 1 -{r} {r}h-{b}a{r} {r} 0 0 1 -{r} -{r}v-{b}a{r} {r} 0 0 1 {r} -{r}z",
                        a = fx + r,
                        b = 1.0 - 2.0 * r
                    ))
                }
                Dots::Circle => {
                    s.push_str(&format!(
                        "<circle cx=\"{}\" cy=\"{}\" r=\"0.44\" fill=\"{fg}\"/>",
                        fx + 0.5,
                        fy + 0.5
                    ));
                }
            }
        }
    }
    if !path.is_empty() {
        s.push_str(&format!("<path fill=\"{fg}\" d=\"{path}\"/>\n"));
    }
    let rr = |n: f32| if style.round_corners { n * 0.15 } else { 0.0 };
    for (fx, fy) in [(0usize, 0usize), (m.width - 7, 0), (0, m.width - 7)] {
        let (x, y) = (fx as f32 + q, fy as f32 + q);
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"6\" height=\"6\" rx=\"{}\" fill=\"none\" stroke=\"{fg}\" stroke-width=\"1\"/>",
            x + 0.5,
            y + 0.5,
            rr(6.0)
        ));
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"3\" height=\"3\" rx=\"{}\" fill=\"{fg}\"/>\n",
            x + 2.0,
            y + 2.0,
            rr(3.0)
        ));
    }
    if let Some(png) = logo_png {
        let side = total as f32 * LOGO_SIDE * (1.0 - 2.0 * q / 50.0).max(0.6);
        let plate = side * 1.16;
        let c = total as f32 / 2.0;
        let bg = hex(style.bg.unwrap_or([255, 255, 255]));
        s.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{plate}\" height=\"{plate}\" rx=\"{}\" fill=\"{bg}\"/>",
            c - plate / 2.0,
            c - plate / 2.0,
            plate * 0.22
        ));
        s.push_str(&format!(
            "<image x=\"{}\" y=\"{}\" width=\"{side}\" height=\"{side}\" preserveAspectRatio=\"xMidYMid meet\" href=\"data:image/png;base64,{}\"/>\n",
            c - side / 2.0,
            c - side / 2.0,
            base64(png)
        ));
    }
    s.push_str("</svg>\n");
    s
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len().div_ceil(3) * 4);
    for ch in data.chunks(3) {
        let n = (ch[0] as u32) << 16
            | (*ch.get(1).unwrap_or(&0) as u32) << 8
            | *ch.get(2).unwrap_or(&0) as u32;
        o.push(T[(n >> 18) as usize & 63] as char);
        o.push(T[(n >> 12) as usize & 63] as char);
        o.push(if ch.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        o.push(if ch.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contrast_values() {
        assert!((contrast([0, 0, 0], [255, 255, 255]) - 21.0).abs() < 0.01);
        assert!((contrast([10, 10, 10], [10, 10, 10]) - 1.0).abs() < 0.001);
    }
    #[test]
    fn warnings() {
        let mut s = Style::default();
        assert!(s.warnings().is_empty());
        s.fg = [255, 255, 255];
        s.bg = Some([0, 0, 0]);
        assert!(s.warnings().contains(&StyleWarning::Inverted));
        s.fg = [200, 200, 200];
        s.bg = Some([255, 255, 255]);
        assert!(s.warnings().contains(&StyleWarning::LowContrast));
        s.quiet_zone = 1;
        assert!(s.warnings().contains(&StyleWarning::ThinMargin));
    }
    #[test]
    fn b64() {
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"M"), "TQ==");
    }
    #[test]
    fn ec_level() {
        assert_eq!(matrix("hi", true).unwrap().ec, EcLevel::H);
        assert_eq!(matrix("hi", false).unwrap().ec, EcLevel::M);
        assert!(matrix(&"x".repeat(3000), true).is_err());
    }
}
