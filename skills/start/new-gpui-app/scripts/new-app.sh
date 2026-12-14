#!/bin/zsh
# Creates a new macOS app in Rust and GPUI from the template next to this script.
# Usage: new-app.sh <AppName> <bundle-id> [parent-folder]
#   new-app.sh Tasks com.yourname.tasks ~/Developer
# Creates <parent-folder>/<AppName>. If that folder exists, it must not have a
# Cargo.toml yet; existing files (like docs/BRIEF.md) are kept.
# AppName must be one word in UpperCamelCase (letters and digits only).
set -euo pipefail
name=${1:?usage: new-app.sh <AppName> <bundle-id> [parent-folder]}
bundle=${2:?usage: new-app.sh <AppName> <bundle-id> [parent-folder]}
parent=${3:-$PWD}
[[ "$name" =~ ^[A-Z][A-Za-z0-9]*$ ]] || { echo "AppName must be UpperCamelCase letters and digits, like Tasks or DailyLog"; exit 1; }
# The Rust crate name: DailyLog -> daily_log.
crate=$(print -r -- "$name" | sed -E 's/([a-z0-9])([A-Z])/\1_\2/g' | tr '[:upper:]' '[:lower:]')
template=${0:A:h:h}/template
dest="$parent/$name"
[[ ! -e "$dest/Cargo.toml" ]] || { echo "$dest already has a Cargo.toml"; exit 1; }

mkdir -p "$dest"
# Keep files that are already there. Not `cp -n`: on macOS it exits 1 when it
# skips a file, and set -e then stops the script halfway.
rsync -a --ignore-existing "$template/" "$dest/"
if ! cmp -s "$template/.gitignore" "$dest/.gitignore"; then
  [[ -z $(tail -c1 "$dest/.gitignore") ]] || echo >> "$dest/.gitignore"
  /usr/bin/grep -vxF -f "$dest/.gitignore" "$template/.gitignore" >> "$dest/.gitignore" || true
fi
# Replace the placeholders in every text file. /usr/bin/grep: another grep on
# PATH can read stdin or find nothing.
/usr/bin/grep -rlI -e "__APP_NAME__" -e "__BUNDLE_ID__" -e "__CRATE_NAME__" "$dest" | while IFS= read -r f; do
  sed -i '' -e "s/__APP_NAME__/$name/g" -e "s/__BUNDLE_ID__/$bundle/g" -e "s/__CRATE_NAME__/$crate/g" "$f"
done
[[ $(<"$dest/Cargo.toml") != *__CRATE_NAME__* ]] || { echo "could not replace the placeholders in $dest"; exit 1; }
chmod +x "$dest/build.sh" "$dest"/tools/*.sh

cd "$dest"
[[ -d .git ]] || git init -q
git add -A
git commit -qm "Create $name from the GPUI app template"
echo "created $dest"
echo "next: cd \"$dest\" && ./build.sh --open"
