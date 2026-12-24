//! Accounts one app has set up and another may offer to use (`accounts.json` next to the other shared
//! settings). It names where the password is, never the password. An app reads that one only after
//! the user has clicked, and keeps a copy of its own.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

const FILE: &str = "accounts.json";
const SCHEMA: u64 = 1;

/// An account as the app that set it up describes it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Account {
    /// The app that set it up.
    pub app: String,
    /// Its id there; stays the same when the account changes.
    pub id: String,
    /// The id in the list of providers, if it is one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    pub user: String,
    /// The mail addresses that belong to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub addresses: Vec<String>,
    /// What it is known to be good for.
    #[serde(default)]
    pub services: Vec<Service>,
    /// Where its password is.
    pub secret: Secret,
    /// What a newer version has written.
    #[serde(flatten)]
    pub more: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Service {
    /// `imap`, `smtp`, `caldav` or `carddav`; others may follow.
    pub kind: String,
    /// The server: an address, or `host:port`.
    pub at: String,
}

/// The entry in the keyring of the desktop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secret {
    pub service: String,
    pub user: String,
}

/// The accounts of the other apps, for one of these services. A provider is enough: it may well
/// offer more than the app that set it up needs.
pub fn offered(dir: &Path, me: &str, kind: &str) -> Vec<Account> {
    let known = |a: &Account| a.provider.is_some() || a.services.iter().any(|s| s.kind == kind);
    let all = read(dir).map(|file| entries(&file)).unwrap_or_default();
    all.into_iter()
        .filter_map(|v| serde_json::from_value::<Account>(v).ok())
        .filter(|a| a.app != me && known(a))
        .collect()
}

/// Write down the accounts of the app `me`, in place of those it had there. What other apps have
/// written stays as it is, also what this version cannot read.
pub fn publish(dir: &Path, me: &str, accounts: &[Account]) -> io::Result<()> {
    if accounts.iter().any(|a| a.app != me) {
        return Err(io::Error::other("an account of another app"));
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)?;
    // Two apps may write at the same time.
    let lock = File::create(dir.join("accounts.lock"))?;
    lock.lock()?;
    let mut file = read(dir)?;
    let before = entries(&file);
    let mut list: Vec<Value> = before.iter().filter(|v| v["app"] != me).cloned().collect();
    for account in accounts {
        list.push(serde_json::to_value(account)?);
    }
    if list == before {
        return Ok(());
    }
    file["accounts"] = list.into();
    let new = dir.join("accounts.json.new");
    let _ = fs::remove_file(&new);
    let mut out = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&new)?;
    out.write_all(serde_json::to_string_pretty(&file)?.as_bytes())?;
    out.sync_all()?;
    fs::rename(new, dir.join(FILE))
}

/// The file, or an empty one. One that cannot be read, or is of a later kind, is an error, so that
/// nobody writes over it.
fn read(dir: &Path) -> io::Result<Value> {
    let file: Value = match fs::read_to_string(dir.join(FILE)) {
        Ok(text) => serde_json::from_str(&text)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(json!({ "schema": SCHEMA, "accounts": [] }));
        }
        Err(e) => return Err(e),
    };
    if file["schema"] != SCHEMA || !file["accounts"].is_array() {
        return Err(io::Error::other("accounts.json is of another kind"));
    }
    Ok(file)
}

fn entries(file: &Value) -> Vec<Value> {
    file["accounts"].as_array().cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn account(app: &str, id: &str, provider: Option<&str>, kind: &str) -> Account {
        Account {
            app: app.into(),
            id: id.into(),
            provider: provider.map(Into::into),
            user: "anna".into(),
            addresses: vec!["anna@example.org".into()],
            services: vec![Service {
                kind: kind.into(),
                at: "https://dav.example.org/".into(),
            }],
            secret: Secret {
                service: app.into(),
                user: id.into(),
            },
            more: Map::new(),
        }
    }

    fn ids(list: &[Account]) -> Vec<&str> {
        list.iter().map(|a| a.id.as_str()).collect()
    }

    #[test]
    fn each_app_writes_its_own_and_sees_those_of_the_others() {
        let dir = tempfile::tempdir().unwrap();
        let dir = &dir.path().join("bespex");
        assert!(offered(dir, "maillet", "carddav").is_empty());
        let daylet = [
            account("daylet", "d1", None, "carddav"),
            account("daylet", "d2", None, "caldav"),
        ];
        publish(dir, "daylet", &daylet).unwrap();
        let maillet = [
            account("maillet", "m1", Some("mailbox.org"), "imap"),
            account("maillet", "m2", None, "imap"),
        ];
        publish(dir, "maillet", &maillet).unwrap();
        assert_eq!(ids(&offered(dir, "maillet", "carddav")), ["d1"]);
        assert_eq!(ids(&offered(dir, "daylet", "carddav")), ["m1"]);
        publish(dir, "daylet", &[]).unwrap();
        assert!(offered(dir, "maillet", "carddav").is_empty());
        assert_eq!(offered(dir, "spex", "imap"), maillet);
        assert!(publish(dir, "daylet", &maillet).is_err());
        let mode = fs::metadata(dir.join(FILE)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn what_a_newer_app_wrote_stays() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let odd = r#"{"schema":1,"note":"x","accounts":[{"app":"daylet","shape":"new"}]}"#;
        fs::write(dir.join(FILE), odd).unwrap();
        publish(dir, "maillet", &[account("maillet", "m", None, "imap")]).unwrap();
        let file = read(dir).unwrap();
        assert_eq!(file["note"], "x");
        assert_eq!(file["accounts"][0]["shape"], "new");
        assert_eq!(ids(&offered(dir, "daylet", "imap")), ["m"]);

        for later in [r#"{"schema":2,"accounts":[]}"#, "{ broken"] {
            fs::write(dir.join(FILE), later).unwrap();
            assert!(offered(dir, "daylet", "imap").is_empty());
            assert!(publish(dir, "maillet", &[]).is_err());
            assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), later);
        }
    }

    #[test]
    fn two_apps_writing_at_once_lose_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        std::thread::scope(|s| {
            for app in ["daylet", "maillet", "tasqlet"] {
                s.spawn(move || {
                    for n in 0..20 {
                        let id = n.to_string();
                        publish(path, app, &[account(app, &id, None, "imap")]).unwrap();
                    }
                });
            }
        });
        assert_eq!(ids(&offered(path, "spex", "imap")), ["19"; 3]);
    }
}
