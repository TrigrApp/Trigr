---
title: Export & Import
description: Back up your triggers and global variables to one JSON file and restore them later.
---

## Overview

Export writes all triggers and global variables to one JSON file. Import reads that file back and adds its contents to your data. Both live at the bottom of the sidebar and use the native file dialogs.

## Exporting

Click **Export** at the bottom of the sidebar, choose a location in the save dialog, and Trigr writes the file. The suggested name is `trigr-export.json`. Trigr confirms with the path in a small flash message.

## Importing

Click **Import** at the bottom of the sidebar and pick a previously exported file. Trigr adds its triggers and global variables to your existing data and reports the counts, for example `Imported 12 triggers, 4 variables`.

## What is in the File

```json
{
  "version": "0.2.0",
  "triggers": [],
  "global_vars": []
}
```

- `version`: the release that wrote the export
- `triggers`: each trigger with trigger text, replacement, category, argument mode, and per-trigger variables
- `global_vars`: each variable with name and script

The file is plain JSON, so you can inspect, diff, or hand-edit it before an import.

## Notes

- Importing adds entries on top of what you already have. Importing the same file twice creates duplicates, so treat it as a restore-from-backup step rather than a merge tool.
- [Rules](/docs/rules), settings, and packages are not part of the export. They live in the app data folder alongside the triggers: `%APPDATA%\com.rubik.trigr`.
- Your live data already lives in that folder, so an export is a portable copy rather than the source of truth.
