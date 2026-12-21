//! The tab bar: a bordered row of tab titles, the current one highlighted.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Tabs, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// The bar's title, its tabs and the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabBar<'a> {
    /// In the top border.
    pub title: &'a str,
    /// Each tab's title, as shown.
    pub tabs: Vec<String>,
    /// The current tab.
    pub selected: usize,
}

impl Widget for TabBar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Tabs::new(self.tabs.into_iter().map(Line::from))
            .block(
                Block::bordered()
                    .title(format!(" {} ", self.title))
                    .title_style(theme::title()),
            )
            .select(self.selected)
            .highlight_style(theme::highlight())
            .divider("")
            .render(area, buf);
    }
}
