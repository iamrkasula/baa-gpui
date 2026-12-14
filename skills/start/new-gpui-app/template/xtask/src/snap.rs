//! `cargo xtask snap`: light and dark PNGs of every sidebar page and Settings
//! tab, with seed data, on a fresh temp store. The GPUI Kit driver renders
//! offscreen: no Screen Recording permission, and the app stays in the background.
//! Writes <temp>/__APP_NAME__-shots/<page>-<mode>.png and <page>-<mode>-layout.json,
//! and settings-<tab>-<mode>.png and -layout.json.
use crate::driver::Driver;
use crate::{cargo_build, temp};
use anyhow::{Context as _, Result};
use std::path::Path;
use std::process::Command;

pub fn shots_dir() -> std::path::PathBuf {
    temp("shots")
}

pub fn run() -> Result<i32> {
    let bin = cargo_build(false, &["driver"])?;
    let shots = shots_dir();
    let _ = std::fs::remove_dir_all(&shots);
    std::fs::create_dir_all(&shots)?;
    let layout = shots.join(".layout");
    let wanted = |id: &str| match std::env::var("PAGES") {
        Ok(pages) if !pages.is_empty() => pages.split(',').any(|page| page == id),
        _ => true,
    };

    // `--pages` prints one line per page: kind, id, title, and the id of the
    // element that holds its button (the sidebar, a tab bar).
    let listing = Command::new(&bin).arg("--pages").output().context("list the pages")?;
    let pages: Vec<Vec<String>> = String::from_utf8_lossy(&listing.stdout)
        .lines()
        .map(|line| line.split('\t').map(str::to_string).collect())
        .filter(|fields: &Vec<String>| fields.len() == 4)
        .collect();

    let mut driver = Driver::start(&bin, &temp("test.sqlite"), &shots.join(".app.log"), &[("APP_LAYOUT", layout.display().to_string())])?;
    let mut failures = 0;
    let mut shoot = |driver: &mut Driver, title: &str, within: &str, file: &str, window: &str| {
        let png = shots.join(format!("{file}.png"));
        let result = driver
            .send(&format!("click label:\"{title}\" within={within}"))
            .and_then(|_| driver.send("wait 400"))
            .and_then(|_| screenshot(driver, &png));
        match result {
            Ok(_) => {
                copy_layout(&layout, window, &shots.join(format!("{file}-layout.json")));
                println!("SNAPSHOT {}", png.display());
            }
            Err(error) => {
                println!("SNAPSHOT {error:#}");
                failures += 1;
            }
        }
    };

    for mode in ["light", "dark"] {
        driver.send(&format!("appearance {mode}"))?;
        for fields in pages.iter().filter(|fields| fields[0] == "page" && wanted(&fields[1])) {
            shoot(&mut driver, &fields[2], &fields[3], &format!("{}-{mode}", fields[1]), "main");
        }
    }
    if wanted("settings") {
        // The driver reads `secondary` as Command on macOS, Control elsewhere.
        driver.send("key secondary-,")?;
        // The window opens a moment later, later still on Windows. Its title
        // can read empty on Linux and Windows, so any new window counts.
        let mut settings = None;
        let mut last = String::new();
        for _ in 0..50 {
            last = driver.send("windows")?;
            settings = new_window(&last);
            if settings.is_some() {
                break;
            }
            driver.send("wait 100")?;
        }
        let Some(settings) = settings else { anyhow::bail!("Settings did not open; windows: {last}") };
        driver.send(&format!("target {settings}"))?;
        driver.send("resize 560 420")?;
        for mode in ["light", "dark"] {
            driver.send(&format!("appearance {mode}"))?;
            for fields in pages.iter().filter(|fields| fields[0] == "settings") {
                shoot(&mut driver, &fields[2], &fields[3], &format!("settings-{}-{mode}", fields[1]), "settings");
            }
        }
    }
    driver.quit();
    println!("SNAPSHOT done {}", shots.display());
    Ok(if failures == 0 { 0 } else { 1 })
}

/// The driver renders offscreen on macOS and Windows. GPUI on Linux cannot
/// yet (render_to_image), so there the app runs on X11 and ImageMagick's
/// `import` captures its window, which xdotool finds by process id.
fn screenshot(driver: &mut Driver, png: &Path) -> Result<()> {
    let reply = driver.raw(&format!("screenshot {}", png.display()))?;
    if reply.contains("\"ok\":true") {
        return Ok(());
    }
    if !(cfg!(target_os = "linux") && reply.contains("not implemented")) {
        anyhow::bail!("screenshot: {reply}");
    }
    driver.send("wait 200")?;
    let search = Command::new("xdotool").args(["search", "--onlyvisible", "--pid", &driver.pid().to_string()]).output();
    let Ok(search) = search else { anyhow::bail!("Linux snapshots need xdotool and ImageMagick: sudo apt-get install xdotool imagemagick") };
    let window = String::from_utf8_lossy(&search.stdout).lines().last().unwrap_or_default().trim().to_string();
    anyhow::ensure!(!window.is_empty(), "no visible X11 window for the app");
    let status = Command::new("import").args(["-window", &window]).arg(png).status()?;
    anyhow::ensure!(status.success(), "import failed");
    Ok(())
}

/// The id of the Settings window in a `windows` reply: the one titled
/// Settings, else the one window that is not the driver's target.
fn new_window(reply: &str) -> Option<u64> {
    let reply: serde_json::Value = serde_json::from_str(reply).ok()?;
    let windows = reply["windows"].as_array()?;
    let id = |window: &serde_json::Value| window["id"].as_u64();
    windows
        .iter()
        .find(|window| window["title"] == "Settings")
        .or_else(|| windows.iter().find(|window| window["target"] != true))
        .and_then(id)
}

fn copy_layout(layout: &Path, window: &str, to: &Path) {
    let _ = std::fs::copy(layout.join(format!("{window}.json")), to);
}
