use std::sync::{
    atomic::{AtomicBool, Ordering},
    RwLock,
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
};

static QUIET_ENABLED: AtomicBool = AtomicBool::new(false);
static QUIET_APPS: RwLock<Vec<String>> = RwLock::new(Vec::new());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningApp {
    pub exe: String,
    pub title: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunningAppScan {
    pub apps: Vec<RunningApp>,
    pub hidden_quiet: usize,
}

pub fn list_running_apps() -> RunningAppScan {
    let rows = visible_window_rows();
    fold_running_apps(rows, &quiet_apps())
}

fn visible_window_rows() -> Vec<(String, String, String, u32)> {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible,
    };

    unsafe extern "system" fn on_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let rows = &mut *(lparam as *mut Vec<(u32, String)>);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd) as usize;
        if len == 0 {
            return 1;
        }
        let mut buf = vec![0u16; len + 1];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), (len + 1) as i32);
        if copied == 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..copied as usize]);
        if title.trim().is_empty() {
            return 1;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return 1;
        }
        rows.push((pid, title));
        1
    }

    unsafe {
        let mut found: Vec<(u32, String)> = Vec::new();
        if EnumWindows(Some(on_window), &mut found as *mut _ as LPARAM) == 0 {
            return Vec::new();
        }
        let own_pid = std::process::id();
        let mut exes: Vec<(u32, String)> = Vec::new();
        let mut rows: Vec<(String, String, String, u32)> = Vec::new();
        for (pid, title) in found {
            if pid == own_pid {
                continue;
            }
            let (exe, path) = match exes.iter().find(|(seen, _)| *seen == pid) {
                Some((_, exe)) => (exe.clone(), String::new()),
                None => match exe_paths_of_process(pid) {
                    Some(paths) => {
                        exes.push((pid, paths.0.clone()));
                        paths
                    }
                    None => continue,
                },
            };
            rows.push((exe, title, path, pid));
        }
        rows
    }
}

fn exe_paths_of_process(pid: u32) -> Option<(String, String)> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let name = image_file_name(&full)?;
        Some((name, full))
    }
}

pub fn exe_of_process(pid: u32) -> Option<String> {
    exe_paths_of_process(pid).map(|(name, _)| name)
}

pub fn fold_running_apps(
    rows: Vec<(String, String, String, u32)>,
    already_quiet: &[String],
) -> RunningAppScan {
    let mut scan = RunningAppScan::default();
    let mut quiet_seen: Vec<String> = Vec::new();
    for (exe, title, path, _pid) in rows {
        let exe = quiet_name(&exe);
        if exe.is_empty() || title.trim().is_empty() {
            continue;
        }
        if quiet_matches(already_quiet, &exe) {
            if !quiet_seen.contains(&exe) {
                quiet_seen.push(exe);
            }
            continue;
        }
        if let Some(known) = scan.apps.iter_mut().find(|app| app.exe == exe) {
            if known.title.is_empty() && !title.is_empty() {
                known.title = title;
            }
            if known.path.is_empty() && !path.is_empty() {
                known.path = path;
            }
            continue;
        }
        scan.apps.push(RunningApp { exe, title, path });
    }
    scan.apps.sort_by(|a, b| a.exe.cmp(&b.exe));
    scan.hidden_quiet = quiet_seen.len();
    scan
}

pub fn set_quiet_enabled(on: bool) {
    QUIET_ENABLED.store(on, Ordering::SeqCst);
}

pub fn quiet_enabled() -> bool {
    QUIET_ENABLED.load(Ordering::SeqCst)
}

pub fn set_quiet_apps(list: &[String]) {
    *QUIET_APPS.write().unwrap() = normalize_quiet_list(list);
}

pub fn quiet_apps() -> Vec<String> {
    QUIET_APPS.read().unwrap().clone()
}

pub fn normalize_quiet_list(list: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in list {
        let name = quiet_name(raw);
        if name.is_empty() || out.contains(&name) {
            continue;
        }
        out.push(name);
    }
    out
}

pub fn quiet_name(raw: &str) -> String {
    raw.trim().to_lowercase()
}

pub fn quiet_matches(list: &[String], exe: &str) -> bool {
    list.iter().any(|entry| *entry == exe.to_lowercase())
}

pub fn is_foreground_self() -> bool {
    let Some(exe) = current_foreground_exe() else {
        return false;
    };
    let Ok(self_exe) = std::env::current_exe() else {
        return false;
    };
    let self_text = self_exe.to_string_lossy().to_lowercase();
    let self_name = self_text.rsplit(['\\', '/']).next().unwrap_or("").to_string();
    exe == self_name || exe == self_text
}

pub fn is_foreground_quiet() -> bool {
    if is_foreground_self() {
        return true;
    }
    if !quiet_enabled() {
        return false;
    }
    let apps = quiet_apps();
    if apps.is_empty() {
        return false;
    }
    let Some(exe) = current_foreground_exe() else {
        return false;
    };
    quiet_matches(&apps, &exe)
}

pub fn current_foreground_exe() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            buf.as_mut_ptr(),
            &mut len,
        );
        CloseHandle(handle);
        if ok == 0 || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        image_file_name(&full)
    }
}

fn image_file_name(path: &str) -> Option<String> {
    let lowered = path.to_lowercase();
    let start = lowered
        .rfind('\\')
        .map(|i| i + 1)
        .unwrap_or(0);
    let name = lowered[start..].trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_trims_lowercases_and_dedupes() {
        let list = normalize_quiet_list(&[
            " Notepad.EXE ".to_string(),
            "notepad.exe".to_string(),
            String::new(),
            "  ".to_string(),
            " Code.exe ".to_string(),
        ]);
        assert_eq!(list, vec!["notepad.exe", "code.exe"]);
    }

    #[test]
    fn quiet_matches_is_case_insensitive() {
        let list = vec!["notepad.exe".to_string()];
        assert!(quiet_matches(&list, "Notepad.EXE"));
        assert!(!quiet_matches(&list, "code.exe"));
    }

    #[test]
    fn keep_exe_suffix_in_the_stored_name() {
        assert_eq!(quiet_name(" notepad.exe "), "notepad.exe");
        assert_eq!(quiet_name("  CODE "), "code");
    }

    #[test]
    fn image_file_name_takes_the_last_segment() {
        assert_eq!(
            image_file_name("C:\\Program Files\\Sublime\\sublime_text.EXE"),
            Some("sublime_text.exe".to_string())
        );
        assert_eq!(image_file_name("plain.exe"), Some("plain.exe".to_string()));
        assert_eq!(image_file_name("C:\\dir\\"), None);
    }

    #[test]
    fn running_apps_fold_dedupes_hides_quiet_and_sorts() {
        set_quiet_apps(&[" old.exe ".to_string()]);
        let scan = fold_running_apps(
            vec![
                ("app.exe".to_string(), "Editor".to_string(), String::new(), 1),
                ("APP.EXE".to_string(), "Editor 2".to_string(), "C:\\edit.exe".to_string(), 1),
                ("old.exe".to_string(), "Old window".to_string(), String::new(), 2),
                ("OLD.EXE".to_string(), "Other old".to_string(), String::new(), 3),
                ("zip.exe".to_string(), "Zipped".to_string(), String::new(), 4),
                ("boring.exe".to_string(), String::new(), String::new(), 5),
            ],
            &quiet_apps(),
        );
        assert_eq!(
            scan.apps,
            vec![
                RunningApp {
                    exe: "app.exe".to_string(),
                    title: "Editor".to_string(),
                    path: "C:\\edit.exe".to_string(),
                },
                RunningApp {
                    exe: "zip.exe".to_string(),
                    title: "Zipped".to_string(),
                    path: String::new(),
                },
            ]
        );
        assert_eq!(scan.hidden_quiet, 1);
    }

    #[test]
    fn running_apps_scan_reports_real_windows_sanely() {
        set_quiet_apps(&[]);
        let scan = list_running_apps();
        let mut seen: Vec<&str> = Vec::new();
        for app in &scan.apps {
            assert!(!app.exe.is_empty(), "exe names are never blank");
            assert_eq!(
                app.exe.to_lowercase(),
                app.exe,
                "exe names are stored folded, got {app:?}"
            );
            assert!(!seen.contains(&app.exe.as_str()), "exe {app:?} is duplicated");
            seen.push(&app.exe);
        }
        assert!(scan.hidden_quiet == 0, "nothing can be hidden with an empty quiet list");
    }
}
