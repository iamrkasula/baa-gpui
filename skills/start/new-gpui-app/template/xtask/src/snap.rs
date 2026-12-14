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
            .and_then(|_| driver.send(&format!("screenshot {}", png.display())));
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
        driver.send(if cfg!(target_os = "macos") { "key cmd-," } else { "key ctrl-," })?;
        driver.send("target Settings")?;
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

fn copy_layout(layout: &Path, window: &str, to: &Path) {
    let _ = std::fs::copy(layout.join(format!("{window}.json")), to);
}
