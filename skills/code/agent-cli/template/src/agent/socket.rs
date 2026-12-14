//! The socket between the CLI and the running app. One JSON line each way.
use super::{AgentError, Args, Outcome};
use gpui_kit::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

/// `APP_AGENT_SOCKET`, or `<APP_STORE>.sock` for a test copy, or the app's support folder.
/// A socket path must stay under 104 bytes.
pub fn path() -> PathBuf {
    if let Ok(path) = std::env::var("APP_AGENT_SOCKET") {
        return path.into();
    }
    if let Ok(store) = std::env::var("APP_STORE") {
        return format!("{store}.sock").into();
    }
    crate::store::support_dir().join("agent.sock")
}

type Request = (String, Args, std::sync::mpsc::Sender<Value>);

/// Starts the server in the app. Commands run on the main thread, one at a time.
pub fn listen(cx: &mut App) {
    let path = path();
    let _ = std::fs::remove_file(&path);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let listener = match UnixListener::bind(&path) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("agent socket {}: {error}", path.display());
            return;
        }
    };
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    let (sender, receiver) = async_channel::unbounded::<Request>();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let sender = sender.clone();
            std::thread::spawn(move || serve(stream, sender));
        }
    });
    cx.spawn(async move |cx| {
        while let Ok((command, args, reply)) = receiver.recv().await {
            let outcome = cx.update(|cx| super::commands::run(&command, &args, cx));
            let _ = reply.send(match outcome {
                Ok(value) => json!({ "ok": true, "result": value }),
                Err(error) => error.to_json(),
            });
        }
    })
    .detach();
    cx.on_app_quit(move |_| {
        let _ = std::fs::remove_file(&path);
        async {}
    })
    .detach();
}

fn serve(stream: UnixStream, sender: async_channel::Sender<Request>) {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let reply = match serde_json::from_str::<Value>(&line) {
        Ok(request) => {
            let command = request["command"].as_str().unwrap_or_default().to_string();
            let args = request["args"].as_object().cloned().unwrap_or_default();
            let (reply_sender, reply_receiver) = std::sync::mpsc::channel();
            if sender.send_blocking((command, args, reply_sender)).is_err() {
                AgentError::unavailable("the app is quitting").to_json()
            } else {
                reply_receiver.recv_timeout(Duration::from_secs(60)).unwrap_or_else(|_| {
                    AgentError::unavailable("the app did not answer in 60 seconds").to_json()
                })
            }
        }
        Err(error) => AgentError::usage(format!("bad request: {error}")).to_json(),
    };
    let mut stream = &stream;
    let _ = writeln!(stream, "{reply}");
}

/// Sends one command from the CLI. Starts the app in the background when it is
/// not running, unless `launch` is false.
pub fn send(command: &str, args: &Args, launch: bool) -> Outcome {
    let path = path();
    let stream = match UnixStream::connect(&path) {
        Ok(stream) => stream,
        Err(_) if launch => {
            start_app()?;
            wait_for(&path)?
        }
        Err(_) => {
            return Err(AgentError::unavailable(format!(
                "{} is not running. Open it, or drop --no-launch",
                crate::store::APP_NAME
            )));
        }
    };
    stream.set_read_timeout(Some(Duration::from_secs(70))).ok();
    let mut writer = &stream;
    writeln!(writer, "{}", json!({ "command": command, "args": args }))
        .map_err(|error| AgentError::unavailable(format!("could not send to the app: {error}")))?;
    let mut line = String::new();
    BufReader::new(&stream)
        .read_line(&mut line)
        .map_err(|error| AgentError::unavailable(format!("no answer from the app: {error}")))?;
    let reply: Value = serde_json::from_str(&line)
        .map_err(|_| AgentError::unavailable("the app sent an answer that is not JSON"))?;
    if reply["ok"].as_bool() == Some(true) { Ok(reply["result"].clone()) } else { Err(AgentError::from_json(&reply)) }
}

/// The installed app opens with `open -g` (in the background). A test copy
/// (APP_STORE set) or a debug build starts this binary directly, so it keeps
/// the environment.
fn start_app() -> Result<(), AgentError> {
    let exe = std::env::current_exe().map_err(|error| AgentError::unavailable(error.to_string()))?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let bundle = exe.ancestors().find(|path| path.extension().is_some_and(|ext| ext == "app"));
    let mut command = match bundle {
        Some(bundle) if std::env::var_os("APP_STORE").is_none() => {
            let mut open = std::process::Command::new("open");
            open.arg("-g").arg(bundle);
            open
        }
        _ => std::process::Command::new(&exe),
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| AgentError::unavailable(format!("could not start the app: {error}")))
}

fn wait_for(path: &std::path::Path) -> Result<UnixStream, AgentError> {
    for _ in 0..100 {
        if let Ok(stream) = UnixStream::connect(path) {
            return Ok(stream);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(AgentError::unavailable(format!("{} did not start in 10 seconds", crate::store::APP_NAME)))
}
