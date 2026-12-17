use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

const LNK_FILE: &str = "Trigr.lnk";
const LEGACY_LNK_FILE: &str = "trigr.lnk";
const SHORTCUT_DESCRIPTION: &str = "Trigr text expander";
const START_MENU_RELATIVE: [&str; 5] = ["Microsoft", "Windows", "Start Menu", "Programs", LNK_FILE];
const DESKTOP_RELATIVE: [&str; 2] = ["Desktop", LNK_FILE];
const SHELL_FOLDERS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";
const DESKTOP_VALUE: &str = "Desktop";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShortcutSite {
    StartMenu,
    Desktop,
}

#[derive(Clone, Copy, Debug)]
pub struct IntegrationStatus {
    pub start_menu: bool,
    pub desktop: bool,
}

pub fn start_menu_lnk(appdata_base: &Path) -> PathBuf {
    relative_path(appdata_base, &START_MENU_RELATIVE)
}

pub fn desktop_lnk(user_profile_base: &Path) -> PathBuf {
    relative_path(user_profile_base, &DESKTOP_RELATIVE)
}

fn relative_path(base: &Path, parts: &[&str]) -> PathBuf {
    parts.iter().fold(base.to_path_buf(), |acc, part| acc.join(part))
}

fn legacy_lnk(lnk: &Path) -> PathBuf {
    lnk.with_file_name(LEGACY_LNK_FILE)
}

fn legacy_separate(lnk: &Path) -> Option<PathBuf> {
    let real = std::fs::canonicalize(legacy_lnk(lnk)).ok()?;
    let name = real.file_name()?.to_string_lossy();
    if name == LEGACY_LNK_FILE {
        Some(real)
    } else {
        None
    }
}

pub fn lnk_present(lnk: &Path) -> bool {
    lnk.is_file() || legacy_lnk(lnk).is_file()
}

pub fn create_shortcut(lnk: &Path, target_exe: &Path) -> Result<(), String> {
    if let Some(parent) = lnk.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("could not prepare {}: {e}", parent.display()))?;
    }
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath = {}; $s.WorkingDirectory = {}; $s.Description = {}; $s.Save()",
        single_quoted(&lnk.to_string_lossy()),
        single_quoted(&target_exe.to_string_lossy()),
        single_quoted(&target_exe.parent().map(|dir| dir.to_string_lossy()).unwrap_or_default()),
        single_quoted(SHORTCUT_DESCRIPTION),
    );
    run_powershell(&script)?;
    if !lnk_present(lnk) {
        return Err(format!("shortcut was not written: {}", lnk.display()));
    }
    if let Some(legacy) = legacy_separate(lnk) {
        let _ = std::fs::remove_file(legacy);
    }
    Ok(())
}

pub fn remove_shortcut(lnk: &Path) -> Result<(), String> {
    let mut targets = vec![lnk.to_path_buf()];
    if let Some(legacy) = legacy_separate(lnk) {
        targets.push(legacy);
    }
    let mut first_error: Option<std::io::Error> = None;
    for path in targets {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    match first_error {
        Some(e) => Err(format!("could not remove {}: {e}", lnk.display())),
        None => Ok(()),
    }
}

pub fn current_status() -> IntegrationStatus {
    let appdata = start_menu_base();
    let desktop = desktop_base();
    IntegrationStatus {
        start_menu: lnk_present(&start_menu_lnk(&appdata)),
        desktop: lnk_present(&desktop_lnk(&desktop)),
    }
}

pub fn apply_site(site: ShortcutSite, want_present: bool) -> Result<(), String> {
    let lnk = site_lnk(site)?;
    if want_present {
        create_shortcut(&lnk, &current_exe()?)
    } else {
        remove_shortcut(&lnk)
    }
}

pub fn toggle_site(site: ShortcutSite) -> Result<bool, String> {
    let lnk = site_lnk(site)?;
    if lnk_present(&lnk) {
        remove_shortcut(&lnk).map(|()| false)
    } else {
        create_shortcut(&lnk, &current_exe()?).map(|()| true)
    }
}

pub fn add_all() -> Result<(), String> {
    let mut first_error: Option<String> = None;
    for site in [ShortcutSite::StartMenu, ShortcutSite::Desktop] {
        if let Err(e) = apply_site(site, true) {
            first_error = first_error.or(Some(e));
        }
    }
    match first_error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

pub fn site_lnk(site: ShortcutSite) -> Result<PathBuf, String> {
    match site {
        ShortcutSite::StartMenu => Ok(start_menu_lnk(&start_menu_base())),
        ShortcutSite::Desktop => Ok(desktop_lnk(&desktop_base())),
    }
}

pub fn start_menu_base() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        return appdata;
    }
    home_dir()
        .map(|home| home.join("AppData").join("Roaming"))
        .unwrap_or_default()
}

pub fn desktop_base() -> PathBuf {
    if let Some(dir) = registry_desktop_dir() {
        return dir;
    }
    home_dir()
        .map(|home| home.join("Desktop"))
        .unwrap_or_else(|| PathBuf::from("Desktop"))
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(PathBuf::from)
}

fn registry_desktop_dir() -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_EXPAND_SZ, REG_SZ, RegCloseKey, RegOpenKeyExA,
        RegQueryValueExA,
    };

    let mut key: *mut core::ffi::c_void = core::ptr::null_mut();
    let opened = unsafe {
        RegOpenKeyExA(
            HKEY_CURRENT_USER,
            SHELL_FOLDERS_KEY.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut key,
        )
    };
    if opened != 0 || key.is_null() {
        return None;
    }
    let mut buf = [0u8; 1024];
    let mut len: u32 = buf.len() as u32;
    let mut kind: u32 = 0;
    let read = unsafe {
        RegQueryValueExA(
            key,
            DESKTOP_VALUE.as_ptr(),
            core::ptr::null(),
            &mut kind,
            buf.as_mut_ptr(),
            &mut len,
        )
    };
    unsafe { RegCloseKey(key) };
    if read != 0 {
        return None;
    }
    if kind != REG_SZ && kind != REG_EXPAND_SZ {
        return None;
    }
    let used = (len as usize).min(buf.len());
    let text = String::from_utf8_lossy(&buf[..used]);
    let text = text.trim_end_matches('\0').trim();
    if text.is_empty() || text.contains('%') {
        return None;
    }
    let dir = PathBuf::from(text);
    dir.is_dir().then_some(dir)
}

fn current_exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("could not locate the running exe: {e}"))
}

fn run_powershell(script: &str) -> Result<(), String> {
    let mut cmd = Command::new("powershell.exe");
    cmd.arg("-NoProfile").arg("-Command").arg(script);
    apply_no_window(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("powershell could not start: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "powershell failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(windows)]
fn apply_no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn apply_no_window(_cmd: &mut Command) {}

fn single_quoted(raw: &str) -> String {
    format!("'{}'", raw.replace('\'', "''"))
}

#[cfg(test)]
mod shortcut_tests {
    use super::*;

    fn unique_base(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("trigr-{tag}-{}", std::process::id()))
    }

    fn assert_lnk_name(lnk: &Path) {
        assert_eq!(lnk.file_name(), Some(std::ffi::OsStr::new(LNK_FILE)));
    }

    #[test]
    fn start_menu_lnk_lands_inside_programs() {
        let appdata_base = PathBuf::from("C:").join("fake-appdata");
        let lnk = start_menu_lnk(&appdata_base);
        assert_eq!(
            lnk,
            appdata_base
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join(LNK_FILE)
        );
        assert_lnk_name(&lnk);
        let listed: Vec<std::ffi::OsString> = lnk
            .components()
            .map(|c| c.as_os_str().to_os_string())
            .collect();
        assert!(listed.contains(&"Start Menu".into()));
        assert!(listed.contains(&"Programs".into()));
    }

    #[test]
    fn desktop_lnk_lands_inside_desktop() {
        let home_base = PathBuf::from("C:").join("fake-home");
        let lnk = desktop_lnk(&home_base);
        assert_eq!(lnk, home_base.join("Desktop").join(LNK_FILE));
        assert_lnk_name(&lnk);
    }

    #[test]
    fn presence_tracks_files_appearing_and_disappearing() {
        let base = unique_base("presence");
        let programs = base.join("Microsoft").join("Windows").join("Start Menu").join("Programs");
        std::fs::create_dir_all(&programs).unwrap();
        std::fs::create_dir_all(base.join("Desktop")).unwrap();
        let start_menu = start_menu_lnk(&base);
        let desktop = desktop_lnk(&base);

        assert!(!lnk_present(&start_menu));
        assert!(!lnk_present(&desktop));

        std::fs::write(&start_menu, b"lnk").unwrap();
        assert!(lnk_present(&start_menu));
        assert!(!lnk_present(&desktop));

        std::fs::write(&desktop, b"lnk").unwrap();
        assert!(lnk_present(&desktop));

        std::fs::remove_file(&start_menu).unwrap();
        assert!(!lnk_present(&start_menu));
        assert!(lnk_present(&desktop));

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn remove_missing_lnk_counts_as_removed() {
        let base = unique_base("remove-missing");
        std::fs::create_dir_all(&base).unwrap();
        remove_shortcut(&base.join("absent.lnk")).unwrap();
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn powershell_creates_a_real_lnk_then_removal_unwinds_it() {
        let base = unique_base("powershell");
        let lnk = desktop_lnk(&base);
        let target_exe = std::env::current_exe().unwrap();

        create_shortcut(&lnk, &target_exe).unwrap();
        assert!(lnk_present(&lnk));
        let head = std::fs::read(&lnk).unwrap();
        assert!(head.starts_with(&[0x4c, 0x00, 0x00, 0x00]));

        remove_shortcut(&lnk).unwrap();
        assert!(!lnk_present(&lnk));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn create_shortcut_survives_paths_with_spaces() {
        let base = unique_base("spaces").join("some spaced home");
        let lnk = desktop_lnk(&base);
        let target_exe = std::env::current_exe().unwrap();

        create_shortcut(&lnk, &target_exe).unwrap();
        assert!(lnk_present(&lnk));
        remove_shortcut(&lnk).unwrap();
        assert!(!lnk_present(&lnk));
        std::fs::remove_dir_all(unique_base("spaces")).unwrap();
    }
}
