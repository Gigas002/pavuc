//! The audio server as a port: what a frontend needs from a connection, so it can be
//! driven by a fake in tests. [`PulseClient`] is the real one.

use crate::{Command, PulseClient, PulseState, Result};

#[cfg(test)]
mod tests;

/// A connection to the audio server.
pub trait Server {
    /// Runs pending work; whether the snapshot changed.
    ///
    /// # Errors
    ///
    /// When the connection is lost.
    fn iterate(&mut self) -> Result<bool>;
    /// Everything the server shows, now.
    fn snapshot(&self) -> PulseState;
    /// Sends `command`; a refusal comes back through [`take_failures`](Self::take_failures).
    fn execute(&mut self, command: Command);
    /// The commands the server refused since the last call, as messages.
    fn take_failures(&mut self) -> Vec<String>;
}

impl Server for PulseClient {
    fn iterate(&mut self) -> Result<bool> {
        PulseClient::iterate(self)
    }

    fn snapshot(&self) -> PulseState {
        PulseClient::snapshot(self)
    }

    fn execute(&mut self, command: Command) {
        PulseClient::execute(self, command);
    }

    fn take_failures(&mut self) -> Vec<String> {
        PulseClient::take_failures(self)
    }
}
