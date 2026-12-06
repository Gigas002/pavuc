//! A badge in a card's top border: the default device, a muted one.

use ratatui::style::Stylize;
use ratatui::text::Span;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// The default device.
    Default,
    /// Muted.
    Muted,
}

impl Badge {
    /// The badge as text in its color, with a space after it.
    pub fn span(self) -> Span<'static> {
        match self {
            Self::Default => Span::from("★ default ").fg(theme::badge::DEFAULT),
            Self::Muted => Span::from("🔇 muted ").fg(theme::badge::MUTED),
        }
    }
}
