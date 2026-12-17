---
title: Getting Started
description: Download, install, and set up Trigr on Windows.
---

## What is Trigr?

Trigr is a native Windows text expander that runs in your system tray. Define short triggers and Trigr replaces them with full text wherever you type. The whole app is a single executable, around 18 MB, drawn by the GPU with no webview inside.

## Installation

1. Download the release zip from [trigr.pancake.wtf](https://trigr.pancake.wtf) (the button picks the right build for your machine)
2. Unzip it and run `trigr.exe`
3. Trigr starts minimized to the tray and expands text right away
4. Open the app from the tray and add its shortcuts in **Settings** so it shows up in All Apps

There is no webview, no Node, and nothing else to install.

## Your First Trigger

1. Open Trigr from the tray and make sure you are in the **Triggers** view
2. Click **New Trigger**
3. Set **Trigger Text** to `;hello`
4. Set **Replacement** to `Hello, world!`
5. Click **Create Trigger**
6. Focus any text field and type `;hello` with a space after. The text expands the moment your typing ends with the trigger

## How It Works

Trigr watches the keys you type into a rolling buffer. When the text you have typed ends with a trigger's text, Trigr deletes the trigger text and types the replacement instead. A space, tab, or Enter after the trigger fires it too, and the separator is consumed. Plain triggers fire as soon as they are complete. [Argument mode](/docs/triggers#argument-mode) works differently: Trigr collects what you type after the trigger and expands when you press the ender character, which you can change in Settings.

Matching is fast by construction: triggers live in a reverse trie, so each keystroke costs work bounded by the longest matched suffix, and expansions run on one worker thread. Everything runs locally. No typed text ever leaves your machine.

## The Tray

Trigr lives in the Windows system tray. The tray menu offers **Show Trigr** and **Quit Trigr**. Closing the window only hides it, so expansion keeps running while the app stays out of the way. To stop the app completely, use **Quit Trigr**.

## Next Steps

- Turn on [argument mode](/docs/triggers#argument-mode) to pass values into a trigger
- Explore [Trill scripting](/docs/trill-scripting) for dynamic text
- Test expressions in the [Script Runner](/docs/runner)
- Scrub typed text after the fact with [rules](/docs/rules)
- Set up [Global Variables](/docs/global-variables)
- Browse [Packages](/packages) for ready-made triggers
- Coming from 0.1.x? Read [What's New in 0.2](/docs/whats-new-in-0.2)
