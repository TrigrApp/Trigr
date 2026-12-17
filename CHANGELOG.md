# Changelog

All notable changes to trigr are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/); versions follow [semver](https://semver.org) while 0.x.
The app version lives in one place: the repo-root `VERSION` file, synced
everywhere by `python release/bump.py` (run it after every `--set`).

## [Unreleased]

## [0.3.0] (2026-12-16, rules + launcher + trainer)

### Added
- **Rules** (`rules.json`): retroactive find and replace. Type a line, a trigger,
  and the rewrite applies by selecting the real text in the target app and
  pasting the replacement; the clipboard is restored right after. Scopes: this
  line, the whole paragraph, the last N typed characters, all typed text.
  Rules can fire without the ender.
- Quick-pick launcher on a global hotkey (default Ctrl+Shift+Space, fallback
  Ctrl+Shift+K), with fuzzy search and a Discord-style rebind.
- Per-app quiet mode: the engine stays silent in listed apps.
- **Trainer**: typing drills on your real triggers with streaks.
- **Stats**: expansions, characters processed, a 14 day strip, top triggers
  and top rules.
- Image snippets: trigger expands into a clipboard image.
- Progressive tab stops: `$1`, `$2` markers reveal one chunk per Tab.
- Start Menu and Desktop shortcuts created from the app (Setup in Settings).
- Live Trill syntax highlighting in the Runner and the docs.
- In-app updater feed handling for the slim build.

### Changed
- Release binary shrunk from 21.7 MB to about 13.5 MB (size-optimal LTO).
- The Windows build runs as a GUI program: no console window appears.

## [0.2.0] (2026-12-15, native rewrite)

### Added
- **Native desktop app** (`desktop/`): the Tauri webview app is replaced by a
  GPUI-based Rust app. No Node toolchain, no WebView2 runtime processes, one
  small binary.
- **Rewritten engine** (`engine/` crate): trigger matching walks a
  reverse-trie (cost per keystroke is bounded by the longest matched suffix,
  instead of scanning every trigger and cloning the typed buffer on every key).
  Expansions run on one persistent worker thread instead of a thread per hit.
  `{{...}}` scripts are parsed once and cached.
- **In-app docs view** and clearer argument/Trill documentation.

### Changed
- Monorepo: `application/` (old Tauri app) now lives under `legacy/` for
  reference; both previous repos' histories are preserved in this one repo.
- Releases are automated: push a `vX.Y.Z` tag → GitHub Actions builds, signs,
  publishes a GitHub Release, and refreshes `website/public/updates.json`.
  The download page reads its version from `updates.json` (it used to be
  hardcoded in a React component).
- The in-app updater (0.2+) polls the same endpoint and verifies minisign
  signatures with the same public key as 0.1.x.

### Fixed
- Args-mode triggers inside packages now fire (0.1.x silently skipped them).
- Version drift between `Cargo.toml` and `package.json`/`tauri.conf.json`
  (0.1.4–0.1.6) is structurally prevented by `release/bump.py --check`.

### Migration
- 0.1.x users: install 0.2.0 from the website; triggers, global variables,
  settings and installed packages are preserved (same `%APPDATA%\com.rubik.trigr` data).

## [0.1.6] — 2026-05-26
- Tray tooltip; autostart now starts minimized to tray.

## [0.1.5] — 2026-05-25
- Updater fixes: signature field, dynamic version, error handling.

## [0.1.4] — 2026-05-13
- Maintenance/UX updates ("1.04" docs refresh, updater fix).

## [0.1.3] — 2026-05-13
- Performance optimizations (#1), pipe operator with lambdas (filter, map,
  join_list), custom code editor, ScriptRunner args panel, UI polish.

## [0.1.2] — 2026-05-13
- Entire Trill language redone; styling/settings overhaul (font size, language).

## [0.1.0] — 2026-05-08
- Initial release: trigger-based text expansion, Trill scripting, packages,
  system tray.

[Unreleased]: https://github.com/TrigrApp/Trigr/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/TrigrApp/Trigr/compare/v0.1.6...v0.2.0
