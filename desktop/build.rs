fn main() {
    if !cfg!(target_os = "windows") {
        return;
    }

    let crate_root = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR set by cargo");
    let icon = format!("{}\\assets\\generated\\trigr.ico", crate_root.replace('/', "\\"));

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&icon);
    res.compile().expect("failed to embed app icon (winresource)");

    println!("cargo:rerun-if-changed=assets/generated/trigr.ico");
}
