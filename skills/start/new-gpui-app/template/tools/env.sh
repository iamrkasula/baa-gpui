# Shared by the tools: the app's name and where cargo builds.
# Build products live in ~/Library/Developer/__APP_NAME__, outside the repo
# (and outside Dropbox or iCloud Drive, which would try to sync them).
name=__APP_NAME__
repo=${0:A:h:h}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/Library/Developer/$name/target}
export PATH=$HOME/.cargo/bin:$PATH
