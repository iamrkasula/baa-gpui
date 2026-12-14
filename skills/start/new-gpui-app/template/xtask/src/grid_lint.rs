//! `cargo xtask grid-lint [folder]`: spacing numbers off the 4 px grid in views.
//! Flags px(N) where N is not 0, 1, 2, or a multiple of 4, and GPUI's half-step
//! helpers (p_0p5, gap_1p5, m_2p5, ...), which are 2, 6, and 10 px.
//! Better than a number: a token (Space::LG, cx.theme().radius).
//! The token files (theme.rs, grid.rs, and a design kit's tokens.rs and
//! typography.rs) are skipped: type sizes like 13 and 11 are off the grid on purpose.
//! Silence one line with a reason: // grid: ok <why>
use anyhow::Result;
use std::path::{Path, PathBuf};

const SKIP: [&str; 4] = ["theme.rs", "grid.rs", "tokens.rs", "typography.rs"];
const HALF_STEP: [&str; 15] = ["p", "px", "py", "pt", "pb", "pl", "pr", "m", "mx", "my", "mt", "mb", "ml", "mr", "gap"];

pub fn run(args: &[String]) -> Result<i32> {
    let dir = args.first().map(PathBuf::from).unwrap_or_else(|| crate::repo().join("src"));
    let mut files = Vec::new();
    collect(&dir, &mut files);
    files.sort();
    let mut count = 0;
    for file in files {
        let text = std::fs::read_to_string(&file)?;
        for (index, line) in text.lines().enumerate() {
            if line.contains("grid: ok") || line.trim_start().starts_with("//") {
                continue;
            }
            let bad = off_grid(line);
            if !bad.is_empty() {
                count += 1;
                println!("{}:{}: off grid ({}): {}", file.display(), index + 1, bad.join(", "), line.trim());
            }
        }
    }
    if count > 0 {
        println!("FAIL grid-lint: {count} lines off the grid");
        return Ok(1);
    }
    println!("PASS grid-lint");
    Ok(0)
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && !SKIP.iter().any(|skip| path.file_name().is_some_and(|name| name == *skip))
        {
            files.push(path);
        }
    }
}

fn off_grid(line: &str) -> Vec<String> {
    let mut bad = Vec::new();
    // px(N)
    let mut rest = line;
    while let Some(start) = rest.find("px(") {
        let before = &rest[..start];
        let after = &rest[start + 3..];
        rest = after;
        // A whole word: not "spx(".
        if before.chars().last().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            continue;
        }
        let Some(end) = after.find(')') else { break };
        let number = after[..end].trim();
        if let Ok(n) = number.parse::<f64>() {
            let ok = n == 0. || n == 1. || n == 2. || (n.fract() == 0. && n % 4. == 0.);
            if !ok {
                bad.push(format!("px({number})"));
            }
        }
    }
    // .p_1p5( and friends
    for helper in HALF_STEP.iter().map(|h| format!(".{h}_")).chain([".gap_x_".into(), ".gap_y_".into()]) {
        let mut rest = line;
        while let Some(start) = rest.find(&helper) {
            let after = &rest[start + helper.len()..];
            rest = after;
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            if !digits.is_empty() && after[digits.len()..].starts_with("p5(") {
                bad.push(format!("{}{digits}p5", &helper[1..]));
            }
        }
    }
    bad
}
