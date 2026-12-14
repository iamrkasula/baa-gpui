//! The agent CLI and MCP server, as its own small console program next to the
//! app: `__CLI_NAME__ help`. It talks to the running app over agent::socket and
//! starts the app when it is not running. A console program on every
//! platform, so Windows terminals wait for it and show its output.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(__CRATE_NAME__::agent::cli::main(args));
}
