//! Connecting, the terminal's setup and restore, and the mixer run in the loop.

use pavuc_core::clock::SystemClock;
use pavuc_core::{PulseClient, Server};

use crate::screens::mixer::MixerScreen;
use crate::screens::mixer::{view, view_model};
use crate::settings::Settings;
use crate::ui::{self, Ports, input};

/// Connects to the audio server and runs the mixer until the user quits.
///
/// If the server goes away while running (e.g. `pipewire-pulse` restarts),
/// the mixer stays up and reconnects once the server is back.
///
/// # Errors
///
/// Returns an error if the first connection fails or the terminal loop
/// encounters an unrecoverable error.
pub fn run(settings: Settings) -> Result<(), Box<dyn std::error::Error>> {
    let server = connect(&settings)?;
    let clock = SystemClock::start();

    crate::logger::pause_stderr(true);
    let mut terminal = ratatui::init();
    let mut screen = MixerScreen::default();
    let result = ui::run(
        &mut screen,
        server,
        settings.tick,
        Ports {
            connect: &mut || connect(&settings),
            events: &mut input::Terminal,
            clock: &clock,
            draw: &mut |screen| {
                terminal
                    .draw(|frame| view::draw(frame, &view_model::build(screen)))
                    .map(drop)
            },
        },
    );
    ratatui::restore();
    crate::logger::pause_stderr(false);
    Ok(result?)
}

fn connect(settings: &Settings) -> Result<Box<dyn Server>, String> {
    PulseClient::connect(&settings.client_name)
        .map(|client| Box::new(client) as Box<dyn Server>)
        .map_err(|error| format!("{error} (is PulseAudio or pipewire-pulse running?)"))
}
