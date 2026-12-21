use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::Hints;
use crate::tokens::theme;

fn line(status: &str) -> Buffer {
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, 1));
    Hints {
        status,
        hint: "q quit",
    }
    .render(buf.area, &mut buf);
    buf
}

#[test]
fn hints_alone_are_dim() {
    let buf = line("");
    assert_eq!(buf[(0, 0)].symbol(), "q");
    assert_eq!(buf[(0, 0)].fg, ratatui::style::Color::DarkGray);
}

#[test]
fn a_status_comes_first_in_the_accent() {
    let buf = line("Done");
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert!(text.starts_with("Done   q quit"), "{text:?}");
    assert_eq!(buf[(0, 0)].fg, theme::ACCENT);
}
