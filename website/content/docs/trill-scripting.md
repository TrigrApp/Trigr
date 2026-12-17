---
title: Trill Scripting
description: The Trill expression language inside {{...}}: syntax, types, operators, and control flow.
---

## What is Trill?

Trill is Trigr's built-in expression-oriented scripting language. Everything in Trill is an expression, so every construct produces a value. Use it inside trigger replacements with `{{expression}}` syntax, in [global variable](/docs/global-variables) scripts, and in the [Script Runner](/docs/runner).

```text
{{upper("hello")}}
{{if 5 > 3 then "yes" else "no"}}
```

A script is a single expression. There are no statements: a `let` returns the value of its body, an `if` returns the value of the branch it takes, and a line break inside a script is a parse error, so keep the whole expression on one line.

## Literals

```trill
42          // integer
-3.14       // floating-point
"hello"     // string
'a'         // character literal, treated as a one-character string
true        // boolean
false
nil         // null value
```

Strings support escape sequences: `\n` (newline), `\t` (tab), `\"` (double quote), `\\` (backslash).

## Comments

```trill
// line comment

/* block comment
   spanning multiple lines */
```

## Variables

`let` binds a name to a value within the rest of the script:

```trill
let name = upper("juliette")
"Dear " + name
```

The semicolon after the value is optional (`let x = 5; x + 3` is the same as `let x = 5 x + 3`). Assignment (`=`) on a variable creates a new `let` binding with the variable as the body, so it shadows rather than mutates:

```trill
let x = 5
x = x + 1    // same as: let x = x + 1; x
```

A `let` removes its name once the body ends, so the binding is only visible in what follows it.

## Data Types

| Type | Examples | Notes |
|------|----------|-------|
| `Num` | `42`, `3.14`, `-1` | All floating-point internally |
| `Str` | `"hello"`, `"42"` | Double-quoted with escapes |
| `Bool` | `true`, `false` | |
| `Nil` | `nil` | Absence of a value; prints as empty text |
| `List` | `[1, 2, 3]` | Heterogeneous, zero-indexed {:info negative indices count from the end:} |
| `Map` | `{name: "Sal", age: 20}` | Key-value objects, string keys |
| `Fn` | `x => x * 2` | For `map` and `filter` |

Numbers print as integers when they are whole and under 10^15, so `10 / 2` shows as `5`. A List prints by joining its elements with a comma and a space, and a Map prints as `[map]`.

### Truthiness

| Value | Truthy? |
|-------|---------|
| `Bool(true)` | Yes |
| `Bool(false)` | No |
| `Num` (non-zero) | Yes |
| `Num(0)` | No |
| `Str` (non-empty) | Yes |
| `Str("")` | No |
| `Nil` | No |
| `List`, `Map`, `Fn` | always Yes |

### Type Mixing

- `+` adds two numbers and joins strings: `"Count: " + 42` becomes `"Count: 42"`
- Any number in string context prints with its integer or decimal form
- `nil` becomes `""` when it hits text
- Comparisons on mixed types fall back to comparing the printed strings

## Operators

### Arithmetic

```trill
1 + 2       // 3
10 - 4      // 6
3 * 4       // 12
10 / 3      // 3.333...
10 % 3      // 1
```

Division by zero is an error, not `nil`.

### Comparison and Logic

```trill
1 == 1      // true
2 != 1      // true
3 > 1       // true
3 <= 4      // true
true and false   // false
true or false    // true
not true         // false
```

`!=` exists; a lone `!` does not. Use `not`.

### Operator Precedence

From tightest to loosest:

| Level | Operators |
|-------|-----------|
| 1 | `-` `not` (prefix) |
| 2 | `*` `/` `%` |
| 3 | `+` `-` |
| 4 | `<` `>` `<=` `>=` |
| 5 | `==` `!=` |
| 6 | `and` |
| 7 | `or` |
| 8 | `=` (assignment) |
| 9 | `match ... { ... }` |
| 10 | `if ... then ... else ...` |
| 11 | `\|` (pipe) |

When in doubt, use parentheses. They override precedence:

```trill
5 + 3 * 2       // 11  (multiply first)
(5 + 3) * 2     // 16  (parens force addition first)
```

## If Expressions

`if` always produces a value:

```trill
if 5 > 3 then "yes" else "no"
```

There are no braces around branches; `then` and `else` carry them, and a chain is written `else if`. Without `else`, a false condition returns `nil`:

```trill
let hour = to_num(now("%H"))
if hour < 12 then "Morning" else if hour < 18 then "Afternoon" else "Evening"
```

## Match Expressions

Match a value against literal patterns. Patterns must be numbers, strings, booleans, or `nil`; the `_` wildcard is the fallback:

```trill
match upper("bug") { "BUG" => "red", "TODO" => "yellow", _ => "gray" }
```

Without a `_` arm, no match returns `nil`.

## Lists and Objects

Lists are zero-indexed, and negative indices wrap from the end:

```trill
let nums = [10, 20, 30]
nums[0]         // 10
nums[-1]        // 30 (last)
```

Objects hold `key: value` pairs. Dot access reads a field, and bracket indexing works on objects, lists, and strings:

```trill
let user = { name: "Sal", age: 20 }
user.name            // "Sal"
user["name"]         // "Sal"
"hello"[0]           // "h"
```

Reading a key that does not exist is an error that propagates like any other: `user.nickname` fails the script, and in a replacement the `{{...}}` text stays as typed.

## Pipe Operator

The pipe `|` threads a value into the next function call as its first argument:

```trill
"  hello  " | trim | upper
// "HELLO"
```

That is the same as `upper(trim("  hello  "))`. Pipes work with calls, bare built-in names, and lambdas in call position; they do not pipe into `fn` values on their own.

## Function Calls

Call built-ins with standard syntax:

```trill
upper("hello")                      // "HELLO"
len("hello")                        // 5
replace("hi there", "hi", "hello") // "hello there"
```

See the [function reference](/docs/trill-functions) for the complete list of all 47 built-in functions.

## Lambdas

A lambda is a value with a body and parameters, written three ways:

```trill
x => x * 2
(a, b) => a + b
fn a -> a * 2
```

`map` and `filter` take lambdas (or a built-in name as a string) and call them per element. Calling a lambda like `f(3)` after binding it is not supported yet: stored function values cannot be invoked, only passed to `map` and `filter`.

## Template Variables

In trigger replacements, these built-in variables are always available: `{{date}}`, `{{time}}`, `{{datetime}}`, `{{year}}`, `{{month}}`, `{{day}}`, `{{hour}}`, `{{minute}}`, `{{second}}`, `{{weekday}}`, `{{shortdate}}`.

## Trigger Arguments

With argument mode enabled, typed arguments are available as a list:

```trill
if len(args) > 0 then join(args, " ") else "no args"
```

Individual args are also available as `_arg_0`, `_arg_1`, and so on, and `_args_len` holds the count.

## Limitations

- A script is one expression: line breaks inside it are a parse error
- `for` and `return` are reserved keywords, but the constructs behind them are not implemented, so using them is a parse error
- Stored function values cannot be called directly; give them to `map` and `filter`
- `match` patterns must be literals

## Next Steps

- Browse the [function reference](/docs/trill-functions) for all available built-in functions
- Try expressions safely in the [Script Runner](/docs/runner)
- Learn about [Global Variables](/docs/global-variables) to reuse expressions across triggers
