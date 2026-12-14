//! trigr desktop app entry point (GPUI, native Rust — no webview).
//!
//! TEST CLIENT 0.2.0-alpha: wires the rewritten engine to the real app-data
//! dir (same as the 0.1.x Tauri app) so expansion works live and the window
//! proves the data migration. Editing UI lands next.

mod platform;
mod updater;

use gpui::{
    div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions,
};
use gpui_platform::application;
use std::path::PathBuf;
use trigr_engine::{Expander, PackageManager, TriggerManager};

const BG: u32 = 0x17171c;
const BG_ROW: u32 = 0x1f1f26;
const FG: u32 = 0xe6e6eb;
const MUTED: u32 = 0x9a9aa5;
const DIM: u32 = 0x6e6e78;
const ACCENT: u32 = 0x8b5cf6;

struct Row {
    trigger: SharedString,
    replacement: SharedString,
    category: SharedString,
    on: bool,
}

pub struct TrigrApp {
    rows: Vec<Row>,
    n_enabled: usize,
    n_packages: usize,
    ender: char,
    #[allow(dead_code)]
    expander: std::sync::Arc<Expander>,
}

impl Render for TrigrApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(FG))
            .p_4()
            .gap_3()
            .child(
                div()
                    .text_xl()
                    .child(format!(
                        "trigr v2 — {} triggers ({} enabled) · {} package(s) · ender '{}'",
                        self.rows.len(),
                        self.n_enabled,
                        self.n_packages,
                        self.ender
                    )),
            )
            .child(div().text_sm().text_color(rgb(DIM)).child(
                "Expansion is live from your existing data. Type a trigger anywhere outside this window.",
            ))
            .children(self.rows.iter().take(200).map(trigger_row))
    }
}

fn trigger_row(r: &Row) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(BG_ROW))
        .child(
            div()
                .w(px(112.0))
                .text_color(rgb(ACCENT))
                .child(r.trigger.clone()),
        )
        .child(
            div()
                .flex_1()
                .truncate()
                .text_color(rgb(MUTED))
                .child(r.replacement.clone()),
        )
        .child(
            div()
                .w(px(80.0))
                .text_xs()
                .text_color(rgb(DIM))
                .child(r.category.clone()),
        )
        .child(if r.on {
            div().text_xs().text_color(rgb(0x7ee787)).child("on")
        } else {
            div().text_xs().text_color(rgb(0xff7b72)).child("off")
        })
}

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

    let triggers = manager.get_triggers();
    let n_enabled = triggers.iter().filter(|t| t.enabled).count();
    let n_packages = package_mgr.get_installed_packages().len();
    let ender = expander.ender();
    let rows: Vec<Row> = triggers
        .iter()
        .map(|t| Row {
            trigger: t.trigger_text.clone().into(),
            replacement: t.replacement.clone().into(),
            category: t.category.clone().into(),
            on: t.enabled,
        })
        .collect();

    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1000.0), px(700.0)), cx);
        let rows = rows;
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(800.0), px(500.0))),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| TrigrApp {
                    rows,
                    n_enabled,
                    n_packages,
                    ender,
                    expander,
                })
            },
        )
        .detach();
        cx.activate(true);
    });
}
