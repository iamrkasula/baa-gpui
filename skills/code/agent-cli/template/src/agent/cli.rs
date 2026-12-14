//! `__CLI_NAME__ <noun> <verb> [--option value] [--json]`: parsing, help, output, exit codes.
use super::{AgentError, Args, CLI_NAME, Kind, Spec, commands::SPECS, spec};
use serde_json::{Value, json};

/// Whether the arguments are a CLI command, not app flags (`--selftest`) or a file to open.
pub fn is_command(args: &[String]) -> bool {
    match args.first().map(String::as_str) {
        None => false,
        Some("help" | "mcp" | "--help" | "-h" | "--version") => true,
        Some(first) => !first.starts_with('-') && !std::path::Path::new(first).exists(),
    }
}

/// Runs the CLI and returns the exit code.
pub fn main(args: Vec<String>) -> i32 {
    let json = args.iter().any(|arg| arg == "--json");
    match run(args) {
        Ok(Some(value)) => {
            if json {
                println!("{value}");
            } else {
                print_plain(&value);
            }
            0
        }
        Ok(None) => 0,
        Err(error) => {
            if json {
                println!("{}", error.to_json());
            } else {
                eprintln!("{CLI_NAME}: {}", error.message);
            }
            error.exit_code()
        }
    }
}

fn run(args: Vec<String>) -> Result<Option<Value>, AgentError> {
    let words: Vec<&str> = args.iter().map(String::as_str).filter(|arg| !arg.starts_with("--")).collect();
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    match words.first().copied() {
        _ if has("--help") || args.iter().any(|arg| arg == "-h") => {
            print_help();
            return Ok(None);
        }
        _ if has("--version") => {
            println!("{CLI_NAME} {}", env!("CARGO_PKG_VERSION"));
            return Ok(None);
        }
        None | Some("help") if has("--json") => {
            println!("{}", help_json());
            return Ok(None);
        }
        None | Some("help") if words.len() <= 1 => {
            print_help();
            return Ok(None);
        }
        Some("help") => {
            let name = words[1..].join(" ");
            let spec = spec(&name).ok_or_else(|| unknown(&name))?;
            print_command_help(spec);
            return Ok(None);
        }
        Some("mcp") => {
            super::mcp::serve();
            return Ok(None);
        }
        _ => {}
    }
    let (spec, rest) = find_spec(&args)?;
    let parsed = parse(spec, rest)?;
    super::socket::send(spec.name, &parsed, !has("--no-launch")).map(Some)
}

/// The longest command name that the leading words spell: `items add`, then `status`.
fn find_spec(args: &[String]) -> Result<(&'static Spec, &[String]), AgentError> {
    for words in [2, 1] {
        if args.len() >= words && args[..words].iter().all(|arg| !arg.starts_with('-')) {
            if let Some(spec) = spec(&args[..words].join(" ")) {
                return Ok((spec, &args[words..]));
            }
        }
    }
    let name: Vec<&str> = args.iter().take_while(|arg| !arg.starts_with('-')).map(String::as_str).collect();
    Err(unknown(&name.join(" ")))
}

fn unknown(name: &str) -> AgentError {
    AgentError::usage(format!("unknown command `{name}`. Run `{CLI_NAME} help` for the list"))
}

/// Checks options against the command's params. `--json`, `--no-launch`, and
/// (for destructive commands) `--yes` are global.
pub fn parse(spec: &Spec, rest: &[String]) -> Result<Args, AgentError> {
    let mut args = Args::new();
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        let Some(name) = arg.strip_prefix("--") else {
            return Err(AgentError::usage(format!("unexpected `{arg}`. Example: {}", spec.example)));
        };
        match name {
            "json" | "no-launch" => continue,
            "yes" if spec.destructive => {
                args.insert("yes".into(), true.into());
                continue;
            }
            _ => {}
        }
        let param = spec.params.iter().find(|param| param.name == name).ok_or_else(|| {
            AgentError::usage(format!("`{}` has no option --{name}. Run `{CLI_NAME} help {}`", spec.name, spec.name))
        })?;
        let value = match param.kind {
            Kind::Flag => true.into(),
            Kind::Text | Kind::Integer => {
                let raw = iter.next().ok_or_else(|| {
                    AgentError::usage(format!("--{name} needs a value. Example: {}", spec.example))
                })?;
                if param.kind == Kind::Integer {
                    raw.parse::<i64>()
                        .map_err(|_| AgentError::usage(format!("--{name} takes a whole number, not `{raw}`")))?
                        .into()
                } else {
                    raw.clone().into()
                }
            }
        };
        args.insert(name.into(), value);
    }
    if let Some(missing) = spec.params.iter().find(|param| param.required && !args.contains_key(param.name)) {
        return Err(AgentError::usage(format!("missing --{}. Example: {}", missing.name, spec.example)));
    }
    Ok(args)
}

pub fn help_json() -> Value {
    let commands: Vec<Value> = SPECS
        .iter()
        .map(|spec| {
            json!({
                "name": spec.name,
                "description": spec.description(),
                "inputSchema": spec.input_schema(),
                "readOnly": spec.read_only,
                "destructive": spec.destructive,
            })
        })
        .collect();
    json!({ "name": CLI_NAME, "version": env!("CARGO_PKG_VERSION"), "commands": commands })
}

fn print_help() {
    println!("{CLI_NAME}: drive {} from the command line. It talks to the running app.\n", crate::store::APP_NAME);
    let width = SPECS.iter().map(|spec| spec.name.len()).max().unwrap_or(0);
    for spec in SPECS {
        let mark = if spec.destructive { "  (needs --yes)" } else { "" };
        println!("  {:width$}  {}{mark}", spec.name, spec.summary);
    }
    println!("\nOptions for every command: --json (one JSON object on stdout), --no-launch.");
    println!("Exit codes: 0 ok, 1 failed, 2 usage, 3 not found, 4 app unavailable.");
    println!("Run `{CLI_NAME} help <command>` for its options and an example.");
}

fn print_command_help(spec: &Spec) {
    println!("{CLI_NAME} {}: {}\n", spec.name, spec.summary);
    for param in spec.params {
        let value = match param.kind {
            Kind::Flag => "",
            Kind::Text => " <text>",
            Kind::Integer => " <number>",
        };
        let required = if param.required { " (required)" } else { "" };
        println!("  --{}{value}  {}{required}", param.name, param.help);
    }
    if spec.destructive {
        println!("  --yes  Do it. Without it, only shows what would change.");
    }
    println!("\nExample: {}", spec.example);
}

/// Short lines for people: one per item in a list, `key: value` otherwise.
fn print_plain(value: &Value) {
    if let Some(items) = value.get("items").and_then(Value::as_array) {
        for item in items {
            let star = if item["starred"].as_bool() == Some(true) { "*" } else { " " };
            println!("{star} {:>5}  {}", item["id"], item["title"].as_str().unwrap_or_default());
        }
        if let Some(next) = value.get("nextOffset").and_then(Value::as_u64) {
            eprintln!("{} of {}. More with --offset {next}", items.len(), value["total"]);
        }
        return;
    }
    if let Some(object) = value.as_object() {
        for (key, value) in object {
            match value {
                Value::String(text) => println!("{key}: {text}"),
                Value::Object(_) => println!("{key}: {}", serde_json::to_string(value).unwrap_or_default()),
                other => println!("{key}: {other}"),
            }
        }
    }
}
