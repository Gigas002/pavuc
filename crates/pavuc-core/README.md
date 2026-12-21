# pavuc-core

pavuc's audio library, without a terminal: the PulseAudio connection (PipeWire through
`pipewire-pulse` too), the snapshot of everything it shows, the commands it runs, and the
ports a frontend drives. The binary (`pavuc`) draws the snapshot and turns keys into
commands.

May depend on: no workspace crate; restricted libraries: `libpulse-binding`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `client` | `PulseClient`: the connection; runs commands, keeps the snapshot current |
| `model` | `PulseState` and its sinks, sources, streams and cards |
| `command` | `Command`: set a volume, mute, move a stream, pick a port or profile, set a default |
| `volume` | Volume steps and percentages |
| `server` | The `Server` port, which `PulseClient` implements, so frontends are tested against a fake |
| `clock` | The `Clock` port: `SystemClock`, and `ManualClock` for tests |

`examples/list.rs` prints what a running server shows.
