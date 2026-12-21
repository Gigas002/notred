# notred-app

What notred's frontends share: the socket client notred (`ping`) and notredctl use, and the
`notredctl` bridge notred-tui talks through. notredctl stays the only supported connector
(README.md), so notred-tui runs it rather than opening the socket.

May depend on: `notred-core`; restricted libraries: `serde_json`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `client` | The socket client: ping, list, dismiss, close all, activate, input, reload, pause, unpause, history, remove, subscribe |
| `ctl` | `notredctl` as a subprocess: ping, history, remove, activate, and the subscription's refreshes |
