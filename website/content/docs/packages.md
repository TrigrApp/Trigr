---
title: Packages
description: Install packs of ready-made triggers, or bundle your own with two small JSON files.
---

## Overview

Packages bundle sets of triggers for common tasks. Install one from the Packages view and its triggers work right away; uninstall removes them again. The [Package Browser](/packages) on this website lists the same catalog the app ships.

## Available Packages

| Package | Triggers | Description |
|---------|----------|-------------|
| Date & Time | 42 | Current date/time shortcuts and formatting |
| Code Snippets | 95 | Code patterns for developers |
| Emojis | 320 | Type `:name:` and get the unicode emoji |
| Currency & Money | 68 | Currency symbols and financial abbreviations |
| Lorem Ipsum | 65 | Placeholder text and developer templates |
| Symbols & Shortcuts | 140 | Arrows, math symbols, fractions, abbreviations |
| Units & Measurements | 120 | Measurement units, conversions, scientific notation |

## Installing a Package

1. Open the **Packages** view in the app, or browse the [Package Browser](/packages)
2. Click **Install**
3. The package triggers join your expansion set immediately, filed under the package as their category
4. **Uninstall** removes them when you no longer need them

Installed packages show a small confirmation chip in the list, and their triggers participate in matching exactly like yours. Package triggers fire as plain triggers: they expand the moment your typing ends with their trigger text.

## The Package Format

A package is a folder holding two files:

```text
my-package/
  meta.json
  triggers.json
```

`meta.json` names the package:

```json
{
  "id": "my-package",
  "name": "My Package",
  "description": "Shortcuts for my everyday text",
  "version": "1.0.0"
}
```

`triggers.json` maps trigger text to replacement:

```json
{
  "e.office": "john@example.com",
  ";bye": "Talk soon!"
}
```

The `id` from `meta.json` becomes the category on every trigger in the package, so the whole pack moves in and out of your list as one unit. Package triggers are plain text expansions: the map form is the package format, and argument mode lives on triggers you create yourself.

## Creating Your Own Package

Make a folder in the package layout above and Trigr lists it in the Packages view next to the built-in catalog. Keep the `id` stable: it is the key under which the pack is installed and uninstalled, and the category your triggers file under.

## Where Packages Live

The installed list sits in `packages.json` inside `%APPDATA%\com.rubik.trigr`, next to your triggers. Installing a package never edits your trigger list; it enables the pack's triggers by reference, so an uninstall is instant and lossless.
