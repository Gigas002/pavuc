//! The bottom line: what the keys do, dim, after the status message when there is one.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// The status message (empty for none) and the keys' hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hints<'a> {
    /// What just happened, in the accent.
    pub status: &'a str,
    /// The keys and what they do.
    pub hint: &'a str,
}

impl Widget for Hints<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let line = if self.status.is_empty() {
            Line::from(self.hint).style(theme::dim())
        } else {
            Line::from(vec![
                Span::styled(self.status.to_string(), theme::accent()),
                Span::from("   "),
                Span::styled(self.hint, theme::dim()),
            ])
        };
        Paragraph::new(line).render(area, buf);
    }
}
