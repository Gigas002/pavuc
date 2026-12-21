use pavuc_core::{Command, PulseState, volume};

use super::{MixerScreen, PopupKind, Tab};
use crate::testing::{sample_screen, sample_state, stream};
use crate::ui::input::Key;

/// Ctrl-C quits from anywhere, a popup included.
#[test]
fn an_interrupt_quits_even_from_a_popup() {
    let mut screen = sample_screen();
    screen.key(Key::Enter);
    assert!(screen.popup.is_some());
    assert_eq!(screen.key(Key::Interrupt), None);
    assert!(screen.should_quit);
}

/// Every press clears the status line, one with no use included, as before the input
/// port: a key in the loop always cleared it.
#[test]
fn any_key_clears_the_status_and_one_with_no_use_does_nothing_else() {
    let mut screen = sample_screen();
    screen.status = "old".into();
    assert_eq!(screen.key(Key::Other), None);
    assert!(screen.status.is_empty());
    assert!(!screen.should_quit);
    assert_eq!(screen.current_tab(), Tab::Playback);
}

#[test]
fn tab_titles_match_pavucontrol() {
    assert_eq!(Tab::Playback.title(), "Playback");
    assert_eq!(Tab::Output.title(), "Output Devices");
    assert_eq!(Tab::ALL.len(), 5);
}

#[test]
fn empty_state_has_zero_items() {
    let screen = MixerScreen::default();
    assert_eq!(screen.item_count(Tab::Playback), 0);
    assert_eq!(screen.current_tab(), Tab::Playback);
}

#[test]
fn empty_tabs_send_no_commands() {
    let mut screen = MixerScreen::default();
    for tab in ['1', '2', '3', '4', '5'] {
        screen.key(Key::Char(tab));
        for key in [
            Key::Right,
            Key::Left,
            Key::Char('m'),
            Key::Char('d'),
            Key::Char('x'),
            Key::Enter,
            Key::Down,
        ] {
            assert_eq!(screen.key(key), None);
        }
        assert!(screen.popup.is_none());
    }
}

#[test]
fn number_keys_and_tab_switch_tabs() {
    let mut screen = sample_screen();
    screen.key(Key::Char('3'));
    assert_eq!(screen.current_tab(), Tab::Output);
    screen.key(Key::Tab);
    assert_eq!(screen.current_tab(), Tab::Input);
    screen.key(Key::Char('5'));
    screen.key(Key::Tab);
    assert_eq!(screen.current_tab(), Tab::Playback);
    screen.key(Key::BackTab);
    assert_eq!(screen.current_tab(), Tab::Configuration);
}

#[test]
fn selection_wraps_around() {
    let mut screen = sample_screen();
    screen.key(Key::Up);
    assert_eq!(screen.selection(), 1);
    screen.key(Key::Char('j'));
    assert_eq!(screen.selection(), 0);
}

#[test]
fn selection_is_kept_per_tab() {
    let mut screen = sample_screen();
    screen.key(Key::Down);
    screen.key(Key::Char('3'));
    assert_eq!(screen.selection(), 0);
    screen.key(Key::Char('1'));
    assert_eq!(screen.selection(), 1);
}

#[test]
fn update_state_clamps_selection_to_shorter_lists() {
    let mut screen = sample_screen();
    screen.key(Key::Down);
    let mut state = sample_state();
    state.sink_inputs.truncate(1);
    screen.update_state(state);
    assert_eq!(screen.selection(), 0);
    screen.update_state(PulseState::default());
    assert_eq!(screen.selection(), 0);
}

#[test]
fn volume_keys_step_coarse_and_fine() {
    let mut screen = sample_screen();
    let Some(Command::SetSinkInputVolume { index, volume }) = screen.key(Key::Right) else {
        panic!("expected a volume command");
    };
    assert_eq!(index, 100);
    assert_eq!(volume, vec![volume::percent_to_raw(55); 2]);

    let Some(Command::SetSinkInputVolume { volume, .. }) = screen.key(Key::Char(',')) else {
        panic!("expected a volume command");
    };
    assert_eq!(volume, vec![volume::percent_to_raw(49); 2]);
}

#[test]
fn volume_keys_target_the_current_tab() {
    let mut screen = sample_screen();
    screen.key(Key::Char('2'));
    assert!(matches!(
        screen.key(Key::Left),
        Some(Command::SetSourceOutputVolume { index: 200, .. })
    ));
    screen.key(Key::Char('3'));
    assert!(matches!(
        screen.key(Key::Char('l')),
        Some(Command::SetSinkVolume { index: 1, .. })
    ));
    screen.key(Key::Char('4'));
    assert!(matches!(
        screen.key(Key::Char('h')),
        Some(Command::SetSourceVolume { index: 10, .. })
    ));
    screen.key(Key::Char('5'));
    assert_eq!(screen.key(Key::Right), None);
}

#[test]
fn locked_stream_volume_is_refused_with_a_status() {
    let mut state = sample_state();
    state.sink_inputs[0].volume_writable = false;
    let mut screen = MixerScreen::default();
    screen.update_state(state);
    assert_eq!(screen.key(Key::Right), None);
    assert!(!screen.status.is_empty());
}

#[test]
fn mute_toggles_the_selected_object() {
    let mut screen = sample_screen();
    assert_eq!(
        screen.key(Key::Char('m')),
        Some(Command::SetSinkInputMute {
            index: 100,
            mute: true
        })
    );
    screen.key(Key::Char('4'));
    assert_eq!(
        screen.key(Key::Char('m')),
        Some(Command::SetSourceMute {
            index: 10,
            mute: true
        })
    );
}

#[test]
fn set_default_only_on_device_tabs() {
    let mut screen = sample_screen();
    assert_eq!(screen.key(Key::Char('d')), None);
    assert!(!screen.status.is_empty());
    screen.key(Key::Char('3'));
    screen.key(Key::Down);
    assert_eq!(
        screen.key(Key::Char('d')),
        Some(Command::SetDefaultSink("headset".to_string()))
    );
}

#[test]
fn kill_only_on_stream_tabs() {
    let mut screen = sample_screen();
    assert_eq!(
        screen.key(Key::Char('x')),
        Some(Command::KillSinkInput(100))
    );
    screen.key(Key::Char('2'));
    assert_eq!(
        screen.key(Key::Char('x')),
        Some(Command::KillSourceOutput(200))
    );
    screen.key(Key::Char('3'));
    assert_eq!(screen.key(Key::Char('x')), None);
}

#[test]
fn route_popup_preselects_current_sink_and_moves_stream() {
    let mut screen = sample_screen();
    screen.key(Key::Down);
    screen.key(Key::Enter);
    let popup = screen.popup.as_ref().expect("popup");
    assert!(matches!(popup.kind, PopupKind::MoveSinkInput(101)));
    assert_eq!(popup.selected, 1);
    screen.key(Key::Up);
    assert_eq!(
        screen.key(Key::Enter),
        Some(Command::MoveSinkInput {
            index: 101,
            sink: 1
        })
    );
    assert!(screen.popup.is_none());
}

#[test]
fn port_popup_preselects_active_port() {
    let mut screen = sample_screen();
    screen.key(Key::Char('3'));
    screen.key(Key::Enter);
    let popup = screen.popup.as_ref().expect("popup");
    assert_eq!(popup.selected, 1);
    assert!(!popup.items[1].available);
    screen.key(Key::Down);
    assert_eq!(
        screen.key(Key::Enter),
        Some(Command::SetSinkPort {
            index: 1,
            port: "analog".to_string()
        })
    );
}

#[test]
fn profile_popup_sets_card_profile() {
    let mut screen = sample_screen();
    screen.key(Key::Char('5'));
    screen.key(Key::Enter);
    assert_eq!(screen.popup.as_ref().expect("popup").selected, 1);
    screen.key(Key::Char('k'));
    assert_eq!(
        screen.key(Key::Enter),
        Some(Command::SetCardProfile {
            card: 5,
            profile: "stereo".to_string()
        })
    );
}

#[test]
fn popup_without_choices_is_not_opened() {
    let mut screen = sample_screen();
    screen.key(Key::Char('4'));
    screen.key(Key::Enter);
    assert!(screen.popup.is_none());
    assert!(!screen.status.is_empty());
}

#[test]
fn escape_closes_popup_before_quitting() {
    let mut screen = sample_screen();
    screen.key(Key::Enter);
    assert!(screen.popup.is_some());
    assert_eq!(screen.key(Key::Esc), None);
    assert!(screen.popup.is_none());
    assert!(!screen.should_quit);
    screen.key(Key::Char('q'));
    assert!(screen.should_quit);
}

#[test]
fn popup_swallows_other_keys() {
    let mut screen = sample_screen();
    screen.key(Key::Enter);
    assert_eq!(screen.key(Key::Char('x')), None);
    assert_eq!(screen.key(Key::Char('3')), None);
    assert_eq!(screen.current_tab(), Tab::Playback);
    assert!(screen.popup.is_some());
}

/// Regression: a step used to set every channel to the average, so an
/// unbalanced 100% / 50% stream became 80% / 80% on "+5%".
#[test]
fn volume_step_keeps_channel_balance() {
    let mut state = sample_state();
    state.sink_inputs[0].volume = vec![volume::NORMAL, volume::NORMAL / 2];
    let mut screen = MixerScreen::default();
    screen.update_state(state);
    let Some(Command::SetSinkInputVolume { volume, .. }) = screen.key(Key::Right) else {
        panic!("expected a volume command");
    };
    assert_eq!(
        volume,
        vec![volume::percent_to_raw(105), volume::percent_to_raw(105) / 2]
    );
}

/// Regression: with streams A, B, C and B selected, A going away moved the
/// highlight onto C, so the next `m` or `x` hit the wrong application.
#[test]
fn selection_follows_its_object_when_lists_shift() {
    let mut state = sample_state();
    state
        .sink_inputs
        .push(stream(102, "game", 1, vec![volume::NORMAL]));
    let mut screen = MixerScreen::default();
    screen.update_state(state.clone());
    screen.key(Key::Down);
    assert_eq!(
        screen.key(Key::Char('x')),
        Some(Command::KillSinkInput(101))
    );

    state.sink_inputs.remove(0);
    screen.update_state(state);
    assert_eq!(screen.selection(), 0);
    assert_eq!(
        screen.key(Key::Char('x')),
        Some(Command::KillSinkInput(101))
    );
}

#[test]
fn selection_moves_to_the_next_object_when_its_own_goes_away() {
    let mut state = sample_state();
    state
        .sink_inputs
        .push(stream(102, "game", 1, vec![volume::NORMAL]));
    let mut screen = MixerScreen::default();
    screen.update_state(state.clone());
    screen.key(Key::Down);
    state.sink_inputs.remove(1);
    screen.update_state(state);
    assert_eq!(
        screen.key(Key::Char('x')),
        Some(Command::KillSinkInput(102))
    );
}

/// Regression: the Recording route popup hid monitor sources and always
/// highlighted the first entry, so Enter on a stream recording a monitor
/// moved it to the microphone.
#[test]
fn recording_popup_offers_monitors_and_preselects_current_source() {
    let mut screen = sample_screen();
    screen.key(Key::Char('2'));
    screen.key(Key::Enter);
    let popup = screen.popup.as_ref().expect("popup");
    assert_eq!(popup.items.len(), 2);
    assert_eq!(popup.items[popup.selected].value, "11");
    assert_eq!(
        screen.key(Key::Enter),
        Some(Command::MoveSourceOutput {
            index: 200,
            source: 11
        })
    );
}

#[test]
fn refused_commands_show_in_the_status_line() {
    let mut screen = sample_screen();
    screen.report_failures(Vec::new());
    assert!(screen.status.is_empty());
    screen.report_failures(vec![
        "could not change mute".to_string(),
        "could not change the profile: No such entity".to_string(),
    ]);
    assert_eq!(
        screen.status,
        "Could not change the profile: No such entity"
    );
}

#[test]
fn losing_the_server_clears_state_and_popup() {
    let mut screen = sample_screen();
    screen.key(Key::Enter);
    screen.set_disconnected();
    assert!(screen.disconnected);
    assert!(screen.popup.is_none());
    assert_eq!(screen.item_count(Tab::Playback), 0);
    assert!(screen.status.contains("reconnecting"));
    assert_eq!(screen.key(Key::Char('m')), None);

    screen.set_connected();
    assert!(!screen.disconnected);
    assert!(screen.status.contains("Reconnected"));
}

#[test]
fn stream_without_volume_refuses_volume_keys() {
    let mut state = sample_state();
    state.source_outputs[0].has_volume = false;
    let mut screen = MixerScreen::default();
    screen.update_state(state);
    screen.key(Key::Char('2'));
    assert_eq!(screen.key(Key::Right), None);
    assert!(screen.status.contains("no volume control"));
}

#[test]
fn keys_that_do_not_apply_explain_why() {
    let mut screen = sample_screen();
    screen.key(Key::Char('3'));
    assert_eq!(screen.key(Key::Char('x')), None);
    assert!(screen.status.contains("only applies to streams"));
    screen.key(Key::Char('5'));
    assert_eq!(screen.key(Key::Char('m')), None);
    assert!(screen.status.contains("no volume"));
}

#[test]
fn kill_names_the_stream() {
    let mut screen = sample_screen();
    screen.key(Key::Char('x'));
    assert_eq!(screen.status, "Terminated music");
}

/// Regression: a popup outlived its stream, and Enter then sent a move for
/// an object that no longer existed.
#[test]
fn popup_closes_when_its_target_goes_away() {
    let mut screen = sample_screen();
    screen.key(Key::Enter);
    let mut state = sample_state();
    screen.update_state(state.clone());
    assert!(
        screen.popup.is_some(),
        "an unrelated update closed the popup"
    );

    state.sink_inputs.remove(0);
    screen.update_state(state);
    assert!(screen.popup.is_none());
    assert!(screen.status.contains("went away"));
    assert_eq!(screen.key(Key::Enter), None);
}
