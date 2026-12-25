//! Global shortcut handling for toggling an app window.
//!
//! Currently implemented for X11 via `tauri-plugin-global-shortcut` and structured around
//! [`Backend`] so XDG Desktop Portal `GlobalShortcuts` (`ashpd`) can be added for Wayland without
//! changing callers.

use std::sync::Mutex;

use serde::Serialize;

use crate::platform;

/// Problem code: the configured shortcut string could not be parsed.
pub const INVALID: &str = "invalid";
/// Problem code: another application already holds the shortcut.
pub const TAKEN: &str = "taken";
/// Problem code: the active display server does not allow global key grabs yet.
pub const UNSUPPORTED: &str = "unsupported";

/// Global shortcut backend available in the current desktop session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// Direct X11 key grab (`tauri-plugin-global-shortcut`).
    X11,
    /// Reserved for Wayland XDG Desktop Portal (`ashpd::desktop::global_shortcuts`).
    WaylandPortal,
    /// No backend available (currently Wayland until portal support lands, or headless/TTY).
    Unsupported,
}

/// Returns the active global shortcut backend for this session.
pub fn current_backend() -> Backend {
    if platform::is_x11() {
        Backend::X11
    } else {
        Backend::Unsupported
    }
}

/// Status exposed to an app's settings UI.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStatus {
    /// Configured shortcut string; empty means disabled.
    pub keys: String,
    /// Why the shortcut is currently not active (`INVALID`, `TAKEN`, `UNSUPPORTED`), if any.
    pub problem: Option<&'static str>,
    /// `true` when running on Wayland where desktop-level keybindings (`<app> --toggle`) apply.
    pub wayland: bool,
}

/// Managed state holding the configured shortcut and any registration error.
#[derive(Default)]
pub struct HotkeyState {
    keys: Mutex<String>,
    problem: Mutex<Option<&'static str>>,
}

impl HotkeyState {
    fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        m.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Snapshot of the current shortcut status.
    pub fn snapshot(&self) -> HotkeyStatus {
        HotkeyStatus {
            keys: Self::lock(&self.keys).clone(),
            problem: *Self::lock(&self.problem),
            wayland: !platform::is_x11(),
        }
    }

    pub fn keys(&self) -> String {
        Self::lock(&self.keys).clone()
    }

    pub fn set_state(&self, keys: String, problem: Option<&'static str>) {
        *Self::lock(&self.keys) = keys;
        *Self::lock(&self.problem) = problem;
    }
}

#[cfg(feature = "hotkey")]
mod tauri_impl {
    use tauri::{AppHandle, Manager};
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

    use super::{Backend, HotkeyState, HotkeyStatus, INVALID, TAKEN, UNSUPPORTED, current_backend};

    /// Builds the Tauri global-shortcut plugin; invokes `on_press` on the main thread whenever the
    /// registered shortcut is pressed.
    pub fn plugin<F>(on_press: F) -> tauri::plugin::TauriPlugin<tauri::Wry>
    where
        F: Fn(&AppHandle) + Send + Sync + 'static,
    {
        let on_press = std::sync::Arc::new(on_press);
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, _shortcut, event| {
                if event.state() == ShortcutState::Pressed {
                    let handle = app.clone();
                    let cb = on_press.clone();
                    let _ = app.run_on_main_thread(move || cb(&handle));
                }
            })
            .build()
    }

    /// Parses a shortcut string; empty or whitespace-only means no shortcut.
    pub fn parse(keys: &str) -> Result<Option<Shortcut>, &'static str> {
        let keys = keys.trim();
        if keys.is_empty() {
            return Ok(None);
        }
        keys.parse::<Shortcut>().map(Some).map_err(|_| INVALID)
    }

    fn grab(app: &AppHandle, keys: &str) -> Result<(), &'static str> {
        match current_backend() {
            Backend::X11 => match parse(keys)? {
                None => Ok(()),
                Some(shortcut) => app.global_shortcut().register(shortcut).map_err(|_| TAKEN),
            },
            Backend::WaylandPortal | Backend::Unsupported => {
                if keys.trim().is_empty() {
                    Ok(())
                } else {
                    Err(UNSUPPORTED)
                }
            }
        }
    }

    /// Initializes managed [`HotkeyState`] and registers the initial shortcut if possible.
    pub fn start(app: &AppHandle, app_name: &str, keys: &str) {
        app.manage(HotkeyState::default());
        let trimmed = keys.trim().to_string();
        let problem = match grab(app, &trimmed) {
            Ok(()) => None,
            Err(problem) => {
                eprintln!("{app_name}: global key {trimmed} not available: {problem}");
                Some(problem)
            }
        };
        app.state::<HotkeyState>().set_state(trimmed, problem);
    }

    /// Returns the current [`HotkeyStatus`] for the settings UI.
    pub fn status(app: &AppHandle) -> HotkeyStatus {
        app.state::<HotkeyState>().snapshot()
    }

    /// Replaces the global shortcut (empty disables it). If grabbing or `persist` fails, restores
    /// the previous shortcut and returns the error.
    pub fn set_key<F>(app: &AppHandle, keys: &str, persist: F) -> Result<(), String>
    where
        F: FnOnce(&str) -> Result<(), String>,
    {
        let keys = keys.trim().to_string();
        parse(&keys)?;
        let state = app.state::<HotkeyState>();
        let old = state.keys();
        let _ = app.global_shortcut().unregister_all();
        if let Err(problem) = grab(app, &keys) {
            let _ = grab(app, &old);
            return Err(problem.into());
        }
        if let Err(e) = persist(&keys) {
            let _ = app.global_shortcut().unregister_all();
            let _ = grab(app, &old);
            return Err(e);
        }
        state.set_state(keys, None);
        Ok(())
    }

    /// Temporarily suspends the global shortcut while the settings UI records a new key.
    pub fn suspend(app: &AppHandle, suspended: bool) {
        if current_backend() != Backend::X11 {
            return;
        }
        let _ = app.global_shortcut().unregister_all();
        if !suspended {
            let keys = app.state::<HotkeyState>().keys();
            let _ = grab(app, &keys);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn keys_as_the_settings_record_them_parse() {
            assert!(parse("").unwrap().is_none());
            assert!(parse("Ctrl+Alt+KeyT").unwrap().is_some());
            assert!(parse("Super+Shift+F12").unwrap().is_some());
            assert!(parse("Ctrl+Digit1").unwrap().is_some());
            assert_eq!(parse("Ctrl+Alt+").unwrap_err(), INVALID);
            assert_eq!(parse("Ctrl+Nonsense").unwrap_err(), INVALID);
        }
    }
}

#[cfg(feature = "hotkey")]
pub use tauri_impl::{parse, plugin, set_key, start, status, suspend};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_state_tracks_keys_and_problem() {
        let state = HotkeyState::default();
        assert_eq!(state.keys(), "");
        state.set_state("Ctrl+Alt+KeyT".into(), Some(TAKEN));
        let snap = state.snapshot();
        assert_eq!(snap.keys, "Ctrl+Alt+KeyT");
        assert_eq!(snap.problem, Some(TAKEN));
    }
}
