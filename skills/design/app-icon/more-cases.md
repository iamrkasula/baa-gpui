# App icon: more cases

Learned converting Onyx (XcodeGen, 4 icon designs, 20 color themes) to
Icon Composer, October 2026.

## Contents

- Xcode or XcodeGen app (for a Swift helper target next to the Rust app)
- Convert a flat icon
- A Dock icon that changes (themes, styles)
- Layer tricks

## Xcode or XcodeGen app

No `cargo xtask build` or `make_icon.sh` needed: Xcode 26 compiles a `.icon` on its own.

1. Put `AppIcon.icon` anywhere inside the target's sources (Onyx uses
   `Onyx/Resources/AppIcon.icon`). XcodeGen 2.46 adds it as a `wrapper.icon`
   resource; in Xcode, drag it into the target.
2. Delete `AppIcon.appiconset` from the asset catalog. Two icons named
   AppIcon clash.
3. Keep `ASSETCATALOG_COMPILER_APPICON_NAME: AppIcon`.

Check: the built app's `Contents/Resources` has `Assets.car` and
`AppIcon.icns`, and its `Info.plist` has `CFBundleIconName` = `AppIcon`.

## Convert a flat icon

A flat icon (an `.icns`, PNGs, or SVGs with the body drawn in) becomes
layers:

- Keep only the shapes: the object, its parts, the accent. Drop the rounded
  body, drop shadows, the rim light, sheens, glows, and inner blurs. The
  background color moves to `fill`.
- Art drawn inside the old 824 px body keeps its coordinates. Give the group
  `"position": {"scale": 1.2427, "translation-in-points": [0, 0]}` and it
  fills the square (1024 / 824).
- One shape per layer when it should catch its own light (a ball and a
  panel in front of it). Shapes that never overlap can share a layer.

## A Dock icon that changes (themes, styles)

The Dock override (`NSApplication::setApplicationIconImage` in `objc2-app-kit`) shows a flat picture: the system adds no glass
to it, and it ignores the dark, tinted, and clear looks. So:

- The default look clears the override (`setApplicationIconImage(None)`),
  and the Dock shows the real `.icon` with every system look.
- Every other variant is rendered ahead of time with `ictool` and shipped in
  the bundle. Load it by name at runtime; keep a drawn fallback.
- `ictool` draws the rounded square edge to edge, but Dock pictures need
  Apple's margin. Render at 412 px and pad to 512 px (80.5%, the 824/1024
  ratio).
- Save as HEIC: it keeps transparency at about 10 KB per 512 px icon,
  against 160 KB for PNG. Onyx ships 160 variants in 1.9 MB.
- A script builds the `.icon` for each variant (only the colors change),
  renders the Default and Dark renditions, and runs them 6 at a time: 160
  icons take about 15 seconds.

```bash
ictool="$(xcode-select -p)/../Applications/Icon Composer.app/Contents/Executables/ictool"
"$ictool" Variant.icon --export-image --output-file v.png --platform macOS \
  --rendition Default --width 412 --height 412 --scale 1
sips --padToHeightWidth 512 512 v.png --out v-padded.png
sips -s format heic v-padded.png --out glass-orb-onyx-light.heic
```

```rust
use objc2::{MainThreadMarker, AllocAnyThread};
use objc2_app_kit::{NSApplication, NSImage};
use objc2_foundation::NSString;

/// Shows a pre-rendered variant in the Dock, or the real icon for None. Main thread only.
fn set_dock_icon(variant: Option<&str>) {
    let mtm = MainThreadMarker::new().expect("main thread");
    let app = NSApplication::sharedApplication(mtm);
    let image = variant.and_then(|name| {
        let path = std::env::current_exe().ok()?.parent()?.parent()?.join(format!("Resources/{name}.heic"));
        NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(path.to_str()?))
    });
    unsafe { app.setApplicationIconImage(image.as_deref()) };
}
```

In a GPUI view, show the same file with `img(path)`.

Use the same pictures inside the app (a header, an icon picker, with GPUI's `img`) so the app
shows the icon the Dock shows.

## Layer tricks

- SVG `linearGradient` fills render fine in a layer. Put one gradient per
  shape for the accent.
- A different file per appearance:
  `"image-name-specializations": [{"value": "card.svg"}, {"appearance": "dark", "value": "card-dark.svg"}]`.
  Use it when grays that read on white vanish on the dark body.
- A different background per appearance:
  `"fill-specializations": [{"value": {...}}, {"appearance": "dark", "value": {...}}]`.
- A frosted panel in front of a colored shape: a white layer at
  `"opacity": 0.75` with glass on, listed above the colored layer.
