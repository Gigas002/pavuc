//! The picker: a popup list in the middle of the screen, the highlighted entry marked, the
//! ones that can't be chosen greyed out.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, StatefulWidget, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// One entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// As shown.
    pub label: String,
    /// Whether it can be chosen now (greyed out otherwise).
    pub available: bool,
}

/// What the picker shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picker {
    /// In the top border: what is being picked.
    pub title: &'static str,
    /// In the bottom border: what it applies to.
    pub caption: String,
    /// The entries.
    pub choices: Vec<Choice>,
    /// The highlighted entry.
    pub selected: usize,
}

/// A rectangle `percent_x` of `area`'s width and `height` lines, in its middle.
pub fn centered_rect(area: Rect, percent_x: u16, height: u16) -> Rect {
    let [horizontal] = Layout::horizontal([Constraint::Percentage(percent_x)])
        .flex(Flex::Center)
        .areas(area);
    let [vertical] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(horizontal);
    vertical
}

impl Picker {
    /// Where it goes on a screen of `screen`: the entries and two borders, never taller than
    /// the screen less four lines, nor shorter than three.
    pub fn area(&self, screen: Rect) -> Rect {
        let height = u16::try_from(self.choices.len())
            .unwrap_or(u16::MAX)
            .saturating_add(2)
            .min(screen.height.saturating_sub(4));
        centered_rect(screen, 60, height.max(3))
    }

    /// Draws it over what's on a screen of `screen`.
    pub fn render(&self, screen: Rect, buf: &mut Buffer) {
        let area = self.area(screen);
        Clear.render(area, buf);
        let items: Vec<ListItem> = self
            .choices
            .iter()
            .map(|choice| {
                let style = if choice.available {
                    ratatui::style::Style::default()
                } else {
                    theme::unavailable()
                };
                ListItem::new(choice.label.clone()).style(style)
            })
            .collect();
        let list = List::new(items)
            .block(
                Block::bordered()
                    .border_style(theme::accent())
                    .title(Span::styled(format!(" {} ", self.title), theme::title()))
                    .title_bottom(Line::from(format!(" {} ", self.caption)).style(theme::subtle())),
            )
            .highlight_style(theme::highlight())
            .highlight_symbol("➤ ");
        let mut state = ListState::default();
        state.select(Some(self.selected));
        StatefulWidget::render(list, area, buf, &mut state);
    }
}
