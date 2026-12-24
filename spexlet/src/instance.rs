//! One running app, reachable over a Unix socket only its user can open. The first start holds a lock
//! next to the socket; a second start and the other apps talk to the first.
//!
//! One line of JSON there, one back: `{"result": …}` or `{"error": {"code": …, "message": …}}`.

use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Longest request line.
const MAX_LINE: u64 = 1024 * 1024;
/// How long a request may take to arrive.
const ARRIVAL: Duration = Duration::from_secs(5);

/// A code for the asking program, a message for people.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl Failure {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new("bad_request", message)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if self.message.is_empty() {
            &self.code
        } else {
            &self.message
        })
    }
}

/// Tells whether the asking side has hung up and no longer wants the answer.
#[derive(Debug, Clone, Default)]
pub struct Gone(Arc<AtomicBool>);

impl Gone {
    pub fn is_gone(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub enum Start {
    /// The only one; keep the value as long as the app runs.
    First(Instance),
    /// Another one runs already: [`ask`] it.
    Running,
}

/// Lock and socket of the running app. Dropping it gives both free, also for the new version an
/// update starts.
pub struct Instance {
    lock: File,
    socket: PathBuf,
}

/// Try to be the running app.
pub fn claim(socket: &Path) -> io::Result<Start> {
    if let Some(dir) = socket.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(socket.with_extension("lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Start::First(Instance {
            lock,
            socket: socket.into(),
        })),
        Err(TryLockError::WouldBlock) => Ok(Start::Running),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

impl Instance {
    /// Answer from now on, each connection on a thread of its own. A request that is no `R` is
    /// answered with `bad_request`.
    pub fn listen<R: DeserializeOwned + 'static>(
        &self,
        handle: impl Fn(R, &Gone) -> Result<Value, Failure> + Send + Sync + 'static,
    ) -> io::Result<()> {
        // Left over from a crash; the lock says it is ours now.
        let _ = fs::remove_file(&self.socket);
        let listener = UnixListener::bind(&self.socket)?;
        fs::set_permissions(&self.socket, fs::Permissions::from_mode(0o600))?;
        let handle = Arc::new(handle);
        std::thread::Builder::new()
            .name("spexlet-socket".into())
            .spawn(move || {
                for stream in listener.incoming().flatten() {
                    let handle = handle.clone();
                    std::thread::spawn(move || serve(stream, &*handle));
                }
            })?;
        Ok(())
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
        // Closing the file is not enough: a child started at this moment still holds a copy of it.
        let _ = self.lock.unlock();
    }
}

fn serve<R: DeserializeOwned>(
    mut stream: UnixStream,
    handle: &(impl Fn(R, &Gone) -> Result<Value, Failure> + ?Sized),
) {
    let Ok(input) = stream.try_clone() else {
        return;
    };
    let _ = input.set_read_timeout(Some(ARRIVAL));
    let mut input = BufReader::new(input.take(MAX_LINE));
    let mut line = String::new();
    if input.read_line(&mut line).is_err() {
        return;
    }
    let result = match serde_json::from_str(&line) {
        Ok(request) => {
            let gone = Gone::default();
            // Who closes its side right after the request (without a line end) still wants the answer.
            if line.ends_with('\n') {
                let (gone, _) = (gone.clone(), stream.set_read_timeout(None));
                std::thread::spawn(move || {
                    let mut rest = [0; 64];
                    while input.read(&mut rest).is_ok_and(|n| n > 0) {}
                    gone.0.store(true, Ordering::Relaxed);
                });
            }
            handle(request, &gone)
        }
        Err(e) => Err(Failure::bad_request(e.to_string())),
    };
    let reply = match result {
        Ok(value) => json!({ "result": value }),
        Err(error) => json!({ "error": error }),
    };
    let _ = stream.write_all(format!("{reply}\n").as_bytes());
    // Ends the watching thread too.
    let _ = stream.shutdown(std::net::Shutdown::Both);
}

/// Ask the app behind a socket and wait for its answer, at most `patience`. An app that is just
/// starting has no socket yet, so a missing one is tried again for up to `starting`.
pub fn ask(
    socket: &Path,
    request: &impl Serialize,
    starting: Duration,
    patience: Duration,
) -> io::Result<Result<Value, Failure>> {
    #[derive(Deserialize)]
    struct Reply {
        #[serde(default)]
        result: Value,
        error: Option<Failure>,
    }
    const STEP: Duration = Duration::from_millis(100);
    let mut left = starting;
    let mut stream = loop {
        match UnixStream::connect(socket) {
            Ok(stream) => break stream,
            Err(e) if left.is_zero() => return Err(e),
            Err(_) => std::thread::sleep(STEP.min(left)),
        }
        left = left.saturating_sub(STEP);
    };
    stream.set_read_timeout(Some(patience))?;
    let request = serde_json::to_string(request)?;
    stream.write_all(format!("{request}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let reply: Reply = serde_json::from_str(&line).map_err(io::Error::other)?;
    Ok(match reply.error {
        Some(failure) => Err(failure),
        None => Ok(reply.result),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::mpsc;

    const SOON: Duration = Duration::from_secs(3);

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case", tag = "cmd")]
    enum Request {
        Show,
        Find { word: String },
    }

    fn first(socket: &Path) -> Instance {
        match claim(socket).unwrap() {
            Start::First(first) => first,
            Start::Running => panic!("nobody else runs"),
        }
    }

    fn get(socket: &Path, request: &impl Serialize) -> Result<Value, Failure> {
        ask(socket, request, Duration::ZERO, SOON).unwrap()
    }

    #[test]
    fn a_second_start_reaches_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("deep/app.sock");
        let one = first(&socket);
        one.listen(|request, _| match request {
            Request::Show => Err(Failure::new("busy", "not now")),
            Request::Find { word } => Ok(json!([word])),
        })
        .unwrap();
        assert!(matches!(claim(&socket).unwrap(), Start::Running));
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(
            (mode(&socket), mode(socket.parent().unwrap())),
            (0o600, 0o700)
        );

        let word = "zwei\nZeilen".to_string();
        assert_eq!(
            get(&socket, &Request::Find { word }).unwrap(),
            json!(["zwei\nZeilen"])
        );
        let busy = get(&socket, &Request::Show).unwrap_err();
        assert_eq!(
            (busy.code.as_str(), busy.to_string().as_str()),
            ("busy", "not now")
        );
        let odd = get(&socket, &json!({ "cmd": "fly" })).unwrap_err();
        assert_eq!(odd.code, "bad_request");

        drop(one);
        assert!(!socket.exists());
        drop(first(&socket));
    }

    #[test]
    fn the_lock_is_free_at_once_even_while_children_start() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("app.sock");
        let one = first(&socket);
        // What a child has of the file in the moment between fork and exec.
        let copy = one.lock.try_clone().unwrap();
        drop(one);
        drop(first(&socket));
        drop(copy);
    }

    #[test]
    fn a_starting_app_is_waited_for() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("app.sock");
        assert!(ask(&socket, &Request::Show, Duration::ZERO, SOON).is_err());
        let one = first(&socket);
        let late = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            one.listen(|_: Request, _| Ok(json!("here"))).unwrap();
            one
        });
        assert_eq!(
            ask(&socket, &Request::Show, SOON, SOON).unwrap(),
            Ok(json!("here"))
        );
        drop(late.join().unwrap());
    }

    #[test]
    fn hanging_up_is_noticed_but_a_closed_side_is_not_hanging_up() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("app.sock");
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let one = first(&socket);
        one.listen(move |_: Request, gone| {
            let tx = tx.lock().unwrap().clone();
            tx.send("asked").unwrap();
            for _ in 0..20 {
                if gone.is_gone() {
                    tx.send("gone").unwrap();
                    return Ok(Value::Null);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(json!("done"))
        })
        .unwrap();

        let mut app = UnixStream::connect(&socket).unwrap();
        app.write_all(b"{\"cmd\":\"show\"}\n").unwrap();
        assert_eq!(rx.recv_timeout(SOON), Ok("asked"));
        drop(app);
        assert_eq!(rx.recv_timeout(SOON), Ok("gone"));

        let mut app = UnixStream::connect(&socket).unwrap();
        app.write_all(b"{\"cmd\":\"show\"}").unwrap();
        app.shutdown(std::net::Shutdown::Write).unwrap();
        let mut answer = String::new();
        app.read_to_string(&mut answer).unwrap();
        assert_eq!(answer, "{\"result\":\"done\"}\n");
    }
}
