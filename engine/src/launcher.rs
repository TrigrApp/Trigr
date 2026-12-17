use crate::trigger::Trigger;

pub const LAUNCHER_MAX_RESULTS: usize = 9;

const MATCH_BASE: i32 = 10;
const RUN_BONUS: i32 = 8;
const BOUNDARY_BONUS: i32 = 12;
const PREFIX_BONUS: i32 = 60;
const EXACT_BONUS: i32 = 90;
const GAP_PENALTY: i32 = 1;
const GAP_PENALTY_MAX: i32 = 16;
const NAME_WEIGHT_NUM: i32 = 3;
const NAME_WEIGHT_DEN: i32 = 4;

pub struct LauncherCandidate {
    pub trigger_text: String,
    pub name: String,
    pub args_mode: bool,
    pub replacement: String,
    pub is_rule: bool,
}

pub struct LauncherMatch {
    pub trigger_text: String,
    pub name: String,
    pub args_mode: bool,
    pub is_rule: bool,
    pub replacement: String,
    pub score: i32,
}

pub fn scan(candidates: &[LauncherCandidate], query: &str, limit: usize) -> Vec<LauncherMatch> {
    let limit = limit.min(LAUNCHER_MAX_RESULTS).max(1);
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return candidates
            .iter()
            .take(limit)
            .map(|c| LauncherMatch {
                trigger_text: c.trigger_text.clone(),
                name: String::new(),
                args_mode: c.args_mode,
                is_rule: c.is_rule,
                replacement: c.replacement.clone(),
                score: 0,
            })
            .collect();
    }
    let mut matches: Vec<LauncherMatch> = Vec::new();
    for cand in candidates {
        let mut best = score_text(&cand.trigger_text, &query);
        if !cand.name.is_empty() {
            if let Some(name_score) = score_text(&cand.name, &query) {
                let weighted = name_score * NAME_WEIGHT_NUM / NAME_WEIGHT_DEN;
                if weighted > best.unwrap_or(i32::MIN) {
                    best = Some(weighted);
                }
            }
        }
        let Some(score) = best else {
            continue;
        };
        matches.push(LauncherMatch {
            trigger_text: cand.trigger_text.clone(),
            name: cand.name.clone(),
            args_mode: cand.args_mode,
            is_rule: cand.is_rule,
            replacement: cand.replacement.clone(),
            score,
        });
    }
    matches.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.trigger_text.len().cmp(&b.trigger_text.len()))
    });
    matches.truncate(limit);
    matches
}

fn score_text(haystack: &str, query: &str) -> Option<i32> {
    let lowered = haystack.to_lowercase();
    let hay: Vec<char> = lowered.chars().collect();
    let mut score = 0;
    let mut prev: Option<usize> = None;
    let mut total_gap = 0;
    for qc in query.chars() {
        let start = prev.map_or(0, |p| p + 1);
        let mut hit: Option<usize> = None;
        for (i, hc) in hay.iter().enumerate().skip(start) {
            if *hc == qc {
                hit = Some(i);
                break;
            }
        }
        let Some(idx) = hit else {
            return None;
        };
        score += MATCH_BASE;
        if prev.is_some_and(|p| idx == p + 1) {
            score += RUN_BONUS;
        }
        if idx == 0 || !is_word_char(hay[idx - 1]) {
            score += BOUNDARY_BONUS;
        }
        if let Some(p) = prev {
            let gap = (idx - p - 1) as i32;
            total_gap += gap;
        }
        prev = Some(idx);
    }
    let total_gap = total_gap.min(GAP_PENALTY_MAX);
    score -= total_gap * GAP_PENALTY;
    if lowered.ends_with(query) {
        score += BOUNDARY_BONUS;
    }
    if lowered.starts_with(query) {
        score += PREFIX_BONUS;
        if lowered.len() == query.len() {
            score += EXACT_BONUS;
        }
    }
    Some(score)
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
}

pub fn candidate_from_trigger(trigger: &Trigger) -> LauncherCandidate {
    let name = trigger
        .id
        .strip_prefix("pkg:")
        .map(str::to_string)
        .unwrap_or_default();
    LauncherCandidate {
        trigger_text: trigger.trigger_text.clone(),
        name,
        args_mode: trigger.args_mode,
        replacement: trigger.replacement.clone(),
        is_rule: false,
    }
}

pub fn candidate_from_rule_name(trigger_text: &str, name: &str) -> LauncherCandidate {
    LauncherCandidate {
        trigger_text: trigger_text.to_string(),
        name: name.to_string(),
        args_mode: false,
        replacement: String::new(),
        is_rule: true,
    }
}

pub const LAUNCHER_MOD_ALT: u32 = 0x0001;
pub const LAUNCHER_MOD_CTRL: u32 = 0x0002;
pub const LAUNCHER_MOD_SHIFT: u32 = 0x0004;
pub const LAUNCHER_MOD_WIN: u32 = 0x0008;

const VK_BACK: u32 = 0x08;
const VK_TAB: u32 = 0x09;
const VK_RETURN: u32 = 0x0d;
const VK_PAGE_UP: u32 = 0x21;
const VK_PAGE_DOWN: u32 = 0x22;
const VK_END: u32 = 0x23;
const VK_HOME: u32 = 0x24;
const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;
const VK_INSERT: u32 = 0x2d;
const VK_DELETE: u32 = 0x2e;
const VK_SPACE: u32 = 0x20;
const VK_F1: u32 = 0x70;
const VK_F24: u32 = 0x87;
const VK_SEMICOLON: u32 = 0xba;
const VK_EQUAL: u32 = 0xbb;
const VK_COMMA: u32 = 0xbc;
const VK_MINUS: u32 = 0xbd;
const VK_PERIOD: u32 = 0xbe;
const VK_SLASH: u32 = 0xbf;
const VK_BACKQUOTE: u32 = 0xc0;
const VK_BRACKET_LEFT: u32 = 0xdb;
const VK_BACKSLASH: u32 = 0xdc;
const VK_BRACKET_RIGHT: u32 = 0xdd;
const VK_QUOTE: u32 = 0xde;

pub fn launcher_combo_pack(mods: u32, vk: u32) -> u32 {
    (mods << 8) | vk
}

pub fn launcher_combo_mods(packed: u32) -> u32 {
    (packed >> 8) & 0xff
}

pub fn launcher_combo_vk(packed: u32) -> u32 {
    packed & 0xff
}

pub fn launcher_combo_is_f_key(vk: u32) -> bool {
    (VK_F1..=VK_F24).contains(&vk)
}

pub fn launcher_combo_from_keystroke(
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    key: &str,
) -> Option<u32> {
    let key = key.trim().to_lowercase();
    if key.is_empty() || key == "escape" {
        return None;
    }
    let (vk, shifted) = key_vk(&key)?;
    let mut mods = 0u32;
    if ctrl {
        mods |= LAUNCHER_MOD_CTRL;
    }
    if alt {
        mods |= LAUNCHER_MOD_ALT;
    }
    if shift {
        mods |= LAUNCHER_MOD_SHIFT;
    }
    if win {
        mods |= LAUNCHER_MOD_WIN;
    }
    if shifted {
        mods |= LAUNCHER_MOD_SHIFT;
    }
    if mods == 0 && !launcher_combo_is_f_key(vk) {
        return None;
    }
    Some(launcher_combo_pack(mods, vk))
}

pub fn launcher_combo_label(packed: u32) -> String {
    let mods = launcher_combo_mods(packed);
    let vk = launcher_combo_vk(packed);
    let mut parts: Vec<&str> = Vec::new();
    if mods & LAUNCHER_MOD_CTRL != 0 {
        parts.push("Ctrl");
    }
    if mods & LAUNCHER_MOD_ALT != 0 {
        parts.push("Alt");
    }
    if mods & LAUNCHER_MOD_SHIFT != 0 {
        parts.push("Shift");
    }
    if mods & LAUNCHER_MOD_WIN != 0 {
        parts.push("Win");
    }
    match vk_label(vk) {
        Some(tok) => {
            parts.push(tok);
            parts.join("+")
        }
        None => String::new(),
    }
}

pub fn launcher_combo_tokens(packed: u32) -> Vec<String> {
    launcher_combo_label(packed)
        .split('+')
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn launcher_combo_parse(text: &str) -> Option<u32> {
    let mut mods = 0u32;
    let mut key: Option<&str> = None;
    for part in text.split('+').filter(|p| !p.is_empty()) {
        match part.to_lowercase().as_str() {
            "ctrl" | "control" => mods |= LAUNCHER_MOD_CTRL,
            "alt" => mods |= LAUNCHER_MOD_ALT,
            "shift" => mods |= LAUNCHER_MOD_SHIFT,
            "win" | "super" | "meta" => mods |= LAUNCHER_MOD_WIN,
            _ => {
                if key.is_some() {
                    return None;
                }
                key = Some(part);
            }
        }
    }
    let (vk, shifted) = key_vk(key?.trim().to_lowercase().as_str())?;
    if shifted {
        mods |= LAUNCHER_MOD_SHIFT;
    }
    if mods == 0 && !launcher_combo_is_f_key(vk) {
        return None;
    }
    Some(launcher_combo_pack(mods, vk))
}

fn key_vk(key: &str) -> Option<(u32, bool)> {
    if key.len() == 1 {
        let c = key.chars().next()?;
        if c.is_ascii_alphabetic() {
            return Some((c.to_ascii_uppercase() as u32, false));
        }
        if c.is_ascii_digit() {
            return Some((0x30 + (c as u32 - '0' as u32), false));
        }
        return glyph_vk(c);
    }
    if let Some(num) = key.strip_prefix('f') {
        if let Ok(n) = num.parse::<u32>()
            && (1..=24).contains(&n)
        {
            return Some((VK_F1 + n - 1, false));
        }
    }
    match key {
        "space" => Some((VK_SPACE, false)),
        "tab" => Some((VK_TAB, false)),
        "backspace" => Some((VK_BACK, false)),
        "enter" => Some((VK_RETURN, false)),
        "pageup" => Some((VK_PAGE_UP, false)),
        "pagedown" => Some((VK_PAGE_DOWN, false)),
        "home" => Some((VK_HOME, false)),
        "end" => Some((VK_END, false)),
        "left" => Some((VK_LEFT, false)),
        "up" => Some((VK_UP, false)),
        "right" => Some((VK_RIGHT, false)),
        "down" => Some((VK_DOWN, false)),
        "insert" => Some((VK_INSERT, false)),
        "delete" => Some((VK_DELETE, false)),
        "semicolon" => Some((VK_SEMICOLON, false)),
        "equal" => Some((VK_EQUAL, false)),
        "comma" => Some((VK_COMMA, false)),
        "minus" => Some((VK_MINUS, false)),
        "period" => Some((VK_PERIOD, false)),
        "slash" => Some((VK_SLASH, false)),
        "backquote" => Some((VK_BACKQUOTE, false)),
        "bracketleft" => Some((VK_BRACKET_LEFT, false)),
        "backslash" => Some((VK_BACKSLASH, false)),
        "bracketright" => Some((VK_BRACKET_RIGHT, false)),
        "quote" => Some((VK_QUOTE, false)),
        _ => None,
    }
}

fn glyph_vk(c: char) -> Option<(u32, bool)> {
    match c {
        '-' => Some((VK_MINUS, false)),
        '=' => Some((VK_EQUAL, false)),
        '[' => Some((VK_BRACKET_LEFT, false)),
        ']' => Some((VK_BRACKET_RIGHT, false)),
        '\\' => Some((VK_BACKSLASH, false)),
        ';' => Some((VK_SEMICOLON, false)),
        '\'' => Some((VK_QUOTE, false)),
        ',' => Some((VK_COMMA, false)),
        '.' => Some((VK_PERIOD, false)),
        '/' => Some((VK_SLASH, false)),
        '`' => Some((VK_BACKQUOTE, false)),
        '!' => Some((0x31, true)),
        '@' => Some((0x32, true)),
        '#' => Some((0x33, true)),
        '$' => Some((0x34, true)),
        '%' => Some((0x35, true)),
        '^' => Some((0x36, true)),
        '&' => Some((0x37, true)),
        '*' => Some((0x38, true)),
        '(' => Some((0x39, true)),
        ')' => Some((0x30, true)),
        '_' => Some((VK_MINUS, true)),
        '+' => Some((VK_EQUAL, true)),
        '{' => Some((VK_BRACKET_LEFT, true)),
        '}' => Some((VK_BRACKET_RIGHT, true)),
        '|' => Some((VK_BACKSLASH, true)),
        ':' => Some((VK_SEMICOLON, true)),
        '"' => Some((VK_QUOTE, true)),
        '~' => Some((VK_BACKQUOTE, true)),
        '<' => Some((VK_COMMA, true)),
        '>' => Some((VK_PERIOD, true)),
        '?' => Some((VK_SLASH, true)),
        _ => None,
    }
}

fn vk_label(vk: u32) -> Option<&'static str> {
    match vk {
        VK_SPACE => Some("Space"),
        VK_TAB => Some("Tab"),
        VK_BACK => Some("Backspace"),
        VK_RETURN => Some("Enter"),
        VK_PAGE_UP => Some("PageUp"),
        VK_PAGE_DOWN => Some("PageDown"),
        VK_HOME => Some("Home"),
        VK_END => Some("End"),
        VK_LEFT => Some("Left"),
        VK_UP => Some("Up"),
        VK_RIGHT => Some("Right"),
        VK_DOWN => Some("Down"),
        VK_INSERT => Some("Insert"),
        VK_DELETE => Some("Delete"),
        VK_SEMICOLON => Some("Semicolon"),
        VK_EQUAL => Some("Equal"),
        VK_COMMA => Some("Comma"),
        VK_MINUS => Some("Minus"),
        VK_PERIOD => Some("Period"),
        VK_SLASH => Some("Slash"),
        VK_BACKQUOTE => Some("Backquote"),
        VK_BRACKET_LEFT => Some("BracketLeft"),
        VK_BACKSLASH => Some("Backslash"),
        VK_BRACKET_RIGHT => Some("BracketRight"),
        VK_QUOTE => Some("Quote"),
        0x30..=0x39 => {
            static DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
            Some(DIGITS[(vk - 0x30) as usize])
        }
        _ => None,
    }
    .or_else(|| {
        if (0x41..=0x5a).contains(&vk) {
            static LETTERS: [&str; 26] = [
                "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P",
                "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
            ];
            Some(LETTERS[(vk - 0x41) as usize])
        } else {
            None
        }
    })
    .or_else(|| {
        if launcher_combo_is_f_key(vk) {
            static F: [&str; 24] = [
                "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13",
                "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
            ];
            Some(F[(vk - VK_F1) as usize])
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(text: &str, name: &str, args: bool) -> LauncherCandidate {
        LauncherCandidate {
            trigger_text: text.to_string(),
            name: name.to_string(),
            args_mode: args,
            replacement: String::new(),
            is_rule: false,
        }
    }

    fn texts(out: &[LauncherMatch]) -> Vec<String> {
        out.iter().map(|m| m.trigger_text.clone()).collect()
    }

    #[test]
    fn subsequence_without_match_is_filtered() {
        let c = [cand("hello world", "", false)];
        assert!(scan(&c, "hwz", 9).is_empty());
        let out = scan(&c, "helo", 9);
        assert_eq!(texts(&out), vec!["hello world"]);
    }

    #[test]
    fn exact_match_beats_subsequence() {
        let c = [cand("hello", "", false), cand("help low", "", false)];
        let out = scan(&c, "hello", 9);
        assert_eq!(texts(&out), vec!["hello", "help low"]);
        assert!(out[0].score > out[1].score);
    }

    #[test]
    fn case_insensitive_subsequence_with_boundary_bonus() {
        let c = [cand("Note Today", "", false), cand("anxtonetoday", "", false)];
        let out = scan(&c, "notod", 9);
        assert_eq!(texts(&out), vec!["Note Today", "anxtonetoday"]);
    }

    #[test]
    fn name_match_ranks_below_trigger_text_match() {
        let c = [cand("today", "", false), cand("tdy", "today-short", false)];
        let out = scan(&c, "today", 9);
        assert_eq!(texts(&out), vec!["today", "tdy"]);
        assert!(out[0].score > out[1].score);
        let out = scan(&c, "today-short", 9);
        assert_eq!(texts(&out), vec!["tdy"]);
    }

    #[test]
    fn empty_query_returns_entries_in_order() {
        let c = [
            cand("zulu", "", false),
            cand("alpha", "", false),
            cand("mike", "", false),
        ];
        let out = scan(&c, "   ", 9);
        assert_eq!(texts(&out), vec!["zulu", "alpha", "mike"]);
        assert!(out.iter().all(|m| m.score == 0));
    }

    #[test]
    fn results_are_capped() {
        let c: Vec<LauncherCandidate> = (0..40).map(|i| cand(&format!("t{i:02}"), "", false)).collect();
        let out = scan(&c, "t", 99);
        assert_eq!(out.len(), 9);
        assert_eq!(out[0].trigger_text, "t00");
    }

    #[test]
    fn prefix_rank_first_on_tie() {
        let c = [cand("expand", "", false), cand("ex", "", false)];
        let out = scan(&c, "ex", 9);
        assert_eq!(texts(&out), vec!["ex", "expand"]);
    }

    #[test]
    fn scan_passes_name_and_kind_through() {
        let mut rule = cand("i.fix", "fix domain", false);
        rule.is_rule = true;
        let out = scan(&[cand("alpha", "", false), rule], "i.fix", 9);
        assert_eq!(out.len(), 1);
        assert!(out[0].is_rule);
        assert_eq!(out[0].name, "fix domain");
    }

    #[test]
    fn modified_key_and_bare_f_key_are_accepted() {
        let combo = launcher_combo_from_keystroke(true, false, true, false, "j").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, 0x4a));
        let combo = launcher_combo_from_keystroke(false, true, false, false, "f5").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_ALT, 0x74));
        let combo = launcher_combo_from_keystroke(false, false, false, false, "f1").unwrap();
        assert_eq!(combo, launcher_combo_pack(0, 0x70));
        let combo = launcher_combo_from_keystroke(true, false, false, true, "enter").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_WIN, 0x0d));
        let combo = launcher_combo_from_keystroke(true, false, false, false, "j").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_CTRL, 0x4a));
    }

    #[test]
    fn bare_plain_keys_are_rejected() {
        assert!(launcher_combo_from_keystroke(false, false, false, false, "j").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "space").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "enter").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "tab").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "5").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "-").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "escape").is_none());
        assert!(launcher_combo_from_keystroke(true, false, false, false, "escape").is_none());
        assert!(launcher_combo_from_keystroke(false, false, false, false, "").is_none());
        assert!(launcher_combo_from_keystroke(true, false, false, false, "capslock").is_none());
    }

    #[test]
    fn shifted_glyphs_fold_shift_back_in() {
        let combo = launcher_combo_from_keystroke(true, false, false, false, "!").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, 0x31));
        let combo = launcher_combo_from_keystroke(false, false, false, false, "?").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_SHIFT, VK_SLASH));
        let combo = launcher_combo_from_keystroke(true, false, true, false, "_").unwrap();
        assert_eq!(combo, launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, VK_MINUS));
    }

    #[test]
    fn combo_labels_render_canonical_text() {
        assert_eq!(
            launcher_combo_label(launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, 0x20)),
            "Ctrl+Shift+Space"
        );
        assert_eq!(launcher_combo_label(launcher_combo_pack(0, 0x70)), "F1");
        assert_eq!(
            launcher_combo_label(launcher_combo_pack(LAUNCHER_MOD_WIN, 'J' as u32)),
            "Win+J"
        );
        assert_eq!(
            launcher_combo_label(launcher_combo_pack(LAUNCHER_MOD_ALT | LAUNCHER_MOD_SHIFT, VK_SLASH)),
            "Alt+Shift+Slash"
        );
        assert_eq!(launcher_combo_label(0), "");
    }

    #[test]
    fn combo_parse_round_trips_labels() {
        let packed = launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, 0x20);
        assert_eq!(launcher_combo_parse("Ctrl+Shift+Space"), Some(packed));
        assert_eq!(launcher_combo_parse("ctrl+shift+space"), Some(packed));
        let packed = launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, 'K' as u32);
        assert_eq!(launcher_combo_parse("Ctrl+Shift+K"), Some(packed));
        let packed = launcher_combo_pack(0, 0x74);
        assert_eq!(launcher_combo_parse("F5"), Some(packed));
        assert_eq!(launcher_combo_parse("j"), None);
        assert_eq!(launcher_combo_parse(""), None);
        assert_eq!(launcher_combo_parse("Ctrl+Shift"), None);
        assert_eq!(launcher_combo_parse("Nope+J"), None);
        let packed = launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT, VK_EQUAL);
        assert_eq!(launcher_combo_label(packed), "Ctrl+Shift+Equal");
        assert_eq!(launcher_combo_parse("Ctrl+Shift+Equal"), Some(packed));
    }

    #[test]
    fn combo_tokens_split_for_chips() {
        let packed =
            launcher_combo_pack(LAUNCHER_MOD_CTRL | LAUNCHER_MOD_SHIFT | LAUNCHER_MOD_WIN, 0x20);
        assert_eq!(
            launcher_combo_tokens(packed),
            vec!["Ctrl", "Shift", "Win", "Space"]
        );
        let packed = launcher_combo_pack(LAUNCHER_MOD_WIN, 0x7e);
        assert_eq!(launcher_combo_tokens(packed), vec!["Win", "F15"]);
    }
}
