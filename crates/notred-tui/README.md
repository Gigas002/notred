# notred-tui

A terminal manager of notred's history: the notifications, their actions, removing them;
it talks to notred only through `notredctl` (`notred-app`'s bridge); its rows are
notred-core's wire `HistoryRow`.

May depend on: `notred-core`, `notred-app`, `notred-tui-ui`; restricted libraries: `clap`,
`ratatui`, `toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `settings` | The flags, `tui.toml`, the settings resolved from them |
| `ui` | The loop over its ports (the keys, the subscription's news, the terminal, the `History`); `input`: the terminal's keys |
| `screens::history` | The screen: state (rows, selection, the view, status), `view_model`, `view` |
| `widgets` | The header, the list, the actions, the detail, the key hints |
| `app` | Start-up: `notredctl ping`, the subscription, the terminal, `notredctl` as the `History` port |
| `logger` | Logging |
