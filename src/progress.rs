use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::sm2::CardProgress;

/// All user progress data, persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProgressData {
    /// Map from "deck_id::card_id" to card progress.
    pub cards: HashMap<String, CardProgress>,
    /// Total study sessions completed.
    pub total_sessions: u64,
    /// Current streak (consecutive days with at least one review).
    pub streak: u32,
    /// Date of last review as YYYY-MM-DD string (for streak tracking).
    pub last_review_date: Option<String>,
}

impl ProgressData {
    /// Returns the key used to look up a card's progress.
    pub fn card_key(deck_id: &str, card_id: &str) -> String {
        format!("{}::{}", deck_id, card_id)
    }

    /// Get or create progress for a card.
    pub fn get_card(&mut self, deck_id: &str, card_id: &str) -> &mut CardProgress {
        let key = Self::card_key(deck_id, card_id);
        self.cards.entry(key).or_default()
    }

    /// Get progress for a card (read-only).
    pub fn get_card_readonly(&self, deck_id: &str, card_id: &str) -> Option<&CardProgress> {
        let key = Self::card_key(deck_id, card_id);
        self.cards.get(&key)
    }

    /// Count cards due in a deck.
    pub fn due_count(&self, deck_id: &str, card_ids: &[&str]) -> usize {
        card_ids
            .iter()
            .filter(|card_id| {
                match self.get_card_readonly(deck_id, card_id) {
                    Some(p) => p.is_due(),
                    None => true, // new cards are always due
                }
            })
            .count()
    }

    /// Count cards that have been reviewed at least once.
    pub fn learned_count(&self, deck_id: &str, card_ids: &[&str]) -> usize {
        card_ids
            .iter()
            .filter(|card_id| {
                self.get_card_readonly(deck_id, card_id)
                    .map(|p| p.total_reviews > 0)
                    .unwrap_or(false)
            })
            .count()
    }

    /// Average accuracy across all reviewed cards.
    pub fn overall_accuracy(&self) -> f64 {
        let reviewed: Vec<_> = self
            .cards
            .values()
            .filter(|p| p.total_reviews > 0)
            .collect();
        if reviewed.is_empty() {
            return 0.0;
        }
        let total_correct: u32 = reviewed.iter().map(|p| p.correct_reviews).sum();
        let total_reviews: u32 = reviewed.iter().map(|p| p.total_reviews).sum();
        if total_reviews == 0 {
            return 0.0;
        }
        (total_correct as f64 / total_reviews as f64) * 100.0
    }

    /// Update streak based on today's date.
    pub fn update_streak(&mut self) {
        let today = chrono::Utc::now().date_naive().to_string();
        let yesterday = (chrono::Utc::now().date_naive() - chrono::Duration::days(1)).to_string();

        match &self.last_review_date {
            Some(last) if last == &today => {
                // Already reviewed today, no change
            }
            Some(last) if last == &yesterday => {
                // Consecutive day
                self.streak += 1;
                self.last_review_date = Some(today);
            }
            _ => {
                // First review or streak broken
                self.streak = 1;
                self.last_review_date = Some(today);
            }
        }
    }
}

/// Get the path to the progress file.
fn progress_path() -> PathBuf {
    let dir = dirs::home_dir()
        .expect("no home directory")
        .join(".recall-deck");
    fs::create_dir_all(&dir).expect("failed to create ~/.recall-deck");
    dir.join("progress.json")
}

/// Load progress from disk.
pub fn load() -> ProgressData {
    let path = progress_path();
    if path.exists() {
        let data = fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        ProgressData::default()
    }
}

/// Save progress to disk atomically (write to tempfile, then rename).
pub fn save(data: &ProgressData) {
    let path = progress_path();
    let json = serde_json::to_string_pretty(data).expect("failed to serialize progress");

    // Write to a sibling tempfile in the same directory, then atomically rename.
    // fs::rename is atomic on Linux when src and dst are on the same filesystem.
    let dir = path.parent().expect("progress path has no parent dir");
    let tmp_path = dir.join(".progress.json.tmp");
    fs::write(&tmp_path, &json).expect("failed to write temp progress file");
    fs::rename(&tmp_path, &path).expect("failed to atomically rename progress file");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_key_joins_deck_and_card() {
        assert_eq!(
            ProgressData::card_key("rust", "ownership"),
            "rust::ownership"
        );
    }

    #[test]
    fn new_cards_count_as_due() {
        let data = ProgressData::default();
        // Nothing reviewed yet, so all card ids are treated as due.
        let due = data.due_count("rust", &["a", "b", "c"]);
        assert_eq!(due, 3);
    }

    #[test]
    fn reviewed_card_with_future_interval_is_not_due() {
        let mut data = ProgressData::default();
        // A correct review schedules the card 1 day out, so it is no longer due.
        data.get_card("rust", "a").review(4);
        let due = data.due_count("rust", &["a", "b"]);
        assert_eq!(due, 1); // only "b" (never reviewed) remains due
    }

    #[test]
    fn learned_count_only_counts_reviewed_cards() {
        let mut data = ProgressData::default();
        data.get_card("rust", "a").review(4);
        assert_eq!(data.learned_count("rust", &["a", "b", "c"]), 1);
        assert_eq!(data.learned_count("rust", &[]), 0);
    }

    #[test]
    fn overall_accuracy_is_zero_with_no_reviews() {
        let data = ProgressData::default();
        assert_eq!(data.overall_accuracy(), 0.0);
    }

    #[test]
    fn overall_accuracy_aggregates_across_cards() {
        let mut data = ProgressData::default();
        // One card answered correctly, one card failed: 1/2 correct = 50%.
        data.get_card("rust", "a").review(5); // quality >= 3 -> correct
        data.get_card("rust", "b").review(1); // quality < 3 -> incorrect
        assert!((data.overall_accuracy() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn first_streak_update_sets_streak_to_one() {
        let mut data = ProgressData::default();
        assert_eq!(data.streak, 0);
        data.update_streak();
        assert_eq!(data.streak, 1);
        assert!(data.last_review_date.is_some());
    }

    #[test]
    fn same_day_streak_update_is_idempotent() {
        let mut data = ProgressData::default();
        data.update_streak();
        let after_first = data.streak;
        data.update_streak(); // same day again
        assert_eq!(data.streak, after_first);
    }

    #[test]
    fn broken_streak_resets_to_one() {
        let mut data = ProgressData {
            streak: 9,
            // last review was long ago (neither today nor yesterday)
            last_review_date: Some("2000-01-01".to_string()),
            ..Default::default()
        };
        data.update_streak();
        assert_eq!(data.streak, 1);
    }

    #[test]
    fn consecutive_day_streak_increments() {
        let yesterday = (chrono::Utc::now().date_naive() - chrono::Duration::days(1)).to_string();
        let mut data = ProgressData {
            streak: 4,
            last_review_date: Some(yesterday),
            ..Default::default()
        };
        data.update_streak();
        assert_eq!(data.streak, 5);
    }
}
