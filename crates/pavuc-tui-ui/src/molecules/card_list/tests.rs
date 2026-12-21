use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::CardList;
use crate::molecules::card::{Body, Card};

fn list(count: usize, selected: usize) -> CardList {
    CardList {
        cards: (0..count)
            .map(|i| Card {
                title: format!("card {i}"),
                badges: vec![],
                subtitle: String::new(),
                body: Body::Note("-"),
            })
            .collect(),
        selected,
    }
}

fn shown(list: &CardList, height: u16) -> String {
    let mut buf = Buffer::empty(Rect::new(0, 0, 20, height));
    list.render(buf.area, &mut buf);
    buf.content().iter().map(|c| c.symbol()).collect()
}

#[test]
fn scrolls_so_the_selection_is_the_last_card_in_view() {
    assert_eq!(list(10, 1).offset(12), 0);
    assert_eq!(list(10, 5).offset(12), 3);
    assert_eq!(list(10, 5).offset(2), 5, "at least one card");
    let text = shown(&list(10, 5), 12);
    assert!(text.contains("card 3") && text.contains("card 5"), "{text}");
    assert!(
        !text.contains("card 2") && !text.contains("card 6"),
        "{text}"
    );
}

#[test]
fn only_whole_cards_count_but_one_always_shows() {
    let text = shown(&list(3, 0), 6);
    assert!(
        text.contains("card 0") && !text.contains("card 1"),
        "{text}"
    );
    let cut = shown(&list(3, 0), 3);
    assert!(
        cut.contains("card 0") && !cut.contains('-'),
        "no room for the note: {cut}"
    );
}
