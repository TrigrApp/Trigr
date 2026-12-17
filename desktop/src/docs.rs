pub struct DocCard {
    pub label: &'static str,
    pub tip: &'static str,
    pub code: &'static str,
}

pub struct DocSection {
    pub title: &'static str,
    pub content: &'static str,
    pub note: &'static str,
    pub cards: &'static [DocCard],
}

pub const DOC_SECTIONS: &[DocSection] = &[
    DocSection {
        title: "Variables",
        content: "Variables bind names to values using let. A let expression has three parts: the name, the value, and a body expression where the name is available. Everything in Trill is an expression, and let returns the value of its body.",
        note: "You do not need a semicolon after the value expression. Assignment (=) desugars to a let with the assigned name as the body.",
        cards: &[
            DocCard { label: "Basic binding", tip: "Bind a value, then use it in the body", code: "let name = \"Juliette\"\nlet age = 17\nname" },
            DocCard { label: "Let scope", tip: "The binding is only visible in the body", code: "let x = 5\nx + 3" },
            DocCard { label: "Assignment", tip: "Reassignment creates a new let binding", code: "let name = \"hello\"\nname = \"world\"\nname" },
        ],
    },
    DocSection {
        title: "Literals",
        content: "Literals are values written directly in source code. Numbers, strings, booleans, and nil cover the primitive types.",
        note: "Strings are double-quoted with escape sequences like \\n and \\\".",
        cards: &[
            DocCard { label: "Numbers", tip: "Integers and floating-point share the numeric type", code: "42\n3.14\n-7" },
            DocCard { label: "Strings", tip: "Double-quoted with escape sequences", code: "\"hello\"\n\"line 1\\nline 2\"" },
            DocCard { label: "Booleans", tip: "true and false, used in conditions", code: "true\nfalse" },
            DocCard { label: "Null", tip: "nil represents absence of a value", code: "nil" },
        ],
    },
    DocSection {
        title: "Operators",
        content: "Operators follow standard precedence: unary not and negation bind tightest, then */%, then +-, then comparisons, then equality, then and/or. The + operator performs both numeric addition and string concatenation depending on operand types.",
        note: "Parentheses override any precedence.",
        cards: &[
            DocCard { label: "Arithmetic", tip: "Standard math with correct precedence", code: "1 + 2 * 3\n10 / 2\n100 % 30" },
            DocCard { label: "Comparison", tip: "Returns true or false", code: "5 > 3\n10 == 10\n7 != 3" },
            DocCard { label: "String concat", tip: "+ joins strings or mixes with numbers", code: "\"Hello, \" + \"World!\"\n\"Age: \" + 30" },
            DocCard { label: "Logic", tip: "and, or, not with short-circuit", code: "true and false\nnot (5 > 10)\nfalse or true" },
        ],
    },
    DocSection {
        title: "If Expressions",
        content: "If is an expression, so it always produces a value. The condition goes before then, the true branch follows, and an optional else provides the false branch. Chain else if for multiple conditions.",
        note: "Every if must have a then branch. Without else, a false condition evaluates to nil. There are no curly braces; newlines separate branches.",
        cards: &[
            DocCard { label: "Basic if", tip: "Returns the then or else value", code: "if 5 > 3 then \"yes\" else \"no\"" },
            DocCard { label: "Chained", tip: "else if chains multiple conditions", code: "let score = 85\nif score > 90 then\n  \"A\"\nelse if score > 80 then\n  \"B\"\nelse\n  \"C\"" },
            DocCard { label: "No else", tip: "Without else, false returns nil", code: "let x = 5\nif x > 10 then \"big\"" },
        ],
    },
    DocSection {
        title: "Arrays",
        content: "Arrays are ordered, zero-indexed collections of values enclosed in square brackets. Elements can be of mixed types. Access elements by position using bracket notation.",
        note: "A negative index n accesses the element at length + n, so -1 gives the last element.",
        cards: &[
            DocCard { label: "Create", tip: "Comma-separated values in brackets", code: "[1, 2, 3]\n[\"a\", \"b\", \"c\"]" },
            DocCard { label: "Access by index", tip: "Zero-based position", code: "let nums = [10, 20, 30]\nnums[0]" },
            DocCard { label: "Negative index", tip: "-1 is last, -2 is second-to-last", code: "[1, 2, 3][-1]" },
        ],
    },
    DocSection {
        title: "Objects",
        content: "Objects are key-value maps with string keys and any-typed values. Create them with curly braces and key: value pairs separated by commas. Access fields via dot notation.",
        note: "Field names are identifiers (no quotes). Dot access returns nil for missing keys.",
        cards: &[
            DocCard { label: "Create", tip: "Comma-separated key: value pairs", code: "{\n  name: \"Sal\",\n  age: 20\n}" },
            DocCard { label: "Dot access", tip: "Read a field by name", code: "let user = { name: \"Sal\", age: 20 }\nuser.name" },
            DocCard { label: "Nested", tip: "Chain dots for nested data", code: "let data = { profile: { username: \"sal\" } }\ndata.profile.username" },
        ],
    },
    DocSection {
        title: "Function Calls",
        content: "Trill ships built-in functions for string processing, date/time formatting, math, and list operations. Call any function with the standard name(args) syntax.",
        note: "All built-in functions return values. Functions can be called in pipes using |, which passes the left value as the first argument.",
        cards: &[
            DocCard { label: "String ops", tip: "Transform and inspect text", code: "upper(\"hello\")\nlen(\"hello\")\nsplit(\"a,b,c\", \",\")" },
            DocCard { label: "Date/time", tip: "Format dates with strftime", code: "now(\"%Y-%m-%d\")\ntoday(\"%B %d, %Y\")" },
            DocCard { label: "Math", tip: "Rounding, random, and more", code: "round(3.7)\nrand(1, 100)" },
            DocCard { label: "List ops", tip: "Transform collections", code: "sort([3, 1, 2])\nfirst([10, 20, 30])" },
        ],
    },
    DocSection {
        title: "Lambdas",
        content: "Lambdas are anonymous function values created with the => arrow syntax. A single parameter is written without parentheses (x => ...). Multiple parameters require parentheses around the parameter list: (a, b) => ....",
        note: "Use lambdas as arguments to map, filter, and other higher-order functions.",
        cards: &[
            DocCard { label: "Single param", tip: "Write param then => and body", code: "x => x * 2" },
            DocCard { label: "Multiple params", tip: "Wrap params in parentheses", code: "(a, b) => a + b" },
            DocCard { label: "With pipes", tip: "Lambdas power data pipelines", code: "[1, 2, 3] | map(x => x * 2)" },
        ],
    },
    DocSection {
        title: "Pipes",
        content: "The | operator passes the value on its left as the first argument to the expression on its right, so you can chain transforms left to right.",
        note: "Pipes work with any function call or lambda.",
        cards: &[
            DocCard { label: "Data pipeline", tip: "Chain transforms left to right", code: "[1, 2, 3] | filter(x => x > 1) | map(x => x * 10) | join_list(\", \")" },
            DocCard { label: "String pipeline", tip: "Split, transform, rejoin", code: "\"a,b,c\"\n| split(\",\")\n| join_list(\" - \")" },
        ],
    },
    DocSection {
        title: "Pattern Matching",
        content: "match compares a value against a series of patterns. Each arm is pattern => value, separated by commas. The _ arm matches anything and acts as the fallback.",
        note: "There must be a fallback arm (_) for cases no literal covers.",
        cards: &[
            DocCard { label: "String match", tip: "Match string literals", code: "let status = \"success\"\nmatch status {\n  \"success\" => \"green\",\n  \"warning\" => \"yellow\",\n  _ => \"gray\"\n}" },
            DocCard { label: "Number match", tip: "Match numeric literals", code: "match 2 {\n  1 => \"one\",\n  2 => \"two\",\n  _ => \"many\"\n}" },
        ],
    },
    DocSection {
        title: "Rules",
        content: "Rules are find and replace sets that rewrite text you already typed. Type your text, type the rule trigger, then press the ender: trigr deletes the scoped region and retypes it with every pair applied. Rules with the fire-without-ender switch on fire the moment the trigger completes, so the ender press is not needed; turn the switch off to require it. Nothing happens until one of those two moments, no matter where the trigger sits. Pairs run top to bottom, and a pair with an empty replacement deletes its find text everywhere. Nothing happens when no find text matches. Long rewrites are applied by selecting the real text in the target app and pasting the rewrite from the clipboard, so no Enter keystrokes are ever sent by trigr during a rule and your chat draft stays a draft; the clipboard contents are restored right after the paste. Pasted text counts as typed too: pressing Ctrl or Command+V drops whatever text is on the clipboard straight into the same typed buffer, line breaks and all, so a rule can rewrite a pasted link the same way it rewrites typed text. This assumes the caret sits at the end of what you typed, which is the usual chat or note flow; pasting mid-line leaves the pasted text before the caret, so only the text after it joins the rule's scope.",
        note: "Scopes: this line goes back to the last newline, the whole paragraph to the last blank line, the last N typed characters to a fixed count, and all typed text takes everything since the last rewrite. The scope never cuts into the trigger itself, since the trigger is always deleted too. Pick a trigger that no trigger uses, because a matching trigger expands first. Copying an image or a file puts non-text data on the clipboard, and pastes like that leave your typed buffer untouched.",
        cards: &[
            DocCard {
                label: "Fix a domain",
                tip: "Swap every x.com for fixup.com in the line, fired by the ender press",
                code: "name: Fix domain\ntrigger: .frx\nscope: line\npairs:\nx.com -> fixup.com\n\ntyped:\nI read x.com daily .frx\n\nresult:\nI read fixup.com daily",
            },
        ],
    },
    DocSection {
        title: "Tab Stops",
        content: "A plain replacement can hold $1 style stop tokens. Each token marks a gap you fill by hand: trigr types the text up to the first token, you type whatever belongs there, then Tab brings in the next part. The tokens never land in the output.",
        note: "Tab types the remaining parts one at a time. Esc or Enter clears the leftover parts without typing them. Starting a new expansion or firing a rule also clears them.",
        cards: &[
            DocCard {
                label: "Fill in a template",
                tip: "Tab types each part in order",
                code: "trigger: hi\nreplacement: Hello $1, welcome to $2\n\ntyped:\nhi\nHello (you type Sam) Tab\n, welcome to (you type ACME)\n\nresult:\nHello Sam, welcome to ACME",
            },
            DocCard {
                label: "Skip the rest",
                tip: "Esc or Enter clears what is left",
                code: "trigger: meet\nreplacement: Meeting moved to $1. Reply if $2\n\ntype meet, the new time, Tab\npress Esc and the leftover part stays untyped",
            },
        ],
    },
];

pub const QUICK_EXAMPLES: &[(&str, &str)] = &[
    ("Hello", "upper(\"hello world\")"),
    ("Date", "today(\"%B %d, %Y\")"),
    ("Random", "rand(1, 100)"),
    ("If", "let x = 15\nif x > 10 then \"big\" else \"small\""),
    ("Pipe", "[1, 2, 3, 4, 5]\n| filter(x => x > 2)\n| map(x => x * 10)\n| join_list(\", \")"),
    ("Match", "let n = 2\nmatch n {\n  1 => \"one\",\n  2 => \"two\",\n  _ => \"many\"\n}"),
    ("Object", "let user = { name: \"Alice\", age: 30 }\nuser.name"),
    ("Args", "if len(args) > 0 then args[0] else \"no args\""),
];

pub const CODE_TEXT: u32 = 0xe6e6eb;
pub const CODE_COMMENT: u32 = 0x6e6e78;
pub const CODE_STRING: u32 = 0x7ee787;
pub const CODE_NUMBER: u32 = 0x79c0ff;
pub const CODE_KEYWORD: u32 = 0xa78bfa;
pub const CODE_PUNCT: u32 = 0x9a9aa5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeSpan {
    pub start: usize,
    pub len: usize,
    pub color: u32,
}

impl CodeSpan {
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.start + self.len
    }
}

pub const TRILL_KEYWORDS: &[&str] = &[
    "if", "else", "then", "for", "in", "let", "return", "fn", "match", "true", "false", "nil",
    "and", "or", "not",
];

pub const TRILL_BUILTINS: &[&str] = &[
    "upper", "lower", "trim", "trim_start", "trim_end", "len", "length", "repeat", "replace",
    "slice", "split", "contains", "starts_with", "ends_with", "substr", "reverse", "pad_start",
    "pad_end", "concat", "title", "join",
    "to_num", "number", "to_str", "string", "floor", "ceil", "ceiling", "round", "abs", "min",
    "max", "clamp", "rand", "random",
    "list", "choice", "first", "last", "map", "filter", "sort", "join_list",
    "now", "today", "date_add", "date_format",
];

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

fn push_span(spans: &mut Vec<CodeSpan>, start: usize, len: usize, color: u32) {
    if len > 0 {
        spans.push(CodeSpan { start, len, color });
    }
}

pub fn trill_spans(line: &str) -> Vec<CodeSpan> {
    let b = line.as_bytes();
    let n = b.len();
    let mut spans: Vec<CodeSpan> = Vec::new();
    let mut i = 0;

    while i < n {
        let c = b[i];

        if c == b' ' || c == b'\t' || c == b'\r' {
            let s = i;
            while i < n && (b[i] == b' ' || b[i] == b'\t' || b[i] == b'\r') {
                i += 1;
            }
            push_span(&mut spans, s, i - s, CODE_TEXT);
            continue;
        }

        if c == b'/' && i + 2 <= n && (b[i + 1] == b'/' || b[i + 1] == b'*') {
            let s = i;
            let end = if b[i + 1] == b'/' {
                n
            } else {
                match b[i + 2..].windows(2).position(|w| w == b"*/") {
                    Some(p) => i + 2 + p + 2,
                    None => n,
                }
            };
            push_span(&mut spans, s, end - s, CODE_COMMENT);
            i = end;
            continue;
        }

        if c == b'"' || c == b'\'' {
            let s = i;
            let mut j = i + 1;
            while j < n {
                if b[j] == b'\\' {
                    j += 2;
                } else if b[j] == c {
                    j += 1;
                    break;
                } else {
                    j += 1;
                }
            }
            let end = j.min(n);
            push_span(&mut spans, s, end - s, CODE_STRING);
            i = end;
            continue;
        }

        let starts_number = if c.is_ascii_digit() {
            true
        } else if c == b'-' && i + 1 < n && b[i + 1].is_ascii_digit() {
            i == 0 || !is_word_byte(b[i - 1])
        } else {
            false
        };
        if starts_number {
            let s = i;
            if c == b'-' {
                i += 1;
            }
            let mut has_dot = false;
            while i < n {
                if b[i].is_ascii_digit() {
                    i += 1;
                } else if b[i] == b'.' && !has_dot && i + 1 < n && b[i + 1].is_ascii_digit() {
                    has_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            push_span(&mut spans, s, i - s, CODE_NUMBER);
            continue;
        }

        if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 {
            let s = i;
            while i < n && is_word_byte(b[i]) {
                i += 1;
            }
            let word = &line[s..i];
            let color = if TRILL_KEYWORDS.contains(&word) || TRILL_BUILTINS.contains(&word) {
                CODE_KEYWORD
            } else {
                CODE_TEXT
            };
            push_span(&mut spans, s, i - s, color);
            continue;
        }

        push_span(&mut spans, i, 1, CODE_PUNCT);
        i += 1;
    }

    let mut merged: Vec<CodeSpan> = Vec::with_capacity(spans.len());
    for s in spans {
        match merged.last_mut() {
            Some(prev) if prev.color == s.color && prev.start + prev.len == s.start => {
                prev.len += s.len;
            }
            _ => merged.push(s),
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spans_of(line: &str) -> Vec<(usize, usize, u32)> {
        trill_spans(line)
            .into_iter()
            .map(|s| (s.start, s.start + s.len, s.color))
            .collect()
    }

    #[test]
    fn keywords_and_builtins_are_violet_plain_idents_default() {
        let spans = trill_spans("let name = upper(name)");
        let words: Vec<(&str, u32)> = spans
            .iter()
            .map(|s| (line_word("let name = upper(name)", s), s.color))
            .collect();
        assert!(words.contains(&("let", CODE_KEYWORD)));
        assert!(words.contains(&("upper", CODE_KEYWORD)));
        assert!(words.contains(&("name", CODE_TEXT)));
        for w in [
            "if", "else", "then", "for", "in", "let", "return", "fn", "match", "true", "false",
            "nil", "and", "or", "not",
        ] {
            assert_eq!(trill_spans(w)[0].color, CODE_KEYWORD, "keyword {w}");
        }
        for w in [
            "upper", "lower", "trim", "join", "map", "filter", "join_list", "date_format", "now",
            "today", "rand", "floor", "first", "sort", "split",
        ] {
            assert_eq!(trill_spans(w)[0].color, CODE_KEYWORD, "builtin {w}");
        }
    }

    fn line_word<'a>(line: &'a str, s: &CodeSpan) -> &'a str {
        &line[s.start..s.start + s.len]
    }

    #[test]
    fn strings_chars_numbers_get_their_colors() {
        assert_eq!(spans_of("\"a\\\"b\""), vec![(0, 6, CODE_STRING)]);
        assert_eq!(spans_of("'a'"), vec![(0, 3, CODE_STRING)]);
        assert_eq!(spans_of("42 3.14 -7")[0], (0, 2, CODE_NUMBER));
        assert_eq!(
            spans_of("[-1]"),
            vec![(0, 1, CODE_PUNCT), (1, 3, CODE_NUMBER), (3, 4, CODE_PUNCT)]
        );
        assert!(spans_of("10-20").contains(&(2, 3, CODE_PUNCT)));
        assert!(spans_of("10-20").contains(&(0, 2, CODE_NUMBER)));
        assert!(spans_of("10-20").contains(&(3, 5, CODE_NUMBER)));
        assert_eq!(
            spans_of("1.2.3"),
            vec![(0, 3, CODE_NUMBER), (3, 4, CODE_PUNCT), (4, 5, CODE_NUMBER)]
        );
    }

    #[test]
    fn comments_cover_to_eol_and_stop_at_close_marker() {
        assert_eq!(spans_of("// note"), vec![(0, 7, CODE_COMMENT)]);
        let spans = spans_of("let x = 5 // tail");
        assert_eq!(spans.last().copied(), Some((10, 17, CODE_COMMENT)));
        let spans = spans_of("/* mid */ upper(x)");
        assert_eq!(spans[0], (0, 9, CODE_COMMENT));
        assert!(spans_of("let y = /* c */ 5").iter().any(|s| s.2 == CODE_COMMENT));
    }

    #[test]
    fn punctuation_braces_pipes_arrows_are_muted() {
        for line in ["{{", "|", "=>", "()", "[]", ">="] {
            assert!(
                trill_spans(line).iter().all(|s| s.color == CODE_PUNCT),
                "line should be all punctuation: {line}"
            );
        }
        assert_eq!(trill_spans("{{")[0].len, 2);
        assert_eq!(trill_spans("=>")[0].len, 2);
    }

    #[test]
    fn spans_cover_whole_line_sorted_and_char_aligned() {
        for line in [
            "",
            "   ",
            "let score = 85",
            "match status {",
            "  \"warning\" => \"yellow\",",
            "\"héllo\" | upper(x)",
            "[1, 2, 3] | map(x => x * 2)",
            "if len(args) > 0 then args[0] else \"no args\"",
            "now(\"%Y-%m-%d\") /* trailing",
        ] {
            let covered = line.len();
            let mut cursor = 0;
            for s in trill_spans(line) {
                assert!(s.len > 0, "empty span in '{line}'");
                assert_eq!(s.start, cursor, "gap or overlap in '{line}'");
                assert!(line.is_char_boundary(s.start) && line.is_char_boundary(s.range().end));
                cursor = s.range().end;
            }
            assert_eq!(cursor, covered, "line not fully covered: '{line}'");
        }
    }

    #[test]
    fn doc_snippet_pipeline_scans_without_panics_on_all_doc_data() {
        for section in DOC_SECTIONS {
            for card in section.cards {
                for line in card.code.split('\n') {
                    trill_spans(line);
                }
            }
        }
        for (_, code) in QUICK_EXAMPLES {
            for line in code.split('\n') {
                trill_spans(line);
            }
        }
    }
}
