//! A volume level: a bar filled to the percentage, with the percentage written over it.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Style, Stylize};
use ratatui::text::Span;
use ratatui::widgets::{Gauge, Widget};

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// Whether the level can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// It can.
    Live,
    /// Muted: shown, greyed, "muted".
    Muted,
    /// Read-only: shown, greyed, "(locked)".
    Locked,
}

/// A level from 0 to `max` percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    /// The level, in percent.
    pub percent: u32,
    /// The percentage a full bar shows.
    pub max: u32,
    /// Whether it can change.
    pub state: State,
}

impl Level {
    /// What is written over the bar.
    pub fn label(self) -> String {
        match self.state {
            State::Muted => format!("{}%  muted", self.percent),
            State::Locked => format!("{}%  (locked)", self.percent),
            State::Live => format!("{}%", self.percent),
        }
    }

    /// The bar's color: grey when it can't change, red above 100 %, green up to it.
    pub fn color(self) -> ratatui::style::Color {
        match self.state {
            State::Muted | State::Locked => theme::level::OFF,
            State::Live if self.percent > 100 => theme::level::LOUD,
            State::Live => theme::level::NORMAL,
        }
    }

    /// How full the bar is, 0 to 1.
    pub fn ratio(self) -> f64 {
        (f64::from(self.percent) / f64::from(self.max)).clamp(0.0, 1.0)
    }
}

impl Widget for Level {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Gauge::default()
            .gauge_style(Style::default().fg(self.color()).bg(theme::level::TRACK))
            .ratio(self.ratio())
            .label(Span::from(self.label()).fg(theme::level::LABEL).bold())
            .render(area, buf);
    }
}
