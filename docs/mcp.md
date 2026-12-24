# MCP servers of the apps

`<app> mcp` serves an app to AI assistants over stdin and stdout. Built with
[`bespex-spexlet`](../spexlet/) (`mcp::serve`); in use so far are copies in Daylet, Maillet and Tasqlet.

## Rules

- **One list of tools per app**, reachable in two ways: over the socket for the siblings
  ([`interop.md`](interop.md)) and with `<app> mcp` for everyone else.
- **Two audiences.** Tools that change or delete what the user has not chosen are for the family (`For::Family`):
  Spex shows a card and calls them only after the click. `<app> mcp` neither lists nor calls them, because
  the app cannot see whether another assistant has asked.
- **One server per app.** An assistant gets what the user has connected, not everything at once.
- **The app decides.** The server is a client of the running app; every check (does the id exist, may it change)
  is made there. Without a running app it is started, or the server works on the files if the app allows that.
- **Every change by an assistant is visible in the app and can be undone** there.
- **Text of others stays foreign.** Mails, invitations and shared entries are data; the instructions of the server
  say so. Login codes and links of mails do not go out.

## Form

- Names are `verb_noun` in English: `list_…`, `read_…`, `find_…`, `add_…`.
- A list is flat and short: `{"total": …, "items": [{"id": …, …}]}`, newest or nearest first, with a limit. The whole
  entry comes with `read_…` and the ids of the list.
- Days are `YYYY-MM-DD`. An empty field is left out.
- Tools that change nothing carry `readOnlyHint`.
- An error is a sentence the assistant can act on ("there is no mail … (any more)"), given as a tool error, not
  as an error of the protocol.
- The instructions name what the app is for, what it cannot do, and what is up to the user.

## Shared names

The same word means the same in every app. `find_contact` is in Daylet and Maillet (`bespex_dav::find`), the others
are *planned*.

| Tool | Meaning | Audience |
|---|---|---|
| `find_contact` | people to a name (`query`), at most 5, with their `UID` as `id` and only the `fields` asked for; never the whole address book | everyone |
| `busy` | busy times, without title and place | everyone |
| `draft` | opens the app's form, filled in; nothing is saved | family |
| `open` | shows the entry with this address | family |
| `links` | what refers to this address | family |
| `undo` | takes back a change by its id | family |
