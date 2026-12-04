//! Application state machine and main event loop.

use std::time::Duration;

use libpavuc::clock::{Clock, SystemClock};
use libpavuc::{PulseClient, Server};
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::settings::Settings;
use crate::ui;

mod state;

pub use state::{App, PopupKind, Tab};

/// How long to wait between reconnection attempts after the server went away.
const RECONNECT_INTERVAL: Duration = Duration::from_secs(1);

/// Connects to the audio server and runs the TUI until the user quits.
///
/// If the server goes away while running (e.g. `pipewire-pulse` restarts),
/// the TUI stays up and reconnects once the server is back.
///
/// # Errors
///
/// Returns an error if the first connection fails or the terminal loop
/// encounters an unrecoverable error.
pub fn run(settings: Settings) -> Result<(), Box<dyn std::error::Error>> {
    let client = connect(&settings)?;
    let clock = SystemClock::start();

    crate::logger::pause_stderr(true);
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, client, &clock, &settings);
    ratatui::restore();
    crate::logger::pause_stderr(false);
    result
}

fn connect(settings: &Settings) -> Result<Box<dyn Server>, String> {
    PulseClient::connect(&settings.client_name)
        .map(|client| Box::new(client) as Box<dyn Server>)
        .map_err(|error| format!("{error} (is PulseAudio or pipewire-pulse running?)"))
}

fn event_loop(
    terminal: &mut ratatui::DefaultTerminal,
    client: Box<dyn Server>,
    clock: &dyn Clock,
    settings: &Settings,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::default();
    let mut client = Some(client);
    let mut next_attempt = clock.now();
    // Redraw only when something visible changed, not on every tick.
    let mut redraw = true;

    while !app.should_quit {
        match &mut client {
            Some(connected) => match connected.iterate() {
                Ok(changed) => {
                    if changed {
                        app.update_state(connected.snapshot());
                        redraw = true;
                    }
                    let failures = connected.take_failures();
                    if !failures.is_empty() {
                        app.report_failures(failures);
                        redraw = true;
                    }
                }
                Err(error) => {
                    tracing::warn!("{error}; reconnecting");
                    client = None;
                    app.set_disconnected();
                    next_attempt = clock.now() + RECONNECT_INTERVAL;
                    redraw = true;
                }
            },
            None if clock.now() >= next_attempt => match connect(settings) {
                Ok(connected) => {
                    tracing::info!("reconnected to the audio server");
                    client = Some(connected);
                    app.set_connected();
                    redraw = true;
                }
                Err(error) => {
                    tracing::debug!("reconnect failed: {error}");
                    next_attempt = clock.now() + RECONNECT_INTERVAL;
                }
            },
            None => {}
        }

        if redraw {
            terminal.draw(|frame| ui::render(frame, &app))?;
            redraw = false;
        }

        if event::poll(settings.tick)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    app.status.clear();
                    if let Some(command) = app.handle_key_event(key)
                        && let Some(connected) = &mut client
                    {
                        connected.execute(command);
                    }
                    redraw = true;
                }
                Event::Resize(..) => redraw = true,
                _ => {}
            }
        }
    }

    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
