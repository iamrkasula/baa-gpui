---
name: agent-cli
description: Optional command line and MCP server for a Rust and GPUI desktop app (macOS, Windows, Linux), so Claude Code, Codex, and scripts can drive it (list, add, change, search, act) through the running app. Use when the user wants agents to work with their app or its data, asks for a CLI, an MCP server, or automation for the app, or says "Claude should be able to use my app".
argument-hint: "<cli-name, like tasks or mail>"
---

# Agent CLI

Give the app a command line, so an agent can do everything a person can
do in the window: `tasks items add --title "Call the dentist"`. The CLI is
a small console program installed next to the app. Each command goes to
the running app over a private socket, runs there like a button press, and
the window updates live.

```text
Claude Code --bash--> tasks items add ...  --socket--> Tasks.app (runs the command, saves, redraws)
Claude Desktop --MCP--> tasks mcp           --socket--> same commands, same app
```

## CLI, MCP, or App Intents

| Way in | Who uses it | Ship it |
| --- | --- | --- |
| CLI | Claude Code, Codex, scripts, people in Terminal | Always. Agents learn it from `--help`, and it costs no context until used |
| MCP (`tasks mcp`) | Claude Desktop and other clients with no shell | Optional. The same commands, one tool each. One line to register |
| App Intents | Siri, Spotlight, Shortcuts | Separate Swift work. Agents cannot call them |

The CLI talks to the running app, never to the database file. Then there is
one writer, the app's checks and side effects run, and the window shows the
change at once. If the app is closed, the CLI opens it in the background.
Rules and reasons: [rules.md](rules.md).

## 1. List the commands

Read the user stories (`docs/stories/`). Write each thing a person does as
a command, `<noun> <verb>`, and mark it:

- **read**: `items list`, `items show`, `status`. Safe to run any time.
- **write**: `items add`, `items update`, `open`. Changes data, can be undone.
- **destructive**: `items delete`, `mail send`. Only reports what it would
  do until `--yes` is given.

Add `status` (is it running, what is open, counts) and `open <page>` (show
a page in the window), so an agent can see and steer the app.

Check: every M1 story has its commands, and each command is marked.

## 2. Add the files

```bash
"${CLAUDE_SKILL_DIR}/scripts/add-agent-cli.sh" <app-folder> <cli-name>
```

It copies `src/agent/` (table, socket, CLI, MCP, example commands),
replaces `src/main.rs` so the binary runs a command when one follows its
name, starts the socket in `app::run` right after the model global, adds
`async-channel` to `Cargo.toml`, adds the `agent-cli` `[[bin]]`
(`src/agent_cli.rs`, a console program), and makes `cargo xtask build`
install it as `<cli-name>`. Apps not made from the template: do the same
by hand, following the script.

Check: the script printed "added the agent CLI", and `cargo build` passes
with no warnings.

## 3. Write the commands

Replace the examples in `src/agent/commands.rs`. Each command is a `Spec`
in `SPECS` (name, one-line summary, params, a full example, `read_only` or
`destructive`) and an arm in `run` that calls the same `AppModel` methods
as the window's buttons, on the main thread. Never copy logic: call the
method the button calls.

- Ids are the database's row ids (`items show --id 12`). If rows can move
  between files or devices, give them a stable text id instead.
- Results are small JSON objects (`serde_json::json!`): the fields an agent
  needs, not the whole model. Lists take `--limit` and `--offset`, and
  return `total` and `nextOffset`.
- Errors return `AgentError` with a message that says how to fix it:
  "no item with id 12. Run `tasks items list`".
- A command that takes long (an import) runs its work in
  `cx.background_spawn` and replies when done: make `run` return a `Task`
  for that command, or start it and return `{"started": true}` plus a
  `status` field to poll.

All the rules: [rules.md](rules.md).

Check: `<cli-name> help` lists every command from step 1, and
`<cli-name> help <command>` shows its params and example.

## 4. Build and install

```bash
cargo xtask build
<cli-name> help
```

`cargo xtask build` installs the app and the CLI beside it, so the CLI
always matches the app:

| Platform | The CLI | On `PATH` |
| --- | --- | --- |
| macOS | `<App>.app/Contents/MacOS/agent-cli` | linked as `~/.local/bin/<cli-name>` |
| Linux | `~/.local/bin/<cli-name>`, beside `~/.local/bin/<App>` | `~/.local/bin` |
| Windows | `%LOCALAPPDATA%\Programs\<App>\bin\<cli-name>.exe` | that `bin` folder, added to the user's `Path` |

If the shell cannot find it on macOS or Linux, add `~/.local/bin` to
`PATH`. On Windows, open a new terminal.

Check: `<cli-name> --version` prints the app's version.

## 5. Test

```bash
"${CLAUDE_SKILL_DIR}/scripts/check-agent-cli.sh" <cli-name>
```

It starts a test copy of the app on a temporary database, checks help,
JSON output, error codes, every read command, and the MCP tool list, then
quits the test copy. Before `cargo xtask build`, pass the debug CLI instead:
`check-agent-cli.sh "$CARGO_TARGET_DIR/debug/agent-cli"`. It needs `bash`:
on Windows, run it from Git Bash.

Then run each write command once by hand, with
`APP_STORE=/tmp/<App>-test.store`, and look at the window (`cargo xtask drive`
screenshot, or the window itself): the change shows without a reload.

Check: the script prints `PASS agent CLI`.

## 6. Teach agents

Write `.claude/skills/<cli-name>/SKILL.md` in the app's repo from
[teach-agents.md](teach-agents.md): what the app is, the safety rules,
the main commands, and "run `<cli-name> help` for the rest". To use the
app from any folder, also copy it to `~/.claude/skills/<cli-name>/`. Add
one line to the app's `CLAUDE.md`: "Drive the app with `<cli-name>`. See
`.claude/skills/<cli-name>/SKILL.md`."

Check: a fresh `claude -p "List my starred items with <cli-name>"` finds
the CLI and answers from real data.

## 7. MCP, when the user wants it

For Claude Desktop, or to get one approval prompt per tool:

```bash
claude mcp add --scope user <cli-name> -- ~/Applications/<App>.app/Contents/MacOS/agent-cli mcp
codex mcp add <cli-name> -- ~/Applications/<App>.app/Contents/MacOS/agent-cli mcp
```

That is the macOS path. Linux and Windows use the CLI's own path from step 4.

Claude Desktop: add it to `~/Library/Application Support/Claude/claude_desktop_config.json`
under `mcpServers`, with the full path and `"args": ["mcp"]`. More in
[teach-agents.md](teach-agents.md).

Check: `claude mcp list` shows the server as connected.

Done when every command from step 1 runs through the CLI against the
running app, `check-agent-cli.sh` prints `PASS agent CLI`, the app's repo
has the agent skill from step 6, and a fresh Claude Code session can do a
real task with it.
