//! Keys: the terminal's events into the few inputs the mixer reads, and [`Events`], the
//! port they come through.
//!
//! Only presses count: some terminals also report releases and repeats. A press the mixer
//! has no use for still counts, as [`Key::Other`]: every press clears the status line.

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

#[cfg(test)]
mod tests;

/// A key the mixer reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A printable character, Shift included.
    Char(char),
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// Tab.
    Tab,
    /// Shift-Tab.
    BackTab,
    /// An arrow key.
    Up,
    /// An arrow key.
    Down,
    /// An arrow key.
    Left,
    /// An arrow key.
    Right,
    /// Ctrl-C: stop now, even from a popup.
    Interrupt,
    /// Any other press: a function key, or a Ctrl or Alt chord, which must not act as its
    /// plain key (Ctrl-X must not end a stream).
    Other,
}

/// What happened at the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// A key was pressed.
    Key(Key),
    /// The terminal changed size.
    Resize,
}

/// The key a terminal key event means; none unless it is a press.
pub fn key(e: KeyEvent) -> Option<Key> {
    if e.kind != KeyEventKind::Press {
        return None;
    }
    if e.modifiers.contains(KeyModifiers::CONTROL) && e.code == KeyCode::Char('c') {
        return Some(Key::Interrupt);
    }
    if e.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    {
        return Some(Key::Other);
    }
    Some(match e.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        _ => Key::Other,
    })
}

/// The input a terminal event means, if any.
pub fn input(e: Event) -> Option<Input> {
    match e {
        Event::Key(e) => key(e).map(Input::Key),
        Event::Resize(..) => Some(Input::Resize),
        _ => None,
    }
}

/// Where input comes from.
pub trait Events {
    /// The next input, waiting at most `timeout`; none if none came.
    ///
    /// # Errors
    ///
    /// The terminal's.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>>;
}

/// The real terminal's input.
#[derive(Debug)]
pub struct Terminal;

impl Events for Terminal {
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        Ok(input(event::read()?))
    }
}
