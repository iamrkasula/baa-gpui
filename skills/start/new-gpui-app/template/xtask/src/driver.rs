//! The GPUI Kit driver over standard input, the one transport every platform
//! has. `Driver` starts the debug build and sends one command per line.
//! `drive start` keeps a driven app running between commands: a small relay
//! process holds its stdin and listens on 127.0.0.1 with a random token.
use crate::{NAME, cargo_build, remove_store, temp};
use anyhow::{Context as _, Result, bail};
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

pub struct Driver {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Driver {
    /// Starts the app with the driver on a fresh store at `store`, with seed
    /// data. `env` adds variables (APP_LAYOUT).
    pub fn start(bin: &Path, store: &Path, log: &Path, env: &[(&str, String)]) -> Result<Self> {
        remove_store(store);
        let size = std::env::var("SIZE").unwrap_or_else(|_| "1100x720".into());
        let mut command = Command::new(bin);
        command
            .env("APP_STORE", store)
            .env("APP_SEED", std::env::var("APP_SEED").unwrap_or_else(|_| "1".into()))
            .env("GPUI_KIT_DRIVER", "stdin")
            .env("GPUI_KIT_DRIVER_SIZE", size)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(std::fs::File::create(log)?);
        for (key, value) in env {
            command.env(key, value);
        }
        // Linux: X11, where snap can capture the window (see snap.rs).
        if cfg!(target_os = "linux") {
            command.env_remove("WAYLAND_DISPLAY");
        }
        let mut child = command.spawn().with_context(|| format!("start {}", bin.display()))?;
        let input = child.stdin.take().context("app stdin")?;
        let output = BufReader::new(child.stdout.take().context("app stdout")?);
        let mut driver = Self { child, input, output };
        // The first reply proves the app is up.
        driver.send("windows").with_context(|| format!("the app did not start; see {}", log.display()))?;
        Ok(driver)
    }

    /// Sends one command and returns its JSON reply. Fails on {"ok":false}.
    pub fn send(&mut self, command: &str) -> Result<String> {
        let reply = self.raw(command)?;
        if !reply.contains("\"ok\":true") {
            bail!("{command}: {reply}");
        }
        Ok(reply)
    }

    /// Sends one command and returns the reply, whatever it says.
    pub fn raw(&mut self, command: &str) -> Result<String> {
        writeln!(self.input, "{command}")?;
        self.input.flush()?;
        let mut line = String::new();
        loop {
            line.clear();
            if self.output.read_line(&mut line)? == 0 {
                bail!("the app quit");
            }
            // Skip anything the app itself printed: replies are JSON objects.
            if line.trim_start().starts_with('{') {
                return Ok(line.trim().to_string());
            }
        }
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn quit(mut self) {
        let _ = self.raw("quit");
        let _ = self.child.wait();
    }
}

/// `cargo xtask drive start|stop|<command>`.
pub fn cli(args: &[String]) -> Result<i32> {
    let session = temp("drive.json");
    match args.first().map(String::as_str) {
        None => {
            println!(
                "cargo xtask drive start                 build with the driver, start on a fresh temp store with seed data\n\
                 cargo xtask drive 'click label:Save'    one command; prints the JSON reply\n\
                 cargo xtask drive 'screenshot <png>'\n\
                 cargo xtask drive stop\n\
                 Commands: windows, target <title>, find <selector>, click <target>, type <text>,\n\
                 key secondary-n (cmd on macOS, ctrl elsewhere), scroll <target> 0 -200, drag, resize W H, appearance light|dark,\n\
                 screenshot <png>, record start <mp4>|stop, wait <ms>, frame [n], quit.\n\
                 Selectors: id:<id> label:<text> role:<role> within=<id> nth=<n>."
            );
            Ok(0)
        }
        Some("start") => {
            let _ = std::fs::remove_file(&session);
            cargo_build(false, &["driver"])?;
            // The relay outlives this command: it holds the app's stdin.
            Command::new(std::env::current_exe()?)
                .arg("drive-serve")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(std::fs::File::create(temp("drive-relay.log"))?)
                .spawn()?;
            for _ in 0..600 {
                if session.exists() {
                    println!("started: {}", session.display());
                    return Ok(0);
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            bail!("did not start; see {} and {}", temp("drive.log").display(), temp("drive-relay.log").display())
        }
        Some("stop") => {
            let reply = relay(&session, "quit").unwrap_or_else(|_| "not running".into());
            let _ = std::fs::remove_file(&session);
            println!("stopped ({reply})");
            Ok(0)
        }
        Some(_) => {
            let reply = relay(&session, &args.join(" "))?;
            println!("{reply}");
            Ok(if reply.contains("\"ok\":true") { 0 } else { 1 })
        }
    }
}

/// Sends one command to the relay that `drive start` left running.
fn relay(session: &Path, command: &str) -> Result<String> {
    let info: serde_json::Value = serde_json::from_slice(
        &std::fs::read(session).context("no driven app: run `cargo xtask drive start` first")?,
    )?;
    let port = info["port"].as_u64().context("port")?;
    let token = info["token"].as_str().context("token")?;
    let mut stream = TcpStream::connect(("127.0.0.1", port as u16))?;
    writeln!(stream, "{token}\n{command}")?;
    let mut reply = String::new();
    BufReader::new(stream).read_line(&mut reply)?;
    Ok(reply.trim().to_string())
}

/// The relay behind `drive start`: starts the app, then forwards commands
/// from 127.0.0.1 connections that know the token.
pub fn serve() -> Result<i32> {
    let bin = cargo_build(false, &["driver"])?;
    let mut driver = Driver::start(&bin, &temp("drive.sqlite"), &temp("drive.log"), &[])?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let token = format!("{:x}{:x}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos());
    let session = temp("drive.json");
    std::fs::write(&session, serde_json::json!({ "port": listener.local_addr()?.port(), "token": token }).to_string())?;
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let mut lines = BufReader::new(stream.try_clone()?).lines();
        let (Some(Ok(given)), Some(Ok(command))) = (lines.next(), lines.next()) else { continue };
        if given != token {
            continue;
        }
        let reply = driver.raw(&command).unwrap_or_else(|error| format!("{{\"ok\":false,\"error\":\"{error}\"}}"));
        let _ = writeln!(&stream, "{reply}");
        if command.trim() == "quit" {
            break;
        }
    }
    let _ = std::fs::remove_file(&session);
    let _ = NAME;
    Ok(0)
}
