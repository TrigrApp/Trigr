---
title: Customization
description: Theme color, font size, ender character, language, autostart, shortcuts, and the tray.
---

## Settings

Open **Settings** in the sidebar. Every change applies immediately and is saved to `settings.json` in the app data folder.

## Theme Color

Pick the accent color for the app interface. Text and icons drawn on top of it always switch to a readable contrast, so dark and light accents both stay legible.

## Font Size

Adjust the UI text size anywhere from 12 to 20 px.

## Ender Character

The ender finalizes argument-mode triggers and fires rules. Type your trigger text, then your arguments, then the ender character to expand. The default ender character is `!`.

## Language

Switches the interface between English and French.

## Shortcuts

Trigr expands from the tray with no window open, so the shortcut situation decides whether you can reach the window at all. Open **Settings**, then **Setup**:

- **Start Menu Shortcut**: adds `trigr.lnk` to your Start Menu Programs folder so Trigr appears in All Apps
- **Desktop Shortcut**: adds `trigr.lnk` to your Desktop

Each row shows whether the shortcut is present and offers Add or Remove. If Trigr is running without these shortcuts, a setup banner nudges you to add both.

## Autostart

Trigr can start with Windows. It registers itself in the Windows startup registry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with an `--autostart` flag, which launches Trigr minimized to the tray.

## System Tray

Trigr runs in the Windows system tray. The tray menu offers **Show Trigr** and **Quit Trigr**, plus **Add to Start Menu** and **Remove from Start Menu**, so you can manage the Start Menu shortcut without opening the window. Closing the window hides it to the tray and expansion keeps running.
