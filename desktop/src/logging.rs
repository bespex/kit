//! Privacy-safe rotating file logging and panic recording for desktop apps.
//!
//! Logs live in `$XDG_STATE_HOME/<app>/<app>.log` (falling back to `$XDG_DATA_HOME/<app>/logs/`)
//! with `0600` file permissions and two size-bounded generations (`<app>.log` and `<app>.log.1`).
//! Apps must never log credentials, tokens, login codes, mail bodies, event titles or task text.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

/// Maximum size of a single log file before rotating to `.1` (1 MiB).
pub const DEFAULT_MAX_BYTES: u64 = 1024 * 1024;

/// Default number of recent log lines included in a diagnostic report.
pub const DEFAULT_TAIL_LINES: usize = 60;

/// Paths resolved for an app's log and crash files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogPaths {
    pub dir: PathBuf,
    pub log_file: PathBuf,
    pub crash_file: PathBuf,
}

impl LogPaths {
    /// Resolves the log folder for `app_slug` (e.g. `"daylet"`, `"maillet"`, `"tasqlet"`).
    ///
    /// When `data_dir_override` is set (tests, development), logs stay inside that folder so
    /// tests never touch the user's real state directory.
    pub fn resolve(app_slug: &str, data_dir_override: Option<&Path>) -> Option<Self> {
        let dir = match data_dir_override {
            Some(base) => base.join("logs"),
            None => dirs::state_dir()
                .map(|d| d.join(app_slug))
                .or_else(|| dirs::data_local_dir().map(|d| d.join(app_slug).join("logs")))?,
        };
        let log_file = dir.join(format!("{app_slug}.log"));
        let crash_file = dir.join("last-crash.txt");
        Some(Self {
            dir,
            log_file,
            crash_file,
        })
    }
}

/// Thread-safe writer that keeps at most two log files (`<name>` and `<name>.1`) bounded by size.
#[derive(Clone)]
pub struct RotatingFile {
    inner: Arc<Mutex<RotatingInner>>,
}

struct RotatingInner {
    path: PathBuf,
    max_bytes: u64,
    size: u64,
    file: Option<File>,
}

impl RotatingFile {
    /// Opens or creates the log file at `path` with private permissions (`0700` dir, `0600` file).
    pub fn open(path: PathBuf, max_bytes: u64) -> io::Result<Self> {
        if let Some(parent) = path.parent() {
            create_private_dir(parent)?;
        }
        let file = open_private_append(&path)?;
        let size = file.metadata().map(|m| m.len()).unwrap_or(0);
        Ok(Self {
            inner: Arc::new(Mutex::new(RotatingInner {
                path,
                max_bytes: max_bytes.max(1024),
                size,
                file: Some(file),
            })),
        })
    }

    fn write_bytes(&self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if guard.size.saturating_add(buf.len() as u64) > guard.max_bytes {
            guard.rotate()?;
        }
        if guard.file.is_none() {
            guard.file = Some(open_private_append(&guard.path)?);
        }
        let written = guard.file.as_mut().expect("opened above").write(buf)?;
        guard.size = guard.size.saturating_add(written as u64);
        Ok(written)
    }

    fn flush_file(&self) -> io::Result<()> {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(f) = guard.file.as_mut() {
            f.flush()?;
        }
        Ok(())
    }
}

impl RotatingInner {
    fn rotate(&mut self) -> io::Result<()> {
        // Close handle before renaming so every platform flushes cleanly.
        self.file = None;
        let backup = backup_path(&self.path);
        let _ = fs::remove_file(&backup);
        if self.path.exists() {
            fs::rename(&self.path, &backup)?;
        }
        self.file = Some(open_private_append(&self.path)?);
        self.size = 0;
        Ok(())
    }
}

/// Handle returned by [`RotatingFile`] for each `tracing` event write.
pub struct RotatingGuard(RotatingFile);

impl Write for RotatingGuard {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.write_bytes(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush_file()
    }
}

impl<'a> fmt::MakeWriter<'a> for RotatingFile {
    type Writer = RotatingGuard;

    fn make_writer(&'a self) -> Self::Writer {
        RotatingGuard(self.clone())
    }
}

/// Initializes global `tracing` logging (stderr + rotating file) and installs a panic recorder.
///
/// Safe to call once at startup. If the file cannot be opened, stderr logging still initializes.
pub fn init(
    app_slug: &str,
    default_filter: &str,
    data_dir_override: Option<&Path>,
) -> Option<LogPaths> {
    let paths = LogPaths::resolve(app_slug, data_dir_override);
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_filter));

    let stderr_layer = fmt::layer().with_writer(io::stderr);
    let file_layer = paths
        .as_ref()
        .and_then(|p| RotatingFile::open(p.log_file.clone(), DEFAULT_MAX_BYTES).ok())
        .map(|writer| fmt::layer().with_ansi(false).with_writer(writer));

    let _ = tracing_subscriber::registry()
        .with(env_filter)
        .with(stderr_layer)
        .with(file_layer)
        .try_init();

    if let Some(ref p) = paths {
        install_panic_hook(p.crash_file.clone());
    }
    paths
}

/// Records panics to `crash_file` (`0600`) and chains to any previously installed panic hook.
pub fn install_panic_hook(crash_file: PathBuf) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".into());
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| info.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");
        let text = format!("{timestamp} panic at {location}: {message}\n");
        let _ = write_private_file(&crash_file, text.as_bytes());
        tracing::error!(location = %location, "panic: {message}");
        previous(info);
    }));
}

/// Reads the last `max_lines` lines across the rotated backup (`.1`) and current log file.
pub fn read_recent_lines(log_file: &Path, max_lines: usize) -> Vec<String> {
    if max_lines == 0 {
        return Vec::new();
    }
    let mut lines: Vec<String> = Vec::new();
    let backup = backup_path(log_file);
    for path in [&backup, log_file] {
        if let Ok(text) = fs::read_to_string(path) {
            lines.extend(text.lines().map(ToOwned::to_owned));
        }
    }
    if lines.len() > max_lines {
        lines.split_off(lines.len() - max_lines)
    } else {
        lines
    }
}

/// Returns the recorded crash report if one exists (without deleting it).
pub fn peek_last_crash(crash_file: &Path) -> Option<String> {
    fs::read_to_string(crash_file)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Removes a recorded crash file once the user has seen or dismissed it.
pub fn clear_last_crash(crash_file: &Path) {
    let _ = fs::remove_file(crash_file);
}

fn backup_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".1");
    PathBuf::from(os)
}

fn create_private_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir)
    }
}

fn open_private_append(path: &Path) -> io::Result<File> {
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
}

fn write_private_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        create_private_dir(parent)?;
    }
    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts.open(path)?;
    f.write_all(bytes)?;
    f.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_and_reads_tail_across_generations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daylet.log");
        let writer = RotatingFile::open(path.clone(), 1024).unwrap();

        for i in 0..40 {
            let line = format!(
                "2026-12-25T18:00:{i:02}Z INFO event number {i:02} padding-padding-padding\n"
            );
            let mut guard = RotatingGuard(writer.clone());
            guard.write_all(line.as_bytes()).unwrap();
            guard.flush().unwrap();
        }

        assert!(
            backup_path(&path).exists(),
            "backup .1 should exist after rotation"
        );
        let tail = read_recent_lines(&path, 25);
        assert_eq!(tail.len(), 25);
        assert!(tail.last().unwrap().contains("event number 39"));
        assert!(tail.first().unwrap().contains("event number 15"));
    }

    #[cfg(unix)]
    #[test]
    fn log_file_uses_private_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("private/maillet.log");
        let _writer = RotatingFile::open(path.clone(), 1024).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn resolves_paths_inside_override_directory() {
        let dir = Path::new("/tmp/test-app-data");
        let paths = LogPaths::resolve("tasqlet", Some(dir)).unwrap();
        assert_eq!(
            paths.log_file,
            PathBuf::from("/tmp/test-app-data/logs/tasqlet.log")
        );
        assert_eq!(
            paths.crash_file,
            PathBuf::from("/tmp/test-app-data/logs/last-crash.txt")
        );
    }
}
