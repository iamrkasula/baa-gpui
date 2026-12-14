# Packaging for other people

`cargo xtask build` installs the app on this computer. To give it to other
people, each platform wants its own package and, except Linux, a signature.
Do each in CI on that platform, or on a computer that runs it.

## Contents

- macOS: a signed, notarized .dmg or .zip
- Windows: a signed installer
- Linux: .deb, AppImage, or Flatpak
- Updates

## macOS: a signed, notarized .dmg or .zip

Other Macs open only apps signed with a Developer ID certificate and
notarized by Apple. An "Apple Development" certificate is for your own Macs.

1. Get a "Developer ID Application" certificate (Apple Developer Program,
   Xcode > Settings > Accounts > Manage Certificates).
2. Build and sign with the hardened runtime:

   ```bash
   SIGN_IDENTITY="Developer ID Application: <Name> (<TEAM>)" cargo xtask build
   codesign --force --options runtime --timestamp \
     --sign "Developer ID Application: <Name> (<TEAM>)" ~/Applications/<App>.app
   ```

3. Zip, notarize, and staple:

   ```bash
   ditto -c -k --keepParent ~/Applications/<App>.app <App>.zip
   xcrun notarytool submit <App>.zip --keychain-profile <profile> --wait
   xcrun stapler staple ~/Applications/<App>.app
   ```

   Store the profile once with `xcrun notarytool store-credentials`.
4. For a disk image: `hdiutil create -volname <App> -srcfolder ~/Applications/<App>.app -ov -format UDZO <App>.dmg`,
   then sign, notarize, and staple the .dmg the same way.

Check: `spctl -a -vv ~/Applications/<App>.app` says "accepted, source=Notarized Developer ID".

## Windows: a signed installer

- **Installer.** `cargo install cargo-wix`, then `cargo wix init` and
  `cargo wix` build an MSI with a Start menu entry and uninstall support.
  Inno Setup is a common alternative. A zip of the `.exe` works for
  testers: the app needs no other files (the icon is inside the `.exe`,
  SQLite is built in).
- **Signing.** Unsigned downloads get a SmartScreen warning. Sign the
  `.exe` and the installer with an Authenticode certificate:
  `signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /f cert.pfx /p <password> <file>`.
  Azure Trusted Signing is the cheapest route for individuals.
- Check: right-click the file > Properties > Digital Signatures shows the signer.

## Linux: .deb, AppImage, or Flatpak

- **.deb** (Debian, Ubuntu): `cargo install cargo-deb`, add a
  `[package.metadata.deb]` section with `assets` for the binary, the
  `.desktop` file, and `Resources/AppIcon.png`, then `cargo deb`.
- **AppImage** (any distribution): build an AppDir with
  `usr/bin/<App>`, `<bundle-id>.desktop`, and the icon, then run
  `appimagetool`. One file, no install.
- **Flatpak** (Flathub): a manifest that builds with the Rust SDK
  extension. The most work, the widest reach.

The `.desktop` file is the same one `cargo xtask build` writes
(`xtask/src/package.rs`): keep `StartupWMClass` equal to the window's
`app_id`, or the dock shows a generic icon.

## Updates

GPUI has no updater. Check a release feed (a JSON file or the GitHub
Releases API) at launch in `cx.background_spawn`, and show a quiet "Update
available" link that opens the download page. Never download and replace
the binary without asking.

Done when the package installs and opens on a clean computer of that
platform, without a security warning.
