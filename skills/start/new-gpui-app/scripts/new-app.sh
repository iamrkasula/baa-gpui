#!/usr/bin/env bash
# Creates a new desktop app in Rust and GPUI (macOS, Windows, Linux) from the
# template next to this script. Runs in bash on macOS and Linux, and in Git
# Bash on Windows (the shell Claude Code uses there).
# Usage: new-app.sh <AppName> <bundle-id> [parent-folder]
#   new-app.sh Tasks com.yourname.tasks ~/Developer
# Creates <parent-folder>/<AppName>. If that folder exists, it must not have a
# Cargo.toml yet; existing files (like docs/BRIEF.md) are kept.
# AppName must be one word in UpperCamelCase (letters and digits only).
set -euo pipefail
usage="usage: new-app.sh <AppName> <bundle-id> [parent-folder]"
name=${1:?$usage}
bundle=${2:?$usage}
parent=${3:-$PWD}
[[ "$name" =~ ^[A-Z][A-Za-z0-9]*$ ]] || { echo "AppName must be UpperCamelCase letters and digits, like Tasks or DailyLog"; exit 1; }
[[ "$bundle" =~ ^[A-Za-z0-9.-]+$ ]] || { echo "bundle-id must be letters, digits, dots, and dashes, like com.yourname.tasks"; exit 1; }
# The Rust crate name: DailyLog -> daily_log.
crate=$(printf '%s' "$name" | perl -pe 's/([a-z0-9])([A-Z])/$1_$2/g; $_ = lc')
template="$(cd "$(dirname "${BASH_SOURCE[0]}")/../template" && pwd)"
dest="$parent/$name"
[[ ! -e "$dest/Cargo.toml" ]] || { echo "$dest already has a Cargo.toml"; exit 1; }

mkdir -p "$dest"
# Copy the template, keeping files that are already there.
(cd "$template" && find . -type f) | while IFS= read -r file; do
  if [[ ! -e "$dest/$file" ]]; then
    mkdir -p "$(dirname "$dest/$file")"
    cp "$template/$file" "$dest/$file"
  elif [[ "$file" == "./.gitignore" ]]; then
    # Add the template's ignore lines that are missing.
    [[ -z $(tail -c1 "$dest/.gitignore") ]] || echo >> "$dest/.gitignore"
    grep -vxF -f "$dest/.gitignore" "$template/.gitignore" >> "$dest/.gitignore" || true
  fi
done
# Replace the placeholders in every text file. perl -pi works the same on
# macOS, Linux, and Git Bash (sed -i does not).
grep -rlI -e "__APP_NAME__" -e "__BUNDLE_ID__" -e "__CRATE_NAME__" "$dest" --exclude-dir=.git | while IFS= read -r f; do
  APP="$name" BUNDLE="$bundle" CRATE="$crate" perl -pi -e 's/__APP_NAME__/$ENV{APP}/g; s/__BUNDLE_ID__/$ENV{BUNDLE}/g; s/__CRATE_NAME__/$ENV{CRATE}/g' "$f"
done
! grep -q "__CRATE_NAME__" "$dest/Cargo.toml" || { echo "could not replace the placeholders in $dest"; exit 1; }

cd "$dest"
[[ -d .git ]] || git init -q
git add -A
git commit -qm "Create $name from the GPUI app template"
echo "created $dest"
echo "next: cd \"$dest\" && cargo xtask build --open"
