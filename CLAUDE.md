# be spex kit

What more than one be spex app shares (README.md); what comes next in ROADMAP.md (open questions and tasks in TODO.md, ideas in IDEAS.md). Parts:
`themes/` (`@bespex/themes`, see themes/README.md) and `android/` (Compose code for wide windows, copied into each app,
see android/README.md and docs/bedienkonzept/BREITE-FENSTER.md).

## Rules

- Only what at least two apps use goes in. Theme ids, style values, role names and public functions
  stay stable; a breaking change needs a new major version.
- Code, comments and commit messages in English; ROADMAP.md, TODO.md and IDEAS.md in German.
- `themes/dist/` and `themes/src/data.gen.ts` are generated and checked in: after every change to
  `themes/src`, `themes/colors` or `themes/styles` run `npm run build` and `npm run check`.
- Node 22 via nvm (`export NVM_DIR=~/.local/share/nvm; . $NVM_DIR/nvm.sh`); the system node is too old.
- `android/src/*.kt` is the only place to change the shared Compose code; apps hold generated copies. After a change raise
  `android/VERSION` and run `android/sync.sh <app source root> <package>` per app (`--check` compares without writing).
- `spexlet/` (Rust): after a change `cargo fmt --all`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. It implements
  `docs/interop.md` and `docs/mcp.md`; change both together. Requests and answers stay readable for older apps.
- `dav/` (Rust): the same checks; the tests start a Radicale (`radicale` or `pipx`; `BESPEX_DAV_REQUIRED=1` fails without one).
  Apps keep `Cards` on disk, so its form stays readable. `dav/update-data.sh` renews the shipped provider list before a release.
- Gallery: `npm run gallery`, then http://localhost:4380/themes/gallery/ (`?theme=…&style=…`).

## Commits

- Author and committer **Bert Speckels <skrrytch@speckels.net>** (local git config).
- No AI hints in any form: no `Co-Authored-By` for Claude, no `Claude-Session`, no "Generated with
  Claude Code", in commits and pull requests. The local `commit-msg` hook rejects them.
- Commit only when asked. Tags per part (`themes-v…`, `spexlet-v…`, `dav-v…`, `desktop-v…`, `android-v…`), pushed only when asked.

## Tasks, ideas, roadmap

Open questions and planned tasks go in `TODO.md`, ideas in `IDEAS.md`, a roadmap planned by the AI (optional) in `ROADMAP.md` (repository root; structure and rules in `~/.claude/CLAUDE.md`). All three are committed and pushed: no credentials, personal data, internal URLs, hostnames or IPs. Never implement anything from `IDEAS.md` without explicit approval.
