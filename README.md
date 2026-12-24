# be spex kit

What more than one be spex app shares: one repository, separate artifacts. Each app takes only what it
needs, at a version it chooses.

| Part | What it is | Used by |
|---|---|---|
| [`themes/`](themes/) | Colour themes and styles as data, the rules that derive and check them, CSS variables, the picker `<sx-appearance>` | Tasqlet; CodeDeck, Maillet and the Qiew apps follow |
| `ui/` (planned) | `@bespex/ui`: the building blocks of the tray windows as CSS classes over the theme roles, no JavaScript | Tasqlet, Maillet |
| `desktop/` (planned) | Rust crate `bespex-desktop`: tray icon with status marks, X11/Wayland and desktop detection, single instance and local socket, config files, autostart | Tasqlet, CodeDeck, Maillet |
| [`android/`](android/) | Compose building blocks for wide windows (rail at the left, sub view rail, two columns, widths), after [`docs/bedienkonzept/BREITE-FENSTER.md`](docs/bedienkonzept/BREITE-FENSTER.md); copied into each app by `android/sync.sh` | Maillet; Tasqlet and Daylet follow |
| [`docs/shared-config.md`](docs/shared-config.md) | Settings every app shares in `~/.config/bespex/`: the preferred programs for viewing and editing (`apps.json`) | CodeDeck, FileDeck |
| `docs/popover.md` (planned) | Frame, building blocks, flows and keys every tray app shares (popover or sidebar) | Tasqlet, Maillet |
| [`docs/ZUSAMMENSPIEL.md`](docs/ZUSAMMENSPIEL.md) | Who owns which data, how the apps hand entries over, what Spex may read; the plan behind `interop.md` and `mcp.md` | Daylet, Maillet, Tasqlet, Spex |
| `docs/interop.md` (planned) | How the apps work together: command lines, URL schemes, socket protocol | every app that offers or uses a hand-over |
| `docs/mcp.md` (planned) | Convention for MCP servers of the apps | Tasqlet, then Maillet, CodeDeck |
| `docs/glossary.md` (planned) | Shared terms in German and English, with their meaning | every app |

Nothing here is a framework. A part exists only if at least two apps use it.

## Use it

Web apps (Vite):

```json
"dependencies": { "@bespex/themes": "github:bespex/kit#themes-v1.0.0" }
```

Rust apps:

```toml
bespex-desktop = { git = "https://github.com/bespex/kit", tag = "desktop-v0.1.0" }
```

Apps without a build step (Maillet) copy `themes/dist/` at a tag with a small script. The Android apps copy `android/src`
with `android/sync.sh` into a package of their own (`<app package>.kit`) and check the copies with `--check`. How to use the
themes: [themes/README.md](themes/README.md).

## Versions

Each part has its own tags (`themes-v…`, `desktop-v…`, `android-v…`; the Android part's version is in `android/VERSION`). Theme IDs, style values, role names and public
functions stay stable; a change that breaks one needs a new major version. Apps raise versions on purpose.

What comes next: [ROADMAP.md](ROADMAP.md); open questions and smaller tasks in [TODO.md](TODO.md), ideas in [IDEAS.md](IDEAS.md).

## License

MIT
