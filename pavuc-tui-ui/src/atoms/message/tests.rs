use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::{Message, centered_line};

#[test]
fn the_middle_line() {
    let line = centered_line(Rect::new(0, 0, 10, 5));
    assert_eq!((line.y, line.height, line.width), (2, 1, 10));
}

#[test]
fn drawn_centred_on_the_middle_line() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 8, 3));
    Message("none").render(buf.area, &mut buf);
    let middle: String = (0..8).map(|x| buf[(x, 1)].symbol()).collect();
    assert_eq!(middle, "  none  ");
}
