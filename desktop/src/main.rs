mod app;
mod assets;
mod docs;
mod i18n;
mod platform;
mod settings;
mod tray;
mod tray_rgba;
mod updater;
mod widgets;

use gpui::{
    App, AppContext as _, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_platform::application;
use std::path::PathBuf;
use std::sync::Arc;
use trigr_engine::{Expander, PackageManager, TriggerManager};

use app::{RunScript, TrigrApp};
use assets::Assets;
use tray::TrayCommand;
use widgets::{
    Backspace, Copy, Cut, Delete, Down, End, Home, InsertNewline, Left, Paste, Right, SelectAll,
    SelectLeft, SelectRight, Up,
};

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

    let expander = Expander::start(manager.clone(), package_mgr.clone());

    let app_settings = settings::AppSettings::load();
    if let Some(c) = app_settings.ender_char.chars().last() {
        expander.set_ender(c);
    }

    application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            if std::env::var_os("TRIGR_REDUCED_MOTION").is_some() {
                cx.set_reduce_motion(true);
            }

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
            let window_task = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(800.0), px(500.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Trigr".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                move |window, cx| {
                    window.on_window_should_close(cx, |window, _cx| {
                        tray::hide_window_to_tray(window);
                        false
                    });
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
            );

            match tray::build_tray() {
                Ok(tray) => std::mem::forget(tray),
                Err(e) => eprintln!("tray init failed (running without tray): {e}"),
            }

            let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<TrayCommand>();
            tray::forward_menu_events(cmd_tx);
            cx.spawn(async move |cx: &mut gpui::AsyncApp| {
                let Ok(handle) = window_task.await else {
                    return;
                };
                loop {
                    match cmd_rx.try_recv() {
                        Ok(TrayCommand::Show) => {
                            let _ = handle.update(cx, |_, window, _| {
                                tray::show_window_from_tray(window);
                            });
                        }
                        Ok(TrayCommand::Quit) => {
                            let _ = cx.update(|cx| cx.quit());
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                        Err(_) => {}
                    }
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(120))
                        .await;
                }
            })
            .detach();

            cx.activate(true);
            cx.set_quit_mode(gpui::QuitMode::LastWindowClosed);
        });
}
