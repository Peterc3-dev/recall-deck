use serde::{Deserialize, Serialize};

/// A single flashcard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    /// Unique identifier within a deck.
    pub id: String,
    /// The question or concept shown on the front.
    pub front: String,
    /// The answer shown on the back.
    pub back: String,
    /// Optional code snippet displayed with the back.
    pub code: Option<String>,
    /// Tags for filtering.
    pub tags: Vec<String>,
}

/// A named collection of cards.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    /// Unique deck identifier (slug).
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Cards in this deck.
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn card_count(&self) -> usize {
        self.cards.len()
    }
}
