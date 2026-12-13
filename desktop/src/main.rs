//! Masukaba: free, open-source QR codes that never expire.
//! Copyright (C) 2026 KoolHippo LLC. Licensed under the Apache License 2.0.
//!
//! No console window on Windows, ever: the app is a GUI-subsystem program.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod i18n;
mod storage;

use eframe::egui;
use std::sync::Arc;

pub const ICON_256: &[u8] = include_bytes!("../assets/icon-256.png");
pub const ICON_64: &[u8] = include_bytes!("../assets/icon-64.png");

fn friendly_error(detail: &str) {
    log::error!("{detail}");
    log::logger().flush();
    let lang = i18n::Lang::detect();
    let msg = format!(
        "{}\n\n{}",
        i18n::t(lang, i18n::S::Oops),
        storage::log_path().display()
    );
    let _ = rfd::MessageDialog::new()
        .set_title("Masukaba")
        .set_description(msg)
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

fn main() {
    storage::init_logging();
    log::info!("Masukaba {} starting", env!("CARGO_PKG_VERSION"));
    std::panic::set_hook(Box::new(|info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        friendly_error(&format!("panic at {loc}: {msg}"));
    }));

    let icon = image::load_from_memory(ICON_64)
        .map(|i| i.to_rgba8())
        .ok()
        .map(|i| {
            Arc::new(egui::IconData {
                width: i.width(),
                height: i.height(),
                rgba: i.into_raw(),
            })
        });
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Masukaba")
        .with_app_id("KoolHippo.Masukaba")
        .with_inner_size([1180.0, 780.0])
        .with_min_inner_size([920.0, 620.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        renderer: eframe::Renderer::Glow,
        persist_window: false,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Masukaba",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    ) {
        friendly_error(&format!("window system error: {e}"));
    }
    log::info!("Masukaba closed");
    log::logger().flush();
}
