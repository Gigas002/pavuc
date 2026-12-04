//! `libpavuc` — the PulseAudio/PipeWire control library powering `pavuc`,
//! a TUI analogue of pavucontrol.
//!
//! pavucontrol is a PulseAudio client. On modern systems PipeWire ships
//! `pipewire-pulse`, a drop-in PulseAudio server, so the very same client API
//! (`libpulse`) drives PipeWire transparently. This crate wraps that API behind
//! a small, UI-friendly surface:
//!
//! - [`PulseClient`] owns the connection and runs [`Command`]s (set volume,
//!   mute, move streams, change card profiles, select ports, set defaults).
//! - [`PulseState`] is an owned snapshot of everything pavucontrol shows
//!   (sinks, sources, playback/recording streams, and cards).
//! - [`Server`] and [`clock::Clock`] are the ports a frontend drives: the
//!   connection and the time, each with a fake for tests.
//!
//! # Example
//!
//! ```no_run
//! use libpavuc::PulseClient;
//!
//! let mut client = PulseClient::connect("my-app")?;
//! loop {
//!     client.iterate()?; // pump the main loop each tick
//!     let state = client.snapshot();
//!     for sink in &state.sinks {
//!         println!("{}: {}%", sink.description, sink.volume_percent());
//!     }
//!     # break;
//! }
//! # Ok::<(), libpavuc::Error>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod client;
pub mod clock;
mod command;
mod error;
mod model;
pub mod server;
pub mod volume;

pub use client::PulseClient;
pub use command::Command;
pub use error::{Error, Result};
pub use model::{Card, Device, DeviceState, Port, Profile, PulseState, Stream};
pub use server::Server;
