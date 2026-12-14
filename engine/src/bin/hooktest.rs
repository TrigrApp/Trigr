//! Engine-only hook harness — NO GPUI. Reveals whether the low-level hook
//! survives without a window framework: run this, then fire the selftest
//! injections, and watch stdout (TRIGR_DEBUG=1 must be set).
//!
//!   TRIGR_DEBUG=1 cargo run --release -p trigr-engine --bin hooktest
//!
//! Uses a throwaway data dir; never touches real user data.

use std::path::PathBuf;
use std::time::Duration;
use trigr_engine::{Expander, PackageManager, TriggerManager};

fn main() {
    // Real user data can be exercised with TRIGR_DATA_DIR=%APPDATA%\com.rubik.trigr
    let dir = std::env::var_os("TRIGR_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("trigr-hooktest-data"));
    std::fs::create_dir_all(&dir).unwrap();
    println!("hooktest: data dir = {}", dir.display());

    let manager = TriggerManager::new(dir.clone());
    let packages_dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../legacy/src-tauri/src/packages");
    let package_mgr = PackageManager::new(dir.clone(), packages_dir);

    let expander = Expander::start(manager, package_mgr);
    println!(
        "hooktest: engine armed (ender '{}'); waiting 45s for keystrokes...",
        expander.ender()
    );
    std::thread::sleep(Duration::from_secs(45));
    println!("hooktest: done");
}
