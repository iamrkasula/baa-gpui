#!/bin/zsh
# Runs the in-app self-test against a fresh store in /tmp, in the debug build.
# Exit code 0 when every check passed. `cargo test` runs the headless tests.
set -u
source ${0:A:h}/env.sh
store=/tmp/$name-self.sqlite
rm -f $store $store-wal $store-shm
cargo build -q --manifest-path "$repo/Cargo.toml" --bin "$name" || exit 1
APP_STORE=$store "$CARGO_TARGET_DIR/debug/$name" --selftest
