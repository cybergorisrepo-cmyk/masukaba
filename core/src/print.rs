//! Ready-to-print sheets (sign, table tent, flyers, mini signs, business cards, stickers)
//! as PDF or PNG, for one code or a whole batch.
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
    /// Two half-page flyers (code on the left, text on the right) to cut apart.
    Flyer,
    /// Four quarter-page mini signs: menus, doors, counters, shelves.
    MiniSign,
    /// 10 business-card-size cards (3.5 x 2 in) to cut out.
    Cards,
    /// 20 small square stickers with a short label.
    Stickers,
}

impl Template {
    pub const ALL: [Template; 6] = [
        Template::Sign,
        Template::TableTent,
        Template::Flyer,
        Template::MiniSign,
        Template::Cards,
        Template::Stickers,
    ];
    /// How many codes fit on one page.
    pub fn per_page(self) -> usize {
        match self {
            Template::Sign | Template::TableTent => 1,
            Template::Flyer => 2,
            Template::MiniSign => 4,
            Template::Cards => 10,
            Template::Stickers => 20,
        }
    }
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

/// One code on a batch sheet, with its own label (replaces the sheet's headline) and
/// optional details (replace the sheet's details).
pub struct Item<'a> {
    pub code: &'a RgbaImage,
    pub headline: Option<String>,
    pub details: Option<Vec<String>>,
}

/// Where each code goes on a page: (x, y, w, h) in pixels.
pub fn slot_rects(t: Template, paper: Paper) -> Vec<(i32, i32, i32, i32)> {
    let (w, h) = paper.pixels();
    let (w, h) = (w as i32, h as i32);
    let grid = |cw: i32, ch: i32, cols: i32, rows: i32| {
        let x0 = (w - cols * cw) / 2;
        let y0 = (h - rows * ch) / 2;
        let mut v = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                v.push((x0 + c * cw, y0 + r * ch, cw, ch));
            }
        }
        v
    };
    match t {
        Template::Sign => vec![(0, 0, w, h)],
        Template::TableTent => vec![(0, h / 2, w, h / 2)],
        Template::Flyer => vec![(0, 0, w, h / 2), (0, h / 2, w, h - h / 2)],
        Template::MiniSign => grid(w / 2, h / 2, 2, 2),
        Template::Cards => grid((3.5 * DPI) as i32, (2.0 * DPI) as i32, 2, 5),
        Template::Stickers => grid((1.75 * DPI) as i32, (1.75 * DPI) as i32, 4, 5),
    }
}

/// Draws one page full of the same code.
pub fn pages(sheet: &Sheet, code: &RgbaImage) -> Vec<RgbImage> {
    let item = Item {
        code,
        headline: None,
        details: None,
    };
    let n = sheet.template.per_page();
    let refs: Vec<&Item> = std::iter::repeat_n(&item, n).collect();
    vec![draw_page(sheet, &refs)]
}

/// Draws as many pages as needed, one slot per item (batch printing).
pub fn pages_batch(sheet: &Sheet, items: &[Item]) -> Vec<RgbImage> {
    items
        .chunks(sheet.template.per_page())
        .map(|chunk| draw_page(sheet, &chunk.iter().collect::<Vec<_>>()))
        .collect()
}

struct Ink {
    ink: Rgb<u8>,
    accent: Rgb<u8>,
}

fn draw_page(sheet: &Sheet, items: &[&Item]) -> RgbImage {
    let (w, h) = sheet.paper.pixels();
    let mut page = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
    let c = Ink {
        ink: Rgb([0x2b, 0x21, 0x60]),
        accent: Rgb(sheet.accent),
    };
    let rects = slot_rects(sheet.template, sheet.paper);
    for (i, rect) in rects.iter().enumerate() {
        let Some(item) = items.get(i) else { break };
        let headline = item.headline.as_deref().unwrap_or(&sheet.headline);
        let details = item.details.as_deref().unwrap_or(&sheet.details);
        let text = SlotText {
            headline,
            details,
            footer: &sheet.footer,
        };
        match sheet.template {
            Template::Sign => vertical(&mut page, *rect, &text, item.code, 1.0, &c),
            Template::MiniSign => {
                vertical(&mut page, *rect, &text, item.code, 0.5, &c);
                if sheet.guides {
                    rect_outline(&mut page, rect.0, rect.1, rect.2, rect.3);
                }
            }
            Template::TableTent => table_tent(&mut page, &text, item.code, &c, sheet.guides),
            Template::Flyer => {
                horizontal(
                    &mut page,
                    *rect,
                    &text,
                    item.code,
                    (150.0, 84.0, 44.0),
                    0.3,
                    4,
                    &c,
                );
                if sheet.guides && i == 0 {
                    dashed_h(&mut page, rect.1 + rect.3, 0, w as i32);
                }
            }
            Template::Cards => {
                horizontal(
                    &mut page,
                    *rect,
                    &text,
                    item.code,
                    (44.0, 30.0, 26.0),
                    0.16,
                    3,
                    &c,
                );
                if sheet.guides {
                    rect_outline(&mut page, rect.0, rect.1, rect.2, rect.3);
                }
            }
            Template::Stickers => {
                sticker(&mut page, *rect, headline, item.code, &c);
                if sheet.guides {
                    rect_outline(&mut page, rect.0, rect.1, rect.2, rect.3);
                }
            }
        }
    }
    page
}

struct SlotText<'a> {
    headline: &'a str,
    details: &'a [String],
    footer: &'a str,
}

/// Headline on top, big code, details under it, footer at the bottom. `k` scales the
/// layout: 1.0 = full US Letter / A4 page.
fn vertical(
    page: &mut RgbImage,
    r: (i32, i32, i32, i32),
    t: &SlotText,
    code: &RgbaImage,
    k: f32,
    c: &Ink,
) {
    let (x, y0, w, h) = r;
    // Small signs get relatively bigger text and code so they read from a distance.
    let (fk, ck, rk) = if k < 1.0 {
        (k * 1.45, 0.86, 2.2 * k)
    } else {
        (k, 0.78, 4.0)
    };
    let margin = (0.75 * DPI * k) as i32;
    let cx = x + w / 2;
    let tw = w - 2 * margin;
    let mut y = y0 + margin + (0.4 * DPI * k) as i32;
    y = text_block(
        page,
        t.headline,
        FONT_BOLD,
        170.0 * fk,
        cx,
        y,
        tw,
        c.accent,
        3,
    );
    let side = ((w as f32 - 2.0 * margin as f32) * ck) as i32;
    let lines = t.details.len().max(1) as f32;
    let reserve = (rk * DPI * (0.6 + 0.2 * lines.min(3.0))) as i32;
    let side = side.min(y0 + h - y - reserve).max((1.0 * DPI * k) as i32) as u32;
    y += (0.3 * DPI * k) as i32;
    paste_code(
        page,
        code,
        (x + (w - side as i32) / 2) as u32,
        y as u32,
        side,
    );
    y += side as i32 + (0.3 * DPI * k) as i32;
    for d in t.details {
        y = text_block(page, d, FONT_SEMI, 84.0 * fk, cx, y, tw, c.ink, 2);
    }
    if !t.footer.is_empty() {
        let fy = y0 + h - margin - (60.0 * k) as i32;
        text_block(
            page,
            t.footer,
            FONT_SEMI,
            44.0 * fk.max(0.7),
            cx,
            fy.max(y),
            tw,
            c.ink,
            1,
        );
    }
}

/// Code on the left, text on the right (cards and flyers).
#[allow(clippy::too_many_arguments)]
fn horizontal(
    page: &mut RgbImage,
    r: (i32, i32, i32, i32),
    t: &SlotText,
    code: &RgbaImage,
    (head, det, foot): (f32, f32, f32),
    pad_in: f32,
    head_lines: usize,
    c: &Ink,
) {
    let (cx, cy, cw, ch) = r;
    let pad = (pad_in * DPI) as i32;
    let side = (ch - 2 * pad).min(cw / 2) as u32;
    paste_code(
        page,
        code,
        (cx + pad) as u32,
        (cy + (ch - side as i32) / 2) as u32,
        side,
    );
    let tx = cx + pad + side as i32 + pad / 2 + (pad as f32 * 0.5) as i32;
    let tw = cw - (tx - cx) - pad;
    let mut ty = cy + pad + (head * 0.25) as i32;
    ty = text_block_left(
        page, t.headline, FONT_BOLD, head, tx, ty, tw, c.accent, head_lines,
    );
    for d in t.details {
        ty = text_block_left(
            page,
            d,
            FONT_SEMI,
            det,
            tx,
            ty + (det * 0.2) as i32,
            tw,
            c.ink,
            2,
        );
    }
    if !t.footer.is_empty() {
        let fy = cy + ch - pad - (foot * 1.3) as i32;
        text_block_left(
            page,
            t.footer,
            FONT_SEMI,
            foot,
            tx,
            fy.max(ty),
            tw,
            c.ink,
            1,
        );
    }
}

fn sticker(page: &mut RgbImage, r: (i32, i32, i32, i32), label: &str, code: &RgbaImage, c: &Ink) {
    let (cx, cy, cell, _) = r;
    let has_label = !label.trim().is_empty();
    let side = (cell as f32 * if has_label { 0.74 } else { 0.86 }) as u32;
    paste_code(
        page,
        code,
        (cx + (cell - side as i32) / 2) as u32,
        (cy + (cell as f32 * 0.06) as i32) as u32,
        side,
    );
    if has_label {
        text_block(
            page,
            label,
            FONT_BOLD,
            30.0,
            cx + cell / 2,
            cy + side as i32 + 26,
            cell - 30,
            c.accent,
            1,
        );
    }
}

fn table_tent(page: &mut RgbImage, t: &SlotText, code: &RgbaImage, c: &Ink, guides: bool) {
    // Each half is drawn upright, then the top half is rotated 180° so both sides
    // read correctly once the sheet is folded along the middle.
    let (w, h) = page.dimensions();
    let half_h = h / 2;
    let mut half = RgbImage::from_pixel(w, half_h, Rgb([255, 255, 255]));
    let margin = (0.6 * DPI) as i32;
    let mut y = margin;
    y = text_block(
        &mut half,
        t.headline,
        FONT_BOLD,
        124.0,
        w as i32 / 2,
        y,
        w as i32 - 2 * margin,
        c.accent,
        2,
    );
    let reserve = 0.45 * DPI * (t.details.len() as f32) + 0.9 * DPI;
    let side = ((half_h as f32 - y as f32 - reserve).max(1.5 * DPI)) as u32;
    y += (0.2 * DPI) as i32;
    paste_code(&mut half, code, (w - side) / 2, y as u32, side);
    y += side as i32 + (0.2 * DPI) as i32;
    for d in t.details {
        y = text_block(
            &mut half,
            d,
            FONT_SEMI,
            64.0,
            w as i32 / 2,
            y,
            w as i32 - 2 * margin,
            c.ink,
            1,
        );
    }
    if !t.footer.is_empty() {
        text_block(
            &mut half,
            t.footer,
            FONT_SEMI,
            38.0,
            w as i32 / 2,
            half_h as i32 - margin / 2 - 50,
            w as i32 - 2 * margin,
            c.ink,
            1,
        );
    }
    let top = imageops::rotate180(&half);
    imageops::replace(page, &top, 0, 0);
    imageops::replace(page, &half, 0, half_h as i64);
    if guides {
        dashed_h(page, half_h as i32, 0, w as i32);
    }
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
                    let cov = cov.clamp(0.0, 1.0);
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

/// Builds a PDF one page at a time, compressing each page as it arrives so even a
/// several-hundred-page batch never holds every full-size page in memory.
pub struct PdfWriter {
    pages: Vec<(u32, u32, Vec<u8>)>,
}

impl Default for PdfWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfWriter {
    pub fn new() -> Self {
        PdfWriter { pages: Vec::new() }
    }
    pub fn add_page(&mut self, pg: &RgbImage) {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(pg.as_raw()).expect("in-memory write");
        let data = z.finish().expect("in-memory write");
        self.pages.push((pg.width(), pg.height(), data));
    }
    pub fn len(&self) -> usize {
        self.pages.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
    /// Minimal PDF: one full-page image per page (Flate-compressed RGB), exact paper size.
    pub fn finish(self, paper: Paper, title: &str) -> Vec<u8> {
        let (wi, hi) = paper.inches();
        let (wp, hp) = (wi * 72.0, hi * 72.0);
        let mut out: Vec<u8> = Vec::new();
        let mut offsets: Vec<usize> = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let n = self.pages.len();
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
        for (i, (pw, ph, data)) in self.pages.iter().enumerate() {
            let (cid, iid) = (5 + i * 3, 6 + i * 3);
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
            let mut body = format!(
                "<< /Type /XObject /Subtype /Image /Width {pw} /Height {ph} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
                data.len()
            )
            .into_bytes();
            body.extend_from_slice(data);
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
}

/// Minimal PDF from finished pages.
pub fn pdf(pages: &[RgbImage], paper: Paper, title: &str) -> Vec<u8> {
    let mut w = PdfWriter::new();
    for p in pages {
        w.add_page(p);
    }
    w.finish(paper, title)
}

/// The size (px) to render the code at for a template, so it is never scaled up.
pub fn code_px(t: Template, paper: Paper) -> u32 {
    let (w, _) = paper.pixels();
    match t {
        Template::Sign => (w as f32 * 0.7) as u32,
        Template::TableTent => (w as f32 * 0.45) as u32,
        Template::Flyer => (4.9 * DPI) as u32,
        Template::MiniSign => (w as f32 * 0.36) as u32,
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

    #[test]
    fn batch_sheets_put_each_code_in_its_own_slot() {
        let paper = Paper::Letter;
        for t in Template::ALL {
            let n = t.per_page() + 1;
            let texts: Vec<String> = (0..n)
                .map(|i| format!("https://koolhippo.com/item/{i}"))
                .collect();
            let imgs: Vec<_> = texts
                .iter()
                .map(|u| {
                    build(
                        &Design::new(Payload::Link { url: u.clone() }),
                        code_px(t, paper),
                    )
                    .unwrap()
                    .image
                })
                .collect();
            let items: Vec<Item> = imgs
                .iter()
                .enumerate()
                .map(|(i, im)| Item {
                    code: im,
                    headline: Some(format!("Item {i}")),
                    details: None,
                })
                .collect();
            let pg = pages_batch(&sheet(t, paper), &items);
            assert_eq!(pg.len(), 2, "{t:?}");
            let rects = slot_rects(t, paper);
            for (i, want) in texts.iter().enumerate() {
                let page = to_rgba(&pg[i / t.per_page()]);
                let (x, y, w, h) = rects[i % t.per_page()];
                let crop =
                    imageops::crop_imm(&page, x as u32, y as u32, w as u32, h as u32).to_image();
                let found = verify::decode(&crop);
                assert!(found.iter().any(|s| s == want), "{t:?} slot {i}: {found:?}");
            }
        }
    }
}
