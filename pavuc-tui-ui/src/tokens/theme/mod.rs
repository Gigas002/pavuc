//! The theme: every color and style pavuc draws with, in one place.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// The accent: the selection, the popup's border, the status message.
pub const ACCENT: Color = Color::Cyan;

/// Text in the accent color.
pub fn accent() -> Style {
    Style::default().fg(ACCENT)
}

/// The highlighted entry: dark on the accent, bold.
pub fn highlight() -> Style {
    Style::default().fg(Color::Black).bg(ACCENT).bold()
}

/// A title.
pub fn title() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

/// Text in the back: hints, empty tabs.
pub fn dim() -> Style {
    Style::default().fg(Color::DarkGray)
}

/// Secondary text: a card's subtitle, the popup's caption.
pub fn subtle() -> Style {
    Style::default().fg(Color::Gray)
}

/// A remark in place of a value.
pub fn note() -> Style {
    dim().add_modifier(Modifier::ITALIC)
}

/// A choice that can't be made now.
pub fn unavailable() -> Style {
    dim().add_modifier(Modifier::DIM)
}

/// A card's border: the accent, bold, when selected.
pub fn border(selected: bool) -> Style {
    if selected {
        accent().add_modifier(Modifier::BOLD)
    } else {
        dim()
    }
}

/// The colors of a volume level.
pub mod level {
    use ratatui::style::Color;

    /// Muted or locked.
    pub const OFF: Color = Color::DarkGray;
    /// Above 100 %.
    pub const LOUD: Color = Color::LightRed;
    /// Up to 100 %.
    pub const NORMAL: Color = Color::Green;
    /// The empty part of the bar.
    pub const TRACK: Color = Color::Black;
    /// The percentage written over the bar.
    pub const LABEL: Color = Color::White;
}

/// The colors of the badges.
pub mod badge {
    use ratatui::style::Color;

    /// "default".
    pub const DEFAULT: Color = Color::Yellow;
    /// "muted".
    pub const MUTED: Color = Color::Red;
}
