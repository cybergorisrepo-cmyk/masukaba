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

/// Primary monitor work area (taskbar excluded) in logical points.
#[cfg(windows)]
fn work_area() -> Option<(f32, f32, f32, f32)> {
    #[repr(C)]
    struct Rect {
        l: i32,
        t: i32,
        r: i32,
        b: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(action: u32, p1: u32, p2: *mut Rect, ini: u32) -> i32;
        fn GetDpiForSystem() -> u32;
    }
    let mut r = Rect {
        l: 0,
        t: 0,
        r: 0,
        b: 0,
    };
    // SPI_GETWORKAREA = 0x30. The manifest makes us DPI aware, so this is in pixels.
    let ok = unsafe { SystemParametersInfoW(0x30, 0, &mut r, 0) };
    if ok == 0 || r.r <= r.l || r.b <= r.t {
        return None;
    }
    let dpi = unsafe { GetDpiForSystem() };
    let s = if dpi >= 96 { dpi as f32 / 96.0 } else { 1.0 };
    Some((
        r.l as f32 / s,
        r.t as f32 / s,
        (r.r - r.l) as f32 / s,
        (r.b - r.t) as f32 / s,
    ))
}

#[cfg(not(windows))]
fn work_area() -> Option<(f32, f32, f32, f32)> {
    None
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
    // Fit the window to the screen so the title bar (with its close button)
    // is never pushed off the top on small or high-scaling laptop screens.
    let (want_w, want_h) = (1180.0_f32, 780.0_f32);
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Masukaba")
        .with_app_id("KoolHippo.Masukaba")
        .with_decorations(true)
        .with_resizable(true)
        .with_min_inner_size([720.0, 520.0]);
    let mut centered = true;
    match work_area() {
        Some((x, y, w, h)) if w < want_w + 40.0 || h < want_h + 60.0 => {
            // Small screen: open maximized, inside the work area.
            let iw = (w - 16.0).max(640.0);
            let ih = (h - 48.0).max(480.0);
            viewport = viewport
                .with_inner_size([iw, ih])
                .with_min_inner_size([iw.min(720.0), ih.min(520.0)])
                .with_position([x + 8.0, y + 8.0])
                .with_maximized(true);
            centered = false;
            log::info!("small work area {w}x{h}: opening maximized");
        }
        _ => viewport = viewport.with_inner_size([want_w, want_h]),
    }
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        centered,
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
