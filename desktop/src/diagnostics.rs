//! Anonymised diagnostic report builder for user support ("Copy diagnostics").
//!
//! Collects OS, display server, desktop environment, package format, optional app-provided
//! status lines, any recorded crash and the tail of the rotating log file. Redacts the user's
//! home directory path so not even the local Linux username leaks into pasted reports.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::Serialize;

use crate::logging::{DEFAULT_TAIL_LINES, peek_last_crash, read_recent_lines};

/// How the desktop app is packaged on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageKind {
    AppImage,
    Deb,
    Other,
}

impl PackageKind {
    pub fn detect() -> Self {
        if std::env::var_os("APPIMAGE").is_some() {
            return Self::AppImage;
        }
        let exe = std::env::current_exe().ok();
        match exe.as_deref().and_then(Path::to_str) {
            Some(p) if p.starts_with("/usr/bin/") || p.starts_with("/usr/lib/") => Self::Deb,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AppImage => "AppImage",
            Self::Deb => "deb / system",
            Self::Other => "local build",
        }
    }
}

/// Non-identifying runtime environment snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Environment {
    pub os: String,
    pub arch: String,
    pub session: String,
    pub desktop: String,
    pub package: PackageKind,
    pub tray_host: Option<bool>,
}

impl Environment {
    pub fn collect(tray_host: Option<bool>) -> Self {
        let os = read_os_pretty_name().unwrap_or_else(|| std::env::consts::OS.to_string());
        let arch = std::env::consts::ARCH.to_string();
        let session = detect_session(
            &env_var("GDK_BACKEND"),
            &env_var("XDG_SESSION_TYPE"),
            &env_var("WAYLAND_DISPLAY"),
            &env_var("DISPLAY"),
        );
        let desktop = env_var("XDG_CURRENT_DESKTOP");
        let desktop = if desktop.is_empty() {
            "unknown".into()
        } else {
            desktop
        };
        Self {
            os,
            arch,
            session,
            desktop,
            package: PackageKind::detect(),
            tray_host,
        }
    }
}

/// Input passed by an app to format its support report.
#[derive(Debug, Clone)]
pub struct ReportInput {
    pub app_name: String,
    pub version: String,
    pub data_dir: Option<PathBuf>,
    pub log_file: Option<PathBuf>,
    pub crash_file: Option<PathBuf>,
    pub tray_host: Option<bool>,
    /// App-specific non-PII status entries (e.g. `("Sync", "S3 (ok 3m ago)")`).
    pub extras: Vec<(String, String)>,
}

/// Formats a ready-to-paste diagnostic block without credentials or local usernames.
pub fn format_report(input: &ReportInput, max_log_lines: Option<usize>) -> String {
    let env = Environment::collect(input.tray_host);
    let home = dirs::home_dir();
    format_report_with_env(
        input,
        &env,
        home.as_deref(),
        max_log_lines.unwrap_or(DEFAULT_TAIL_LINES),
    )
}

fn format_report_with_env(
    input: &ReportInput,
    env: &Environment,
    home: Option<&Path>,
    max_log_lines: usize,
) -> String {
    let mut out = String::new();
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
    let _ = writeln!(
        out,
        "{} {} ({})",
        input.app_name,
        input.version,
        env.package.label()
    );
    let _ = writeln!(out, "Time:    {now}");
    let _ = writeln!(out, "OS:      {} ({})", env.os, env.arch);
    let _ = writeln!(out, "Desktop: {} ({})", env.desktop, env.session);
    if let Some(tray) = env.tray_host {
        let _ = writeln!(
            out,
            "Tray:    {}",
            if tray { "available" } else { "missing" }
        );
    }
    if let Some(dir) = input.data_dir.as_deref() {
        let _ = writeln!(
            out,
            "Data:    {}",
            redact_home(&dir.to_string_lossy(), home)
        );
    }
    for (k, v) in &input.extras {
        let _ = writeln!(out, "{k}: {}", redact_home(v, home));
    }

    if let Some(crash) = input.crash_file.as_deref().and_then(peek_last_crash) {
        let _ = writeln!(out, "\n--- Last crash ---");
        let _ = writeln!(out, "{}", redact_home(&crash, home));
    }

    if let Some(log_path) = input.log_file.as_deref() {
        let lines = read_recent_lines(log_path, max_log_lines);
        if !lines.is_empty() {
            let _ = writeln!(out, "\n--- Recent log (last {} lines) ---", lines.len());
            for line in lines {
                let _ = writeln!(out, "{}", redact_home(&line, home));
            }
        }
    }

    out
}

/// Replaces the user's home directory prefix with `~` so local usernames do not leak.
pub fn redact_home(text: &str, home: Option<&Path>) -> String {
    let Some(home_str) = home.and_then(Path::to_str).filter(|s| s.len() > 1) else {
        return text.to_string();
    };
    let trimmed = home_str.trim_end_matches('/');
    text.replace(trimmed, "~")
}

fn env_var(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

fn detect_session(
    gdk_backend: &str,
    session_type: &str,
    wayland_display: &str,
    display: &str,
) -> String {
    let is_wayland = session_type == "wayland" || !wayland_display.is_empty();
    if gdk_backend.starts_with("x11") {
        if is_wayland {
            return "XWayland".into();
        }
        return "X11".into();
    }
    if is_wayland {
        return "Wayland".into();
    }
    if !display.is_empty() || session_type == "x11" {
        return "X11".into();
    }
    "unknown".into()
}

fn read_os_pretty_name() -> Option<String> {
    let content = std::fs::read_to_string("/etc/os-release").ok()?;
    parse_os_release(&content)
}

fn parse_os_release(content: &str) -> Option<String> {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
            let trimmed = rest.trim().trim_matches('"').trim_matches('\'');
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release_pretty_name() {
        let sample = "NAME=\"Linux Mint\"\nPRETTY_NAME=\"Linux Mint 22.1\"\nID=linuxmint\n";
        assert_eq!(parse_os_release(sample).as_deref(), Some("Linux Mint 22.1"));
    }

    #[test]
    fn redacts_home_directory_in_paths_and_logs() {
        let home = Path::new("/home/alice");
        assert_eq!(
            redact_home(
                "failed to read /home/alice/.local/share/daylet/daylet.db",
                Some(home)
            ),
            "failed to read ~/.local/share/daylet/daylet.db"
        );
    }

    #[test]
    fn formats_complete_report_with_crash_and_log_tail() {
        let dir = tempfile::tempdir().unwrap();
        let log_file = dir.path().join("daylet.log");
        let crash_file = dir.path().join("last-crash.txt");
        std::fs::write(&log_file, "2026-12-25T18:00:00Z INFO started\n2026-12-25T18:01:00Z WARN sync failed at /home/alice/x\n").unwrap();
        std::fs::write(
            &crash_file,
            "2026-12-25T17:59:00Z panic at src/main.rs:10: boom\n",
        )
        .unwrap();

        let input = ReportInput {
            app_name: "Daylet".into(),
            version: "0.5.0".into(),
            data_dir: Some(PathBuf::from("/home/alice/.local/share/daylet")),
            log_file: Some(log_file),
            crash_file: Some(crash_file),
            tray_host: Some(false),
            extras: vec![("Sync".into(), "CalDAV (last ok 2m ago)".into())],
        };
        let env = Environment {
            os: "Ubuntu 24.04 LTS".into(),
            arch: "x86_64".into(),
            session: "Wayland".into(),
            desktop: "GNOME".into(),
            package: PackageKind::AppImage,
            tray_host: Some(false),
        };
        let report = format_report_with_env(&input, &env, Some(Path::new("/home/alice")), 20);
        assert!(report.contains("Daylet 0.5.0 (AppImage)"));
        assert!(report.contains("Tray:    missing"));
        assert!(report.contains("Data:    ~/.local/share/daylet"));
        assert!(report.contains("Sync: CalDAV (last ok 2m ago)"));
        assert!(report.contains("--- Last crash ---"));
        assert!(report.contains("WARN sync failed at ~/x"));
        assert!(!report.contains("/home/alice"));
    }
}
