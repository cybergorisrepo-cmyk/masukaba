//! The Kodzy window: Make / Print / Batch / Scan / My codes.

mod batch;
mod scan;

use crate::i18n::{t, Lang, S};
use crate::storage::{self, Library, ThemeChoice};
use eframe::egui::{
    self, Color32, CornerRadius, Margin, RichText, Stroke, TextureHandle, TextureOptions, Ui, Vec2,
};
use masukaba_core::print::{self, Paper, Sheet, Template};
use masukaba_core::{
    self as core, inspect::Risk, BrandKit, BuildError, Design, Dots, Kind, PayApp, Payload,
    PayloadError, Scan, StyleWarning, WifiSecurity,
};
use std::path::PathBuf;

const AMBER: Color32 = Color32::from_rgb(0xd9, 0x82, 0x1a);

// Colors that change with the light / dark look.
static DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn dark() -> bool {
    DARK.load(std::sync::atomic::Ordering::Relaxed)
}
fn pick(light: [u8; 3], dark_c: [u8; 3]) -> Color32 {
    let c = if dark() { dark_c } else { light };
    Color32::from_rgb(c[0], c[1], c[2])
}
fn ink() -> Color32 {
    pick([0x2b, 0x21, 0x60], [0xec, 0xe8, 0xff])
}
fn paper() -> Color32 {
    pick([0xff, 0xfa, 0xf0], [0x1c, 0x19, 0x2a])
}
fn card_fill() -> Color32 {
    pick([0xff, 0xff, 0xff], [0x27, 0x23, 0x38])
}
fn ok_green() -> Color32 {
    pick([0x1f, 0x8a, 0x4c], [0x5c, 0xd0, 0x8f])
}
fn warn() -> Color32 {
    pick([0xb4, 0x53, 0x09], [0xf5, 0xa6, 0x5b])
}
fn chip() -> Color32 {
    pick([0xfb, 0xf1, 0xdc], [0x38, 0x32, 0x4e])
}
fn soft() -> Color32 {
    pick([0xee, 0xe9, 0xdf], [0x33, 0x2e, 0x47])
}
fn line_c() -> Color32 {
    pick([0xf0, 0xe4, 0xcc], [0x3d, 0x37, 0x56])
}
const PREVIEW_PX: u32 = 640;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Make,
    Print,
    Batch,
    Scan,
    Codes,
}

struct Preview {
    key: String,
    result: Result<(core::Built, TextureHandle), BuildError>,
}

pub struct App {
    lang: Lang,
    tab: Tab,
    design: Design,
    preview: Option<Preview>,
    sheet: Sheet,
    details_text: String,
    sheet_user_edited: bool,
    sheet_tex: Option<(String, TextureHandle)>,
    sheet_pending: Option<f64>,
    library: Library,
    dir: PathBuf,
    editing: Option<usize>,
    toast: Option<(String, f64, bool)>,
    started: f64,
    icon_tex: Option<TextureHandle>,
    show_about: bool,
    show_licenses: bool,
    confirm_kit_delete: Option<usize>,
    confirm_delete: Option<usize>,
    thumbs: Vec<Option<(String, TextureHandle)>>,
    show_shortcuts: bool,
    kit_name: String,
    applied_dark: Option<bool>,
    scan: scan::ScanState,
    batch: batch::BatchState,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dir = storage::data_dir();
        let (library, warn) = Library::load(&dir);
        let lang = library.lang.unwrap_or_else(Lang::detect);
        style(&cc.egui_ctx);
        let icon_tex = image::load_from_memory(crate::ICON_256).ok().map(|i| {
            let i = i.to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied(
                [i.width() as usize, i.height() as usize],
                i.as_raw(),
            );
            cc.egui_ctx.load_texture("icon", ci, TextureOptions::LINEAR)
        });
        let mut app = App {
            lang,
            tab: Tab::Make,
            design: Design::new(Kind::Link.empty()),
            preview: None,
            sheet: Sheet {
                template: Template::Sign,
                paper: if matches!(lang, Lang::En) {
                    Paper::Letter
                } else {
                    Paper::A4
                },
                headline: String::new(),
                details: Vec::new(),
                footer: String::new(),
                accent: [0xd9, 0x82, 0x1a],
                guides: true,
            },
            details_text: String::new(),
            sheet_user_edited: false,
            sheet_tex: None,
            sheet_pending: None,
            library,
            dir,
            editing: None,
            toast: None,
            started: -1.0,
            icon_tex,
            show_about: false,
            show_licenses: false,
            confirm_kit_delete: None,
            confirm_delete: None,
            thumbs: Vec::new(),
            show_shortcuts: false,
            kit_name: String::new(),
            applied_dark: None,
            scan: scan::ScanState::default(),
            batch: batch::BatchState::default(),
        };
        if let Some(w) = warn {
            app.toast = Some((w, f64::MAX, false));
        }
        app
    }

    fn s(&self, k: S) -> &'static str {
        t(self.lang, k)
    }

    fn say(&mut self, msg: impl Into<String>, ok: bool, now: f64) {
        self.toast = Some((msg.into(), now + if ok { 2.5 } else { 6.0 }, ok));
    }

    fn save_library(&mut self, now: f64) {
        self.library.lang = Some(self.lang);
        if let Err(e) = self.library.save(&self.dir) {
            log::error!("saving library: {e}");
            let m = self.s(S::E_save);
            self.say(m, false, now);
        }
    }

    // ------------------------------------------------------------------ building
    fn refresh_preview(&mut self, ctx: &egui::Context) {
        let key = serde_json::to_string(&self.design).unwrap_or_default();
        if self.preview.as_ref().map(|p| p.key == key).unwrap_or(false) {
            return;
        }
        let result = core::build(&self.design, PREVIEW_PX).map(|b| {
            let ci = egui::ColorImage::from_rgba_unmultiplied(
                [b.image.width() as usize, b.image.height() as usize],
                b.image.as_raw(),
            );
            let tex = ctx.load_texture("qr", ci, TextureOptions::LINEAR);
            (b, tex)
        });
        if let Ok((b, _)) = &result {
            if let Scan::Mismatch(s) = &b.scan {
                log::error!("scan mismatch: expected {:?} got {:?}", b.text, s);
            }
        }
        self.preview = Some(Preview { key, result });
        if !self.sheet_user_edited {
            self.autofill_sheet();
        }
        self.sheet_pending = Some(ctx.input(|i| i.time));
        ctx.request_repaint_after(std::time::Duration::from_millis(260));
    }

    fn autofill_sheet(&mut self) {
        let k = match self.design.payload.kind() {
            Kind::Link | Kind::Text => S::H_link,
            Kind::Review => S::H_review,
            Kind::Wifi => S::H_wifi,
            Kind::Contact => S::H_contact,
            Kind::Email => S::H_email,
            Kind::Phone => S::H_phone,
            Kind::Sms => S::H_sms,
            Kind::Event => S::H_event,
            Kind::Location => S::H_location,
            Kind::Payment => S::H_payment,
        };
        self.sheet.headline = self.s(k).to_string();
        self.details_text = match &self.design.payload {
            Payload::Wifi {
                ssid,
                password,
                security,
                ..
            } => {
                let mut d = format!("{}: {}", self.s(S::D_network), ssid);
                if *security != WifiSecurity::Open && !password.is_empty() {
                    d.push_str(&format!("\n{}: {}", self.s(S::F_password), password));
                }
                d
            }
            Payload::Link { .. }
            | Payload::Review { .. }
            | Payload::Phone { .. }
            | Payload::Email { .. }
            | Payload::Sms { .. } => self.design.payload.summary(),
            Payload::Contact { name, org, .. } => [name.as_str(), org.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join("\n"),
            Payload::Text { .. } => String::new(),
            Payload::Event {
                title,
                location,
                start_date,
                start_time,
                ..
            } => [
                title.trim().to_string(),
                format!("{} {}", start_date.trim(), start_time.trim())
                    .trim()
                    .to_string(),
                location.trim().to_string(),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
            Payload::Location { address, .. } => address.trim().to_string(),
            Payload::Payment { .. } => self.design.payload.summary(),
        };
        self.sheet.details = self
            .details_text
            .lines()
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty())
            .collect();
    }

    fn built_image(&self, px: u32) -> Option<image::RgbaImage> {
        core::build(&self.design, px).ok().map(|b| b.image)
    }

    fn render_sheet_pages(&self) -> Option<Vec<image::RgbImage>> {
        let code = self.built_image(print::code_px(self.sheet.template, self.sheet.paper))?;
        Some(print::pages(&self.sheet, &code))
    }

    fn refresh_sheet(&mut self, ctx: &egui::Context, now: f64) {
        let Some(since) = self.sheet_pending else {
            return;
        };
        if now - since < 0.25 {
            ctx.request_repaint_after(std::time::Duration::from_millis(260));
            return;
        }
        self.sheet_pending = None;
        let key = format!(
            "{}{}",
            serde_json::to_string(&self.sheet).unwrap_or_default(),
            self.preview.as_ref().map(|p| p.key.as_str()).unwrap_or("")
        );
        if self
            .sheet_tex
            .as_ref()
            .map(|(k, _)| *k == key)
            .unwrap_or(false)
        {
            return;
        }
        if let Some(pg) = self.render_sheet_pages() {
            let small = image::imageops::resize(
                &pg[0],
                pg[0].width() / 3,
                pg[0].height() / 3,
                image::imageops::FilterType::Triangle,
            );
            let ci = egui::ColorImage::from_rgb(
                [small.width() as usize, small.height() as usize],
                small.as_raw(),
            );
            self.sheet_tex = Some((key, ctx.load_texture("sheet", ci, TextureOptions::LINEAR)));
        } else {
            self.sheet_tex = None;
        }
    }

    // ------------------------------------------------------------------ files
    fn save_dialog(&mut self, name: &str, ext: &str) -> Option<PathBuf> {
        let mut d = rfd::FileDialog::new()
            .set_file_name(name)
            .add_filter(ext.to_uppercase(), &[ext]);
        if let Some(dir) = &self.library.last_dir {
            d = d.set_directory(dir);
        }
        let p = d.save_file()?;
        let p = if p.extension().is_none() {
            p.with_extension(ext)
        } else {
            p
        };
        self.library.last_dir = p.parent().map(|d| d.to_path_buf());
        Some(p)
    }

    fn file_stem(&self) -> String {
        let base: String = self
            .design
            .payload
            .summary()
            .chars()
            .map(|c| {
                if c.is_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .take(5)
            .collect::<Vec<_>>()
            .join("-");
        if base.is_empty() {
            "qr-code".into()
        } else {
            format!("qr-{base}")
        }
    }

    fn write_file(&mut self, path: PathBuf, bytes: &[u8], now: f64) {
        match std::fs::write(&path, bytes) {
            Ok(()) => {
                log::info!("saved {}", path.display());
                let m = format!(
                    "{} · {}",
                    self.s(S::Saved),
                    path.file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default()
                );
                self.say(m, true, now);
                self.save_library(now);
            }
            Err(e) => {
                log::error!("write {}: {e}", path.display());
                let m = self.s(S::E_save);
                self.say(m, false, now);
            }
        }
    }

    fn export_png(&mut self, now: f64) {
        let Some(img) = self.built_image(1200) else {
            return;
        };
        if let Some(p) = self.save_dialog(&format!("{}.png", self.file_stem()), "png") {
            self.write_file(p, &core::png_bytes(&img), now);
        }
    }

    fn export_svg(&mut self, now: f64) {
        let Some(pv) = &self.preview else { return };
        let Ok((b, _)) = &pv.result else { return };
        let svg = core::render::svg(
            &b.matrix,
            &self.design.style,
            self.design.logo_png.as_deref(),
        );
        if let Some(p) = self.save_dialog(&format!("{}.svg", self.file_stem()), "svg") {
            self.write_file(p, svg.as_bytes(), now);
        }
    }

    fn export_eps(&mut self, now: f64) {
        let Some(pv) = &self.preview else { return };
        let Ok((b, _)) = &pv.result else { return };
        let logo = self
            .design
            .logo_png
            .as_deref()
            .and_then(|p| core::load_logo(p).ok());
        let eps = core::render::eps(&b.matrix, &self.design.style, logo.as_ref());
        if let Some(p) = self.save_dialog(&format!("{}.eps", self.file_stem()), "eps") {
            self.write_file(p, eps.as_bytes(), now);
        }
    }

    fn copy_image(&mut self, now: f64) {
        let Some(img) = self.built_image(800) else {
            return;
        };
        let r = arboard::Clipboard::new().and_then(|mut c| {
            c.set_image(arboard::ImageData {
                width: img.width() as usize,
                height: img.height() as usize,
                bytes: img.as_raw().into(),
            })
        });
        match r {
            Ok(()) => {
                let m = self.s(S::Copied);
                self.say(m, true, now)
            }
            Err(e) => {
                log::warn!("clipboard: {e}");
                let m = self.s(S::E_save);
                self.say(m, false, now)
            }
        }
    }

    fn export_sheet(&mut self, pdf: bool, now: f64) {
        let Some(pages) = self.render_sheet_pages() else {
            return;
        };
        let ext = if pdf { "pdf" } else { "png" };
        let name = format!(
            "{}-{}.{}",
            self.file_stem(),
            template_slug(self.sheet.template),
            ext
        );
        if let Some(p) = self.save_dialog(&name, ext) {
            let bytes = if pdf {
                print::pdf(
                    &pages,
                    self.sheet.paper,
                    &format!("Kodzy {}", self.design.payload.summary()),
                )
            } else {
                core::png_bytes(&print::to_rgba(&pages[0]))
            };
            self.write_file(p, &bytes, now);
        }
    }

    fn pick_logo(&mut self, now: f64) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("Image", &["png", "jpg", "jpeg"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read(&p)
            .map_err(|_| BuildError::BadLogo)
            .and_then(|b| core::normalize_logo(&b))
        {
            Ok(png) => self.design.logo_png = Some(png),
            Err(_) => {
                let m = self.s(S::E_logo);
                self.say(m, false, now)
            }
        }
    }

    fn save_to_codes(&mut self, now: f64) {
        if self.design.name.trim().is_empty() {
            self.design.name = self.design.payload.summary();
        }
        match self.editing {
            Some(i) if i < self.library.codes.len() => self.library.codes[i] = self.design.clone(),
            _ => {
                self.library.codes.insert(0, self.design.clone());
                self.thumbs.insert(0, None);
                self.editing = Some(0);
            }
        }
        self.save_library(now);
        let m = self.s(S::Saved);
        self.say(m, true, now);
    }

    fn open_feedback(&self, like: bool) {
        let subject = format!(
            "Kodzy {} feedback: {}",
            env!("CARGO_PKG_VERSION"),
            if like {
                "I like it"
            } else {
                "Something's wrong"
            }
        );
        let url = format!(
            "mailto:koolhippollc@gmail.com?subject={}",
            subject
                .replace(' ', "%20")
                .replace(':', "%3A")
                .replace('\'', "%27")
        );
        open_url(&url);
    }
}

fn template_slug(t: Template) -> &'static str {
    match t {
        Template::Sign => "sign",
        Template::TableTent => "table-tent",
        Template::Flyer => "flyers",
        Template::MiniSign => "mini-signs",
        Template::Cards => "cards",
        Template::Stickers => "stickers",
    }
}

/// Opens a link/mailto with the system handler, without flashing a console window.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

static FREDOKA: &[u8] = include_bytes!("../../core/assets/fonts/Fredoka-SemiBold.ttf");

fn brand(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("brand".into()))
}

fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert(
        "fredoka".into(),
        std::sync::Arc::new(egui::FontData::from_static(FREDOKA)),
    );
    let mut fam = vec!["fredoka".to_string()];
    fam.extend(
        f.families
            .get(&egui::FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    f.families
        .insert(egui::FontFamily::Name("brand".into()), fam);
    ctx.set_fonts(f);
}

fn style(ctx: &egui::Context) {
    fonts(ctx);
    apply_theme(ctx, false);
}

/// Our warm look, in light or dark. Called again whenever the choice changes.
fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    DARK.store(is_dark, std::sync::atomic::Ordering::Relaxed);
    let base = if is_dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    // We pick the look ourselves (Settings > Look), so both egui themes get it.
    ctx.set_theme(if is_dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    ctx.set_visuals_of(egui::Theme::Dark, base.clone());
    ctx.set_visuals_of(egui::Theme::Light, base);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 8.0);
        s.spacing.button_padding = Vec2::new(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.scroll = egui::style::ScrollStyle::solid();
        s.visuals.panel_fill = paper();
        s.visuals.window_fill = card_fill();
        s.visuals.override_text_color = Some(ink());
        s.visuals.selection.bg_fill = pick([0xfd, 0xe0, 0xb0], [0x6b, 0x47, 0x12]);
        s.visuals.hyperlink_color = AMBER;
        s.visuals.extreme_bg_color = pick([0xfd, 0xf8, 0xee], [0x1f, 0x1c, 0x2e]);
        s.visuals.widgets.inactive.bg_stroke =
            Stroke::new(1.0, pick([0xe3, 0xd0, 0xac], [0x4a, 0x43, 0x66]));
        s.visuals.widgets.inactive.weak_bg_fill = pick([0xf5, 0xef, 0xe3], [0x34, 0x2f, 0x48]);
        s.visuals.widgets.inactive.bg_fill = pick([0xf5, 0xef, 0xe3], [0x34, 0x2f, 0x48]);
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, AMBER);
        s.visuals.selection.stroke = Stroke::new(1.5, ink());
        s.visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
        s.visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
        s.visuals.widgets.active.corner_radius = CornerRadius::same(10);
        s.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
        for (ts, size) in [
            (egui::TextStyle::Body, 15.0),
            (egui::TextStyle::Button, 15.0),
            (egui::TextStyle::Heading, 22.0),
            (egui::TextStyle::Small, 12.5),
        ] {
            if let Some(f) = s.text_styles.get_mut(&ts) {
                f.size = size;
            }
        }
    });
}

fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(card_fill())
        .corner_radius(CornerRadius::same(16))
        .stroke(Stroke::new(1.0, line_c()))
        .inner_margin(Margin::same(16))
        .show(ui, add)
        .inner
}

fn field(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    field_hint(ui, label, value, "")
}

// Each box is tied to its label so screen readers (Narrator, NVDA) announce its name.
fn field_hint(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> bool {
    let name = ui.label(RichText::new(label).color(ink()).strong());
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .margin(Margin::symmetric(8, 6))
            .desired_width(f32::INFINITY),
    )
    .labelled_by(name.id)
    .changed()
}

fn field_multi(ui: &mut Ui, label: &str, value: &mut String) -> bool {
    let name = ui.label(RichText::new(label).color(ink()).strong());
    ui.add(
        egui::TextEdit::multiline(value)
            .margin(Margin::symmetric(8, 6))
            .desired_rows(3)
            .desired_width(f32::INFINITY),
    )
    .labelled_by(name.id)
    .changed()
}

/// Shows the bundled license notices (Markdown) as formatted text.
fn markdown_view(ui: &mut Ui, md: &str) {
    let mut code = false;
    for line in md.lines() {
        let t = line.trim_end();
        if t.trim_start().starts_with("```") {
            code = !code;
            continue;
        }
        if code {
            ui.label(RichText::new(t).monospace().size(11.0).color(ink()));
            continue;
        }
        let plain = t.replace("**", "").replace('`', "");
        // Tables: "| a | b |" rows become "a  ·  b"; the "|---|" divider is dropped.
        if plain.trim_start().starts_with('|') {
            let cells: Vec<&str> = plain
                .trim()
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            if cells
                .iter()
                .all(|c| c.chars().all(|ch| ch == '-' || ch == ':'))
            {
                continue;
            }
            ui.label(RichText::new(cells.join("  ·  ")).size(12.5).color(ink()));
            continue;
        }
        if let Some(h) = plain.strip_prefix("### ") {
            ui.add_space(4.0);
            ui.label(RichText::new(h).strong().size(14.0).color(ink()));
        } else if let Some(h) = plain.strip_prefix("## ") {
            ui.add_space(8.0);
            ui.label(RichText::new(h).strong().size(16.0).color(AMBER));
        } else if let Some(h) = plain.strip_prefix("# ") {
            ui.label(RichText::new(h).strong().size(19.0).color(AMBER));
        } else if plain.trim().is_empty() {
            ui.add_space(4.0);
        } else if let Some(item) = plain.trim_start().strip_prefix("- ") {
            ui.label(RichText::new(format!("•  {item}")).color(ink()));
        } else {
            ui.label(RichText::new(plain).color(ink()));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        if self.started < 0.0 {
            self.started = now;
        }
        // Branded splash for a moment while the first code renders.
        if now - self.started < 0.7 {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(paper()))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(ui.available_height() * 0.28);
                        if let Some(t) = &self.icon_tex {
                            ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(128.0)));
                        }
                        ui.add_space(12.0);
                        ui.label(RichText::new("Kodzy").font(brand(40.0)).color(AMBER));
                        ui.label(
                            RichText::new(self.s(S::Getting_ready))
                                .size(16.0)
                                .color(ink()),
                        );
                        ui.add_space(8.0);
                        ui.add(egui::Spinner::new().size(22.0).color(AMBER));
                    });
                });
            self.refresh_preview(&ctx);
            ctx.request_repaint();
            return;
        }
        self.refresh_preview(&ctx);
        self.refresh_sheet(&ctx, now);
        self.sync_theme(&ctx);
        self.handle_drops(&ctx, now);
        self.handle_shortcuts(&ctx, now);
        self.poll_batch(&ctx, now);

        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(card_fill())
                    .inner_margin(Margin::symmetric(18, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(t) = &self.icon_tex {
                        ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(38.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Kodzy").font(brand(26.0)).color(AMBER));
                        ui.label(RichText::new(self.s(S::Tagline)).size(12.5).color(ink()));
                    });
                    ui.add_space(24.0);
                    for (tab, k) in [
                        (Tab::Make, S::Tab_make),
                        (Tab::Print, S::Tab_print),
                        (Tab::Batch, S::Tab_batch),
                        (Tab::Scan, S::Tab_scan),
                        (Tab::Codes, S::Tab_codes),
                    ] {
                        let sel = self.tab == tab;
                        let txt = RichText::new(self.s(k)).size(16.0).color(if sel {
                            Color32::WHITE
                        } else {
                            ink()
                        });
                        let b = egui::Button::new(txt)
                            .fill(if sel { AMBER } else { Color32::TRANSPARENT })
                            .corner_radius(CornerRadius::same(18));
                        if ui.add(b).clicked() {
                            self.tab = tab;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button(RichText::new(self.s(S::Settings)).color(ink()), |ui| {
                            ui.label(RichText::new(self.s(S::Language)).strong());
                            for l in Lang::ALL {
                                if ui.radio(self.lang == l, l.name()).clicked() {
                                    self.lang = l;
                                    if !self.sheet_user_edited {
                                        self.autofill_sheet();
                                        self.sheet_pending = Some(now);
                                    }
                                    self.save_library(now);
                                }
                            }
                            ui.separator();
                            ui.label(RichText::new(self.s(S::Theme)).strong());
                            for (c, k) in [
                                (ThemeChoice::System, S::Theme_system),
                                (ThemeChoice::Light, S::Theme_light),
                                (ThemeChoice::Dark, S::Theme_dark),
                            ] {
                                if ui.radio(self.library.theme == c, self.s(k)).clicked() {
                                    self.library.theme = c;
                                    self.applied_dark = None;
                                    self.save_library(now);
                                }
                            }
                            ui.separator();
                            if ui.button(self.s(S::Shortcuts)).clicked() {
                                self.show_shortcuts = true;
                            }
                            ui.separator();
                            ui.label(RichText::new(self.s(S::Feedback)).strong());
                            ui.horizontal(|ui| {
                                if ui.button(self.s(S::Like)).clicked() {
                                    self.open_feedback(true);
                                }
                                if ui.button(self.s(S::Dislike)).clicked() {
                                    self.open_feedback(false);
                                }
                            });
                            ui.label(RichText::new(self.s(S::Feedback_note)).small());
                            ui.separator();
                            if ui.button(self.s(S::About)).clicked() {
                                self.show_about = true;
                            }
                            if ui.button(self.s(S::Licenses)).clicked() {
                                self.show_licenses = true;
                            }
                        });
                    });
                });
            });

        egui::Panel::bottom("bottom")
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::symmetric(18, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.s(S::Promise)).small().color(ink()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("© 2026 KoolHippo LLC")
                                .small()
                                .color(Color32::GRAY),
                        );
                    });
                });
            });

        match self.tab {
            Tab::Make => self.make_tab(ui, now),
            Tab::Print => self.print_tab(ui, now),
            Tab::Batch => self.batch_tab(ui, now),
            Tab::Scan => self.scan_tab(ui, now),
            Tab::Codes => self.codes_tab(ui, now),
        }

        self.windows(&ctx);
        self.drop_overlay(&ctx);
        self.draw_toast(&ctx, now);
    }
}

impl App {
    fn make_tab(&mut self, ui: &mut Ui, now: f64) {
        egui::Panel::left("form")
            .resizable(false)
            .exact_size(400.0)
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        card(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for k in Kind::ALL {
                                    let label = self.s(kind_label(k));
                                    let sel = self.design.payload.kind() == k;
                                    let b = egui::Button::new(RichText::new(label).color(if sel {
                                        Color32::WHITE
                                    } else {
                                        ink()
                                    }))
                                    .fill(if sel { AMBER } else { chip() })
                                    .corner_radius(CornerRadius::same(14));
                                    if ui.add(b).clicked() && !sel {
                                        self.design.payload = k.empty();
                                        self.editing = None;
                                        self.design.name.clear();
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            self.payload_form(ui);
                            if let Some(Err(BuildError::Payload(e))) =
                                self.preview.as_ref().map(|p| p.result.as_ref().map(|_| ()))
                            {
                                if !matches!(e, PayloadError::Empty) {
                                    ui.colored_label(warn(), self.s(payload_error(e)));
                                }
                            }
                        });
                        ui.add_space(10.0);
                        card(ui, |ui| self.style_form(ui, now));
                    });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let avail = ui.available_size();
                    // Leave room under the code for warnings so the buttons stay visible.
                    let extra = match self.preview.as_ref().map(|p| &p.result) {
                        Some(Ok((b, _))) => {
                            let risks = if matches!(
                                self.design.payload,
                                Payload::Link { .. } | Payload::Review { .. }
                            ) {
                                core::inspect::link_risks(&b.text).len()
                            } else {
                                0
                            };
                            b.warnings.len() as f32 * 26.0
                                + if risks > 0 {
                                    30.0 + risks as f32 * 44.0
                                } else {
                                    0.0
                                }
                        }
                        _ => 0.0,
                    };
                    let side = (avail.y - 150.0 - extra)
                        .min(avail.x - 40.0)
                        .clamp(180.0, 560.0);
                    let mut ok = false;
                    match self.preview.as_ref().map(|p| &p.result) {
                        Some(Ok((b, tex))) => {
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::splat(side + 28.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(rect, CornerRadius::same(18), soft());
                            egui::Image::new(tex).paint_at(ui, rect.shrink(14.0));
                            ui.add_space(8.0);
                            match &b.scan {
                                Scan::Ok => {
                                    ok = true;
                                    badge(ui, true, self.s(S::Scans_ok));
                                }
                                _ => {
                                    badge(ui, false, self.s(S::Scan_fail));
                                }
                            }
                            for w in &b.warnings {
                                let k = match w {
                                    StyleWarning::Inverted => S::Warn_inverted,
                                    StyleWarning::LowContrast => S::Warn_contrast,
                                    StyleWarning::ThinMargin => S::Warn_margin,
                                };
                                ui.colored_label(warn(), self.s(k));
                            }
                            if matches!(
                                self.design.payload,
                                Payload::Link { .. } | Payload::Review { .. }
                            ) {
                                let risks = core::inspect::link_risks(&b.text);
                                if !risks.is_empty() {
                                    ui.add_space(4.0);
                                    ui.colored_label(
                                        warn(),
                                        RichText::new(self.s(S::Heads_up)).strong(),
                                    );
                                    for r in &risks {
                                        ui.colored_label(warn(), risk_text(self.lang, r));
                                    }
                                }
                            }
                        }
                        Some(Err(e)) => {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                            ui.painter()
                                .rect_filled(rect, CornerRadius::same(18), soft());
                            let msg = match e {
                                BuildError::Payload(PayloadError::Empty) => self.s(S::Fix_first),
                                BuildError::Payload(p) => self.s(payload_error(p)),
                                BuildError::TooLong => self.s(S::E_long),
                                BuildError::BadLogo => self.s(S::E_logo),
                            };
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                msg,
                                egui::FontId::proportional(16.0),
                                ink(),
                            );
                        }
                        None => {}
                    }
                    ui.add_space(10.0);
                    ui.add_enabled_ui(ok, |ui| {
                        ui.horizontal(|ui| {
                            let w = 6.0 * 122.0;
                            ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                            if ui.add(primary(self.s(S::Save_png))).clicked() {
                                self.export_png(now);
                            }
                            if ui.button(self.s(S::Save_svg)).clicked() {
                                self.export_svg(now);
                            }
                            if ui.button(self.s(S::Save_eps)).clicked() {
                                self.export_eps(now);
                            }
                            if ui.button(self.s(S::Copy_image)).clicked() {
                                self.copy_image(now);
                            }
                            if ui.button(self.s(S::Save_to_codes)).clicked() {
                                self.save_to_codes(now);
                            }
                            if ui.button(self.s(S::Print_it)).clicked() {
                                self.tab = Tab::Print;
                            }
                        });
                    });
                });
            });
    }

    fn payload_form(&mut self, ui: &mut Ui) {
        let lang = self.lang;
        let l = |k| t(lang, k);
        match &mut self.design.payload {
            Payload::Link { url } => {
                field_hint(ui, l(S::F_url), url, "yourshop.com/menu");
            }
            Payload::Review { url } => {
                field_hint(ui, l(S::F_review_url), url, "g.page/r/…/review");
            }
            Payload::Wifi {
                ssid,
                password,
                security,
                hidden,
            } => {
                field_hint(ui, l(S::F_ssid), ssid, "Cafe Guest");
                if *security != WifiSecurity::Open {
                    field(ui, l(S::F_password), password);
                }
                ui.label(RichText::new(l(S::F_security)).color(ink()).strong());
                ui.horizontal(|ui| {
                    ui.radio_value(security, WifiSecurity::Wpa, "WPA/WPA2/WPA3");
                    ui.radio_value(security, WifiSecurity::Wep, "WEP");
                    ui.radio_value(security, WifiSecurity::Open, l(S::F_open));
                });
                ui.checkbox(hidden, l(S::F_hidden));
            }
            Payload::Contact {
                name,
                org,
                title,
                phone,
                email,
                website,
                address,
                note,
            } => {
                field(ui, l(S::F_name), name);
                field(ui, l(S::F_org), org);
                field(ui, l(S::F_title), title);
                field(ui, l(S::F_phone), phone);
                field(ui, l(S::F_email), email);
                field(ui, l(S::F_website), website);
                field(ui, l(S::F_address), address);
                field(ui, l(S::F_note), note);
            }
            Payload::Email { to, subject, body } => {
                field(ui, l(S::F_to), to);
                field(ui, l(S::F_subject), subject);
                field_multi(ui, l(S::F_body), body);
            }
            Payload::Phone { number } => {
                field_hint(ui, l(S::F_phone), number, "+1 205 555 0100");
            }
            Payload::Sms { number, message } => {
                field(ui, l(S::F_phone), number);
                field_multi(ui, l(S::F_body), message);
            }
            Payload::Text { text } => {
                field_multi(ui, l(S::F_text), text);
            }
            Payload::Event {
                title,
                location,
                start_date,
                start_time,
                end_date,
                end_time,
                note,
            } => {
                field_hint(ui, l(S::F_event_title), title, "Grand opening");
                field_hint(ui, l(S::F_start_date), start_date, "2026-12-20");
                field_hint(ui, l(S::F_start_time), start_time, "7:30 pm");
                field_hint(ui, l(S::F_end_date), end_date, "");
                field_hint(ui, l(S::F_end_time), end_time, "8:30 pm");
                field(ui, l(S::F_place), location);
                field_multi(ui, l(S::F_note), note);
            }
            Payload::Location { address, lat, lng } => {
                field_hint(ui, l(S::F_address), address, "1 Main St, Mobile, AL");
                ui.label(RichText::new(l(S::F_or_coords)).small());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(150.0);
                        field_hint(ui, l(S::F_lat), lat, "30.6954");
                    });
                    ui.vertical(|ui| {
                        ui.set_width(150.0);
                        field_hint(ui, l(S::F_lng), lng, "-88.0399");
                    });
                });
            }
            Payload::Payment {
                app,
                handle,
                amount,
            } => {
                ui.label(RichText::new(l(S::F_pay_app)).color(ink()).strong());
                ui.horizontal(|ui| {
                    for a in PayApp::ALL {
                        ui.selectable_value(app, a, a.label());
                    }
                });
                let hint = match app {
                    PayApp::PayPal => "paypal.me/YourShop",
                    PayApp::Venmo => "@YourShop",
                    PayApp::CashApp => "$YourShop",
                };
                field_hint(ui, l(S::F_handle), handle, hint);
                if app.takes_amount() {
                    field_hint(ui, l(S::F_amount), amount, "12.50");
                }
                ui.label(RichText::new(l(S::Pay_note)).small());
            }
        }
    }

    fn style_form(&mut self, ui: &mut Ui, now: f64) {
        let lang = self.lang;
        let l = |k| t(lang, k);
        ui.label(RichText::new(l(S::Style)).font(brand(19.0)).color(ink()));
        let st = &mut self.design.style;
        egui::Grid::new("style")
            .num_columns(2)
            .spacing([12.0, 10.0])
            .show(ui, |ui| {
                ui.label(l(S::Code_color));
                ui.color_edit_button_srgb(&mut st.fg);
                ui.end_row();
                ui.label(l(S::Background));
                ui.horizontal(|ui| {
                    let mut transparent = st.bg.is_none();
                    if let Some(bg) = &mut st.bg {
                        ui.color_edit_button_srgb(bg);
                    }
                    if ui.checkbox(&mut transparent, l(S::Transparent)).changed() {
                        st.bg = if transparent {
                            None
                        } else {
                            Some([255, 255, 255])
                        };
                    }
                });
                ui.end_row();
                ui.label(l(S::Dots));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().button_padding.x = 8.0;
                    ui.selectable_value(&mut st.dots, Dots::Square, l(S::Dots_square));
                    ui.selectable_value(&mut st.dots, Dots::Rounded, l(S::Dots_rounded));
                    ui.selectable_value(&mut st.dots, Dots::Circle, l(S::Dots_circle));
                });
                ui.end_row();
                ui.label("");
                ui.checkbox(&mut st.round_corners, l(S::Round_corners));
                ui.end_row();
                ui.label(l(S::Margin));
                ui.add(egui::Slider::new(&mut st.quiet_zone, 1..=8));
                ui.end_row();
            });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(l(S::Logo));
            if ui.button(l(S::Add_logo)).clicked() {
                self.pick_logo(now);
            }
            if self.design.logo_png.is_some() && ui.button(l(S::Remove)).clicked() {
                self.design.logo_png = None;
            }
        });
        ui.horizontal(|ui| {
            for (fg, bg) in [
                ([0x1b, 0x16, 0x3a], [255, 255, 255]),
                ([0x00, 0x00, 0x00], [255, 255, 255]),
                ([0x8a, 0x3c, 0x00], [0xff, 0xf6, 0xe3]),
                ([0x0b, 0x4f, 0x3a], [0xf0, 0xfb, 0xf4]),
                ([0x5a, 0x1d, 0x8a], [0xfa, 0xf5, 0xff]),
                ([0x0d, 0x3b, 0x66], [0xf2, 0xf8, 0xff]),
            ] {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(13),
                    Color32::from_rgb(bg[0], bg[1], bg[2]),
                );
                ui.painter().circle_filled(
                    rect.center(),
                    7.0,
                    Color32::from_rgb(fg[0], fg[1], fg[2]),
                );
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(13),
                    Stroke::new(1.0, Color32::from_gray(200)),
                    egui::StrokeKind::Inside,
                );
                if resp.clicked() {
                    self.design.style.fg = fg;
                    self.design.style.bg = Some(bg);
                }
            }
        });
        ui.add_space(8.0);
        ui.separator();
        ui.label(
            RichText::new(l(S::Brand_kit))
                .font(brand(17.0))
                .color(ink()),
        );
        if self.library.kits.is_empty() {
            ui.label(RichText::new(l(S::Kit_hint)).small());
        }
        let mut apply = None;
        for (i, k) in self.library.kits.iter().enumerate() {
            ui.horizontal(|ui| {
                let fg = k.style.fg;
                let bg = k.style.bg.unwrap_or([255, 255, 255]);
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(11),
                    Color32::from_rgb(bg[0], bg[1], bg[2]),
                );
                ui.painter().circle_filled(
                    rect.center(),
                    6.0,
                    Color32::from_rgb(fg[0], fg[1], fg[2]),
                );
                if ui
                    .add(egui::Button::new(&k.name).min_size(Vec2::new(150.0, 0.0)))
                    .clicked()
                {
                    apply = Some(i);
                }
                if ui.small_button("×").on_hover_text(l(S::Delete)).clicked() {
                    self.confirm_kit_delete = Some(i);
                }
            });
        }
        ui.horizontal(|ui| {
            let name_label = ui.label(RichText::new(l(S::Kit_name)).color(ink()));
            let name_box = ui
                .add(
                    egui::TextEdit::singleline(&mut self.kit_name)
                        .hint_text(l(S::Kit_name))
                        .desired_width(130.0),
                )
                .labelled_by(name_label.id);
            let enter = name_box.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.button(l(S::Kit_save)).clicked() || enter {
                let name = if self.kit_name.trim().is_empty() {
                    format!("{} {}", l(S::Brand_kit), self.library.kits.len() + 1)
                } else {
                    self.kit_name.trim().to_string()
                };
                let kit = BrandKit {
                    name: name.clone(),
                    style: self.design.style.clone(),
                    logo_png: self.design.logo_png.clone(),
                };
                match self.library.kits.iter().position(|k| k.name == name) {
                    Some(i) => self.library.kits[i] = kit,
                    None => self.library.kits.push(kit),
                }
                self.kit_name.clear();
                self.save_library(now);
                let m = l(S::Saved);
                self.say(m, true, now);
            }
        });
        if let Some(i) = apply {
            let k = self.library.kits[i].clone();
            self.design.style = k.style;
            self.design.logo_png = k.logo_png;
        }
    }

    fn print_tab(&mut self, ui: &mut Ui, now: f64) {
        let lang = self.lang;
        let l = |k| t(lang, k);
        let mut changed = false;
        egui::Panel::left("printform")
            .resizable(false)
            .exact_size(400.0)
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        card(ui, |ui| {
                            ui.label(RichText::new(l(S::Template)).strong().color(ink()));
                            for (tpl, k) in [
                                (Template::Sign, S::T_sign),
                                (Template::TableTent, S::T_tent),
                                (Template::Flyer, S::T_flyer),
                                (Template::MiniSign, S::T_minisign),
                                (Template::Cards, S::T_cards),
                                (Template::Stickers, S::T_stickers),
                            ] {
                                changed |= ui
                                    .radio_value(&mut self.sheet.template, tpl, l(k))
                                    .changed();
                            }
                            ui.add_space(6.0);
                            ui.label(RichText::new(l(S::Paper)).strong().color(ink()));
                            ui.horizontal(|ui| {
                                changed |= ui
                                    .radio_value(&mut self.sheet.paper, Paper::Letter, "US Letter")
                                    .changed();
                                changed |= ui
                                    .radio_value(&mut self.sheet.paper, Paper::A4, "A4")
                                    .changed();
                            });
                            ui.add_space(6.0);
                            ui.label(RichText::new(l(S::Wording)).strong().color(ink()));
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                                for (label, head) in [
                                    (S::W_menu, S::H_menu),
                                    (S::Kind_wifi, S::H_wifi),
                                    (S::Kind_review, S::H_review),
                                    (S::Kind_payment, S::H_payment),
                                    (S::W_follow, S::H_follow),
                                    (S::Kind_event, S::H_event),
                                    (S::Kind_contact, S::H_contact),
                                    (S::Kind_link, S::H_link),
                                ] {
                                    if ui
                                        .add(
                                            egui::Button::new(l(label))
                                                .min_size(Vec2::new(72.0, 28.0)),
                                        )
                                        .clicked()
                                    {
                                        self.sheet.headline = l(head).to_string();
                                        self.sheet_user_edited = true;
                                        changed = true;
                                    }
                                }
                            });
                            if field(ui, l(S::Headline), &mut self.sheet.headline) {
                                changed = true;
                                self.sheet_user_edited = true;
                            }
                            if field_multi(ui, l(S::Details), &mut self.details_text) {
                                changed = true;
                                self.sheet_user_edited = true;
                                self.sheet.details = self
                                    .details_text
                                    .lines()
                                    .map(str::to_string)
                                    .filter(|s| !s.trim().is_empty())
                                    .collect();
                            }
                            if field(ui, l(S::Footer), &mut self.sheet.footer) {
                                changed = true;
                            }
                            ui.horizontal(|ui| {
                                ui.label(l(S::Accent));
                                changed |=
                                    ui.color_edit_button_srgb(&mut self.sheet.accent).changed();
                            });
                            changed |= ui.checkbox(&mut self.sheet.guides, l(S::Guides)).changed();
                        });
                        ui.add_space(10.0);
                        ui.label(RichText::new(l(S::Print_tip)).small().color(ink()));
                    });
            });
        if changed {
            self.sheet_pending = Some(now);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(260));
        }
        let ok = matches!(self.preview.as_ref().map(|p| &p.result), Some(Ok(_)));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    if !ok {
                        ui.add_space(40.0);
                        ui.label(RichText::new(l(S::Fix_first)).color(ink()).size(16.0));
                        if ui.button(l(S::Tab_make)).clicked() {
                            self.tab = Tab::Make;
                        }
                        return;
                    }
                    let avail = ui.available_size();
                    if let Some((_, tex)) = &self.sheet_tex {
                        let ts = tex.resolution_vec2();
                        let scale = ((avail.y - 70.0) / ts.y)
                            .min((avail.x - 40.0) / ts.x)
                            .min(1.0);
                        let (rect, _) = ui.allocate_exact_size(ts * scale, egui::Sense::hover());
                        egui::Image::new(tex).paint_at(ui, rect);
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::ZERO,
                            Stroke::new(1.0, Color32::from_gray(190)),
                            egui::StrokeKind::Outside,
                        );
                    } else {
                        ui.add_space(60.0);
                        ui.add(egui::Spinner::new().size(28.0).color(AMBER));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.add_space(((ui.available_width() - 420.0) / 2.0).max(0.0));
                        if ui.add(primary(l(S::Save_pdf))).clicked() {
                            self.export_sheet(true, now);
                        }
                        if ui.button(l(S::Save_png)).clicked() {
                            self.export_sheet(false, now);
                        }
                    });
                });
            });
    }

    fn codes_tab(&mut self, ui: &mut Ui, now: f64) {
        let ctx = ui.ctx().clone();
        let lang = self.lang;
        let l = |k| t(lang, k);
        self.thumbs.resize_with(self.library.codes.len(), || None);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                if self.library.codes.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        ui.label(RichText::new(l(S::No_codes)).size(16.0).color(ink()));
                    });
                    return;
                }
                let mut open = None;
                let mut del = None;
                let mut renamed = false;
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (i, d) in self.library.codes.iter_mut().enumerate() {
                                let key = serde_json::to_string(&*d).unwrap_or_default();
                                if self.thumbs[i]
                                    .as_ref()
                                    .map(|(k, _)| *k != key)
                                    .unwrap_or(true)
                                {
                                    if let Ok(b) = core::build(d, 180) {
                                        let ci = egui::ColorImage::from_rgba_unmultiplied(
                                            [b.image.width() as usize, b.image.height() as usize],
                                            b.image.as_raw(),
                                        );
                                        self.thumbs[i] = Some((
                                            key,
                                            ctx.load_texture(
                                                format!("thumb{i}"),
                                                ci,
                                                TextureOptions::LINEAR,
                                            ),
                                        ));
                                    }
                                }
                                card(ui, |ui| {
                                    ui.set_width(200.0);
                                    ui.vertical_centered(|ui| {
                                        if let Some((_, tex)) = &self.thumbs[i] {
                                            ui.add(
                                                egui::Image::new(tex)
                                                    .fit_to_exact_size(Vec2::splat(150.0)),
                                            );
                                        }
                                        ui.label(
                                            RichText::new(t(lang, kind_label(d.payload.kind())))
                                                .small()
                                                .color(AMBER),
                                        );
                                        renamed |= ui
                                            .add(
                                                egui::TextEdit::singleline(&mut d.name)
                                                    .hint_text(l(S::Code_name))
                                                    .desired_width(180.0),
                                            )
                                            .lost_focus();
                                        ui.horizontal(|ui| {
                                            if ui.add(primary(l(S::Open))).clicked() {
                                                open = Some(i);
                                            }
                                            if ui.button(l(S::Delete)).clicked() {
                                                del = Some(i);
                                            }
                                        });
                                    });
                                });
                            }
                        });
                    });
                if renamed {
                    self.save_library(now);
                }
                if let Some(i) = open {
                    self.design = self.library.codes[i].clone();
                    self.editing = Some(i);
                    self.sheet_user_edited = false;
                    self.tab = Tab::Make;
                }
                if del.is_some() {
                    self.confirm_delete = del;
                }
            });
    }

    fn windows(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let l = |k| t(lang, k);
        if let Some(i) = self.confirm_delete {
            let mut close = false;
            egui::Window::new(l(S::Delete))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(l(S::Delete_q));
                    ui.horizontal(|ui| {
                        if ui.add(primary(l(S::Delete))).clicked() && i < self.library.codes.len() {
                            self.library.codes.remove(i);
                            if i < self.thumbs.len() {
                                self.thumbs.remove(i);
                            }
                            if self.editing == Some(i) {
                                self.editing = None;
                            } else if let Some(e) = self.editing {
                                if e > i {
                                    self.editing = Some(e - 1);
                                }
                            }
                            close = true;
                        }
                        if ui.button(l(S::Cancel)).clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.confirm_delete = None;
                let now = ctx.input(|i| i.time);
                self.save_library(now);
            }
        }
        if let Some(i) = self.confirm_kit_delete {
            let mut close = false;
            let name = self
                .library
                .kits
                .get(i)
                .map(|k| k.name.clone())
                .unwrap_or_default();
            egui::Window::new(l(S::Delete))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("{}: {name}", l(S::Brand_kit)));
                    ui.horizontal(|ui| {
                        if ui.add(primary(l(S::Delete))).clicked() && i < self.library.kits.len() {
                            self.library.kits.remove(i);
                            close = true;
                        }
                        if ui.button(l(S::Cancel)).clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.confirm_kit_delete = None;
                let now = ctx.input(|i| i.time);
                self.save_library(now);
            }
        }
        if self.show_about {
            let mut open = true;
            egui::Window::new(l(S::About)).open(&mut open).collapsible(false).resizable(false).default_width(460.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(t) = &self.icon_tex {
                        ui.add(egui::Image::new(t).fit_to_exact_size(Vec2::splat(72.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(format!("Kodzy {}", env!("CARGO_PKG_VERSION"))).font(brand(22.0)).color(AMBER));
                        ui.label("© 2026 KoolHippo LLC");
                        ui.label(l(S::Open_source));
                    });
                });
                ui.add_space(6.0);
                ui.label(l(S::About_text));
                ui.add_space(6.0);
                ui.label(RichText::new("QR Code is a registered trademark of DENSO WAVE INCORPORATED in Japan and other countries.").small());
                ui.label(RichText::new("Kodzy and the KoolHippo hippo are trademarks of KoolHippo LLC.").small());
                ui.label(RichText::new("PayPal, Venmo and Cash App are trademarks of their owners. Kodzy is not affiliated with them.").small());
                ui.horizontal(|ui| {
                    if ui.link("github.com/cybergorisrepo-cmyk/masukaba").clicked() {
                        open_url("https://github.com/cybergorisrepo-cmyk/masukaba");
                    }
                });
            });
            self.show_about = open;
        }
        if self.show_shortcuts {
            let mut open = true;
            egui::Window::new(l(S::Shortcuts))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .min_width(380.0)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::Grid::new("keys")
                        .num_columns(2)
                        .spacing([18.0, 8.0])
                        .show(ui, |ui| {
                            for line in l(S::Shortcuts_text).lines() {
                                let (keys, what) = line.split_once("  ").unwrap_or((line, ""));
                                ui.label(
                                    RichText::new(keys.trim())
                                        .strong()
                                        .color(ink())
                                        .background_color(chip()),
                                );
                                ui.label(RichText::new(what.trim()).color(ink()));
                                ui.end_row();
                            }
                        });
                });
            self.show_shortcuts = open;
        }
        if self.show_licenses {
            let mut open = true;
            egui::Window::new(l(S::Licenses))
                .open(&mut open)
                .default_size([600.0, 520.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        markdown_view(ui, LICENSES);
                    });
                });
            self.show_licenses = open;
        }
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        let want = match self.library.theme {
            ThemeChoice::System => ctx.system_theme() == Some(egui::Theme::Dark),
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        };
        if self.applied_dark != Some(want) {
            apply_theme(ctx, want);
            self.applied_dark = Some(want);
        }
    }

    /// Files dropped on the window: a CSV becomes a batch; a picture is scanned on the
    /// Scan tab, becomes the logo on the Make tab, and elsewhere is scanned if it holds a
    /// QR code (otherwise it becomes the logo).
    fn handle_drops(&mut self, ctx: &egui::Context, now: f64) {
        let files = ctx.input(|i| i.raw.dropped_files.clone());
        for f in files {
            let path = f.path().to_path_buf();
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
            let bytes = match std::fs::metadata(&path) {
                Ok(m) if m.len() > 20 * 1024 * 1024 => None,
                _ => f.bytes().ok(),
            };
            log::info!("dropped {name}");
            let Some(bytes) = bytes else {
                let m = self.s(S::E_drop);
                self.say(m, false, now);
                continue;
            };
            match ext.as_str() {
                "csv" | "tsv" | "txt" if bytes.len() <= 5 * 1024 * 1024 => {
                    self.batch_load_bytes(&bytes)
                }
                "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => {
                    if self.tab == Tab::Scan {
                        if !self.scan_bytes(ctx, &bytes) {
                            let m = self.s(S::E_drop);
                            self.say(m, false, now);
                        }
                        continue;
                    }
                    let has_code = self.tab != Tab::Make
                        && core::load_logo(&bytes)
                            .map(|img| !scan::find_codes(&img).is_empty())
                            .unwrap_or(false);
                    if has_code {
                        self.scan_bytes(ctx, &bytes);
                    } else {
                        match core::normalize_logo(&bytes) {
                            Ok(png) => {
                                self.design.logo_png = Some(png);
                                self.tab = Tab::Make;
                                let m = self.s(S::Logo_added);
                                self.say(m, true, now);
                            }
                            Err(_) => {
                                let m = self.s(S::E_logo);
                                self.say(m, false, now);
                            }
                        }
                    }
                }
                _ => {
                    let m = self.s(S::E_drop);
                    self.say(m, false, now);
                }
            }
        }
    }

    fn drop_overlay(&self, ctx: &egui::Context) {
        if !ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            return;
        }
        let rect = ctx.content_rect();
        #[allow(deprecated)]
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("drop"),
        ));
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(140));
        painter.rect_stroke(
            rect.shrink(16.0),
            CornerRadius::same(24),
            Stroke::new(3.0, AMBER),
            egui::StrokeKind::Inside,
        );
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            self.s(S::Drop_here),
            brand(22.0),
            Color32::WHITE,
        );
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, now: f64) {
        use egui::{Key, Modifiers};
        let cmd = Modifiers::COMMAND;
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        for (k, tab) in [
            (Key::Num1, Tab::Make),
            (Key::Num2, Tab::Print),
            (Key::Num3, Tab::Batch),
            (Key::Num4, Tab::Scan),
            (Key::Num5, Tab::Codes),
        ] {
            if pressed(cmd, k) {
                self.tab = tab;
            }
        }
        if pressed(Modifiers::NONE, Key::F1) {
            self.show_shortcuts = !self.show_shortcuts;
        }
        let ready = matches!(self.preview.as_ref().map(|p| &p.result), Some(Ok(_)));
        if pressed(cmd, Key::S) && ready {
            if self.tab == Tab::Print {
                self.export_sheet(true, now);
            } else {
                self.export_png(now);
            }
        }
        if pressed(cmd | Modifiers::SHIFT, Key::C) && ready {
            self.copy_image(now);
        }
        if pressed(cmd, Key::D) && ready {
            self.save_to_codes(now);
        }
        if pressed(cmd, Key::P) {
            self.tab = Tab::Print;
        }
        if pressed(cmd, Key::O) {
            match self.tab {
                Tab::Batch => self.batch_open_csv(now),
                Tab::Scan => self.scan_open(ctx, now),
                _ => self.pick_logo(now),
            }
        }
    }

    fn draw_toast(&mut self, ctx: &egui::Context, now: f64) {
        let Some((msg, until, ok)) = self.toast.clone() else {
            return;
        };
        if now > until {
            self.toast = None;
            return;
        }
        #[allow(deprecated)]
        egui::Area::new(egui::Id::new("toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -48.0])
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(if ok { ink() } else { warn() })
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&msg).color(Color32::WHITE));
                            if until == f64::MAX && ui.small_button("×").clicked() {
                                self.toast = None;
                            }
                        });
                    });
            });
        if until != f64::MAX {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

/// Green check or amber "!" in a circle, then the message (drawn, so no emoji font needed).
fn badge(ui: &mut Ui, ok: bool, msg: &str) {
    let color = if ok { ok_green() } else { warn() };
    ui.horizontal(|ui| {
        let font = egui::FontId::proportional(16.0);
        let galley = ui
            .painter()
            .layout_no_wrap(msg.to_string(), font.clone(), color);
        let total = 26.0 + galley.size().x;
        ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
        let c = r.center();
        ui.painter().circle_filled(c, 10.0, color);
        if ok {
            ui.painter().line_segment(
                [c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.2, 3.8)],
                Stroke::new(2.2, Color32::WHITE),
            );
            ui.painter().line_segment(
                [c + Vec2::new(-1.2, 3.8), c + Vec2::new(4.8, -3.6)],
                Stroke::new(2.2, Color32::WHITE),
            );
        } else {
            ui.painter().line_segment(
                [c + Vec2::new(0.0, -5.0), c + Vec2::new(0.0, 1.5)],
                Stroke::new(2.4, Color32::WHITE),
            );
            ui.painter()
                .circle_filled(c + Vec2::new(0.0, 5.0), 1.4, Color32::WHITE);
        }
        ui.label(RichText::new(msg).font(font).color(color).strong());
    });
}

fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .color(Color32::WHITE)
            .strong(),
    )
    .fill(AMBER)
}

fn kind_label(k: Kind) -> S {
    match k {
        Kind::Link => S::Kind_link,
        Kind::Review => S::Kind_review,
        Kind::Wifi => S::Kind_wifi,
        Kind::Contact => S::Kind_contact,
        Kind::Email => S::Kind_email,
        Kind::Phone => S::Kind_phone,
        Kind::Sms => S::Kind_sms,
        Kind::Text => S::Kind_text,
        Kind::Event => S::Kind_event,
        Kind::Location => S::Kind_location,
        Kind::Payment => S::Kind_payment,
    }
}

fn payload_error(e: &PayloadError) -> S {
    match e {
        PayloadError::Empty => S::E_empty,
        PayloadError::BadUrl => S::E_url,
        PayloadError::BadEmail => S::E_email,
        PayloadError::BadPhone => S::E_phone,
        PayloadError::WifiPasswordTooShort => S::E_wpa,
        PayloadError::WepKeyLength => S::E_wep,
        PayloadError::TooLong => S::E_long,
        PayloadError::BadDate => S::E_date,
        PayloadError::BadTime => S::E_time,
        PayloadError::EndBeforeStart => S::E_end,
        PayloadError::BadLocation => S::E_location,
        PayloadError::BadHandle => S::E_handle,
        PayloadError::BadAmount => S::E_amount,
    }
}

/// Friendly text for a link warning.
fn risk_text(lang: Lang, r: &Risk) -> String {
    match r {
        Risk::NotHttps => t(lang, S::R_https).into(),
        Risk::IpAddress => t(lang, S::R_ip).into(),
        Risk::LookAlikeLetters => t(lang, S::R_lookalike).into(),
        Risk::ShortLink => t(lang, S::R_short).into(),
        Risk::DynamicQrService => {
            format!("{} {}", t(lang, S::R_dynamic), t(lang, S::R_dynamic_tip))
        }
        Risk::HiddenUser => t(lang, S::R_user).into(),
        Risk::BrandLookAlike(b) => {
            let name = match b.as_str() {
                "paypal" => "PayPal",
                "cashapp" => "Cash App",
                "wellsfargo" => "Wells Fargo",
                "bankofamerica" => "Bank of America",
                "usps" => "USPS",
                "irs" => "IRS",
                "fedex" => "FedEx",
                other => other,
            };
            let mut n = name.to_string();
            if let Some(f) = n.get_mut(0..1) {
                f.make_ascii_uppercase();
            }
            t(lang, S::R_brand).replace("{brand}", &n)
        }
        Risk::FileDownload => t(lang, S::R_file).into(),
        Risk::OddScheme => t(lang, S::R_scheme).into(),
    }
}

const LICENSES: &str = include_str!("../../THIRD_PARTY_NOTICES.md");
