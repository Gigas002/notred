# The crates

Every crate of notred, what it may depend on and what it owns. **This structure is a
rule**: a change to it needs a reason, the user's agreement, and lands here first. The
template's `scripts/check_crates.py` (the `crates` gate) checks every manifest against the
table and the diagram below. The layers and why they exist are in
[ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14; how they map onto this repository,
its §0.

The crates sit in `crates/`, each in the folder of its name.

## The graph

Arrows point from a crate to what it may depend on. Dependencies point down only.

```mermaid
flowchart TD
    subgraph l0 [Frontends: binaries]
        notred[notred]
        notredctl[notredctl]
        notred_tui[notred-tui]
    end
    subgraph l1 [Design system: no domain logic]
        notred_tui_ui[notred-tui-ui]
    end
    subgraph l2 [Use cases]
        notred_app[notred-app]
    end
    subgraph l3 [Domain and its IO]
        notred_core[notred-core]
    end

    notred_app --> notred_core
    notred --> notred_core
    notred --> notred_app
    notredctl --> notred_core
    notredctl --> notred_app
    notred_tui --> notred_core
    notred_tui --> notred_app
    notred_tui --> notred_tui_ui
```

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `notred-core` |  |  | `rusqlite`, `serde_json`, `zbus` |
| `notred-app` | `notred-core` |  | `serde_json` |
| `notred-tui-ui` |  |  | `ratatui` |
| `notred` | `notred-core`, `notred-app` | `zbus` | `clap`, `serde_json`, `toml`, `tracing-subscriber` |
| `notredctl` | `notred-core`, `notred-app` |  | `clap`, `serde_json`, `tracing-subscriber` |
| `notred-tui` | `notred-core`, `notred-app`, `notred-tui-ui` |  | `clap`, `ratatui`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use; **Tests also use**: the workspace
  crates and restricted libraries its tests may add (`[dev-dependencies]`: a live test
  driving a compositor or a bus). Anything else is an error.
- **Restricted dependencies** are the libraries that decide a terminal, a toolkit, a
  display protocol, a command line, a file format or a backend. Each may appear only in the
  crates that list it; every other library is free to use by the rules of ARCHITECTURE.md
  §10. The restricted libraries:
  <!-- restricted:begin -->
  `clap`, `crossterm`, `dirs`, `ratatui`, `rusqlite`, `serde_json`, `toml`, `tracing-subscriber`, `zbus`
  <!-- restricted:end -->
- A table lists what is **allowed**, not what is used: an edge can be added here before
  its first use.

## Who owns what

| Crate | Layer | Owns | Never |
| ----- | ----- | ---- | ----- |
| `notred-core` | Domain and its IO | Notifications: the model, queue, timeouts, events, the D-Bus service, history, the IPC wire and its Unix-socket server | argument parsing, drawing |
| `notred-app` | Use cases | The socket client notred and notredctl use, and the `notredctl` bridge notred-tui talks through (notredctl stays the only supported connector) | drawing, argument parsing |
| `notred-tui-ui` | Design system | The terminal's look: `tokens/` (the styles by role), `atoms/`, `molecules/`, from plain values | domain types; it never depends on a workspace crate |
| `notred` | Frontend | The daemon and its CLI: cli, config, settings, logger, commands | the wire format's code |
| `notredctl` | Frontend | The control client: cli, settings, logger | the wire format's code |
| `notred-tui` | Frontend | The terminal notification manager: cli, config, settings, logger, screens (state, view model, view) and widgets | the IPC client's code |

**Headless first**: everything notred does runs without a UI, so every frontend and the
tests share it and behave the same; a frontend only reads input and draws.
