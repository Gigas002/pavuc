//! Cards one under the other, scrolled so the selected one is in view.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::card::{Card, HEIGHT};

#[cfg(test)]
mod tests;

/// The cards and which is selected.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CardList {
    /// The cards, top first.
    pub cards: Vec<Card>,
    /// The selected card.
    pub selected: usize,
}

impl CardList {
    /// The first card shown in `height` lines: as many as fit, the selected one last when
    /// it would be below them.
    pub fn offset(&self, height: u16) -> usize {
        let visible = usize::from(height / HEIGHT).max(1);
        self.selected.saturating_sub(visible - 1)
    }

    /// Draws the cards that fit in `area`.
    pub fn render(&self, area: Rect, buf: &mut Buffer) {
        let visible = usize::from(area.height / HEIGHT).max(1);
        let offset = self.offset(area.height);
        for (row, (index, card)) in self
            .cards
            .iter()
            .enumerate()
            .skip(offset)
            .take(visible)
            .enumerate()
        {
            let rect = Rect {
                y: area.y.saturating_add(row as u16 * HEIGHT),
                height: HEIGHT,
                ..area
            }
            .intersection(area);
            if rect.is_empty() {
                break;
            }
            card.render(index == self.selected, rect, buf);
        }
    }
}
