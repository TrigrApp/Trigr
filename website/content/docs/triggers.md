---
title: Triggers
description: Create, manage, and organize your text expansion triggers.
---

## Overview

Triggers are the core of Trigr. Each trigger pairs trigger text (the shortcut you type) with a replacement (the text inserted in its place). Triggers live in the Triggers view as cards: a violet pill with the trigger text, chips for expand mode and category, and a small preview of the expansion.

## Creating a Trigger

1. Click **New Trigger** in the Triggers view
2. Fill in the fields:
   - **Trigger Text**: the shortcut you type (for example `;sig`)
   - **Replacement**: the text to insert
   - **Category**: optional grouping (for example Email, Code)
   - **Argument Mode**: waits for the ender character and collects the arguments you type
   - **Variables**: small named Trill scripts shared by this trigger
3. Click **Create Trigger**

## How Expansion Fires

Plain triggers fire the moment the text you have typed ends with their trigger text. A space, tab, or Enter right after works too; the separator is consumed with the trigger. Argument mode changes this: Trigr collects everything you type after the trigger and expands when you press the ender character (default `!`).

## Trigger Replacement Modes

### Plain Text

The simplest mode. The text you typed is deleted and the replacement is inserted exactly as written.

### Variable Substitution

Use `{{name}}` to reference [global variables](/docs/global-variables), this trigger's own variables, or built-in values like `{{date}}`, `{{time}}`, `{{year}}`.

```text
Trigger Text: ;sig
Replacement: Best regards, {{fullname}}
```

### Trill Expressions

Use `{{expression}}` for dynamic text. Everything inside `{{...}}` is evaluated as one Trill expression:

```text
Trigger Text: ;greet
Replacement: {{if to_num(now("%H")) < 12 then "Morning" else "Afternoon"}}
```

An expression that fails is left as its `{{...}}` text in the expansion, so typos are visible rather than silent.

### Argument Mode

When argument mode is on, type your arguments after the trigger and press the ender character to expand. Arguments are split on whitespace and land in the `args` list:

```text
Trigger Text: ;email
Replacement: {{args[0]}}@example.com
Type: ;email john!   ->  john@example.com
```

## Managing Triggers

- **Search**: filter the list from the search box
- **Toggle**: switch any trigger on or off from its card, without deleting it
- **Categories**: group triggers by category
- **Export/Import**: back every trigger and [global variable](/docs/export-import) up to one JSON file

## Best Practices

- Pick a prefix you rarely type and stick to it, like `;`
- Give every trigger a category so the list stays navigable
- Test a new replacement in the [Script Runner](/docs/runner) before you rely on it
- Turn on argument mode when the replacement needs text you only know mid-sentence
