/// SuperMemo 2 spaced repetition algorithm implementation.
///
/// Quality ratings:
///   0 - Complete blackout
///   1 - Incorrect, but remembered upon seeing answer
///   2 - Incorrect, but answer seemed easy to recall
///   3 - Correct with serious difficulty (hard)
///   4 - Correct with some hesitation (good)
///   5 - Perfect response (easy)

use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};

/// Minimum easiness factor allowed by SM-2.
const MIN_EF: f64 = 1.3;
/// Default easiness factor for new cards.
pub const DEFAULT_EF: f64 = 2.5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardProgress {
    /// Current easiness factor.
    pub ef: f64,
    /// Number of consecutive correct reviews (quality >= 3).
    pub repetitions: u32,
    /// Current interval in days until next review.
    pub interval: u32,
    /// Date this card is next due for review.
    pub next_review: NaiveDate,
    /// Total number of reviews.
    pub total_reviews: u32,
    /// Number of reviews where quality >= 3.
    pub correct_reviews: u32,
}

impl Default for CardProgress {
    fn default() -> Self {
        Self {
            ef: DEFAULT_EF,
            repetitions: 0,
            interval: 0,
            next_review: Utc::now().date_naive(),
            total_reviews: 0,
            correct_reviews: 0,
        }
    }
}

impl CardProgress {
    /// Returns true if this card is due for review today or earlier.
    pub fn is_due(&self) -> bool {
        self.next_review <= Utc::now().date_naive()
    }

    /// Returns true if this card has never been reviewed.
    #[allow(dead_code)]
    pub fn is_new(&self) -> bool {
        self.total_reviews == 0
    }

    /// Apply a review with the given quality (0-5) and update scheduling.
    pub fn review(&mut self, quality: u8) {
        let q = quality.min(5) as f64;
        self.total_reviews += 1;

        if quality >= 3 {
            self.correct_reviews += 1;

            // Calculate new interval
            self.interval = match self.repetitions {
                0 => 1,
                1 => 6,
                _ => (self.interval as f64 * self.ef).round() as u32,
            };
            self.repetitions += 1;
        } else {
            // Failed: reset to beginning
            self.repetitions = 0;
            self.interval = 1;
        }

        // Update easiness factor
        let new_ef = self.ef + (0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02));
        self.ef = new_ef.max(MIN_EF);

        // Schedule next review
        let today = Utc::now().date_naive();
        self.next_review = today + chrono::Duration::days(self.interval as i64);
    }

    /// Accuracy as a percentage (0-100).
    pub fn accuracy(&self) -> f64 {
        if self.total_reviews == 0 {
            0.0
        } else {
            (self.correct_reviews as f64 / self.total_reviews as f64) * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_card_is_due() {
        let p = CardProgress::default();
        assert!(p.is_due());
        assert!(p.is_new());
    }

    #[test]
    fn test_first_correct_review_sets_interval_1() {
        let mut p = CardProgress::default();
        p.review(4);
        assert_eq!(p.interval, 1);
        assert_eq!(p.repetitions, 1);
    }

    #[test]
    fn test_second_correct_review_sets_interval_6() {
        let mut p = CardProgress::default();
        p.review(4);
        p.review(4);
        assert_eq!(p.interval, 6);
        assert_eq!(p.repetitions, 2);
    }

    #[test]
    fn test_failed_review_resets() {
        let mut p = CardProgress::default();
        p.review(5);
        p.review(5);
        p.review(5);
        assert!(p.repetitions >= 3);
        p.review(1); // fail
        assert_eq!(p.repetitions, 0);
        assert_eq!(p.interval, 1);
    }

    #[test]
    fn test_ef_decreases_on_hard() {
        let mut p = CardProgress::default();
        let initial_ef = p.ef;
        p.review(3);
        assert!(p.ef < initial_ef);
    }

    #[test]
    fn test_ef_minimum() {
        let mut p = CardProgress::default();
        for _ in 0..50 {
            p.review(0);
        }
        assert!(p.ef >= MIN_EF);
    }
}
