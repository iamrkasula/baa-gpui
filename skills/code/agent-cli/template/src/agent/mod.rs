//! The agent CLI and MCP server (bama-gpui agent-cli skill).
//!
//! The app binary is the CLI: `__CLI_NAME__ items list` sends one JSON line to the
//! running app over a Unix socket, the app runs the command on the main thread
//! through the same model code as its buttons, and sends one JSON line back.
//!
//! - `commands.rs`  the command table and what each command does. Edit this one.
//! - `cli.rs`       argument parsing, help, output, exit codes, starting the app
//! - `socket.rs`    the socket: path, server in the app, client in the CLI
//! - `mcp.rs`       `__CLI_NAME__ mcp`: the same commands as MCP tools over stdio
pub mod cli;
pub mod commands;
pub mod mcp;
pub mod socket;

use serde_json::{Map, Value, json};

pub const CLI_NAME: &str = "__CLI_NAME__";

/// Arguments as they travel over the socket: `{"title": "Buy milk", "limit": 10}`.
pub type Args = Map<String, Value>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Integer,
    Flag,
}

pub struct Param {
    pub name: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub help: &'static str,
}

/// One thing a person can do in the window, as a command.
pub struct Spec {
    /// `<noun> <verb>`, lowercase: `items add`.
    pub name: &'static str,
    pub summary: &'static str,
    /// A full command line an agent can copy.
    pub example: &'static str,
    pub params: &'static [Param],
    /// Changes nothing. MCP clients can run it without asking.
    pub read_only: bool,
    /// Deletes, sends, or overwrites. Does nothing without `--yes`.
    pub destructive: bool,
}

impl Spec {
    pub fn tool_name(&self) -> String {
        self.name.replace(' ', "_")
    }

    pub fn description(&self) -> String {
        format!("{}\nExample: {}", self.summary, self.example)
    }

    pub fn input_schema(&self) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for param in self.params {
            let kind = match param.kind {
                Kind::Text => "string",
                Kind::Integer => "integer",
                Kind::Flag => "boolean",
            };
            properties.insert(param.name.into(), json!({ "type": kind, "description": param.help }));
            if param.required {
                required.push(param.name);
            }
        }
        if self.destructive {
            properties.insert("yes".into(), json!({ "type": "boolean", "description": "Do it. Without it, only report what would change." }));
        }
        json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
    }
}

pub fn spec(name: &str) -> Option<&'static Spec> {
    commands::SPECS.iter().find(|spec| spec.name == name)
}

/// An error an agent can act on: a stable code and a message that says what to do next.
#[derive(Debug)]
pub struct AgentError {
    pub code: &'static str,
    pub message: String,
}

impl AgentError {
    pub fn usage(message: impl Into<String>) -> Self {
        Self { code: "usage", message: message.into() }
    }
    pub fn not_found(message: impl Into<String>) -> Self {
        Self { code: "not_found", message: message.into() }
    }
    pub fn invalid(message: impl Into<String>) -> Self {
        Self { code: "invalid", message: message.into() }
    }
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self { code: "app_unavailable", message: message.into() }
    }

    pub fn exit_code(&self) -> i32 {
        match self.code {
            "usage" => 2,
            "not_found" => 3,
            "app_unavailable" => 4,
            _ => 1,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({ "ok": false, "error": { "code": self.code, "message": self.message } })
    }

    pub fn from_json(value: &Value) -> Self {
        let code = match value["error"]["code"].as_str().unwrap_or("error") {
            "usage" => "usage",
            "not_found" => "not_found",
            "invalid" => "invalid",
            "app_unavailable" => "app_unavailable",
            _ => "error",
        };
        Self { code, message: value["error"]["message"].as_str().unwrap_or("the app sent no message").to_string() }
    }
}

pub type Outcome = Result<Value, AgentError>;

/// Reads a typed argument, with an error that says how to fix it.
pub fn text<'a>(args: &'a Args, name: &str) -> Option<&'a str> {
    args.get(name).and_then(Value::as_str)
}

pub fn integer(args: &Args, name: &str) -> Option<i64> {
    args.get(name).and_then(Value::as_i64)
}

pub fn flag(args: &Args, name: &str) -> bool {
    args.get(name).and_then(Value::as_bool).unwrap_or(false)
}
