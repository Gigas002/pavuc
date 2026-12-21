use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::{Choice, Picker, centered_rect};

fn picker(count: usize) -> Picker {
    Picker {
        title: "Select port",
        caption: "Port for \"speakers\":".into(),
        choices: (0..count)
            .map(|i| Choice {
                label: format!("port {i}"),
                available: i != 1,
            })
            .collect(),
        selected: 0,
    }
}

#[test]
fn centred_rect_is_in_the_middle() {
    let area = centered_rect(Rect::new(0, 0, 100, 20), 60, 4);
    assert_eq!(area, Rect::new(20, 8, 60, 4));
}

#[test]
fn as_tall_as_its_entries_within_the_screen() {
    let screen = Rect::new(0, 0, 100, 30);
    assert_eq!(picker(2).area(screen).height, 4);
    assert_eq!(picker(50).area(screen).height, 26);
    assert_eq!(picker(0).area(screen).height, 3);
}

#[test]
fn marks_the_highlight_and_greys_what_cant_be_chosen() {
    let screen = Rect::new(0, 0, 60, 12);
    let mut buf = Buffer::empty(screen);
    picker(3).render(screen, &mut buf);
    let lines: Vec<String> = (0..12)
        .map(|y| (0..60).map(|x| buf[(x, y)].symbol()).collect())
        .collect();
    let first = lines
        .iter()
        .position(|l| l.contains("➤ port 0"))
        .expect("highlight");
    assert!(lines[first - 1].contains("Select port"), "{lines:?}");
    let x = lines[first + 1].find("port 1").unwrap() as u16;
    assert!(buf[(x, first as u16 + 1)].modifier.contains(Modifier::DIM));
}
