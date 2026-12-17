---
title: What's New in 0.2
description: Trigr 0.2 replaces the Tauri webview app with a native Rust client and a faster matching engine.
---

## A Native Client

The desktop app was rewritten. The Tauri and React webview is gone. Trigr 0.2 is a single Rust binary built on GPUI that draws its own interface on the GPU. It is around 18 MB, starts in your tray, and contains no browser engine.

## A Faster Engine

The expander was rewritten along with it. Trigger matching now walks a reverse trie, so each keystroke costs work bounded by the longest matched suffix instead of a scan over every trigger. Expansions run on one worker thread rather than a thread per hit, and `{{...}}` scripts are parsed once and cached.

## Rules Arrived

0.2 ships the Rules view: find and replace sets that scrub text you already typed, scoped to a line, a paragraph, or a run of characters. Type your text, the rule trigger, and the ender, and every link or typo in scope gets rewritten at once. See the [rules guide](/docs/rules).

## Your Data Carries Over

Nothing to migrate. Triggers, global variables, settings, and installed packages live in the same `%APPDATA%\com.rubik.trigr` folder as 0.1.x, and 0.2 reads them in place. Install 0.2.0 over 0.1.6 and everything is still there. Trill, argument mode, packages, and the ender character work exactly as before.

## Tray, Autostart, and Docs

- The tray menu has **Show Trigr** and **Quit Trigr**. Closing the window hides it to the tray, so expansion keeps running.
- Autostart registers Trigr in the Windows startup registry (the HKCU Run key) so it launches minimized to the tray.
- The app ships a [Trill scripting reference](/docs/trill-scripting) and short help for every view, so most questions are answerable without leaving Trigr.
- The in-app updater polls the same `updates.json` feed as this website and checks the download signature before installing.

## Fixes Worth Knowing

- Package triggers enable and disable as one unit: installing a package turns its triggers on immediately, uninstalling removes them just as fast, because packages enable triggers by reference instead of copying them into your list.
- The app, the updater feed, and the website now share one version number, so release labels cannot drift apart.
