//! The helper's relay (`sudomail-mcp`, or `sudomail --mcp` where only one program can be
//! started, as in an AppImage): std only, shared by both.

use super::place;

use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// How long to wait for Sudomail to start and listen.
const STARTING: Duration = Duration::from_secs(20);

/// Relays until either side ends; what it says on failure goes to stderr.
pub fn run() -> ExitCode {
    if std::env::args().any(|arg| arg == "--version") {
        println!(
            "sudomail-mcp {} (protocol {})",
            env!("CARGO_PKG_VERSION"),
            place::VERSION
        );
        return ExitCode::SUCCESS;
    }
    let Some(path) = place::socket() else {
        return fail("can't tell where Sudomail listens (no home or runtime folder)");
    };
    let mut stream = match connect(&path) {
        Ok(stream) => stream,
        Err(error) => return fail(&error),
    };
    // The greeting, then the app's answer.
    let mut hello = place::GREETING.to_vec();
    hello.push(place::VERSION);
    let mut answer = [0u8; 1];
    if stream.write_all(&hello).is_err() || stream.read_exact(&mut answer).is_err() {
        return fail("Sudomail closed the connection");
    }
    if answer[0] != place::ACCEPTED {
        return fail(place::refusal(answer[0]));
    }
    relay(stream);
    ExitCode::SUCCESS
}

fn fail(why: &str) -> ExitCode {
    eprintln!("sudomail-mcp: {why}");
    ExitCode::FAILURE
}

/// Copies stdin to Sudomail and Sudomail to stdout until either side ends.
fn relay(stream: Stream) {
    let Ok(mut to_app) = stream.try_clone() else {
        return;
    };
    let mut from_app = stream;
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut std::io::stdin().lock(), &mut to_app);
        // The assistant hung up: let Sudomail know, so the session ends there too.
        shut_writing(&to_app);
    });
    let mut out = std::io::stdout().lock();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match from_app.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                // Flushed at once: a reply must not wait in a buffer.
                if out.write_all(&buffer[..read]).is_err() || out.flush().is_err() {
                    break;
                }
            }
        }
    }
}

#[cfg(unix)]
type Stream = std::os::unix::net::UnixStream;
#[cfg(windows)]
type Stream = PipeFile;

#[cfg(unix)]
fn shut_writing(stream: &Stream) {
    let _ = stream.shutdown(std::net::Shutdown::Write);
}

/// Connects, starting Sudomail first if nothing listens.
fn connect(path: &std::path::Path) -> Result<Stream, String> {
    if let Ok(stream) = open(path) {
        return Ok(stream);
    }
    start_sudomail()?;
    let started = Instant::now();
    loop {
        std::thread::sleep(Duration::from_millis(250));
        if let Ok(stream) = open(path) {
            return Ok(stream);
        }
        if started.elapsed() > STARTING {
            return Err(
                "Sudomail isn't listening: open Sudomail and turn assistants on in Settings › Assistants MCP"
                    .into(),
            );
        }
    }
}

#[cfg(unix)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> {
    Stream::connect(path)
}

/// Starts Sudomail without bringing it forward.
#[cfg(target_os = "macos")]
fn start_sudomail() -> Result<(), String> {
    // The app this helper is inside, if it is (Sudomail.app/Contents/MacOS/sudomail-mcp), else
    // whichever Sudomail Launch Services knows.
    let bundle = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.parent()?.parent()?.to_path_buf()))
        .filter(|app| app.extension().is_some_and(|ext| ext == "app"));
    let mut open = std::process::Command::new("/usr/bin/open");
    open.arg("-g");
    match bundle {
        Some(app) => open.arg(app),
        None => open.args(["-b", "com.sudomail.app"]),
    };
    let status = open
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .map_err(|error| format!("couldn't start Sudomail: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("couldn't start Sudomail: is it installed?".into())
    }
}

/// Starts the `sudomail` beside this helper (both are installed together).
#[cfg(not(target_os = "macos"))]
fn start_sudomail() -> Result<(), String> {
    // In an AppImage, the image itself (`sudomail --mcp` runs from inside it).
    let image = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let name = if cfg!(windows) {
        "sudomail.exe"
    } else {
        "sudomail"
    };
    let app = image
        .or_else(|| exe.parent().map(|dir| dir.join(name)))
        .filter(|app| app.exists())
        .ok_or("couldn't find Sudomail beside sudomail-mcp: open Sudomail yourself")?;
    std::process::Command::new(app)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("couldn't start Sudomail: {error}"))
}

/// A named pipe, opened as a file (overlapped I/O isn't needed: one reader thread and one
/// writer thread).
#[cfg(windows)]
struct PipeFile(std::sync::Arc<std::fs::File>);

#[cfg(windows)]
impl PipeFile {
    fn try_clone(&self) -> std::io::Result<PipeFile> {
        Ok(PipeFile(self.0.clone()))
    }
}

#[cfg(windows)]
impl Read for PipeFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        (&*self.0).read(buf)
    }
}

#[cfg(windows)]
impl Write for PipeFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        (&*self.0).write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        (&*self.0).flush()
    }
}

#[cfg(windows)]
fn shut_writing(_stream: &Stream) {
    // A pipe can't be half closed: the helper ends when stdin does, closing it.
    std::process::exit(0);
}

#[cfg(windows)]
fn open(path: &std::path::Path) -> std::io::Result<Stream> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)?;
    Ok(PipeFile(std::sync::Arc::new(file)))
}
