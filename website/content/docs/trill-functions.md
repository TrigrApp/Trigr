---
title: Function Reference
description: All 47 built-in Trill functions: string, number, list, date, and utility.
---

Every function listed here is verified against the current engine. Call a built-in by name, pipe a value into it with `|`, or hand a lambda to `map` and `filter`.

## String Functions

### `upper(text)` → string
Converts every character to uppercase.

```trill
upper("hello")    // "HELLO"
```

### `lower(text)` → string
Converts every character to lowercase.

```trill
lower("HELLO")    // "hello"
```

### `trim(text)` → string
Removes leading and trailing whitespace.

```trill
trim("  hello  ")    // "hello"
```

### `trim_start(text)` / `trim_end(text)` → string
Removes leading or trailing whitespace only.

```trill
trim_start("  hello  ")    // "hello  "
trim_end("  hello  ")      // "  hello"
```

### `len(value)` / `length(value)` → number
Character count of a string or element count of a list.

```trill
len("hello")      // 5
len([1, 2, 3])    // 3
```

### `repeat(text, count)` → string
Repeats a string `count` times.

```trill
repeat("ha", 3)    // "hahaha"
```

### `replace(text, from, to)` → string
Replaces every occurrence of `from` with `to`.

```trill
replace("hi there", "hi", "hello")    // "hello there"
```

### `slice(text, start, end)` → string
Characters from `start` up to but not including `end`, counted from the start {:info both indices must be in bounds, and start must not exceed end:}.

```trill
slice("hello", 1, 4)    // "ell"
```

### `substr(text, start, length)` → string
`length` characters starting at `start`.

```trill
substr("hello", 1, 3)    // "ell"
```

### `split(text, delimiter)` → list
Splits a string into a list of substrings.

```trill
split("a,b,c", ",")    // ["a", "b", "c"]
```

### `contains(text, substring)` → boolean
Checks whether `text` contains `substring`.

```trill
contains("hello world", "world")    // true
```

### `starts_with(text, prefix)` → boolean
Checks whether `text` starts with `prefix`.

```trill
starts_with("hello", "he")    // true
```

### `ends_with(text, suffix)` → boolean
Checks whether `text` ends with `suffix`.

```trill
ends_with("hello", "lo")    // true
```

### `reverse(value)` → string or list
Reverses the characters of a string or the elements of a list.

```trill
reverse("hello")           // "olleh"
reverse([1, 2, 3])         // [3, 2, 1]
```

### `pad_start(text, target_len, pad_char?)` → string
Left-pads up to `target_len` characters. Pads with `pad_char`, space by default.

```trill
pad_start("42", 5, "0")    // "00042"
pad_start("hi", 5)         // "   hi"
```

### `pad_end(text, target_len, pad_char?)` → string
Right-pads the same way.

```trill
pad_end("42", 5, "0")    // "42000"
```

### `concat(a, b, ...)` → string
Concatenates every argument as text.

```trill
concat("hello", " ", "world")    // "hello world"
```

### `title(text)` → string
Title case: every letter after a space, `-`, or `_` is uppercased, the rest lowered.

```trill
title("hello world")    // "Hello World"
```

### `join(list, separator?)` / `join_list(list, separator?)` → string
Joins list elements with an optional separator.

```trill
join(["a", "b", "c"], ", ")    // "a, b, c"
join(["a", "b", "c"])          // "abc"
join_list(["a", "b", "c"], "-")    // "a-b-c"
```

---

## Number Functions

### `to_num(text)` / `number(text)` → number
Parses a string into a number {:info a string that does not parse is an error:}.

```trill
to_num("42")      // 42
to_num("3.14")    // 3.14
```

### `to_str(value)` / `string(value)` → string
Prints any value: numbers as whole when possible, `nil` as empty, lists comma-separated, objects as `[map]`, functions as `[function]`.

```trill
to_str(42)        // "42"
to_str(true)      // "true"
to_str(nil)       // ""
```

### `floor(n)` / `ceil(n)` / `ceiling(n)` → number
Rounds down or up.

```trill
floor(3.7)    // 3
floor(-1.3)   // -2
ceil(3.2)     // 4
ceil(-1.3)    // -1
```

### `round(n)` → number
Rounds to the nearest integer.

```trill
round(3.7)    // 4
round(3.2)    // 3
```

### `abs(n)` → number
Absolute value.

```trill
abs(-5)    // 5
```

### `min(a, b, ...)` / `max(a, b, ...)` → number
Smallest or largest of one or more numbers.

```trill
min(3, 7, 1, 9)    // 1
max(3, 7, 1, 9)    // 9
```

### `clamp(value, lo, hi)` → number
Clamps a value between `lo` and `hi`.

```trill
clamp(15, 0, 10)    // 10
clamp(-5, 0, 10)    // 0
```

### `rand()` → number
Random float between 0 and 1 {:info drawn from a nanosecond-based seed, so calls are cheap and unrepeatable:}.

```trill
rand()    // e.g. 0.472839
```

### `rand(lo, hi)` → number
Random integer between `lo` and `hi`, inclusive.

```trill
rand(1, 100)    // e.g. 73
```

---

## List Functions

### `list(a, b, ...)` → list
Builds a list from the arguments.

```trill
list(1, 2, 3)    // [1, 2, 3]
```

### `first(list)` / `last(list)` → any
First or last element of a list, first or last character of a string.

```trill
first([10, 20, 30])    // 10
last("hello")          // "o"
```

### `sort(list)` → list
Sorts by the printed text of each element, so `[3, 1, 10]` sorts as `[1, 10, 3]`.

```trill
sort([3, 1, 2])    // [1, 2, 3]
```

### `choice(list)` → any
Picks a random element.

```trill
choice(["rock", "paper", "scissors"])    // e.g. "paper"
```

### `map(list, fn)` → list
Calls `fn` on every element. Pass a lambda or a built-in name as a string; the lambda's single parameter is bound to each item.

```trill
map(["hello", "world"], x => upper(x))    // ["HELLO", "WORLD"]
map(["hello", "world"], "upper")          // ["HELLO", "WORLD"]
```

### `filter(list, fn)` → list
Keeps the elements where `fn` is truthy.

```trill
filter([1, 2, 3, 4], x => x > 2)      // [3, 4]
filter(["a", "bb"], s => len(s) > 1)  // ["bb"]
```

### `join_list(list, separator?)` → string
Joins a list into text; the list argument is required.

```trill
join_list(["fix", "now"], "-")    // "fix-now"
```

---

## Date / Time Functions

### `now(format?)` → string
Current date and time, defaulting to `%Y-%m-%d %H:%M:%S`.

```trill
now("%Y-%m-%d")             // 2026-12-15
now("%H:%M")                // 14:30
```

### `today(format?)` → string
Current date, defaulting to `%Y-%m-%d`.

```trill
today("%B %d, %Y")          // December 15, 2026
today("%A")                 // Tuesday
```

### `date_add(date_string, days)` → string
Adds or subtracts days. The input is parsed as `%Y-%m-%d`; if it does not parse, it is treated as a strftime format applied to today plus the days.

```trill
date_add("2026-12-15", 7)    // 2026-12-22
date_add("2026-12-15", -3)   // 2026-12-12
```

### `date_format(date_string, format)` → string
Reformats a `%Y-%m-%d` date string with a strftime format.

```trill
date_format("2026-12-15", "%A")    // Tuesday
```

### strftime Format Specifiers

| Specifier | Meaning | Example |
|-----------|---------|---------|
| `%Y` | 4-digit year {:info zero-padded:} | `2026` |
| `%y` | 2-digit year | `26` |
| `%m` | Zero-padded month | `12` |
| `%B` | Full month name | `December` |
| `%b` | Abbreviated month name | `Dec` |
| `%d` | Zero-padded day of month | `15` |
| `%A` | Full weekday name | `Tuesday` |
| `%a` | Abbreviated weekday name | `Tue` |
| `%H` | 24-hour, zero-padded | `14` |
| `%I` | 12-hour, zero-padded {:info pair with `%p` for AM/PM:} | `02` |
| `%M` | Minutes, zero-padded | `30` |
| `%S` | Seconds, zero-padded | `00` |
| `%p` | AM or PM | `PM` |

---

## Utility Functions

### `if_then_else(condition, then_value, else_value)` → any
The conditional as a callable function.

```trill
if_then_else(5 > 3, "yes", "no")    // "yes"
```

---

## Template Variables

These built-in variables are always available in trigger replacements:

| Variable | Description | Example |
|----------|-------------|---------|
| `{{date}}` | Current date | `2026-12-15` |
| `{{time}}` | Current time | `14:30:00` |
| `{{datetime}}` | Date and time | `2026-12-15 14:30:00` |
| `{{year}}` | Current year | `2026` |
| `{{month}}` | Current month (zero-padded) | `12` |
| `{{day}}` | Current day (zero-padded) | `15` |
| `{{hour}}` | Current hour | `14` |
| `{{minute}}` | Current minute | `30` |
| `{{second}}` | Current second | `00` |
| `{{weekday}}` | Weekday name | `Tuesday` |
| `{{shortdate}}` | Short date format | `12/15/2026` |

---

## Trigger Arguments

When a trigger has argument mode enabled, these are available:

| Variable | Description |
|----------|-------------|
| `args` | List of all whitespace-split arguments |
| `_arg_0`, `_arg_1`, ... | Individual arguments |
| `_args_len` | Number of arguments |

---

## Pipes and Lambdas with Higher-Order Functions

`map` and `filter` accept both a lambda and a built-in name as a string. With the string form, the built-in is called once per element, so it must accept exactly one argument:

```trill
[1, 2, 3, 4, 5] | filter(x => x > 2) | map(x => x * 10) | join_list(", ")
// "30, 40, 50"
```

Lambdas bind a single parameter when written bare (`x => ...`); multi-parameter lambdas need parentheses (`(a, b) => a + b`), and only the single-parameter form is bound per element in `map` and `filter`.
