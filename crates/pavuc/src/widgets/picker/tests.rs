use super::props;
use crate::screens::mixer::{Popup, PopupItem, PopupKind};

fn popup(kind: PopupKind) -> Popup {
    Popup {
        kind,
        title: "Port for \"speakers\":".into(),
        items: vec![PopupItem {
            label: "HDMI".into(),
            value: "hdmi".into(),
            available: false,
        }],
        selected: 0,
    }
}

#[test]
fn the_title_says_what_is_picked() {
    assert_eq!(
        props(&popup(PopupKind::MoveSinkInput(1))).title,
        "Route stream"
    );
    assert_eq!(
        props(&popup(PopupKind::MoveSourceOutput(1))).title,
        "Route stream"
    );
    assert_eq!(props(&popup(PopupKind::SinkPort(1))).title, "Select port");
    assert_eq!(props(&popup(PopupKind::SourcePort(1))).title, "Select port");
    assert_eq!(
        props(&popup(PopupKind::CardProfile(1))).title,
        "Select profile"
    );
}

#[test]
fn entries_keep_their_label_and_availability() {
    let picker = props(&popup(PopupKind::SinkPort(1)));
    assert_eq!(picker.caption, "Port for \"speakers\":");
    assert_eq!(picker.choices[0].label, "HDMI");
    assert!(!picker.choices[0].available);
    assert_eq!(picker.selected, 0);
}
