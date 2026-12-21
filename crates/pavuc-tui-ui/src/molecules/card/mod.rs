//! A card: a bordered box with a bold title, badges on the right of the top border, a
//! subtitle line, and a volume level or a note below it.

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Widget};

use crate::atoms::badge::Badge;
use crate::atoms::level::Level;
use crate::atoms::note::Note;
use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// The lines a card takes: two borders, the subtitle and the body.
pub const HEIGHT: u16 = 4;

/// A card's second line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// A volume level.
    Level(Level),
    /// A note instead.
    Note(&'static str),
}

/// What a card shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// In the top border, bold.
    pub title: String,
    /// On the right of the top border.
    pub badges: Vec<Badge>,
    /// The first line inside.
    pub subtitle: String,
    /// The second line inside.
    pub body: Body,
}

impl Card {
    /// Draws the card in `area`, its border in the accent when `selected`.
    pub fn render(&self, selected: bool, area: Rect, buf: &mut Buffer) {
        let mut block = Block::bordered()
            .border_style(theme::border(selected))
            .title(Span::styled(format!(" {} ", self.title), theme::title()));
        if !self.badges.is_empty() {
            let spans: Vec<_> = self.badges.iter().map(|b| b.span()).collect();
            block = block.title(Line::from(spans).right_aligned());
        }
        let inner = block.inner(area);
        block.render(area, buf);
        if inner.height == 0 {
            return;
        }
        let [subtitle, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(inner);
        Paragraph::new(self.subtitle.as_str())
            .style(theme::subtle())
            .render(subtitle, buf);
        match self.body {
            Body::Level(level) => level.render(body, buf),
            Body::Note(note) => Note(note).render(body, buf),
        }
    }
}
