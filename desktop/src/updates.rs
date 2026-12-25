//! Updates for the AppImage: checks Tauri's signed updater endpoint (`latest.json`) at start, on a
//! daily interval, and on manual request. Installed as a `.deb`, APT keeps the app current, so
//! nothing is checked.

use std::time::Duration;

/// Default interval between background update checks (once a day).
pub const DEFAULT_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Only the AppImage brings its updates itself.
pub fn updates_itself() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

/// Result of a single update check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
    /// Not running as an AppImage (APT or local dev build manages updates).
    NotAppImage,
    /// Already on the newest release.
    UpToDate,
    /// A newer version was found and offered to the user.
    Offered { version: String },
    /// Checking failed.
    Failed(String),
}

/// Dialog texts shown to the user during an update check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateTexts {
    pub title: String,
    pub available: String,
    pub install: String,
    pub later: String,
    pub up_to_date_title: String,
    pub up_to_date: String,
    pub failed_title: String,
    pub failed: String,
}

impl UpdateTexts {
    /// Built-in German or English copy matching Daylet, Maillet and Tasqlet.
    pub fn for_language(
        german: bool,
        name: &str,
        new_version: &str,
        current_version: &str,
    ) -> Self {
        if german {
            Self {
                title: "Neue Version".into(),
                available: format!(
                    "{name} {new_version} ist da (installiert: {current_version}).\n\nJetzt installieren? {name} startet danach neu."
                ),
                install: "Installieren und neu starten".into(),
                later: "Später".into(),
                up_to_date_title: "Aktuell".into(),
                up_to_date: format!("{name} {current_version} ist auf dem neuesten Stand."),
                failed_title: "Update fehlgeschlagen".into(),
                failed: "Das Update ließ sich nicht installieren:".into(),
            }
        } else {
            Self {
                title: "Update available".into(),
                available: format!(
                    "{name} {new_version} is available (installed: {current_version}).\n\nInstall it now? {name} restarts afterwards."
                ),
                install: "Install and Restart".into(),
                later: "Later".into(),
                up_to_date_title: "Up to date".into(),
                up_to_date: format!("{name} {current_version} is already up to date."),
                failed_title: "Update failed".into(),
                failed: "The update could not be installed:".into(),
            }
        }
    }
}

#[cfg(feature = "updates")]
mod tauri_impl {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::Arc;
    use std::time::Duration;

    use tauri::AppHandle;
    use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
    use tauri_plugin_updater::UpdaterExt;

    use super::{CheckOutcome, UpdateTexts, updates_itself};

    type BeforeRestart =
        Arc<dyn Fn(AppHandle) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

    /// Lifecycle hooks run around an update installation.
    #[derive(Clone, Default)]
    pub struct UpdateHooks {
        before_restart: Option<BeforeRestart>,
    }

    impl UpdateHooks {
        /// Registers an async callback invoked right before `app.restart()` (for example to flush
        /// pending sends and release the single-instance lock).
        pub fn with_before_restart<F, Fut>(mut self, f: F) -> Self
        where
            F: Fn(AppHandle) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = ()> + Send + 'static,
        {
            self.before_restart = Some(Arc::new(move |app| Box::pin(f(app))));
            self
        }
    }

    /// Runs a background check at startup and repeats it every `interval` (typically
    /// [`super::DEFAULT_INTERVAL`]). Does nothing when not running as an AppImage.
    pub fn start_periodic(app: &AppHandle, german: bool, interval: Duration, hooks: UpdateHooks) {
        if !updates_itself() {
            return;
        }
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                if let CheckOutcome::Failed(e) = check_now(&app, german, false, hooks.clone()).await
                {
                    eprintln!("update check failed: {e}");
                }
                tokio::time::sleep(interval).await;
            }
        });
    }

    /// Checks once for a newer AppImage release.
    ///
    /// When `interactive` is `true` (triggered by the user from a menu or settings), "up to date"
    /// and error states are also shown in a dialog.
    pub async fn check_now(
        app: &AppHandle,
        german: bool,
        interactive: bool,
        hooks: UpdateHooks,
    ) -> CheckOutcome {
        if !updates_itself() {
            return CheckOutcome::NotAppImage;
        }
        let name = app.config().product_name.clone().unwrap_or_default();
        let current = app.package_info().version.to_string();
        let updater = match app.updater() {
            Ok(u) => u,
            Err(e) => {
                let msg = e.to_string();
                if interactive {
                    let texts = UpdateTexts::for_language(german, &name, "", &current);
                    show_error(app, &texts.failed_title, &texts.failed, &msg);
                }
                return CheckOutcome::Failed(msg);
            }
        };
        let update = match updater.check().await {
            Ok(Some(u)) => u,
            Ok(None) => {
                if interactive {
                    let texts = UpdateTexts::for_language(german, &name, "", &current);
                    app.dialog()
                        .message(texts.up_to_date)
                        .title(texts.up_to_date_title)
                        .kind(MessageDialogKind::Info)
                        .show(|_| {});
                }
                return CheckOutcome::UpToDate;
            }
            Err(e) => {
                let msg = e.to_string();
                if interactive {
                    let texts = UpdateTexts::for_language(german, &name, "", &current);
                    show_error(app, &texts.failed_title, &texts.failed, &msg);
                }
                return CheckOutcome::Failed(msg);
            }
        };

        let new_version = update.version.clone();
        let old_version = update.current_version.to_string();
        let texts = UpdateTexts::for_language(german, &name, &new_version, &old_version);
        let handle = app.clone();
        let failed_title = texts.failed_title.clone();
        let failed = texts.failed.clone();
        app.dialog()
            .message(texts.available)
            .title(texts.title)
            .kind(MessageDialogKind::Info)
            .buttons(MessageDialogButtons::OkCancelCustom(
                texts.install,
                texts.later,
            ))
            .show(move |install| {
                if !install {
                    return;
                }
                tauri::async_runtime::spawn(async move {
                    match update.download_and_install(|_, _| {}, || {}).await {
                        Ok(()) => {
                            if let Some(before) = &hooks.before_restart {
                                before(handle.clone()).await;
                            }
                            handle.restart()
                        }
                        Err(e) => {
                            show_error(&handle, &failed_title, &failed, &e.to_string());
                        }
                    }
                });
            });
        CheckOutcome::Offered {
            version: new_version,
        }
    }

    fn show_error(app: &AppHandle, title: &str, prefix: &str, err: &str) {
        app.dialog()
            .message(format!("{prefix}\n{err}"))
            .title(title)
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }
}

#[cfg(feature = "updates")]
pub use tauri_impl::{UpdateHooks, check_now, start_periodic};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_include_app_and_versions() {
        let de = UpdateTexts::for_language(true, "Maillet", "0.11.0", "0.10.1");
        assert!(de.available.contains("Maillet 0.11.0"));
        assert!(de.available.contains("0.10.1"));
        assert!(de.up_to_date.contains("0.10.1"));

        let en = UpdateTexts::for_language(false, "Daylet", "0.6.0", "0.5.0");
        assert!(en.available.contains("Daylet 0.6.0"));
        assert!(en.available.contains("0.5.0"));
        assert!(en.up_to_date.contains("0.5.0"));
    }

    #[test]
    fn default_interval_is_one_day() {
        assert_eq!(DEFAULT_INTERVAL.as_secs(), 86_400);
    }
}
