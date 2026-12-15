use gpui::Window;
use raw_window_handle::RawWindowHandle;
use std::sync::mpsc;
use tray_icon::{
    TrayIcon, TrayIconBuilder,
    menu::{Menu, MenuEvent, MenuItem},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IsIconic, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW,
};

use crate::tray_rgba::{TRAY_RGBA_32, TRAY_RGBA_64};

pub enum TrayCommand {
    Show,
    Quit,
}

pub type TraySender = mpsc::Sender<TrayCommand>;

pub fn build_tray() -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    let show_item = MenuItem::with_id("show", "Show trigr", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit trigr", true, None);
    menu.append_items(&[&show_item, &quit_item])?;

    let icon = tray_icon::Icon::from_rgba(TRAY_RGBA_64.to_vec(), 64, 64)
        .or_else(|_| tray_icon::Icon::from_rgba(TRAY_RGBA_32.to_vec(), 32, 32))?;

    Ok(TrayIconBuilder::new()
        .with_id("trigr-tray")
        .with_menu(Box::new(menu))
        .with_tooltip("trigr — text expander keeps running in the tray")
        .with_icon(icon)
        .build()?)
}

pub fn forward_menu_events(tx: TraySender) {
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        for ev in rx.iter() {
            match ev.id.0.as_str() {
                "show" => {
                    let _ = tx.send(TrayCommand::Show);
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
