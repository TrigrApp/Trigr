use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub ender_char: String,
    pub theme_color: String,
    pub font_size: u32,
    pub language: String,
    #[serde(default)]
    pub setup_hint_dismissed: bool,
    #[serde(default)]
    pub quiet_apps: Vec<String>,
    #[serde(default = "default_true")]
    pub quiet_enabled: bool,
    #[serde(default = "default_true")]
    pub launcher_enabled: bool,
    #[serde(default)]
    pub launcher_hotkey: String,
    #[serde(default)]
    pub best_streak: u32,
}

fn default_true() -> bool {
    true
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ender_char: "!".to_string(),
            theme_color: "#8b5cf6".to_string(),
            font_size: 14,
            language: "en".to_string(),
            setup_hint_dismissed: false,
            quiet_apps: Vec::new(),
            quiet_enabled: true,
            launcher_enabled: true,
            launcher_hotkey: String::new(),
            best_streak: 0,
        }
    }
}

pub fn settings_path() -> Option<PathBuf> {
    trigr_engine::settings::get_settings_path()
}

impl AppSettings {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_settings_files_get_launcher_and_quiet_defaults() {
        let legacy = r##"
        {
            "ender_char": "!",
            "theme_color": "#8b5cf6",
            "font_size": 14,
            "language": "en",
            "setup_hint_dismissed": true
        }
        "##;
        let parsed: AppSettings = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.launcher_enabled, true);
        assert_eq!(parsed.quiet_enabled, true);
        assert!(parsed.quiet_apps.is_empty());
        assert!(parsed.launcher_hotkey.is_empty());
        assert_eq!(parsed.best_streak, 0);
    }

    #[test]
    fn launcher_and_quiet_fields_roundtrip() {
        let settings = AppSettings {
            quiet_apps: vec!["notepad.exe".to_string(), "code.exe".to_string()],
            quiet_enabled: false,
            launcher_enabled: false,
            launcher_hotkey: "Ctrl+Shift+K".to_string(),
            best_streak: 27,
            ..Default::default()
        };
        let content = serde_json::to_string_pretty(&settings).unwrap();
        let reparsed: AppSettings = serde_json::from_str(&content).unwrap();
        assert_eq!(reparsed.quiet_apps, settings.quiet_apps);
        assert_eq!(reparsed.quiet_enabled, false);
        assert_eq!(reparsed.launcher_enabled, false);
        assert_eq!(reparsed.launcher_hotkey, "Ctrl+Shift+K");
        assert_eq!(reparsed.best_streak, 27);
    }
}
