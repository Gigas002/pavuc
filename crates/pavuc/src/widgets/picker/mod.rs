//! The open picker as the design system's popup: its title says what is picked.

use pavuc_tui_ui::molecules::picker::{Choice, Picker};

use crate::screens::mixer::{Popup, PopupKind};

#[cfg(test)]
mod tests;

/// What `popup` shows.
pub fn props(popup: &Popup) -> Picker {
    let title = match popup.kind {
        PopupKind::MoveSinkInput(_) | PopupKind::MoveSourceOutput(_) => "Route stream",
        PopupKind::SinkPort(_) | PopupKind::SourcePort(_) => "Select port",
        PopupKind::CardProfile(_) => "Select profile",
    };
    Picker {
        title,
        caption: popup.title.clone(),
        choices: popup
            .items
            .iter()
            .map(|item| Choice {
                label: item.label.clone(),
                available: item.available,
            })
            .collect(),
        selected: popup.selected,
    }
}
