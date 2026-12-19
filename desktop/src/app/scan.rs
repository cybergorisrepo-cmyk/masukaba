//! Scan tab: read a QR code from a picture, a screenshot or the clipboard, show what is
//! inside, and point out links that deserve a second look. Fully offline.

use super::*;
use masukaba_core::inspect::{inspect, Inspected, Risk};

#[derive(Default)]
pub struct ScanState {
    picture: Option<TextureHandle>,
    results: Vec<Inspected>,
    /// A picture was read but no code was found.
    none_found: bool,
}

/// Finds every QR code in a picture. Tries the picture as-is, smaller copies (closer to
/// what a phone camera sees) and an inverted copy (light codes on dark backgrounds).
pub fn find_codes(img: &image::RgbaImage) -> Vec<String> {
    let mut img = img.clone();
    let (w, h) = img.dimensions();
    if w.max(h) > 2000 {
        let f = 2000.0 / w.max(h) as f32;
        img = image::imageops::resize(
            &img,
            ((w as f32 * f) as u32).max(1),
            ((h as f32 * f) as u32).max(1),
            image::imageops::FilterType::Triangle,
        );
    }
    let mut found: Vec<String> = Vec::new();
    fn add(found: &mut Vec<String>, v: Vec<String>) {
        for s in v {
            if !found.contains(&s) {
                found.push(s);
            }
        }
    }
    add(&mut found, core::verify::decode(&img));
    if found.is_empty() {
        for f in [0.5f32, 0.33] {
            let (w, h) = img.dimensions();
            let small = image::imageops::resize(
                &img,
                ((w as f32 * f) as u32).max(32),
                ((h as f32 * f) as u32).max(32),
                image::imageops::FilterType::Triangle,
            );
            add(&mut found, core::verify::decode(&small));
            if !found.is_empty() {
                break;
            }
        }
    }
    if found.is_empty() {
        let mut inv = img.clone();
        for p in inv.pixels_mut() {
            p[0] = 255 - p[0];
            p[1] = 255 - p[1];
            p[2] = 255 - p[2];
        }
        add(&mut found, core::verify::decode(&inv));
    }
    found
}

impl App {
    pub(super) fn scan_image(&mut self, ctx: &egui::Context, img: image::RgbaImage) {
        let found = find_codes(&img);
        log::info!("scan: {} code(s) found", found.len());
        let thumb = {
            let (w, h) = img.dimensions();
            let f = (480.0 / w.max(h) as f32).min(1.0);
            image::imageops::resize(
                &img,
                ((w as f32 * f) as u32).max(1),
                ((h as f32 * f) as u32).max(1),
                image::imageops::FilterType::Triangle,
            )
        };
        let ci = egui::ColorImage::from_rgba_unmultiplied(
            [thumb.width() as usize, thumb.height() as usize],
            thumb.as_raw(),
        );
        self.scan.picture = Some(ctx.load_texture("scanpic", ci, TextureOptions::LINEAR));
        self.scan.none_found = found.is_empty();
        self.scan.results = found.iter().map(|t| inspect(t)).collect();
        self.tab = Tab::Scan;
    }

    /// Returns false when the bytes are not a picture we can open.
    pub(super) fn scan_bytes(&mut self, ctx: &egui::Context, bytes: &[u8]) -> bool {
        match core::load_logo(bytes) {
            Ok(img) => {
                self.scan_image(ctx, img);
                true
            }
            Err(_) => false,
        }
    }

    pub(super) fn scan_open(&mut self, ctx: &egui::Context, now: f64) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg", "gif", "bmp", "webp"])
            .pick_file()
        else {
            return;
        };
        let ok = std::fs::read(&p)
            .map(|b| self.scan_bytes(ctx, &b))
            .unwrap_or(false);
        if !ok {
            let m = self.s(S::E_logo);
            self.say(m, false, now);
        }
    }

    pub(super) fn scan_paste(&mut self, ctx: &egui::Context, now: f64) {
        let img = arboard::Clipboard::new()
            .and_then(|mut c| c.get_image())
            .ok()
            .and_then(|d| {
                image::RgbaImage::from_raw(d.width as u32, d.height as u32, d.bytes.into_owned())
            });
        match img {
            Some(img) => self.scan_image(ctx, img),
            None => {
                let m = self.s(S::Scan_none);
                self.say(m, false, now);
            }
        }
    }

    pub(super) fn scan_tab(&mut self, ui: &mut Ui, now: f64) {
        let ctx = ui.ctx().clone();
        let lang = self.lang;
        let l = |k| t(lang, k);
        egui::Panel::left("scanleft")
            .resizable(false)
            .exact_size(400.0)
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                card(ui, |ui| {
                    ui.label(RichText::new(l(S::Tab_scan)).font(brand(19.0)).color(ink()));
                    ui.label(l(S::Scan_intro));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add(primary(l(S::Open_picture))).clicked() {
                            self.scan_open(&ctx, now);
                        }
                        if ui.button(l(S::Paste_image)).clicked() {
                            self.scan_paste(&ctx, now);
                        }
                    });
                    if let Some(tex) = &self.scan.picture {
                        ui.add_space(8.0);
                        let ts = tex.resolution_vec2();
                        let side = ui.available_width().min(360.0);
                        let f = (side / ts.x).min(side / ts.y).min(1.0);
                        ui.add(egui::Image::new(tex).fit_to_exact_size(ts * f));
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                if self.scan.none_found {
                    ui.add_space(30.0);
                    badge(ui, false, l(S::Scan_none));
                    return;
                }
                if self.scan.results.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        ui.label(RichText::new(l(S::Drop_here)).size(16.0));
                    });
                    return;
                }
                let mut make = None;
                let mut copy = None;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (i, r) in self.scan.results.iter().enumerate() {
                            card(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(l(S::Scan_found))
                                            .font(brand(18.0))
                                            .color(ink()),
                                    );
                                    ui.label(
                                        RichText::new(l(kind_label(r.kind())))
                                            .color(AMBER)
                                            .strong(),
                                    );
                                });
                                egui::ScrollArea::vertical()
                                    .id_salt(("scantext", i))
                                    .max_height(160.0)
                                    .show(ui, |ui| {
                                        let mut txt = r.text.clone();
                                        ui.add(
                                            egui::TextEdit::multiline(&mut txt)
                                                .font(egui::TextStyle::Monospace)
                                                .desired_width(f32::INFINITY)
                                                .interactive(true),
                                        );
                                    });
                                let is_link = matches!(
                                    r.payload,
                                    Some(Payload::Link { .. }) | Some(Payload::Review { .. })
                                ) || !r.risks.is_empty();
                                if r.risks.is_empty() {
                                    if is_link {
                                        badge(ui, true, l(S::R_none));
                                    }
                                } else {
                                    ui.colored_label(
                                        warn(),
                                        RichText::new(l(S::Heads_up)).strong(),
                                    );
                                    for k in &r.risks {
                                        ui.colored_label(
                                            warn(),
                                            format!("• {}", risk_text(lang, k)),
                                        );
                                    }
                                }
                                ui.horizontal(|ui| {
                                    // Never offer to copy a code that shows signs of a trick.
                                    if r.payload.is_some()
                                        && !r.risks.iter().any(Risk::tricky)
                                        && ui.add(primary(l(S::Make_copy))).clicked()
                                    {
                                        make = Some(i);
                                    }
                                    if ui.button(l(S::Copy_text)).clicked() {
                                        copy = Some(i);
                                    }
                                });
                            });
                            ui.add_space(8.0);
                        }
                    });
                if let Some(i) = copy {
                    let text = self.scan.results[i].text.clone();
                    ui.ctx().copy_text(text);
                    let m = l(S::Copied);
                    self.say(m, true, now);
                }
                if let Some(i) = make {
                    if let Some(p) = self.scan.results[i].payload.clone() {
                        self.design.payload = p;
                        self.design.name.clear();
                        self.editing = None;
                        self.sheet_user_edited = false;
                        self.tab = Tab::Make;
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_code_in_a_bigger_picture_and_inverted() {
        let d = Design::new(Payload::Link {
            url: "https://koolhippo.com/scan-test".into(),
        });
        let code = core::build(&d, 300).unwrap().image;
        // A "screenshot": the code somewhere on a large gray canvas.
        let mut shot = image::RgbaImage::from_pixel(1400, 900, image::Rgba([200, 200, 205, 255]));
        image::imageops::overlay(&mut shot, &code, 700, 400);
        assert_eq!(
            find_codes(&shot),
            vec!["https://koolhippo.com/scan-test".to_string()]
        );
        // Light code on a dark background.
        let mut inv = code.clone();
        for p in inv.pixels_mut() {
            p[0] = 255 - p[0];
            p[1] = 255 - p[1];
            p[2] = 255 - p[2];
        }
        assert_eq!(
            find_codes(&inv),
            vec!["https://koolhippo.com/scan-test".to_string()]
        );
        // Nothing to find.
        assert!(find_codes(&image::RgbaImage::from_pixel(
            300,
            300,
            image::Rgba([255; 4])
        ))
        .is_empty());
    }
}
