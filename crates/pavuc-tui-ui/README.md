# pavuc-tui-ui

pavuc's terminal design system, on `ratatui`: the look and the reusable pieces. **No audio
logic**: it depends on no workspace crate, and every piece takes plain values (text, a
percentage, a few flags), so it is tested on its own. The binary (`pavuc`) builds its
widgets and its screen from it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1):

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::theme` | the accent, the highlight, dim and subtle text, borders, the level and badge colors |
| atoms | `atoms::level` | a volume bar with its percentage, green, red above 100 %, grey when muted or locked |
| | `atoms::badge` | `★ default`, `🔇 muted` |
| | `atoms::note` | an italic remark in place of a value |
| | `atoms::message` | a dim message on an area's middle line |
| | `atoms::hints` | the bottom line: the status message, then what the keys do |
| molecules | `molecules::card` | a bordered card: title, badges, subtitle, a level or a note |
| | `molecules::card_list` | cards one under the other, scrolled to the selection |
| | `molecules::tab_bar` | the tabs in a titled box, the current one highlighted |
| | `molecules::picker` | a popup list in the middle of the screen |

Paths name the level (`pavuc_tui_ui::atoms::level::Level`); the crate root re-exports
nothing.
