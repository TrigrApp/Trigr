---
title: Rules
description: Rewrite text you already typed with find and replace pairs, scoped to a line, a paragraph, or a run of characters.
---

## Overview

Rules are find and replace sets that rewrite text you already typed. Type your text, then the rule trigger, then the ender character: Trigr deletes the scoped region and retypes it with every pair applied. When no find text matches anything in scope, nothing moves, so the trigger types like normal text.

Pair rules with [argument-mode triggers](/docs/triggers#argument-mode) when a plain expansion is not enough: triggers produce fresh text, rules scrub text after the fact.

## Creating a Rule

1. Open **Rules** in the sidebar
2. Click **New Rule**
3. Fill in the fields:
   - **Rule Name**: for the list, for example `Fix domain`
   - **Rule Trigger**: the short text that fires the rule, for example `.frx`
   - **Scope**: what gets rewritten, chosen below
   - **Replacements**: one or more find/replace pairs
   - **Case insensitive**: match the find text in any lower or upper case
4. Click **Create Rule**

## Scopes

The scope decides how far back the rewrite starts:

| Scope | Rewrites | Example |
|-------|----------|---------|
| Current line | Everything after the last line break | A message, a chat reply |
| Current paragraph | Everything after the last blank line | A multi-line snippet |
| Last N chars | A fixed run of characters before the trigger | A bounded window for long texts |

Two things to know:

- The scope never cuts into the trigger itself: the trigger is always deleted too, so the region always has at least the trigger text in it.
- The line and paragraph scopes reach back as far as the buffer holds. There is no upper bound; pick **Last N chars** when you want a bounded window (anything from 1 to 100000 characters).

## Pairs

Each pair is a find text and a replacement. They run top to bottom, and every pair applies to the result of the one before it:

```
pairs:  x.com -> fixup.com,  then  y.com -> z.com

typed:  check x.com and y.com .frx
result: check fixup.com and z.com
```

- A pair with an empty replacement deletes its find text everywhere in scope.
- A pair with an empty find text is skipped.
- Find text is literal text, not a pattern. There is no regex.
- Case insensitive matching folds case, including accents, so `café` finds `CAFÉ`.
- If no pair changes anything, the rule does not fire and the trigger stays as typed text.

## Argument Mode for Rules

Rules fire from the ender character, the same way [argument-mode triggers](/docs/triggers#argument-mode) do:

```text
Scope: Current line
Trigger: .frx
Pairs: x.com -> fixup.com

typed:  I read x.com daily .frx
result: I read fixup.com daily
```

## The Test Panel

The Rules view keeps a test panel: paste text you would type, with the trigger at the end, and press **Run test**. **Before** shows the region that would be deleted, **After** shows what would be typed instead. If no find text matched, the test says so, and nothing would move in a real expansion.

## Choosing a Trigger

Pick a trigger that no trigger uses. A matching trigger expands first, so a rule trigger like `;thanks` would never fire if a trigger with the same text exists. Short, punctuation-prefixed strings like `.frx` or `!dx` tend to stay yours.
