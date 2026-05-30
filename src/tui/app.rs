use crate::card::Deck;
use crate::progress::ProgressData;

/// Which screen is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Study,
    Stats,
    Browse,
}

/// State within the study flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyPhase {
    /// Showing the front of the card.
    Front,
    /// Showing the back (answer revealed).
    Back,
}

/// Top-level application state.
pub struct App {
    pub screen: Screen,
    pub decks: Vec<Deck>,
    pub progress: ProgressData,
    pub running: bool,

    // Home screen
    pub selected_deck: usize,

    // Study screen
    pub study_deck_idx: usize,
    pub study_card_indices: Vec<usize>,
    pub study_pos: usize,
    pub study_phase: StudyPhase,
    pub study_session_correct: u32,
    pub study_session_total: u32,

    // Browse screen
    pub browse_deck_idx: usize,
    pub browse_card_idx: usize,
    pub browse_showing_back: bool,
    pub browse_search: String,
    pub browse_search_active: bool,

    // Stats
    pub stats_deck_idx: usize,
}

impl App {
    pub fn new(decks: Vec<Deck>, progress: ProgressData) -> Self {
        Self {
            screen: Screen::Home,
            decks,
            progress,
            running: true,
            selected_deck: 0,
            study_deck_idx: 0,
            study_card_indices: Vec::new(),
            study_pos: 0,
            study_phase: StudyPhase::Front,
            study_session_correct: 0,
            study_session_total: 0,
            browse_deck_idx: 0,
            browse_card_idx: 0,
            browse_showing_back: false,
            browse_search: String::new(),
            browse_search_active: false,
            stats_deck_idx: 0,
        }
    }

    /// Start studying a deck. Collects all due cards.
    pub fn start_study(&mut self, deck_idx: usize) {
        self.study_deck_idx = deck_idx;
        let deck = &self.decks[deck_idx];

        // Collect indices of due cards (new or due today)
        self.study_card_indices = deck
            .cards
            .iter()
            .enumerate()
            .filter(
                |(_, card)| match self.progress.get_card_readonly(&deck.id, &card.id) {
                    Some(p) => p.is_due(),
                    None => true,
                },
            )
            .map(|(i, _)| i)
            .collect();

        self.study_pos = 0;
        self.study_phase = StudyPhase::Front;
        self.study_session_correct = 0;
        self.study_session_total = 0;
        self.screen = Screen::Study;
    }

    /// Get the current study card, if any.
    pub fn current_study_card(&self) -> Option<&crate::card::Card> {
        if self.study_pos < self.study_card_indices.len() {
            let card_idx = self.study_card_indices[self.study_pos];
            Some(&self.decks[self.study_deck_idx].cards[card_idx])
        } else {
            None
        }
    }

    /// Rate the current card and advance.
    pub fn rate_card(&mut self, quality: u8) {
        if let Some(card) = self.current_study_card().cloned() {
            let deck_id = self.decks[self.study_deck_idx].id.clone();
            let progress = self.progress.get_card(&deck_id, &card.id);
            progress.review(quality);

            self.study_session_total += 1;
            if quality >= 3 {
                self.study_session_correct += 1;
            }

            self.study_pos += 1;
            self.study_phase = StudyPhase::Front;

            // Update streak
            self.progress.update_streak();
        }
    }

    /// Check if study session is complete.
    pub fn study_done(&self) -> bool {
        self.study_pos >= self.study_card_indices.len()
    }

    /// Get cards matching browse filter.
    pub fn browse_cards(&self) -> Vec<(usize, &crate::card::Card)> {
        let deck = &self.decks[self.browse_deck_idx];
        let search = self.browse_search.to_lowercase();
        deck.cards
            .iter()
            .enumerate()
            .filter(|(_, card)| {
                if search.is_empty() {
                    return true;
                }
                card.front.to_lowercase().contains(&search)
                    || card.back.to_lowercase().contains(&search)
                    || card.tags.iter().any(|t| t.to_lowercase().contains(&search))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Card;

    fn card(id: &str, front: &str, back: &str, tags: &[&str]) -> Card {
        Card {
            id: id.to_string(),
            front: front.to_string(),
            back: back.to_string(),
            code: None,
            tags: tags.iter().map(|t| t.to_string()).collect(),
        }
    }

    fn fixture_app() -> App {
        let deck = Deck {
            id: "rust".to_string(),
            name: "Rust".to_string(),
            description: "test deck".to_string(),
            cards: vec![
                card("a", "What is ownership?", "Memory model", &["memory"]),
                card("b", "What is a borrow?", "A reference", &["memory", "refs"]),
                card("c", "What is a trait?", "An interface", &["traits"]),
            ],
        };
        App::new(vec![deck], ProgressData::default())
    }

    #[test]
    fn browse_empty_search_returns_all_cards() {
        let app = fixture_app();
        assert_eq!(app.browse_cards().len(), 3);
    }

    #[test]
    fn browse_search_matches_front_back_and_tags() {
        let mut app = fixture_app();

        // Matches a tag shared by two cards.
        app.browse_search = "memory".to_string();
        assert_eq!(app.browse_cards().len(), 2);

        // Matches text on the back of a single card.
        app.browse_search = "interface".to_string();
        let hits = app.browse_cards();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].1.id, "c");
    }

    #[test]
    fn browse_search_is_case_insensitive() {
        let mut app = fixture_app();
        app.browse_search = "OWNERSHIP".to_string();
        assert_eq!(app.browse_cards().len(), 1);
    }

    #[test]
    fn browse_search_no_match_returns_empty() {
        let mut app = fixture_app();
        app.browse_search = "nonexistent-term".to_string();
        assert!(app.browse_cards().is_empty());
    }

    #[test]
    fn start_study_selects_all_due_cards_and_resets_session() {
        let mut app = fixture_app();
        app.start_study(0);
        // No prior progress => every card is new => all due.
        assert_eq!(app.study_card_indices.len(), 3);
        assert_eq!(app.study_pos, 0);
        assert_eq!(app.study_phase, StudyPhase::Front);
        assert_eq!(app.study_session_total, 0);
        assert_eq!(app.screen, Screen::Study);
        assert!(!app.study_done());
    }

    #[test]
    fn rate_card_advances_and_tracks_session_score() {
        let mut app = fixture_app();
        app.start_study(0);

        app.rate_card(5); // correct
        assert_eq!(app.study_pos, 1);
        assert_eq!(app.study_session_total, 1);
        assert_eq!(app.study_session_correct, 1);
        assert_eq!(app.study_phase, StudyPhase::Front);

        app.rate_card(1); // incorrect
        assert_eq!(app.study_pos, 2);
        assert_eq!(app.study_session_total, 2);
        assert_eq!(app.study_session_correct, 1);
    }

    #[test]
    fn study_done_after_all_cards_rated() {
        let mut app = fixture_app();
        app.start_study(0);
        for _ in 0..app.study_card_indices.len() {
            app.rate_card(4);
        }
        assert!(app.study_done());
        assert!(app.current_study_card().is_none());
    }
}
