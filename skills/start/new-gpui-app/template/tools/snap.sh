#!/bin/zsh
# Snapshots of every sidebar page and Settings tab in light and dark, with
# seed data, on a fresh test store. Uses the GPUI Kit driver: no Screen
# Recording permission, and the app stays in the background.
# Writes /tmp/__APP_NAME__-shots/<page>-<mode>.png and <page>-<mode>-layout.json,
# and settings-<tab>-<mode>.png and -layout.json.
# Usage: tools/snap.sh                      every page and tab
#        PAGES=all,settings tools/snap.sh   only these (page ids, "settings" for every tab)
#        SIZE=1280x800 tools/snap.sh        another window size
set -u
source ${0:A:h}/env.sh
bin=$CARGO_TARGET_DIR/debug/$name
shots=/tmp/$name-shots
store=/tmp/$name-test.sqlite
sock=/tmp/$name-driver.sock

cargo build -q --features driver --manifest-path "$repo/Cargo.toml" || { echo "SNAPSHOT build failed"; exit 1; }
rm -rf "$shots"; rm -f "$store" "$store-wal" "$store-shm" "$sock"
mkdir -p "$shots"
APP_STORE=$store APP_SEED=1 APP_LAYOUT=$shots/.layout \
  GPUI_KIT_DRIVER=socket:$sock GPUI_KIT_DRIVER_SIZE=${SIZE:-1100x720} \
  "$bin" > "$shots/.app.log" 2>&1 &
app=$!
trap 'kill $app 2>/dev/null' EXIT
for _ in {1..100}; do [[ -S $sock ]] && break; sleep 0.1; done
[[ -S $sock ]] || { echo "SNAPSHOT the app did not start:"; cat "$shots/.app.log"; exit 1; }

# One command per call; prints the reply and fails on {"ok":false}.
drive() {
  local reply
  reply=$(print -r -- "$1" | nc -U "$sock")
  [[ $reply == *'"ok":true'* ]] || { echo "SNAPSHOT $1: $reply"; return 1; }
}
wanted() { [[ -z ${PAGES:-} || ",$PAGES," == *",$1,"* ]] }
copy_layout() { [[ -f $shots/.layout/$1.json ]] && cp "$shots/.layout/$1.json" "$2" }

# `--pages` prints one line per page: kind, id, title, and the id of the
# element that holds its button (the sidebar, a tab bar).
pages=("${(@f)$("$bin" --pages)}")
split() { local -a f; f=("${(@ps:\t:)1}"); kind=$f[1]; id=$f[2]; title=$f[3]; within=$f[4] }
for mode in light dark; do
  drive "appearance $mode"
  for line in $pages; do
    split "$line"
    [[ $kind == page ]] && wanted "$id" || continue
    drive "click label:\"$title\" within=$within" && drive "wait 400" \
      && drive "screenshot $shots/$id-$mode.png" && copy_layout main "$shots/$id-$mode-layout.json" \
      && echo "SNAPSHOT $shots/$id-$mode.png"
  done
done

if wanted settings; then
  drive "key cmd-," && drive "target Settings" && drive "resize 560 420"
  for mode in light dark; do
    drive "appearance $mode"
    for line in $pages; do
      split "$line"
      [[ $kind == settings ]] || continue
      drive "click label:\"$title\" within=$within" && drive "wait 400" \
        && drive "screenshot $shots/settings-$id-$mode.png" && copy_layout settings "$shots/settings-$id-$mode-layout.json" \
        && echo "SNAPSHOT $shots/settings-$id-$mode.png"
    done
  done
fi
drive quit
wait $app 2>/dev/null
echo "SNAPSHOT done $shots"
