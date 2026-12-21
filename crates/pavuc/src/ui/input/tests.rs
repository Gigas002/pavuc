use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers,
};

use super::{Input, Key, input, key};

fn press(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

/// Regression: in raw mode Ctrl+C arrives as a key, and pavuc ignored it.
#[test]
fn ctrl_c_is_an_interrupt_whatever_else_is_held() {
    assert_eq!(
        key(press(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(Key::Interrupt)
    );
    assert_eq!(
        key(press(
            KeyCode::Char('c'),
            KeyModifiers::CONTROL | KeyModifiers::ALT
        )),
        Some(Key::Interrupt)
    );
}

#[test]
fn ctrl_and_alt_chords_are_not_their_plain_key() {
    for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
        assert_eq!(key(press(KeyCode::Char('x'), modifiers)), Some(Key::Other));
    }
    assert_eq!(
        key(press(KeyCode::Char('x'), KeyModifiers::NONE)),
        Some(Key::Char('x'))
    );
    assert_eq!(
        key(press(KeyCode::BackTab, KeyModifiers::SHIFT)),
        Some(Key::BackTab)
    );
    assert_eq!(
        key(press(KeyCode::Char('X'), KeyModifiers::SHIFT)),
        Some(Key::Char('X'))
    );
}

#[test]
fn keys_the_mixer_has_no_use_for_still_count() {
    assert_eq!(
        key(press(KeyCode::F(1), KeyModifiers::NONE)),
        Some(Key::Other)
    );
}

#[test]
fn only_presses_count() {
    let release = KeyEvent {
        kind: KeyEventKind::Release,
        state: KeyEventState::NONE,
        ..press(KeyCode::Char('q'), KeyModifiers::NONE)
    };
    assert_eq!(key(release), None);
    assert_eq!(input(Event::Key(release)), None);
}

#[test]
fn resizes_and_other_events() {
    assert_eq!(input(Event::Resize(10, 10)), Some(Input::Resize));
    assert_eq!(input(Event::FocusGained), None);
    assert_eq!(
        input(Event::Key(press(KeyCode::Enter, KeyModifiers::NONE))),
        Some(Input::Key(Key::Enter))
    );
}
