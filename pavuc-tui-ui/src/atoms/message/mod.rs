//! A message alone in an area, dim, on its middle line: an empty tab, a lost connection.

use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::widgets::{Paragraph, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// A message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message<'a>(pub &'a str);

/// The line in the middle of `area`.
pub fn centered_line(area: Rect) -> Rect {
    let [line] = Layout::vertical([Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(area);
    line
}

impl Widget for Message<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(self.0)
            .style(theme::dim())
            .alignment(Alignment::Center)
            .render(centered_line(area), buf);
    }
}
