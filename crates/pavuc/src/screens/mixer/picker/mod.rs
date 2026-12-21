//! The picker over the mixer: what it applies to, its entries, and the command the chosen
//! one sends.

use pavuc_core::Command;

#[cfg(test)]
mod tests;

/// A modal selection popup (device routing, port, or profile picker).
pub struct Popup {
    /// What the popup selects and which object it applies to.
    pub kind: PopupKind,
    /// What it applies to, in the bottom border ("Port for \"Speakers\":").
    pub title: String,
    /// Selectable entries.
    pub items: Vec<PopupItem>,
    /// Currently highlighted entry.
    pub selected: usize,
}

/// One selectable entry in a [`Popup`].
pub struct PopupItem {
    /// Text shown to the user.
    pub label: String,
    /// Opaque value (port/profile name, or stringified device index) applied on confirm.
    pub value: String,
    /// Whether the entry is currently available (greyed out otherwise).
    pub available: bool,
}

/// What a [`Popup`] configures.
pub enum PopupKind {
    /// Move a playback stream to the sink with the chosen index.
    MoveSinkInput(u32),
    /// Move a recording stream to the source with the chosen index.
    MoveSourceOutput(u32),
    /// Set the active port of the sink with the given index.
    SinkPort(u32),
    /// Set the active port of the source with the given index.
    SourcePort(u32),
    /// Set the active profile of the card with the given index.
    CardProfile(u32),
}

impl Popup {
    /// The command for the highlighted entry.
    pub fn confirm(self) -> Option<Command> {
        let item = self.items.into_iter().nth(self.selected)?;
        match self.kind {
            PopupKind::MoveSinkInput(index) => item
                .value
                .parse()
                .ok()
                .map(|sink| Command::MoveSinkInput { index, sink }),
            PopupKind::MoveSourceOutput(index) => item
                .value
                .parse()
                .ok()
                .map(|source| Command::MoveSourceOutput { index, source }),
            PopupKind::SinkPort(index) => Some(Command::SetSinkPort {
                index,
                port: item.value,
            }),
            PopupKind::SourcePort(index) => Some(Command::SetSourcePort {
                index,
                port: item.value,
            }),
            PopupKind::CardProfile(card) => Some(Command::SetCardProfile {
                card,
                profile: item.value,
            }),
        }
    }
}
