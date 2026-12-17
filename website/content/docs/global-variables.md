---
title: Global Variables
description: Create reusable Trill expressions available from any trigger.
---

## Overview

Global variables let you define a Trill expression once and reuse it across all your triggers. Each variable holds a script and a name; the name expands to the script's result wherever you use it.

## Creating a Variable

1. Open **Global Variables** in the sidebar
2. Click **New Variable**
3. Set the **Name** (for example `fullname`)
4. Set the **Script** (one Trill expression, for example `"John Doe"`)
5. Click **Create Variable**

The script has a live preview, so you see the current result while you write it.

## Using Variables

Reference a variable in any trigger replacement with `{{name}}`, or use the name directly inside a bigger `{{...}}` expression:

```text
Trigger Text: ;sig
Replacement: Best regards, {{fullname}}
```

```text
Trigger Text: ;intro
Replacement: {{upper(fullname)}}
```

Variables can hold any Trill expression:

| Name | Script | Result |
|------|--------|--------|
| `fullname` | `"John Doe"` | John Doe |
| `email` | `"john@example.com"` | john@example.com |
| `date_today` | `today("%m/%d/%Y")` | 12/15/2026 |
| `quarter` | `if to_num(now("%m")) < 7 then "H1" else "H2"` | H2 |

Scripts evaluate fresh on every expansion, so a date variable never goes stale.

## Trigger-Level Variables

Every trigger can also carry its own variables, edited from the trigger form. They work the same way, but only inside that trigger. Use trigger-level variables for context that belongs to one snippet, and global variables for facts you share everywhere.

## Resolution Order

When a trigger replacement expands, values resolve in this order:

1. **Global variables** are evaluated first, top to bottom, so a later variable can lean on an earlier one
2. **Trigger variables** are evaluated next; they can reference globals and `args`
3. **Built-in variables** (`{{date}}`, `{{time}}`, `{{weekday}}`, and the rest) fill their slots
4. **Trill expressions** in the replacement text evaluate last

If a global variable is bound to a number, later scripts see it as a number, so math on it works without `to_num`.

## Use Cases

- Store your name, email, or contact info once
- Define reusable formatting logic, like a date prefix every meeting note uses
- Keep consistent sign-offs across triggers
- Update a value in one place and every trigger reflects the change

## Backing Up

Variables travel with [Export & Import](/docs/export-import), together with the triggers that use them.
