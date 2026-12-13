//! Where Masukaba keeps its things: %APPDATA%\KoolHippo\Masukaba on Windows
//! (~/.local/share/KoolHippo/Masukaba elsewhere). Saved codes are one JSON file,
//! written atomically with a backup so a crash or power cut can't eat it.

use crate::i18n::Lang;
use masukaba_core::{BrandKit, Design};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_DATA_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("KoolHippo").join("Masukaba")
}

pub fn log_path() -> PathBuf {
    data_dir().join("logs").join("masukaba.log")
}

/// Current file format version (for future migrations).
pub const SCHEMA: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub lang: Option<Lang>,
    #[serde(default)]
    pub codes: Vec<Design>,
    /// Last folder used in a save dialog.
    #[serde(default)]
    pub last_dir: Option<PathBuf>,
    #[serde(default)]
    pub kits: Vec<BrandKit>,
    #[serde(default)]
    pub theme: ThemeChoice,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl Default for Library {
    fn default() -> Self {
        Library {
            schema: SCHEMA,
            lang: None,
            codes: Vec::new(),
            last_dir: None,
            kits: Vec::new(),
            theme: ThemeChoice::System,
        }
    }
}

impl Library {
    pub fn path_in(dir: &Path) -> PathBuf {
        dir.join("codes.json")
    }

    /// Never fails: a missing file is an empty library; a damaged one falls back to the
    /// backup, and if both are damaged it is set aside (renamed) and we start fresh.
    pub fn load(dir: &Path) -> (Library, Option<String>) {
        let p = Self::path_in(dir);
        let bak = p.with_extension("json.bak");
        match read(&p) {
            Ok(Some(l)) => (l, None),
            Ok(None) => (Library::default(), None),
            Err(e) => {
                log::warn!("codes.json unreadable ({e}); trying backup");
                match read(&bak) {
                    Ok(Some(l)) => (l, Some("Restored your codes from the backup copy.".into())),
                    _ => {
                        let aside = p.with_extension(format!("damaged-{}.json", now_secs()));
                        let _ = std::fs::rename(&p, &aside);
                        (
                            Library::default(),
                            Some(format!(
                                "Your saved codes file was damaged and was set aside as {}.",
                                aside.display()
                            )),
                        )
                    }
                }
            }
        }
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let p = Self::path_in(dir);
        let tmp = p.with_extension("json.tmp");
        let mut me = self.clone();
        me.schema = SCHEMA;
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(&me).map_err(std::io::Error::other)?,
        )?;
        if p.exists() {
            let _ = std::fs::copy(&p, p.with_extension("json.bak"));
        }
        std::fs::rename(&tmp, &p)
    }
}

fn read(p: &Path) -> Result<Option<Library>, String> {
    match std::fs::read(p) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Tiny file logger (one file, trimmed when it gets big). No data leaves the PC.
pub struct FileLog {
    file: std::sync::Mutex<Option<std::fs::File>>,
}

impl log::Log for FileLog {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        if let Ok(mut g) = self.file.lock() {
            if let Some(f) = g.as_mut() {
                use std::io::Write;
                let _ = writeln!(f, "{} {:<5} {}", now_secs(), r.level(), r.args());
            }
        }
    }
    fn flush(&self) {
        if let Ok(mut g) = self.file.lock() {
            if let Some(f) = g.as_mut() {
                use std::io::Write;
                let _ = f.flush();
            }
        }
    }
}

pub fn init_logging() {
    let p = log_path();
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    if std::fs::metadata(&p)
        .map(|m| m.len() > 1_000_000)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&p, p.with_extension("old.log"));
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&p)
        .ok();
    let logger = Box::leak(Box::new(FileLog {
        file: std::sync::Mutex::new(file),
    }));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use masukaba_core::Payload;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "masukaba-test-{}-{}",
            std::process::id(),
            rand_suffix()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn rand_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }

    #[test]
    fn roundtrip_and_backup() {
        let d = tmp();
        let mut l = Library::default();
        l.codes
            .push(Design::new(Payload::Text { text: "hi".into() }));
        l.save(&d).unwrap();
        l.codes
            .push(Design::new(Payload::Text { text: "two".into() }));
        l.save(&d).unwrap();
        let (back, warn) = Library::load(&d);
        assert!(warn.is_none());
        assert_eq!(back.codes.len(), 2);
        // Damage the main file: the backup (1 code) is used.
        std::fs::write(Library::path_in(&d), b"{broken").unwrap();
        let (back, warn) = Library::load(&d);
        assert_eq!(back.codes.len(), 1);
        assert!(warn.is_some());
    }

    #[test]
    fn missing_is_empty() {
        let (l, w) = Library::load(&tmp());
        assert!(l.codes.is_empty() && w.is_none());
    }

    #[test]
    fn both_damaged_starts_fresh_and_keeps_file() {
        let d = tmp();
        std::fs::write(Library::path_in(&d), b"nope").unwrap();
        std::fs::write(Library::path_in(&d).with_extension("json.bak"), b"nope").unwrap();
        let (l, w) = Library::load(&d);
        assert!(l.codes.is_empty() && w.is_some());
        assert!(std::fs::read_dir(&d).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains("damaged")));
    }
}
