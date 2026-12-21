use super::{Content, build};
use crate::screens::mixer::MixerScreen;
use crate::testing::sample_screen;
use crate::ui::input::Key;

#[test]
fn tabs_are_numbered_and_the_current_one_is_kept() {
    let mut screen = sample_screen();
    screen.key(Key::Char('3'));
    let vm = build(&screen);
    assert_eq!(vm.tabs[0], " 1:Playback ");
    assert_eq!(vm.tabs[4], " 5:Configuration ");
    assert_eq!(vm.tab, 2);
}

#[test]
fn each_tab_lists_its_objects_with_the_selection() {
    let mut screen = sample_screen();
    screen.key(Key::Down);
    let Content::Cards(list) = build(&screen).content else {
        panic!("no cards");
    };
    assert_eq!(list.cards.len(), 2);
    assert_eq!(list.cards[1].title, "video");
    assert_eq!(list.selected, 1);
    for (key, first) in [
        ('2', "recorder"),
        ('4', "mic description"),
        ('5', "Sound card"),
    ] {
        screen.key(Key::Char(key));
        let Content::Cards(list) = build(&screen).content else {
            panic!("no cards in tab {key}");
        };
        assert_eq!(list.cards[0].title, first);
    }
}

#[test]
fn an_empty_tab_says_so_and_a_lost_server_says_it_waits() {
    let mut screen = MixerScreen::default();
    assert_eq!(
        build(&screen).content,
        Content::Message("No applications are playing audio.")
    );
    screen.key(Key::Char('5'));
    assert_eq!(
        build(&screen).content,
        Content::Message("No sound cards found.")
    );
    screen.set_disconnected();
    assert_eq!(
        build(&screen).content,
        Content::Message("Waiting for the audio server (PulseAudio or pipewire-pulse)...")
    );
}

#[test]
fn hints_follow_the_tab_and_the_picker() {
    let mut screen = sample_screen();
    assert!(build(&screen).hint.contains("x kill"));
    screen.key(Key::Char('3'));
    assert!(build(&screen).hint.contains("d default"));
    screen.key(Key::Enter);
    let vm = build(&screen);
    assert_eq!(vm.hint, "↑↓ select   Enter confirm   Esc cancel");
    assert_eq!(vm.picker.expect("picker").title, "Select port");
}
