# Plan: notred

## Goal

Bring notred onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same daemon, the same
wire protocol byte for byte, the same notredctl output, and the same notred-tui (still
over `notredctl`), screens cell for cell and style for style, the same config, flags and
exit codes. Done when §0 lists no pending item and `scripts/gates.sh`, with the `crates`
gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- `notred-app` holds the socket client (from `libnotred::ipc::client`), which notred's
  `ping` and notredctl use, and the `notredctl` bridge notred-tui talks through (from
  `notred-tui/src/ctl`). libnotred keeps the wire types, the codec and the server.
- notred-tui still spawns `notredctl`, the only supported connector (README.md); its
  rows are libnotred's wire `HistoryRow`, so its own copy (`model/`) and its `serde_json`
  go.
- notred-tui's loop takes its ports: the terminal's keys, the subscription's news, the
  terminal, and a `History` port (list, remove, activate) that the bridge implements and
  the tests fake.
- One screen, the history, in two views (the list, a notification's actions), as today.

## Interface

Unchanged: [README.md](../README.md), [docs/IPC.md](IPC.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libnotred | as today, without `ipc/client` | Notifications, the D-Bus service, history, the wire, the codec, the server |
| notred-app | `client/` | The socket client: ping, list, dismiss, close all, activate, input, reload, pause, unpause, history, remove, subscribe |
| notred-app | `ctl/` | The `notredctl` bridge: ping, history, remove, activate, the subscription's refreshes |
| notred-tui-ui | `tokens/` | The styles by role (frame, hint, selected, heading) |
| notred-tui-ui | `atoms/`, `molecules/` | A truncated label, the row marker, a hint line; a titled panel, a list with its selected row reversed |
| notred, notredctl | as today | On `notred-app`'s client |
| notred-tui | `ui/` | The loop over its ports; `input/`: the terminal's keys |
| notred-tui | `screens/history/` | State (rows, selection, the view, status); `view_model/`; `view/` |
| notred-tui | `widgets/` | The header, the list, the actions, the detail, the footer |
| notred-tui | `app/` | Terminal setup and restore, the subscription, the bridge as the `History` port |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

**Screens**: one, the history: the list, or a notification's actions (`Esc` back).

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The client's move changes the wire or notredctl's output | Every request notredctl and `notred ping` send and what they print, against a fake daemon, before and after | Nothing ships until they're identical |
| The split changes what notred-tui draws or runs | Scripted notred-tui sessions against a fake `notredctl` (keys, refreshes, failures; 3 terminal sizes): every frame's cells and styles and every `notredctl` call, before and after | Same |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (2c05491).
- [x] 1.2 Workspace lints; public items documented; module folders; crate READMEs.
- [x] 1.3 `notred-app`: the socket client and the `notredctl` bridge; the binaries use
      them; notred-tui drops `model/` and `serde_json`. Done when the wire golden and the
      notred-tui sessions are identical.
- [x] 1.4 `notred-tui-ui`: tokens, atoms, molecules; notred-tui draws with them.
- [x] 1.5 notred-tui: the loop with its ports, `screens/history` as state + view model +
      view, `widgets/`. Done when the notred-tui sessions are identical.
- [x] 1.6 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 2c05491: nothing to update; dependabot grouped.
- 1.2: lints in the workspace; libnotred's public items documented (192); notredctl's
  `error`, notred's `config/{events,overrides}` and its tests in `main.rs` moved to module
  folders and `tests.rs` (notred-tui's `ui/` and `app/run.rs` go in 1.5); crate READMEs.
- 1.3: the wire golden (notredctl's 16 commands and `notred ping`, against a fake daemon
  answering, refusing, writing garbage, closing, or answering the wrong type; an absent
  daemon; no `XDG_RUNTIME_DIR`: every request line, stdout, stderr, exit code) is
  identical. 39 notred-tui sessions (13 scripts at 3 sizes, against a fake `notredctl`:
  navigation, actions, activation, removal, refreshes, failures, missing history, garbage,
  no `notredctl`, an empty history, quitting) are identical, every frame and every
  `notredctl` call; so are its 3 startup failures (the order of its first `list-history`
  and the `subscribe` child varies, before as after).
- 1.4: notred-tui's drawing uses the roles, atoms, the panel and the list; the 39 sessions
  are identical, every frame and every `notredctl` call.
- 1.5: notred-tui's loop takes the terminal's input (its own `Key`), the subscription's
  news, the terminal and a `History` port (`notredctl` in the binary, a fake in memory in
  the tests); the screen is given the port for the keys that need it, so its calls and
  messages come in the same order. The 39 sessions, now through the screen, the real
  `notredctl` bridge and the view, are identical to the ones before 1.3; so are the
  startup failures. Tests: 37, each layer on its own; 40 runs, 20 in parallel, without a
  failure. Before it, a0aa6c9 fixed quitting being cancelled by the subscription's end.
- 1.6: the template's scripts; CI's `crates` job; release builds stripped. `stress.sh 20`:
  10 binaries, 0 failures. The release notred-tui in a pseudo-terminal against a fake
  `notredctl` (moving, an action, back, removing, activating, quitting) draws what the
  binary from before 1.2 draws, makes the same calls, and exits 0.
