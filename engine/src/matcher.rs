//! Reverse-trie trigger matcher.
//!
//! The 0.1.x engine scanned every enabled trigger on every keystroke
//! (`ends_with` over a freshly cloned `Vec<Trigger>`) — O(N * L) per key with
//! a heap allocation per key. We instead key triggers in a trie over their
//! *reversed* text and walk backwards from the newest typed char, so a
//! keystroke costs O(longest matched suffix) with zero allocation, and the
//! trie is only rebuilt when the trigger set actually changes.

use std::collections::HashMap;

#[derive(Debug, Default)]
struct Node {
    children: HashMap<char, usize>,
    /// Lowest trigger index whose reversed text terminates at this node, if any.
    /// (Parity with 0.1.x: when two triggers have the same text, the earlier
    /// one in the enabled list wins.)
    hit: Option<u32>,
}

#[derive(Debug, Default)]
pub struct Matcher {
    nodes: Vec<Node>,
}

/// One entry per trigger that participates in plain (non-args) matching.
/// `id` indexes into the caller's snapshot; kept opaque here so the matcher
/// never touches trigger internals.
pub type TriggerIdx = u32;

impl Matcher {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node::default()],
        }
    }

    /// Rebuild the whole trie from a trigger snapshot. Cost is O(total chars
    /// of all trigger texts) and only runs when the set changes.
    pub fn build(texts: impl IntoIterator<Item = (TriggerIdx, String)>) -> Self {
        let mut m = Matcher::new();
        for (idx, text) in texts {
            m.insert(idx, &text);
        }
        m
    }

    fn insert(&mut self, idx: TriggerIdx, text: &str) {
        if text.is_empty() {
            return;
        }
        let mut cur = 0usize;
        for c in text.chars().rev() {
            let next = match self.nodes[cur].children.get(&c) {
                Some(&n) => n,
                None => {
                    self.nodes.push(Node::default());
                    let fresh = self.nodes.len() - 1;
                    self.nodes[cur].children.insert(c, fresh);
                    fresh
                }
            };
            cur = next;
        }
        let node = &mut self.nodes[cur];
        node.hit = Some(node.hit.map_or(idx, |prev| prev.min(idx)));
    }

    /// Longest trigger whose text is a suffix of `buf`. Returns its index.
    /// Walk cost is bounded by the length of the match itself.
    pub fn find_suffix(&self, buf: &str) -> Option<TriggerIdx> {
        let mut cur = 0usize;
        let mut found = None;
        for (byte, _) in buf.char_indices().rev() {
            let c = buf[byte..].chars().next().unwrap();
            let Some(next) = self.nodes[cur].children.get(&c) else {
                break; // dead end — keep whatever match we already found
            };
            cur = *next;
            if let Some(hit) = self.nodes[cur].hit {
                // deeper = longer suffix; overwrite so the longest wins
                found = Some(hit);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(texts: &[&str]) -> Matcher {
        Matcher::build(
            texts
                .iter()
                .enumerate()
                .map(|(i, t)| (i as TriggerIdx, t.to_string())),
        )
    }

    #[test]
    fn basic_suffix_match() {
        let m = build(&[";email", ";sig"]);
        assert_eq!(m.find_suffix("hello;email"), Some(0));
        assert_eq!(m.find_suffix(";sig"), Some(1));
        assert_eq!(m.find_suffix(";emailx"), None);
    }

    #[test]
    fn triggers_with_common_prefix() {
        let m = build(&[";d", ";date"]);
        // both are suffixes; longest wins
        assert_eq!(m.find_suffix("x;date"), Some(1));
        assert_eq!(m.find_suffix("x;d"), Some(0));
    }

    #[test]
    fn tie_goes_to_lower_index() {
        let m = build(&["first", "first"]);
        assert_eq!(m.find_suffix("a first"), Some(0));
    }

    #[test]
    fn unicode_trigger_text() {
        let m = build(&[";émail", "→arrow"]);
        assert_eq!(m.find_suffix("é ;émail"), Some(0));
        assert_eq!(m.find_suffix("a →arrow"), Some(1));
    }

    #[test]
    fn interior_substring_is_not_a_match() {
        let m = build(&["email"]);
        // "email" only fires when the buffer ENDS with it
        assert_eq!(m.find_suffix("emailing"), None);
        assert!(m.find_suffix("email").is_some());
    }

    #[test]
    fn empty_trigger_never_matches() {
        let m = build(&[""]);
        assert_eq!(m.find_suffix(""), None);
        assert_eq!(m.find_suffix("anything"), None);
    }
}
