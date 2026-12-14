//! `__CLI_NAME__ mcp`: an MCP server over stdio. One tool per CLI command, run
//! through the same socket, so Claude Desktop and Claude Code see the same app.
use super::{AgentError, CLI_NAME, commands::SPECS};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

pub fn serve() {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            let error = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "parse error" } });
            let _ = writeln!(stdout, "{error}");
            continue;
        };
        let Some(id) = message.get("id").cloned() else { continue }; // a notification: no answer
        let reply = match handle(&message) {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, text)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": text } }),
        };
        let _ = writeln!(stdout, "{reply}");
        let _ = stdout.flush();
    }
}

fn handle(message: &Value) -> Result<Value, (i64, String)> {
    match message["method"].as_str().unwrap_or_default() {
        "initialize" => {
            let version = message["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18");
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": CLI_NAME, "version": env!("CARGO_PKG_VERSION") },
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": SPECS.iter().map(|spec| json!({
            "name": spec.tool_name(),
            "description": spec.description(),
            "inputSchema": spec.input_schema(),
            "annotations": { "readOnlyHint": spec.read_only, "destructiveHint": spec.destructive },
        })).collect::<Vec<_>>() })),
        "tools/call" => {
            let name = message["params"]["name"].as_str().unwrap_or_default();
            let spec = SPECS
                .iter()
                .find(|spec| spec.tool_name() == name)
                .ok_or((-32602, format!("unknown tool {name}")))?;
            let args = message["params"]["arguments"].as_object().cloned().unwrap_or_default();
            let outcome = check(spec, &args).and_then(|()| super::socket::send(spec.name, &args, true));
            Ok(match outcome {
                Ok(value) => json!({ "content": [{ "type": "text", "text": value.to_string() }], "isError": false }),
                Err(error) => json!({ "content": [{ "type": "text", "text": error.to_json().to_string() }], "isError": true }),
            })
        }
        other => Err((-32601, format!("unknown method {other}"))),
    }
}

/// The same checks as the CLI parser: required params present, no unknown ones.
fn check(spec: &super::Spec, args: &super::Args) -> Result<(), AgentError> {
    for key in args.keys() {
        let known = spec.params.iter().any(|param| param.name == key) || (spec.destructive && key == "yes");
        if !known {
            return Err(AgentError::usage(format!("`{}` has no parameter {key}", spec.name)));
        }
    }
    if let Some(missing) = spec.params.iter().find(|param| param.required && !args.contains_key(param.name)) {
        return Err(AgentError::usage(format!("missing {}. Example: {}", missing.name, spec.example)));
    }
    Ok(())
}
