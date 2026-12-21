//! A remark in place of a value: "No volume control".

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note<'a>(pub &'a str);

impl Widget for Note<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.0)
            .style(theme::note())
            .render(area, buf);
    }
}
