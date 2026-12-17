use gpui::Window;
use raw_window_handle::RawWindowHandle;
use std::sync::mpsc;
use std::sync::OnceLock;
use tray_icon::{
    TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsIconic, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
};

use crate::i18n::t;
use crate::tray_rgba::{TRAY_RGBA_32, TRAY_RGBA_64};

pub enum TrayCommand {
    Show,
    StartMenu,
    Quit,
}

pub type TraySender = mpsc::Sender<TrayCommand>;

static LABEL_SYNC: OnceLock<mpsc::Sender<bool>> = OnceLock::new();

pub fn init_label_sync(tx: mpsc::Sender<bool>) {
    let _ = LABEL_SYNC.set(tx);
}

pub fn sync_start_menu_item(present: bool) {
    if let Some(tx) = LABEL_SYNC.get() {
        let _ = tx.send(present);
    }
}

pub fn start_menu_label(present: bool, lang: &str) -> String {
    if present {
        t(lang, "tray.startmenu_remove")
    } else {
        t(lang, "tray.startmenu_add")
    }
}

pub fn build_tray(
    start_menu_present: bool,
    lang: &str,
) -> Result<(TrayIcon, MenuItem), Box<dyn std::error::Error>> {
    let menu = Menu::new();
    let show_item = MenuItem::with_id("show", "Show Trigr", true, None);
    let start_menu_item = MenuItem::with_id(
        "start-menu",
        start_menu_label(start_menu_present, lang),
        true,
        None,
    );
    let quit_item = MenuItem::with_id("quit", "Quit Trigr", true, None);
    menu.append_items(&[&show_item, &start_menu_item, &quit_item])?;

    let icon = tray_icon::Icon::from_rgba(TRAY_RGBA_64.to_vec(), 64, 64)
        .or_else(|_| tray_icon::Icon::from_rgba(TRAY_RGBA_32.to_vec(), 32, 32))?;

    let tray = TrayIconBuilder::new()
        .with_id("trigr-tray")
        .with_menu(Box::new(menu))
        .with_tooltip("Trigr keeps running in the tray")
        .with_icon(icon)
        .build()?;

    Ok((tray, start_menu_item))
}

pub fn forward_menu_events(tx: TraySender) {
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        for ev in rx.iter() {
            match ev.id.0.as_str() {
                "show" => {
                    let _ = tx.send(TrayCommand::Show);
                }
                "start-menu" => {
                    let _ = tx.send(TrayCommand::StartMenu);
                }
                "quit" => {
                    let _ = tx.send(TrayCommand::Quit);
                    return;
                }
                _ => {}
            }
        }
    });
}

fn hwnd_of(window: &Window) -> Option<isize> {
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

pub fn hide_window_to_tray(window: &Window) {
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            ShowWindow(hwnd as _, SW_HIDE);
        }
    }
}

pub fn show_window_from_tray(window: &mut Window) {
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            if IsIconic(hwnd as _) != 0 {
                ShowWindow(hwnd as _, SW_RESTORE);
            }
            ShowWindow(hwnd as _, SW_SHOW);
        }
    }
    window.activate_window();
    window.refresh();
}
