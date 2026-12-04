use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::{Body, Card, HEIGHT};
use crate::atoms::badge::Badge;
use crate::atoms::level::{Level, State};
use crate::tokens::theme;

fn card(body: Body) -> Card {
    Card {
        title: "music".into(),
        badges: vec![Badge::Default, Badge::Muted],
        subtitle: "→ speakers".into(),
        body,
    }
}

fn lines(card: &Card, selected: bool, width: u16) -> (Vec<String>, Buffer) {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, HEIGHT));
    card.render(selected, buf.area, &mut buf);
    let lines = (0..HEIGHT)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect())
        .collect();
    (lines, buf)
}

#[test]
fn title_badges_subtitle_and_level() {
    let level = Level {
        percent: 50,
        max: 150,
        state: State::Live,
    };
    let (lines, _) = lines(&card(Body::Level(level)), false, 50);
    assert!(lines[0].starts_with("┌ music "), "{lines:?}");
    assert!(lines[0].contains("★ default 🔇"), "{lines:?}");
    assert!(lines[0].ends_with("muted ┐"), "{lines:?}");
    assert!(lines[1].contains("→ speakers"));
    assert!(lines[2].contains("50%"));
}

#[test]
fn a_note_instead_of_a_level() {
    let (lines, buf) = lines(&card(Body::Note("No volume control")), false, 40);
    assert!(lines[2].contains("No volume control"));
    assert!(buf[(1, 2)].modifier.contains(Modifier::ITALIC));
}

#[test]
fn a_selected_card_has_an_accent_border() {
    let (_, buf) = lines(&card(Body::Note("x")), true, 20);
    assert_eq!(buf[(0, 0)].fg, theme::ACCENT);
}

#[test]
fn draws_borders_only_when_there_is_no_room_inside() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 10, 2));
    card(Body::Note("x")).render(false, buf.area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "┌");
}
