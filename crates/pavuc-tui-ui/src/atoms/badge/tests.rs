use super::Badge;
use crate::tokens::theme;

#[test]
fn each_badge_has_its_text_and_color() {
    assert_eq!(Badge::Default.span().content, "★ default ");
    assert_eq!(Badge::Default.span().style.fg, Some(theme::badge::DEFAULT));
    assert_eq!(Badge::Muted.span().content, "🔇 muted ");
    assert_eq!(Badge::Muted.span().style.fg, Some(theme::badge::MUTED));
}
