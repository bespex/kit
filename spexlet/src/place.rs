//! Where the Spexlets meet: a folder for the sockets, one for the shared settings. `SPEX_CONFIG_DIR`
//! puts both into one folder, so tests keep away from the apps of the user.

use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn folder(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The folder of the sockets: `$XDG_RUNTIME_DIR/bespex`, else a private one in the temp folder.
pub fn runtime_dir() -> PathBuf {
    if let Some(test) = folder("SPEX_CONFIG_DIR") {
        return test;
    }
    match folder("XDG_RUNTIME_DIR") {
        Some(dir) => dir.join("bespex"),
        // The owner of our own process folder is our user id.
        None => {
            let uid = fs::metadata("/proc/self").map_or(0, |m| m.uid());
            env::temp_dir().join(format!("bespex-{uid}"))
        }
    }
}

/// The folder of the settings every app shares: `~/.config/bespex`.
pub fn config_dir() -> Option<PathBuf> {
    folder("SPEX_CONFIG_DIR").or_else(|| {
        let config = folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))?;
        Some(config.join("bespex"))
    })
}

/// The socket of an app. One that runs on a data folder of its own (tests, development) hands that
/// in and gets its own socket; its siblings do not find it, and it does not get in their way.
pub fn socket(app: &str, own_data: Option<&Path>) -> PathBuf {
    let name = match own_data {
        Some(data) => format!(
            "{app}-{:016x}.sock",
            hash(data.as_os_str().as_encoded_bytes())
        ),
        None => format!("{app}.sock"),
    };
    runtime_dir().join(name)
}

/// FNV-1a: the same in every version of Rust, unlike the hasher of the standard library.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_data_folder_of_its_own_means_a_socket_of_its_own() {
        let name = |own: Option<&str>| {
            let path = socket("daylet", own.map(Path::new));
            path.file_name().unwrap().to_str().unwrap().to_string()
        };
        assert_eq!(name(None), "daylet.sock");
        assert_ne!(name(Some("/a")), name(Some("/b")));
        assert_eq!(name(Some("a")), "daylet-af63dc4c8601ec8c.sock");
    }
}
