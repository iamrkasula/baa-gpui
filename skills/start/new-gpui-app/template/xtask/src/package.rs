//! `cargo xtask build [--debug] [--open]`: builds the app and installs it the
//! way this platform expects.
//!   macOS   ~/Applications/__APP_NAME__.app, signed with your Apple Development
//!           certificate when you have one, else ad hoc
//!   Windows %LOCALAPPDATA%\Programs\__APP_NAME__\__APP_NAME__.exe and a Start menu shortcut
//!   Linux   ~/.local/bin/__APP_NAME__, a .desktop entry, and the icon
use crate::{CLI, NAME, cargo_build, cargo_build_bin, icons};
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub fn run(args: &[String]) -> Result<i32> {
    let release = !args.iter().any(|arg| arg == "--debug");
    let open = args.iter().any(|arg| arg == "--open");
    if icons::stale() {
        icons::run()?;
    }
    let bin = cargo_build(release, &[])?;
    let installed = install(&bin)?;
    if let Some(cli) = CLI {
        // "agent-cli" in target/: macOS and Windows ignore case, so "tasks"
        // would overwrite "Tasks". Installed under the CLI's own name.
        let cli_bin = cargo_build_bin("agent-cli", release, &[])?;
        install_cli(cli, &cli_bin, &installed)?;
    }
    if open {
        relaunch(&installed)?;
    }
    Ok(0)
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| ".".into())
}

#[cfg(target_os = "macos")]
fn install(bin: &Path) -> Result<PathBuf> {
    let app = home().join("Applications").join(format!("{NAME}.app"));
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(app.join("Contents/MacOS"))?;
    std::fs::create_dir_all(app.join("Contents/Resources"))?;
    std::fs::copy(bin, app.join("Contents/MacOS").join(NAME))?;
    let build = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs() / 60;
    let plist = std::fs::read_to_string(crate::repo().join("Info.plist.in"))?.replace("__BUILD__", &build.to_string());
    std::fs::write(app.join("Contents/Info.plist"), plist)?;
    for file in ["Assets.car", "AppIcon.icns"] {
        let from = crate::repo().join("Resources").join(file);
        if from.exists() {
            std::fs::copy(from, app.join("Contents/Resources").join(file))?;
        }
    }
    let _ = Command::new("xattr").arg("-cr").arg(&app).status();
    let identity = std::env::var("SIGN_IDENTITY").ok().filter(|id| !id.is_empty()).or_else(development_identity).unwrap_or_else(|| "-".into());
    let status = Command::new("codesign").args(["--force", "--sign", &identity]).arg(&app).stderr(Stdio::null()).status()?;
    anyhow::ensure!(status.success(), "codesign failed");
    println!("installed {} (signed: {identity})", app.display());
    Ok(app)
}

/// The first "Apple Development" certificate (Xcode > Settings > Accounts).
#[cfg(target_os = "macos")]
fn development_identity() -> Option<String> {
    let output = Command::new("security").args(["find-identity", "-v", "-p", "codesigning"]).output().ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.split('"').nth(1).filter(|name| name.starts_with("Apple Development:")).map(str::to_string))
}

#[cfg(target_os = "windows")]
fn install(bin: &Path) -> Result<PathBuf> {
    use anyhow::Context as _;
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).context("LOCALAPPDATA is not set")?;
    let folder = local.join("Programs").join(NAME);
    std::fs::create_dir_all(&folder)?;
    let exe = folder.join(format!("{NAME}.exe"));
    // A running copy locks the file: quit it first.
    let _ = Command::new("taskkill").args(["/IM", &format!("{NAME}.exe"), "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    std::thread::sleep(std::time::Duration::from_millis(300));
    std::fs::copy(bin, &exe).with_context(|| format!("copy to {}", exe.display()))?;
    // A Start menu shortcut, so Windows Search finds the app.
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from).context("APPDATA is not set")?;
    let link = appdata.join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{NAME}.lnk"));
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath = '{}'; $s.WorkingDirectory = '{}'; $s.Save()",
        link.display(),
        exe.display(),
        folder.display()
    );
    let _ = Command::new("powershell").args(["-NoProfile", "-Command", &script]).status();
    println!("installed {} (Start menu: {NAME})", exe.display());
    Ok(exe)
}

#[cfg(target_os = "linux")]
fn install(bin: &Path) -> Result<PathBuf> {
    use crate::BUNDLE_ID;
    let home = home();
    let bin_dir = home.join(".local/bin");
    let apps = home.join(".local/share/applications");
    let icons = home.join(".local/share/icons/hicolor/512x512/apps");
    for dir in [&bin_dir, &apps, &icons] {
        std::fs::create_dir_all(dir)?;
    }
    let exe = bin_dir.join(NAME);
    // Replace, not overwrite: a running copy keeps its old file.
    let _ = std::fs::remove_file(&exe);
    std::fs::copy(bin, &exe)?;
    let icon = crate::repo().join("Resources/AppIcon.png");
    if icon.exists() {
        std::fs::copy(icon, icons.join(format!("{BUNDLE_ID}.png")))?;
    }
    // StartupWMClass matches the window's app_id (ui/main_window.rs), so the
    // dock and task switcher show this entry's name and icon.
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName={NAME}\nExec={}\nIcon={BUNDLE_ID}\nStartupWMClass={BUNDLE_ID}\nCategories=Utility;\nTerminal=false\n",
        exe.display()
    );
    std::fs::write(apps.join(format!("{BUNDLE_ID}.desktop")), entry)?;
    let _ = Command::new("update-desktop-database").arg(&apps).stderr(Stdio::null()).status();
    println!("installed {} and {BUNDLE_ID}.desktop", exe.display());
    Ok(exe)
}

/// The agent CLI goes next to the app binary (it starts the app from there),
/// and onto PATH.
#[cfg(target_os = "macos")]
fn install_cli(cli: &str, bin: &Path, app: &Path) -> Result<()> {
    let inside = app.join("Contents/MacOS/agent-cli");
    std::fs::copy(bin, &inside)?;
    // Copying into the bundle changed it: sign again.
    let identity = std::env::var("SIGN_IDENTITY").ok().filter(|id| !id.is_empty()).or_else(development_identity).unwrap_or_else(|| "-".into());
    Command::new("codesign").args(["--force", "--sign", &identity]).arg(app).stderr(Stdio::null()).status()?;
    let link = home().join(".local/bin").join(cli);
    std::fs::create_dir_all(link.parent().unwrap())?;
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&inside, &link)?;
    println!("installed the CLI: {} (make sure ~/.local/bin is on PATH)", link.display());
    Ok(())
}

#[cfg(target_os = "linux")]
fn install_cli(cli: &str, bin: &Path, exe: &Path) -> Result<()> {
    let target = exe.with_file_name(cli);
    let _ = std::fs::remove_file(&target);
    std::fs::copy(bin, &target)?;
    println!("installed the CLI: {} (make sure ~/.local/bin is on PATH)", target.display());
    Ok(())
}

#[cfg(target_os = "windows")]
fn install_cli(cli: &str, bin: &Path, exe: &Path) -> Result<()> {
    // Its own folder: Windows ignores case, so tasks.exe would be Tasks.exe.
    let folder = exe.parent().expect("the app has a folder").join("bin");
    std::fs::create_dir_all(&folder)?;
    std::fs::copy(bin, folder.join(format!("{cli}.exe")))?;
    // Put that folder on the user's PATH once, so `<cli>` works in new terminals.
    let script = format!(
        "$p = [Environment]::GetEnvironmentVariable('Path', 'User'); if (-not ($p -split ';' -contains '{0}')) {{ [Environment]::SetEnvironmentVariable('Path', ($p.TrimEnd(';') + ';{0}'), 'User') }}",
        folder.display()
    );
    let _ = Command::new("powershell").args(["-NoProfile", "-Command", &script]).status();
    println!("installed the CLI: {} (on PATH in new terminals)", folder.join(format!("{cli}.exe")).display());
    Ok(())
}

/// Quits the running copy and opens the new one, detached from this terminal.
fn relaunch(installed: &Path) -> Result<()> {
    if cfg!(target_os = "macos") {
        let _ = Command::new("osascript").args(["-e", &format!("quit app \"{NAME}\"")]).stderr(Stdio::null()).status();
        std::thread::sleep(std::time::Duration::from_millis(500));
        Command::new("open").arg(installed).status()?;
    } else {
        if cfg!(target_os = "linux") {
            let _ = Command::new("pkill").args(["-x", NAME]).status();
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        Command::new(installed).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    }
    println!("opened {NAME}");
    Ok(())
}
