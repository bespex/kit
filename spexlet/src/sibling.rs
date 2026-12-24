//! Another Spexlet: is it there, what can it do, ask it. An app that is missing or too old is no
//! error to show: what it cannot do is simply not offered.

use std::env;
use std::fmt;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::instance::{Failure, ask};
use crate::place;
use crate::tools::Request;

/// How long an app may take to start.
const STARTING: Duration = Duration::from_secs(12);
/// How long an answer may take; an app may ask its servers first.
const PATIENCE: Duration = Duration::from_secs(90);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// It is not installed.
    Missing,
    /// It does not know the request, or runs without a socket: a version from before.
    Old,
    /// It runs, but gives no answer.
    Silent(String),
    /// It says no.
    Refused(Failure),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Trouble::Missing => f.write_str("it is not installed"),
            Trouble::Old => f.write_str("the running version is too old"),
            Trouble::Silent(why) => write!(f, "it does not answer: {why}"),
            Trouble::Refused(failure) => failure.fmt(f),
        }
    }
}

/// The file of a program in the `PATH`.
pub fn program(name: &str) -> Option<PathBuf> {
    let runs = |p: &PathBuf| {
        fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(runs)
}

/// Another app, by the name of its command.
#[derive(Debug, Clone)]
pub struct Sibling {
    app: String,
    /// What it is started with so it opens no window, e.g. `--background`.
    quiet: Vec<String>,
    socket: PathBuf,
}

impl Sibling {
    pub fn new(app: &str, quiet: &[&str]) -> Self {
        Self {
            app: app.into(),
            quiet: quiet.iter().map(|a| a.to_string()).collect(),
            socket: place::socket(app, None),
        }
    }

    /// Whether to offer anything that needs it.
    pub fn installed(&self) -> bool {
        program(&self.app).is_some() || self.listens()
    }

    /// Whether asking it starts nothing.
    pub fn listens(&self) -> bool {
        UnixStream::connect(&self.socket).is_ok()
    }

    /// Ask it, starting it first if it does not run.
    pub fn ask(&self, request: &impl Serialize) -> Result<Value, Trouble> {
        let mut starting = Duration::ZERO;
        if !self.listens() {
            starting = STARTING;
            // One that runs without a socket is just starting, or too old. A second one next to it
            // would work on the same data.
            if self.runs() {
                starting = Duration::from_secs(2);
            } else {
                self.start()?;
            }
        }
        self.send(request, starting)
    }

    /// Ask it only if it runs, for what is nice to have.
    pub fn ask_running(&self, request: &impl Serialize) -> Option<Result<Value, Trouble>> {
        self.listens().then(|| self.send(request, Duration::ZERO))
    }

    /// Its tools, as it describes them.
    pub fn tools(&self) -> Result<Vec<Value>, Trouble> {
        match self.ask(&Request::Tools)? {
            Value::Array(tools) => Ok(tools),
            _ => Err(Trouble::Old),
        }
    }

    pub fn call(&self, name: &str, arguments: Value) -> Result<Value, Trouble> {
        self.ask(&Request::Call {
            name: name.into(),
            arguments,
        })
    }

    fn send(&self, request: &impl Serialize, starting: Duration) -> Result<Value, Trouble> {
        match ask(&self.socket, request, starting, PATIENCE) {
            Ok(Ok(answer)) => Ok(answer),
            // How serde words a command it does not know.
            Ok(Err(f)) if f.code == "bad_request" && f.message.starts_with("unknown variant") => {
                Err(Trouble::Old)
            }
            Ok(Err(failure)) => Err(Trouble::Refused(failure)),
            Err(_) if !starting.is_zero() && !self.listens() => Err(Trouble::Old),
            Err(e) => Err(Trouble::Silent(e.to_string())),
        }
    }

    fn start(&self) -> Result<(), Trouble> {
        let program = program(&self.app).ok_or(Trouble::Missing)?;
        let mut child = Command::new(program)
            .args(&self.quiet)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Trouble::Silent(e.to_string()))?;
        // Waits for it on the side, so it leaves no zombie behind.
        std::thread::spawn(move || child.wait());
        Ok(())
    }

    /// Whether its process runs. In tests the one of the user does not count.
    fn runs(&self) -> bool {
        if env::var_os("SPEX_CONFIG_DIR").is_some() {
            return false;
        }
        // The kernel keeps 15 characters of a name.
        let name: String = self.app.chars().take(15).collect();
        fs::read_dir("/proc").is_ok_and(|dir| {
            dir.flatten().any(|p| {
                fs::read_to_string(p.path().join("comm")).is_ok_and(|comm| comm.trim() == name)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{Start, claim};
    use crate::tools::{For, Tool, for_everyone, list};
    use serde_json::json;
    use std::path::Path;

    fn at(dir: &Path, app: &str) -> Sibling {
        Sibling {
            socket: dir.join(format!("{app}.sock")),
            ..Sibling::new(app, &[])
        }
    }

    fn tool(name: &'static str, audience: For) -> Tool {
        Tool {
            name,
            description: "…".into(),
            input: json!({ "type": "object" }),
            reads: audience == For::Everyone,
            audience,
        }
    }

    #[test]
    fn a_sibling_lists_its_tools_and_answers_calls() {
        let dir = tempfile::tempdir().unwrap();
        let other = at(dir.path(), "bespex-test-app");
        assert!(!other.installed());
        assert_eq!(other.tools().unwrap_err(), Trouble::Missing);
        assert!(other.ask_running(&Request::Tools).is_none());

        let Start::First(instance) = claim(&other.socket).unwrap() else {
            panic!("nobody else runs")
        };
        instance
            .listen(|request, _| match request {
                Request::Tools => Ok(list(&[
                    tool("read", For::Everyone),
                    tool("delete", For::Family),
                ])),
                Request::Call { name, arguments } if name == "read" => Ok(arguments),
                Request::Call { name, .. } => Err(Failure::new("gone", name)),
            })
            .unwrap();
        assert!(other.installed() && other.listens());
        let tools = other.tools().unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[1]["annotations"]["readOnlyHint"], false);
        assert_eq!(
            other.call("read", json!({ "id": 1 })),
            Ok(json!({ "id": 1 }))
        );
        let no = Trouble::Refused(Failure::new("gone", "delete"));
        assert_eq!(other.call("delete", Value::Null), Err(no));
        // Something only a newer version knows.
        assert_eq!(other.ask(&json!({ "cmd": "draft" })), Err(Trouble::Old));
    }

    #[test]
    fn assistants_of_others_do_not_see_the_tools_of_the_family() {
        let tools = [tool("read", For::Everyone), tool("delete", For::Family)];
        let open = for_everyone(&tools);
        assert_eq!(open.iter().map(|t| t.name).collect::<Vec<_>>(), ["read"]);
    }

    #[test]
    fn programs_are_found_in_the_path() {
        assert!(program("sh").is_some());
        assert!(program("bespex-no-such-app").is_none());
    }
}
