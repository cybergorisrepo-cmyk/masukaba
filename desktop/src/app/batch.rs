//! Batch tab: many codes at once from a pasted list / spreadsheet cells or a CSV file.
//! The heavy work (drawing, scan-checking and packing hundreds of codes) runs on a
//! background thread so the window stays smooth; a progress bar shows how far it got.

use super::*;
use masukaba_core::batch::{self as mk, Row};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub struct BatchState {
    pub text: String,
    rows: Vec<Row>,
    parsed: String,
    pub label: bool,
    pub template: Template,
    job: Option<Job>,
}

impl Default for BatchState {
    fn default() -> Self {
        BatchState {
            text: String::new(),
            rows: Vec::new(),
            parsed: String::new(),
            label: true,
            template: Template::Stickers,
            job: None,
        }
    }
}

struct Job {
    done: Arc<AtomicUsize>,
    total: usize,
    rx: Receiver<Result<PathBuf, String>>,
}

impl BatchState {
    fn reparse(&mut self) {
        if self.parsed != self.text {
            self.rows = mk::parse(&self.text);
            self.parsed = self.text.clone();
        }
    }
    fn good(&self) -> Vec<(String, Payload)> {
        self.rows
            .iter()
            .filter_map(|r| {
                r.payload
                    .as_ref()
                    .ok()
                    .map(|p| (r.label.clone(), p.clone()))
            })
            .collect()
    }
}

enum Output {
    Zip,
    Pdf { sheet: Sheet, label: bool },
}

/// Does the actual work. Runs on a worker thread.
fn render(
    rows: Vec<(String, Payload)>,
    style: core::Style,
    logo: Option<Vec<u8>>,
    out: Output,
    path: &std::path::Path,
    done: &AtomicUsize,
) -> Result<(), String> {
    let design = |p: &Payload| Design {
        name: String::new(),
        payload: p.clone(),
        style: style.clone(),
        logo_png: logo.clone(),
    };
    let bytes = match out {
        Output::Zip => {
            let mut files = Vec::new();
            for (i, (label, p)) in rows.iter().enumerate() {
                let b = core::build(&design(p), 1200).map_err(|e| format!("{label}: {e:?}"))?;
                if b.scan != Scan::Ok {
                    log::warn!("batch row {label:?} did not pass the scan check");
                }
                files.push((mk::file_name(i, label, "png"), core::png_bytes(&b.image)));
                let svg = core::render::svg(&b.matrix, &style, logo.as_deref());
                files.push((mk::file_name(i, label, "svg"), svg.into_bytes()));
                done.store(i + 1, Ordering::Relaxed);
            }
            mk::zip(&files)
        }
        Output::Pdf { sheet, label } => {
            let px = print::code_px(sheet.template, sheet.paper);
            let per = sheet.template.per_page();
            let mut pdf = print::PdfWriter::new();
            for (c, chunk) in rows.chunks(per).enumerate() {
                let mut imgs = Vec::new();
                for (lbl, p) in chunk {
                    let b = core::build(&design(p), px).map_err(|e| format!("{lbl}: {e:?}"))?;
                    imgs.push((lbl.clone(), b.image));
                }
                let items: Vec<print::Item> = imgs
                    .iter()
                    .map(|(lbl, img)| print::Item {
                        code: img,
                        headline: label.then(|| lbl.clone()),
                        details: Some(Vec::new()),
                    })
                    .collect();
                for pg in print::pages_batch(&sheet, &items) {
                    pdf.add_page(&pg);
                }
                done.store((c * per + chunk.len()).min(rows.len()), Ordering::Relaxed);
            }
            pdf.finish(sheet.paper, "Masukaba batch")
        }
    };
    std::fs::write(path, bytes).map_err(|e| e.to_string())
}

impl App {
    pub(super) fn batch_open_csv(&mut self, now: f64) {
        let Some(p) = rfd::FileDialog::new()
            .add_filter("CSV / text", &["csv", "tsv", "txt"])
            .pick_file()
        else {
            return;
        };
        self.batch_load_file(&p, now);
    }

    pub(super) fn batch_load_file(&mut self, p: &std::path::Path, now: f64) {
        match std::fs::metadata(p) {
            Ok(m) if m.len() > 5 * 1024 * 1024 => {
                let m = self.s(S::E_drop);
                self.say(m, false, now);
                return;
            }
            _ => {}
        }
        match std::fs::read(p) {
            Ok(b) => self.batch_load_bytes(&b),
            Err(e) => {
                log::warn!("open {}: {e}", p.display());
                let m = self.s(S::E_drop);
                self.say(m, false, now);
            }
        }
    }

    pub(super) fn batch_load_bytes(&mut self, b: &[u8]) {
        // Excel sometimes saves CSV as Windows-1252; keep what we can read.
        self.batch.text = String::from_utf8_lossy(b).into_owned();
        self.tab = Tab::Batch;
    }

    fn batch_start(&mut self, pdf: bool, now: f64) {
        let rows = self.batch.good();
        if rows.is_empty() || self.batch.job.is_some() {
            return;
        }
        let (name, ext) = if pdf {
            ("masukaba-batch.pdf", "pdf")
        } else {
            ("masukaba-batch.zip", "zip")
        };
        let Some(path) = self.save_dialog(name, ext) else {
            return;
        };
        self.save_library(now);
        let mut sheet = self.sheet.clone();
        sheet.template = self.batch.template;
        let out = if pdf {
            Output::Pdf {
                sheet,
                label: self.batch.label,
            }
        } else {
            Output::Zip
        };
        let style = self.design.style.clone();
        let logo = self.design.logo_png.clone();
        let done = Arc::new(AtomicUsize::new(0));
        let (tx, rx) = channel();
        let total = rows.len();
        let d2 = done.clone();
        log::info!("batch: {total} codes -> {}", path.display());
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                render(rows, style, logo, out, &path, &d2)
            }))
            .unwrap_or_else(|_| Err("worker stopped unexpectedly".into()));
            let _ = tx.send(r.map(|_| path));
        });
        self.batch.job = Some(Job { done, total, rx });
    }

    pub(super) fn poll_batch(&mut self, ctx: &egui::Context, now: f64) {
        let Some(job) = &self.batch.job else { return };
        match job.rx.try_recv() {
            Ok(Ok(path)) => {
                self.batch.job = None;
                log::info!("batch saved {}", path.display());
                let m = format!(
                    "{} · {}",
                    self.s(S::Saved),
                    path.file_name()
                        .map(|f| f.to_string_lossy().to_string())
                        .unwrap_or_default()
                );
                self.say(m, true, now);
            }
            Ok(Err(e)) => {
                self.batch.job = None;
                log::error!("batch failed: {e}");
                let m = self.s(S::E_save);
                self.say(m, false, now);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.batch.job = None;
            }
        }
    }

    pub(super) fn batch_tab(&mut self, ui: &mut Ui, now: f64) {
        self.batch.reparse();
        let lang = self.lang;
        let l = |k| t(lang, k);
        egui::Panel::left("batchleft")
            .resizable(false)
            .exact_size(430.0)
            .frame(egui::Frame::new().fill(paper()).inner_margin(Margin::same(14)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    card(ui, |ui| {
                        ui.label(RichText::new(l(S::Tab_batch)).font(brand(19.0)).color(ink()));
                        ui.label(l(S::Batch_intro));
                        ui.add_space(4.0);
                        if ui.button(l(S::Open_csv)).clicked() {
                            self.batch_open_csv(now);
                        }
                        ui.add(
                            egui::TextEdit::multiline(&mut self.batch.text)
                                .hint_text("Table 1, https://yourshop.com/t/1\nTable 2, https://yourshop.com/t/2")
                                .font(egui::TextStyle::Monospace)
                                .desired_rows(14)
                                .desired_width(f32::INFINITY),
                        );
                        ui.label(RichText::new(l(S::Batch_style)).small());
                    });
                });
            });
        let good = self.batch.rows.iter().filter(|r| r.payload.is_ok()).count();
        let bad = self.batch.rows.len() - good;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(paper())
                    .inner_margin(Margin::same(18)),
            )
            .show(ui, |ui| {
                if self.batch.rows.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        ui.label(RichText::new(l(S::Batch_intro)).size(15.0));
                    });
                    return;
                }
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    badge_left(
                        ui,
                        true,
                        &l(S::Batch_ready).replace("{n}", &good.to_string()),
                    );
                    if bad > 0 {
                        ui.colored_label(warn(), l(S::Batch_bad).replace("{n}", &bad.to_string()));
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(l(S::Template)).strong());
                        for (tpl, k) in [
                            (Template::Stickers, S::T_stickers),
                            (Template::Cards, S::T_cards),
                            (Template::MiniSign, S::T_minisign),
                            (Template::Flyer, S::T_flyer),
                            (Template::Sign, S::T_sign),
                            (Template::TableTent, S::T_tent),
                        ] {
                            ui.radio_value(&mut self.batch.template, tpl, l(k));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(l(S::Paper)).strong());
                        ui.radio_value(&mut self.sheet.paper, Paper::Letter, "US Letter");
                        ui.radio_value(&mut self.sheet.paper, Paper::A4, "A4");
                        ui.checkbox(&mut self.batch.label, l(S::Batch_label));
                    });
                    ui.add_space(4.0);
                    if let Some(job) = &self.batch.job {
                        let d = job.done.load(Ordering::Relaxed);
                        ui.add(
                            egui::ProgressBar::new(d as f32 / job.total.max(1) as f32)
                                .text(format!("{} {d} / {}", l(S::Working), job.total))
                                .fill(AMBER),
                        );
                    } else {
                        ui.add_enabled_ui(good > 0, |ui| {
                            ui.horizontal(|ui| {
                                if ui.add(primary(l(S::Save_zip))).clicked() {
                                    self.batch_start(false, now);
                                }
                                if ui.button(l(S::Batch_pdf)).clicked() {
                                    self.batch_start(true, now);
                                }
                            });
                        });
                    }
                });
                ui.add_space(8.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Grid::new("rows")
                            .striped(true)
                            .spacing([14.0, 6.0])
                            .show(ui, |ui| {
                                for r in self.batch.rows.iter().take(300) {
                                    ui.label(
                                        RichText::new(format!("{} {}", l(S::Line), r.line)).small(),
                                    );
                                    ui.label(
                                        RichText::new(r.label.chars().take(48).collect::<String>())
                                            .strong(),
                                    );
                                    match &r.payload {
                                        Ok(p) => {
                                            ui.label(
                                                RichText::new(format!(
                                                    "✔ {} · {}",
                                                    l(kind_label(p.kind())),
                                                    p.summary()
                                                        .chars()
                                                        .take(48)
                                                        .collect::<String>()
                                                ))
                                                .color(ok_green()),
                                            );
                                        }
                                        Err(e) => {
                                            ui.colored_label(warn(), l(payload_error(e)));
                                        }
                                    }
                                    ui.end_row();
                                }
                            });
                        if self.batch.rows.len() > 300 {
                            ui.label(format!("… +{}", self.batch.rows.len() - 300));
                        }
                    });
            });
    }
}

/// Like `badge`, but left-aligned.
fn badge_left(ui: &mut Ui, ok: bool, msg: &str) {
    let color = if ok { ok_green() } else { warn() };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
        let c = r.center();
        ui.painter().circle_filled(c, 10.0, color);
        ui.painter().line_segment(
            [c + Vec2::new(-4.5, 0.5), c + Vec2::new(-1.2, 3.8)],
            Stroke::new(2.2, Color32::WHITE),
        );
        ui.painter().line_segment(
            [c + Vec2::new(-1.2, 3.8), c + Vec2::new(4.8, -3.6)],
            Stroke::new(2.2, Color32::WHITE),
        );
        ui.label(RichText::new(msg).size(16.0).color(color).strong());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_writes_zip_and_pdf() {
        let rows: Vec<(String, Payload)> = (0..23)
            .map(|i| {
                (
                    format!("Table {i}"),
                    Payload::Link {
                        url: format!("https://koolhippo.com/t/{i}"),
                    },
                )
            })
            .collect();
        let dir = std::env::temp_dir().join(format!("mk-batch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let done = AtomicUsize::new(0);
        let zip = dir.join("b.zip");
        render(
            rows.clone(),
            core::Style::default(),
            None,
            Output::Zip,
            &zip,
            &done,
        )
        .unwrap();
        assert_eq!(done.load(Ordering::Relaxed), 23);
        let z = std::fs::read(&zip).unwrap();
        assert_eq!(&z[..4], b"PK\x03\x04");
        let sheet = Sheet {
            template: Template::Stickers,
            paper: Paper::Letter,
            headline: String::new(),
            details: vec![],
            footer: String::new(),
            accent: [0xd9, 0x82, 0x1a],
            guides: true,
        };
        let pdf = dir.join("b.pdf");
        render(
            rows,
            core::Style::default(),
            None,
            Output::Pdf { sheet, label: true },
            &pdf,
            &done,
        )
        .unwrap();
        let p = std::fs::read(&pdf).unwrap();
        assert!(p.starts_with(b"%PDF-1.4"));
        assert!(String::from_utf8_lossy(&p).contains("/Count 2"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
