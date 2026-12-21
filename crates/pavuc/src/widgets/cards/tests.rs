use pavuc_core::volume;
use pavuc_tui_ui::atoms::badge::Badge;
use pavuc_tui_ui::atoms::level::State;
use pavuc_tui_ui::molecules::card::Body;

use super::{Direction, configuration, device, stream};
use crate::testing::sample_state;

fn level_state(body: &Body) -> State {
    match body {
        Body::Level(level) => level.state,
        Body::Note(note) => panic!("a note: {note}"),
    }
}

#[test]
fn a_stream_shows_where_it_plays_and_its_client() {
    let mut state = sample_state();
    let card = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(card.title, "music");
    assert_eq!(card.subtitle, "→ speakers description");
    assert!(card.badges.is_empty());

    state.sink_inputs[0].client = Some(7);
    state.clients.insert(7, "Firefox".into());
    let card = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(card.subtitle, "Firefox  → speakers description");
}

#[test]
fn a_client_named_like_the_stream_is_not_repeated() {
    let mut state = sample_state();
    state.sink_inputs[0].client = Some(7);
    state.clients.insert(7, "music".into());
    let card = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(card.subtitle, "→ speakers description");
}

#[test]
fn a_recording_points_back_and_a_lost_device_is_a_question_mark() {
    let mut state = sample_state();
    let card = stream(&state, &state.source_outputs[0], Direction::In);
    assert_eq!(card.subtitle, "← speakers.monitor description");
    state.source_outputs[0].device = 999;
    let card = stream(&state, &state.source_outputs[0], Direction::In);
    assert_eq!(card.subtitle, "← ?");
}

#[test]
fn a_streams_level_is_muted_before_locked() {
    let mut state = sample_state();
    let s = &mut state.sink_inputs[0];
    s.volume_writable = false;
    let locked = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(level_state(&locked.body), State::Locked);
    state.sink_inputs[0].mute = true;
    let muted = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(level_state(&muted.body), State::Muted);
    assert_eq!(muted.badges, vec![Badge::Muted]);
}

#[test]
fn a_stream_without_volume_says_so() {
    let mut state = sample_state();
    state.sink_inputs[0].has_volume = false;
    let card = stream(&state, &state.sink_inputs[0], Direction::Out);
    assert_eq!(card.body, Body::Note("No volume control"));
}

#[test]
fn a_device_shows_its_port_and_state_and_badges() {
    let state = sample_state();
    let card = device(&state.sinks[0], true);
    assert_eq!(card.subtitle, "Port: hdmi port   [Idle]");
    assert_eq!(card.badges, vec![Badge::Default]);
    match card.body {
        Body::Level(level) => {
            assert_eq!(level.percent, 50);
            assert_eq!(level.max, volume::UI_MAX_PERCENT);
        }
        Body::Note(note) => panic!("a note: {note}"),
    }
    let card = device(&state.sinks[1], false);
    assert_eq!(card.subtitle, "[Idle]");
}

#[test]
fn a_card_shows_its_profile_or_none() {
    let mut state = sample_state();
    assert_eq!(configuration(&state.cards[0]).subtitle, "Profile: Off");
    state.cards[0].active_profile = None;
    let card = configuration(&state.cards[0]);
    assert_eq!(card.subtitle, "Profile: (none)");
    assert_eq!(card.body, Body::Note("Press Enter to change"));
}
