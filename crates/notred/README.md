# notred

The daemon: it reads `notred.toml` and its override fragments, starts notred-core's host
(`notred run`), and checks a running one (`notred ping`).

May depend on: `notred-core`, `notred-app`; restricted libraries: `clap`, `serde_json`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `settings` | The flags; the settings resolved from them and the config |
| `config` | `notred.toml`, its `[events]` and the override fragments |
| `app` | Starting the daemon |
| `commands` | `ping` |
| `logger`, `error` | Logging; the binary's errors |
