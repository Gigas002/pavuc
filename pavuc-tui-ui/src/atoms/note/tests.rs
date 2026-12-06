use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::widgets::Widget;

use super::Note;

#[test]
fn an_italic_line() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 8, 1));
    Note("No vol").render(buf.area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "N");
    assert!(buf[(0, 0)].modifier.contains(Modifier::ITALIC));
}
