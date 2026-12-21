//! A stream, a device or a sound card as a card: its name, its badges, a subtitle (where it
//! plays, its port, its profile), and its volume level or a note.

use pavuc_core::{Card as SoundCard, Device, PulseState, Stream, volume};
use pavuc_tui_ui::atoms::badge::Badge;
use pavuc_tui_ui::atoms::level::{Level, State};
use pavuc_tui_ui::molecules::card::{Body, Card};

#[cfg(test)]
mod tests;

/// Which way a stream goes, shown before the device it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Playback, to an output: `→`.
    Out,
    /// Recording, from an input: `←`.
    In,
}

impl Direction {
    fn arrow(self) -> &'static str {
        match self {
            Self::Out => "→",
            Self::In => "←",
        }
    }
}

fn level(percent: u32, muted: bool, writable: bool) -> Level {
    let state = if muted {
        State::Muted
    } else if !writable {
        State::Locked
    } else {
        State::Live
    };
    Level {
        percent,
        max: volume::UI_MAX_PERCENT,
        state,
    }
}

fn badges(muted: bool, default: bool) -> Vec<Badge> {
    let mut badges = Vec::new();
    if default {
        badges.push(Badge::Default);
    }
    if muted {
        badges.push(Badge::Muted);
    }
    badges
}

/// A playback or recording stream, with the client that runs it when its name differs, and
/// the device it plays to or records from (`?` when that device is gone).
pub fn stream(state: &PulseState, stream: &Stream, direction: Direction) -> Card {
    let target = match direction {
        Direction::Out => state.sink(stream.device),
        Direction::In => state.source(stream.device),
    }
    .map_or("?", |d| d.description.as_str());
    let arrow = direction.arrow();
    let client = state
        .client_name(stream.client)
        .filter(|c| !c.is_empty() && *c != stream.app_name);
    let subtitle = match client {
        Some(c) => format!("{c}  {arrow} {target}"),
        None => format!("{arrow} {target}"),
    };
    let body = if stream.has_volume {
        Body::Level(level(
            stream.volume_percent(),
            stream.mute,
            stream.volume_writable,
        ))
    } else {
        Body::Note("No volume control")
    };
    Card {
        title: stream.name.clone(),
        badges: badges(stream.mute, false),
        subtitle,
        body,
    }
}

/// An output or input device, with its active port and its state.
pub fn device(device: &Device, default: bool) -> Card {
    let port = device
        .active_port
        .as_ref()
        .and_then(|name| device.ports.iter().find(|p| &p.name == name))
        .map(|p| p.description.as_str());
    let subtitle = match port {
        Some(p) => format!("Port: {p}   [{}]", device.state.label()),
        None => format!("[{}]", device.state.label()),
    };
    Card {
        title: device.description.clone(),
        badges: badges(device.mute, default),
        subtitle,
        body: Body::Level(level(device.volume_percent(), device.mute, true)),
    }
}

/// A sound card, with its active profile.
pub fn configuration(card: &SoundCard) -> Card {
    let profile = card
        .active_profile
        .as_ref()
        .and_then(|name| card.profiles.iter().find(|p| &p.name == name))
        .map_or("(none)", |p| p.description.as_str());
    Card {
        title: card.description.clone(),
        badges: Vec::new(),
        subtitle: format!("Profile: {profile}"),
        body: Body::Note("Press Enter to change"),
    }
}
