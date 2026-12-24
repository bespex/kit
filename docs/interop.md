# How the apps work together

The contract between Daylet, Maillet, Tasqlet and Spex on the desktop. The plan behind it is
[`ZUSAMMENSPIEL.md`](ZUSAMMENSPIEL.md) (German); the tools for AI assistants are in [`mcp.md`](mcp.md).
The crate [`bespex-spexlet`](../spexlet/) implements it.

**State:** the parts marked *planned* are agreed but in no app yet.

## Finding each other

- An app is installed if its command (`daylet`, `maillet`, `tasqlet`, `spex`) is in the `PATH`. Whatever needs
  a missing app is not shown, rather than shown and refused.
- What an app can do is asked, never guessed from its version: `tools` on its socket. A request it does not
  know means it is too old; that is not offered either.

## Addresses

| Entry | Address | Opened by |
|---|---|---|
| Mail | `mid:<Message-ID>` (RFC 2392: percent-encoded, without `<>`) | `maillet mid:…` |
| Event | `daylet://event/<UID>/<day>` | *planned* |
| Task, idea | `tasqlet://item/<id>` | *planned* |

- The app registers its scheme in its `.desktop` file (`x-scheme-handler/…`).
- An address may come from any website. It may show an entry, nothing else: no change, no text taken over.
  The app checks the id before it uses it.
- The side that refers keeps the address; the other one keeps nothing and asks with `links` (*planned*).
- If the entry is gone, the app says so.

## Command lines

| Command | What it does |
|---|---|
| `tasqlet add [--plain] [--link ADDRESS [--name NAME]]… -- TITLE` | A task at the end of the focus list. `--plain`: the title as it stands, for words of others such as the subject of a mail |

Words of others go behind `--`, so they are never an option. An older Tasqlet answers `unknown option` (exit
code 2) to `--plain` and `--name`; then call it without them.

## The socket

- `$XDG_RUNTIME_DIR/bespex/<app>.sock`, mode 0600 in a folder of mode 0700. Next to it is `<app>.lock`: who holds
  it is the running app, a second start hands its request to that one.
- An app started on a data folder of its own (development, tests) uses `<app>-<hash of the folder>.sock`.
  `SPEX_CONFIG_DIR` moves all sockets and shared settings into one test folder.
- One connection per request: one line of JSON there, one line back, `{"result": …}` or
  `{"error": {"code": "…", "message": "…"}}`. Who hangs up no longer wants the answer.
- `code` is for the program, `message` for people. Common codes: `bad_request` (not understood; the message
  starts with `unknown variant` if the command is unknown), `gone` (no such entry any more), `offline` (a server
  cannot be reached). An app may add its own.

| Request | Answer |
|---|---|
| `{"cmd":"show"}` | brings the window to the front |
| `{"cmd":"tools"}` | the list of tools, each as MCP describes it |
| `{"cmd":"call","name":"…","arguments":{…}}` | the result of that tool |

Daylet, Tasqlet and Maillet answer all of these. Spex asks them this way; its own socket has the same place and form,
but requests of its own, since it offers no tools.

**While an app moves there**, a version from before may still run, for example right after an update. The new one
therefore also takes the old lock of its app before it starts, and hands over to the old one if that is
taken: two apps on the same data would overwrite each other.

## Accounts

`~/.config/bespex/accounts.json` lets one app offer an account another one has set up. Daylet and Maillet write their
accounts there; Maillet offers those of Daylet for its address book.

```json
{
  "schema": 1,
  "accounts": [{
    "app": "daylet",
    "id": "…",
    "provider": "mailbox-org",
    "user": "…",
    "addresses": ["…"],
    "services": [{ "kind": "carddav", "at": "https://…" }],
    "secret": { "service": "…", "user": "…" }
  }]
}
```

- **Never the password**, only its entry in the keyring (`secret`).
- An app writes and removes only its own entries, under the lock `accounts.lock`, and leaves alone what it does
  not know. It does not write over a file of a later `schema`.
- The other app offers the account by name. It reads the password only after the click, tests the connection and
  keeps its own copy. Removing the account in one app leaves the other one working.
