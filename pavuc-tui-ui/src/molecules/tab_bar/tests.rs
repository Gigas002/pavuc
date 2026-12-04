use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::TabBar;
use crate::tokens::theme;

#[test]
fn titles_in_a_box_the_current_one_highlighted() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 3));
    TabBar {
        title: "mixer",
        tabs: vec![" 1:One ".into(), " 2:Two ".into()],
        selected: 1,
    }
    .render(buf.area, &mut buf);
    let lines: Vec<String> = (0..3)
        .map(|y| (0..30).map(|x| buf[(x, y)].symbol()).collect())
        .collect();
    assert!(lines[0].starts_with("┌ mixer "), "{lines:?}");
    assert!(
        lines[1].contains("1:One") && lines[1].contains("2:Two"),
        "{lines:?}"
    );
    let two = lines[1].find("2:Two").unwrap() as u16;
    assert_eq!(buf[(two, 1)].bg, theme::ACCENT);
}
