//! Build script: embed `assets/generated/trigr.ico` as the exe/taskbar icon
//! (Shell taskbar, Explorer, window titlebar) via the winresource crate.
//! Only runs on Windows; other targets build without resources.

fn main() {
    if !cfg!(target_os = "windows") {
        return;
    }

    // rc.exe resolves the ICON path relative to the generated .rc file
    // (OUT_DIR), so pass an absolute crate-root path.
    let crate_root = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR set by cargo");
    let icon = format!("{}\\assets\\generated\\trigr.ico", crate_root.replace('/', "\\"));

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&icon);
    res.compile().expect("failed to embed app icon (winresource)");

    println!("cargo:rerun-if-changed=assets/generated/trigr.ico");
}
