//! pavuc's terminal design system, on `ratatui`: the look and the reusable pieces, taking
//! plain values (text, a percentage, a few flags). It knows nothing of audio.
//!
//! Three levels, each built from those below: [`tokens`] (the theme), [`atoms`] (a volume
//! level, a badge, a note, a message, the hints line), [`molecules`] (a card, a scrolling
//! list of cards, the tab bar, the picker popup).

pub mod atoms;
pub mod molecules;
pub mod tokens;
