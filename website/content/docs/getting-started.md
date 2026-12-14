---
title: Getting Started
description: Download, install, and set up trigr on Windows.
---

## What is trigr?

trigr is a desktop text expander that runs in your system tray. Define short triggers and trigr replaces them with full text wherever you type.

## Installation

1. Download the installer from [trigr.pancake.wtf](https://trigr.pancake.wtf)
2. Run the `.exe` installer
3. trigr starts minimized to the tray and expands text right away
4. Click the tray icon and choose **Show trigr** to open the app

The whole app is a single executable, around 18 MB. There is no webview and nothing else to install.

## Your First Trigger

1. Open trigr from the tray and make sure you are in the **Triggers** view
2. Click **New Trigger**
3. Set **Trigger Text** to `;hello`
4. Set **Replacement** to `Hello, world!`
5. Click **Create Trigger**
6. Focus any text field and type `;hello`. The text expands the moment you finish the trigger text

## How It Works

trigr watches the keys you type. When the text you have typed ends with a trigger's text, trigr deletes the trigger text and types the replacement instead. Plain triggers fire as soon as they are complete. Argument mode works differently: trigr collects what you type after the trigger and expands when you press the ender character, which you can change in Settings.

Everything runs locally. No typed text ever leaves your machine.

## The Tray

trigr lives in the Windows system tray. The tray menu offers **Show trigr** and **Quit trigr**. Closing the window only hides it, so expansion keeps running while the app stays out of the way. To stop the app completely, use **Quit trigr**.

## Next Steps

- Turn on [argument mode](/docs/triggers#argument-mode) to pass values into a trigger
- Explore [Trill Scripting](/docs/trill-scripting) for dynamic text
- Set up [Global Variables](/docs/global-variables)
- Browse [Packages](/packages) for ready-made triggers
- Coming from 0.1.x? Read [What's New in 0.2](/docs/whats-new-in-0.2)
