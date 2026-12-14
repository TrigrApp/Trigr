//! trigr desktop app entry point (GPUI, native Rust — no webview).
//!
//! v2 with the full featured UI: sidebar navigation (Triggers, Variables,
//! Trill docs, Script Runner, Packages, Settings) wired to the rewritten
//! engine, with settings persistence, i18n and the legacy dark/violet theme.

mod app;
mod docs;
mod i18n;
mod platform;
mod settings;
mod updater;
mod widgets;

use gpui::{App, AppContext as _, Bounds, KeyBinding, QuitMode, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;
use std::path::PathBuf;
use std::sync::Arc;
use trigr_engine::{Expander, PackageManager, TriggerManager};

use app::{RunScript, TrigrApp};
use widgets::{
    Backspace, Copy, Cut, Delete, Down, End, Home, InsertNewline, Left, Paste, Right, SelectAll,
    SelectLeft, SelectRight, Up,
};

/// Same location the 0.1.x Tauri app used (identifier com.rubik.trigr) —
/// triggers, global vars, settings and installed packages carry over.
fn app_data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .expect("APPDATA not set")
        .join("com.rubik.trigr")
}

fn packages_dir() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("TRIGR_PACKAGES_DIR") {
        return Some(PathBuf::from(p));
    }
    // test builds: reuse the legacy crate's bundled package set
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../legacy/src-tauri/src/packages");
    p.exists().then_some(p)
}

fn main() {
    if !platform::acquire_single_instance() {
        eprintln!("trigr v2 is already running");
        return;
    }

    let data_dir = app_data_dir();
    std::fs::create_dir_all(&data_dir).ok();
    let manager = TriggerManager::new(data_dir.clone());
    let pkg_dir = packages_dir().unwrap_or_else(|| data_dir.clone());
    let package_mgr = PackageManager::new(data_dir, pkg_dir);

    // Start the global keyboard pipeline (reverse-trie matcher).
    let expander = Expander::start(manager.clone(), package_mgr.clone());

    // Apply persisted settings to the live expander (ender char), like the
    // legacy backend did on startup.
    let app_settings = settings::AppSettings::load();
    if let Some(c) = app_settings.ender_char.chars().last() {
        expander.set_ender(c);
    }

    application().run(move |cx: &mut App| {
        // Text editor + runner keybindings (gpui 0.3 input.rs pattern).
        cx.bind_keys([
            KeyBinding::new("backspace", Backspace, None),
            KeyBinding::new("delete", Delete, None),
            KeyBinding::new("left", Left, None),
            KeyBinding::new("right", Right, None),
            KeyBinding::new("up", Up, None),
            KeyBinding::new("down", Down, None),
            KeyBinding::new("shift-left", SelectLeft, None),
            KeyBinding::new("shift-right", SelectRight, None),
            KeyBinding::new("home", Home, None),
            KeyBinding::new("end", End, None),
            KeyBinding::new("ctrl-a", SelectAll, None),
            KeyBinding::new("cmd-a", SelectAll, None),
            KeyBinding::new("ctrl-v", Paste, None),
            KeyBinding::new("cmd-v", Paste, None),
            KeyBinding::new("ctrl-c", Copy, None),
            KeyBinding::new("cmd-c", Copy, None),
            KeyBinding::new("ctrl-x", Cut, None),
            KeyBinding::new("cmd-x", Cut, None),
            KeyBinding::new("enter", InsertNewline, None),
            KeyBinding::new("ctrl-enter", RunScript, None),
            KeyBinding::new("cmd-enter", RunScript, None),
        ]);

        let bounds = Bounds::centered(None, size(px(1000.0), px(700.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(800.0), px(500.0))),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    TrigrApp::build(
                        cx,
                        manager.clone(),
                        package_mgr.clone(),
                        Arc::clone(&expander),
                        app_settings.clone(),
                    )
                })
            },
        )
        .detach();
        cx.activate(true);
        cx.set_quit_mode(QuitMode::LastWindowClosed);
    });
}
