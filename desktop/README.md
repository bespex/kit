# bespex-desktop

Shared Linux desktop infrastructure for be spex apps (Daylet, Maillet, Tasqlet, Spex).

## Modules

| Module | What it provides | Feature |
|---|---|---|
| `autostart` | XDG autostart `.desktop` file (`APPIMAGE`-aware, `refresh`, test override env) | always |
| `platform` | X11/Wayland detection, `_NET_ACTIVE_WINDOW` activation and focus check (`x11rb`), `tray_host_available` (`zbus`) | always |
| `spex_client` | `spex_ready` / `info`, `about`, socket connection with on-demand `spex --background` launch | always |
| `updates` | AppImage self-updater: startup check, daily interval and interactive manual check | `updates` (or `tauri`) |
| `hotkey` | X11 global shortcut state, parsing, rollback-safe updates, prepared for Wayland portal (`ashpd`) | `hotkey` (or `tauri`) |

## Features

The default build compiles all pure-Rust and Linux desktop modules without requiring GTK/WebKit system libraries.
Tauri apps enable `features = ["tauri"]` (or pick `updates` / `hotkey` individually).
