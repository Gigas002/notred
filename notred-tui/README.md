# notred-tui

A terminal manager of notred's history: the notifications, their actions, removing them;
it talks to notred only through `notredctl`.

May depend on: `libnotred`, `notred-app`, `notred-tui-ui`; restricted libraries: `clap`,
`ratatui`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `settings` | The flags, `tui.toml`, the settings resolved from them |
| `ctl`, `model` | `notredctl` as a subprocess; the history rows it prints |
| `app` | The state, the keys, the loop |
| `ui` | Drawing |
| `logger` | Logging |
