#!/usr/bin/env bash
# Adds the agent CLI and MCP server to an app made from the baa-gpui template.
# Runs in bash on macOS and Linux, and in Git Bash on Windows.
# Usage: add-agent-cli.sh <app-folder> <cli-name>
#   add-agent-cli.sh ~/Developer/Tasks tasks
# Copies src/agent/*.rs and src/agent_cli.rs (the CLI, its own console binary),
# adds the [[bin]] and async-channel to Cargo.toml, starts the socket in
# app::run, and sets CLI in xtask/src/main.rs so `cargo xtask build` installs
# the CLI next to the app and on PATH. The example commands in
# src/agent/commands.rs fit the template's Item model. Replace them with the
# app's own (agent-cli skill, step 3).
set -euo pipefail
usage="usage: add-agent-cli.sh <app-folder> <cli-name>"
app_dir=${1:?$usage}
cli=${2:?$usage}
[[ "$cli" =~ ^[a-z][a-z0-9-]*$ ]] || { echo "cli-name must be lowercase letters, digits, and dashes, like tasks or mail"; exit 1; }
template="$(cd "$(dirname "${BASH_SOURCE[0]}")/../template" && pwd)"
cd "$app_dir"
[[ -f Cargo.toml && -f src/app.rs && -f src/lib.rs ]] || { echo "no Cargo.toml, src/app.rs, src/lib.rs: is this an app from the baa-gpui template?"; exit 1; }
[[ ! -e src/agent ]] || { echo "src/agent already exists"; exit 1; }
name=$(perl -ne 'print $1 if /^pub const APP_NAME: &str = "([^"]+)"/' src/store.rs 2>/dev/null | head -1)
[[ -n "$name" ]] || name=$(basename "$(pwd)")
crate=$(perl -0ne 'print $1 if /\[lib\][^\[]*?name\s*=\s*"([^"]+)"/s' Cargo.toml)
[[ -n "$crate" ]] || { echo "no [lib] name in Cargo.toml"; exit 1; }

fill() { APP="$name" CLI="$cli" CRATE="$crate" perl -pe 's/__APP_NAME__/$ENV{APP}/g; s/__CLI_NAME__/$ENV{CLI}/g; s/__CRATE_NAME__/$ENV{CRATE}/g' "$1"; }
mkdir -p src/agent
for f in "$template"/src/agent/*.rs; do
  fill "$f" > "src/agent/$(basename "$f")"
done
fill "$template/src/agent_cli.rs" > src/agent_cli.rs

grep -q '^pub mod agent;' src/lib.rs || perl -0pi -e 's/^(pub mod app;)/pub mod agent;\n$1/m' src/lib.rs
grep -q '^async-channel' Cargo.toml || perl -0pi -e 's/^(\[dependencies\]\n)/$1async-channel = "2"\n/m' Cargo.toml
# The binary is "agent-cli" in target/ and inside the app: macOS and Windows
# file names ignore case, so "tasks" would overwrite "Tasks". cargo xtask build
# installs it under the CLI name.
grep -q 'path = "src/agent_cli.rs"' Cargo.toml || perl -0pi -e 's/^(\[lib\])/# The agent CLI and MCP server (agent-cli skill): a console program next to the app.\n[[bin]]\nname = "agent-cli"\npath = "src\/agent_cli.rs"\n\n$1/m' Cargo.toml

# Start the socket right after the model becomes a global, except in the self-test.
if ! grep -q 'agent::socket::listen' src/app.rs; then
  perl -0pi -e 's/^(\s*)(cx\.set_global\(Model\([^\n]*\);\n)/$1$2$1if !selftest {\n$1    crate::agent::socket::listen(cx);\n$1}\n/m' src/app.rs
  grep -q 'agent::socket::listen' src/app.rs && started=1
fi

# cargo xtask build installs the CLI.
if [[ -f xtask/src/main.rs ]]; then
  CLI="$cli" perl -pi -e 's/^pub const CLI: Option<&str> = None;/pub const CLI: Option<&str> = Some("$ENV{CLI}");/' xtask/src/main.rs
  grep -q "Some(\"$cli\")" xtask/src/main.rs || echo "note: set CLI to Some(\"$cli\") in xtask/src/main.rs by hand"
fi

echo "added the agent CLI to $name as \`$cli\`. Next (agent-cli skill):"
echo "  3. replace the example commands in src/agent/commands.rs"
[[ -n "${started:-}" ]] || echo "  4. start the socket in app::run after the model global: crate::agent::socket::listen(cx);"
echo "  5. cargo build, then cargo xtask build and $cli help"
