extern crate gpui_kit as gpui;

fn main() {
    // `__APP_NAME__ <command>` is the agent CLI; anything else opens the app.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if __CRATE_NAME__::agent::cli::is_command(&args) {
        std::process::exit(__CRATE_NAME__::agent::cli::main(args));
    }
    __CRATE_NAME__::run();
}
