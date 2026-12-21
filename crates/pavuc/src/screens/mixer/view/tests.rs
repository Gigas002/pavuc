use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::draw as draw_vm;
use crate::screens::mixer::MixerScreen;
use crate::screens::mixer::view_model::build;
use crate::testing::sample_screen;
use crate::ui::input::Key;

/// Renders `screen` into a `width` x `height` test terminal and returns the
/// screen as text, one line per row.
fn draw(screen: &MixerScreen, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
        .draw(|frame| draw_vm(frame, &build(screen)))
        .expect("draw");
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Regression: a terminal shorter than the header + one card (e.g. 10x3)
/// panicked with "index outside of buffer".
#[test]
fn renders_every_tab_and_popup_at_tiny_sizes() {
    for tab in ['1', '2', '3', '4', '5'] {
        let mut screen = sample_screen();
        screen.key(Key::Char(tab));
        for popup in [false, true] {
            if popup {
                screen.key(Key::Enter);
            }
            for width in [1, 2, 3, 5, 8, 13, 21, 40] {
                for height in 1..=12 {
                    draw(&screen, width, height);
                }
            }
        }
    }
}

#[test]
fn shows_tabs_streams_and_footer() {
    let screen = sample_screen();
    let shown = draw(&screen, 100, 20);
    assert!(shown.contains("1:Playback"));
    assert!(shown.contains("5:Configuration"));
    assert!(shown.contains("music"));
    assert!(shown.contains("→ speakers description"));
    assert!(shown.contains("50%"));
    assert!(shown.contains("q quit"));
}

#[test]
fn device_tab_marks_default_and_port() {
    let mut screen = sample_screen();
    screen.key(Key::Char('3'));
    let shown = draw(&screen, 100, 20);
    assert!(shown.contains("★ default"));
    assert!(shown.contains("Port: hdmi port"));
    assert!(shown.contains("[Idle]"));
}

#[test]
fn empty_tab_explains_itself() {
    let shown = draw(&MixerScreen::default(), 80, 12);
    assert!(shown.contains("No applications are playing audio."));
}

#[test]
fn popup_lists_choices() {
    let mut screen = sample_screen();
    screen.key(Key::Char('5'));
    screen.key(Key::Enter);
    let shown = draw(&screen, 100, 20);
    assert!(shown.contains("Select profile"));
    assert!(shown.contains("Analog Stereo"));
    assert!(shown.contains("➤ Off"));
}

#[test]
fn status_message_is_shown_in_footer() {
    let mut screen = sample_screen();
    screen.status = "hello status".to_string();
    assert!(draw(&screen, 100, 20).contains("hello status"));
}

#[test]
fn selected_item_stays_visible_when_scrolling() {
    let mut screen = sample_screen();
    screen.key(Key::Down);
    // Room for the header, one card and the footer only.
    let shown = draw(&screen, 80, 8);
    assert!(shown.contains("video"));
    assert!(!shown.contains("music"));
}

/// Stream and device names come from other programs (a browser sets the
/// media name from the page title). Terminal control characters in them
/// must never reach the terminal.
#[test]
fn control_characters_in_names_are_not_rendered() {
    let mut screen = sample_screen();
    let mut state = screen.state.clone();
    let evil = "evil\u{1b}]0;PWNED\u{7}\u{1b}[2J\r\nname\u{9b}31m";
    state.sink_inputs[0].name = evil.to_string();
    state.sinks[0].description = evil.to_string();
    screen.update_state(state);
    for tab in ['1', '3'] {
        screen.key(Key::Char(tab));
        screen.key(Key::Enter);
        let shown = draw(&screen, 120, 20);
        assert!(shown.contains("evil"));
        assert!(
            !shown.chars().any(|c| c.is_control() && c != '\n'),
            "control character rendered: {shown:?}"
        );
        screen.key(Key::Esc);
    }
}

#[test]
fn disconnected_screen_says_it_is_waiting() {
    let mut screen = sample_screen();
    screen.set_disconnected();
    let shown = draw(&screen, 100, 12);
    assert!(shown.contains("Waiting for the audio server"));
    assert!(shown.contains("reconnecting"));
}

/// Regression: a stream without volume control showed "Press Enter to
/// change", the Configuration tab's hint, where its gauge would be.
#[test]
fn stream_without_volume_says_so() {
    let mut screen = sample_screen();
    let mut state = screen.state.clone();
    state.sink_inputs[0].has_volume = false;
    screen.update_state(state);
    let shown = draw(&screen, 100, 20);
    assert!(shown.contains("No volume control"));
    assert!(!shown.contains("Press Enter to change"));

    screen.key(Key::Char('5'));
    assert!(draw(&screen, 100, 20).contains("Press Enter to change"));
}

#[test]
fn popup_with_u16_max_entries_renders() {
    let mut screen = sample_screen();
    screen.key(Key::Char('5'));
    let mut state = screen.state.clone();
    let profile = state.cards[0].profiles[0].clone();
    state.cards[0].profiles = vec![profile; 65_534];
    screen.update_state(state);
    screen.key(Key::Enter);
    assert!(draw(&screen, 60, 20).contains("Select profile"));
}
