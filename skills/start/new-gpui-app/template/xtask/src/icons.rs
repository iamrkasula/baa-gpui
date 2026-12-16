//! The app icon from one source, Icon/AppIcon.icon (an Icon Composer file):
//!   Resources/AppIcon.png   512 px, for the Linux .desktop entry
//!   Resources/AppIcon.ico   16 to 256 px, built into the Windows .exe (build.rs)
//!   Resources/Assets.car and AppIcon.icns, macOS only: actool's Liquid Glass icon
//! The PNG and ICO are a flat render of the same layers: the fill as a
//! gradient, then each SVG layer at its opacity, back to front.
use crate::{NAME, repo};
use anyhow::{Context as _, Result, bail};
use resvg::{tiny_skia, usvg};
use std::path::Path;
use std::process::Command;

const ICO_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

/// True when Icon/ changed after the last render, or nothing was rendered yet.
pub fn stale() -> bool {
    let png = repo().join("Resources/AppIcon.png");
    let Ok(rendered) = png.metadata().and_then(|meta| meta.modified()) else { return true };
    newest(&repo().join("Icon")).is_some_and(|changed| changed > rendered)
}

fn newest(dir: &Path) -> Option<std::time::SystemTime> {
    std::fs::read_dir(dir).ok()?.flatten().filter_map(|entry| {
        let path = entry.path();
        if path.is_dir() { newest(&path) } else { path.metadata().ok()?.modified().ok() }
    }).max()
}

pub fn run() -> Result<()> {
    let resources = repo().join("Resources");
    std::fs::create_dir_all(&resources)?;
    let svg = flat_svg()?;
    std::fs::write(resources.join("AppIcon.png"), render(&svg, 512)?.encode_png()?)?;
    let images = ICO_SIZES.iter().map(|&size| Ok((size, render(&svg, size)?.encode_png()?))).collect::<Result<Vec<_>>>()?;
    std::fs::write(resources.join("AppIcon.ico"), ico(&images))?;
    println!("wrote Resources/AppIcon.png and Resources/AppIcon.ico");
    if cfg!(target_os = "macos") {
        actool(&resources)?;
    }
    Ok(())
}

/// One SVG: the rounded square with the fill gradient, then every layer.
fn flat_svg() -> Result<String> {
    let folder = repo().join("Icon/AppIcon.icon");
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("icon.json")).context("read Icon/AppIcon.icon/icon.json")?)?;
    let fill = json["fill"]["automatic-gradient"].as_str().or(json["fill"]["solid"].as_str()).unwrap_or("srgb:0.2,0.42,0.96,1");
    let [r, g, b] = srgb(fill);
    let hex = |r: f64, g: f64, b: f64| format!("#{:02x}{:02x}{:02x}", (r * 255.) as u8, (g * 255.) as u8, (b * 255.) as u8);
    let light = |c: f64| c + (1. - c) * 0.25;
    let mut body = format!(
        r##"<defs><linearGradient id="fill" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient></defs>
<rect x="100" y="100" width="824" height="824" rx="185" fill="url(#fill)"/>"##,
        hex(light(r), light(g), light(b)),
        hex(r, g, b)
    );
    // icon.json lists layers front first: draw them back to front.
    for group in json["groups"].as_array().into_iter().flatten().rev() {
        for layer in group["layers"].as_array().into_iter().flatten().rev() {
            let Some(file) = layer["image-name"].as_str() else { continue };
            let opacity = layer["opacity"].as_f64().unwrap_or(1.);
            let text = std::fs::read_to_string(folder.join("Assets").join(file)).with_context(|| format!("read layer {file}"))?;
            body += &format!("<g opacity=\"{opacity}\">{}</g>", inner_svg(&text));
        }
    }
    Ok(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">{body}</svg>"#))
}

/// "srgb:0.2,0.42,0.96,1" -> [0.2, 0.42, 0.96]
fn srgb(value: &str) -> [f64; 3] {
    let numbers: Vec<f64> = value.split(':').nth(1).unwrap_or("").split(',').filter_map(|n| n.trim().parse().ok()).collect();
    [numbers.first().copied().unwrap_or(0.2), numbers.get(1).copied().unwrap_or(0.42), numbers.get(2).copied().unwrap_or(0.96)]
}

/// The children of a layer's <svg> element. Layers share the 1024 canvas.
fn inner_svg(text: &str) -> &str {
    let start = text.find("<svg").and_then(|at| text[at..].find('>').map(|end| at + end + 1)).unwrap_or(0);
    let end = text.rfind("</svg>").unwrap_or(text.len());
    &text[start..end]
}

fn render(svg: &str, size: u32) -> Result<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default())?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).context("pixmap")?;
    let scale = size as f32 / 1024.;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Ok(pixmap)
}

/// An .ico that holds PNG images, which Windows reads since Vista.
fn ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 0, 1, 0];
    out.extend((images.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * images.len() as u32;
    for (size, png) in images {
        let side = if *size >= 256 { 0 } else { *size as u8 };
        out.extend([side, side, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend((png.len() as u32).to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for (_, png) in images {
        out.extend(png);
    }
    out
}

/// macOS: Icon Composer's Liquid Glass icon through actool. actool fails on a
/// missing layer image, so it doubles as the validator. The .icon must be
/// named AppIcon.icon to match --app-icon, or actool writes nothing and still
/// exits 0: check the output to catch that.
fn actool(resources: &Path) -> Result<()> {
    let work = std::env::temp_dir().join(format!("{NAME}-actool"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work)?;
    let output = Command::new("xcrun")
        .args(["actool"])
        .arg(repo().join("Icon/AppIcon.icon"))
        .arg("--compile")
        .arg(&work)
        .args(["--platform", "macosx", "--minimum-deployment-target", "26.0", "--app-icon", "AppIcon", "--output-partial-info-plist"])
        .arg(work.join("partial.plist"))
        .args(["--output-format", "human-readable-text", "--errors", "--warnings"])
        .output();
    let Ok(output) = output else {
        println!("actool not found (install Xcode 26 or later): the .app keeps the flat icon");
        return Ok(());
    };
    if !output.status.success() || !work.join("Assets.car").exists() || !work.join("AppIcon.icns").exists() {
        // An Xcode before 26 cannot read .icon files: keep going with the flat icon.
        println!(
            "warning: actool wrote no icon (Xcode 26 or later reads .icon files); the .app has no icon:\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return Ok(());
    }
    std::fs::copy(work.join("Assets.car"), resources.join("Assets.car"))?;
    std::fs::copy(work.join("AppIcon.icns"), resources.join("AppIcon.icns"))?;
    println!("wrote Resources/Assets.car and Resources/AppIcon.icns");
    Ok(())
}

/// `cargo xtask icon-review [out.png]`: the icon's looks side by side on a gray
/// strip. macOS with Xcode 26: Icon Composer's renders (Default, Dark,
/// TintedDark, ClearLight at 256 pt, Default at 32 and 16). Elsewhere, the
/// flat render at 256, 64, 32, and 16 px, as Windows and Linux show it.
pub fn review(args: &[String]) -> Result<i32> {
    let out = args.first().map(Into::into).unwrap_or_else(|| crate::temp("icon.png"));
    let mut images = Vec::new();
    if let Some(ictool) = ictool() {
        let work = std::env::temp_dir().join(format!("{NAME}-ictool"));
        std::fs::create_dir_all(&work)?;
        for (index, (rendition, size)) in [("Default", 256), ("Dark", 256), ("TintedDark", 256), ("ClearLight", 256), ("Default", 32), ("Default", 16)].iter().enumerate() {
            let file = work.join(format!("{index}.png"));
            let status = Command::new(&ictool)
                .arg(repo().join("Icon/AppIcon.icon"))
                .args(["--export-image", "--output-file"])
                .arg(&file)
                .args(["--platform", "macOS", "--rendition", rendition, "--width", &size.to_string(), "--height", &size.to_string(), "--scale", "2"])
                .stdout(std::process::Stdio::null())
                .status()?;
            if !status.success() {
                bail!("ictool failed on {rendition}");
            }
            images.push(tiny_skia::Pixmap::load_png(&file).with_context(|| format!("read {}", file.display()))?);
        }
    } else {
        let svg = flat_svg()?;
        for size in [256, 64, 32, 16] {
            images.push(render(&svg, size)?);
        }
    }
    let gap = 48;
    let height = images.iter().map(|image| image.height()).max().unwrap_or(0) + gap * 2;
    let width = images.iter().fold(gap, |width, image| width + image.width() + gap);
    let mut sheet = tiny_skia::Pixmap::new(width, height).context("sheet")?;
    sheet.fill(tiny_skia::Color::from_rgba8(140, 140, 140, 255));
    let mut x = gap;
    for image in &images {
        let y = (height - image.height()) / 2;
        sheet.draw_pixmap(x as i32, y as i32, image.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
        x += image.width() + gap;
    }
    sheet.save_png(&out)?;
    println!("wrote {}", out.display());
    Ok(0)
}

fn ictool() -> Option<std::path::PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let developer = Command::new("xcode-select").arg("-p").output().ok()?;
    let developer = String::from_utf8_lossy(&developer.stdout).trim().to_string();
    let path = Path::new(&developer).join("../Applications/Icon Composer.app/Contents/Executables/ictool");
    path.exists().then_some(path)
}
