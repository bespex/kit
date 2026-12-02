# Shared settings

Settings that hold for every be spex app live in `$XDG_CONFIG_HOME/bespex/` (`~/.config/bespex/`).
Each app reads them fresh when it needs them (no watching), writes them by replacing the file in one
step (temporary file, then rename) and keeps its own settings in its own folder.

## `apps.json`: the preferred programs

Which program views and which edits a kind of file. The desktop knows one default program per type;
the apps keep two choices per kind: `*.md` by extension (lower case), or the whole name for files
without one (`Makefile`, `.gitignore`). Without a choice an app uses its own default (CodeDeck: the
Qiew viewer for viewing) or the system's.

```json
{
  "view": { "*.md": "Marq.desktop", "*.png": "org.gnome.Loupe.desktop" },
  "edit": { "*.md": "typora.desktop" },
  "takenOver": ["codedeck", "filedeck"]
}
```

- Values are desktop file ids (`gio::DesktopAppInfo`).
- `takenOver`: the apps that added the choices of their earlier own file (`~/.config/<app>/apps.json`)
  once; where the shared file already had a choice for a kind, it stays. An app new to the scheme
  adds its name the same way.
- Only `view`, `edit` and `takenOver` belong here: an app that saves writes these three and nothing else.

Used by: CodeDeck, FileDeck.
