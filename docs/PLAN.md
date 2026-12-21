# Plan: pavuc

## Goal

Bring pavuc onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same keys, the same
screens cell for cell, the same config, flags and exit codes, the same reconnecting. Done
when §0 lists no pending item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- The audio server is a port, `libpavuc::Server`, which `PulseClient` implements: the
  loop, and so the mixer, are tested against a fake server.
- Time is a port, `libpavuc::Clock` (the reconnect interval); keys come through an
  `Events` port in the binary.
- Every key press clears the status line, as before, even one the mixer ignores (an F-key,
  a Ctrl or Alt chord): the input port passes those on as `Key::Other` instead of dropping
  them.
- One screen, the mixer: tabs, the cards of the current tab, the footer, and the picker
  popup over them.

## Interface

Unchanged: [README.md](../README.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libpavuc | `client/`, `command/`, `model/`, `volume` | As today |
| libpavuc | `server/` | The `Server` port: iterate, snapshot, execute, failures; `PulseClient` implements it |
| libpavuc | `clock/` | The `Clock` port (`SystemClock`, `ManualClock`) |
| pavuc-tui-ui | `tokens/` | The theme: the accent, the dim and muted colors, the highlight |
| pavuc-tui-ui | `atoms/` | A volume level gauge, a badge, a note, a centred message, the hints line |
| pavuc-tui-ui | `molecules/` | A card, a list of cards that scrolls to the selection, the tab bar, the picker popup |
| pavuc | `cli/`, `config/`, `settings/`, `logger/` | As today |
| pavuc | `ui/` | The loop over the server, clock and input ports; `input/` |
| pavuc | `screens/mixer/` | State and keys (the commands they send); `view_model/`; `view/` |
| pavuc | `widgets/` | The stream, device and card cards, the picker |
| pavuc | `app/` | Connecting, the terminal's setup and restore, the loop run |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn | Every frame of 1512 scenarios (6 server states, 36 key scripts, 7 terminal sizes, tiny ones included) captured before the refactor and compared after | Nothing ships until they're identical |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (b35e047).
- [x] 1.2 `libpavuc`: the `Server` and `Clock` ports; the loop uses them.
- [x] 1.3 `pavuc-tui-ui`: tokens, atoms, molecules, each tested on its own.
- [x] 1.4 The loop with its ports in `ui/`, `screens/mixer` as state + view model + view,
      `widgets/`, the fakes; the old `ui/`, `app/state.rs` and `utils/` removed. Done
      when the 1512 frames are identical.
- [x] 1.5 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 b35e047.
- 1.2 601c4f9.
- 1.3 4109a5b: the workspace sets the lints for every crate.
- 1.4: the 1512 frames are identical. Run in a pseudo-terminal against a private
  PipeWire server (its own runtime directory, not the user's session): the tabs answer
  their keys, killing and restarting `pipewire-pulse` shows "lost" then "Reconnected", and
  `q` exits 0.
- 1.5: `scripts/gates.sh` passes with the `crates` gate ("3 crates follow
  docs/CRATES.md"); `stress.sh 20`: 20 x 3 binaries, no failures. `pavuc-tui-ui` is
  published before `pavuc`, which needs it (`deploy.yml`), and has its own coverage flag.
  Release builds are stripped (`[profile.release]`); `deploy.yml` already stripped the
  shipped binary. The packaging dry run (`cargo publish --dry-run`) was not run.
