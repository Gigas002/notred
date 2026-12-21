# notredctl

The control client, and the only supported way to talk to notred: one command per run
over the socket, JSON or a short line on stdout.

May depend on: `notred-core`, `notred-app`; restricted libraries: `clap`, `serde_json`,
`tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `settings` | The commands and flags; the socket resolved |
| `app` | Running a command and printing its result |
| `logger`, `error` | Logging; the binary's errors |
