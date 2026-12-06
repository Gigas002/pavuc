use ratatui::style::{Color, Modifier};

use super::{ACCENT, border, highlight, note, unavailable};

#[test]
fn the_highlight_is_dark_on_the_accent() {
    let style = highlight();
    assert_eq!((style.fg, style.bg), (Some(Color::Black), Some(ACCENT)));
    assert!(style.add_modifier.contains(Modifier::BOLD));
}

#[test]
fn a_selected_border_is_the_accent_in_bold() {
    assert_eq!(border(true).fg, Some(ACCENT));
    assert!(border(true).add_modifier.contains(Modifier::BOLD));
    assert_eq!(border(false).fg, Some(Color::DarkGray));
}

#[test]
fn notes_are_italic_and_unavailable_choices_dim() {
    assert!(note().add_modifier.contains(Modifier::ITALIC));
    assert!(unavailable().add_modifier.contains(Modifier::DIM));
}
