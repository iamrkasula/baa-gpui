//! The connection between the CLI and the running app. One JSON line each way.
//! macOS and Linux: a Unix socket that only this user can open (mode 0600).
//! Windows: a TCP socket on 127.0.0.1. The file at `path()` holds its port and
//! a random token, in the user's own data folder; a client sends the token first.
use super::{AgentError, Args, Outcome};
use gpui_kit::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::{UnixListener as Listener, UnixStream as Stream};
#[cfg(windows)]
use std::net::{TcpListener as Listener, TcpStream as Stream};

/// `APP_AGENT_SOCKET`, or `<APP_STORE>.sock` for a test copy, or the app's data folder.
/// A Unix socket path must stay under 104 bytes. On Windows this file holds the port.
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
    let (listener, token) = match bind(&path) {
        Ok(bound) => bound,
        Err(error) => {
            eprintln!("agent socket {}: {error}", path.display());
            return;
        }
    };
    let (sender, receiver) = async_channel::unbounded::<Request>();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let sender = sender.clone();
            let token = token.clone();
            std::thread::spawn(move || serve(stream, &token, sender));
        }
    });
    cx.spawn(async move |cx| {
        while let Ok((command, args, reply)) = receiver.recv().await {
            if command == "__quit" && crate::store::is_overridden() {
                let _ = reply.send(json!({ "ok": true, "result": "quitting" }));
                cx.update(|cx| cx.quit());
                continue;
            }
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

#[cfg(unix)]
fn bind(path: &Path) -> std::io::Result<(Listener, String)> {
    use std::os::unix::fs::PermissionsExt;
    let listener = Listener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok((listener, String::new()))
}

#[cfg(windows)]
fn bind(path: &Path) -> std::io::Result<(Listener, String)> {
    let listener = Listener::bind("127.0.0.1:0")?;
    let token = new_token();
    let info = json!({ "port": listener.local_addr()?.port(), "token": token });
    std::fs::write(path, info.to_string())?;
    Ok((listener, token))
}

/// 128 random bits from the OS, through std's hasher seeds.
#[cfg(windows)]
fn new_token() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2)
        .map(|_| {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos());
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

#[cfg(unix)]
fn connect(path: &Path) -> std::io::Result<Stream> {
    Stream::connect(path)
}

#[cfg(windows)]
fn connect(path: &Path) -> std::io::Result<Stream> {
    let info: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let port = info["port"].as_u64().unwrap_or_default() as u16;
    let mut stream = Stream::connect(("127.0.0.1", port))?;
    writeln!(stream, "{}", info["token"].as_str().unwrap_or_default())?;
    Ok(stream)
}

fn serve(stream: Stream, token: &str, sender: async_channel::Sender<Request>) {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    // Windows: the first line is the token from the port file.
    if !token.is_empty() {
        if reader.read_line(&mut line).is_err() || line.trim() != token {
            return;
        }
        line.clear();
    }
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
    let stream = match connect(&path) {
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

/// The app binary sits next to this CLI (Contents/MacOS in the .app, where
/// ~/.local/bin/<cli> links to; ~/.local/bin on Linux; target/debug in
/// development) or one folder up (%LOCALAPPDATA%\Programs\<App>\bin on
/// Windows). On macOS the installed app opens with `open -g` (in the
/// background). A test copy (APP_STORE set) starts the binary directly, so it
/// keeps the environment.
fn start_app() -> Result<(), AgentError> {
    let exe = std::env::current_exe().map_err(|error| AgentError::unavailable(error.to_string()))?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let file = format!("{}{}", crate::store::APP_NAME, std::env::consts::EXE_SUFFIX);
    let app = exe
        .ancestors()
        .skip(1)
        .take(2)
        .map(|folder| folder.join(&file))
        .find(|path| path.exists())
        .ok_or_else(|| AgentError::unavailable(format!("{file} is not next to this CLI ({})", exe.display())))?;
    let bundle = app.ancestors().find(|path| path.extension().is_some_and(|ext| ext == "app"));
    let mut command = match bundle {
        Some(bundle) if cfg!(target_os = "macos") && std::env::var_os("APP_STORE").is_none() => {
            let mut open = std::process::Command::new("open");
            open.arg("-g").arg(bundle);
            open
        }
        _ => std::process::Command::new(&app),
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| AgentError::unavailable(format!("could not start the app: {error}")))
}

fn wait_for(path: &Path) -> Result<Stream, AgentError> {
    for _ in 0..100 {
        if let Ok(stream) = connect(path) {
            return Ok(stream);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(AgentError::unavailable(format!("{} did not start in 10 seconds", crate::store::APP_NAME)))
}
