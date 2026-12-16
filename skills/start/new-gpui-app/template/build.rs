//! Windows: puts the icon (Resources/AppIcon.ico, from `cargo xtask icons`)
//! into the .exe, so Explorer, the taskbar, and Alt-Tab show it.
//! macOS and Linux need nothing here.
fn main() {
    println!("cargo:rerun-if-changed=Resources/AppIcon.ico");
    #[cfg(windows)]
    if std::path::Path::new("Resources/AppIcon.ico").exists() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("Resources/AppIcon.ico");
        resource.compile().expect("compile the Windows resource");
    }
}
