use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, RwLock},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RuleScope {
    Line,
    Paragraph,
    Chars(usize),
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub trigger: String,
    pub scope: RuleScope,
    pub pairs: Vec<(String, String)>,
    pub case_insensitive: bool,
    #[serde(default = "default_auto_fire")]
    pub auto_fire: bool,
    pub created_at: String,
    pub updated_at: String,
}

fn default_auto_fire() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RuleFileData {
    rules: Vec<Rule>,
}

#[derive(Clone)]
pub struct RuleManager {
    rule_file_path: PathBuf,
    rules: Arc<RwLock<Vec<Rule>>>,
}

const RULES_FILENAME: &str = "rules.json";
pub const CHARS_SCOPE_MIN: usize = 1;
pub const CHARS_SCOPE_MAX: usize = 100_000;

pub fn clean_chars_scope(n: usize) -> usize {
    n.clamp(CHARS_SCOPE_MIN, CHARS_SCOPE_MAX)
}

pub fn apply_rule(rule: &Rule, text: &str) -> Option<String> {
    let mut current = text.to_string();
    for (find, replace) in &rule.pairs {
        if find.is_empty() {
            continue;
        }
        if rule.case_insensitive {
            current = replace_case_insensitive(&current, find, replace);
        } else {
            current = current.replace(find, replace);
        }
    }
    (current != text).then_some(current)
}

fn replace_case_insensitive(text: &str, find: &str, replace: &str) -> String {
    let needle: String = find.to_lowercase();
    let span = find.chars().count();
    let hay: Vec<char> = text.chars().collect();
    if needle.is_empty() || hay.len() < span {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;
    while i < hay.len() {
        let hit = hay.len() - i >= span && matches_folding_window(&hay[i..i + span], &needle);
        if hit {
            out.push_str(replace);
            i += span;
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    out
}

fn matches_folding_window(window: &[char], needle_lower: &str) -> bool {
    let joined: String = window
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join("")
        .to_lowercase();
    joined == needle_lower
}

fn paragraph_start(chars: &[char]) -> usize {
    let mut start = 0usize;
    for i in 1..chars.len() {
        if chars[i - 1] == '\n' && chars[i] == '\n' {
            start = i + 1;
        }
    }
    start
}

pub fn rule_region(buffer: &str, scope: &RuleScope, trigger: &str) -> String {
    let chars: Vec<char> = buffer.chars().collect();
    let total = chars.len();
    let start = match scope {
        RuleScope::Line => chars.iter().rposition(|&c| c == '\n').map_or(0, |i| i + 1),
        RuleScope::Paragraph => paragraph_start(&chars),
        RuleScope::Chars(n) => total.saturating_sub(*n),
        RuleScope::All => 0,
    };
    let floor = total.saturating_sub(trigger.chars().count());
    let start = start.min(floor);
    if start >= total {
        return String::new();
    }
    chars[start..].iter().collect()
}

impl RuleManager {
    pub fn new(data_dir: PathBuf) -> Self {
        let rule_file_path = data_dir.join(RULES_FILENAME);
        let rules = Self::load_rules(&rule_file_path);
        Self {
            rule_file_path,
            rules: Arc::new(RwLock::new(rules)),
        }
    }

    fn load_rules(file_path: &PathBuf) -> Vec<Rule> {
        if file_path.exists() {
            match fs::read_to_string(file_path) {
                Ok(content) => match serde_json::from_str::<RuleFileData>(&content) {
                    Ok(data) => data.rules,
                    Err(_) => vec![],
                },
                Err(_) => vec![],
            }
        } else {
            vec![]
        }
    }

    fn save_rules(&self) -> Result<(), String> {
        let rules = self.rules.read().map_err(|e| e.to_string())?;
        let data = RuleFileData { rules: rules.clone() };
        let content = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
        if let Some(parent) = self.rule_file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&self.rule_file_path, content).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_rules(&self) -> Vec<Rule> {
        self.rules.read().unwrap().clone()
    }

    pub fn get_enabled_rules(&self) -> Vec<Rule> {
        self.rules
            .read()
            .unwrap()
            .iter()
            .filter(|r| r.enabled)
            .cloned()
            .collect()
    }

    pub fn add_rule(
        &self,
        name: String,
        trigger: String,
        scope: RuleScope,
        pairs: Vec<(String, String)>,
        case_insensitive: bool,
    ) -> Result<Rule, String> {
        let now = chrono::Utc::now().to_rfc3339();
        let rule = Rule {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            enabled: true,
            trigger,
            scope,
            pairs,
            case_insensitive,
            auto_fire: true,
            created_at: now.clone(),
            updated_at: now,
        };
        {
            let mut rules = self.rules.write().map_err(|e| e.to_string())?;
            rules.push(rule.clone());
        }
        self.save_rules()?;
        Ok(rule)
    }

    pub fn set_rule_auto_fire(&self, id: &str, auto_fire: bool) -> Result<Rule, String> {
        let rule = {
            let mut rules = self.rules.write().map_err(|e| e.to_string())?;
            let rule = rules
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| format!("rule {id} not found"))?;
            rule.auto_fire = auto_fire;
            rule.updated_at = chrono::Utc::now().to_rfc3339();
            rule.clone()
        };
        self.save_rules()?;
        Ok(rule)
    }

    pub fn update_rule(
        &self,
        id: String,
        name: Option<String>,
        trigger: Option<String>,
        scope: Option<RuleScope>,
        pairs: Option<Vec<(String, String)>>,
        case_insensitive: Option<bool>,
        enabled: Option<bool>,
    ) -> Result<Rule, String> {
        {
            let mut rules = self.rules.write().map_err(|e| e.to_string())?;
            let rule = rules
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| "Rule not found".to_string())?;

            if let Some(v) = name { rule.name = v; }
            if let Some(v) = trigger { rule.trigger = v; }
            if let Some(v) = scope { rule.scope = v; }
            if let Some(v) = pairs { rule.pairs = v; }
            if let Some(v) = case_insensitive { rule.case_insensitive = v; }
            if let Some(v) = enabled { rule.enabled = v; }

            rule.updated_at = chrono::Utc::now().to_rfc3339();
            Ok(rule.clone())
        }
        .and_then(|rule| {
            self.save_rules()?;
            Ok(rule)
        })
    }

    pub fn delete_rule(&self, id: String) -> Result<(), String> {
        {
            let mut rules = self.rules.write().map_err(|e| e.to_string())?;
            let len_before = rules.len();
            rules.retain(|r| r.id != id);
            if rules.len() == len_before {
                return Err("Rule not found".to_string());
            }
        }
        self.save_rules()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(trigger: &str, scope: RuleScope, pairs: &[(&str, &str)], ci: bool) -> Rule {
        Rule {
            id: String::new(),
            name: String::new(),
            enabled: true,
            trigger: trigger.to_string(),
            scope,
            pairs: pairs
                .iter()
                .map(|(f, r)| (f.to_string(), r.to_string()))
                .collect(),
            case_insensitive: ci,
            auto_fire: true,
            created_at: String::new(),
            updated_at: String::new(),
        }
    }

    #[test]
    fn apply_rule_returns_none_when_no_pair_matches() {
        let r = rule(".frx", RuleScope::Line, &[("x.com", "fixup.com")], false);
        assert_eq!(apply_rule(&r, "I browse y.com daily"), None);
        assert_eq!(apply_rule(&r, ""), None);
    }

    #[test]
    fn apply_rule_replaces_every_occurrence() {
        let r = rule(".frx", RuleScope::Line, &[("x.com", "fixup.com")], false);
        assert_eq!(
            apply_rule(&r, "I read x.com at x.com and x.com"),
            Some("I read fixup.com at fixup.com and fixup.com".to_string())
        );
    }

    #[test]
    fn apply_rule_case_insensitive_matches_any_case() {
        let r = rule(".frx", RuleScope::Line, &[("x.com", "fixup.com")], true);
        assert_eq!(
            apply_rule(&r, "Read X.COM and x.COM"),
            Some("Read fixup.com and fixup.com".to_string())
        );
    }

    #[test]
    fn apply_rule_case_sensitive_misses_other_case() {
        let r = rule(".frx", RuleScope::Line, &[("X.com", "fixup.com")], false);
        assert_eq!(apply_rule(&r, "read x.com now"), None);
    }

    #[test]
    fn apply_rule_accented_text_matches_folding() {
        let r = rule(".frx", RuleScope::Line, &[("café", "tea")], true);
        assert_eq!(
            apply_rule(&r, "hot CAFÉ time"),
            Some("hot tea time".to_string())
        );
    }

    #[test]
    fn apply_rule_that_changes_nothing_returns_none() {
        let r = rule(".frx", RuleScope::Line, &[("x.com", "x.com")], false);
        assert_eq!(apply_rule(&r, "I use x.com"), None);
        let identity = rule(".frx", RuleScope::Line, &[("X.COM", "x.com")], true);
        assert_eq!(apply_rule(&identity, "I use x.com"), None);
    }

    #[test]
    fn apply_rule_runs_pairs_in_sequence() {
        let r = rule(
            ".frx",
            RuleScope::Line,
            &[("x.com", "y.com"), ("y.com", "z.com")],
            false,
        );
        assert_eq!(
            apply_rule(&r, "x.com and y.com"),
            Some("z.com and z.com".to_string())
        );
    }

    #[test]
    fn apply_rule_empty_replacement_deletes_find_text() {
        let r = rule(".frx", RuleScope::Line, &[("hello ", "")], false);
        assert_eq!(apply_rule(&r, "hello world"), Some("world".to_string()));
    }

    #[test]
    fn apply_rule_skips_empty_find_pairs() {
        let r = rule(
            ".frx",
            RuleScope::Line,
            &[("", "boom"), ("x.com", "fixup.com")],
            false,
        );
        assert_eq!(
            apply_rule(&r, "I use x.com"),
            Some("I use fixup.com".to_string())
        );
    }

    #[test]
    fn rule_region_line_starts_after_last_newline() {
        let region = rule_region("para one\nfix me .frx", &RuleScope::Line, ".frx");
        assert_eq!(region, "fix me .frx");
        let plain = rule_region("abc\ndef", &RuleScope::Line, "def");
        assert_eq!(plain, "def");
    }

    #[test]
    fn rule_region_paragraph_starts_after_last_blank_line() {
        let region = rule_region("a\n\nb\n\nc final .frx", &RuleScope::Paragraph, ".frx");
        assert_eq!(region, "c final .frx");
        let first = rule_region("a\nb\n\nc", &RuleScope::Paragraph, "c");
        assert_eq!(first, "c");
    }

    #[test]
    fn rule_region_chars_takes_fixed_tail() {
        let region = rule_region("abcdef", &RuleScope::Chars(3), "def");
        assert_eq!(region, "def");
    }

    #[test]
    fn rule_region_clamps_when_buffer_shorter_than_scope() {
        let region = rule_region("short .frx", &RuleScope::Chars(100), ".frx");
        assert_eq!(region, "short .frx");
        let lineless = rule_region("one line", &RuleScope::Line, "line");
        assert_eq!(lineless, "one line");
        let blankless = rule_region("one\nline", &RuleScope::Paragraph, "line");
        assert_eq!(blankless, "one\nline");
    }

    #[test]
    fn rule_region_never_cuts_into_the_trigger() {
        let region = rule_region("hello .frx", &RuleScope::Chars(2), ".frx");
        assert_eq!(region, ".frx");
    }

    #[test]
    fn rule_region_zero_chars_scope_collapses_to_trigger_floor() {
        let region = rule_region("hello .frx", &RuleScope::Chars(0), ".frx");
        assert_eq!(region, ".frx");
    }

    #[test]
    fn rule_region_all_takes_the_whole_buffer() {
        let region = rule_region("para one\nfix me .frx", &RuleScope::All, ".frx");
        assert_eq!(region, "para one\nfix me .frx");
        let plain = rule_region("abc", &RuleScope::All, "abc");
        assert_eq!(plain, "abc");
    }

    #[test]
    fn rule_scope_all_roundtrips_json() {
        let json = serde_json::to_string(&RuleScope::All).unwrap();
        assert_eq!(json, r#""All""#);
        let parsed: RuleScope = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, RuleScope::All);
        for legacy in [r#""Line""#, r#""Paragraph""#, r#"{"Chars":40}"#] {
            let parsed: RuleScope = serde_json::from_str(legacy)
                .unwrap_or_else(|_| panic!("legacy scope {legacy} must still parse"));
            let reparsed = serde_json::to_string(&parsed).unwrap();
            assert_eq!(reparsed, legacy.replace(" ", ""));
        }
    }

    #[test]
    fn rule_manager_roundtrips_rules_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_path_buf();
        let mgr = RuleManager::new(path.clone());
        let created = mgr
            .add_rule(
                "Fix domain".to_string(),
                ".frx".to_string(),
                RuleScope::Chars(40),
                vec![("x.com".to_string(), "fixup.com".to_string())],
                true,
            )
            .unwrap();
        assert!(created.enabled);
        assert_eq!(created.scope, RuleScope::Chars(40));

        let reloaded = RuleManager::new(path.clone());
        let rules = reloaded.get_rules();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].id, created.id);
        assert_eq!(rules[0].trigger, ".frx");
        assert_eq!(rules[0].pairs[0].1, "fixup.com");
        assert!(rules[0].case_insensitive);
        assert_eq!(reloaded.get_enabled_rules().len(), 1);

        let updated = reloaded
            .update_rule(created.id.clone(), None, None, None, None, Some(false), Some(false))
            .unwrap();
        assert!(!updated.case_insensitive);
        assert!(!updated.enabled);
        let after_update = RuleManager::new(path.clone());
        assert_eq!(after_update.get_enabled_rules().len(), 0);
        assert_eq!(after_update.get_rules().len(), 1);

        assert!(reloaded.delete_rule(created.id.clone()).is_ok());
        assert!(reloaded.delete_rule(created.id.clone()).is_err());
        assert_eq!(RuleManager::new(path).get_rules().len(), 0);
    }
}
