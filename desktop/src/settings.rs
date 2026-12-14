//! App settings — ported from the legacy Tauri app (`legacy/src-tauri/src/lib.rs`
//! `AppSettings`). Same JSON shape, same file (settings.json in the app-data
//! dir via `engine::settings::get_settings_path()`), same defaults.

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub ender_char: String,
    pub theme_color: String,
    pub font_size: u32,
    pub language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ender_char: "!".to_string(),
            theme_color: "#8b5cf6".to_string(),
            font_size: 14,
            language: "en".to_string(),
        }
    }
}

pub fn settings_path() -> Option<PathBuf> {
    trigr_engine::settings::get_settings_path()
}

impl AppSettings {
    /// Load from disk, falling back to defaults on any failure (same
    /// fail-soft behavior as the legacy app).
    pub fn load() -> Self {
        match settings_path() {
            Some(path) => match fs::read_to_string(path) {
                Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
                Err(_) => Self::default(),
            },
            None => Self::default(),
        }
    }

    pub fn save(&self) {
        if let Some(path) = settings_path() {
            let content = serde_json::to_string_pretty(self).unwrap_or_default();
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).ok();
            }
            fs::write(path, content).ok();
        }
    }
}
