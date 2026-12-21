use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::{Level, State};
use crate::tokens::theme;

fn level(percent: u32, state: State) -> Level {
    Level {
        percent,
        max: 150,
        state,
    }
}

#[test]
fn labels_and_colors_by_state() {
    assert_eq!(level(50, State::Live).label(), "50%");
    assert_eq!(level(50, State::Muted).label(), "50%  muted");
    assert_eq!(level(50, State::Locked).label(), "50%  (locked)");
    assert_eq!(level(100, State::Live).color(), theme::level::NORMAL);
    assert_eq!(level(101, State::Live).color(), theme::level::LOUD);
    assert_eq!(level(120, State::Muted).color(), theme::level::OFF);
}

#[test]
fn the_ratio_is_of_the_maximum_and_never_past_full() {
    assert_eq!(level(75, State::Live).ratio(), 0.5);
    assert_eq!(level(300, State::Live).ratio(), 1.0);
}

#[test]
fn draws_the_label_over_the_bar() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
    level(75, State::Live).render(buf.area, &mut buf);
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(text.contains("75%"), "{text:?}");
}
