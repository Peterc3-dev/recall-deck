pub mod linux_cachyos;
pub mod ml_fundamentals;
pub mod rust_essentials;
pub mod systems_programming;

use crate::card::Deck;

/// Returns all built-in decks.
pub fn all_decks() -> Vec<Deck> {
    vec![
        rust_essentials::deck(),
        systems_programming::deck(),
        ml_fundamentals::deck(),
        linux_cachyos::deck(),
    ]
}
