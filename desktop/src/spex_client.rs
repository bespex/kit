//! Client for Spex, the AI companion of the Spexlets: checks whether Spex has a working AI access,
//! connects to its Unix domain socket (starting `spex --background` on demand) and exchanges one
//! JSON line per request.

use std::fmt;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::Serialize;
use serde_json::{Map, Value};

/// Default read timeout for UI hand-off commands (`about`, `cards`).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

/// Summary of the configured Spex AI access from `ai.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpexInfo {
    /// Human-readable provider or endpoint name (`name` in `ai.json`).
    pub name: String,
    /// `true` when `place == "device"` (local model), `false` otherwise.
    pub on_device: bool,
}

/// Error returned when talking to Spex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpexError {
    /// Machine-readable error code returned by Spex (e.g. `"offline"`, `"limit"`, `"bad_request"`).
    pub code: Option<String>,
    /// Human-readable description.
    pub message: String,
}

impl fmt::Display for SpexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SpexError {}

impl From<io::Error> for SpexError {
    fn from(err: io::Error) -> Self {
        Self {
            code: None,
            message: err.to_string(),
        }
    }
}

/// Tests keep the file and the socket of Spex in a folder of their own.
pub fn test_dir() -> Option<PathBuf> {
    std::env::var_os("SPEX_CONFIG_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// Path to Spex's readiness descriptor (`ai.json`).
pub fn ready_file() -> Option<PathBuf> {
    let dir = test_dir().or_else(|| Some(dirs::config_dir()?.join("bespex")))?;
    Some(dir.join("ai.json"))
}

/// Path to Spex's Unix domain socket (`spex.sock`).
pub fn socket_path() -> Option<PathBuf> {
    match test_dir() {
        Some(dir) => Some(dir.join("spex.sock")),
        None => Some(dirs::runtime_dir()?.join("bespex/spex.sock")),
    }
}

/// Parses `ai.json` and returns [`SpexInfo`] only when `schema == 1` and `ready == true`.
pub fn parse_ready(text: &str) -> Option<SpexInfo> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v["schema"] != 1 || v["ready"] != true {
        return None;
    }
    Some(SpexInfo {
        name: v["name"].as_str().unwrap_or_default().to_string(),
        on_device: v["place"] == "device",
    })
}

/// Reads Spex's current readiness info from disk.
pub fn info() -> Option<SpexInfo> {
    let text = std::fs::read_to_string(ready_file()?).ok()?;
    parse_ready(&text)
}

/// Whether Spex reports a working AI access.
pub fn is_ready() -> bool {
    info().is_some()
}

/// Connects to `socket`; if Spex is not running yet, launches `spex --background` and waits briefly
/// for the socket to appear.
pub fn connect(socket: &Path) -> io::Result<UnixStream> {
    if let Ok(stream) = UnixStream::connect(socket) {
        return Ok(stream);
    }
    let mut child = Command::new("spex")
        .arg("--background")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Reap in the background so we never leave a zombie behind.
    std::thread::spawn(move || child.wait());
    let mut last = io::Error::from(io::ErrorKind::NotFound);
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(150));
        match UnixStream::connect(socket) {
            Ok(stream) => return Ok(stream),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Sends one JSON line and reads one JSON reply line.
pub fn exchange(
    mut stream: UnixStream,
    request: &Value,
    timeout: Duration,
) -> Result<Value, SpexError> {
    stream.set_read_timeout(Some(timeout))?;
    stream.write_all(format!("{request}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let mut reply: Value = serde_json::from_str(&line).map_err(|e| SpexError {
        code: None,
        message: e.to_string(),
    })?;
    if reply["error"].is_object() {
        let code = reply["error"]["code"].as_str().map(str::to_string);
        let message = reply["error"]["message"]
            .as_str()
            .or(code.as_deref())
            .unwrap_or("spex error")
            .to_string();
        return Err(SpexError { code, message });
    }
    Ok(reply["result"].take())
}

/// Connects to Spex's default socket and exchanges one JSON request.
pub fn send(request: &Value, timeout: Duration) -> Result<Value, SpexError> {
    let socket = socket_path().ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    exchange(connect(&socket)?, request, timeout)
}

/// Opens Spex's window on an item from `app` (e.g. Daylet `event`/`day`, Tasqlet `task`/`idea`,
/// Maillet `inbox`).
pub fn about(
    app: &str,
    kind: &str,
    id: Option<&str>,
    title: Option<&str>,
) -> Result<(), SpexError> {
    let mut obj = Map::new();
    obj.insert("cmd".into(), Value::String("about".into()));
    obj.insert("app".into(), Value::String(app.into()));
    obj.insert("kind".into(), Value::String(kind.into()));
    if let Some(id) = id {
        obj.insert("id".into(), Value::String(id.into()));
    }
    if let Some(title) = title {
        obj.insert("title".into(), Value::String(title.into()));
    }
    send(&Value::Object(obj), DEFAULT_TIMEOUT).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::net::UnixListener;

    #[test]
    fn only_a_working_access_counts() {
        assert_eq!(
            parse_ready(r#"{"schema":1,"ready":true,"place":"cloud","name":"api.example.com"}"#),
            Some(SpexInfo {
                name: "api.example.com".into(),
                on_device: false,
            })
        );
        assert_eq!(
            parse_ready(r#"{"schema":1,"ready":true,"place":"device","name":"local"}"#),
            Some(SpexInfo {
                name: "local".into(),
                on_device: true,
            })
        );
        assert_eq!(parse_ready(r#"{"schema":1,"ready":false}"#), None);
        assert_eq!(parse_ready(r#"{"schema":2,"ready":true}"#), None);
        assert_eq!(parse_ready("nonsense"), None);
    }

    #[test]
    fn hands_over_one_line_and_hears_what_went_wrong() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("spex.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let spex = std::thread::spawn(move || {
            let mut heard = vec![];
            for answer in [
                r#"{"result":{"ok":true}}"#,
                r#"{"error":{"code":"bad_request","message":"no"}}"#,
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap();
                heard.push(line);
                writeln!(stream, "{answer}").unwrap();
            }
            heard
        });
        let request = json!({ "cmd": "about", "title": "Line\nbreak" });
        let ok = exchange(connect(&path).unwrap(), &request, DEFAULT_TIMEOUT).unwrap();
        assert_eq!(ok, json!({ "ok": true }));
        let refused = exchange(connect(&path).unwrap(), &request, DEFAULT_TIMEOUT).unwrap_err();
        assert_eq!(refused.code.as_deref(), Some("bad_request"));
        assert_eq!(refused.message, "no");
        let heard = spex.join().unwrap();
        assert_eq!(serde_json::from_str::<Value>(&heard[0]).unwrap(), request);
    }
}
