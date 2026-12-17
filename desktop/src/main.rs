#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod app_icons;
mod assets;
mod docs;
mod i18n;
mod images;
mod integrate;
mod launcher;
mod platform;
mod rules_view;
mod settings;
mod stats_view;
mod tray;
mod tray_rgba;
mod trainer_view;
mod updater;
mod widgets;

use gpui::{
    App, AppContext as _, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_platform::application;
use std::path::PathBuf;
use std::sync::Arc;
use trigr_engine::{Expander, PackageManager, RuleManager, TriggerManager};

use app::{AddQuietApp, QuietPickClose, QuietPickConfirm, RunScript, TrigrApp};
use assets::Assets;
use launcher::{Cancel, Commit, SelectNext, SelectPrev};
use tray::TrayCommand;
use trainer_view::{EndDrill, SubmitAnswer};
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

    let mut app_settings = settings::AppSettings::load();
    let data_dir = app_data_dir();
    std::fs::create_dir_all(&data_dir).ok();
    let manager = TriggerManager::new(data_dir.clone());
    let rule_mgr = RuleManager::new(data_dir.clone());
    let pkg_dir = packages_dir().unwrap_or_else(|| data_dir.clone());
    let package_mgr = PackageManager::new(data_dir, pkg_dir);

    let expander = Expander::start(manager.clone(), package_mgr.clone(), rule_mgr.clone());

    if let Some(c) = app_settings.ender_char.chars().last() {
        expander.set_ender(c);
    }
    trigr_engine::quiet::set_quiet_apps(&app_settings.quiet_apps);
    trigr_engine::quiet::set_quiet_enabled(app_settings.quiet_enabled);
    expander.set_launcher_enabled(app_settings.launcher_enabled);
    if let Some(packed) = trigr_engine::launcher::launcher_combo_parse(&app_settings.launcher_hotkey)
    {
        expander.request_launcher_combo(packed);
    }
    if trigr_engine::launcher::launcher_combo_parse(&app_settings.launcher_hotkey).is_none() {
        let active_hotkey = expander.launcher_hotkey();
        if !active_hotkey.is_empty() && app_settings.launcher_hotkey != active_hotkey {
            app_settings.launcher_hotkey = active_hotkey;
            app_settings.save();
        }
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

            cx.bind_keys([
                KeyBinding::new("up", SelectPrev, Some("Launcher > LineEdit")),
                KeyBinding::new("down", SelectNext, Some("Launcher > LineEdit")),
                KeyBinding::new("enter", Commit, Some("Launcher > LineEdit")),
                KeyBinding::new("escape", Cancel, Some("Launcher > LineEdit")),
                KeyBinding::new("enter", AddQuietApp, Some("QuietInput > LineEdit")),
                KeyBinding::new("escape", QuietPickClose, Some("QuietPick")),
                KeyBinding::new("enter", SubmitAnswer, Some("Trainer > LineEdit")),
                KeyBinding::new("escape", EndDrill, Some("Trainer > LineEdit")),
            ]);

            cx.bind_keys([
                KeyBinding::new("enter", QuietPickConfirm, Some("QuietPick > LineEdit")),
            ]);

            let boot_lang = app_settings.language.clone();
            let expander_loop = Arc::clone(&expander);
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
                            rule_mgr.clone(),
                            Arc::clone(&expander),
                            app_settings.clone(),
                        )
                    })
                },
            );

            let (label_tx, label_rx) = std::sync::mpsc::channel::<bool>();
            tray::init_label_sync(label_tx);

            let tray_ok = tray::build_tray(
                integrate::current_status().start_menu,
                &boot_lang,
            )
            .ok();
            match &tray_ok {
                Some((tray, _)) => std::mem::forget(tray.clone()),
                None => eprintln!("tray init failed (running without tray)"),
            }
            let start_menu_item = tray_ok.map(|(_, item)| item);

            let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<TrayCommand>();
            tray::forward_menu_events(cmd_tx);
            let mut launcher_window: Option<gpui::WindowHandle<launcher::LauncherPopup>> = None;
            cx.spawn(async move |cx: &mut gpui::AsyncApp| {
                let Ok(handle) = window_task.await else {
                    return;
                };
                loop {
                    if let Ok(present) = label_rx.try_recv() {
                        if let Some(item) = start_menu_item.as_ref() {
                            let _ = handle.update(cx, |this, _, _| {
                                item.set_text(tray::start_menu_label(present, this.language()));
                            });
                        }
                    }
                    match cmd_rx.try_recv() {
                        Ok(TrayCommand::Show) => {
                            let _ = handle.update(cx, |_, window, _| {
                                tray::show_window_from_tray(window);
                            });
                        }
                        Ok(TrayCommand::StartMenu) => {
                            let toggled = cx
                                .background_executor()
                                .spawn(async move {
                                    integrate::toggle_site(integrate::ShortcutSite::StartMenu)
                                });
                            let res = toggled.await;
                            let _ = handle.update(cx, |this, _, cx| {
                                this.refresh_shortcuts(cx);
                            });
                            if let Err(e) = res {
                                eprintln!("start-menu toggle failed: {e}");
                            }
                        }
                        Ok(TrayCommand::Quit) => {
                            let _ = cx.update(|cx| cx.quit());
                            break;
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
                        Err(_) => {}
                    }
                    if let Some((hotkey_x, hotkey_y)) = expander_loop.take_launcher_ping() {
                        if let Some(old) = launcher_window.take() {
                            let _ = old.update(cx, |_, window, _| window.remove_window());
                        }
                        let (launch_lang, launch_accent) = handle
                            .update(cx, |this, _, _| {
                                (this.language().to_string(), this.accent())
                            })
                            .unwrap_or_else(|_| ("en".to_string(), 0));
                        let opened = cx.update(|cx| {
                            launcher::open_launcher_window(
                                cx,
                                Arc::clone(&expander_loop),
                                &launch_lang,
                                launch_accent,
                                hotkey_x,
                                hotkey_y,
                            )
                        });
                        launcher_window = opened.await.ok();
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
