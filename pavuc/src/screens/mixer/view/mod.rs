//! Draws the mixer's view model: the tab bar on three lines, the hints on the last, the
//! cards between, and the picker over everything.

use pavuc_tui_ui::atoms::hints::Hints;
use pavuc_tui_ui::atoms::message::Message;
use pavuc_tui_ui::molecules::tab_bar::TabBar;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Widget;

use super::view_model::{Content, MixerVm, TITLE};

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(frame: &mut Frame, vm: &MixerVm) {
    let area = frame.area();
    let [tabs, content, hints] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(area);
    let buf = frame.buffer_mut();

    TabBar {
        title: TITLE,
        tabs: vm.tabs.clone(),
        selected: vm.tab,
    }
    .render(tabs, buf);
    match &vm.content {
        Content::Cards(list) => list.render(content, buf),
        Content::Message(text) => Message(text).render(content, buf),
    }
    Hints {
        status: &vm.status,
        hint: vm.hint,
    }
    .render(hints, buf);
    if let Some(picker) = &vm.picker {
        picker.render(area, buf);
    }
}
