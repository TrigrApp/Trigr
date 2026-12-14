---
title: Customization
description: Theme color, font size, ender character, language, autostart, and the tray.
---

## Settings

Open **Settings** in the sidebar. Every change applies immediately and is saved to `settings.json` in the app data folder.

## Theme Color

Pick the accent color for the app interface. Text and icons drawn on top of it always switch to a readable contrast.

## Font Size

Adjust the UI text size anywhere from 12 to 20 px.

## Ender Character

Argument mode triggers wait for this character. Type your trigger text, then your arguments, then the ender character to expand. The default ender character is `!`.

## Language

Switches the interface between English and French.

## Autostart

trigr can start with Windows. It registers itself in the Windows startup registry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` with an `--autostart` flag, which launches trigr minimized to the tray.

## System Tray

trigr runs in the Windows system tray. The tray menu offers **Show trigr** and **Quit trigr**. Closing the window hides it to the tray and expansion keeps running.
