# notred-tui-ui

notred-tui's look, from plain values: the styles by role, a few atoms, a titled panel and a
list. It knows nothing of notifications.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens` | `Role` (frame, hint, selected, heading) and its `style` |
| `atoms` | A label cut to a width, the selected row's marker, a hint line |
| `molecules::panel` | A bordered box with a title |
| `molecules::list` | A list in a panel, the selected row reversed |
