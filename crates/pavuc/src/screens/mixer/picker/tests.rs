use pavuc_core::Command;

use super::{Popup, PopupItem, PopupKind};

fn popup(kind: PopupKind, values: &[&str], selected: usize) -> Popup {
    Popup {
        kind,
        title: String::new(),
        items: values
            .iter()
            .map(|v| PopupItem {
                label: v.to_string(),
                value: v.to_string(),
                available: true,
            })
            .collect(),
        selected,
    }
}

#[test]
fn moving_a_stream_sends_the_chosen_devices_index() {
    let p = popup(PopupKind::MoveSinkInput(100), &["1", "2"], 1);
    assert_eq!(
        p.confirm(),
        Some(Command::MoveSinkInput {
            index: 100,
            sink: 2
        })
    );
    let p = popup(PopupKind::MoveSourceOutput(200), &["10"], 0);
    assert_eq!(
        p.confirm(),
        Some(Command::MoveSourceOutput {
            index: 200,
            source: 10
        })
    );
}

#[test]
fn ports_and_profiles_send_their_name() {
    let p = popup(PopupKind::SinkPort(1), &["analog", "hdmi"], 1);
    assert_eq!(
        p.confirm(),
        Some(Command::SetSinkPort {
            index: 1,
            port: "hdmi".into()
        })
    );
    let p = popup(PopupKind::CardProfile(5), &["off"], 0);
    assert_eq!(
        p.confirm(),
        Some(Command::SetCardProfile {
            card: 5,
            profile: "off".into()
        })
    );
}

#[test]
fn nothing_for_a_bad_index_or_a_missing_entry() {
    assert_eq!(
        popup(PopupKind::MoveSinkInput(1), &["x"], 0).confirm(),
        None
    );
    assert_eq!(popup(PopupKind::SourcePort(1), &[], 0).confirm(), None);
}
