#!/bin/zsh
# Adds the agent CLI and MCP server to an app made from the bama-gpui template.
# Usage: add-agent-cli.sh <app-folder> <cli-name>
#   add-agent-cli.sh ~/Developer/Tasks tasks
# Copies src/agent/*.rs, replaces src/main.rs so the binary doubles as the CLI,
# starts the socket in app::run, adds async-channel to Cargo.toml, and makes
# build.sh link ~/.local/bin/<cli-name>. The example commands in
# src/agent/commands.rs fit the template's Item model. Replace them with the
# app's own (agent-cli skill, step 3).
set -euo pipefail
app_dir=${1:?usage: add-agent-cli.sh <app-folder> <cli-name>}
cli=${2:?usage: add-agent-cli.sh <app-folder> <cli-name>}
[[ "$cli" =~ ^[a-z][a-z0-9-]*$ ]] || { echo "cli-name must be lowercase letters, digits, and dashes, like tasks or mail"; exit 1; }
here=${0:A:h}
template=${here:h}/template
cd "$app_dir"
[[ -f Cargo.toml && -f src/app.rs && -f src/lib.rs ]] || { echo "no Cargo.toml, src/app.rs, src/lib.rs: is this an app from the bama-gpui template?"; exit 1; }
[[ ! -e src/agent ]] || { echo "src/agent already exists"; exit 1; }
name=$(perl -ne 'print $1 if /^pub const APP_NAME: &str = "([^"]+)"/' src/store.rs src/paths.rs 2>/dev/null | head -1)
[[ -n "$name" ]] || name=${app_dir:A:t}
crate=$(perl -0ne 'print $1 if /\[lib\][^\[]*?name\s*=\s*"([^"]+)"/s' Cargo.toml)
[[ -n "$crate" ]] || { echo "no [lib] name in Cargo.toml"; exit 1; }

mkdir -p src/agent
for f in "$template"/src/agent/*.rs; do
  sed -e "s/__APP_NAME__/$name/g" -e "s/__CLI_NAME__/$cli/g" -e "s/__CRATE_NAME__/$crate/g" "$f" > "src/agent/${f:t}"
done
sed -e "s/__APP_NAME__/$name/g" -e "s/__CRATE_NAME__/$crate/g" "$template/src/main.rs" > src/main.rs

grep -q '^pub mod agent;' src/lib.rs || perl -0pi -e 's/^(pub mod app;)/pub mod agent;\n$1/m' src/lib.rs
grep -q '^async-channel' Cargo.toml || perl -0pi -e 's/^(\[dependencies\]\n)/$1async-channel = "2"\n/m' Cargo.toml

# Start the socket right after the model becomes a global, except in the self-test.
if ! grep -q 'agent::socket::listen' src/app.rs; then
  perl -0pi -e 's/^(\s*)(cx\.set_global\(Model\([^\n]*\);\n)/$1$2$1if !selftest {\n$1    crate::agent::socket::listen(cx);\n$1}\n/m' src/app.rs
  grep -q 'agent::socket::listen' src/app.rs && started=1
fi

# build.sh puts the CLI on PATH.
if ! grep -q "local/bin/$cli" build.sh; then
  perl -0pi -e "s|(echo \"installed \\\$app[^\n]*\n)|\$1# The CLI: the app binary under a short name on PATH (bama-gpui agent-cli skill).\nmkdir -p \"\\\$HOME/.local/bin\"\nln -sf \"\\\$app/Contents/MacOS/\\\$name\" \"\\\$HOME/.local/bin/$cli\"\n|" build.sh
  grep -q "local/bin/$cli" build.sh || echo "note: add the ~/.local/bin/$cli link to build.sh by hand"
fi

echo "added the agent CLI to $name as \`$cli\`. Next (agent-cli skill):"
echo "  3. replace the example commands in src/agent/commands.rs"
[[ -n "${started:-}" ]] || echo "  4. start the socket in app::run after the model global: crate::agent::socket::listen(cx);"
echo "  5. cargo build, then ./build.sh and $cli help"
