//! Autostart at login: a `.desktop` file in the XDG autostart folder (works on every desktop that
//! follows the freedesktop autostart specification).
//!
//! When running as an AppImage (`APPIMAGE` set to an existing file), `Exec` points at the AppImage
//! itself rather than the temporary mounted binary. With an app's override env var set (tests,
//! development), the autostart folder lives inside that directory so tests never touch the user's
//! real autostart folder.

use std::io;
use std::path::{Path, PathBuf};

/// Describes an app's XDG autostart entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutostartConfig<'a> {
    /// File name inside the autostart folder, e.g. `"daylet.desktop"`.
    pub file_name: &'a str,
    /// Display name (`Name=`), e.g. `"Daylet"`.
    pub name: &'a str,
    /// Short description (`Comment=`).
    pub comment: &'a str,
    /// Icon name (`Icon=`), e.g. `"daylet"`.
    pub icon: &'a str,
    /// Optional env var (e.g. `"DAYLET_DATA_DIR"`) whose directory overrides XDG config in tests/dev.
    pub override_env: Option<&'a str>,
}

impl<'a> AutostartConfig<'a> {
    pub const fn new(file_name: &'a str, name: &'a str, comment: &'a str, icon: &'a str) -> Self {
        Self {
            file_name,
            name,
            comment,
            icon,
            override_env: None,
        }
    }

    pub const fn with_override_env(mut self, env: &'a str) -> Self {
        self.override_env = Some(env);
        self
    }

    /// The autostart folder (`$OVERRIDE/autostart` when the override env var is set and non-empty,
    /// otherwise `$XDG_CONFIG_HOME/autostart`).
    pub fn folder(&self) -> Option<PathBuf> {
        if let Some(env) = self.override_env
            && let Some(dir) = std::env::var_os(env).filter(|v| !v.is_empty())
        {
            return Some(PathBuf::from(dir).join("autostart"));
        }
        dirs::config_dir().map(|dir| dir.join("autostart"))
    }

    /// Full path of this app's `.desktop` file.
    pub fn entry_path(&self) -> Option<PathBuf> {
        self.folder().map(|dir| dir.join(self.file_name))
    }

    /// The `.desktop` file content for `program`.
    pub fn entry_text(&self, program: &Path) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec={}\nIcon={}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            self.name,
            self.comment,
            quote_exec(&program.to_string_lossy()),
            self.icon,
        )
    }

    /// Whether the autostart entry currently exists.
    pub fn enabled(&self) -> bool {
        self.entry_path().is_some_and(|p| p.is_file())
    }

    /// Switch autostart on or off in the configured folder.
    pub fn set(&self, on: bool) -> io::Result<()> {
        let dir = self
            .folder()
            .ok_or_else(|| io::Error::other("no config folder"))?;
        let program = if on {
            Some(program().ok_or_else(|| io::Error::other("program path unknown"))?)
        } else {
            None
        };
        self.set_in(&dir, program.as_deref(), on)
    }

    /// Switch autostart on or off inside an explicit directory (handy for tests).
    pub fn set_in(&self, dir: &Path, program: Option<&Path>, on: bool) -> io::Result<()> {
        let path = dir.join(self.file_name);
        if !on {
            return match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(e),
            };
        }
        let program = program.ok_or_else(|| io::Error::other("program path unknown"))?;
        std::fs::create_dir_all(dir)?;
        std::fs::write(&path, self.entry_text(program))
    }

    /// If autostart is enabled and the executable path has changed (e.g. after updating or moving an
    /// AppImage), rewrite the entry to point at the running program.
    pub fn refresh(&self) {
        let (Some(path), Some(prog)) = (self.entry_path(), program()) else {
            return;
        };
        let want = self.entry_text(&prog);
        if path.is_file() && std::fs::read_to_string(&path).is_ok_and(|have| have != want) {
            let _ = std::fs::write(&path, want);
        }
    }
}

/// What to launch at login: the AppImage file itself when running from one (the mounted binary
/// vanishes after exit), otherwise [`std::env::current_exe`].
pub fn program() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| std::env::current_exe().ok())
}

/// Quotes an `Exec` argument according to the freedesktop Desktop Entry Specification: only when it
/// contains whitespace or a reserved character.
pub fn quote_exec(path: &str) -> String {
    if !path.chars().any(|c| " \t\n\"'\\<>~|&;$*?#()`".contains(c)) {
        return path.to_string();
    }
    let mut out = String::with_capacity(path.len() + 2);
    out.push('"');
    for c in path.chars() {
        if "\"`$\\".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: AutostartConfig<'static> =
        AutostartConfig::new("daylet.desktop", "Daylet", "Your day in the tray", "daylet");

    #[test]
    fn exec_is_quoted_only_when_needed() {
        assert_eq!(quote_exec("/usr/bin/daylet"), "/usr/bin/daylet");
        assert_eq!(quote_exec("/opt/my apps/daylet"), "\"/opt/my apps/daylet\"");
        assert_eq!(quote_exec("/a/b\"c$"), "\"/a/b\\\"c\\$\"");
    }

    #[test]
    fn entry_is_valid_desktop_file() {
        let text = SAMPLE.entry_text(Path::new("/usr/bin/daylet"));
        assert!(text.starts_with("[Desktop Entry]\nType=Application\n"));
        assert!(text.contains("\nName=Daylet\n"));
        assert!(text.contains("\nExec=/usr/bin/daylet\n"));
        assert!(text.contains("\nIcon=daylet\n"));
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn set_in_creates_and_removes_entry() {
        let dir = tempfile::tempdir().unwrap();
        let autostart = dir.path().join("autostart");
        let file = autostart.join("daylet.desktop");

        SAMPLE
            .set_in(&autostart, Some(Path::new("/usr/bin/daylet")), true)
            .unwrap();
        assert!(file.is_file());
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .contains("Exec=/usr/bin/daylet\n")
        );

        SAMPLE.set_in(&autostart, None, false).unwrap();
        assert!(!file.exists());
        // Removing a second time is idempotent.
        SAMPLE.set_in(&autostart, None, false).unwrap();
    }
}
