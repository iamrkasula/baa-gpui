#!/bin/zsh
# Drives the running debug build: clicks, typing, keys, screenshots.
#   tools/drive.sh start                 build with the driver, start on a fresh /tmp store with seed data
#   tools/drive.sh 'click label:Save'    one command; prints the JSON reply
#   tools/drive.sh 'screenshot /tmp/now.png'
#   tools/drive.sh stop
# Commands: windows, target <title>, find <selector>, click <target>, type <text>,
# key cmd-n, scroll <target> 0 -200, drag, resize W H, appearance light|dark,
# screenshot <png>, record start <mp4>|stop, wait <ms>, frame [n], quit.
# Selectors: id:<id> label:<text> role:<role> within=<id> nth=<n>.
set -u
source ${0:A:h}/env.sh
sock=/tmp/$name-drive.sock
case ${1:-} in
  start)
    store=/tmp/$name-drive.sqlite
    rm -f $store $store-wal $store-shm $sock
    cargo build -q --features driver --manifest-path "$repo/Cargo.toml" --bin "$name" || exit 1
    APP_STORE=$store APP_SEED=${APP_SEED:-1} GPUI_KIT_DRIVER=socket:$sock GPUI_KIT_DRIVER_SIZE=${SIZE:-1100x720} \
      nohup "$CARGO_TARGET_DIR/debug/$name" > /tmp/$name-drive.log 2>&1 &
    for _ in {1..100}; do [[ -S $sock ]] && { echo "started: $sock"; exit 0; }; sleep 0.1; done
    echo "did not start:"; cat /tmp/$name-drive.log; exit 1 ;;
  stop) print -r -- quit | nc -U $sock 2>/dev/null; echo stopped ;;
  '') sed -n 2,11p $0 ;;
  *) print -r -- "$1" | nc -U $sock ;;
esac
