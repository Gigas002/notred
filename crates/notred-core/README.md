# notred-core

Notifications: the Freedesktop service on the session bus, the queue and its timeouts, the
event hooks, the history store, and the IPC wire with its line codec and socket server.
No command line, no drawing.

May depend on: no workspace crate; restricted libraries: `serde_json`, `turso`, `zbus`
([crates/README.md](../README.md)).

Features: `ipc` (default: the wire, the codec), `server` (the daemon's side:
D-Bus, the queue, the server), `history` (the SQLite-format store, through turso).

| Module | What |
| ------ | ---- |
| `wire` | The IPC messages ([docs/IPC.md](../../docs/IPC.md)) |
| `ipc` | The codec, the errors, the socket server |
| `host` | `NotredHost`: the bus, the queue, the server; `state`: what they share |
| `dbus` | The `org.freedesktop.Notifications` interface |
| `model`, `queue`, `timeouts` | The active notifications, their order and expiry |
| `events` | The `[events]` hooks and their overrides |
| `history` | The history store: an SQLite-format database through turso |
| `spawn` | Running a hook |
