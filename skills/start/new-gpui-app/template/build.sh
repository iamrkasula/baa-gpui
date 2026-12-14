#!/bin/zsh
# Builds __APP_NAME__ and installs it to ~/Applications/__APP_NAME__.app.
#
# Usage: ./build.sh            release build, install
#        ./build.sh --debug    debug build, install
#        ./build.sh --open     install, then quit the running copy and open the new one
set -euo pipefail
source ${0:A:h}/tools/env.sh
repo=${0:A:h}
config=release
[[ " $* " == *" --debug "* ]] && config=debug

# Sign with your Apple Development certificate when you have one (Xcode >
# Settings > Accounts). Otherwise sign ad hoc, which is fine for your own Mac.
identity="${SIGN_IDENTITY:-}"
if [[ -z "$identity" ]]; then
  identity=$(security find-identity -v -p codesigning 2>/dev/null | grep -m1 -o '"Apple Development: [^"]*"' | tr -d '"' || true)
fi
[[ -n "$identity" ]] || identity=-

flags=(--manifest-path "$repo/Cargo.toml" --bin "$name")
[[ $config == release ]] && flags+=(--release)
# Warnings and errors only. Fix every warning.
if ! cargo build "${flags[@]}" --message-format short 2>&1 | grep -E "^(error|warning)|^\S+\.rs:" ; then :; fi
cargo build -q "${flags[@]}" 2>/dev/null || { echo "build failed"; exit 1; }
bin="$CARGO_TARGET_DIR/$config/$name"

app="$HOME/Applications/$name.app"
mkdir -p "$HOME/Applications"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/$name"
sed -e "s/__BUILD__/$(date +%Y%m%d%H%M)/" "$repo/Info.plist.in" > "$app/Contents/Info.plist"
# The icon: Icon/AppIcon.icon -> Resources/Assets.car + AppIcon.icns, rebuilt when it changed.
if [[ -d "$repo/Icon/AppIcon.icon" ]]; then
  car="$repo/Resources/Assets.car"
  if [[ ! -f "$car" || -n "$(find "$repo/Icon/AppIcon.icon" -newer "$car" | head -1)" ]]; then
    "$repo/tools/make_icon.sh"
  fi
  cp -X "$car" "$repo/Resources/AppIcon.icns" "$app/Contents/Resources/"
fi
xattr -cr "$app"
codesign --force --sign "$identity" "$app" 2>&1 | grep -v "replacing existing signature" || true
echo "installed $app (signed: ${identity})"

if [[ " $* " == *" --open "* ]]; then
  osascript -e "quit app \"$name\"" 2>/dev/null || true
  sleep 0.5
  open "$app"
fi
