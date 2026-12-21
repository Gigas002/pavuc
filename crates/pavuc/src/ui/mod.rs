//! The terminal's loop: [`run`] drives the mixer from the audio server, a clock and an
//! input source ([`input`]), all injected, and draws through a function it is given, so the
//! loop is tested without a terminal, a server or waiting.
//!
//! It draws only when something visible changed: the server's snapshot, a refused command,
//! a key, a resize, the connection lost or back. When the server goes away (`pipewire-pulse`
//! restarts), the mixer stays up and a new connection is tried every
//! [`RECONNECT_INTERVAL`].

pub mod input;

use std::io;
use std::time::Duration;

use pavuc_core::Server;
use pavuc_core::clock::Clock;

use crate::screens::mixer::MixerScreen;
use input::{Events, Input};

#[cfg(test)]
mod tests;

/// How long to wait between reconnection attempts after the server went away.
pub const RECONNECT_INTERVAL: Duration = Duration::from_secs(1);

/// The loop's ports.
pub struct Ports<'a> {
    /// Opens a new connection, after the last one was lost.
    pub connect: &'a mut dyn FnMut() -> Result<Box<dyn Server>, String>,
    /// Where keys come from.
    pub events: &'a mut dyn Events,
    /// The time, for the reconnect interval.
    pub clock: &'a dyn Clock,
    /// Draws the screen.
    pub draw: &'a mut dyn FnMut(&MixerScreen) -> io::Result<()>,
}

/// Runs until the user quits: pumps the server, draws when something changed, waits up
/// to `tick` for a key and hands it to the screen, sending the command it gives.
///
/// # Errors
///
/// The input source's or `draw`'s.
pub fn run(
    screen: &mut MixerScreen,
    server: Box<dyn Server>,
    tick: Duration,
    ports: Ports<'_>,
) -> io::Result<()> {
    let Ports {
        connect,
        events,
        clock,
        draw,
    } = ports;
    let mut server = Some(server);
    let mut next_attempt = clock.now();
    let mut redraw = true;

    while !screen.should_quit {
        match &mut server {
            Some(connected) => match connected.iterate() {
                Ok(changed) => {
                    if changed {
                        screen.update_state(connected.snapshot());
                        redraw = true;
                    }
                    let failures = connected.take_failures();
                    if !failures.is_empty() {
                        screen.report_failures(failures);
                        redraw = true;
                    }
                }
                Err(error) => {
                    tracing::warn!("{error}; reconnecting");
                    server = None;
                    screen.set_disconnected();
                    next_attempt = clock.now() + RECONNECT_INTERVAL;
                    redraw = true;
                }
            },
            None if clock.now() >= next_attempt => match connect() {
                Ok(connected) => {
                    tracing::info!("reconnected to the audio server");
                    server = Some(connected);
                    screen.set_connected();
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
            draw(screen)?;
            redraw = false;
        }

        match events.next(tick)? {
            Some(Input::Key(key)) => {
                if let Some(command) = screen.key(key)
                    && let Some(connected) = &mut server
                {
                    connected.execute(command);
                }
                redraw = true;
            }
            Some(Input::Resize) => redraw = true,
            None => {}
        }
    }
    Ok(())
}
