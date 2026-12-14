---
title: Global Variables
description: Create reusable Trill expressions accessible from any trigger.
---

## Overview

Global variables let you define a Trill expression once and reuse it across all your triggers through the `{{varname}}` syntax.

## Creating a Variable

1. Open **Global Variables** in the sidebar
2. Click **New Variable**
3. Set the **Name** (for example `fullname`)
4. Set the **Script** (a Trill expression, for example `"John Doe"`)
5. Click **Create Variable**

## Using Variables

Reference variables in any trigger replacement:

```text
Trigger Text: ;sig
Replacement: Best regards,\n{{fullname}}
```

Variables can hold any Trill expression:

| Name | Script | Result |
|---|---|---|
| `fullname` | `"John Doe"` | John Doe |
| `email` | `"john@example.com"` | john@example.com |
| `date_today` | `today("%m/%d/%Y")` | 05/13/2026 |
| `hour_12` | `to_num(now("%H")) % 12 \|\| 12` | 2 |

## Variable Resolution Order

When a trigger replacement is expanded, variables are resolved in this order:

1. **Global variables** are evaluated first (they can reference each other by name)
2. **Trigger-level variables** are evaluated next (they can reference globals)
3. **Built-in variables** (`{{date}}`, `{{time}}`, etc.) are resolved
4. **Trill expressions** (`{{...}}`) in the replacement text are evaluated last

This means a global variable can contain a Trill expression like `{{today("%B")}}` that gets evaluated when the variable is used.

## Use Cases

- Store your name, email, or contact info once
- Define reusable formatting logic
- Keep consistent snippets across triggers
- Update a value in one place and every trigger reflects the change
