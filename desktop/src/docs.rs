//! Trill scripting language reference data — condensed from the legacy
//! `ScriptLangView.tsx` DOC_SECTIONS (same ten sections, same example code).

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
        content: "Variables bind names to values using let. A let expression has three parts: the name, the value, and a body expression where the name is available. Everything in Trill is an expression — let returns the value of its body.",
        note: "There's no semicolon needed after the value expression. Assignment (=) desugars to a let with the assigned name as the body.",
        cards: &[
            DocCard { label: "Basic binding", tip: "Bind a value, then use it in the body", code: "let name = \"Juliette\"\nlet age = 17\nname" },
            DocCard { label: "Let scope", tip: "The binding is only visible in the body", code: "let x = 5\nx + 3" },
            DocCard { label: "Assignment", tip: "Reassignment creates a new let binding", code: "let name = \"hello\"\nname = \"world\"\nname" },
        ],
    },
    DocSection {
        title: "Literals",
        content: "Literals are the atomic building blocks of Trill expressions — values written directly in source code. Numbers, strings, booleans, and nil cover the primitive types.",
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
        content: "If is an expression — it always produces a value. The condition goes before then, the true branch follows, and an optional else provides the false branch. Chain else if for multiple conditions.",
        note: "Every if must have a then branch. Without else, a false condition evaluates to nil. There are no curly braces — newlines separate branches.",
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
        content: "Trill provides a rich standard library of built-in functions for string processing, date/time formatting, math, and list operations. Call any function with the standard name(args) syntax.",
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
        content: "The | operator passes the value on its left as the first argument to the expression on its right, letting you chain transforms left to right like a data pipeline.",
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
