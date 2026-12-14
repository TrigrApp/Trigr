//! Windows platform integration: HKCU Run-key autostart and single-instance
//! guard. Ported from the 0.1.x Tauri backend (`legacy/src-tauri/src/lib.rs`).

use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE},
    System::{
        Registry::{
            HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegCreateKeyExA,
            RegSetValueExA,
        },
        Threading::CreateMutexA,
    },
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "trigr";

/// Register `"<exe>" --autostart` under HKCU\...\Run so trigr starts with
/// Windows, minimized to tray (the `--autostart` flag hides the window).
pub fn enable_autostart() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let value = format!("\"{}\" --autostart", exe.display());
    let Ok(cvalue) = std::ffi::CString::new(value) else {
        return;
    };
    let mut key: *mut core::ffi::c_void = core::ptr::null_mut();
    unsafe {
        if RegCreateKeyExA(
            HKEY_CURRENT_USER,
            RUN_KEY.as_ptr(),
            0,
            core::ptr::null(),
            0,
            KEY_SET_VALUE,
            0 as *const _,
            &mut key,
            core::ptr::null_mut(),
        ) == ERROR_SUCCESS
        {
            RegSetValueExA(
                key,
                VALUE_NAME.as_ptr(),
                0,
                REG_SZ,
                cvalue.as_ptr() as _,
                (cvalue.count_bytes() + 1) as _,
            );
            RegCloseKey(key);
        }
    }
}

/// Best-effort: remove the Run-key value (kept for completeness/uninstall).
pub fn disable_autostart() {
    use windows_sys::Win32::System::Registry::{RegDeleteValueA, RegOpenKeyExA};
    let mut key: *mut core::ffi::c_void = core::ptr::null_mut();
    unsafe {
        if RegOpenKeyExA(HKEY_CURRENT_USER, RUN_KEY.as_ptr(), 0, KEY_SET_VALUE, &mut key)
            == ERROR_SUCCESS
        {
            let _ = RegDeleteValueA(key, VALUE_NAME.as_ptr());
            RegCloseKey(key);
        }
    }
}

/// Named-mutex single-instance guard. Returns false when another instance
/// already holds it (the existing instance will show its window via tray).
pub fn acquire_single_instance() -> bool {
    let name = c"Local\\trigr-single-instance";
    let mut handle: HANDLE = core::ptr::null_mut();
    let created = unsafe { CreateMutexA(0 as *const _, 0, name.as_ptr() as _) };
    if !created.is_null() {
        handle = created;
    }
    let exists = unsafe { windows_sys::Win32::Foundation::GetLastError() };
    handle != core::ptr::null_mut() && exists != ERROR_ALREADY_EXISTS
}
