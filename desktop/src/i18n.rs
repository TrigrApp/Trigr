//! i18n — strings loaded at compile time from the legacy app's translation
//! files (`legacy/src/i18n/en.json` + `fr.json`, copied verbatim into
//! `desktop/src/i18n/`) so every label matches the legacy frontend exactly.

use serde_json::Value;
use std::collections::HashMap;
use std::sync::OnceLock;

const EN_JSON: &str = include_str!("i18n/en.json");
const FR_JSON: &str = include_str!("i18n/fr.json");

pub const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("fr", "Français")];

struct Locales {
    en: HashMap<&'static str, String>,
    fr: HashMap<&'static str, String>,
}

fn locales() -> &'static Locales {
    static LOCALES: OnceLock<Locales> = OnceLock::new();
    LOCALES.get_or_init(|| Locales {
        en: parse(EN_JSON),
        fr: parse(FR_JSON),
    })
}

fn parse(json: &str) -> HashMap<&'static str, String> {
    serde_json::from_str::<Value>(json)
        .ok()
        .map(|value| {
            value
                .as_object()
                .map(|obj| {
                    obj.iter()
                        .filter_map(|(k, v)| {
                            // 'static keys come from include_str! constants
                            let key: &'static str = Box::leak(k.clone().into_boxed_str());
                            v.as_str().map(|s| (key, s.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

/// Translate `key` for `lang`, same fallback rule as the legacy `t()`:
/// lang map -> en map -> the key itself. Supports `{param}` substitution.
pub fn t(lang: &str, key: &str) -> String {
    let loc = locales();
    let raw = if lang == "fr" {
        loc.fr.get(key).cloned()
    } else {
        loc.en.get(key).cloned()
    }
    .or_else(|| loc.en.get(key).cloned())
    .unwrap_or_else(|| key.to_string());
    raw
}

pub fn t_with(lang: &str, key: &str, params: &[(&str, &str)]) -> String {
    let mut out = t(lang, key);
    for (name, value) in params {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}
