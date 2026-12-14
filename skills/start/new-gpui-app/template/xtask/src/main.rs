//! The project tools, one binary for macOS, Windows, and Linux.
//! Run them with `cargo xtask <command>` from anywhere in the repo.
mod check_layout;
mod driver;
mod grid_lint;
mod icons;
mod package;
mod snap;

use anyhow::{Context as _, Result, bail};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The app's name and bundle id. new-app.sh fills them in.
pub const NAME: &str = "__APP_NAME__";
pub const BUNDLE_ID: &str = "__BUNDLE_ID__";
/// The agent CLI's binary name, once the agent-cli skill adds one.
pub const CLI: Option<&str> = None;

const HELP: &str = "\
cargo xtask <command>

  build [--debug] [--open]   build, then install for this platform:
                             macOS   ~/Applications/__APP_NAME__.app, signed
                             Windows %LOCALAPPDATA%\\Programs\\__APP_NAME__ and a Start menu entry
                             Linux   ~/.local/bin and a .desktop entry
                             --open quits the running copy and opens the new one
  selftest                   run the in-app self-test on a fresh temp store; exit 0 when it passes
  snap                       light and dark PNGs of every page and Settings tab, with seed data
                             PAGES=all,settings limits the pages; SIZE=1280x800 sets the window
  snap-dir                   print the snapshot folder
  drive start|stop|<command> drive the running debug build (click, type, key, screenshot)
  grid-lint [folder]         spacing numbers off the 4 px grid in views (default src)
  check-layout [--unit 4] [files]   the layout probes that snap writes (default: all of them)
  icons                      render Icon/AppIcon.icon to Resources/ (PNG, ICO; on macOS also actool)
  icon-review [out.png]      every look of the icon on one sheet
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match run(&args) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            1
        }
    };
    std::process::exit(code);
}

fn run(args: &[String]) -> Result<i32> {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("build") => package::run(rest),
        Some("selftest") => selftest(),
        Some("snap") => snap::run(),
        Some("snap-dir") => {
            println!("{}", snap::shots_dir().display());
            Ok(0)
        }
        Some("drive") => driver::cli(rest),
        Some("grid-lint") => grid_lint::run(rest),
        Some("check-layout") => check_layout::run(rest),
        Some("icons") => icons::run().map(|_| 0),
        Some("icon-review") => icons::review(rest),
        // Internal: the process behind `drive start`.
        Some("drive-serve") => driver::serve(),
        _ => {
            print!("{HELP}");
            Ok(0)
        }
    }
}

/// The repo root: the folder above xtask/.
pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the repo").to_path_buf()
}

/// Where test stores, snapshots, and logs go: the system temp folder.
pub fn temp(file: &str) -> PathBuf {
    std::env::temp_dir().join(format!("{NAME}-{file}"))
}

/// Removes a SQLite store and its -wal and -shm files.
pub fn remove_store(path: &Path) {
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

/// Builds the app binary and returns its path. Prints warnings and errors.
pub fn cargo_build(release: bool, features: &[&str]) -> Result<PathBuf> {
    cargo_build_bin(NAME, release, features)
}

/// Builds one binary of the app's package and returns its path.
pub fn cargo_build_bin(bin: &str, release: bool, features: &[&str]) -> Result<PathBuf> {
    let mut command = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    command
        .current_dir(repo())
        .args(["build", "--message-format=json-render-diagnostics", "--bin", bin, "--package"])
        .arg(crate_name())
        .stderr(Stdio::inherit())
        .stdout(Stdio::piped());
    if release {
        command.arg("--release");
    }
    if !features.is_empty() {
        command.args(["--features", &features.join(",")]);
    }
    let output = command.output().context("run cargo build")?;
    if !output.status.success() {
        bail!("cargo build failed");
    }
    let mut executable = None;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(line) else { continue };
        if message["reason"] == "compiler-artifact" && message["target"]["name"] == bin {
            if let Some(path) = message["executable"].as_str() {
                executable = Some(PathBuf::from(path));
            }
        }
    }
    executable.context("cargo build named no app binary")
}

/// The app's package name, read from Cargo.toml.
fn crate_name() -> String {
    let manifest = std::fs::read_to_string(repo().join("Cargo.toml")).unwrap_or_default();
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("name = \"").and_then(|rest| rest.strip_suffix('"')))
        .unwrap_or(NAME)
        .to_string()
}

/// `cargo xtask selftest`: the real app on a fresh temp store, exit code 0 or 1.
fn selftest() -> Result<i32> {
    let store = temp("self.sqlite");
    remove_store(&store);
    let bin = cargo_build(false, &[])?;
    let status = Command::new(bin).env("APP_STORE", &store).env("APP_SEED", "1").arg("--selftest").status()?;
    Ok(status.code().unwrap_or(1))
}
