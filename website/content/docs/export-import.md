---
title: Export & Import
description: Back up your triggers and global variables to a JSON file and restore them later.
---

## Overview

Export writes all triggers and global variables to one JSON file. Import reads that file back and adds its contents to your data. Both options are at the bottom of the sidebar and use the native file dialogs.

## Exporting

Click **Export** at the bottom of the sidebar, choose a location in the save dialog, and trigr writes the file. The suggested name is `trigr-export.json`. The file is plain JSON, so you can inspect, diff, or hand-edit it.

## Importing

Click **Import** at the bottom of the sidebar and pick a previously exported file. trigr adds its triggers and global variables to your existing data and reports the counts, for example `Imported 12 triggers, 4 variables`.

## What is in the File

- All triggers with trigger text, replacement, category, argument mode, and per-trigger variables
- All global variables with names and scripts
- A version field for the release that wrote the export

Settings are not part of the export. They sit in `settings.json` in the app data folder.

## Notes

- Importing adds entries on top of what you already have. Importing the same file twice creates duplicates, so treat it as a restore-from-backup step rather than a merge tool.
- Your live data already lives in `%APPDATA%\com.rubik.trigr`, so an export is a portable copy rather than the source of truth.
