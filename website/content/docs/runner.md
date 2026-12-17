---
title: Script Runner
description: Test a Trill expression in a sandbox and see the output before you put it in a trigger.
---

## Overview

The Script Runner is a sandbox for Trill. It evaluates one expression and prints the result. It never inserts anything into your typing, so you can experiment freely before you trust an expression with a trigger.

Open it from **Runner** in the sidebar.

## Running an Expression

1. Type or paste a Trill expression into the code card
2. Press **Run**, or press `Ctrl+Enter` inside the runner
3. The output card shows the result

The runner evaluates the code card as a single expression. A `let` binding, a `match`, a function call, a full template-style pipeline: anything that is one [Trill expression](/docs/trill-scripting) works.

## Quick Examples

A strip of one-click examples sits under the header. Each loads its code into the editor:

| Example | Shows |
|---------|-------|
| Uppercase a string | `upper("hello world")` |
| Format today's date | `today("%B %d, %Y")` |
| Random number in a range | `rand(1, 100)` |
| Branch with if/else | `let x = 15` plus a branch on it |
| List pipeline | `filter` and `map` over a list, joined with `join_list` |
| Match a value against patterns | a `match` with a wildcard arm |
| Build and read objects | an object literal and a field read |
| Read args captured in argument mode | `args[0]` guarded by `len(args)` |

## Arguments

The args panel above the code card collects arguments, one input per row. Every nonempty row becomes an element of the `args` list, so `arg[0]` becomes `args[0]` in the script. Press **Add** for more rows. Arguments let you rehearse [argument-mode triggers](/docs/triggers#argument-mode) without typing in a real app.

## Recents

The runner keeps the last 20 scripts you ran and offers them as chips, so yesterday's date transform is still one click away.

## Reading Errors

A script that fails shows the error in the output card instead of a result. Common ones:

| Error | Cause |
|-------|-------|
| `Undefined variable: x` | The name is not a variable, built-in, or argument |
| `Unknown string function: ...` | A built-in was called with the wrong shape |
| `Division by zero` | A number divided by 0 |
| `Index ... out of bounds` | A list or string read past its end |

In trigger replacements a failing expression is left as its own `{{...}}` text instead of breaking the expansion, so a typo is visible rather than silent.

## Next Steps

- Read the [Trill scripting](/docs/trill-scripting) guide for expressions and types
- Browse the [function reference](/docs/trill-functions) for everything callable
- Wire a passing expression into a trigger, or into a [global variable](/docs/global-variables) to share it
