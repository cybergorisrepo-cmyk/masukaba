//! Ready-to-print sheets (sign, table tent, business cards, sticker sheet) as PDF or PNG.
//! Pages are drawn at 300 dpi so the code prints sharp on any office or home printer.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{imageops, Rgb, RgbImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::Write;

pub const DPI: f32 = 300.0;
static FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Fredoka-Bold.ttf");
static FONT_SEMI: &[u8] = include_bytes!("../assets/fonts/Fredoka-SemiBold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Paper {
    Letter,
    A4,
}

impl Paper {
    /// (width, height) in inches.
    pub fn inches(self) -> (f32, f32) {
        match self {
            Paper::Letter => (8.5, 11.0),
            Paper::A4 => (210.0 / 25.4, 297.0 / 25.4),
        }
    }
    pub fn pixels(self) -> (u32, u32) {
        let (w, h) = self.inches();
        ((w * DPI).round() as u32, (h * DPI).round() as u32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Template {
    /// One big sign: headline, code, details (Wi-Fi name/password, etc.).
    Sign,
    /// Fold in half; stands on a table and reads from both sides.
    TableTent,
    /// 10 business-card-size cards (3.5 x 2 in) to cut out.
    Cards,
    /// 20 small square stickers with a short label.
    Stickers,
}

impl Template {
    pub const ALL: [Template; 4] = [
        Template::Sign,
        Template::TableTent,
        Template::Cards,
        Template::Stickers,
    ];
}

/// Everything printed besides the code itself. Text comes from the app (translated).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub template: Template,
    pub paper: Paper,
    pub headline: String,
    /// Extra lines under the code, e.g. "Network: Hippo Café", "Password: watermelon42".
    pub details: Vec<String>,
    /// Small text at the very bottom (business name, hours...). May be empty.
    pub footer: String,
    /// Headline color, RGB.
    pub accent: [u8; 3],
    /// Draw thin gray cut/fold guides.
    pub guides: bool,
}

/// Draws the pages. `code` should be the square QR image (any size; it's re-scaled crisp).
pub fn pages(sheet: &Sheet, code: &RgbaImage) -> Vec<RgbImage> {
    let (w, h) = sheet.paper.pixels();
    let mut page = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
    let ink = Rgb([0x2b, 0x21, 0x60]);
    let accent = Rgb(sheet.accent);
    let inch = DPI as i32;
    match sheet.template {
        Template::Sign => {
            let margin = (0.75 * DPI) as i32;
            let mut y = margin + (0.4 * DPI) as i32;
            y = text_block(
                &mut page,
                &sheet.headline,
                FONT_BOLD,
                170.0,
                w as i32 / 2,
                y,
                w as i32 - 2 * margin,
                accent,
                3,
            );
            let side = ((w as f32 - 2.0 * margin as f32) * 0.78) as u32;
            let side = side.min((h as i32 - y - 4 * inch) as u32);
            y += (0.35 * DPI) as i32;
            paste_code(&mut page, code, (w - side) / 2, y as u32, side);
            y += side as i32 + (0.35 * DPI) as i32;
            for d in &sheet.details {
                y = text_block(
                    &mut page,
                    d,
                    FONT_SEMI,
                    84.0,
                    w as i32 / 2,
                    y,
                    w as i32 - 2 * margin,
                    ink,
                    2,
                );
            }
            if !sheet.footer.is_empty() {
                text_block(
                    &mut page,
                    &sheet.footer,
                    FONT_SEMI,
                    44.0,
                    w as i32 / 2,
                    h as i32 - margin - 60,
                    w as i32 - 2 * margin,
                    ink,
                    1,
                );
            }
        }
        Template::TableTent => {
            // Each half is drawn upright, then the top half is rotated 180° so both sides
            // read correctly once the sheet is folded along the middle.
            let half_h = h / 2;
            let mut half = RgbImage::from_pixel(w, half_h, Rgb([255, 255, 255]));
            let margin = (0.6 * DPI) as i32;
            let mut y = margin;
            y = text_block(
                &mut half,
                &sheet.headline,
                FONT_BOLD,
                124.0,
                w as i32 / 2,
                y,
                w as i32 - 2 * margin,
                accent,
                2,
            );
            let reserve = 0.45 * DPI * (sheet.details.len() as f32) + 0.9 * DPI;
            let side = ((half_h as f32 - y as f32 - reserve).max(1.5 * DPI)) as u32;
            y += (0.2 * DPI) as i32;
            paste_code(&mut half, code, (w - side) / 2, y as u32, side);
            y += side as i32 + (0.2 * DPI) as i32;
            for d in &sheet.details {
                y = text_block(
                    &mut half,
                    d,
                    FONT_SEMI,
                    64.0,
                    w as i32 / 2,
                    y,
                    w as i32 - 2 * margin,
                    ink,
                    1,
                );
            }
            if !sheet.footer.is_empty() {
                text_block(
                    &mut half,
                    &sheet.footer,
                    FONT_SEMI,
                    38.0,
                    w as i32 / 2,
                    half_h as i32 - margin / 2 - 50,
                    w as i32 - 2 * margin,
                    ink,
                    1,
                );
            }
            let top = imageops::rotate180(&half);
            imageops::replace(&mut page, &top, 0, 0);
            imageops::replace(&mut page, &half, 0, half_h as i64);
            if sheet.guides {
                dashed_h(&mut page, half_h as i32, 0, w as i32);
            }
        }
        Template::Cards => {
            let (cw, ch) = ((3.5 * DPI) as i32, (2.0 * DPI) as i32);
            let (cols, rows) = (2, 5);
            let x0 = (w as i32 - cols * cw) / 2;
            let y0 = (h as i32 - rows * ch) / 2;
            for r in 0..rows {
                for c in 0..cols {
                    let (cx, cy) = (x0 + c * cw, y0 + r * ch);
                    let pad = (0.16 * DPI) as i32;
                    let side = (ch - 2 * pad) as u32;
                    paste_code(&mut page, code, (cx + pad) as u32, (cy + pad) as u32, side);
                    let tx = cx + pad + side as i32 + pad / 2;
                    let tw = cw - (tx - cx) - pad;
                    let mut ty = cy + pad + 10;
                    ty = text_block_left(
                        &mut page,
                        &sheet.headline,
                        FONT_BOLD,
                        44.0,
                        tx,
                        ty,
                        tw,
                        accent,
                        3,
                    );
                    for d in &sheet.details {
                        ty = text_block_left(&mut page, d, FONT_SEMI, 30.0, tx, ty + 6, tw, ink, 2);
                    }
                    if !sheet.footer.is_empty() {
                        text_block_left(
                            &mut page,
                            &sheet.footer,
                            FONT_SEMI,
                            26.0,
                            tx,
                            cy + ch - pad - 34,
                            tw,
                            ink,
                            1,
                        );
                    }
                    if sheet.guides {
                        rect_outline(&mut page, cx, cy, cw, ch);
                    }
                }
            }
        }
        Template::Stickers => {
            let cell = (1.75 * DPI) as i32;
            let (cols, rows) = (4, 5);
            let x0 = (w as i32 - cols * cell) / 2;
            let y0 = (h as i32 - rows * cell) / 2;
            for r in 0..rows {
                for c in 0..cols {
                    let (cx, cy) = (x0 + c * cell, y0 + r * cell);
                    let label = !sheet.headline.is_empty();
                    let side = (cell as f32 * if label { 0.74 } else { 0.86 }) as u32;
                    paste_code(
                        &mut page,
                        code,
                        (cx + (cell - side as i32) / 2) as u32,
                        (cy + (cell as f32 * 0.06) as i32) as u32,
                        side,
                    );
                    if label {
                        text_block(
                            &mut page,
                            &sheet.headline,
                            FONT_BOLD,
                            30.0,
                            cx + cell / 2,
                            cy + side as i32 + 26,
                            cell - 30,
                            accent,
                            1,
                        );
                    }
                    if sheet.guides {
                        rect_outline(&mut page, cx, cy, cell, cell);
                    }
                }
            }
        }
    }
    vec![page]
}

fn paste_code(page: &mut RgbImage, code: &RgbaImage, x: u32, y: u32, side: u32) {
    // Nearest-neighbour keeps module edges sharp when scaling a crisp source up;
    // the caller renders the code at (or near) the final size, so it's rarely needed.
    let filter = if code.width() >= side {
        imageops::FilterType::Lanczos3
    } else {
        imageops::FilterType::Nearest
    };
    let scaled = imageops::resize(code, side, side, filter);
    for (dx, dy, p) in scaled.enumerate_pixels() {
        let (px, py) = (x + dx, y + dy);
        if px < page.width() && py < page.height() {
            let a = p[3] as u32;
            let under = page.get_pixel(px, py);
            let mix = |o: u8, u: u8| ((o as u32 * a + u as u32 * (255 - a)) / 255) as u8;
            page.put_pixel(
                px,
                py,
                Rgb([
                    mix(p[0], under[0]),
                    mix(p[1], under[1]),
                    mix(p[2], under[2]),
                ]),
            );
        }
    }
}

fn wrap(text: &str, font: &FontRef, px: f32, max_w: i32) -> Vec<String> {
    let sf = font.as_scaled(PxScale::from(px));
    let width = |s: &str| {
        s.chars()
            .map(|c| sf.h_advance(font.glyph_id(c)))
            .sum::<f32>()
    };
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut cur = String::new();
        for word in para.split(' ') {
            let trial = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{cur} {word}")
            };
            if width(&trial) as i32 <= max_w || cur.is_empty() {
                cur = trial;
            } else {
                lines.push(std::mem::take(&mut cur));
                cur = word.to_string();
            }
        }
        lines.push(cur);
    }
    lines
}

/// Centered, wrapped text; shrinks to fit `max_lines`. Returns the y below the block.
#[allow(clippy::too_many_arguments)]
fn text_block(
    img: &mut RgbImage,
    text: &str,
    font: &[u8],
    px: f32,
    cx: i32,
    y: i32,
    max_w: i32,
    color: Rgb<u8>,
    max_lines: usize,
) -> i32 {
    draw_block(img, text, font, px, y, max_w, color, max_lines, |w| {
        cx - w / 2
    })
}

#[allow(clippy::too_many_arguments)]
fn text_block_left(
    img: &mut RgbImage,
    text: &str,
    font: &[u8],
    px: f32,
    x: i32,
    y: i32,
    max_w: i32,
    color: Rgb<u8>,
    max_lines: usize,
) -> i32 {
    draw_block(img, text, font, px, y, max_w, color, max_lines, |_| x)
}

#[allow(clippy::too_many_arguments)]
fn draw_block(
    img: &mut RgbImage,
    text: &str,
    font: &[u8],
    px: f32,
    y: i32,
    max_w: i32,
    color: Rgb<u8>,
    max_lines: usize,
    x_for: impl Fn(i32) -> i32,
) -> i32 {
    if text.trim().is_empty() {
        return y;
    }
    let font = FontRef::try_from_slice(font).expect("bundled font");
    let mut size = px;
    let mut lines = wrap(text, &font, size, max_w);
    while lines.len() > max_lines && size > px * 0.45 {
        size *= 0.9;
        lines = wrap(text, &font, size, max_w);
    }
    // Still too many lines: keep the first ones and end with an ellipsis.
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(l) = lines.last_mut() {
            l.push('…');
        }
    }
    let sf = font.as_scaled(PxScale::from(size));
    let line_h = (sf.ascent() - sf.descent() + sf.line_gap()) * 1.05;
    let mut base = y as f32 + sf.ascent();
    for line in &lines {
        let w: f32 = line.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum();
        let mut pen = x_for(w as i32) as f32;
        let mut prev = None;
        for ch in line.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                pen += sf.kern(p, gid);
            }
            let g = gid.with_scale_and_position(PxScale::from(size), ab_glyph::point(pen, base));
            if let Some(outline) = font.outline_glyph(g) {
                let bb = outline.px_bounds();
                outline.draw(|gx, gy, cov| {
                    let (x, y) = (bb.min.x as i32 + gx as i32, bb.min.y as i32 + gy as i32);
                    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
                        let u = img.get_pixel(x as u32, y as u32);
                        let m = |o: u8, u: u8| (o as f32 * cov + u as f32 * (1.0 - cov)) as u8;
                        img.put_pixel(
                            x as u32,
                            y as u32,
                            Rgb([m(color[0], u[0]), m(color[1], u[1]), m(color[2], u[2])]),
                        );
                    }
                });
            }
            pen += sf.h_advance(gid);
            prev = Some(gid);
        }
        base += line_h;
    }
    (base - sf.ascent()) as i32 + (size * 0.15) as i32
}

fn dashed_h(img: &mut RgbImage, y: i32, x0: i32, x1: i32) {
    let c = Rgb([190, 190, 200]);
    for x in x0..x1 {
        if (x / 24) % 2 == 0 {
            for t in 0..3 {
                let yy = y - 1 + t;
                if yy >= 0 && (yy as u32) < img.height() && x >= 0 && (x as u32) < img.width() {
                    img.put_pixel(x as u32, yy as u32, c);
                }
            }
        }
    }
}

fn rect_outline(img: &mut RgbImage, x: i32, y: i32, w: i32, h: i32) {
    let c = Rgb([215, 215, 222]);
    let mut put = |px: i32, py: i32| {
        if px >= 0 && py >= 0 && (px as u32) < img.width() && (py as u32) < img.height() {
            img.put_pixel(px as u32, py as u32, c);
        }
    };
    for i in 0..w {
        put(x + i, y);
        put(x + i, y + h - 1);
    }
    for i in 0..h {
        put(x, y + i);
        put(x + w - 1, y + i);
    }
}

/// Minimal PDF: one full-page image per page (Flate-compressed RGB), exact paper size.
pub fn pdf(pages: &[RgbImage], paper: Paper, title: &str) -> Vec<u8> {
    let (wi, hi) = paper.inches();
    let (wp, hp) = (wi * 72.0, hi * 72.0);
    let mut out: Vec<u8> = Vec::new();
    let mut offsets: Vec<usize> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let n = pages.len();
    // Object numbers: 1 catalog, 2 pages, 3 info, then per page: page, content, image.
    let obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(out.len());
        let id = offsets.len();
        writeln!(out, "{id} 0 obj").unwrap();
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };
    obj(&mut out, &mut offsets, b"<< /Type /Catalog /Pages 2 0 R >>");
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + i * 3)).collect();
    obj(
        &mut out,
        &mut offsets,
        format!("<< /Type /Pages /Kids [{}] /Count {n} >>", kids.join(" ")).as_bytes(),
    );
    let safe: String = title
        .chars()
        .filter(|c| c.is_ascii() && !"()\\".contains(*c))
        .collect();
    obj(
        &mut out,
        &mut offsets,
        format!("<< /Title ({safe}) /Producer (Masukaba by KoolHippo LLC) >>").as_bytes(),
    );
    for (i, pg) in pages.iter().enumerate() {
        let (pid, cid, iid) = (4 + i * 3, 5 + i * 3, 6 + i * 3);
        debug_assert_eq!(offsets.len() + 1, pid);
        obj(
            &mut out,
            &mut offsets,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wp:.2} {hp:.2}] /Contents {cid} 0 R /Resources << /XObject << /Im0 {iid} 0 R >> >> >>"
            )
            .as_bytes(),
        );
        let content = format!("q {wp:.2} 0 0 {hp:.2} 0 0 cm /Im0 Do Q");
        obj(
            &mut out,
            &mut offsets,
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            )
            .as_bytes(),
        );
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(pg.as_raw()).unwrap();
        let data = z.finish().unwrap();
        let mut body = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            pg.width(),
            pg.height(),
            data.len()
        )
        .into_bytes();
        body.extend_from_slice(&data);
        body.extend_from_slice(b"\nendstream");
        obj(&mut out, &mut offsets, &body);
    }
    let xref = out.len();
    write!(out, "xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).unwrap();
    for o in &offsets {
        writeln!(out, "{o:010} 00000 n ").unwrap();
    }
    write!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        offsets.len() + 1
    )
    .unwrap();
    out
}

/// The size (px) to render the code at for a template, so it is never scaled up.
pub fn code_px(t: Template, paper: Paper) -> u32 {
    let (w, _) = paper.pixels();
    match t {
        Template::Sign => (w as f32 * 0.7) as u32,
        Template::TableTent => (w as f32 * 0.45) as u32,
        Template::Cards => (1.7 * DPI) as u32,
        Template::Stickers => (1.5 * DPI) as u32,
    }
}

/// Convenience: a page as RGBA (for previews and PNG export).
pub fn to_rgba(p: &RgbImage) -> RgbaImage {
    RgbaImage::from_fn(p.width(), p.height(), |x, y| {
        let c = p.get_pixel(x, y);
        Rgba([c[0], c[1], c[2], 255])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;

    fn sheet(t: Template, paper: Paper) -> Sheet {
        Sheet {
            template: t,
            paper,
            headline: "Free Wi-Fi! Scan to join".into(),
            details: vec![
                "Network: Hippo Café".into(),
                "Password: watermelon42".into(),
            ],
            footer: "Ana's Bakery · Open 7–3".into(),
            accent: [0xd9, 0x82, 0x1a],
            guides: true,
        }
    }

    #[test]
    fn every_template_prints_and_the_code_still_scans() {
        let mut d = Design::new(Payload::Wifi {
            ssid: "Hippo Café".into(),
            password: "watermelon42".into(),
            security: WifiSecurity::Wpa,
            hidden: false,
        });
        d.style.dots = Dots::Rounded;
        let text = d.payload.encode().unwrap();
        for paper in [Paper::Letter, Paper::A4] {
            for t in Template::ALL {
                let b = build(&d, code_px(t, paper)).unwrap();
                let pg = pages(&sheet(t, paper), &b.image);
                assert_eq!(pg[0].dimensions(), paper.pixels());
                // Scan the printed page (downscaled like a phone photo).
                let small = imageops::resize(
                    &to_rgba(&pg[0]),
                    pg[0].width() / 3,
                    pg[0].height() / 3,
                    imageops::FilterType::Triangle,
                );
                let found = verify::decode(&small);
                assert!(
                    found.iter().any(|s| s == &text),
                    "{t:?} {paper:?}: {found:?}"
                );
                let pdf = pdf(&pg, paper, "Masukaba test");
                assert!(pdf.starts_with(b"%PDF-1.4"));
                assert!(pdf.ends_with(b"%%EOF\n"));
            }
        }
    }

    #[test]
    fn long_headline_shrinks_not_overflows() {
        let long = "A ".repeat(200);
        let mut s = sheet(Template::Sign, Paper::Letter);
        s.headline = long;
        let code = RgbaImage::from_pixel(100, 100, Rgba([0, 0, 0, 255]));
        let _ = pages(&s, &code); // must not panic
    }
}
