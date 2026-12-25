//! Shared Linux desktop infrastructure for be spex apps.
//!
//! Keeps what Daylet, Maillet, Tasqlet and Spex all need in one place:
//! - [`autostart`]: XDG autostart `.desktop` entry (AppImage-aware, test-env override)
//! - [`platform`]: X11/Wayland detection, `_NET_ACTIVE_WINDOW` (`x11rb`), `tray_host_available` (`zbus`)
//! - [`spex_client`]: readiness check, `about` hand-off and on-demand Spex socket start
//! - [`updates`]: AppImage updater (startup + daily interval + manual check; Tauri glue under `updates`)
//! - [`hotkey`]: X11 global shortcut (prepared for Wayland portal; Tauri glue under `hotkey`)
//! - [`logging`]: privacy-safe rotating file logging (`0600`, 2 × 1 MiB) and panic recorder
//! - [`diagnostics`]: anonymised diagnostic reports with home-directory redaction

pub mod autostart;
pub mod diagnostics;
pub mod hotkey;
pub mod logging;
pub mod platform;
pub mod spex_client;
pub mod updates;
