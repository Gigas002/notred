# libnotred

Notifications: the Freedesktop service on the session bus, the queue and its timeouts, the
event hooks, the history store, and the IPC wire with its line codec, socket server and
client. No command line, no drawing.

May depend on: no workspace crate; restricted libraries: `rusqlite`, `serde_json`, `zbus`
([docs/CRATES.md](../docs/CRATES.md)).

Features: `ipc` (default: the wire, the codec, the client), `server` (the daemon's side:
D-Bus, the queue, the server), `history` (the SQLite store).

| Module | What |
| ------ | ---- |
| `wire` | The IPC messages ([docs/IPC.md](../docs/IPC.md)) |
| `ipc` | The codec, the errors, the socket client and server |
| `host` | `NotredHost`: the bus, the queue, the server; `state`: what they share |
| `dbus` | The `org.freedesktop.Notifications` interface |
| `model`, `queue`, `timeouts` | The active notifications, their order and expiry |
| `events` | The `[events]` hooks and their overrides |
| `history` | The SQLite history store |
| `spawn` | Running a hook |
