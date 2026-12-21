# pavuc (binary)

The terminal mixer: reads the flags and the config, connects to the audio server through
`pavuc-core`, and runs the mixer screen, drawn with `pavuc-tui-ui`. Users' documentation is
the [repository README](../../README.md).

May depend on: `pavuc-core`, `pavuc-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `settings`, `logger` | Flags, the config file, what they resolve to, logging |
| `app` | Connecting, the terminal's setup and restore, the mixer run in the loop |
| `ui` | The loop over its ports (server, clock, input, draw); `ui::input`: keys and the `Events` port |
| `screens::mixer` | The state and what keys do (the commands they send); `picker`; `view_model`; `view` |
| `widgets` | Streams, devices and sound cards as cards; the picker |
| `testing` | Fakes for the ports and sample data, for tests |
