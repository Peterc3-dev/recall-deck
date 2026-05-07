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
