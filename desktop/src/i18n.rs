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
                            let key: &'static str = Box::leak(k.clone().into_boxed_str());
                            v.as_str().map(|s| (key, s.to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn locale_keys(json: &str) -> std::collections::BTreeSet<String> {
        serde_json::from_str::<Value>(json)
            .ok()
            .and_then(|value| value.as_object().cloned())
            .map(|obj| obj.keys().cloned().collect())
            .unwrap_or_default()
    }

    #[test]
    fn en_and_fr_locales_share_the_same_keys() {
        let en = locale_keys(EN_JSON);
        let fr = locale_keys(FR_JSON);
        assert!(!en.is_empty());
        let fr_missing: Vec<_> = en.difference(&fr).collect();
        let en_missing: Vec<_> = fr.difference(&en).collect();
        assert!(
            fr_missing.is_empty() && en_missing.is_empty(),
            "fr missing {fr_missing:?}, en missing {en_missing:?}"
        );
    }

    #[test]
    fn interpolation_fills_every_named_param() {
        let filled = t_with("en", "trainer.round", &[("n", "3"), ("total", "10")]);
        assert_eq!(filled, "Round 3 of 10");
        assert!(
            t("en", "trainer.round").contains("{n}"),
            "raw template keeps the n placeholder"
        );
        assert_eq!(
            t_with("fr", "stats.days_hint", &[("n", "14")]),
            "14 derniers jours"
        );
    }
}
