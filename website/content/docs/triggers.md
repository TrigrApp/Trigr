---
title: Triggers
description: Create, manage, and organize your text expansion triggers.
---

## Overview

Triggers are the core of trigr. Each trigger pairs trigger text (the shortcut you type) with a replacement (the text inserted in its place).

## Creating a Trigger

1. Click **New Trigger** in the Triggers view
2. Fill in the fields:
   - **Trigger Text**: the shortcut you type (for example `;sig`)
   - **Replacement**: the text to insert
   - **Category**: optional grouping (for example Email, Code)
   - **Argument Mode**: waits for the ender character and collects the arguments you type
3. Click **Create Trigger**

## How Expansion Fires

Plain triggers fire the moment the text you have typed ends with their trigger text. A space right after works too. Argument mode changes this: trigr collects everything you type after the trigger and expands when you press the ender character (default `!`).

## Trigger Modes

### Plain Text
The simplest mode. The text you typed is deleted and the replacement is inserted exactly as written.

### Variable Substitution
Use `{{name}}` to reference global variables or built-in values like `{{date}}`, `{{time}}`, `{{year}}`.

```text
Trigger Text: ;sig
Replacement: Best regards,\n{{fullname}}
```

### Trill Expressions
Use `{{expression}}` for dynamic text. Everything inside `{{...}}` is evaluated as a Trill expression:

```text
Trigger Text: ;greet
Replacement: {{if to_num(now("%H")) < 12 then "Morning" else "Afternoon"}}
```

### Argument Mode
When argument mode is on, type your arguments after the trigger and press the ender character to expand:

```text
Trigger Text: ;email
Replacement: {{args[0]}}@example.com
Type: ;email john!   ->  john@example.com
```

## Managing Triggers

- **Search**: filter the list from the search box
- **Toggle**: switch any trigger on or off from its card, without deleting it
- **Categories**: group triggers by category
- **Export/Import**: back every trigger and variable up to a JSON file

## Best Practices

- Pick a prefix you rarely type and stick to it, like `;`
- Group related triggers into categories
- Test a new trigger in a scratch editor before you rely on it
- Use Trill scripting for dynamic or conditional content
