//! What the mixer shows, built from its state without drawing: the tab bar, the current
//! tab's cards or the message in their place, the hints line, and the picker.

use pavuc_tui_ui::molecules::card_list::CardList;
use pavuc_tui_ui::molecules::picker::Picker;

use super::{MixerScreen, Tab};
use crate::widgets::cards::{self, Direction};
use crate::widgets::picker;

#[cfg(test)]
mod tests;

/// The tab bar's title.
pub const TITLE: &str = "pavuc — PulseAudio/PipeWire volume control";

/// Between the tab bar and the hints line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// The current tab's cards.
    Cards(CardList),
    /// A message instead: the tab is empty, or the server is gone.
    Message(&'static str),
}

/// The whole screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixerVm {
    /// Each tab's title, as shown, and the current one.
    pub tabs: Vec<String>,
    /// The current tab.
    pub tab: usize,
    /// The middle.
    pub content: Content,
    /// What just happened; empty for nothing.
    pub status: String,
    /// What the keys do here.
    pub hint: &'static str,
    /// The open picker.
    pub picker: Option<Picker>,
}

/// What `screen` shows.
pub fn build(screen: &MixerScreen) -> MixerVm {
    MixerVm {
        tabs: Tab::ALL
            .iter()
            .enumerate()
            .map(|(i, tab)| format!(" {}:{} ", i + 1, tab.title()))
            .collect(),
        tab: screen.tab,
        content: content(screen),
        status: screen.status.clone(),
        hint: hint(screen),
        picker: screen.popup.as_ref().map(picker::props),
    }
}

fn content(screen: &MixerScreen) -> Content {
    let tab = screen.current_tab();
    if screen.item_count(tab) == 0 {
        return Content::Message(if screen.disconnected {
            "Waiting for the audio server (PulseAudio or pipewire-pulse)..."
        } else {
            empty_message(tab)
        });
    }
    let state = &screen.state;
    let cards = match tab {
        Tab::Playback => state
            .sink_inputs
            .iter()
            .map(|s| cards::stream(state, s, Direction::Out))
            .collect(),
        Tab::Recording => state
            .source_outputs
            .iter()
            .map(|s| cards::stream(state, s, Direction::In))
            .collect(),
        Tab::Output => state
            .sinks
            .iter()
            .map(|d| cards::device(d, state.is_default_sink(d)))
            .collect(),
        Tab::Input => state
            .sources
            .iter()
            .map(|d| cards::device(d, state.is_default_source(d)))
            .collect(),
        Tab::Configuration => state.cards.iter().map(cards::configuration).collect(),
    };
    Content::Cards(CardList {
        cards,
        selected: screen.selection(),
    })
}

fn hint(screen: &MixerScreen) -> &'static str {
    if screen.popup.is_some() {
        return "↑↓ select   Enter confirm   Esc cancel";
    }
    match screen.current_tab() {
        Tab::Playback | Tab::Recording => {
            "Tab switch   ↑↓ select   ←→ vol   m mute   Enter move   x kill   q quit"
        }
        Tab::Output | Tab::Input => {
            "Tab switch   ↑↓ select   ←→ vol   m mute   d default   Enter port   q quit"
        }
        Tab::Configuration => "Tab switch   ↑↓ select   Enter profile   q quit",
    }
}

fn empty_message(tab: Tab) -> &'static str {
    match tab {
        Tab::Playback => "No applications are playing audio.",
        Tab::Recording => "No applications are recording audio.",
        Tab::Output => "No output devices found.",
        Tab::Input => "No input devices found.",
        Tab::Configuration => "No sound cards found.",
    }
}
