//! System tray (tray-icon 0.28) + close-to-tray window behavior.
//!
//! Threading model (win32 message queues are per-thread):
//! - The tray's hidden message window is created on the gpui MAIN thread
//!   (`build_tray` runs inside `application().run`), so tray clicks/menu
//!   events are dispatched while gpui pumps messages there.
//! - muda delivers menu clicks through its global channel; a helper thread
//!   blocks on `MenuEvent::receiver()` and forwards Show/Quit into a std
//!   mpsc that the app consumes on the main thread (`loop_tray_commands`),
//!   where it is safe to touch the window.
//! - Closing the window HIDES it (win32 `ShowWindow(SW_HIDE)` on the HWND
//!   taken from gpui's `HasWindowHandle`) instead of closing it, matching
//!   the legacy close-to-tray behavior so expansion keeps running. Quit is
//!   only via the tray menu.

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

/// Build the tray icon + Show/Quit menu. MUST be called on the main thread
/// (see module docs). The returned `TrayIcon` must be kept alive — dropping
/// it removes the icon — so the caller leaks it for the app lifetime.
pub fn build_tray() -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    let show_item = MenuItem::with_id("show", "Show trigr", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit trigr", true, None);
    menu.append_items(&[&show_item, &quit_item])?;

    // Prefer the 64px raster when the shell wants a larger icon; tray-icon
    // scales down cleanly (RGBA pre-multiplied as generated).
    let icon = tray_icon::Icon::from_rgba(TRAY_RGBA_64.to_vec(), 64, 64)
        .or_else(|_| tray_icon::Icon::from_rgba(TRAY_RGBA_32.to_vec(), 32, 32))?;

    Ok(TrayIconBuilder::new()
        .with_id("trigr-tray")
        .with_menu(Box::new(menu))
        .with_tooltip("trigr — text expander keeps running in the tray")
        .with_icon(icon)
        .build()?)
}

/// Drain muda's global menu-event channel into `tx` (blocking helper thread).
pub fn forward_menu_events(tx: TraySender) {
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        for ev in rx.iter() {
            match ev.id.0.as_str() {
                "show" => {
                    let _ = tx.send(TrayCommand::Show);
                }
                "quit" => {
                    // Settings are saved on every change; a plain quit is safe.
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

/// Hide the window to the tray (win32 SW_HIDE — no taskbar button, window
/// object stays alive so gpui keeps rendering state and the engine runs).
pub fn hide_window_to_tray(window: &Window) {
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            ShowWindow(hwnd as _, SW_HIDE);
        }
    }
}

/// Restore + focus the window from the tray (main thread).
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
    // The window may have been hidden for a while: make sure pending state
    // (flash timers, selections) repaints freshly.
    window.refresh();
}
